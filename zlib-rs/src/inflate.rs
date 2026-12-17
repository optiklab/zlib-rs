#![allow(non_snake_case)] // TODO ultimately remove this
#![allow(clippy::missing_safety_doc)] // obviously needs to be fixed long-term

use core::ffi::{c_long, c_ulong};
use core::marker::PhantomData;
use core::mem::MaybeUninit;
use core::ops::ControlFlow;

mod allocation_layout;
mod allocation_partition;
mod bitreader;
mod block_start;
mod dictionary;
mod gzip_header;
mod header_lengths;
mod header_state;
mod header_storage;
mod header_tables;
mod infback;
mod inffixed_tbl;
mod inftrees;
mod input_count;
mod literal_output;
mod match_append;
mod match_copy;
mod match_fill;
pub(crate) use match_fill::fill_region;
mod control_state;
mod match_nonoverlap;
mod match_progress;
#[cfg(test)]
mod output_append;
#[cfg(test)]
mod output_copy;
mod output_count;
mod payload_child;
mod payload_decode;
mod payload_distance;
mod payload_distance_extra;
mod payload_extra;
mod payload_match;
mod payload_root;
mod payload_state;
mod payload_symbol;
mod reset_config;
mod reset_state;
mod state;
mod stored_copy;
mod stored_decode;
mod stored_dispatch;
mod stored_length;
mod stored_start;
mod stored_state;
mod stream;
mod stream_accounting;
mod supplied_io;
mod type_dispatch;
mod window;
mod window_append;
mod window_copy;
mod window_metadata;
mod wrapper_word;
mod writer;
mod zlib_header;

use crate::allocate::Allocator;
use crate::c_api::internal_state;
use crate::cpu_features::CpuFeatures;
use crate::{
    c_api::{gz_header, z_checksum, z_size, z_stream},
    inflate::writer::Writer,
    traceln, Code, InflateFlush, ReturnCode, DEF_WBITS, MAX_WBITS, MIN_WBITS,
};

use self::state::Flags;
pub(crate) use self::state::State;
use crate::crc32::{crc32, Crc32Fold};

pub use self::header_state::Mode;
pub use self::infback::{back, back_end, back_init};
pub use self::window::Window;
use self::{
    allocation_layout::InflateAllocOffsets,
    bitreader::BitReader,
    header_state::{Codes, HeaderAction, Table},
};

const INFLATE_STRICT: bool = false;

pub use stream::InflateStream;

unsafe impl Sync for InflateStream<'_> {}
unsafe impl Send for InflateStream<'_> {}

// SAFETY: This struct must have the same layout as [`z_stream`], so that casts and transmutations
// between the two can work without UB.
#[repr(C)]
pub struct InflateStreamPartiallyInit<'a> {
    pub(crate) next_in: MaybeUninit<*mut crate::c_api::Bytef>,
    pub(crate) avail_in: MaybeUninit<crate::c_api::uInt>,
    pub(crate) total_in: crate::c_api::z_size,
    pub(crate) next_out: MaybeUninit<*mut crate::c_api::Bytef>,
    pub(crate) avail_out: MaybeUninit<crate::c_api::uInt>,
    pub(crate) total_out: crate::c_api::z_size,
    pub(crate) msg: *mut core::ffi::c_char,
    pub(crate) state: &'a mut State<'a>,
    pub(crate) alloc: Allocator<'a>,
    pub(crate) data_type: core::ffi::c_int,
    pub(crate) adler: crate::c_api::z_checksum,
    pub(crate) reserved: MaybeUninit<crate::c_api::uLong>,
}

unsafe impl Sync for InflateStreamPartiallyInit<'_> {}
unsafe impl Send for InflateStreamPartiallyInit<'_> {}

#[cfg(feature = "__internal-test")]
#[doc(hidden)]
pub const INFLATE_STATE_SIZE: usize = core::mem::size_of::<crate::inflate::State>();

#[cfg(feature = "__internal-test")]
#[doc(hidden)]
pub unsafe fn set_mode_dict(strm: &mut z_stream) {
    unsafe {
        (*(strm.state as *mut State)).mode = Mode::Dict;
    }
}

#[cfg(feature = "__internal-test")]
#[doc(hidden)]
pub unsafe fn set_mode_sync(strm: *mut z_stream) {
    unsafe {
        (*((*strm).state as *mut State)).mode = Mode::Sync;
    }
}

impl<'a> InflateStream<'a> {
    // z_stream and DeflateStream must have the same layout. Do our best to check if this is true.
    // (imperfect check, but should catch most mistakes.)
    const _S: () = assert!(core::mem::size_of::<z_stream>() == core::mem::size_of::<Self>());
    const _A: () = assert!(core::mem::align_of::<z_stream>() == core::mem::align_of::<Self>());

    /// # Safety
    ///
    /// Behavior is undefined if any of the following conditions are violated:
    ///
    /// - `strm` satisfies the conditions of [`pointer::as_ref`]
    /// - if not `NULL`, `strm` as initialized using [`init`] or similar
    ///
    /// [`pointer::as_ref`]: https://doc.rust-lang.org/core/primitive.pointer.html#method.as_ref
    #[inline(always)]
    pub unsafe fn from_stream_ref(strm: *const z_stream) -> Option<&'a Self> {
        {
            // Safety: ptr points to a valid value of type z_stream (if non-null)
            let stream = unsafe { strm.as_ref() }?;

            if stream.zalloc.is_none() || stream.zfree.is_none() {
                return None;
            }

            if stream.state.is_null() {
                return None;
            }
        }

        // Safety: InflateStream has an equivalent layout as z_stream
        unsafe { strm.cast::<Self>().as_ref() }
    }

    /// # Safety
    ///
    /// Behavior is undefined if any of the following conditions are violated:
    ///
    /// - `strm` satisfies the conditions of [`pointer::as_mut`]
    /// - if not `NULL`, `strm` as initialized using [`init`] or similar
    ///
    /// [`pointer::as_mut`]: https://doc.rust-lang.org/core/primitive.pointer.html#method.as_mut
    #[inline(always)]
    pub unsafe fn from_stream_mut(strm: *mut z_stream) -> Option<&'a mut Self> {
        {
            // Safety: ptr points to a valid value of type z_stream (if non-null)
            let stream = unsafe { strm.as_ref() }?;

            if stream.zalloc.is_none() || stream.zfree.is_none() {
                return None;
            }

            if stream.state.is_null() {
                return None;
            }
        }

        // Safety: InflateStream has an equivalent layout as z_stream
        unsafe { strm.cast::<Self>().as_mut() }
    }

    /// # Safety
    ///
    /// Writing uninit into any of the fields of the stream is forbidden.
    pub(crate) unsafe fn as_partially_init(&mut self) -> &mut InflateStreamPartiallyInit<'_> {
        // SAFETY: a valid &mut InflateStream is also a valid &mut InflateStreamPartiallyInit
        unsafe { &mut *(self as *mut Self as *mut InflateStreamPartiallyInit) }
    }

    pub fn new(config: InflateConfig) -> Self {
        let mut inner = crate::c_api::z_stream::default();

        let ret = crate::inflate::init(&mut inner, config);
        assert_eq!(ret, ReturnCode::Ok);

        unsafe { core::mem::transmute(inner) }
    }
}

impl<'a> InflateStreamPartiallyInit<'a> {
    // z_stream and InflateStreamPartiallyInit must have the same layout. Do our best to check if this is true.
    // (imperfect check, but should catch most mistakes.)
    const _S: () = assert!(core::mem::size_of::<z_stream>() == core::mem::size_of::<Self>());
    const _A: () = assert!(core::mem::align_of::<z_stream>() == core::mem::align_of::<Self>());

    /// # Safety
    ///
    /// Behavior is undefined if any of the following conditions are violated:
    ///
    /// - if not `NULL`, `strm` must have been initialized using [`init`] or similar
    #[inline(always)]
    pub unsafe fn from_stream_mut(strm: *mut z_stream) -> Option<&'a mut Self> {
        if strm.is_null() {
            return None;
        }

        unsafe {
            // SAFETY: zalloc, zfree and state are required to be initialized
            (*core::ptr::addr_of!((*strm).zalloc))?;
            (*core::ptr::addr_of!((*strm).zfree))?;
            if (*core::ptr::addr_of!((*strm).state)).is_null() {
                return None;
            }

            // SAFETY: the layout of InflateStreamPartiallyInit is equivalent to z_stream
            strm.cast::<Self>().as_mut()
        }
    }

    /// # Safety
    ///
    /// Behavior is undefined if any of the following conditions are violated:
    ///
    /// - if not `NULL`, `strm` has been initialized using [`init`] or similar
    #[inline(always)]
    pub unsafe fn from_stream_ref(strm: *const z_stream) -> Option<&'a Self> {
        if strm.is_null() {
            return None;
        }

        unsafe {
            // SAFETY: zalloc, zfree and state are required to be initialized
            (*core::ptr::addr_of!((*strm).zalloc))?;
            (*core::ptr::addr_of!((*strm).zfree))?;
            if (*core::ptr::addr_of!((*strm).state)).is_null() {
                return None;
            }

            // SAFETY: the layout of InflateStreamPartiallyInit is equivalent to z_stream
            strm.cast::<Self>().as_ref()
        }
    }

    /// # Safety
    ///
    /// Writing uninit into the [`z_stream`] is forbidden.
    #[inline(always)]
    pub unsafe fn as_maybe_uninit(&mut self) -> &mut MaybeUninit<z_stream> {
        // SAFETY: InflateStreamPartiallyInit has the same layout as z_stream
        unsafe { &mut *(self as *mut Self as *mut z_stream as *mut MaybeUninit<z_stream>) }
    }
}

/// # Safety
///
/// `allocation_start` must point to a valid allocation on `alloc` of
/// `total_allocation_size` bytes, which are pointed to by the `state` of the
/// `stream`.
unsafe fn clear_stream_state(
    allocation_start: *mut u8,
    total_allocation_size: usize,
    alloc: Allocator,
    stream: &mut MaybeUninit<z_stream>,
) {
    // Overwrite the state with a null pointer
    unsafe {
        core::ptr::write(
            core::ptr::addr_of_mut!((*(stream.as_mut_ptr())).state),
            core::ptr::null_mut(),
        )
    };

    // Deallocate the old state
    unsafe { alloc.deallocate(allocation_start, total_allocation_size) };
}

const MAX_BITS: u8 = 15; // maximum number of bits in a code
const MAX_DIST_EXTRA_BITS: u8 = 13; // maximum number of extra distance bits

/// Decompresses `input` into the provided `output` buffer.
///
/// Returns a subslice of `output` containing the decompressed bytes and a
/// [`ReturnCode`] indicating the result of the operation. Returns [`ReturnCode::BufError`] if
/// there is insufficient output space.
///
/// # Example
///
/// ```
/// # use zlib_rs::*;
/// # fn foo(compressed: &[u8]) {
/// let mut buffer = [0u8; 1024];
/// let (decompressed, rc) = decompress_slice(&mut buffer, compressed, InflateConfig::default());
/// assert_eq!(rc, ReturnCode::Ok);
/// # }
/// ```
pub fn decompress_slice<'a>(
    output: &'a mut [u8],
    input: &[u8],
    config: InflateConfig,
) -> (&'a mut [u8], ReturnCode) {
    // SAFETY: [u8] is also a valid [MaybeUninit<u8>]
    let output_uninit = unsafe {
        core::slice::from_raw_parts_mut(output.as_mut_ptr() as *mut MaybeUninit<u8>, output.len())
    };

    uncompress(output_uninit, input, config)
}

/// Inflates `source` into `dest`, and writes the final inflated size into `dest_len`.
pub fn uncompress<'a>(
    output: &'a mut [MaybeUninit<u8>],
    input: &[u8],
    config: InflateConfig,
) -> (&'a mut [u8], ReturnCode) {
    let (_consumed, output, ret) = uncompress2(output, input, config);
    (output, ret)
}

pub fn uncompress2<'a>(
    output: &'a mut [MaybeUninit<u8>],
    input: &[u8],
    config: InflateConfig,
) -> (u64, &'a mut [u8], ReturnCode) {
    let mut dest_len_ptr = output.len() as z_checksum;

    // for detection of incomplete stream when *destLen == 0
    let mut buf = [0u8];

    let mut left;
    let mut len = input.len() as u64;

    let dest = if output.is_empty() {
        left = 1;

        buf.as_mut_ptr()
    } else {
        left = output.len() as u64;
        dest_len_ptr = 0;

        output.as_mut_ptr() as *mut u8
    };

    let mut stream = z_stream {
        next_in: input.as_ptr() as *mut u8,
        avail_in: 0,

        zalloc: None,
        zfree: None,
        opaque: core::ptr::null_mut(),

        ..z_stream::default()
    };

    let err = init(&mut stream, config);
    if err != ReturnCode::Ok {
        return (0, &mut [], err);
    }

    stream.next_out = dest;
    stream.avail_out = 0;

    let Some(stream) = (unsafe { InflateStream::from_stream_mut(&mut stream) }) else {
        return (0, &mut [], ReturnCode::StreamError);
    };

    let err = loop {
        if stream.avail_out == 0 {
            stream.avail_out = Ord::min(left, u32::MAX as u64) as u32;
            left -= stream.avail_out as u64;
        }

        if stream.avail_in == 0 {
            stream.avail_in = Ord::min(len, u32::MAX as u64) as u32;
            len -= stream.avail_in as u64;
        }

        let err = unsafe { inflate(stream, InflateFlush::NoFlush) };

        if err != ReturnCode::Ok {
            break err;
        }
    };

    let consumed = len + u64::from(stream.avail_in);
    if !output.is_empty() {
        dest_len_ptr = stream.total_out;
    } else if stream.total_out != 0 && err == ReturnCode::BufError {
        left = 1;
    }

    let avail_out = stream.avail_out;

    // SAFETY: We're not writing uninit into the stream or any of its fields
    end(unsafe { stream.as_partially_init().as_maybe_uninit() });

    let ret = match err {
        ReturnCode::StreamEnd => ReturnCode::Ok,
        ReturnCode::NeedDict => ReturnCode::DataError,
        ReturnCode::BufError if (left + avail_out as u64) != 0 => ReturnCode::DataError,
        _ => err,
    };

    // SAFETY: we have now initialized these bytes
    let output_slice = unsafe {
        core::slice::from_raw_parts_mut(output.as_mut_ptr() as *mut u8, dest_len_ptr as usize)
    };

    (consumed, output_slice, ret)
}

impl<'a> State<'a> {
    fn new(reader: &'a [u8], writer: Writer<'a>) -> Self {
        Self::new_with_crc(reader, writer, Crc32Fold::new())
    }

    fn len_table_ref(&self) -> &[Code] {
        match self.len_table.codes {
            Codes::Fixed => self::inffixed_tbl::fixed_literal_table(),
            Codes::Codes => &self.codes_codes,
            Codes::Len => &self.len_codes,
            Codes::Dist => &self.dist_codes,
        }
    }

    fn dist_table_ref(&self) -> &[Code] {
        match self.dist_table.codes {
            Codes::Fixed => self::inffixed_tbl::fixed_distance_table(),
            Codes::Codes => &self.codes_codes,
            Codes::Len => &self.len_codes,
            Codes::Dist => &self.dist_codes,
        }
    }

    fn len_table_get(&self, index: usize) -> Code {
        self.len_table_ref()[index]
    }

    fn dist_table_get(&self, index: usize) -> Code {
        self.dist_table_ref()[index]
    }
}

const INFLATE_FAST_MIN_HAVE: usize = 15;
const INFLATE_FAST_MIN_LEFT: usize = 260;

impl State<'_> {
    // This logic is split into its own function for two reasons
    //
    // - We get to load state to the stack; doing this in all cases is expensive, but doing it just
    //      for Len and related states is very helpful.
    // - The `-Cllvm-args=-enable-dfa-jump-thread` llvm arg is able to optimize this function, but
    //      not the entirity of `dispatch`. We get a massive boost from that pass.
    //
    // It unfortunately does duplicate the code for some of the states; deduplicating it by having
    // more of the states call this function is slower.
    fn len_and_friends(&mut self) -> ControlFlow<ReturnCode, ()> {
        let avail_in = self.bit_reader.bytes_remaining();
        let avail_out = self.writer.remaining();

        if avail_in >= INFLATE_FAST_MIN_HAVE
            && avail_out >= INFLATE_FAST_MIN_LEFT
            && self.bit_reader.bits_in_buffer() < 8
        {
            // SAFETY: enough input remains, and cleanup cannot rewind pre-existing whole bytes.
            unsafe { inflate_fast_help(self, 0) };
            match self.mode {
                Mode::Len => {}
                _ => return ControlFlow::Continue(()),
            }
        }

        let mut mode;
        let mut writer;
        let mut bit_reader;

        macro_rules! load {
            () => {
                mode = self.mode;
                writer = self.writer.take();
                bit_reader = self.bit_reader;
            };
        }

        macro_rules! restore {
            () => {
                self.mode = mode;
                self.writer.restore(writer);
                self.bit_reader = bit_reader;
            };
        }

        load!();

        let len_table = match self.len_table.codes {
            Codes::Fixed => &self::inffixed_tbl::fixed_literal_table()[..],
            Codes::Codes => &self.codes_codes,
            Codes::Len => &self.len_codes,
            Codes::Dist => &self.dist_codes,
        };

        let dist_table = match self.dist_table.codes {
            Codes::Fixed => &self::inffixed_tbl::fixed_distance_table()[..],
            Codes::Codes => &self.codes_codes,
            Codes::Len => &self.len_codes,
            Codes::Dist => &self.dist_codes,
        };

        loop {
            mode = 'top: {
                match mode {
                    Mode::Len => {
                        let avail_in = bit_reader.bytes_remaining();
                        let avail_out = writer.remaining();

                        // INFLATE_FAST_MIN_LEFT is important. It makes sure there is at least 32 bytes of free
                        // space available. This means for many SIMD operations we don't need to process a
                        // remainder; we just copy blindly, and a later operation will overwrite the extra copied
                        // bytes
                        if avail_in >= INFLATE_FAST_MIN_HAVE
                            && avail_out >= INFLATE_FAST_MIN_LEFT
                            && bit_reader.bits_in_buffer() < 8
                        {
                            restore!();
                            // SAFETY: INFLATE_FAST_MIN_HAVE >= 15 and the buffer holds no whole byte.
                            // Note that the restore macro does not do anything that would
                            // reduce the number of bytes available.
                            unsafe { inflate_fast_help(self, 0) };
                            return ControlFlow::Continue(());
                        }

                        // get a literal, length, or end-of-block code
                        let next = match bit_reader.read_payload_literal(
                            len_table,
                            self.len_table.bits,
                            &mut self.back,
                            &mut self.length,
                            &mut self.extra,
                        ) {
                            Ok(mode) => mode,
                            Err(return_code) => {
                                restore!();
                                return ControlFlow::Break(return_code);
                            }
                        };

                        if matches!(next, Mode::Lit) {
                            break 'top Mode::Lit;
                        } else if matches!(next, Mode::Type) {
                            // end of block

                            traceln!("inflate:         end of block");

                            mode = Mode::Type;

                            restore!();
                            return ControlFlow::Continue(());
                        } else if matches!(next, Mode::Bad) {
                            mode = Mode::Bad;
                            {
                                restore!();
                                let this = &mut *self;
                                let msg: &'static str = "invalid literal/length code\0";
                                #[cfg(all(feature = "std", test))]
                                dbg!(msg);
                                this.error_message = Some(msg);
                                return ControlFlow::Break(ReturnCode::DataError);
                            }
                        } else {
                            // length code
                            break 'top Mode::LenExt;
                        }
                    }
                    Mode::Lit => {
                        // NOTE: this branch must be kept in sync with its counterpart in `dispatch`
                        if writer.is_full() {
                            restore!();
                            traceln!("Ok: writer is full ({} bytes)", self.writer.capacity());
                            return ControlFlow::Break(ReturnCode::Ok);
                        }

                        writer.push(self.length as u8);

                        break 'top Mode::Len;
                    }
                    Mode::LenExt => {
                        // NOTE: this branch must be kept in sync with its counterpart in `dispatch`
                        if let Err(return_code) = bit_reader.read_payload_length_extra(
                            self.extra,
                            &mut self.length,
                            &mut self.back,
                            &mut self.was,
                        ) {
                            restore!();
                            return ControlFlow::Break(return_code);
                        }

                        traceln!("inflate: length {}", self.length);

                        break 'top Mode::Dist;
                    }
                    Mode::Dist => {
                        // NOTE: this branch must be kept in sync with its counterpart in `dispatch`

                        // get distance code
                        let next = match bit_reader.read_payload_distance(
                            dist_table,
                            self.dist_table.bits,
                            &mut self.back,
                            &mut self.offset,
                            &mut self.extra,
                        ) {
                            Ok(mode) => mode,
                            Err(return_code) => {
                                restore!();
                                return ControlFlow::Break(return_code);
                            }
                        };

                        if matches!(next, Mode::Bad) {
                            restore!();
                            self.mode = Mode::Bad;
                            return ControlFlow::Break(self.bad("invalid distance code\0"));
                        }

                        break 'top Mode::DistExt;
                    }
                    Mode::DistExt => {
                        // NOTE: this branch must be kept in sync with its counterpart in `dispatch`
                        let next = match bit_reader.read_payload_distance_extra(
                            self.extra,
                            &mut self.offset,
                            &mut self.back,
                            self.dmax,
                            INFLATE_STRICT,
                        ) {
                            Ok(mode) => mode,
                            Err(return_code) => {
                                restore!();
                                return ControlFlow::Break(return_code);
                            }
                        };

                        if matches!(next, Mode::Bad) {
                            restore!();
                            self.mode = Mode::Bad;
                            return ControlFlow::Break(
                                self.bad("invalid distance code too far back\0"),
                            );
                        }

                        traceln!("inflate: distance {}", self.offset);

                        break 'top Mode::Match;
                    }
                    Mode::Match => {
                        // NOTE: this branch must be kept in sync with its counterpart in `dispatch`
                        let plan = payload_match::plan_copy(
                            self.offset,
                            self.length,
                            writer.len(),
                            writer.remaining(),
                            self.window.have(),
                            self.window.next(),
                            self.window.size(),
                        );
                        let copy = match plan {
                            payload_match::CopyPlan::NeedOutput => {
                                restore!();
                                traceln!(
                                    "BufError: writer is full ({} bytes)",
                                    self.writer.capacity()
                                );
                                return ControlFlow::Break(ReturnCode::Ok);
                            }
                            payload_match::CopyPlan::InvalidDistance => {
                                if self.flags.contains(Flags::SANE) {
                                    restore!();
                                    self.mode = Mode::Bad;
                                    return ControlFlow::Break(
                                        self.bad("invalid distance too far back\0"),
                                    );
                                }

                                // TODO INFLATE_ALLOW_INVALID_DISTANCE_TOOFAR_ARRR
                                panic!("INFLATE_ALLOW_INVALID_DISTANCE_TOOFAR_ARRR")
                            }
                            payload_match::CopyPlan::Window { start, count } => {
                                writer.extend_from_window(&self.window, start..start + count);
                                count
                            }
                            payload_match::CopyPlan::Output { count } => {
                                writer.copy_match(self.offset, count);
                                count
                            }
                        };

                        break 'top match_progress::finish_copy(&mut self.length, copy);
                    }
                    _ => unsafe { core::hint::unreachable_unchecked() },
                }
            }
        }
    }

    fn dispatch(&mut self) -> ReturnCode {
        // Note: All early returns must save mode into self.mode again.
        let mut mode = self.mode;

        macro_rules! need_bits {
            ($self:expr, $n:expr) => {
                match $self.bit_reader.need_bits($n) {
                    Err(return_code) => {
                        self.mode = mode;
                        return $self.inflate_leave(return_code);
                    }
                    Ok(v) => v,
                }
            };
        }

        let ret = 'label: loop {
            mode = 'blk: {
                match mode {
                    Mode::Head => {
                        if self.wrap == 0 {
                            break 'blk Mode::TypeDo;
                        }

                        need_bits!(self, 16);

                        // Gzip
                        if (self.wrap & 2) != 0 && gzip_header::is_magic(self.bit_reader.hold()) {
                            if self.wbits == 0 {
                                self.wbits = 15;
                            }

                            let b0 = self.bit_reader.bits(8) as u8;
                            let b1 = (self.bit_reader.hold() >> 8) as u8;
                            self.checksum = crc32(crate::CRC32_INITIAL_VALUE, &[b0, b1]);
                            self.bit_reader.init_bits();

                            break 'blk Mode::Flags;
                        }

                        if let Some(header) = &mut self.head {
                            header.done = -1;
                        }

                        let infer_window_size = self.wbits == 0;
                        let dictionary = match self.start_zlib_header() {
                            Ok(header) => header,
                            Err(message) => {
                                mode = Mode::Bad;
                                break 'label self.bad(message);
                            }
                        };
                        if infer_window_size {
                            self.window.set_size(1 << self.wbits);
                        }

                        if dictionary {
                            break 'blk Mode::DictId;
                        } else {
                            break 'blk Mode::Type;
                        }
                    }
                    Mode::Flags => {
                        need_bits!(self, 16);
                        let (flags, validation) = gzip_header::parse(self.bit_reader.hold());
                        self.gzip_flags = flags;
                        if let Err(message) = validation {
                            mode = Mode::Bad;
                            break 'label self.bad(message);
                        }

                        if let Some(head) = self.head.as_mut() {
                            head.text = ((self.bit_reader.hold() >> 8) & 1) as i32;
                        }

                        if (self.gzip_flags & 0x0200) != 0 && (self.wrap & 4) != 0 {
                            let b0 = self.bit_reader.bits(8) as u8;
                            let b1 = (self.bit_reader.hold() >> 8) as u8;
                            self.checksum = crc32(self.checksum, &[b0, b1]);
                        }

                        self.bit_reader.init_bits();

                        break 'blk Mode::Time;
                    }
                    Mode::Time => {
                        need_bits!(self, 32);
                        if let Some(head) = self.head.as_mut() {
                            head.time = self.bit_reader.hold() as z_size;
                        }

                        if (self.gzip_flags & 0x0200) != 0 && (self.wrap & 4) != 0 {
                            let bytes = (self.bit_reader.hold() as u32).to_le_bytes();
                            self.checksum = crc32(self.checksum, &bytes);
                        }

                        self.bit_reader.init_bits();

                        break 'blk Mode::Os;
                    }
                    Mode::Os => {
                        need_bits!(self, 16);
                        if let Some(head) = self.head.as_mut() {
                            head.xflags = (self.bit_reader.hold() & 0xff) as i32;
                            head.os = (self.bit_reader.hold() >> 8) as i32;
                        }

                        if (self.gzip_flags & 0x0200) != 0 && (self.wrap & 4) != 0 {
                            let bytes = (self.bit_reader.hold() as u16).to_le_bytes();
                            self.checksum = crc32(self.checksum, &bytes);
                        }

                        self.bit_reader.init_bits();

                        break 'blk Mode::ExLen;
                    }
                    Mode::ExLen => {
                        if (self.gzip_flags & 0x0400) != 0 {
                            need_bits!(self, 16);

                            // self.length (and head.extra_len) represent the length of the extra field
                            self.length = self.bit_reader.hold() as usize;
                            if let Some(head) = self.head.as_mut() {
                                head.extra_len = self.length as u32;
                            }

                            if (self.gzip_flags & 0x0200) != 0 && (self.wrap & 4) != 0 {
                                let bytes = (self.bit_reader.hold() as u16).to_le_bytes();
                                self.checksum = crc32(self.checksum, &bytes);
                            }
                            self.bit_reader.init_bits();
                        } else if let Some(head) = self.head.as_mut() {
                            head.extra = core::ptr::null_mut();
                        }

                        break 'blk Mode::Extra;
                    }
                    Mode::Extra => {
                        if (self.gzip_flags & 0x0400) != 0 {
                            // self.length is the number of remaining `extra` bytes. But they may not all be available
                            let extra_available =
                                Ord::min(self.length, self.bit_reader.bytes_remaining());

                            if extra_available > 0 {
                                if let Some(head) = self.head.as_mut() {
                                    if !head.extra.is_null() {
                                        // at `head.extra`, the caller has reserved `head.extra_max` bytes.
                                        // in the deflated byte stream, we've found a gzip header with
                                        // `head.extra_len` bytes of data. We must be careful because
                                        // `head.extra_len` may be larger than `head.extra_max`.

                                        // how many bytes we've already written into `head.extra`
                                        let written_so_far = head.extra_len as usize - self.length;

                                        // min of number of bytes available at dst and at src
                                        let count = Ord::min(
                                            (head.extra_max as usize)
                                                .saturating_sub(written_so_far),
                                            extra_available,
                                        );

                                        // SAFETY: location where we'll write: this saturates at the
                                        // `head.extra.add(head.extra.max)` to prevent UB
                                        let next_write_offset =
                                            Ord::min(written_so_far, head.extra_max as usize);

                                        unsafe {
                                            // SAFETY: count is effectively bounded by head.extra_max
                                            // and bit_reader.bytes_remaining(), so the count won't
                                            // go out of bounds.
                                            core::ptr::copy_nonoverlapping(
                                                self.bit_reader.as_mut_ptr(),
                                                head.extra.add(next_write_offset),
                                                count,
                                            );
                                        }
                                    }
                                }

                                // Checksum
                                if (self.gzip_flags & 0x0200) != 0 && (self.wrap & 4) != 0 {
                                    let extra_slice =
                                        &self.bit_reader.as_slice()[..extra_available];
                                    self.checksum = crc32(self.checksum, extra_slice)
                                }

                                self.in_available -= extra_available;
                                self.bit_reader.advance(extra_available);
                                self.length -= extra_available;
                            }

                            // Checks for errors occur after returning
                            if self.length != 0 {
                                break 'label self.inflate_leave(ReturnCode::Ok);
                            }
                        }

                        self.length = 0;

                        break 'blk Mode::Name;
                    }
                    Mode::Name => {
                        if (self.gzip_flags & 0x0800) != 0 {
                            if self.in_available == 0 {
                                break 'label self.inflate_leave(ReturnCode::Ok);
                            }

                            // the name string will always be null-terminated, but might be longer than we have
                            // space for in the header struct. Nonetheless, we read the whole thing.
                            let name_slice = gzip_header::string_prefix(self.bit_reader.as_slice());

                            // if the header has space, store as much as possible in there
                            if let Some(head) = self.head.as_mut() {
                                if !head.name.is_null() {
                                    let remaining_name_bytes = (head.name_max as usize)
                                        .checked_sub(self.length)
                                        .expect("name out of bounds");
                                    unsafe {
                                        // SAFETY: only the bounded destination span is written.
                                        header_storage::append(
                                            head.name,
                                            remaining_name_bytes,
                                            &mut self.length,
                                            name_slice,
                                        );
                                    };
                                }
                            }

                            if (self.gzip_flags & 0x0200) != 0 && (self.wrap & 4) != 0 {
                                self.checksum = crc32(self.checksum, name_slice);
                            }

                            let reached_end = name_slice.last() == Some(&0);
                            self.bit_reader.advance(name_slice.len());

                            if !reached_end && self.bit_reader.bytes_remaining() == 0 {
                                break 'label self.inflate_leave(ReturnCode::Ok);
                            }
                        } else if let Some(head) = self.head.as_mut() {
                            head.name = core::ptr::null_mut();
                        }

                        self.length = 0;

                        break 'blk Mode::Comment;
                    }
                    Mode::Comment => {
                        if (self.gzip_flags & 0x01000) != 0 {
                            if self.in_available == 0 {
                                break 'label self.inflate_leave(ReturnCode::Ok);
                            }

                            // the comment string will always be null-terminated, but might be longer than we have
                            // space for in the header struct. Nonetheless, we read the whole thing.
                            let comment_slice =
                                gzip_header::string_prefix(self.bit_reader.as_slice());

                            // if the header has space, store as much as possible in there
                            if let Some(head) = self.head.as_mut() {
                                if !head.comment.is_null() {
                                    let remaining_comm_bytes = (head.comm_max as usize)
                                        .checked_sub(self.length)
                                        .expect("comm out of bounds");
                                    unsafe {
                                        // SAFETY: only the bounded destination span is written.
                                        header_storage::append(
                                            head.comment,
                                            remaining_comm_bytes,
                                            &mut self.length,
                                            comment_slice,
                                        );
                                    };
                                }
                            }

                            if (self.gzip_flags & 0x0200) != 0 && (self.wrap & 4) != 0 {
                                self.checksum = crc32(self.checksum, comment_slice);
                            }

                            let reached_end = comment_slice.last() == Some(&0);
                            self.bit_reader.advance(comment_slice.len());

                            if !reached_end && self.bit_reader.bytes_remaining() == 0 {
                                break 'label self.inflate_leave(ReturnCode::Ok);
                            }
                        } else if let Some(head) = self.head.as_mut() {
                            head.comment = core::ptr::null_mut();
                        }

                        break 'blk Mode::HCrc;
                    }
                    Mode::HCrc => {
                        if (self.gzip_flags & 0x0200) != 0 {
                            need_bits!(self, 16);

                            if (self.wrap & 4) != 0
                                && self.bit_reader.hold() as u32 != (self.checksum & 0xffff)
                            {
                                mode = Mode::Bad;
                                break 'label self.bad("header crc mismatch\0");
                            }

                            self.bit_reader.init_bits();
                        }

                        if let Some(head) = self.head.as_mut() {
                            head.hcrc = (self.gzip_flags >> 9) & 1;
                            head.done = 1;
                        }

                        // compute crc32 checksum if not in raw mode
                        if (self.wrap & 4 != 0) && self.gzip_flags != 0 {
                            self.crc_fold = Crc32Fold::new();
                            self.checksum = crate::CRC32_INITIAL_VALUE;
                        }

                        break 'blk Mode::Type;
                    }
                    Mode::Type | Mode::TypeDo | Mode::Stored | Mode::CopyBlock => {
                        let step = self.dispatch_stored_modes(mode);
                        match self.finish_stored_control(step) {
                            type_dispatch::TypeStep::Next(next) => break 'blk next,
                            type_dispatch::TypeStep::Return(code) => return code,
                        }
                    }
                    Mode::Check => {
                        if self.checksum_required() {
                            if self.gzip_flags == 0 {
                                return self.finish_zlib_trailer();
                            }
                            need_bits!(self, 32);
                            let (total, remaining) = output_count::checkpoint(
                                self.total,
                                self.writer.capacity(),
                                self.writer.len(),
                            );
                            self.total = total;
                            if self.wrap & 4 != 0 {
                                self.crc_fold.fold(self.writer.filled(), self.checksum);
                                self.checksum = self.crc_fold.finish();
                            }
                            let given_checksum = wrapper_word::checksum_word(
                                self.bit_reader.hold(),
                                self.gzip_flags,
                            );
                            self.out_available = remaining;
                            if self.wrap & 4 != 0 && given_checksum != self.checksum {
                                mode = Mode::Bad;
                                break 'label self.bad("incorrect data check\0");
                            }
                            self.bit_reader.init_bits();
                        }

                        break 'blk Mode::Length;
                    }
                    Mode::Len_ => {
                        break 'blk Mode::Len;
                    }
                    Mode::Len => {
                        self.mode = mode;
                        let val = self.len_and_friends();
                        mode = self.mode;
                        match val {
                            ControlFlow::Break(return_code) => break 'label return_code,
                            ControlFlow::Continue(()) => continue 'label,
                        }
                    }
                    Mode::LenExt => {
                        // NOTE: this branch must be kept in sync with its counterpart in `len_and_friends`
                        if let Err(return_code) = self.bit_reader.read_payload_length_extra(
                            self.extra,
                            &mut self.length,
                            &mut self.back,
                            &mut self.was,
                        ) {
                            self.mode = mode;
                            return self.inflate_leave(return_code);
                        }

                        traceln!("inflate: length {}", self.length);

                        break 'blk Mode::Dist;
                    }
                    Mode::Lit => {
                        // NOTE: this branch must be kept in sync with its counterpart in `len_and_friends`
                        if self.writer.is_full() {
                            traceln!("Ok: writer is full ({} bytes)", self.writer.capacity());
                            break 'label self.inflate_leave(ReturnCode::Ok);
                        }

                        self.writer.push(self.length as u8);

                        break 'blk Mode::Len;
                    }
                    Mode::Dist => {
                        // NOTE: this branch must be kept in sync with its counterpart in `len_and_friends`

                        // get distance code
                        let table = match self.dist_table.codes {
                            Codes::Fixed => &self::inffixed_tbl::fixed_distance_table()[..],
                            Codes::Codes => &self.codes_codes,
                            Codes::Len => &self.len_codes,
                            Codes::Dist => &self.dist_codes,
                        };
                        let next = match self.bit_reader.read_payload_distance(
                            table,
                            self.dist_table.bits,
                            &mut self.back,
                            &mut self.offset,
                            &mut self.extra,
                        ) {
                            Ok(mode) => mode,
                            Err(return_code) => {
                                self.mode = mode;
                                return self.inflate_leave(return_code);
                            }
                        };

                        if matches!(next, Mode::Bad) {
                            mode = Mode::Bad;
                            break 'label self.bad("invalid distance code\0");
                        }

                        break 'blk Mode::DistExt;
                    }
                    Mode::DistExt => {
                        // NOTE: this branch must be kept in sync with its counterpart in `len_and_friends`
                        let next = match self.bit_reader.read_payload_distance_extra(
                            self.extra,
                            &mut self.offset,
                            &mut self.back,
                            self.dmax,
                            INFLATE_STRICT,
                        ) {
                            Ok(mode) => mode,
                            Err(return_code) => {
                                self.mode = mode;
                                return self.inflate_leave(return_code);
                            }
                        };

                        if matches!(next, Mode::Bad) {
                            mode = Mode::Bad;
                            break 'label self.bad("invalid distance code too far back\0");
                        }

                        traceln!("inflate: distance {}", self.offset);

                        break 'blk Mode::Match;
                    }
                    Mode::Match => {
                        // NOTE: this branch must be kept in sync with its counterpart in `len_and_friends`

                        'match_: loop {
                            let plan = payload_match::plan_copy(
                                self.offset,
                                self.length,
                                self.writer.len(),
                                self.writer.remaining(),
                                self.window.have(),
                                self.window.next(),
                                self.window.size(),
                            );
                            let copy = match plan {
                                payload_match::CopyPlan::NeedOutput => {
                                    traceln!(
                                        "BufError: writer is full ({} bytes)",
                                        self.writer.capacity()
                                    );
                                    break 'label self.inflate_leave(ReturnCode::Ok);
                                }
                                payload_match::CopyPlan::InvalidDistance => {
                                    if self.flags.contains(Flags::SANE) {
                                        mode = Mode::Bad;
                                        break 'label self.bad("invalid distance too far back\0");
                                    }

                                    // TODO INFLATE_ALLOW_INVALID_DISTANCE_TOOFAR_ARRR
                                    panic!("INFLATE_ALLOW_INVALID_DISTANCE_TOOFAR_ARRR")
                                }
                                payload_match::CopyPlan::Window { start, count } => {
                                    self.writer
                                        .extend_from_window(&self.window, start..start + count);
                                    count
                                }
                                payload_match::CopyPlan::Output { count } => {
                                    self.writer.copy_match(self.offset, count);
                                    count
                                }
                            };

                            if matches!(
                                match_progress::finish_copy(&mut self.length, copy),
                                Mode::Len
                            ) {
                                break 'blk Mode::Len;
                            } else {
                                // otherwise it seems to recurse?
                                continue 'match_;
                            }
                        }
                    }
                    Mode::Table | Mode::LenLens | Mode::CodeLens => {
                        let result = self.bit_reader.read_header_and_tables(
                            &mut mode,
                            &mut self.mode,
                            &mut self.nlen,
                            &mut self.ndist,
                            &mut self.ncode,
                            &mut self.len_table,
                            &mut self.dist_table,
                            &mut self.next,
                            &mut self.lens,
                            &mut self.have,
                            &mut self.codes_codes,
                            &mut self.len_codes,
                            &mut self.dist_codes,
                            &mut self.work,
                        );
                        if let Some(message) = result.error_message() {
                            break 'label self.bad(message);
                        }
                        if matches!(
                            result,
                            header_tables::HeaderResult::Reading(HeaderAction::NeedInput)
                        ) {
                            return self.inflate_leave(ReturnCode::Ok);
                        }

                        if matches!(self.flush, InflateFlush::Trees) {
                            break 'label self.inflate_leave(ReturnCode::Ok);
                        }

                        break 'blk Mode::Len_;
                    }
                    Mode::Dict => {
                        if !self.resume_dictionary() {
                            break 'label self.inflate_leave(ReturnCode::NeedDict);
                        }
                        break 'blk Mode::Type;
                    }
                    Mode::DictId => {
                        if !self.read_zlib_identifier() {
                            self.mode = mode;
                            return self.inflate_leave(ReturnCode::Ok);
                        }

                        break 'blk Mode::Dict;
                    }
                    Mode::Done => {
                        // Inflate stream terminated properly.
                        break 'label ReturnCode::StreamEnd;
                    }
                    Mode::Bad => {
                        break 'label self.retry_bad();
                    }
                    Mode::Mem => {
                        break 'label ReturnCode::MemError;
                    }
                    Mode::Sync => {
                        break 'label ReturnCode::StreamError;
                    }
                    Mode::Length => {
                        return self.finish_stream_length();
                    }
                };
            }
        };

        self.publish_dispatch(mode, ret)
    }
}

/// # Safety
///
/// `state.bit_reader` must have at least 15 bytes available to read, as
/// indicated by `state.bit_reader.bytes_remaining() >= 15`
/// and fewer than eight buffered bits.
unsafe fn inflate_fast_help(state: &mut State, start: usize) {
    #[cfg(any(target_arch = "x86_64", target_arch = "x86"))]
    if crate::cpu_features::is_enabled_avx2_and_bmi2() {
        // SAFETY: we've verified the target features and the caller ensured enough bytes_remaining
        return unsafe { inflate_fast_help_avx2(state, start) };
    }

    // SAFETY: The caller ensured enough bytes_remaining
    unsafe { inflate_fast_help_vanilla(state, start) };
}

/// # Safety
///
/// `state.bit_reader` must have at least 15 bytes available to read, as
/// indicated by `state.bit_reader.bytes_remaining() >= 15`
/// and fewer than eight buffered bits.
#[cfg(any(target_arch = "x86_64", target_arch = "x86"))]
#[target_feature(enable = "avx2")]
#[target_feature(enable = "bmi2")]
#[target_feature(enable = "bmi1")]
unsafe fn inflate_fast_help_avx2(state: &mut State, start: usize) {
    // SAFETY: `bytes_remaining` checked by our caller
    unsafe { inflate_fast_help_impl::<{ CpuFeatures::AVX2 }>(state, start) };
}

/// # Safety
///
/// `state.bit_reader` must have at least 15 bytes available to read, as
/// indicated by `state.bit_reader.bytes_remaining() >= 15`
/// and fewer than eight buffered bits.
unsafe fn inflate_fast_help_vanilla(state: &mut State, start: usize) {
    // SAFETY: `bytes_remaining` checked by our caller
    unsafe { inflate_fast_help_impl::<{ CpuFeatures::NONE }>(state, start) };
}

/// # Safety
///
/// `state.bit_reader` must have at least 15 bytes available to read, as
/// indicated by `state.bit_reader.bytes_remaining() >= 15`
/// and fewer than eight buffered bits.
#[inline(always)]
unsafe fn inflate_fast_help_impl<const FEATURES: usize>(state: &mut State, _start: usize) {
    let mut bit_reader = BitReader::new(&[]);
    core::mem::swap(&mut bit_reader, &mut state.bit_reader);
    debug_assert!(bit_reader.bytes_remaining() >= 15);
    debug_assert!(bit_reader.bits_in_buffer() < 8);

    let mut writer = state.writer.take();

    let lcode = state.len_table_ref();
    let dcode = state.dist_table_ref();

    // IDEA: use const generics for the bits here?
    let lmask = (1u64 << state.len_table.bits) - 1;
    let dmask = (1u64 << state.dist_table.bits) - 1;

    // TODO verify if this is relevant for us
    let extra_safe = false;

    let window_size = state.window.size();

    let mut bad = None;

    if bit_reader.bits_in_buffer() < 10 {
        debug_assert!(bit_reader.bytes_remaining() >= 15);
        // Safety: Caller ensured that bit_reader has >= 15 bytes available; refill only needs 8.
        unsafe { bit_reader.refill() };
    }
    // We had at least 15 bytes in the slice, plus whatever was in the buffer. After filling the
    // buffer from the slice, we now have at least 8 bytes remaining in the slice, plus a full buffer.
    debug_assert!(
        bit_reader.bytes_remaining() >= 8 && bit_reader.bytes_remaining_including_buffer() >= 15
    );

    'outer: loop {
        // This condition is ensured above for the first iteration of the `outer` loop. For
        // subsequent iterations, the loop continuation condition is
        // `bit_reader.bytes_remaining_including_buffer() > 15`. And because the buffer
        // contributes at most 7 bytes to the result of bit_reader.bytes_remaining_including_buffer(),
        // that means that the slice contains at least 8 bytes.
        debug_assert!(
            bit_reader.bytes_remaining() >= 8
                && bit_reader.bytes_remaining_including_buffer() >= 15
        );

        let mut here = {
            let bits = bit_reader.bits_in_buffer();
            let hold = bit_reader.hold();

            // Safety: As described in the comments for the debug_assert at the start of
            // the `outer` loop, it is guaranteed that `bit_reader.bytes_remaining() >= 8` here,
            // which satisfies the safety precondition for `refill`. And, because the total
            // number of bytes in `bit_reader`'s buffer plus its slice is at least 15, and
            // `refill` moves at most 7 bytes from the slice to the buffer, the slice will still
            // contain at least 8 bytes after this `refill` call.
            unsafe { bit_reader.refill() };
            // After the refill, there will be at least 8 bytes left in the bit_reader's slice.
            debug_assert!(bit_reader.bytes_remaining() >= 8);

            // in most cases, the read can be interleaved with the logic
            // based on benchmarks this matters in practice. wild.
            if bits as usize >= state.len_table.bits {
                lcode[(hold & lmask) as usize]
            } else {
                lcode[(bit_reader.hold() & lmask) as usize]
            }
        };

        if here.op == 0 {
            writer.push(here.val as u8);
            bit_reader.drop_bits(here.bits);
            here = lcode[(bit_reader.hold() & lmask) as usize];

            if here.op == 0 {
                writer.push(here.val as u8);
                bit_reader.drop_bits(here.bits);
                here = lcode[(bit_reader.hold() & lmask) as usize];
            }
        }

        'dolen: loop {
            bit_reader.drop_bits(here.bits);
            let op = here.op;

            if op == 0 {
                writer.push(here.val as u8);
            } else if op & 16 != 0 {
                let op = op & MAX_BITS;
                let mut len = here.val + bit_reader.bits(op as usize) as u16;
                bit_reader.drop_bits(op);

                here = dcode[(bit_reader.hold() & dmask) as usize];

                // we have two fast-path loads: 10+10 + 15+5 = 40,
                // but we may need to refill here in the worst case
                if bit_reader.bits_in_buffer() < MAX_BITS + MAX_DIST_EXTRA_BITS {
                    debug_assert!(bit_reader.bytes_remaining() >= 8);
                    // Safety: On the first iteration of the `dolen` loop, we can rely on the
                    // invariant documented for the previous `refill` call above: after that
                    // operation, `bit_reader.bytes_remining >= 8`, which satisfies the safety
                    // precondition for this call. For subsequent iterations, this invariant
                    // remains true because nothing else within the `dolen` loop consumes data
                    // from the slice.
                    unsafe { bit_reader.refill() };
                }

                'dodist: loop {
                    bit_reader.drop_bits(here.bits);
                    let op = here.op;

                    if op & 16 != 0 {
                        let op = op & MAX_BITS;
                        let dist = here.val + bit_reader.bits(op as usize) as u16;

                        if INFLATE_STRICT && dist as usize > state.dmax {
                            bad = Some("invalid distance too far back\0");
                            state.mode = Mode::Bad;
                            break 'outer;
                        }

                        bit_reader.drop_bits(op);

                        // max distance in output
                        let written = writer.len();

                        if dist as usize > written {
                            // copy fropm the window
                            if (dist as usize - written) > state.window.have() {
                                if state.flags.contains(Flags::SANE) {
                                    bad = Some("invalid distance too far back\0");
                                    state.mode = Mode::Bad;
                                    break 'outer;
                                }

                                panic!("INFLATE_ALLOW_INVALID_DISTANCE_TOOFAR_ARRR")
                            }

                            let mut op = dist as usize - written;
                            let mut from;

                            let window_next = state.window.next();

                            if window_next == 0 {
                                // This case is hit when the window has just wrapped around
                                // by logic in `Window::extend`. It is special-cased because
                                // apparently this is quite common.
                                //
                                // the match is at the end of the window, even though the next
                                // position has now wrapped around.
                                from = window_size - op;
                            } else if window_next >= op {
                                // the standard case: a contiguous copy from the window, no wrapping
                                from = window_next - op;
                            } else {
                                // This case is hit when the window has recently wrapped around
                                // by logic in `Window::extend`.
                                //
                                // The match is (partially) at the end of the window
                                op -= window_next;
                                from = window_size - op;

                                if op < len as usize {
                                    // This case is hit when part of the match is at the end of the
                                    // window, and part of it has wrapped around to the start. Copy
                                    // the end section here, the start section will be copied below.
                                    len -= op as u16;
                                    writer.extend_from_window_with_features::<FEATURES>(
                                        &state.window,
                                        from..from + op,
                                    );
                                    from = 0;
                                    op = window_next;
                                }
                            }

                            let copy = Ord::min(op, len as usize);
                            writer.extend_from_window_with_features::<FEATURES>(
                                &state.window,
                                from..from + copy,
                            );

                            if op < len as usize {
                                // here we need some bytes from the output itself
                                writer.copy_match_with_features::<FEATURES>(
                                    dist as usize,
                                    len as usize - op,
                                );
                            }
                        } else if extra_safe {
                            todo!()
                        } else {
                            writer.copy_match_with_features::<FEATURES>(dist as usize, len as usize)
                        }
                    } else if (op & 64) == 0 {
                        // 2nd level distance code
                        here = dcode[(here.val + bit_reader.bits(op as usize) as u16) as usize];
                        continue 'dodist;
                    } else {
                        bad = Some("invalid distance code\0");
                        state.mode = Mode::Bad;
                        break 'outer;
                    }

                    break 'dodist;
                }
            } else if (op & 64) == 0 {
                // 2nd level length code
                here = lcode[(here.val + bit_reader.bits(op as usize) as u16) as usize];
                continue 'dolen;
            } else if op & 32 != 0 {
                // end of block
                state.back = usize::MAX;
                state.mode = Mode::Type;
                break 'outer;
            } else {
                bad = Some("invalid literal/length code\0");
                state.mode = Mode::Bad;
                break 'outer;
            }

            break 'dolen;
        }

        // For normal `inflate`, include the bits in the bit_reader buffer in the count of available bytes.
        let remaining = bit_reader.bytes_remaining_including_buffer();
        if remaining >= INFLATE_FAST_MIN_HAVE && writer.remaining() >= INFLATE_FAST_MIN_LEFT {
            continue;
        }

        break 'outer;
    }

    // return unused bytes (on entry, bits < 8, so in won't go too far back)
    bit_reader.return_unused_bytes();

    state.bit_reader = bit_reader;
    state.writer.restore(writer);

    if let Some(error_message) = bad {
        debug_assert!(matches!(state.mode, Mode::Bad));
        state.bad(error_message);
    }
}

pub fn prime(stream: &mut InflateStream, bits: i32, value: i32) -> ReturnCode {
    if stream.state.bit_reader.prime_request(bits, value) {
        ReturnCode::Ok
    } else {
        ReturnCode::StreamError
    }
}

impl InflateAllocOffsets {
    fn new() -> Self {
        const {
            assert!(core::mem::size_of::<State>() <= allocation_layout::MAX_STATE_SIZE);
            assert!(core::mem::align_of::<State>() == allocation_layout::ALIGN_SIZE);
            assert!((1 << MAX_WBITS) + 64 == allocation_layout::WINDOW_SIZE);
        }
        allocation_layout::for_state_size(core::mem::size_of::<State>())
    }
}

/// Configuration for decompresssion.
///
/// Used with [`decompress_slice`].
#[derive(Debug, Clone, Copy, Hash, PartialEq, Eq)]
pub struct InflateConfig {
    pub window_bits: i32,
}

impl Default for InflateConfig {
    fn default() -> Self {
        Self {
            window_bits: DEF_WBITS,
        }
    }
}

/// Initialize the stream in an inflate state
pub fn init(stream: &mut z_stream, config: InflateConfig) -> ReturnCode {
    stream.msg = core::ptr::null_mut();

    // for safety we must really make sure that alloc and free are consistent
    // this is a (slight) deviation from stock zlib. In this crate we pick the rust
    // allocator as the default, but `libz-rs-sys` configures the C allocator
    #[cfg(feature = "rust-allocator")]
    if stream.zalloc.is_none() || stream.zfree.is_none() {
        stream.configure_default_rust_allocator()
    }

    #[cfg(feature = "c-allocator")]
    if stream.zalloc.is_none() || stream.zfree.is_none() {
        stream.configure_default_c_allocator()
    }

    if stream.zalloc.is_none() || stream.zfree.is_none() {
        return ReturnCode::StreamError;
    }

    let mut state = State::new(&[], Writer::new(&mut []));

    // TODO this can change depending on the used/supported SIMD instructions
    state.chunksize = 32;

    let alloc = Allocator {
        zalloc: stream.zalloc.unwrap(),
        zfree: stream.zfree.unwrap(),
        opaque: stream.opaque,
        _marker: PhantomData,
    };
    let allocs = InflateAllocOffsets::new();

    let Some(allocation_start) = alloc.allocate_slice_raw::<u8>(allocs.total_size) else {
        return ReturnCode::MemError;
    };

    let parts =
        unsafe { allocation_partition::partition::<State>(allocation_start.as_ptr(), &allocs) };
    let window_allocation = parts.window;
    let mut window = unsafe { Window::from_raw_parts(window_allocation, (1 << MAX_WBITS) + 64) };
    window.initialize_storage();
    state.window = window;

    let state_allocation = parts.state;
    unsafe { state_allocation.write(state) };
    stream.state = state_allocation.cast::<internal_state>();

    // SAFETY: we've correctly initialized the stream to be an InflateStream
    if let Some(stream) = unsafe { InflateStream::from_stream_mut(stream) } {
        stream.state.allocation_start = allocation_start.as_ptr();
        stream.state.total_allocation_size = allocs.total_size;
        let ret = reset_with_config(stream, config);

        if ret != ReturnCode::Ok {
            // SAFETY: We're not writing uninit into stream or any of its fields
            end(unsafe { stream.as_partially_init().as_maybe_uninit() });
        }

        ret
    } else {
        ReturnCode::StreamError
    }
}

pub fn reset_with_config(stream: &mut InflateStream, config: InflateConfig) -> ReturnCode {
    const { assert!(MIN_WBITS == 8 && MAX_WBITS == 15) };
    if let Err(trace) = stream.state.configure_reset_window(config.window_bits) {
        if trace {
            traceln!("invalid windowBits");
        }
        return ReturnCode::StreamError;
    }

    let bits = stream.state.wbits;
    stream
        .state
        .window
        .set_size(1 << if bits == 0 { MAX_WBITS as u8 } else { bits });
    reset_keep(stream)
}

pub fn reset(stream: &mut InflateStream) -> ReturnCode {
    stream.state.reset_window();

    reset_keep(stream)
}

pub fn reset_keep(stream: &mut InflateStream) -> ReturnCode {
    const {
        assert!(crate::ADLER32_INITIAL_VALUE == 1);
        assert!(Flags::IS_LAST_BLOCK.0 == 1 && Flags::HAVE_DICT.0 == 2 && Flags::SANE.0 == 4);
    }
    stream.state.reset_keep_fields(
        &mut stream.total_in,
        &mut stream.total_out,
        &mut stream.msg,
        &mut stream.adler,
    )
}

pub fn codes_used(stream: &InflateStream) -> usize {
    stream.state.next
}

pub unsafe fn inflate(stream: &mut InflateStream, flush: InflateFlush) -> ReturnCode {
    if !stream.entry_pointers_valid() {
        return ReturnCode::StreamError;
    }

    let state = &mut stream.state;

    unsafe { state.prepare_call_input(stream.next_in, stream.avail_in as usize, flush) };
    // Safety: `stream.next_out` is non-null and points to at least `stream.avail_out` bytes.
    let writer = unsafe { Writer::new_uninit(stream.next_out.cast(), stream.avail_out as usize) };
    let _ = state.install_call_output(writer, stream.avail_in as _, stream.avail_out as _);

    let err = state.dispatch();

    let (in_read, out_written) = if state.gzip_flags == 0 {
        stream.settle_adler_output()
    } else if cfg!(target_arch = "x86") && state.writer.len() == 0 {
        // Empty scalar CRC folds are identities; keep SIMD accumulator handling unchanged.
        stream.settle_empty_output()
    } else {
        let state = &mut stream.state;
        let counts = stream_accounting::settle(
            &state.bit_reader,
            &mut state.writer,
            state.out_available,
            &mut state.total,
            &mut stream.next_in,
            &mut stream.avail_in,
            &mut stream.total_in,
            &mut stream.next_out,
            &mut stream.avail_out,
            &mut stream.total_out,
        );
        let out_written = counts.1;
        let must_update_window = stream_accounting::window_update_required(
            state.window.size(),
            state.mode,
            state.flush,
            out_written,
        );
        let update_checksum = state.wrap & 4 != 0;
        if must_update_window {
            if update_checksum {
                state.window.extend(
                    &state.writer.filled()[..out_written],
                    state.gzip_flags,
                    update_checksum,
                    &mut state.checksum,
                    &mut state.crc_fold,
                );
            } else {
                state.append_output_history(out_written);
            }
        }
        stream.adler = state.checksum as z_checksum;
        counts
    };

    let state = &mut stream.state;
    if let Some(msg) = state.error_message {
        assert!(msg.ends_with('\0'));
        stream.msg = msg.as_ptr() as *mut u8 as *mut core::ffi::c_char;
    }

    stream.finish_status(err, flush, in_read, out_written)
}

fn syncsearch(mut got: usize, buf: &[u8]) -> (usize, usize) {
    let len = buf.len();
    let mut next = 0;

    while next < len && got < 4 {
        if buf[next] == if got < 2 { 0 } else { 0xff } {
            got += 1;
        } else if buf[next] != 0 {
            got = 0;
        } else {
            got = 4 - got;
        }
        next += 1;
    }

    (got, next)
}

pub fn sync(stream: &mut InflateStream) -> ReturnCode {
    let state = &mut stream.state;

    if stream.avail_in == 0 && state.bit_reader.bits_in_buffer() < 8 {
        return ReturnCode::BufError;
    }
    /* if first time, start search in bit buffer */
    if !matches!(state.mode, Mode::Sync) {
        state.mode = Mode::Sync;

        let (buf, len) = state.bit_reader.start_sync_search();

        (state.have, _) = syncsearch(0, &buf[..len]);
    }

    // search available input
    let slice = if stream.next_in.is_null() || stream.avail_in == 0 {
        &[]
    } else {
        // SAFETY: user guarantees that pointer and length are valid.
        unsafe { core::slice::from_raw_parts(stream.next_in, stream.avail_in as usize) }
    };

    let len;
    (state.have, len) = syncsearch(state.have, slice);
    // SAFETY: syncsearch() returns an index that is in-bounds of the slice.
    stream.next_in = unsafe { stream.next_in.add(len) };
    stream.avail_in -= len as u32;
    stream.total_in = input_count::add(stream.total_in, len);

    /* return no joy or set up to restart inflate() on a new block */
    if state.have != 4 {
        return ReturnCode::DataError;
    }

    if state.gzip_flags == -1 {
        state.wrap = 0; /* if no header yet, treat as raw */
    } else {
        state.wrap &= !4; /* no point in computing a check value now */
    }

    let flags = state.gzip_flags;
    let total_in = stream.total_in;
    let total_out = stream.total_out;

    reset(stream);

    stream.total_in = total_in;
    stream.total_out = total_out;

    stream.state.gzip_flags = flags;
    stream.state.mode = Mode::Type;

    ReturnCode::Ok
}

/*
  Returns true if inflate is currently at the end of a block generated by
  Z_SYNC_FLUSH or Z_FULL_FLUSH. This function is used by one PPP
  implementation to provide an additional safety check. PPP uses
  Z_SYNC_FLUSH but removes the length bytes of the resulting empty stored
  block. When decompressing, PPP checks that at the end of input packet,
  inflate is waiting for these length bytes.
*/
pub fn sync_point(stream: &mut InflateStream) -> bool {
    matches!(stream.state.mode, Mode::Stored) && stream.state.bit_reader.bits_in_buffer() == 0
}

pub unsafe fn copy<'a>(
    dest: &mut MaybeUninit<InflateStream<'a>>,
    source: &InflateStream<'a>,
) -> ReturnCode {
    if source.next_out.is_null() || (source.next_in.is_null() && source.avail_in != 0) {
        return ReturnCode::StreamError;
    }

    // Safety: source and dest are both mutable references, so guaranteed not to overlap.
    // dest being a reference to maybe uninitialized memory makes a copy of 1 DeflateStream valid.
    unsafe { core::ptr::copy_nonoverlapping(source, dest.as_mut_ptr(), 1) };

    // Allocate space.
    let allocs = InflateAllocOffsets::new();
    debug_assert_eq!(allocs.total_size, source.state.total_allocation_size);

    let Some(allocation_start) = source.alloc.allocate_slice_raw::<u8>(allocs.total_size) else {
        return ReturnCode::MemError;
    };

    let parts =
        unsafe { allocation_partition::partition::<State>(allocation_start.as_ptr(), &allocs) };
    let window_allocation = parts.window;
    let window = unsafe {
        source
            .state
            .window
            .clone_to(window_allocation, (1 << MAX_WBITS) + 64)
    };

    let copy = parts.state;
    unsafe { core::ptr::copy_nonoverlapping(source.state, copy, 1) };

    let field_ptr = unsafe { core::ptr::addr_of_mut!((*copy).window) };
    unsafe { core::ptr::write(field_ptr, window) };

    let field_ptr = unsafe { core::ptr::addr_of_mut!((*copy).allocation_start) };
    unsafe { core::ptr::write(field_ptr, allocation_start.as_ptr()) };

    let field_ptr = unsafe { core::ptr::addr_of_mut!((*dest.as_mut_ptr()).state) };
    unsafe { core::ptr::write(field_ptr as *mut *mut State, copy) };

    ReturnCode::Ok
}

pub fn undermine(stream: &mut InflateStream, subvert: i32) -> ReturnCode {
    stream.state.flags.update(Flags::SANE, (!subvert) != 0);

    ReturnCode::Ok
}

/// Configures whether the checksum is calculated and checked.
pub fn validate(stream: &mut InflateStream, check: bool) -> ReturnCode {
    if check && stream.state.wrap != 0 {
        stream.state.wrap |= 0b100;
    } else {
        stream.state.wrap &= !0b100;
    }

    ReturnCode::Ok
}

pub fn mark(stream: &InflateStream) -> c_long {
    if stream.next_out.is_null() || (stream.next_in.is_null() && stream.avail_in != 0) {
        return c_long::MIN;
    }

    let state = &stream.state;

    let length = match state.mode {
        Mode::CopyBlock => state.length,
        Mode::Match => state.was - state.length,
        _ => 0,
    };

    (((state.back as c_long) as c_ulong) << 16) as c_long + length as c_long
}

pub fn set_dictionary(stream: &mut InflateStream, dictionary: &[u8]) -> ReturnCode {
    const {
        assert!(Flags::HAVE_DICT.0 == 2);
    }
    stream.state.set_dictionary(dictionary)
}

pub fn end(stream: &mut MaybeUninit<z_stream>) -> ReturnCode {
    // SAFETY: The allocator part of the z_stream must be initialized
    if (unsafe { *core::ptr::addr_of!((*stream.as_mut_ptr()).zalloc) }).is_none() {
        return ReturnCode::StreamError;
    }
    if (unsafe { *core::ptr::addr_of!((*stream.as_mut_ptr()).zfree) }).is_none() {
        return ReturnCode::StreamError;
    }
    // SAFETY: The state part of the z_stream must be initialized
    if (unsafe { *core::ptr::addr_of!((*stream.as_mut_ptr()).state) }).is_null() {
        return ReturnCode::StreamError;
    }

    // SAFETY: InflateStream and z_stream have the same layout
    let alloc =
        unsafe { *core::ptr::addr_of!((*(stream.as_mut_ptr() as *mut InflateStream)).alloc) };

    let (allocation_start, total_allocation_size) = {
        // SAFETY: The state field of the z_stream must be initialized and hence points to a valid state.
        // We have checked that it is not null.
        // InflateStream and z_stream have the same layout
        let State {
            allocation_start,
            total_allocation_size,
            window,
            ..
        } = unsafe {
            &mut *core::ptr::addr_of_mut!((*(stream.as_mut_ptr() as *mut InflateStream)).state)
        };

        let mut empty_window = Window::empty();
        core::mem::swap(&mut empty_window, window);

        (*allocation_start, *total_allocation_size)
    };

    // SAFETY: We are passing a valid allocation on `alloc`, which is pointed
    // to by the `state` of the `stream`.
    unsafe { clear_stream_state(allocation_start, total_allocation_size, alloc, stream) };

    ReturnCode::Ok
}

/// # Safety
///
/// The caller must guarantee:
///
/// * If `head` is `Some`:
///     - If `head.extra` is not NULL, it must be writable for at least `head.extra_max` bytes
///     - if `head.name` is not NULL, it must be writable for at least `head.name_max` bytes
///     - if `head.comment` is not NULL, it must be writable for at least `head.comm_max` bytes
pub unsafe fn get_header<'a>(
    stream: &mut InflateStream<'a>,
    head: Option<&'a mut gz_header>,
) -> ReturnCode {
    if (stream.state.wrap & 2) == 0 {
        return ReturnCode::StreamError;
    }

    stream.state.head = head.map(|head| {
        head.done = 0;
        head
    });
    ReturnCode::Ok
}

/// # Safety
///
/// A non-null `dictionary` must point to a writable range large enough for
/// the dictionary, disjoint from the stream and its window. The range need
/// not be initialized.
pub unsafe fn get_dictionary(stream: &InflateStream<'_>, dictionary: *mut u8) -> usize {
    let whave = stream.state.window.have();

    if !dictionary.is_null() {
        let destination = unsafe { core::slice::from_raw_parts_mut(dictionary.cast(), whave) };
        stream.state.window.copy_history(destination);
    }

    whave
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zlib_adler_trailer_checks_only_initialized_output() {
        for (frame, expected, checksum) in [
            (
                &b"\x78\x01\x01\x00\x00\xff\xff\x00\x00\x00\x01"[..],
                &b""[..],
                1,
            ),
            (
                &b"\x78\x01\x01\x03\x00\xfc\xffabc\x02\x4d\x01\x27"[..],
                &b"abc"[..],
                0x024d_0127,
            ),
        ] {
            for input_chunk in [1, frame.len()] {
                for check in [false, true] {
                    for (capacity, corrupt) in [(1, false), (1, true), (16, false), (16, true)] {
                        let mut input = frame.to_vec();
                        if corrupt {
                            *input.last_mut().unwrap() ^= 1;
                        }
                        let mut stream = InflateStream::new(InflateConfig { window_bits: 15 });
                        assert_eq!(validate(&mut stream, check), ReturnCode::Ok);
                        let mut decoded = Vec::new();
                        let mut finished = false;
                        for _ in 0..=input.len() + expected.len() {
                            let consumed = stream.total_in as usize;
                            stream.next_in = input[consumed..].as_mut_ptr();
                            let offered = input_chunk.min(input.len() - consumed) as u32;
                            stream.avail_in = offered;
                            let mut output = [0xa5; 16];
                            stream.next_out = output.as_mut_ptr();
                            stream.avail_out = capacity;
                            let flush = if capacity == 1 || input_chunk == 1 {
                                InflateFlush::NoFlush
                            } else {
                                InflateFlush::Finish
                            };
                            let result = unsafe { inflate(&mut stream, flush) };
                            let written = (capacity - stream.avail_out) as usize;
                            let total_read = stream.total_in as usize;
                            assert!(
                                total_read >= consumed && total_read - consumed <= offered as usize
                            );
                            assert_eq!(stream.avail_in, offered - (total_read - consumed) as u32);
                            assert_eq!(stream.next_in, input[total_read..].as_mut_ptr());
                            assert_eq!(stream.next_out, output[written..].as_mut_ptr());
                            decoded.extend_from_slice(&output[..written]);
                            assert_eq!(stream.total_out as usize, decoded.len());
                            assert_eq!(&decoded, &expected[..decoded.len()]);
                            assert_eq!(
                                stream.state.checksum,
                                if check {
                                    crate::adler32::adler32(1, &decoded)
                                } else {
                                    1
                                }
                            );
                            assert_eq!(stream.adler, stream.state.checksum as z_checksum);
                            assert!(output[written..].iter().all(|byte| *byte == 0xa5));
                            if result != ReturnCode::Ok {
                                assert_eq!(
                                    result,
                                    if corrupt && check {
                                        ReturnCode::DataError
                                    } else {
                                        ReturnCode::StreamEnd
                                    }
                                );
                                finished = true;
                                break;
                            }
                        }
                        assert!(finished);
                        assert_eq!(decoded, expected);
                        assert_eq!(stream.state.checksum, if check { checksum } else { 1 });
                        assert_eq!(stream.total_in as usize, input.len());
                        end(unsafe { stream.as_partially_init().as_maybe_uninit() });
                    }
                }
            }
        }
    }

    #[test]
    fn zlib_adler_trailer_finish_resupply_checks_once() {
        for length in [0usize, 3, 32767, 32768, 32769, 65535] {
            let payload: Vec<u8> = (0..length).map(|index| (index % 251) as u8).collect();
            let (mut a, mut b) = (1u32, 0u32);
            for &byte in &payload {
                a = (a + u32::from(byte)) % 65521;
                b = (b + a) % 65521;
            }
            let checksum = (b << 16) | a;
            for offered in 0..4 {
                for check in [false, true] {
                    for corrupt in [false, true] {
                        let mut input = vec![0x78, 0x01, 0x01];
                        input.extend_from_slice(&(length as u16).to_le_bytes());
                        input.extend_from_slice(&(!(length as u16)).to_le_bytes());
                        input.extend_from_slice(&payload);
                        input.extend_from_slice(&(checksum ^ u32::from(corrupt)).to_be_bytes());
                        input.extend_from_slice(&[0x55, 0xaa, 0x33]);
                        let mut output = vec![0xa5; length + 17];
                        let mut stream = InflateStream::new(InflateConfig { window_bits: 15 });
                        assert_eq!(validate(&mut stream, check), ReturnCode::Ok);
                        stream.next_in = input.as_mut_ptr();
                        stream.avail_in = (7 + length + offered) as u32;
                        stream.next_out = output.as_mut_ptr();
                        stream.avail_out = output.len() as u32;
                        assert_eq!(
                            unsafe { inflate(&mut stream, InflateFlush::Finish) },
                            ReturnCode::BufError
                        );
                        assert_eq!(stream.total_in as usize, 7 + length + offered);
                        assert_eq!(stream.total_out as usize, length);
                        assert_eq!(stream.adler, if check { checksum as z_checksum } else { 1 });
                        assert_eq!((stream.avail_in, stream.avail_out), (0, 17));
                        assert_eq!(stream.data_type, (64 + 8 * offered) as i32);
                        assert!(matches!(stream.state.mode, Mode::Check));
                        assert_eq!(stream.state.window.size(), 32768);
                        stream.avail_in = (input.len() - (7 + length + offered)) as u32;
                        assert_eq!(
                            unsafe { inflate(&mut stream, InflateFlush::Finish) },
                            if corrupt && check {
                                ReturnCode::DataError
                            } else {
                                ReturnCode::StreamEnd
                            }
                        );
                        assert_eq!(stream.total_in as usize, 11 + length);
                        assert_eq!(stream.total_out as usize, length);
                        assert_eq!(stream.adler, if check { checksum as z_checksum } else { 1 });
                        assert_eq!((stream.avail_in, stream.avail_out), (3, 17));
                        assert_eq!(stream.next_in, input[11 + length..].as_mut_ptr());
                        assert_eq!(stream.next_out, output[length..].as_mut_ptr());
                        assert_eq!(&output[..length], payload);
                        assert!(output[length..].iter().all(|byte| *byte == 0xa5));
                        end(unsafe { stream.as_partially_init().as_maybe_uninit() });
                    }
                }
            }
        }
    }

    #[test]
    fn zlib_stored_output_finish_resupply_checks_once() {
        let rfc_adler = |bytes: &[u8]| {
            let (mut a, mut b) = (1u32, 0u32);
            for &byte in bytes {
                a = (a + u32::from(byte)) % 65521;
                b = (b + a) % 65521;
            }
            (b << 16) | a
        };
        for length in [1usize, 3, 32767, 32768, 32769, 65535] {
            let payload: Vec<u8> = (0..length).map(|index| (index % 251) as u8).collect();
            let checksum = rfc_adler(&payload);
            let mut capacities = vec![0, 1, 31, 255, 32767, 32768, 32769, length - 1];
            capacities.retain(|capacity| *capacity < length);
            capacities.sort_unstable();
            capacities.dedup();
            for capacity in capacities {
                for check in [false, true] {
                    for corrupt in [false, true] {
                        let mut input = vec![0x78, 0x01, 0x01];
                        input.extend_from_slice(&(length as u16).to_le_bytes());
                        input.extend_from_slice(&(!(length as u16)).to_le_bytes());
                        input.extend_from_slice(&payload);
                        input.extend_from_slice(&(checksum ^ u32::from(corrupt)).to_be_bytes());
                        input.extend_from_slice(&[0x55, 0xaa, 0x33]);
                        let mut output = vec![0xa5; capacity + 17];
                        let mut last_output = vec![0xa5; length - capacity + 17];
                        let mut stream = InflateStream::new(InflateConfig { window_bits: 15 });
                        assert_eq!(validate(&mut stream, check), ReturnCode::Ok);
                        stream.next_in = input.as_mut_ptr();
                        stream.avail_in = input.len() as u32;
                        stream.next_out = output.as_mut_ptr();
                        stream.avail_out = capacity as u32;
                        assert_eq!(
                            unsafe { inflate(&mut stream, InflateFlush::Finish) },
                            ReturnCode::BufError
                        );
                        assert!(matches!(stream.state.mode, Mode::CopyBlock));
                        assert_eq!(stream.state.length, length - capacity);
                        assert_eq!(stream.total_in as usize, 7 + capacity);
                        assert_eq!(stream.total_out as usize, capacity);
                        assert_eq!(stream.avail_in as usize, input.len() - 7 - capacity);
                        assert_eq!(stream.avail_out, 0);
                        assert_eq!(stream.data_type, 320);
                        assert_eq!(
                            stream.adler,
                            if check {
                                rfc_adler(&payload[..capacity]) as z_checksum
                            } else {
                                1
                            }
                        );
                        assert_eq!(stream.state.window.have(), capacity.min(32768));
                        assert_eq!(
                            stream.state.window.next(),
                            if capacity >= 32768 { 0 } else { capacity }
                        );
                        assert_eq!(stream.next_in, input[7 + capacity..].as_mut_ptr());
                        assert_eq!(stream.next_out, output[capacity..].as_mut_ptr());
                        assert_eq!(&output[..capacity], &payload[..capacity]);
                        assert!(output[capacity..].iter().all(|byte| *byte == 0xa5));
                        stream.next_in = input[7 + capacity..].as_mut_ptr();
                        stream.next_out = last_output.as_mut_ptr();
                        stream.avail_out = last_output.len() as u32;
                        assert_eq!(
                            unsafe { inflate(&mut stream, InflateFlush::Finish) },
                            if corrupt && check {
                                ReturnCode::DataError
                            } else {
                                ReturnCode::StreamEnd
                            }
                        );
                        assert_eq!(stream.total_in as usize, 11 + length);
                        assert_eq!(stream.total_out as usize, length);
                        assert_eq!(stream.adler, if check { checksum as z_checksum } else { 1 });
                        assert_eq!((stream.avail_in, stream.avail_out), (3, 17));
                        assert_eq!(stream.data_type, if corrupt && check { 96 } else { 64 });
                        assert_eq!(stream.next_in, input[11 + length..].as_mut_ptr());
                        assert_eq!(
                            stream.next_out,
                            last_output[length - capacity..].as_mut_ptr()
                        );
                        assert_eq!(&output[..capacity], &payload[..capacity]);
                        assert!(output[capacity..].iter().all(|byte| *byte == 0xa5));
                        assert_eq!(&last_output[..length - capacity], &payload[capacity..]);
                        assert!(last_output[length - capacity..]
                            .iter()
                            .all(|byte| *byte == 0xa5));
                        assert_eq!(&input[11 + length..], &[0x55, 0xaa, 0x33]);
                        end(unsafe { stream.as_partially_init().as_maybe_uninit() });
                    }
                }
            }
        }
    }

    #[test]
    fn zlib_stored_output_schedule_checks_each_prefix() {
        for length in [1usize, 3, 32767, 32768, 32769, 65535] {
            let payload: Vec<u8> = (0..length).map(|index| (index % 251) as u8).collect();
            let (mut a, mut b) = (1u32, 0u32);
            let mut checksums = vec![1u32];
            for &byte in &payload {
                a = (a + u32::from(byte)) % 65521;
                b = (b + a) % 65521;
                checksums.push((b << 16) | a);
            }
            let schedules = [
                vec![0, 0, 1, 0, 31, 255, 32767, 0, 32768, length + 17, 64],
                vec![length.min(32) - 1, 0, 1, 0, 257, 32768, length + 17, 64],
                vec![0, 32769, 0, 32767, length + 17, 64],
                vec![0, 16384, 16384, 0, 16384, 16384, length + 17, 64],
                [[0, 257].repeat(260), vec![length + 17, 64]].concat(),
            ];
            for capacities in schedules {
                for check in [false, true] {
                    for corrupt in [false, true] {
                        let mut input = vec![0x78, 0x01, 0x01];
                        input.extend_from_slice(&(length as u16).to_le_bytes());
                        input.extend_from_slice(&(!(length as u16)).to_le_bytes());
                        input.extend_from_slice(&payload);
                        input.extend_from_slice(
                            &(checksums[length] ^ u32::from(corrupt)).to_be_bytes(),
                        );
                        input.extend_from_slice(&[0x55, 0xaa, 0x33]);
                        let mut outputs: Vec<Vec<u8>> = capacities
                            .iter()
                            .map(|&capacity| vec![0xa5; capacity + 17])
                            .collect();
                        let mut written = vec![0; outputs.len()];
                        let mut stream = InflateStream::new(InflateConfig { window_bits: 15 });
                        assert_eq!(validate(&mut stream, check), ReturnCode::Ok);
                        stream.next_in = input.as_mut_ptr();
                        stream.avail_in = input.len() as u32;
                        let mut copied = 0;
                        let mut completed = false;
                        for (index, output) in outputs.iter_mut().enumerate() {
                            let before = copied;
                            if index != 0 {
                                stream.next_in = input[7 + copied..].as_mut_ptr();
                            }
                            stream.next_out = output.as_mut_ptr();
                            stream.avail_out = capacities[index] as u32;
                            let code = unsafe { inflate(&mut stream, InflateFlush::Finish) };
                            let amount = capacities[index].min(length - copied);
                            copied += amount;
                            written[index] = amount;
                            let finished = copied == length;
                            let rejected = finished && check && corrupt;
                            assert_eq!(
                                code,
                                if rejected {
                                    ReturnCode::DataError
                                } else if finished {
                                    ReturnCode::StreamEnd
                                } else {
                                    ReturnCode::BufError
                                }
                            );
                            let consumed = 7 + copied + if finished { 4 } else { 0 };
                            assert_eq!(stream.total_in as usize, consumed);
                            assert_eq!(stream.total_out as usize, copied);
                            assert_eq!(stream.state.total, copied);
                            assert_eq!(
                                stream.adler,
                                if check {
                                    checksums[copied] as z_checksum
                                } else {
                                    1
                                }
                            );
                            assert_eq!(stream.next_in, input[consumed..].as_mut_ptr());
                            assert_eq!(stream.avail_in as usize, input.len() - consumed);
                            assert_eq!(stream.next_out, output[amount..].as_mut_ptr());
                            assert_eq!(stream.avail_out as usize, capacities[index] - amount);
                            assert_eq!(
                                stream.data_type,
                                if rejected {
                                    96
                                } else if finished {
                                    64
                                } else {
                                    320
                                }
                            );
                            assert_eq!(
                                stream.state.window.have(),
                                if finished { before } else { copied }.min(32768)
                            );
                            if !finished {
                                assert!(matches!(stream.state.mode, Mode::CopyBlock));
                                assert_eq!(stream.state.length, length - copied);
                            } else {
                                completed = true;
                                break;
                            }
                        }
                        assert!(completed);
                        let mut offset = 0;
                        for (output, amount) in outputs.iter().zip(written) {
                            assert_eq!(&output[..amount], &payload[offset..offset + amount]);
                            assert!(output[amount..].iter().all(|&byte| byte == 0xa5));
                            offset += amount;
                        }
                        assert_eq!(offset, length);
                        assert_eq!(&input[11 + length..], &[0x55, 0xaa, 0x33]);
                        end(unsafe { stream.as_partially_init().as_maybe_uninit() });
                    }
                }
            }
        }
    }

    #[test]
    fn zlib_stored_io_fragment_resupply_checks_each_prefix() {
        let rfc_adler = |bytes: &[u8]| {
            let (mut a, mut b) = (1u32, 0u32);
            for &byte in bytes {
                a = (a + u32::from(byte)) % 65521;
                b = (b + a) % 65521;
            }
            (b << 16) | a
        };
        for length in [1usize, 3, 32767, 32768, 32769, 65535] {
            let payload: Vec<u8> = (0..length).map(|index| (index % 251) as u8).collect();
            let checksum = rfc_adler(&payload);
            for check in [false, true] {
                for corrupt in [false, true] {
                    let mut input = vec![0x78, 0x01, 0x01];
                    input.extend_from_slice(&(length as u16).to_le_bytes());
                    input.extend_from_slice(&(!(length as u16)).to_le_bytes());
                    input.extend_from_slice(&payload);
                    input.extend_from_slice(&(checksum ^ u32::from(corrupt)).to_be_bytes());
                    input.extend_from_slice(&[0x55, 0xaa, 0x33]);
                    let mut empty_output = [0xa5];
                    let mut stream = InflateStream::new(InflateConfig { window_bits: 15 });
                    assert_eq!(validate(&mut stream, check), ReturnCode::Ok);
                    stream.next_in = input.as_mut_ptr();
                    stream.avail_in = input.len() as u32;
                    stream.next_out = empty_output.as_mut_ptr();
                    stream.avail_out = 0;
                    assert_eq!(
                        unsafe { inflate(&mut stream, InflateFlush::Finish) },
                        ReturnCode::BufError
                    );
                    assert_eq!(stream.total_in, 7);
                    assert_eq!(stream.total_out, 0);
                    let offers = [
                        (0, 0),
                        (0, 31),
                        (1, 0),
                        (1, 1),
                        (3, 7),
                        (17, 5),
                        (1000, 257),
                        (32768, 32767),
                        (0, 32768),
                    ];
                    let mut outputs = Vec::new();
                    let mut copied = 0;
                    for index in 0..=offers.len() {
                        let final_call = index == offers.len();
                        let (offered, capacity) = if final_call {
                            (input.len() - 7 - copied, length - copied + 17)
                        } else {
                            (offers[index].0.min(length - copied - 1), offers[index].1)
                        };
                        let mut output = vec![0xa5; capacity + 17];
                        stream.next_in = input[7 + copied..].as_mut_ptr();
                        stream.avail_in = offered as u32;
                        stream.next_out = output.as_mut_ptr();
                        stream.avail_out = capacity as u32;
                        let code = unsafe { inflate(&mut stream, InflateFlush::Finish) };
                        let amount = offered.min(capacity).min(length - copied);
                        copied += amount;
                        assert_eq!(
                            code,
                            if !final_call {
                                ReturnCode::BufError
                            } else if check && corrupt {
                                ReturnCode::DataError
                            } else {
                                ReturnCode::StreamEnd
                            }
                        );
                        let consumed = amount + if final_call { 4 } else { 0 };
                        assert_eq!(
                            stream.total_in as usize,
                            7 + copied + if final_call { 4 } else { 0 }
                        );
                        assert_eq!(stream.total_out as usize, copied);
                        assert_eq!(stream.state.total, copied);
                        assert_eq!(stream.avail_in as usize, offered - consumed);
                        assert_eq!(stream.avail_out as usize, capacity - amount);
                        assert_eq!(
                            stream.next_in,
                            input[stream.total_in as usize..].as_mut_ptr()
                        );
                        assert_eq!(stream.next_out, output[amount..].as_mut_ptr());
                        assert_eq!(
                            stream.adler,
                            if check {
                                rfc_adler(&payload[..copied]) as z_checksum
                            } else {
                                1
                            }
                        );
                        assert_eq!(
                            stream.data_type,
                            if !final_call {
                                320
                            } else if check && corrupt {
                                96
                            } else {
                                64
                            }
                        );
                        if !final_call {
                            assert!(matches!(stream.state.mode, Mode::CopyBlock));
                            assert_eq!(stream.state.length, length - copied);
                            assert_eq!(stream.state.window.have(), copied.min(32768));
                        }
                        outputs.push((output, amount));
                    }
                    assert_eq!(copied, length);
                    let mut offset = 0;
                    for (output, amount) in outputs {
                        assert_eq!(&output[..amount], &payload[offset..offset + amount]);
                        assert!(output[amount..].iter().all(|&byte| byte == 0xa5));
                        offset += amount;
                    }
                    assert_eq!(offset, length);
                    assert_eq!(empty_output, [0xa5]);
                    assert_eq!(&input[11 + length..], &[0x55, 0xaa, 0x33]);
                    end(unsafe { stream.as_partially_init().as_maybe_uninit() });
                }
            }
        }
    }

    #[test]
    fn zlib_stored_io_schedule_crosses_payload_and_trailer() {
        let rfc_adler = |bytes: &[u8]| {
            let (mut a, mut b) = (1u32, 0u32);
            for &byte in bytes {
                a = (a + u32::from(byte)) % 65521;
                b = (b + a) % 65521;
            }
            (b << 16) | a
        };
        for length in [1usize, 3, 32767, 32768, 32769, 65535] {
            let payload: Vec<u8> = (0..length).map(|index| (index % 251) as u8).collect();
            let checksum = rfc_adler(&payload);
            for prefix in 0..4 {
                let schedules = [
                    vec![(0, 0), (1, 0), (length + prefix, length + 17)],
                    vec![(0, 17), (length - 1, length), (0, 0), (1 + prefix, 17)],
                ];
                for schedule in schedules {
                    for check in [false, true] {
                        for corrupt in [false, true] {
                            let mut input = vec![0x78, 0x01, 0x01];
                            input.extend_from_slice(&(length as u16).to_le_bytes());
                            input.extend_from_slice(&(!(length as u16)).to_le_bytes());
                            input.extend_from_slice(&payload);
                            input.extend_from_slice(&(checksum ^ u32::from(corrupt)).to_be_bytes());
                            input.extend_from_slice(&[0x55, 0xaa, 0x33]);
                            let mut empty_output = [0xa5];
                            let mut stream = InflateStream::new(InflateConfig { window_bits: 15 });
                            assert_eq!(validate(&mut stream, check), ReturnCode::Ok);
                            stream.next_in = input.as_mut_ptr();
                            stream.avail_in = input.len() as u32;
                            stream.next_out = empty_output.as_mut_ptr();
                            stream.avail_out = 0;
                            assert_eq!(
                                unsafe { inflate(&mut stream, InflateFlush::Finish) },
                                ReturnCode::BufError
                            );
                            assert_eq!(stream.total_in, 7);
                            assert_eq!(stream.total_out, 0);
                            let mut offers = schedule.clone();
                            offers.extend([(0, 0), (1, 0), (0, 17), (1, 17), (0, 0), (7, 0)]);
                            let mut outputs = Vec::new();
                            let (mut consumed, mut decoded) = (0, 0);
                            for (offered, capacity) in offers {
                                let offered = offered.min(input.len() - 7 - consumed);
                                let mut output = vec![0xa5; capacity + 17];
                                stream.next_in = input[7 + consumed..].as_mut_ptr();
                                stream.avail_in = offered as u32;
                                stream.next_out = output.as_mut_ptr();
                                stream.avail_out = capacity as u32;
                                let amount = offered.min(capacity).min(length - decoded);
                                let used = if amount < length - decoded {
                                    amount
                                } else {
                                    offered.min(length + 4 - consumed)
                                };
                                let code = unsafe { inflate(&mut stream, InflateFlush::Finish) };
                                consumed += used;
                                decoded += amount;
                                let done = consumed == length + 4;
                                assert_eq!(
                                    code,
                                    if !done {
                                        ReturnCode::BufError
                                    } else if check && corrupt {
                                        ReturnCode::DataError
                                    } else {
                                        ReturnCode::StreamEnd
                                    }
                                );
                                assert_eq!(stream.total_in as usize, 7 + consumed);
                                assert_eq!(stream.total_out as usize, decoded);
                                assert_eq!(stream.state.total, decoded);
                                assert_eq!(stream.avail_in as usize, offered - used);
                                assert_eq!(stream.avail_out as usize, capacity - amount);
                                assert_eq!(stream.next_in, input[7 + consumed..].as_mut_ptr());
                                assert_eq!(stream.next_out, output[amount..].as_mut_ptr());
                                assert_eq!(
                                    stream.adler,
                                    if check {
                                        rfc_adler(&payload[..decoded]) as z_checksum
                                    } else {
                                        1
                                    }
                                );
                                assert_eq!(
                                    stream.data_type,
                                    if decoded < length {
                                        320
                                    } else if !done {
                                        (64 + 8 * (consumed - length)) as i32
                                    } else if check && corrupt {
                                        96
                                    } else {
                                        64
                                    }
                                );
                                if !done {
                                    assert_eq!(stream.state.window.size(), 32768);
                                    assert_eq!(stream.state.window.have(), decoded.min(32768));
                                    if decoded < length {
                                        assert!(matches!(stream.state.mode, Mode::CopyBlock));
                                    } else {
                                        assert!(matches!(stream.state.mode, Mode::Check));
                                    }
                                }
                                outputs.push((output, amount));
                                if done {
                                    break;
                                }
                            }
                            assert_eq!((consumed, decoded), (length + 4, length));
                            let mut offset = 0;
                            for (output, amount) in outputs {
                                assert_eq!(&output[..amount], &payload[offset..offset + amount]);
                                assert!(output[amount..].iter().all(|&byte| byte == 0xa5));
                                offset += amount;
                            }
                            assert_eq!(offset, length);
                            assert_eq!(empty_output, [0xa5]);
                            assert_eq!(&input[11 + length..], &[0x55, 0xaa, 0x33]);
                            end(unsafe { stream.as_partially_init().as_maybe_uninit() });
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn zlib_stored_header_fragments_preserve_empty_exit() {
        let schedules: &[&[u32]] = &[
            &[0, 1, 0, 1, 0, 1, 1, 0, 1, 1, 1],
            &[],
            &[0, 0, 0],
            &[u32::MAX],
            &[1, u32::MAX, 0, 2],
        ];
        for offers in schedules {
            for single_payload_call in [false, true] {
                for length in [0usize, 1, 3, 32769, 65535] {
                    let payload: Vec<u8> = (0..length).map(|index| (index % 251) as u8).collect();
                    let (mut a, mut b) = (1u32, 0u32);
                    for &byte in &payload {
                        a = (a + u32::from(byte)) % 65521;
                        b = (b + a) % 65521;
                    }
                    let checksum = (b << 16) | a;
                    for seed in [0, 1, u32::MAX, 0x76543210] {
                        for check in [false, true] {
                            for corrupt in [false, true] {
                                let mut input = vec![0x78, 0x01, 0x01];
                                input.extend_from_slice(&(length as u16).to_le_bytes());
                                input.extend_from_slice(&(!(length as u16)).to_le_bytes());
                                input.extend_from_slice(&payload);
                                input.extend_from_slice(
                                    &(checksum ^ u32::from(corrupt)).to_be_bytes(),
                                );
                                input.extend_from_slice(&[0x55, 0xaa, 0x33]);
                                let original_input = input.clone();
                                let mut output = vec![0xa5; length + 17];
                                let mut stream =
                                    InflateStream::new(InflateConfig { window_bits: 15 });
                                assert_eq!(validate(&mut stream, check), ReturnCode::Ok);
                                stream.state.crc_fold = Crc32Fold::new_with_initial(seed);
                                let initial_crc = stream.state.crc_fold.finish();
                                let mut consumed = 0;
                                for (call, offered) in
                                    offers.iter().copied().chain([u32::MAX; 2]).enumerate()
                                {
                                    if consumed == 7 {
                                        break;
                                    }
                                    let phase_remaining = if consumed < 2 {
                                        2 - consumed
                                    } else {
                                        7 - consumed
                                    };
                                    let offered = offered.min(phase_remaining as u32);
                                    let capacity = (call % 3) as u32;
                                    stream.next_in = input[consumed..].as_mut_ptr();
                                    stream.avail_in = offered;
                                    stream.next_out = output.as_mut_ptr();
                                    stream.avail_out = capacity;
                                    assert_eq!(
                                        unsafe { inflate(&mut stream, InflateFlush::Finish) },
                                        ReturnCode::BufError
                                    );
                                    consumed += offered as usize;
                                    assert_eq!(stream.total_in as usize, consumed);
                                    assert_eq!((stream.total_out, stream.state.total), (0, 0));
                                    assert_eq!((stream.avail_in, stream.avail_out), (0, capacity));
                                    assert_eq!(stream.next_in, input[consumed..].as_mut_ptr());
                                    assert_eq!(stream.next_out, output.as_mut_ptr());
                                    assert_eq!(stream.adler, 1);
                                    assert_eq!(stream.state.checksum, 1);
                                    assert_eq!(stream.state.crc_fold.finish(), initial_crc);
                                    assert_eq!(stream.state.window.have(), 0);
                                    assert_eq!(stream.state.window.size(), 32768);
                                    assert_eq!(
                                        stream.data_type,
                                        match consumed {
                                            0 | 2 => 0,
                                            1 => 8,
                                            3..=6 => (64 + 8 * (consumed - 3)) as i32,
                                            7 =>
                                                if length == 0 {
                                                    64
                                                } else {
                                                    320
                                                },
                                            _ => unreachable!(),
                                        }
                                    );
                                    if consumed < 2 {
                                        assert!(matches!(stream.state.mode, Mode::Head));
                                    }
                                    assert!(output.iter().all(|&byte| byte == 0xa5));
                                }
                                assert_eq!(consumed, 7);
                                assert!(if length == 0 {
                                    matches!(stream.state.mode, Mode::Check)
                                } else {
                                    matches!(stream.state.mode, Mode::CopyBlock)
                                });
                                let payload_schedule: &[(u32, u32)] = if single_payload_call {
                                    &[(u32::MAX, u32::MAX)]
                                } else {
                                    &[(0, 0), (1, 0), (2, 1), (u32::MAX, u32::MAX)]
                                };
                                for &(offered, capacity) in payload_schedule {
                                    let read = stream.total_in as usize;
                                    let written = stream.total_out as usize;
                                    stream.next_in = input[read..].as_mut_ptr();
                                    stream.avail_in = offered.min((input.len() - read) as u32);
                                    stream.next_out = output[written..].as_mut_ptr();
                                    stream.avail_out =
                                        capacity.min((output.len() - written) as u32);
                                    let code =
                                        unsafe { inflate(&mut stream, InflateFlush::Finish) };
                                    assert_eq!(
                                        code,
                                        if offered != u32::MAX {
                                            ReturnCode::BufError
                                        } else if check && corrupt {
                                            ReturnCode::DataError
                                        } else {
                                            ReturnCode::StreamEnd
                                        }
                                    );
                                    assert_eq!(
                                        &output[..stream.total_out as usize],
                                        &payload[..stream.total_out as usize]
                                    );
                                    assert!(output[stream.total_out as usize..]
                                        .iter()
                                        .all(|&byte| byte == 0xa5));
                                    assert_eq!(stream.state.crc_fold.finish(), initial_crc);
                                }
                                assert_eq!(stream.total_in as usize, 11 + length);
                                assert_eq!(stream.total_out as usize, length);
                                assert_eq!(stream.state.total, length);
                                assert_eq!(
                                    stream.adler,
                                    if check { checksum as z_checksum } else { 1 }
                                );
                                assert_eq!(stream.state.crc_fold.finish(), initial_crc);
                                assert_eq!((stream.avail_in, stream.avail_out), (3, 17));
                                assert_eq!(&output[..length], payload);
                                assert!(output[length..].iter().all(|&byte| byte == 0xa5));
                                let raw_end =
                                    unsafe { stream.as_partially_init().as_maybe_uninit() };
                                assert_eq!(end(raw_end), ReturnCode::Ok);
                                assert!(unsafe { (*raw_end.as_ptr()).state }.is_null());
                                assert_eq!(input, original_input);
                                assert_eq!(&output[..length], payload);
                                assert!(output[length..].iter().all(|&byte| byte == 0xa5));
                            }
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn zlib_stored_header_fragments_recover_two_outputs() {
        let schedules: &[&[u32]] = &[&[], &[0, 1, 0, 1, 1, 0, 2], &[u32::MAX]];
        for offers in schedules {
            for length in [1usize, 3, 32769, 65535] {
                let payload: Vec<u8> = (0..length).map(|index| (index % 251) as u8).collect();
                let (mut a, mut b) = (1u32, 0u32);
                for &byte in &payload {
                    a = (a + u32::from(byte)) % 65521;
                    b = (b + a) % 65521;
                }
                let checksum = (b << 16) | a;
                for capacity in [0, length / 2, length - 1] {
                    for offered in [0, 1, u32::MAX] {
                        for corrupt in [false, true] {
                            let mut input = vec![0x78, 0x01, 0x01];
                            input.extend_from_slice(&(length as u16).to_le_bytes());
                            input.extend_from_slice(&(!(length as u16)).to_le_bytes());
                            input.extend_from_slice(&payload);
                            input.extend_from_slice(&(checksum ^ u32::from(corrupt)).to_be_bytes());
                            input.extend_from_slice(&[0x55, 0xaa, 0x33]);
                            let original_input = input.clone();
                            let mut first = vec![0xa5; capacity + 9];
                            let mut last = vec![0x5a; length + 17];
                            let mut stream = InflateStream::new(InflateConfig { window_bits: 15 });
                            let mut consumed = 0;
                            for amount in offers.iter().copied().chain([u32::MAX; 2]) {
                                if consumed == 7 {
                                    break;
                                }
                                let boundary = if consumed < 2 { 2 } else { 7 };
                                let amount = amount.min((boundary - consumed) as u32);
                                stream.next_in = input[consumed..].as_mut_ptr();
                                stream.avail_in = amount;
                                stream.next_out = first.as_mut_ptr();
                                stream.avail_out = 0;
                                assert_eq!(
                                    unsafe { inflate(&mut stream, InflateFlush::Finish) },
                                    ReturnCode::BufError
                                );
                                consumed += amount as usize;
                                assert_eq!(
                                    (stream.total_in as usize, stream.total_out),
                                    (consumed, 0)
                                );
                            }
                            assert_eq!(consumed, 7);
                            stream.next_in = input[7..].as_mut_ptr();
                            stream.avail_in = offered.min((input.len() - 7) as u32);
                            stream.next_out = first.as_mut_ptr();
                            stream.avail_out = capacity as u32;
                            assert_eq!(
                                unsafe { inflate(&mut stream, InflateFlush::Finish) },
                                ReturnCode::BufError
                            );
                            let copied = stream.total_out as usize;
                            assert_eq!(copied, capacity.min(offered as usize));
                            assert_eq!(stream.total_in as usize, 7 + copied);
                            assert_eq!(&first[..copied], &payload[..copied]);
                            assert!(first[copied..].iter().all(|&byte| byte == 0xa5));
                            let first_after_call = first.clone();
                            stream.next_in = input[7 + copied..].as_mut_ptr();
                            stream.avail_in = (input.len() - 7 - copied) as u32;
                            stream.next_out = last.as_mut_ptr();
                            stream.avail_out = last.len() as u32;
                            assert_eq!(
                                unsafe { inflate(&mut stream, InflateFlush::Finish) },
                                if corrupt {
                                    ReturnCode::DataError
                                } else {
                                    ReturnCode::StreamEnd
                                }
                            );
                            let remaining = length - copied;
                            assert_eq!(stream.total_in as usize, 11 + length);
                            assert_eq!(stream.total_out as usize, length);
                            assert_eq!(stream.adler, checksum as z_checksum);
                            assert_eq!(stream.avail_in, 3);
                            assert_eq!(stream.avail_out as usize, last.len() - remaining);
                            assert_eq!(stream.next_out, last[remaining..].as_mut_ptr());
                            let raw_end = unsafe { stream.as_partially_init().as_maybe_uninit() };
                            assert_eq!(end(raw_end), ReturnCode::Ok);
                            assert!(unsafe { (*raw_end.as_ptr()).state }.is_null());
                            assert_eq!(input, original_input);
                            assert_eq!(first, first_after_call);
                            assert_eq!(&last[..remaining], &payload[copied..]);
                            assert!(last[remaining..].iter().all(|&byte| byte == 0x5a));
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn zlib_stored_header_fragments_release_output_collection() {
        for length in [0usize, 1, 3, 32769, 65535] {
            let payload: Vec<u8> = (0..length).map(|index| (index % 251) as u8).collect();
            let (mut a, mut b) = (1u32, 0u32);
            for &byte in &payload {
                a = (a + u32::from(byte)) % 65521;
                b = (b + a) % 65521;
            }
            let checksum = (b << 16) | a;
            let schedules: &[&[(u32, usize)]] = &[
                &[],
                &[(0, 0), (u32::MAX, 0), (1, 1), (2, 2)],
                &[(0, 2), (u32::MAX, length + 3), (0, 1)],
                &[(1, 0), (2, 1), (0, 0), (u32::MAX, length)],
            ];
            for schedule in schedules {
                for corrupt in [false, true] {
                    let mut input = vec![0x78, 0x01, 0x01];
                    input.extend_from_slice(&(length as u16).to_le_bytes());
                    input.extend_from_slice(&(!(length as u16)).to_le_bytes());
                    input.extend_from_slice(&payload);
                    input.extend_from_slice(&(checksum ^ u32::from(corrupt)).to_be_bytes());
                    input.extend_from_slice(&[0x55, 0xaa, 0x33]);
                    let original_input = input.clone();
                    let calls: Vec<_> = schedule
                        .iter()
                        .copied()
                        .chain([(u32::MAX, length + 17)])
                        .collect();
                    let mut buffers: Vec<_> =
                        calls.iter().map(|&(_, cap)| vec![0xa5; cap]).collect();
                    let mut filled = vec![0usize; calls.len()];
                    let mut stream = InflateStream::new(InflateConfig { window_bits: 15 });
                    let mut header_output = [0xa5u8; 1];
                    let mut consumed = 0usize;
                    for amount in [0u32, 1, 0, 1, 0, 1, 1, 1, 1, 1] {
                        stream.next_in = input[consumed..].as_mut_ptr();
                        stream.avail_in = amount;
                        stream.next_out = header_output.as_mut_ptr();
                        stream.avail_out = 0;
                        assert_eq!(
                            unsafe { inflate(&mut stream, InflateFlush::Finish) },
                            ReturnCode::BufError
                        );
                        consumed += amount as usize;
                    }
                    assert_eq!(consumed, 7);
                    let mut completed = false;
                    for (index, &(offered, capacity)) in calls.iter().enumerate() {
                        let read = stream.total_in as usize;
                        let written = stream.total_out as usize;
                        stream.next_in = input[read..].as_mut_ptr();
                        stream.avail_in = offered.min((input.len() - read) as u32);
                        stream.next_out = buffers[index].as_mut_ptr();
                        stream.avail_out = capacity as u32;
                        let code = unsafe { inflate(&mut stream, InflateFlush::Finish) };
                        filled[index] = stream.total_out as usize - written;
                        assert_eq!(
                            &buffers[index][..filled[index]],
                            &payload[written..written + filled[index]]
                        );
                        assert!(buffers[index][filled[index]..]
                            .iter()
                            .all(|&byte| byte == 0xa5));
                        if matches!(code, ReturnCode::StreamEnd | ReturnCode::DataError) {
                            assert_eq!(
                                code,
                                if corrupt {
                                    ReturnCode::DataError
                                } else {
                                    ReturnCode::StreamEnd
                                }
                            );
                            completed = true;
                            break;
                        }
                        assert_eq!(code, ReturnCode::BufError);
                    }
                    assert!(completed);
                    assert_eq!(stream.total_in as usize, 11 + length);
                    assert_eq!(stream.total_out as usize, length);
                    assert_eq!(stream.adler, checksum as z_checksum);
                    let raw_end = unsafe { stream.as_partially_init().as_maybe_uninit() };
                    assert_eq!(end(raw_end), ReturnCode::Ok);
                    assert!(unsafe { (*raw_end.as_ptr()).state }.is_null());
                    assert_eq!(input, original_input);
                    let mut recovered = Vec::new();
                    for (buffer, count) in buffers.iter().zip(filled) {
                        recovered.extend_from_slice(&buffer[..count]);
                        assert!(buffer[count..].iter().all(|&byte| byte == 0xa5));
                    }
                    assert_eq!(recovered, payload);
                    assert_eq!(header_output, [0xa5]);
                }
            }
        }
    }

    #[test]
    fn zlib_stored_header_fragments_custom_allocator_lifecycle() {
        struct Backing {
            bytes: Vec<u8>,
            reject: bool,
            attempts: usize,
            releases: usize,
            returned: *mut core::ffi::c_void,
        }

        unsafe extern "C" fn allocate(
            opaque: *mut core::ffi::c_void,
            count: core::ffi::c_uint,
            size: core::ffi::c_uint,
        ) -> *mut core::ffi::c_void {
            let backing = unsafe { &mut *opaque.cast::<Backing>() };
            backing.attempts += 1;
            let Some(len) = (count as usize).checked_mul(size as usize) else {
                return core::ptr::null_mut();
            };
            if backing.reject || backing.attempts != 1 || len > backing.bytes.len() - 2 {
                return core::ptr::null_mut();
            }
            backing.returned = unsafe { backing.bytes.as_mut_ptr().add(1).cast() };
            backing.returned
        }

        unsafe extern "C" fn free(opaque: *mut core::ffi::c_void, ptr: *mut core::ffi::c_void) {
            let backing = unsafe { &mut *opaque.cast::<Backing>() };
            assert_eq!(ptr, backing.returned);
            backing.releases += 1;
        }

        for length in [0usize, 1, 32769, 65535] {
            let payload: Vec<u8> = (0..length).map(|index| (index % 251) as u8).collect();
            let (mut a, mut b) = (1u32, 0u32);
            for &byte in &payload {
                a = (a + u32::from(byte)) % 65521;
                b = (b + a) % 65521;
            }
            let checksum = (b << 16) | a;
            for reject in [false, true] {
                for corrupt in [false, true] {
                    let mut input = vec![0x78, 0x01, 0x01];
                    input.extend_from_slice(&(length as u16).to_le_bytes());
                    input.extend_from_slice(&(!(length as u16)).to_le_bytes());
                    input.extend_from_slice(&payload);
                    input.extend_from_slice(&(checksum ^ u32::from(corrupt)).to_be_bytes());
                    input.extend_from_slice(&[0x55, 0xaa, 0x33]);
                    let original_input = input.clone();
                    let mut output = vec![0xa5; length + 17];
                    let mut backing = Backing {
                        bytes: vec![0xa5; InflateAllocOffsets::new().total_size + 128],
                        reject,
                        attempts: 0,
                        releases: 0,
                        returned: core::ptr::null_mut(),
                    };
                    let mut raw = z_stream {
                        zalloc: Some(allocate),
                        zfree: Some(free),
                        opaque: (&mut backing as *mut Backing).cast(),
                        ..z_stream::default()
                    };
                    let code = init(&mut raw, InflateConfig { window_bits: 15 });
                    if reject {
                        assert_eq!(code, ReturnCode::MemError);
                        assert!(raw.state.is_null());
                        assert!(backing.bytes.iter().all(|&byte| byte == 0xa5));
                        assert!(output.iter().all(|&byte| byte == 0xa5));
                    } else {
                        assert_eq!(code, ReturnCode::Ok);
                        let state_address = raw.state as usize;
                        let backing_start = backing.bytes.as_ptr() as usize;
                        assert!(state_address > backing_start);
                        assert!(
                            state_address + core::mem::size_of::<State>()
                                < backing_start + backing.bytes.len()
                        );
                        let stream = unsafe { InflateStream::from_stream_mut(&mut raw) }.unwrap();
                        let allocation = (
                            stream.state.allocation_start,
                            stream.state.total_allocation_size,
                        );
                        assert_eq!(allocation.1, InflateAllocOffsets::new().total_size);
                        assert!(state_address >= allocation.0 as usize);
                        assert!(
                            state_address + core::mem::size_of::<State>()
                                <= allocation.0 as usize + allocation.1
                        );
                        let mut consumed = 0usize;
                        for amount in [0u32, 1, 1, 0, 1, 2, 2] {
                            stream.next_in = input[consumed..].as_mut_ptr();
                            stream.avail_in = amount;
                            stream.next_out = output.as_mut_ptr();
                            stream.avail_out = 0;
                            assert_eq!(
                                unsafe { inflate(stream, InflateFlush::Finish) },
                                ReturnCode::BufError
                            );
                            assert_eq!(core::ptr::from_ref(&*stream.state) as usize, state_address);
                            assert_eq!(
                                (
                                    stream.state.allocation_start,
                                    stream.state.total_allocation_size
                                ),
                                allocation
                            );
                            consumed += amount as usize;
                        }
                        assert_eq!(consumed, 7);
                        stream.next_in = input[7..].as_mut_ptr();
                        stream.avail_in = (input.len() - 7) as u32;
                        stream.next_out = output.as_mut_ptr();
                        stream.avail_out = output.len() as u32;
                        assert_eq!(
                            unsafe { inflate(stream, InflateFlush::Finish) },
                            if corrupt {
                                ReturnCode::DataError
                            } else {
                                ReturnCode::StreamEnd
                            }
                        );
                        assert_eq!(stream.total_in as usize, 11 + length);
                        assert_eq!(stream.total_out as usize, length);
                        assert_eq!(stream.adler, checksum as z_checksum);
                        assert_eq!((stream.avail_in, stream.avail_out), (3, 17));
                        assert_eq!(core::ptr::from_ref(&*stream.state) as usize, state_address);
                        assert_eq!(
                            (
                                stream.state.allocation_start,
                                stream.state.total_allocation_size
                            ),
                            allocation
                        );
                        let raw_end = unsafe { stream.as_partially_init().as_maybe_uninit() };
                        assert_eq!(end(raw_end), ReturnCode::Ok);
                        assert!(unsafe { (*raw_end.as_ptr()).state }.is_null());
                        assert_eq!(&output[..length], payload);
                        assert!(output[length..].iter().all(|&byte| byte == 0xa5));
                    }
                    assert_eq!(input, original_input);
                    assert_eq!(backing.attempts, 1);
                    assert_eq!(backing.releases, usize::from(!reject));
                    assert_eq!(backing.bytes[0], 0xa5);
                    assert_eq!(backing.bytes[backing.bytes.len() - 1], 0xa5);
                }
            }
        }
    }

    #[test]
    fn zlib_rejected_headers_preserve_output_and_accounting() {
        let mut covered = [false; 3];
        for word in 0..=u16::MAX {
            let [cmf, flags] = word.to_le_bytes();
            let (category, message, cached) = if (u16::from(cmf) * 256 + u16::from(flags)) % 31 != 0
            {
                (0, "incorrect header check", 16)
            } else if cmf & 15 != 8 {
                (1, "unknown compression method", 16)
            } else if cmf >> 4 > 7 {
                (2, "invalid window size", 12)
            } else {
                continue;
            };
            covered[category] = true;
            for capacity in [0, 9] {
                let mut input = [cmf, flags, 0x55, 0xaa, 0x33];
                let original_input = input;
                let mut output = [0xa5; 9];
                let mut raw = z_stream::default();
                assert_eq!(
                    init(&mut raw, InflateConfig { window_bits: 15 }),
                    ReturnCode::Ok
                );
                let stream = unsafe { InflateStream::from_stream_mut(&mut raw) }.unwrap();
                let allocation = (
                    stream.state.allocation_start,
                    stream.state.total_allocation_size,
                );
                stream.next_in = input.as_mut_ptr();
                stream.avail_in = input.len() as u32;
                stream.next_out = output.as_mut_ptr();
                stream.avail_out = capacity;
                assert_eq!(
                    unsafe { inflate(stream, InflateFlush::Finish) },
                    ReturnCode::DataError,
                    "header {word:04x}, capacity {capacity}"
                );
                assert!(matches!(stream.state.mode, Mode::Bad));
                assert_eq!(stream.total_in, 2);
                assert_eq!(stream.total_out, 0);
                assert_eq!(stream.state.total, 0);
                assert_eq!(stream.next_in, input[2..].as_mut_ptr());
                assert_eq!(stream.avail_in, 3);
                assert_eq!(stream.next_out, output.as_mut_ptr());
                assert_eq!(stream.avail_out, capacity);
                assert_eq!(stream.adler, 1);
                assert_eq!(stream.data_type, cached);
                assert_eq!(
                    unsafe { core::ffi::CStr::from_ptr(stream.msg) }.to_bytes(),
                    message.as_bytes()
                );
                assert_eq!(
                    (
                        stream.state.allocation_start,
                        stream.state.total_allocation_size
                    ),
                    allocation
                );
                let raw_end = unsafe { stream.as_partially_init().as_maybe_uninit() };
                assert_eq!(end(raw_end), ReturnCode::Ok);
                assert!(unsafe { (*raw_end.as_ptr()).state }.is_null());
                assert_eq!(input, original_input);
                assert_eq!(output, [0xa5; 9]);
            }
        }
        assert!(covered.into_iter().all(|seen| seen));
    }

    #[test]
    fn zlib_bad_state_resupply_preserves_buffers_and_counters() {
        for header in [[0x78, 0x00], [0x00, 0x00], [0x88, 0x1c]] {
            let mut input = header;
            let mut first_output = [0xa5; 1];
            let mut retry_input = [9, 8, 7, 6];
            let mut retry_output = [0xb6; 19];
            let mut raw = z_stream::default();
            assert_eq!(
                init(&mut raw, InflateConfig { window_bits: 15 }),
                ReturnCode::Ok
            );
            let stream = unsafe { InflateStream::from_stream_mut(&mut raw) }.unwrap();
            stream.next_in = input.as_mut_ptr();
            stream.avail_in = input.len() as u32;
            stream.next_out = first_output.as_mut_ptr();
            stream.avail_out = first_output.len() as u32;
            assert_eq!(
                unsafe { inflate(stream, InflateFlush::Finish) },
                ReturnCode::DataError
            );
            let data_type = stream.data_type;
            let original_message = unsafe { core::ffi::CStr::from_ptr(stream.msg) }
                .to_bytes()
                .to_vec();
            let allocation = (
                stream.state.allocation_start,
                stream.state.total_allocation_size,
            );
            for flush in [InflateFlush::NoFlush, InflateFlush::Finish] {
                for offered in [0, retry_input.len() as u32] {
                    for capacity in [0, retry_output.len() as u32] {
                        stream.next_in = retry_input.as_mut_ptr();
                        stream.avail_in = offered;
                        stream.next_out = retry_output.as_mut_ptr();
                        stream.avail_out = capacity;
                        assert_eq!(unsafe { inflate(stream, flush) }, ReturnCode::DataError);
                        assert!(matches!(stream.state.mode, Mode::Bad));
                        assert_eq!(stream.total_in, 2);
                        assert_eq!(stream.total_out, 0);
                        assert_eq!(stream.state.total, 0);
                        assert_eq!(stream.adler, 1);
                        assert_eq!(stream.data_type, data_type);
                        assert_eq!(stream.next_in, retry_input.as_mut_ptr());
                        assert_eq!(stream.avail_in, offered);
                        assert_eq!(stream.next_out, retry_output.as_mut_ptr());
                        assert_eq!(stream.avail_out, capacity);
                        assert!(!stream.msg.is_null());
                        assert_eq!(
                            unsafe { core::ffi::CStr::from_ptr(stream.msg) }.to_bytes(),
                            original_message.as_slice()
                        );
                        assert_eq!(
                            (
                                stream.state.allocation_start,
                                stream.state.total_allocation_size
                            ),
                            allocation
                        );
                    }
                }
            }
            let raw_end = unsafe { stream.as_partially_init().as_maybe_uninit() };
            assert_eq!(end(raw_end), ReturnCode::Ok);
            assert!(unsafe { (*raw_end.as_ptr()).state }.is_null());
            assert_eq!(input, header);
            assert_eq!(first_output, [0xa5; 1]);
            assert_eq!(retry_input, [9, 8, 7, 6]);
            assert_eq!(retry_output, [0xb6; 19]);
        }
    }

    #[test]
    fn zlib_stored_complete_call_checks_bytes_metadata_and_trailer() {
        for length in [0usize, 1, 31, 255, 256, 16379, 65535] {
            let payload: Vec<u8> = (0..length).map(|index| (index % 251) as u8).collect();
            let (mut a, mut b) = (1u32, 0u32);
            for &byte in &payload {
                a = (a + u32::from(byte)) % 65521;
                b = (b + a) % 65521;
            }
            let checksum = (b << 16) | a;
            for corrupt in [false, true] {
                let mut input = vec![0x78, 0x01, 0x01];
                input.extend_from_slice(&(length as u16).to_le_bytes());
                input.extend_from_slice(&(!(length as u16)).to_le_bytes());
                input.extend_from_slice(&payload);
                input.extend_from_slice(&(checksum ^ u32::from(corrupt)).to_be_bytes());
                let member_length = input.len();
                input.extend_from_slice(&[0x55, 0xaa, 0x33]);
                let mut output = vec![0xa5; length + 17];
                let mut stream = InflateStream::new(InflateConfig { window_bits: 15 });
                stream.next_in = input.as_mut_ptr();
                stream.avail_in = input.len() as u32;
                stream.next_out = output.as_mut_ptr();
                stream.avail_out = output.len() as u32;
                assert_eq!(
                    unsafe { inflate(&mut stream, InflateFlush::Finish) },
                    if corrupt {
                        ReturnCode::DataError
                    } else {
                        ReturnCode::StreamEnd
                    }
                );
                assert_eq!(&output[..length], payload);
                assert!(output[length..].iter().all(|byte| *byte == 0xa5));
                assert_eq!(stream.total_in as usize, member_length);
                assert_eq!(stream.total_out as usize, length);
                assert_eq!(stream.avail_in, 3);
                assert_eq!(stream.avail_out, 17);
                assert_eq!(stream.next_in, input[member_length..].as_mut_ptr());
                assert_eq!(stream.next_out, output[length..].as_mut_ptr());
                assert_eq!(stream.adler, checksum as z_checksum);
                assert_eq!(stream.data_type, if corrupt { 96 } else { 64 });
                assert!(if corrupt {
                    matches!(stream.state.mode, Mode::Bad)
                } else {
                    matches!(stream.state.mode, Mode::Done)
                });
                assert_eq!(stream.msg.is_null(), !corrupt);
                end(unsafe { stream.as_partially_init().as_maybe_uninit() });

                output.fill(0xa5);
                let mut next_in = input.as_mut_ptr();
                let mut avail_in = input.len() as u32;
                let mut next_out = output.as_mut_ptr();
                let mut avail_out = output.len() as u32;
                let mut total_in = 0;
                let mut total_out = 0;
                let mut message = core::ptr::null_mut();
                let mut adler = 0;
                {
                    let mut state =
                        State::new_with_crc(&[], Writer::new(&mut output), Crc32Fold::default());
                    assert_eq!(state.configure_reset_window(15), Ok(()));
                    assert_eq!(
                        state.reset_keep_fields(
                            &mut total_in,
                            &mut total_out,
                            &mut message,
                            &mut adler
                        ),
                        ReturnCode::Ok
                    );
                    // The input remains initialized and live throughout the composed call.
                    unsafe {
                        state.prepare_call_input(input.as_ptr(), input.len(), InflateFlush::Finish);
                    }
                    assert!(state.bit_reader.need_bits(16).is_ok());
                    assert_eq!(state.start_zlib_header(), Ok(false));
                    state.publish_dispatch(Mode::TypeDo, ReturnCode::Ok);
                    assert!(matches!(
                        state.advance_block_type(),
                        type_dispatch::TypeAction::Advance {
                            next: Mode::Stored,
                            last: true
                        }
                    ));
                    assert!(matches!(
                        state.advance_stored(Mode::Stored),
                        stored_dispatch::StoredAction::Advance(Mode::CopyBlock)
                    ));
                    assert!(matches!(
                        state.advance_stored(Mode::CopyBlock),
                        stored_dispatch::StoredAction::Advance(Mode::Type)
                    ));
                    assert!(matches!(
                        state.advance_block_type(),
                        type_dispatch::TypeAction::Advance {
                            next: Mode::Check,
                            last: true
                        }
                    ));
                    state.publish_dispatch(Mode::Check, ReturnCode::Ok);
                    let code = state.finish_zlib_trailer();
                    let (consumed, written) = state.settle_adler_output(
                        &mut next_in,
                        &mut avail_in,
                        &mut total_in,
                        &mut next_out,
                        &mut avail_out,
                        &mut total_out,
                        &mut adler,
                    );
                    assert_eq!(
                        stream_accounting::finish_code(code, state.flush, consumed, written),
                        if corrupt {
                            ReturnCode::DataError
                        } else {
                            ReturnCode::StreamEnd
                        }
                    );
                    assert_eq!(state.decoding_state(), if corrupt { 96 } else { 64 });
                    assert!(if corrupt {
                        matches!(state.mode, Mode::Bad)
                    } else {
                        matches!(state.mode, Mode::Done)
                    });
                    assert_eq!(
                        state.error_message,
                        if corrupt {
                            Some("incorrect data check\0")
                        } else {
                            None
                        }
                    );
                }
                assert_eq!(&output[..length], payload);
                assert!(output[length..].iter().all(|byte| *byte == 0xa5));
                assert_eq!(
                    (total_in as usize, total_out as usize),
                    (member_length, length)
                );
                assert_eq!((avail_in, avail_out), (3, 17));
                assert_eq!(next_in, input[member_length..].as_mut_ptr());
                assert_eq!(next_out, output[length..].as_mut_ptr());
                assert_eq!(adler, checksum as z_checksum);
            }
        }
    }

    #[test]
    fn back_init_rejects_invalid_widths_before_shift_and_preserves_stream() {
        let mut bytes = [0xa5u8; 256];
        let mut raw = z_stream {
            msg: bytes.as_mut_ptr().cast(),
            total_in: 17,
            total_out: 23,
            ..z_stream::default()
        };
        let message = raw.msg;
        for bits in [i32::MIN, -16, -1, 0, 7, 16, 32, 64, i32::MAX] {
            let window = unsafe { Window::from_raw_parts(bytes.as_mut_ptr(), bytes.len()) };
            assert_eq!(
                back_init(&mut raw, InflateConfig { window_bits: bits }, window),
                ReturnCode::StreamError,
                "{bits}"
            );
            assert!(raw.state.is_null());
            assert_eq!(raw.msg, message);
            assert_eq!((raw.total_in, raw.total_out), (17, 23));
            assert!(bytes.iter().all(|byte| *byte == 0xa5));
        }
    }

    #[test]
    fn back_init_accepts_all_window_widths_and_retains_caller_storage() {
        for bits in 8..=15 {
            let size = 1usize << bits;
            let mut bytes = vec![0xa5u8; size + 2];
            let mut raw = z_stream::default();
            let window = unsafe { Window::from_raw_parts(bytes.as_mut_ptr().add(1), size) };
            assert_eq!(
                back_init(&mut raw, InflateConfig { window_bits: bits }, window),
                ReturnCode::Ok
            );
            let stream = unsafe { InflateStream::from_stream_mut(&mut raw) }.unwrap();
            assert_eq!(stream.state.wbits, bits as u8);
            assert_eq!(stream.state.window.buffer_size(), size);
            unsafe { back_end(stream.as_partially_init().as_maybe_uninit()) };
            assert!(raw.state.is_null());
            assert!(bytes.iter().all(|byte| *byte == 0xa5));
        }
    }

    #[test]
    fn dictionary_acceptance_preserves_rejection_state_and_checksum() {
        let mut stream = InflateStream::new(InflateConfig { window_bits: -15 });
        assert_eq!(set_dictionary(&mut stream, &[9, 8, 7]), ReturnCode::Ok);
        stream.state.flags = Flags(0xa5);
        stream.state.checksum = 0x091e_01de;
        stream.adler = 0x1234;
        stream.total_in = 17;
        stream.total_out = 23;
        for (wrap, mode, bytes, expected) in [
            (5, Mode::Head, &b"123456789"[..], ReturnCode::StreamError),
            (6, Mode::Len, &b"123456789"[..], ReturnCode::StreamError),
            (5, Mode::Dict, &b"incorrect"[..], ReturnCode::DataError),
            (0, Mode::Dict, &b"incorrect"[..], ReturnCode::DataError),
            (5, Mode::Dict, &b"123456789"[..], ReturnCode::Ok),
            (0, Mode::Head, &b"raw"[..], ReturnCode::Ok),
        ] {
            stream.state.wrap = wrap;
            stream.state.mode = mode;
            let before = stream.state.window.as_slice().to_vec();
            let flags = stream.state.flags.0;
            assert_eq!(set_dictionary(&mut stream, bytes), expected);
            assert_eq!(stream.state.mode as u8, mode as u8);
            assert_eq!(stream.state.wrap, wrap);
            assert_eq!(stream.state.checksum, 0x091e_01de);
            assert_eq!(
                (stream.adler, stream.total_in, stream.total_out),
                (0x1234, 17, 23)
            );
            let mut history = vec![0; stream.state.window.have()];
            unsafe { get_dictionary(&stream, history.as_mut_ptr()) };
            if expected == ReturnCode::Ok {
                assert_eq!(history, [before.as_slice(), bytes].concat());
                assert_eq!(stream.state.flags.0, flags | Flags::HAVE_DICT.0);
            } else {
                assert_eq!(history, before);
                assert_eq!(stream.state.flags.0, flags);
            }
        }
        end(unsafe { stream.as_partially_init().as_maybe_uninit() });
    }

    #[test]
    fn get_dictionary_copies_wrapped_history_to_uninitialized_output() {
        let mut stream = InflateStream::new(InflateConfig { window_bits: -15 });
        for bytes in [&[][..], &[1, 2, 3][..], &[9; 32768][..], &[4, 5][..]] {
            assert_eq!(set_dictionary(&mut stream, bytes), ReturnCode::Ok);
            let have = unsafe { get_dictionary(&stream, core::ptr::null_mut()) };
            let mut output = vec![core::mem::MaybeUninit::uninit(); have + 1];
            output[have].write(0xa5);
            assert_eq!(
                unsafe { get_dictionary(&stream, output.as_mut_ptr().cast()) },
                have
            );
            let expected = match bytes.len() {
                0 => Vec::new(),
                3 => vec![1, 2, 3],
                32768 => vec![9; 32768],
                2 => {
                    let mut expected = vec![9; 32766];
                    expected.extend_from_slice(&[4, 5]);
                    expected
                }
                _ => unreachable!(),
            };
            let actual: Vec<u8> = output[..have]
                .iter()
                .map(|cell| unsafe { cell.assume_init() })
                .collect();
            assert_eq!(actual, expected);
            assert_eq!(unsafe { output[have].assume_init() }, 0xa5);
        }
        end(unsafe { stream.as_partially_init().as_maybe_uninit() });
    }

    #[test]
    fn reset_config_rejection_preserves_state_and_extreme_inputs() {
        let mut raw = z_stream::default();
        assert_eq!(init(&mut raw, InflateConfig::default()), ReturnCode::Ok);
        let stream = unsafe { InflateStream::from_stream_mut(&mut raw) }.unwrap();
        for bits in (-65..=80).chain([i32::MIN, i32::MIN + 1, i32::MAX - 1, i32::MAX]) {
            stream.state.window.clear();
            stream
                .state
                .window
                .extend(&[9, 8, 7], 0, false, &mut 1, &mut Crc32Fold::new());
            stream.state.wrap = 6;
            stream.state.wbits = 13;
            stream.state.error_message = Some("old error");
            stream.state.mode = Mode::Bad;
            stream.state.flags = Flags(0xff);
            stream.state.bit_reader = BitReader::new(&[1, 2]);
            assert!(stream.state.bit_reader.prime_request(5, 23));
            stream.total_in = 17;
            stream.total_out = 29;
            stream.state.total = 29;
            stream.adler = 42;
            let result = reset_with_config(stream, InflateConfig { window_bits: bits });
            let accepted = matches!(bits, -15..=-8 | 0 | 8..=16 | 24..=32 | 40..=47);
            assert_eq!(
                result,
                if accepted {
                    ReturnCode::Ok
                } else {
                    ReturnCode::StreamError
                },
                "{bits}"
            );
            if accepted {
                let expected_wrap = if bits < 0 { 0 } else { (bits / 16 + 5) as u8 };
                assert_eq!(
                    (stream.state.wrap, stream.state.wbits),
                    (
                        expected_wrap,
                        if bits < 0 {
                            -bits as u8
                        } else {
                            (bits % 16) as u8
                        }
                    )
                );
                assert_eq!(
                    (stream.total_in, stream.total_out, stream.state.total),
                    (0, 0, 0)
                );
                assert!(matches!(stream.state.mode, Mode::Head));
                assert_eq!(stream.state.flags.0, 0xfc);
                assert_eq!(stream.state.error_message, None);
                assert_eq!(
                    (stream.state.window.have(), stream.state.window.next()),
                    (0, 0)
                );
                assert_eq!(
                    stream.adler,
                    if expected_wrap == 0 {
                        42
                    } else {
                        (expected_wrap & 1) as _
                    }
                );
                assert_eq!(
                    (
                        stream.state.bit_reader.hold(),
                        stream.state.bit_reader.bits_in_buffer(),
                        stream.state.bit_reader.bytes_remaining()
                    ),
                    (0, 0, 0)
                );
            } else {
                assert_eq!((stream.state.wrap, stream.state.wbits), (6, 13));
                assert_eq!(
                    (stream.total_in, stream.total_out, stream.state.total),
                    (17, 29, 29)
                );
                assert!(matches!(stream.state.mode, Mode::Bad));
                assert_eq!(stream.state.flags.0, 0xff);
                assert_eq!(stream.state.error_message, Some("old error"));
                assert_eq!(
                    (stream.state.window.have(), stream.state.window.next()),
                    (3, 3)
                );
                assert_eq!(stream.state.window.as_slice(), &[9, 8, 7]);
                assert_eq!(stream.adler, 42);
                assert_eq!(
                    (
                        stream.state.bit_reader.hold(),
                        stream.state.bit_reader.bits_in_buffer(),
                        stream.state.bit_reader.bytes_remaining()
                    ),
                    (23, 5, 2)
                );
            }
        }
        end(unsafe { stream.as_partially_init().as_maybe_uninit() });
    }

    #[test]
    fn reset_and_reset_keep_preserve_unrelated_state_and_storage() {
        for keep in [false, true] {
            for wrap in [0, 1, 6, 7, 255] {
                let mut raw = z_stream::default();
                assert_eq!(init(&mut raw, InflateConfig::default()), ReturnCode::Ok);
                let mut header = gz_header::default();
                let stream = unsafe { InflateStream::from_stream_mut(&mut raw) }.unwrap();
                stream
                    .state
                    .window
                    .extend(&[9, 8, 7], 0, false, &mut 1, &mut Crc32Fold::new());
                let pointer = stream.state.window.as_ptr();
                stream.state.error_message = Some("old error");
                stream.state.head = Some(&mut header);
                stream.state.wrap = wrap;
                stream.state.wbits = 13;
                stream.state.flags = Flags(0xfb);
                stream.state.next = 19;
                stream.state.len_table = Table {
                    codes: Codes::Len,
                    bits: 9,
                };
                stream.state.dist_table = Table {
                    codes: Codes::Dist,
                    bits: 6,
                };
                stream.state.checksum = 71;
                stream.state.gzip_flags = 33;
                stream.state.dmax = 256;
                stream.state.back = 5;
                stream.state.length = 123;
                stream.state.offset = 77;
                stream.state.have = 31;
                stream.state.lens[0] = 9;
                stream.total_in = 91;
                stream.total_out = 37;
                stream.state.total = 37;
                stream.adler = 42;
                stream.msg = c"error".as_ptr().cast_mut();
                assert!(stream.state.bit_reader.prime_request(16, 65535));
                let io = (
                    stream.next_in,
                    stream.avail_in,
                    stream.next_out,
                    stream.avail_out,
                );
                assert_eq!(
                    if keep {
                        reset_keep(stream)
                    } else {
                        reset(stream)
                    },
                    ReturnCode::Ok
                );
                assert_eq!(
                    (
                        stream.next_in,
                        stream.avail_in,
                        stream.next_out,
                        stream.avail_out
                    ),
                    io
                );
                assert_eq!(
                    (stream.total_in, stream.total_out, stream.state.total),
                    (0, 0, 0)
                );
                assert!(stream.msg.is_null());
                assert_eq!(stream.adler, if wrap == 0 { 42 } else { (wrap & 1) as _ });
                assert_eq!((stream.state.wrap, stream.state.wbits), (wrap, 13));
                assert!(matches!(stream.state.mode, Mode::Head));
                assert_eq!(stream.state.next, 0);
                assert!(matches!(stream.state.len_table.codes, Codes::Fixed));
                assert!(matches!(stream.state.dist_table.codes, Codes::Fixed));
                assert_eq!(
                    (stream.state.len_table.bits, stream.state.dist_table.bits),
                    (0, 0)
                );
                assert_eq!(stream.state.flags.0, 0xfc);
                assert_eq!(
                    (
                        stream.state.checksum,
                        stream.state.gzip_flags,
                        stream.state.dmax
                    ),
                    (1, -1, 32768)
                );
                assert!(stream.state.head.is_none());
                assert_eq!(stream.state.back, usize::MAX);
                assert_eq!(
                    (
                        stream.state.length,
                        stream.state.offset,
                        stream.state.have,
                        stream.state.lens[0]
                    ),
                    (123, 77, 31, 9)
                );
                assert_eq!(
                    (
                        stream.state.bit_reader.hold(),
                        stream.state.bit_reader.bits_in_buffer(),
                        stream.state.bit_reader.bytes_remaining()
                    ),
                    (0, 0, 0)
                );
                assert_eq!(stream.state.window.as_ptr(), pointer);
                assert_eq!(
                    unsafe { core::slice::from_raw_parts(pointer, 3) },
                    &[9, 8, 7]
                );
                assert_eq!(
                    (stream.state.window.have(), stream.state.window.next()),
                    if keep { (3, 3) } else { (0, 0) }
                );
                assert_eq!(
                    stream.state.error_message,
                    if keep { Some("old error") } else { None }
                );
                end(unsafe { stream.as_partially_init().as_maybe_uninit() });
            }
        }
    }

    #[test]
    fn init_initializes_window_with_nonzero_custom_allocation() {
        struct Backing {
            bytes: Vec<u8>,
            allocated: bool,
            freed: bool,
        }

        unsafe extern "C" fn allocate(
            opaque: *mut core::ffi::c_void,
            count: core::ffi::c_uint,
            size: core::ffi::c_uint,
        ) -> *mut core::ffi::c_void {
            let backing = unsafe { &mut *opaque.cast::<Backing>() };
            let Some(len) = (count as usize).checked_mul(size as usize) else {
                return core::ptr::null_mut();
            };
            if backing.allocated || len > backing.bytes.len() - 2 {
                return core::ptr::null_mut();
            }
            backing.allocated = true;
            unsafe { backing.bytes.as_mut_ptr().add(1).cast() }
        }

        unsafe extern "C" fn free(opaque: *mut core::ffi::c_void, _ptr: *mut core::ffi::c_void) {
            let backing = unsafe { &mut *opaque.cast::<Backing>() };
            backing.freed = true;
        }

        for window_bits in [-15, 15, 31] {
            let mut backing = Backing {
                bytes: vec![0xa5; InflateAllocOffsets::new().total_size + 128],
                allocated: false,
                freed: false,
            };
            let mut raw = z_stream {
                zalloc: Some(allocate),
                zfree: Some(free),
                opaque: (&mut backing as *mut Backing).cast(),
                ..z_stream::default()
            };
            assert_eq!(
                init(&mut raw, InflateConfig { window_bits }),
                ReturnCode::Ok
            );
            let stream = unsafe { InflateStream::from_stream_mut(&mut raw) }.unwrap();
            let window = &stream.state.window;
            // The test callback initializes even the padding, so this read is valid before the fix.
            let bytes = unsafe {
                core::slice::from_raw_parts(window.as_ptr(), window.size() + Window::padding())
            };
            let initialized = bytes.iter().all(|&byte| byte == 0);
            assert_eq!((window.have(), window.next()), (0, 0));
            end(unsafe { stream.as_partially_init().as_maybe_uninit() });
            assert!(backing.freed);
            assert_eq!(backing.bytes[0], 0xa5);
            assert_eq!(backing.bytes[backing.bytes.len() - 1], 0xa5);
            assert!(initialized);
        }
    }

    #[test]
    fn payload_child_dynamic_splits_and_null_retries_preserve_progress() {
        fn append(input: &mut Vec<u8>, position: &mut usize, value: u16, width: usize) {
            for bit in 0..width {
                if *position % 8 == 0 {
                    input.push(0);
                }
                input[*position / 8] |= (((value >> bit) & 1) as u8) << (*position % 8);
                *position += 1;
            }
        }

        for prefix in [28usize, 30] {
            let mut input = Vec::new();
            let mut position = 0;
            append(&mut input, &mut position, 5, 3);
            append(&mut input, &mut position, 1, 5);
            append(&mut input, &mut position, 10, 5);
            append(&mut input, &mut position, 15, 4);
            // A complete four-bit code-length alphabet for symbols 0..15.
            for index in 0..19 {
                append(&mut input, &mut position, if index < 3 { 0 } else { 4 }, 3);
            }
            // Literal chain: A..J have lengths 1..10; EOB and length 3 have 11.
            for symbol in 0..258 {
                let length: u16 = match symbol {
                    65..=74 => symbol - 64,
                    256..=257 => 11,
                    _ => 0,
                };
                append(&mut input, &mut position, length.reverse_bits() >> 12, 4);
            }
            // Distance chain: lengths 1..9,10,10, hence a child below root 9.
            for symbol in 0u16..11 {
                let length = (symbol + 1).min(10);
                append(&mut input, &mut position, length.reverse_bits() >> 12, 4);
            }
            let header_bits = position;
            for _ in 0..prefix {
                append(&mut input, &mut position, 0, 1);
            }
            append(&mut input, &mut position, 0x1ff, 10); // J
            append(&mut input, &mut position, 0x7ff, 11); // length 3
            append(&mut input, &mut position, 0x1ff, 10); // distance symbol 9
            append(&mut input, &mut position, 0, 3); // distance 25
            append(&mut input, &mut position, 0x3ff, 11); // EOB
            let literal_boundary = header_bits + prefix + 10 + 10;
            let distance_boundary = header_bits + prefix + 10 + 11 + 9;
            let child_boundary = if prefix == 28 {
                distance_boundary
            } else {
                literal_boundary
            };
            assert_eq!(child_boundary % 8, 0);

            for split in 1..input.len() {
                let mut output = [0xa5; 36];
                let mut stream = InflateStream::new(InflateConfig { window_bits: -15 });
                stream.next_in = input.as_ptr().cast_mut();
                stream.avail_in = split as u32;
                stream.next_out = output.as_mut_ptr();
                stream.avail_out = output.len() as u32;
                // SAFETY: all nonempty input and output buffers remain live.
                assert_eq!(
                    unsafe { inflate(&mut stream, InflateFlush::NoFlush) },
                    ReturnCode::Ok
                );
                assert_eq!(stream.total_in as usize, split);
                if split * 8 == child_boundary {
                    assert_eq!(
                        (stream.state.len_table.bits, stream.state.dist_table.bits),
                        (10, 9)
                    );
                    if prefix == 28 {
                        assert!(matches!(stream.state.mode, Mode::Dist));
                        assert_eq!(stream.state.bit_reader.bits_in_buffer(), 9);
                    } else {
                        assert!(matches!(stream.state.mode, Mode::Len));
                        assert_eq!(stream.state.bit_reader.bits_in_buffer(), 10);
                    }
                }
                let before = (
                    stream.total_in,
                    stream.total_out,
                    stream.state.bit_reader.hold(),
                    stream.state.bit_reader.bits_in_buffer(),
                    stream.state.mode as u8,
                    stream.state.back,
                );
                stream.next_in = core::ptr::null_mut();
                stream.avail_in = 0;
                // SAFETY: empty input permits null; the output buffer remains live.
                assert_eq!(
                    unsafe { inflate(&mut stream, InflateFlush::NoFlush) },
                    ReturnCode::BufError
                );
                assert_eq!(
                    (
                        stream.total_in,
                        stream.total_out,
                        stream.state.bit_reader.hold(),
                        stream.state.bit_reader.bits_in_buffer(),
                        stream.state.mode as u8,
                        stream.state.back,
                    ),
                    before
                );
                stream.next_in = input[split..].as_ptr().cast_mut();
                stream.avail_in = (input.len() - split) as u32;
                // SAFETY: the remaining input and output buffers remain live.
                assert_eq!(
                    unsafe { inflate(&mut stream, InflateFlush::NoFlush) },
                    ReturnCode::StreamEnd
                );
                assert_eq!(
                    (stream.total_in as usize, stream.total_out as usize),
                    (input.len(), prefix + 4)
                );
                assert!(output[..prefix].iter().all(|byte| *byte == b'A'));
                assert_eq!(&output[prefix..prefix + 4], b"JAAA");
                assert!(output[prefix + 4..].iter().all(|byte| *byte == 0xa5));
                end(unsafe { stream.as_partially_init().as_maybe_uninit() });
            }
        }
    }

    #[test]
    fn payload_root_fixed_splits_and_null_retries_preserve_progress() {
        for (input, output_len) in [
            (&[0x73u8, 0x04, 0x00][..], 1usize),
            (&[0x73u8, 0xc4, 0x02, 0x00][..], 20usize),
        ] {
            for split in 1..input.len() {
                let mut output = [0xa5; 21];
                let mut stream = InflateStream::new(InflateConfig { window_bits: -15 });
                stream.next_in = input.as_ptr().cast_mut();
                stream.avail_in = split as u32;
                stream.next_out = output.as_mut_ptr();
                stream.avail_out = output.len() as u32;
                // SAFETY: all nonempty input and output buffers remain live.
                assert_eq!(
                    unsafe { inflate(&mut stream, InflateFlush::NoFlush) },
                    ReturnCode::Ok
                );
                assert_eq!(stream.total_in as usize, split);
                let before = (
                    stream.total_in,
                    stream.total_out,
                    stream.state.bit_reader.hold(),
                    stream.state.bit_reader.bits_in_buffer(),
                    stream.state.mode as u8,
                );
                stream.next_in = core::ptr::null_mut();
                stream.avail_in = 0;
                // SAFETY: empty input permits null; the output buffer is still live.
                assert_eq!(
                    unsafe { inflate(&mut stream, InflateFlush::NoFlush) },
                    ReturnCode::BufError
                );
                assert_eq!(
                    (
                        stream.total_in,
                        stream.total_out,
                        stream.state.bit_reader.hold(),
                        stream.state.bit_reader.bits_in_buffer(),
                        stream.state.mode as u8,
                    ),
                    before
                );
                stream.next_in = input[split..].as_ptr().cast_mut();
                stream.avail_in = (input.len() - split) as u32;
                // SAFETY: the remaining input and output buffers remain live.
                assert_eq!(
                    unsafe { inflate(&mut stream, InflateFlush::NoFlush) },
                    ReturnCode::StreamEnd
                );
                assert_eq!(
                    (stream.total_in as usize, stream.total_out as usize),
                    (input.len(), output_len)
                );
                assert!(output[..output_len].iter().all(|byte| *byte == b'A'));
                assert!(output[output_len..].iter().all(|byte| *byte == 0xa5));
                end(unsafe { stream.as_partially_init().as_maybe_uninit() });
            }
        }
    }

    #[test]
    fn header_table_installation_preserves_error_order_and_trees_boundary() {
        for (invalid_literals, invalid_distances, nonempty_distances) in [
            (false, false, false),
            (false, false, true),
            (true, false, false),
            (false, true, false),
            (true, true, false),
        ] {
            let mut input = [0u8; 64];
            let mut position = 0usize;
            let mut append = |value: u16, width: usize| {
                for bit in 0..width {
                    input[position / 8] |= (((value >> bit) & 1) as u8) << (position % 8);
                    position += 1;
                }
            };
            append(5, 3);
            append(0, 5);
            append(2, 5);
            append(14, 4);
            // RFC 1951 wire-order alphabet: only symbols 0 and 1 have length one.
            for index in 0..18 {
                append(u16::from(index == 3 || index == 17), 3);
            }
            for symbol in 0..260 {
                let one = symbol == 256
                    || (invalid_literals && symbol < 2)
                    || (invalid_distances && symbol >= 257)
                    || (nonempty_distances && symbol == 257);
                append(u16::from(one), 1);
            }
            let input_len = position.div_ceil(8);
            let mut output = [0xa5u8];
            let mut stream = InflateStream::new(InflateConfig { window_bits: -15 });
            stream.next_in = input.as_mut_ptr();
            stream.avail_in = input_len as u32;
            stream.next_out = output.as_mut_ptr();
            stream.avail_out = 1;
            // SAFETY: the configured buffers remain live through both calls.
            let result = unsafe { inflate(&mut stream, InflateFlush::Trees) };
            if invalid_literals || invalid_distances {
                assert_eq!(result, ReturnCode::DataError);
                assert!(matches!(stream.state.mode, Mode::Bad));
                assert_eq!(
                    stream.state.error_message,
                    Some(if invalid_literals {
                        "invalid literal/lengths set\0"
                    } else {
                        "invalid distances set\0"
                    })
                );
                assert!(matches!(stream.state.dist_table.codes, Codes::Fixed));
                if invalid_literals {
                    assert!(matches!(stream.state.len_table.codes, Codes::Codes));
                } else {
                    assert!(matches!(stream.state.len_table.codes, Codes::Len));
                    assert_eq!((stream.state.len_table.bits, stream.state.next), (1, 2));
                    assert_eq!(stream.state.work[0], 256);
                }
            } else {
                assert_eq!(result, ReturnCode::Ok);
                assert!(matches!(stream.state.mode, Mode::Len_));
                assert!(matches!(stream.state.len_table.codes, Codes::Len));
                assert!(matches!(stream.state.dist_table.codes, Codes::Dist));
                assert_eq!(
                    (
                        stream.state.len_table.bits,
                        stream.state.dist_table.bits,
                        stream.state.next,
                    ),
                    (1, 1, 4)
                );
                assert_eq!(
                    stream.state.work[0],
                    if nonempty_distances { 0 } else { 256 }
                );
                // The zero padding also encodes the one-bit end-of-block symbol.
                assert_eq!(
                    unsafe { inflate(&mut stream, InflateFlush::NoFlush) },
                    ReturnCode::StreamEnd
                );
            }
            assert_eq!(stream.total_in as usize, input_len);
            assert_eq!((stream.total_out, output), (0, [0xa5]));
            end(unsafe { stream.as_partially_init().as_maybe_uninit() });
        }
    }

    #[test]
    fn header_reset_restarts_each_suspended_phase_without_clearing_scratch() {
        let first = [0x05u8, 0xc0, 0x81, 0x08, 0, 0, 0, 0, 0x20, 0x7f, 0xeb, 0x07];
        let second = [0x05u8, 0xc1, 0x85, 0, 0, 0, 0, 0, 0x20, 0x7f, 0xea, 0x26];
        for keep_window in [false, true] {
            let mut seen = [false; 3];
            for split in 1..first.len() {
                let mut output = [0xa5u8];
                let mut stream = InflateStream::new(InflateConfig { window_bits: -15 });
                stream.next_in = first.as_ptr().cast_mut();
                stream.avail_in = split as u32;
                stream.next_out = output.as_mut_ptr();
                stream.avail_out = 1;
                // SAFETY: the configured buffers remain live through the call.
                assert_eq!(
                    unsafe { inflate(&mut stream, InflateFlush::NoFlush) },
                    ReturnCode::Ok
                );
                seen[match stream.state.mode {
                    Mode::Table => 0,
                    Mode::LenLens => 1,
                    Mode::CodeLens => 2,
                    other => panic!("unexpected suspended mode: {other:?}"),
                }] = true;
                let scratch = |state: &State<'_>| {
                    (
                        (state.nlen, state.ndist, state.ncode, state.have),
                        state.lens,
                        state.codes_codes,
                        state.work,
                    )
                };
                let before = scratch(stream.state);
                assert_eq!(
                    if keep_window {
                        reset_keep(&mut stream)
                    } else {
                        reset(&mut stream)
                    },
                    ReturnCode::Ok
                );
                assert!(matches!(stream.state.mode, Mode::Head));
                assert!(matches!(stream.state.len_table.codes, Codes::Fixed));
                assert!(matches!(stream.state.dist_table.codes, Codes::Fixed));
                assert_eq!(
                    (
                        stream.state.next,
                        stream.state.len_table.bits,
                        stream.state.dist_table.bits,
                        stream.state.bit_reader.hold(),
                        stream.state.bit_reader.bits_in_buffer(),
                    ),
                    (0, 0, 0, 0, 0)
                );
                assert_eq!((stream.total_in, stream.total_out), (0, 0));
                assert_eq!(scratch(stream.state), before);
                stream.next_in = second.as_ptr().cast_mut();
                stream.avail_in = second.len() as u32;
                // SAFETY: both configured buffers remain live through the call.
                assert_eq!(
                    unsafe { inflate(&mut stream, InflateFlush::NoFlush) },
                    ReturnCode::StreamEnd
                );
                assert_eq!((stream.avail_in, stream.total_in), (0, 12));
                assert_eq!((stream.state.nlen, stream.state.ndist), (257, 2));
                assert_eq!((stream.total_out, output), (0, [0xa5]));
                end(unsafe { stream.as_partially_init().as_maybe_uninit() });
            }
            assert_eq!(seen, [true; 3]);
        }
    }

    #[test]
    fn header_metadata_survives_suspension_and_empty_retries() {
        for fixture in [
            [0x05u8, 0xc0, 0x81, 0x08, 0, 0, 0, 0, 0x20, 0x7f, 0xeb, 0x07],
            [0x05u8, 0xc1, 0x85, 0x00, 0, 0, 0, 0, 0x20, 0x7f, 0xea, 0x26],
        ] {
            for split in 1..fixture.len() {
                let mut output = [0xa5u8];
                let mut stream = InflateStream::new(InflateConfig { window_bits: -15 });
                stream.state.nlen = 400;
                stream.state.ndist = 401;
                stream.state.ncode = 402;
                stream.state.have = 99;
                stream.state.next = 77;
                stream.state.len_table = Table {
                    codes: Codes::Dist,
                    bits: 42,
                };
                stream.next_in = fixture.as_ptr().cast_mut();
                stream.avail_in = split as u32;
                stream.next_out = output.as_mut_ptr();
                stream.avail_out = 1;
                // SAFETY: the configured input and output buffers remain live.
                assert_eq!(
                    unsafe { inflate(&mut stream, InflateFlush::NoFlush) },
                    ReturnCode::Ok
                );
                let snapshot = |state: &State<'_>| {
                    (
                        state.mode as u8,
                        (state.nlen, state.ndist, state.ncode, state.have, state.next),
                        (state.len_table.codes as u8, state.len_table.bits),
                        state.lens,
                        state.codes_codes,
                        state.work,
                    )
                };
                match stream.state.mode {
                    Mode::Table => {
                        assert_eq!(
                            (stream.state.nlen, stream.state.ndist, stream.state.ncode),
                            (400, 401, 402)
                        );
                        assert_eq!(stream.state.have, 99);
                    }
                    Mode::LenLens => assert!(stream.state.have < stream.state.ncode),
                    Mode::CodeLens => {
                        assert!(matches!(stream.state.len_table.codes, Codes::Codes));
                        assert!((1..=7).contains(&stream.state.len_table.bits));
                        assert!(stream.state.next <= stream.state.codes_codes.len());
                    }
                    other => panic!("unexpected suspended mode: {other:?}"),
                }
                let before = snapshot(stream.state);
                stream.next_in = core::ptr::null_mut();
                assert_eq!(stream.avail_in, 0);
                // SAFETY: null input has zero length; the output buffer remains live.
                assert_eq!(
                    unsafe { inflate(&mut stream, InflateFlush::NoFlush) },
                    ReturnCode::BufError
                );
                assert_eq!(snapshot(stream.state), before);
                stream.next_in = fixture[split..].as_ptr().cast_mut();
                stream.avail_in = (fixture.len() - split) as u32;
                // SAFETY: both configured buffers remain live through the call.
                assert_eq!(
                    unsafe { inflate(&mut stream, InflateFlush::NoFlush) },
                    ReturnCode::StreamEnd
                );
                assert!(matches!(stream.state.len_table.codes, Codes::Len));
                assert!(matches!(stream.state.dist_table.codes, Codes::Dist));
                assert_eq!((stream.avail_in, stream.total_in), (0, 12));
                assert_eq!((stream.total_out, output), (0, [0xa5]));
                end(unsafe { stream.as_partially_init().as_maybe_uninit() });
            }
        }
    }

    #[test]
    fn header_rejections_persist_bad_mode_and_exact_error() {
        let invalid_counts = [0xfdu8, 0, 0];
        // Four code-length fields 1/1/1/0 oversubscribe the code-length alphabet.
        let invalid_alphabet = (5u32 | (1 << 17) | (1 << 20) | (1 << 23)).to_le_bytes();
        let invalid_repeat = [0x05u8, 0, 0x82, 0];
        let mut missing_eob = [0u8; 36];
        missing_eob[0] = 5;
        for (input, message) in [
            (&invalid_counts[..], "too many length or distance symbols\0"),
            (&invalid_alphabet[..], "invalid code lengths set\0"),
            (&invalid_repeat[..], "invalid bit length repeat\0"),
            (&missing_eob[..], "invalid code -- missing end-of-block\0"),
        ] {
            let mut output = [0xa5u8];
            let mut stream = InflateStream::new(InflateConfig { window_bits: -15 });
            stream.next_in = input.as_ptr().cast_mut();
            stream.avail_in = input.len() as u32;
            stream.next_out = output.as_mut_ptr();
            stream.avail_out = 1;
            // SAFETY: both configured buffers remain live through the call.
            assert_eq!(
                unsafe { inflate(&mut stream, InflateFlush::NoFlush) },
                ReturnCode::DataError
            );
            assert!(matches!(stream.state.mode, Mode::Bad));
            assert_eq!(stream.state.error_message, Some(message));
            let consumed = stream.total_in;
            stream.next_in = core::ptr::null_mut();
            stream.avail_in = 0;
            // SAFETY: null input has zero length; the output buffer remains live.
            assert_eq!(
                unsafe { inflate(&mut stream, InflateFlush::NoFlush) },
                ReturnCode::DataError
            );
            assert!(matches!(stream.state.mode, Mode::Bad));
            assert_eq!(stream.state.error_message, Some(message));
            assert_eq!(stream.total_in, consumed);
            assert_eq!((stream.total_out, output), (0, [0xa5]));
            end(unsafe { stream.as_partially_init().as_maybe_uninit() });
        }
    }

    #[test]
    fn prime_preserves_input_cursor_after_primed_end_of_block() {
        for buffered in [10, 17, 18, 24, 32] {
            let input = [0u8; 32];
            let mut output = [0u8; 512];
            let mut stream = InflateStream::new(InflateConfig { window_bits: -15 });
            // Final fixed block, followed by the seven zero bits encoding end-of-block.
            assert_eq!(prime(&mut stream, buffered.min(16), 3), ReturnCode::Ok);
            if buffered > 16 {
                assert_eq!(prime(&mut stream, buffered - 16, 0), ReturnCode::Ok);
            }
            stream.next_in = input.as_ptr().cast_mut();
            stream.avail_in = input.len() as u32;
            stream.next_out = output.as_mut_ptr();
            stream.avail_out = output.len() as u32;
            // SAFETY: both configured buffers remain alive and meet their stated lengths.
            let result = unsafe { inflate(&mut stream, InflateFlush::NoFlush) };
            let next_in = stream.next_in;
            let avail_in = stream.avail_in;
            let total_in = stream.total_in;
            let total_out = stream.total_out;
            end(unsafe { stream.as_partially_init().as_maybe_uninit() });
            assert_eq!(result, ReturnCode::StreamEnd, "primed bits: {buffered}");
            assert_eq!(
                next_in,
                input.as_ptr().cast_mut(),
                "primed bits: {buffered}"
            );
            assert_eq!(avail_in, input.len() as u32, "primed bits: {buffered}");
            assert_eq!((total_in, total_out), (0, 0), "primed bits: {buffered}");
        }
    }

    #[test]
    fn uncompress_buffer_overflow() {
        let mut output = [0; 1 << 13];
        let input = [
            72, 137, 58, 0, 3, 39, 255, 255, 255, 255, 255, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14,
            14, 14, 184, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14, 184, 14, 14,
            14, 14, 14, 14, 14, 63, 14, 14, 14, 14, 14, 14, 14, 14, 184, 14, 14, 255, 14, 103, 14,
            14, 14, 14, 14, 14, 61, 14, 255, 255, 63, 14, 14, 14, 14, 14, 14, 14, 14, 184, 14, 14,
            255, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14, 6, 14, 14, 14, 14, 14, 14, 14, 14, 71,
            4, 137, 106,
        ];

        let config = InflateConfig { window_bits: 15 };

        let (_decompressed, err) = decompress_slice(&mut output, &input, config);
        assert_eq!(err, ReturnCode::DataError);
    }

    #[test]
    fn check_total_wraps() {
        const ORIGINAL: &str = "The quick brown fox jumped over the lazy dog";

        const COMPRESSED: [u8; 52] = [
            0x78, 0x9c, 0x0b, 0xc9, 0x48, 0x55, 0x28, 0x2c, 0xcd, 0x4c, 0xce, 0x56, 0x48, 0x2a,
            0xca, 0x2f, 0xcf, 0x53, 0x48, 0xcb, 0xaf, 0x50, 0xc8, 0x2a, 0xcd, 0x2d, 0x48, 0x4d,
            0x51, 0xc8, 0x2f, 0x4b, 0x2d, 0x52, 0x28, 0xc9, 0x48, 0x55, 0xc8, 0x49, 0xac, 0xaa,
            0x54, 0x48, 0xc9, 0x4f, 0x07, 0x00, 0x6b, 0x93, 0x10, 0x30,
        ];

        let mut stream = z_stream::default();
        let err = init(&mut stream, InflateConfig { window_bits: 15 });
        assert_eq!(err, ReturnCode::Ok);

        let stream = unsafe { InflateStream::from_stream_mut(&mut stream) }.unwrap();
        let start = usize::MAX - 10;
        stream.state.total = start;

        let mut output = [0u8; 64];
        stream.next_in = COMPRESSED.as_ptr() as *mut u8;
        stream.avail_in = COMPRESSED.len() as _;
        stream.next_out = output.as_mut_ptr();
        stream.avail_out = output.len() as _;

        let err = unsafe { inflate(stream, InflateFlush::NoFlush) };
        assert_eq!(err, ReturnCode::StreamEnd);

        assert_eq!(stream.avail_out as usize, output.len() - ORIGINAL.len());
        assert_eq!(&output[..ORIGINAL.len()], ORIGINAL.as_bytes());
        assert_eq!(
            stream.total_out,
            start.wrapping_add(ORIGINAL.len()) as crate::c_api::z_size
        );

        end(unsafe { stream.as_partially_init().as_maybe_uninit() });
    }
}

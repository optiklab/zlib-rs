use core::{ffi::CStr, marker::PhantomData, mem::MaybeUninit, ops::ControlFlow, ptr::NonNull};

use crate::{
    adler32::adler32,
    allocate::Allocator,
    c_api::{gz_header, internal_state, z_checksum, z_stream},
    crc32::{crc32, Crc32Fold},
    trace, DeflateFlush, ReturnCode, ADLER32_INITIAL_VALUE, CRC32_INITIAL_VALUE, MAX_WBITS,
    MIN_WBITS,
};

use self::{
    algorithm::CONFIGURATION_TABLE, allocation_layout::DeflateAllocOffsets, bit_writer::BitWriter,
    pending::Pending, state::Status, sym_buf::SymBuf, window::Window,
};

pub(crate) use block_header::BlockType;
#[cfg(test)]
use code_assign::generate as gen_codes;
#[cfg(test)]
use state::HashCalcVariant;
pub use state::Strategy;
pub(crate) use state::{Pos, State};
pub(crate) use static_tree_desc::StaticTreeDesc;
pub use stream::DeflateStream;
pub(crate) use stream::DeflateStreamView;
pub(crate) use tree_desc::TreeDesc;
#[cfg(test)]
use tree_heap::Heap;
use tree_parameters::{BL_CODES, HEAP_SIZE, LITERALS};
pub(crate) use tree_parameters::{
    D_CODES, MIN_LOOKAHEAD, STD_MAX_MATCH, STD_MIN_MATCH, WANT_MIN_MATCH,
};
pub(crate) use value::Value;

mod algorithm;
mod allocation_copy;
mod allocation_layout;
mod allocation_partition;
mod bit_append;
#[cfg(test)]
mod bit_append_tests;
mod bit_flush;
#[cfg(test)]
mod bit_flush_tests;
mod bit_overflow;
#[cfg(test)]
mod bit_overflow_tests;
mod bit_send;
mod bit_writer;
mod block_cost;
#[cfg(test)]
mod block_cost_tests;
mod block_header;
#[cfg(test)]
mod block_header_tests;
mod code_assign;
#[cfg(test)]
mod code_assign_tests;
mod code_bits;
#[cfg(test)]
mod code_bits_tests;
mod code_starts;
#[cfg(test)]
mod code_starts_tests;
mod compare256;
mod dynamic_block;
mod dynamic_frame;
mod dynamic_stream;
mod fixed_block;
mod fixed_frame;
mod hash_batch;
mod hash_calc;
mod hash_chain;
mod hash_head;
mod hash_input;
mod hash_insert;
mod hash_roll_batch;
mod hash_slide;
mod hash_value;
mod header_counts;
mod header_prefix;
mod header_run;
mod header_stream;
mod header_token;
mod header_tree;
mod header_words;
mod heap_build;
#[cfg(test)]
mod heap_build_tests;
mod heap_construct;
mod heap_dummy;
mod heap_finish;
mod heap_init;
#[cfg(test)]
mod heap_init_tests;
mod heap_merge;
#[cfg(test)]
mod heap_merge_tests;
#[cfg(test)]
mod heap_operations_tests;
mod heap_order;
mod heap_padding;
mod heap_parent;
mod heap_prepare;
#[cfg(test)]
mod heap_prepare_tests;
mod heap_remove;
mod heap_seed;
mod heap_sift;
#[cfg(test)]
mod heap_sift_tests;
mod huff_token;
mod input_tail;
mod length_balance;
#[cfg(test)]
mod length_balance_tests;
mod length_complete;
mod length_finish;
#[cfg(test)]
mod length_finish_tests;
mod length_generate;
mod length_histogram;
#[cfg(test)]
mod length_histogram_tests;
mod length_leaf;
#[cfg(test)]
mod length_leaf_tests;
mod length_pipeline;
#[cfg(test)]
mod length_pipeline_tests;
mod length_reassign;
#[cfg(test)]
mod length_reassign_tests;
mod level_config;
mod longest_match;
#[cfg(test)]
mod match_code_tests;
mod match_codes;
mod match_prefix;
mod match_tables;
mod match_words;
mod output_cursor;
mod pending;
mod pending_state;
mod pending_storage;
mod prime_bits;
mod raw_input;
mod rle_token;
mod slide_hash;
mod state;
mod static_distance;
mod static_literal;
mod static_tables;
mod static_tree_desc;
mod stored_block;
mod stored_buffered_stream;
mod stored_controller;
mod stored_direct_history;
mod stored_direct_stream;
mod stored_frame;
mod stored_history;
mod stored_raw_stream;
#[cfg(verus_keep_ghost)]
mod stored_stream_history;
pub(crate) use stored_raw_stream::BlockState;
mod stream;
mod sym_buf;
mod symbol_buffer;
#[cfg(test)]
mod symbol_buffer_tests;
mod symbol_tally;
mod tree_build;
mod tree_cursor;
#[cfg(test)]
mod tree_cursor_tests;
mod tree_desc;
mod tree_extra;
mod tree_finish;
mod tree_frequencies;
mod tree_header;
mod tree_heap;
mod tree_length;
#[cfg(test)]
mod tree_length_tests;
mod tree_parameters;
mod tree_run;
#[cfg(test)]
mod tree_run_tests;
mod tree_scan;
#[cfg(test)]
mod tree_scan_tests;
mod tree_sequence;
mod tree_tally;
#[cfg(test)]
mod tree_tally_tests;
mod trees_tbl;
mod value;
mod window;
mod window_cursor;
mod window_read;
mod window_slide;

unsafe impl Sync for DeflateStream<'_> {}
unsafe impl Send for DeflateStream<'_> {}

impl<'a> DeflateStream<'a> {
    // z_stream and DeflateStream must have the same layout. Do our best to check if this is true.
    // (imperfect check, but should catch most mistakes.)
    const _S: () = assert!(core::mem::size_of::<z_stream>() == core::mem::size_of::<Self>());
    const _A: () = assert!(core::mem::align_of::<z_stream>() == core::mem::align_of::<Self>());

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

        // SAFETY: DeflateStream has an equivalent layout as z_stream
        unsafe { strm.cast::<Self>().as_mut() }
    }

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

        // SAFETY: DeflateStream has an equivalent layout as z_stream
        unsafe { strm.cast::<Self>().as_ref() }
    }

    /// # Safety
    ///
    /// Writing uninit into any of the fields of the stream is forbidden.
    pub(crate) unsafe fn as_partially_init(&mut self) -> &mut DeflateStreamPartiallyInit<'_> {
        // SAFETY: a valid &mut DeflateStream is also a valid &mut DeflateStreamPartiallyInit
        unsafe { &mut *(self as *mut Self as *mut DeflateStreamPartiallyInit) }
    }

    pub fn pending(&self) -> (usize, u8) {
        (
            self.state.bit_writer.pending.pending,
            self.state.bit_writer.bits_valid,
        )
    }

    /// Last number of used bits when going to a byte boundary.
    pub fn bits_used(&self) -> u8 {
        self.state.bit_writer.bits_used
    }

    pub fn new(config: DeflateConfig) -> Self {
        let mut inner = crate::c_api::z_stream::default();

        let ret = crate::deflate::init(&mut inner, config);
        assert_eq!(ret, ReturnCode::Ok);

        unsafe { core::mem::transmute(inner) }
    }

    #[cfg(test)]
    fn end_for_test(self) -> ReturnCode {
        // Consume the initialized view before end clears its non-null State reference.
        let raw: z_stream = unsafe { core::mem::transmute(self) };
        end(&mut MaybeUninit::new(raw))
    }
}

// SAFETY: This struct must have the same layout as [`z_stream`], so that casts and transmutations
// between the two can work without UB.
#[repr(C)]
pub struct DeflateStreamPartiallyInit<'a> {
    pub(crate) next_in: MaybeUninit<*mut crate::c_api::Bytef>,
    pub(crate) avail_in: MaybeUninit<crate::c_api::uInt>,
    pub(crate) total_in: crate::c_api::z_size,
    pub(crate) next_out: MaybeUninit<*mut crate::c_api::Bytef>,
    pub(crate) avail_out: MaybeUninit<crate::c_api::uInt>,
    pub(crate) total_out: crate::c_api::z_size,
    pub(crate) msg: *const core::ffi::c_char,
    pub(crate) state: &'a mut State<'a>,
    pub(crate) alloc: Allocator<'a>,
    pub(crate) data_type: core::ffi::c_int,
    pub(crate) adler: crate::c_api::z_checksum,
    pub(crate) reserved: MaybeUninit<crate::c_api::uLong>,
}

unsafe impl Sync for DeflateStreamPartiallyInit<'_> {}
unsafe impl Send for DeflateStreamPartiallyInit<'_> {}

impl<'a> DeflateStreamPartiallyInit<'a> {
    // z_stream and DeflateStreamPartiallyInit must have the same layout. Do our best to check if this is true.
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

            // SAFETY: the layout of DeflateStreamPartiallyInit is equivalent to z_stream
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

            // SAFETY: the layout of DeflateStreamPartiallyInit is equivalent to z_stream
            strm.cast::<Self>().as_ref()
        }
    }

    /// # Safety
    ///
    /// Writing uninit into the [`z_stream`] is forbidden.
    #[inline(always)]
    pub unsafe fn as_maybe_uninit(&mut self) -> &mut MaybeUninit<z_stream> {
        // SAFETY: DeflateStreamPartiallyInit has the same layout as z_stream
        unsafe { &mut *(self as *mut Self as *mut z_stream as *mut MaybeUninit<z_stream>) }
    }
}

fn clear_stream_state(
    allocation_start: NonNull<u8>,
    total_allocation_size: usize,
    alloc: Allocator,
    stream: &mut MaybeUninit<z_stream>,
) {
    // Overwrite the state with a null pointer
    unsafe {
        core::ptr::write(
            // SAFETY: a valid *mut DeflateStream is also a valid *mut z_stream
            core::ptr::addr_of_mut!((*(stream.as_mut_ptr())).state),
            core::ptr::null_mut(),
        )
    };

    // Deallocate the old state
    unsafe { alloc.deallocate(allocation_start.as_ptr(), total_allocation_size) };
}

/// number of elements in hash table
/// log2(HASH_SIZE)
const HASH_BITS: usize = 16;

/// Maximum value for memLevel in deflateInit2
const MAX_MEM_LEVEL: i32 = 9;
pub const DEF_MEM_LEVEL: i32 = if MAX_MEM_LEVEL > 8 { 8 } else { MAX_MEM_LEVEL };

#[repr(i32)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[cfg_attr(feature = "__internal-fuzz", derive(arbitrary::Arbitrary))]
pub enum Method {
    #[default]
    Deflated = 8,
}

impl TryFrom<i32> for Method {
    type Error = ();

    fn try_from(value: i32) -> Result<Self, Self::Error> {
        match value {
            8 => Ok(Self::Deflated),
            _ => Err(()),
        }
    }
}

/// Configuration for compression.
///
/// Used with [`compress_slice`].
///
/// In most cases only the compression level is relevant. We provide three profiles:
///
/// - [`DeflateConfig::best_speed`] provides the fastest compression (at the cost of compression
///   quality)
/// - [`DeflateConfig::default`] tries to find a happy middle
/// - [`DeflateConfig::best_compression`] provides the best compression (at the cost of longer
///   runtime)
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "__internal-fuzz", derive(arbitrary::Arbitrary))]
pub struct DeflateConfig {
    pub level: i32,
    pub method: Method,
    pub window_bits: i32,
    pub mem_level: i32,
    pub strategy: Strategy,
}

#[cfg(any(test, feature = "__internal-test"))]
impl quickcheck::Arbitrary for DeflateConfig {
    fn arbitrary(g: &mut quickcheck::Gen) -> Self {
        let mem_levels: Vec<_> = (1..=9).collect();
        let levels: Vec<_> = (0..=9).collect();

        let mut window_bits = Vec::new();
        window_bits.extend(9..=15); // zlib
        window_bits.extend(9 + 16..=15 + 16); // gzip
        window_bits.extend(-15..=-9); // raw

        Self {
            level: *g.choose(&levels).unwrap(),
            method: Method::Deflated,
            window_bits: *g.choose(&window_bits).unwrap(),
            mem_level: *g.choose(&mem_levels).unwrap(),
            strategy: *g
                .choose(&[
                    Strategy::Default,
                    Strategy::Filtered,
                    Strategy::HuffmanOnly,
                    Strategy::Rle,
                    Strategy::Fixed,
                ])
                .unwrap(),
        }
    }
}

impl DeflateConfig {
    pub fn new(level: i32) -> Self {
        Self {
            level,
            ..Self::default()
        }
    }

    /// Configure for the best compression (takes longer).
    pub fn best_compression() -> Self {
        Self::new(crate::c_api::Z_BEST_COMPRESSION)
    }

    /// Configure for the fastest compression (compresses less well).
    pub fn best_speed() -> Self {
        Self::new(crate::c_api::Z_BEST_SPEED)
    }
}

impl Default for DeflateConfig {
    fn default() -> Self {
        Self {
            level: crate::c_api::Z_DEFAULT_COMPRESSION,
            method: Method::Deflated,
            window_bits: MAX_WBITS,
            mem_level: DEF_MEM_LEVEL,
            strategy: Strategy::Default,
        }
    }
}

pub fn init(stream: &mut z_stream, config: DeflateConfig) -> ReturnCode {
    let DeflateConfig {
        mut level,
        method: _,
        mut window_bits,
        mem_level,
        strategy,
    } = config;

    /* Todo: ignore strm->next_in if we use it as window */
    stream.msg = core::ptr::null_mut();

    // for safety we  must really make sure that alloc and free are consistent
    // this is a (slight) deviation from stock zlib. In this crate we pick the rust
    // allocator as the default, but `libz-rs-sys` always explicitly sets an allocator,
    // and can configure the C allocator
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

    if level == crate::c_api::Z_DEFAULT_COMPRESSION {
        level = 6;
    }

    let wrap = if window_bits < 0 {
        if window_bits < -MAX_WBITS {
            return ReturnCode::StreamError;
        }
        window_bits = -window_bits;

        0
    } else if window_bits > MAX_WBITS {
        window_bits -= 16;
        2
    } else {
        1
    };

    if (!(1..=MAX_MEM_LEVEL).contains(&mem_level))
        || !(MIN_WBITS..=MAX_WBITS).contains(&window_bits)
        || !(0..=9).contains(&level)
        || (window_bits == 8 && wrap != 1)
    {
        return ReturnCode::StreamError;
    }

    let window_bits = if window_bits == 8 {
        9 /* until 256-byte window bug fixed */
    } else {
        window_bits as usize
    };

    let alloc = Allocator {
        zalloc: stream.zalloc.unwrap(),
        zfree: stream.zfree.unwrap(),
        opaque: stream.opaque,
        _marker: PhantomData,
    };

    let lit_bufsize = 1 << (mem_level + 6); // 16K elements by default
    let allocs = DeflateAllocOffsets::new(window_bits, lit_bufsize);

    // FIXME: pointer methods on NonNull are stable since 1.80.0
    let Some(allocation_start) = alloc.allocate_slice_raw::<u8>(allocs.total_size) else {
        return ReturnCode::MemError;
    };

    let w_size = 1 << window_bits;
    let parts = unsafe {
        allocation_partition::partition::<State>(
            allocation_start.as_ptr(),
            &allocs,
            w_size,
            lit_bufsize,
        )
    };

    let (window, prev, head, pending, sym_buf) = unsafe {
        let window_ptr = parts.window;
        allocation_partition::initialize_region(window_ptr, 2 * w_size, 0u8);
        let window = Window::from_raw_parts(window_ptr, window_bits);

        let prev_ptr = parts.prev;
        allocation_partition::initialize_region(prev_ptr, w_size, 0);
        let prev = hash_chain::HashChain::from_raw_parts(prev_ptr, w_size);

        let head_ptr = parts.head;
        allocation_partition::initialize_region(head_ptr as *mut Pos, hash_value::HASH_SIZE, 0);
        let head = hash_head::HashHead::from_ptr(head_ptr);

        let pending_ptr = parts.pending.cast::<MaybeUninit<u8>>();
        let pending = Pending::from_raw_parts(pending_ptr, 4 * lit_bufsize);

        let sym_buf_ptr = parts.symbols;
        allocation_partition::initialize_region(sym_buf_ptr, 3 * lit_bufsize, 0u8);
        let sym_buf = SymBuf::from_raw_parts(sym_buf_ptr, lit_bufsize);

        (window, prev, head, pending, sym_buf)
    };

    let state = State::from_allocated_storage(
        state::StateStorage {
            window,
            prev,
            head,
            pending,
            sym_buf,
            allocation_start,
            total_allocation_size: allocs.total_size,
        },
        w_size,
        lit_bufsize,
        level as i8,
        wrap,
        strategy,
        Crc32Fold::new(),
    );

    let state_allocation = parts.state;
    unsafe { allocation_partition::write_state(state_allocation, state) };

    stream.state = state_allocation.cast::<internal_state>();

    let Some(stream) = (unsafe { DeflateStreamPartiallyInit::from_stream_mut(stream) }) else {
        if cfg!(debug_assertions) {
            unreachable!("we should have initialized the stream properly");
        }
        return ReturnCode::StreamError;
    };

    reset(stream)
}

pub fn params(stream: &mut DeflateStream, level: i32, strategy: Strategy) -> ReturnCode {
    let level = if level == crate::c_api::Z_DEFAULT_COMPRESSION {
        6
    } else {
        level
    };

    if !(0..=9).contains(&level) {
        return ReturnCode::StreamError;
    }

    let level = level as i8;

    let func = CONFIGURATION_TABLE[stream.state.level as usize];

    let state = &mut stream.state;

    // FIXME: use fn_addr_eq when it's available in our MSRV. The comparison returning false here
    // is not functionally incorrect, but would be inconsistent with zlib-ng.
    #[allow(unpredictable_function_pointer_comparisons)]
    if (strategy != state.strategy || func != CONFIGURATION_TABLE[level as usize])
        && state.last_flush != -2
    {
        // Flush the last buffer.
        let err = deflate(stream, DeflateFlush::Block);
        if err == ReturnCode::StreamError {
            return err;
        }

        let state = &mut stream.state;

        if stream.avail_in != 0
            || ((state.strstart as isize - state.block_start) + state.lookahead as isize) != 0
        {
            return ReturnCode::BufError;
        }
    }

    let state = &mut stream.state;

    if state.level != level {
        if state.level == 0 && state.matches != 0 {
            if state.matches == 1 {
                self::slide_hash::slide_hash(state);
            } else {
                state.head.clear();
            }
            state.matches = 0;
        }

        lm_set_level(state, level);
    }

    state.strategy = strategy;

    ReturnCode::Ok
}

pub fn set_dictionary(stream: &mut DeflateStream, mut dictionary: &[u8]) -> ReturnCode {
    let state = &mut stream.state;

    let wrap = state.wrap;

    if wrap == 2 || (wrap == 1 && state.status != Status::Init) || state.lookahead != 0 {
        return ReturnCode::StreamError;
    }

    // when using zlib wrappers, compute Adler-32 for provided dictionary
    if wrap == 1 {
        stream.adler = adler32(stream.adler as u32, dictionary) as z_checksum;
    }

    // avoid computing Adler-32 in read_buf
    state.wrap = 0;

    // if dictionary would fill window, just replace the history
    if dictionary.len() >= state.window.capacity() {
        if wrap == 0 {
            // clear the hash table
            state.head.clear();

            state.strstart = 0;
            state.block_start = 0;
            state.insert = 0;
        } else {
            /* already empty otherwise */
        }

        // use the tail
        dictionary = &dictionary[dictionary.len() - state.w_size..];
    }

    // insert dictionary into window and hash
    let avail = stream.avail_in;
    let next = stream.next_in;
    stream.avail_in = dictionary.len() as _;
    stream.next_in = dictionary.as_ptr() as *mut u8;
    fill_window(stream);

    while stream.state.lookahead >= STD_MIN_MATCH {
        let str = stream.state.strstart;
        let n = stream.state.lookahead - (STD_MIN_MATCH - 1);
        stream.state.insert_string(str, n);
        stream.state.strstart = str + n;
        stream.state.lookahead = STD_MIN_MATCH - 1;
        fill_window(stream);
    }

    let state = &mut stream.state;

    state.strstart += state.lookahead;
    state.block_start = state.strstart as _;
    state.insert = state.lookahead;
    state.lookahead = 0;
    state.prev_length = 0;
    state.match_available = false;

    // restore the state
    stream.next_in = next;
    stream.avail_in = avail;
    state.wrap = wrap;

    ReturnCode::Ok
}

pub fn prime(stream: &mut DeflateStream, mut bits: i32, value: i32) -> ReturnCode {
    // our logic actually supports up to 32 bits.
    debug_assert!(bits <= 16, "zlib only supports up to 16 bits here");

    let mut value64 = value as u64;

    let state = &mut stream.state;

    if bits < 0
        || bits > BitWriter::BIT_BUF_SIZE as i32
        || bits > (core::mem::size_of_val(&value) << 3) as i32
    {
        return ReturnCode::BufError;
    }

    let mut put;

    loop {
        put = BitWriter::BIT_BUF_SIZE - state.bit_writer.bits_valid;
        let put = Ord::min(put as i32, bits);

        prime_bits::insert(
            &mut state.bit_writer.bit_buffer,
            &mut state.bit_writer.bits_valid,
            value64,
            put as u8,
        );
        state.bit_writer.flush_bits();
        value64 >>= put;
        bits -= put;

        if bits == 0 {
            break;
        }
    }

    ReturnCode::Ok
}

pub fn copy<'a>(
    dest: &mut MaybeUninit<DeflateStreamPartiallyInit<'a>>,
    source: &mut DeflateStreamPartiallyInit<'a>,
) -> ReturnCode {
    let w_size = source.state.w_size;
    let window_bits = source.state.w_bits() as usize;
    let lit_bufsize = source.state.lit_bufsize;

    // SAFETY: source and dest are both mutable references, so guaranteed not to overlap.
    // dest being a reference to maybe uninitialized memory makes a copy of 1 DeflateStream valid.
    unsafe { core::ptr::copy_nonoverlapping(source, dest.as_mut_ptr(), 1) };

    let source_state = &source.state;
    let alloc = &source.alloc;

    let allocs = DeflateAllocOffsets::new(window_bits, lit_bufsize);

    let Some(allocation_start) = alloc.allocate_slice_raw::<u8>(allocs.total_size) else {
        return ReturnCode::MemError;
    };

    let parts = unsafe {
        allocation_partition::partition::<State>(
            allocation_start.as_ptr(),
            &allocs,
            w_size,
            lit_bufsize,
        )
    };

    let (window, prev, head, pending, sym_buf) = unsafe {
        let window_ptr = parts.window;
        let window = source_state.window.clone_to(window_ptr);

        let prev_ptr = parts.prev;
        let prev = source_state.prev.clone_to(prev_ptr);

        let head_ptr = parts.head;
        let head = source_state.head.clone_to(head_ptr);

        let pending_ptr = parts.pending;
        let pending = source_state.bit_writer.pending.clone_to(pending_ptr);

        let sym_buf_ptr = parts.symbols;
        let sym_buf = source_state.sym_buf.clone_to(sym_buf_ptr);

        (window, prev, head, pending, sym_buf)
    };

    let dest_state = source_state.clone_with_storage(state::StateStorage {
        window,
        prev,
        head,
        pending,
        sym_buf,
        allocation_start,
        total_allocation_size: allocs.total_size,
    });

    // write the cloned state into state_ptr
    let state_allocation = parts.state;
    unsafe { allocation_partition::write_state(state_allocation, dest_state) };

    // insert the state_ptr into `dest`
    let field_ptr = unsafe { core::ptr::addr_of_mut!((*dest.as_mut_ptr()).state) };
    unsafe { core::ptr::write(field_ptr as *mut *mut State, state_allocation) };

    // update the gzhead field (it contains a mutable reference so we need to be careful
    let field_ptr = unsafe { core::ptr::addr_of_mut!((*dest.as_mut_ptr()).state.gzhead) };
    unsafe { core::ptr::copy(&source_state.gzhead, field_ptr, 1) };

    ReturnCode::Ok
}

/// # Returns
///
/// - Err when deflate is not done. A common cause is insufficient output space
/// - Ok otherwise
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
    // SAFETY: DeflateStream and z_stream have the same layout
    let alloc =
        unsafe { *core::ptr::addr_of!((*(stream.as_mut_ptr() as *mut DeflateStream)).alloc) };

    let (allocation_start, total_allocation_size, status) = {
        // SAFETY: The state field of the z_stream must be initialized and hence points to a valid state.
        // We have checked that it is not null.
        // DeflateStream and z_stream have the same layout
        let State {
            allocation_start,
            total_allocation_size,
            status,
            ..
        } = unsafe { &*core::ptr::addr_of!((*(stream.as_ptr() as *const DeflateStream)).state) };

        (*allocation_start, *total_allocation_size, *status)
    };

    clear_stream_state(allocation_start, total_allocation_size, alloc, stream);

    match status {
        Status::Busy => ReturnCode::DataError,
        _ => ReturnCode::Ok,
    }
}

pub fn reset(stream: &mut DeflateStreamPartiallyInit) -> ReturnCode {
    let ret = reset_keep(stream);

    if matches!(ret, ReturnCode::Ok) {
        lm_init(stream.state);
    }

    ret
}

pub fn reset_keep(stream: &mut DeflateStreamPartiallyInit) -> ReturnCode {
    // Reset never reads caller I/O fields, which can still be uninitialized.
    let mut initialized = stream::DeflateStreamView {
        next_in: core::ptr::null_mut(),
        avail_in: 0,
        total_in: 0,
        next_out: core::ptr::null_mut(),
        avail_out: 0,
        total_out: 0,
        msg: core::ptr::null_mut(),
        state: &mut *stream.state,
        alloc: stream.alloc,
        data_type: crate::c_api::Z_UNKNOWN,
        adler: 0,
        reserved: 0,
    };
    let result = initialized.reset_keep_with_crc(&Crc32Fold::new());
    stream.total_in = initialized.total_in;
    stream.total_out = initialized.total_out;
    stream.msg = initialized.msg;
    stream.data_type = initialized.data_type;
    stream.adler = initialized.adler;
    result
}

fn lm_init(state: &mut State) {
    state.initialize_match_state();
}

fn lm_set_level(state: &mut State, level: i8) {
    state.configure_level(level);
}

pub fn tune(
    stream: &mut DeflateStream,
    good_length: usize,
    max_lazy: usize,
    nice_length: usize,
    max_chain: usize,
) -> ReturnCode {
    stream.state.good_match = good_length as u16;
    stream.state.max_lazy_match = max_lazy as u16;
    stream.state.nice_match = nice_length as u16;
    stream.state.max_chain_length = max_chain as u16;

    ReturnCode::Ok
}

const _VERIFY_DISTANCE_CODES: () = {
    let mut i = 0;
    while i < trees_tbl::DIST_CODE.len() {
        assert!(trees_tbl::DIST_CODE[i] < D_CODES as u8);
        i += 1;
    }
};

impl<'a> BitWriter<'a> {
    pub(crate) const BIT_BUF_SIZE: u8 = 64;

    #[cfg(test)]
    fn cmpr_bits_align(&mut self) {
        #[cfg(feature = "ZLIB_DEBUG")]
        {
            self.compressed_len = self.compressed_len.next_multiple_of(8);
        }
    }

    #[cfg(test)]
    fn send_header_token(&mut self, tree: &[Value], symbol: usize, extra: u16) {
        self.pending.emit_header_token(
            &mut self.bit_buffer,
            &mut self.bits_valid,
            tree,
            symbol,
            extra,
            #[cfg(feature = "ZLIB_DEBUG")]
            &mut self.bits_sent,
        );
    }

    #[cfg(test)]
    fn emit_dynamic_records(&mut self, bytes: &[u8], ltree: &[Value], dtree: &[Value]) {
        self.pending.emit_dynamic_records(
            &mut self.bit_buffer,
            &mut self.bits_valid,
            bytes,
            ltree,
            dtree,
            #[cfg(feature = "ZLIB_DEBUG")]
            &mut self.bits_sent,
        );
        self.trace_end_block(false);
    }

    #[cfg(test)]
    fn emit_fixed_records(&mut self, bytes: &[u8]) {
        self.pending.emit_fixed_records(
            &mut self.bit_buffer,
            &mut self.bits_valid,
            bytes,
            #[cfg(feature = "ZLIB_DEBUG")]
            &mut self.bits_sent,
        );
        self.trace_end_block(false);
    }

    #[cfg(test)]
    fn send_tree(&mut self, tree: &[Value], bl_tree: &[Value], max_code: usize) {
        self.pending.emit_header_tree(
            &mut self.bit_buffer,
            &mut self.bits_valid,
            tree,
            bl_tree,
            max_code,
            #[cfg(feature = "ZLIB_DEBUG")]
            &mut self.bits_sent,
        );
    }

    #[cfg(test)]
    fn emit_header(
        &mut self,
        literal: &[Value],
        distance: &[Value],
        codes: &[Value],
        lcodes: usize,
        dcodes: usize,
        blcodes: usize,
    ) {
        self.pending.emit_header(
            &mut self.bit_buffer,
            &mut self.bits_valid,
            literal,
            distance,
            codes,
            lcodes,
            dcodes,
            blcodes,
            #[cfg(feature = "ZLIB_DEBUG")]
            &mut self.bits_sent,
        );
    }

    #[cfg(test)]
    fn emit_header_prefix(&mut self, tree: &[Value], lcodes: usize, dcodes: usize, blcodes: usize) {
        self.pending.emit_header_prefix(
            &mut self.bit_buffer,
            &mut self.bits_valid,
            tree,
            lcodes,
            dcodes,
            blcodes,
            #[cfg(feature = "ZLIB_DEBUG")]
            &mut self.bits_sent,
        );
    }

    #[allow(clippy::too_many_arguments)]
    #[cfg(test)]
    fn emit_dynamic_stream(
        &mut self,
        bytes: &[u8],
        literal: &[Value],
        distance: &[Value],
        codes: &[Value],
        lcodes: usize,
        dcodes: usize,
        blcodes: usize,
    ) {
        self.pending.emit_dynamic_stream(
            &mut self.bit_buffer,
            &mut self.bits_valid,
            bytes,
            literal,
            distance,
            codes,
            lcodes,
            dcodes,
            blcodes,
            #[cfg(feature = "ZLIB_DEBUG")]
            &mut self.bits_sent,
        );
        self.trace_end_block(false);
    }
}

impl TryFrom<i32> for Strategy {
    type Error = ();

    fn try_from(value: i32) -> Result<Self, Self::Error> {
        match value {
            0 => Ok(Strategy::Default),
            1 => Ok(Strategy::Filtered),
            2 => Ok(Strategy::HuffmanOnly),
            3 => Ok(Strategy::Rle),
            4 => Ok(Strategy::Fixed),
            _ => Err(()),
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
enum DataType {
    Binary = 0,
    Text = 1,
    Unknown = 2,
}

impl<'a> State<'a> {
    pub const BIT_BUF_SIZE: u8 = BitWriter::BIT_BUF_SIZE;

    // log2(w_size)  (in the range MIN_WBITS..=MAX_WBITS)
    pub(crate) fn w_bits(&self) -> u32 {
        self.w_size.trailing_zeros()
    }

    // TODO untangle this mess! zlib uses the same field differently based on compression level
    // we should just have 2 fields for clarity!
    pub(crate) fn max_insert_length(&self) -> usize {
        self.max_lazy_match as usize
    }

    /// Total size of the pending buf. But because `pending` shares memory with `sym_buf`, this is
    /// not the number of bytes that are actually in `pending`!
    pub(crate) fn pending_buf_size(&self) -> usize {
        self.lit_bufsize * 4
    }

    fn detect_data_type(dyn_tree: &[Value]) -> DataType {
        // set bits 0..6, 14..25, and 28..31
        // 0xf3ffc07f = binary 11110011111111111100000001111111
        const NON_TEXT: u64 = 0xf3ffc07f;
        let mut mask = NON_TEXT;

        /* Check for non-textual bytes. */
        for value in &dyn_tree[0..32] {
            if (mask & 1) != 0 && value.freq() != 0 {
                return DataType::Binary;
            }

            mask >>= 1;
        }

        /* Check for textual bytes. */
        if dyn_tree[9].freq() != 0 || dyn_tree[10].freq() != 0 || dyn_tree[13].freq() != 0 {
            return DataType::Text;
        }

        if dyn_tree[32..LITERALS].iter().any(|v| v.freq() != 0) {
            return DataType::Text;
        }

        // there are no explicit text or non-text bytes. The stream is either empty or has only
        // tolerated bytes
        DataType::Binary
    }

    fn compress_block_static_trees(&mut self, last: bool) {
        self.bit_writer
            .emit_fixed_frame(self.sym_buf.as_bytes(), last);
    }

    fn header(&self) -> u16 {
        // preset dictionary flag in zlib header
        const PRESET_DICT: u16 = 0x20;

        // The deflate compression method (the only one supported in this version)
        const Z_DEFLATED: u16 = 8;

        let dict = match self.strstart {
            0 => 0,
            _ => PRESET_DICT,
        };

        let h = ((Z_DEFLATED + ((self.w_bits() as u16 - 8) << 4)) << 8)
            | (self.level_flags() << 6)
            | dict;

        h + 31 - (h % 31)
    }

    fn level_flags(&self) -> u16 {
        if self.strategy >= Strategy::HuffmanOnly || self.level < 2 {
            0
        } else if self.level < 6 {
            1
        } else if self.level == 6 {
            2
        } else {
            3
        }
    }
}

use stored_controller::rank_flush;

// Maximum stored block length in deflate format (not including header).

pub(crate) fn read_buf_window(stream: &mut DeflateStream, offset: usize, size: usize) -> usize {
    let len = window_read::take(&mut stream.avail_in, size);

    if len == 0 {
        return 0;
    }

    if stream.state.wrap == 2 {
        // we likely cannot fuse the crc32 and the copy here because the input can be changed by
        // a concurrent thread. Therefore it cannot be converted into a slice!
        let window = &mut stream.state.window;
        // SAFETY: len is bounded by avail_in, so this copy is in bounds.
        unsafe { window.copy_and_initialize(offset..offset + len, stream.next_in) };

        let data = &stream.state.window.filled()[offset..][..len];
        stream.state.crc_fold.fold(data, CRC32_INITIAL_VALUE);
    } else if stream.state.wrap == 1 {
        // we likely cannot fuse the adler32 and the copy here because the input can be changed by
        // a concurrent thread. Therefore it cannot be converted into a slice!
        let window = &mut stream.state.window;
        // SAFETY: len is bounded by avail_in, so this copy is in bounds.
        unsafe { window.copy_and_initialize(offset..offset + len, stream.next_in) };

        let data = &stream.state.window.filled()[offset..][..len];
        stream.adler = adler32(stream.adler as u32, data) as _;
    } else {
        let window = &mut stream.state.window;
        // SAFETY: len is bounded by avail_in, so this copy is in bounds.
        unsafe { window.copy_and_initialize(offset..offset + len, stream.next_in) };
    }

    // These can overflow, especially on windows where the integer type is u32 and input/output are
    // larger than 4GB.
    window_read::advance(&mut stream.next_in, &mut stream.total_in, len);

    len
}

pub(crate) fn zng_tr_stored_block(
    state: &mut State,
    window_range: core::ops::Range<usize>,
    is_last: bool,
) {
    state
        .bit_writer
        .emit_stored_frame(state.window.filled(), window_range, is_last);
}

#[inline]
pub(crate) fn fill_window(stream: &mut DeflateStream) {
    debug_assert!(stream.state.lookahead < MIN_LOOKAHEAD);

    let wsize = stream.state.w_size;

    loop {
        let state = &mut *stream.state;
        let mut more = window_slide::space(state.window_size, state.lookahead, state.strstart);

        // If the window is almost full and there is insufficient lookahead,
        // move the upper half to the lower one to make room in the upper half.
        if window_slide::needed(state.strstart, wsize) {
            self::slide_hash::slide_match_window(state);

            window_slide::reclaim(&mut more, wsize);
        }

        if stream.avail_in == 0 {
            break;
        }

        // If there was no sliding:
        //    strstart <= WSIZE+MAX_DIST-1 && lookahead <= MIN_LOOKAHEAD - 1 &&
        //    more == window_size - lookahead - strstart
        // => more >= window_size - (MIN_LOOKAHEAD-1 + WSIZE + MAX_DIST-1)
        // => more >= window_size - 2*WSIZE + 2
        // In the BIG_MEM or MMAP case (not yet supported),
        //   window_size == input_size + MIN_LOOKAHEAD  &&
        //   strstart + s->lookahead <= input_size => more >= MIN_LOOKAHEAD.
        // Otherwise, window_size == 2*WSIZE so more >= 2.
        // If there was sliding, more >= WSIZE. So in all cases, more >= 2.
        assert!(more >= 2, "more < 2");

        let n = read_buf_window(stream, stream.state.strstart + stream.state.lookahead, more);

        let state = &mut *stream.state;
        window_read::extend(&mut state.lookahead, n);

        // Initialize the hash value now that we have some input:
        if state.lookahead + state.insert >= STD_MIN_MATCH {
            let string = state.strstart - state.insert;
            if state.max_chain_length > 1024 {
                let v0 = state.window.filled()[string] as u32;
                let v1 = state.window.filled()[string + 1] as u32;
                state.ins_h = state.update_hash(v0, v1);
            } else if string >= 1 {
                state.quick_insert_string(string + 2 - STD_MIN_MATCH);
            }
            let mut count = state.insert;
            if state.lookahead == 1 {
                count -= 1;
            }
            if count > 0 {
                state.insert_string(string, count);
                state.insert -= count;
            }
        }

        // If the whole input has less than STD_MIN_MATCH bytes, ins_h is garbage,
        // but this is not important since only literal bytes will be emitted.

        if !(stream.state.lookahead < MIN_LOOKAHEAD && stream.avail_in != 0) {
            break;
        }
    }

    assert!(
        stream.state.strstart <= stream.state.window_size - MIN_LOOKAHEAD,
        "not enough room for search"
    );
}

/// Checks that symbol is a printing character (excluding space)
#[allow(unused)]
fn isgraph(c: u8) -> bool {
    (c > 0x20) && (c <= 0x7E)
}

fn send_dynamic_block(state: &mut State, lcodes: usize, dcodes: usize, blcodes: usize, last: bool) {
    state.bit_writer.emit_dynamic_frame(
        state.sym_buf.as_bytes(),
        &state.l_desc.dyn_tree,
        &state.d_desc.dyn_tree,
        &state.bl_desc.dyn_tree,
        lcodes,
        dcodes,
        blcodes,
        last,
    );
}

fn zng_tr_flush_block(
    stream: &mut DeflateStream,
    window_offset: Option<usize>,
    stored_len: u32,
    last: bool,
) {
    /* window_offset: offset of the input block into the window */
    /* stored_len: length of input block */
    /* last: one if this is the last block for a file */

    let mut opt_lenb;
    let static_lenb;
    let mut max_blindex = 0;

    let state = &mut stream.state;

    if state.sym_buf.is_empty() {
        opt_lenb = 0;
        static_lenb = 0;
        state.static_len = 7;
    } else if state.level > 0 {
        if stream.data_type == DataType::Unknown as i32 {
            stream.data_type = State::detect_data_type(&state.l_desc.dyn_tree) as i32;
        }

        max_blindex = tree_sequence::build(
            &mut state.l_desc,
            &mut state.d_desc,
            &mut state.bl_desc,
            &mut state.opt_len,
            &mut state.static_len,
        );

        // Determine the best encoding. Compute the block lengths in bytes.
        opt_lenb = block_cost::bytes(state.opt_len);
        static_lenb = block_cost::bytes(state.static_len);

        trace!(
            "\nopt {}({}) stat {}({}) stored {} lit {} ",
            opt_lenb,
            state.opt_len,
            static_lenb,
            state.static_len,
            stored_len,
            state.sym_buf.iter().count()
        );

        opt_lenb = block_cost::best(opt_lenb, static_lenb, state.strategy == Strategy::Fixed);
    } else {
        assert!(window_offset.is_some(), "lost buf");
        /* force a stored block */
        opt_lenb = stored_len as usize + 5;
        static_lenb = stored_len as usize + 5;
    }

    #[allow(clippy::unnecessary_unwrap)]
    if block_cost::stored_fits(stored_len, opt_lenb, window_offset.is_some()) {
        /* 4: two words for the lengths
         * The test buf != NULL is only necessary if LIT_BUFSIZE > WSIZE.
         * Otherwise we can't have processed more than WSIZE input bytes since
         * the last block flush, because compression would have been
         * successful. If LIT_BUFSIZE <= WSIZE, it is never too late to
         * transform a block into a stored block.
         */
        let window_offset = window_offset.unwrap();
        let range = window_offset..window_offset + stored_len as usize;
        zng_tr_stored_block(state, range, last);
    } else if static_lenb == opt_lenb {
        state.compress_block_static_trees(last);
    // cmpr_bits_add(s, s.static_len);
    } else {
        send_dynamic_block(
            state,
            state.l_desc.max_code + 1,
            state.d_desc.max_code + 1,
            max_blindex + 1,
            last,
        );
    }

    // TODO
    // This check is made mod 2^32, for files larger than 512 MB and unsigned long implemented on 32 bits.
    // assert_eq!(state.compressed_len, state.bits_sent, "bad compressed size");

    state.init_block();
    if last {
        state.bit_writer.emit_align();
    }

    // Tracev((stderr, "\ncomprlen {}(%lu) ", s->compressed_len>>3, s->compressed_len-7*last));
}

pub(crate) fn flush_block_only(stream: &mut DeflateStream, is_last: bool) {
    zng_tr_flush_block(
        stream,
        (stream.state.block_start >= 0).then_some(stream.state.block_start as usize),
        (stream.state.strstart as isize - stream.state.block_start) as u32,
        is_last,
    );

    stream.state.block_start = stream.state.strstart as isize;
    flush_pending(stream)
}

fn flush_bytes(stream: &mut DeflateStream, mut bytes: &[u8]) -> ControlFlow<ReturnCode> {
    let mut state = &mut stream.state;

    // we'll be using the pending buffer as temporary storage
    let mut beg = state.bit_writer.pending.pending().len(); /* start of bytes to update crc */

    while state.bit_writer.pending.remaining() < bytes.len() {
        let copy = state.bit_writer.pending.remaining();

        state.bit_writer.pending.extend(&bytes[..copy]);

        stream.adler = crc32(
            stream.adler as u32,
            &state.bit_writer.pending.pending()[beg..],
        ) as z_checksum;

        state.gzindex += copy;
        flush_pending(stream);
        state = &mut stream.state;

        // could not flush all the pending output
        if !state.bit_writer.pending.pending().is_empty() {
            state.last_flush = -1;
            return ControlFlow::Break(ReturnCode::Ok);
        }

        beg = 0;
        bytes = &bytes[copy..];
    }

    state.bit_writer.pending.extend(bytes);

    stream.adler = crc32(
        stream.adler as u32,
        &state.bit_writer.pending.pending()[beg..],
    ) as z_checksum;
    state.gzindex = 0;

    ControlFlow::Continue(())
}

pub fn deflate(stream: &mut DeflateStream, flush: DeflateFlush) -> ReturnCode {
    match stream.classify_entry(flush as i8) {
        stream::Entry::Error(err) => {
            stream.msg = err.error_message();
            return err;
        }
        stream::Entry::Stored => {
            // SAFETY: stream validation and the raw profile retain valid disjoint storage.
            let result = unsafe { stream.deflate_stored_raw_controller(flush as i8) };
            if result == ReturnCode::BufError {
                stream.msg = result.error_message();
            }
            return result;
        }
        stream::Entry::Other => {}
    }

    let old_flush = stream.state.last_flush;
    stream.state.last_flush = flush as i8;

    /* Flush as much pending output as possible */
    if !stream.state.bit_writer.pending.pending().is_empty() {
        flush_pending(stream);
        if stream.avail_out == 0 {
            /* Since avail_out is 0, deflate will be called again with
             * more output space, but possibly with both pending and
             * avail_in equal to zero. There won't be anything to do,
             * but this is not an error situation so make sure we
             * return OK instead of BUF_ERROR at next call of deflate:
             */
            stream.state.last_flush = -1;
            return ReturnCode::Ok;
        }

        /* Make sure there is something to do and avoid duplicate consecutive
         * flushes. For repeated and useless calls with Z_FINISH, we keep
         * returning Z_STREAM_END instead of Z_BUF_ERROR.
         */
    } else if stream.avail_in == 0
        && rank_flush(flush as i8) <= rank_flush(old_flush)
        && flush != DeflateFlush::Finish
    {
        let err = ReturnCode::BufError;
        stream.msg = err.error_message();
        return err;
    }

    /* User must not provide more input after the first FINISH: */
    if stream.state.status == Status::Finish && stream.avail_in != 0 {
        let err = ReturnCode::BufError;
        stream.msg = err.error_message();
        return err;
    }

    /* Write the header */
    if stream.state.status == Status::Init && stream.state.wrap == 0 {
        stream.state.status = Status::Busy;
    }

    if stream.state.status == Status::Init {
        let header = stream.state.header();
        stream
            .state
            .bit_writer
            .pending
            .extend(&header.to_be_bytes());

        /* Save the adler32 of the preset dictionary: */
        if stream.state.strstart != 0 {
            let adler = stream.adler as u32;
            stream.state.bit_writer.pending.extend(&adler.to_be_bytes());
        }

        stream.adler = ADLER32_INITIAL_VALUE as _;
        stream.state.status = Status::Busy;

        // compression must start with an empty pending buffer
        flush_pending(stream);

        if !stream.state.bit_writer.pending.pending().is_empty() {
            stream.state.last_flush = -1;

            return ReturnCode::Ok;
        }
    }

    if stream.state.status == Status::GZip {
        /* gzip header */
        stream.state.crc_fold = Crc32Fold::new();

        stream.state.bit_writer.pending.extend(&[31, 139, 8]);

        let extra_flags = if stream.state.level == 9 {
            2
        } else if stream.state.strategy >= Strategy::HuffmanOnly || stream.state.level < 2 {
            4
        } else {
            0
        };

        match &stream.state.gzhead {
            None => {
                let bytes = [0, 0, 0, 0, 0, extra_flags, gz_header::OS_CODE];
                stream.state.bit_writer.pending.extend(&bytes);
                stream.state.status = Status::Busy;

                /* Compression must start with an empty pending buffer */
                flush_pending(stream);
                if !stream.state.bit_writer.pending.pending().is_empty() {
                    stream.state.last_flush = -1;
                    return ReturnCode::Ok;
                }
            }
            Some(gzhead) => {
                stream.state.bit_writer.pending.extend(&[gzhead.flags()]);
                let bytes = (gzhead.time as u32).to_le_bytes();
                stream.state.bit_writer.pending.extend(&bytes);
                stream
                    .state
                    .bit_writer
                    .pending
                    .extend(&[extra_flags, gzhead.os as u8]);

                if !gzhead.extra.is_null() {
                    let bytes = (gzhead.extra_len as u16).to_le_bytes();
                    stream.state.bit_writer.pending.extend(&bytes);
                }

                if gzhead.hcrc != 0 {
                    stream.adler = crc32(
                        stream.adler as u32,
                        stream.state.bit_writer.pending.pending(),
                    ) as z_checksum
                }

                stream.state.gzindex = 0;
                stream.state.status = Status::Extra;
            }
        }
    }

    if stream.state.status == Status::Extra {
        if let Some(gzhead) = stream.state.gzhead.as_ref() {
            if !gzhead.extra.is_null() {
                let gzhead_extra = gzhead.extra;

                let extra = unsafe {
                    core::slice::from_raw_parts(
                        // SAFETY: gzindex is always less than extra_len, and the user
                        // guarantees the pointer is valid for extra_len.
                        gzhead_extra.add(stream.state.gzindex),
                        (gzhead.extra_len & 0xffff) as usize - stream.state.gzindex,
                    )
                };

                if let ControlFlow::Break(err) = flush_bytes(stream, extra) {
                    return err;
                }
            }
        }
        stream.state.status = Status::Name;
    }

    if stream.state.status == Status::Name {
        if let Some(gzhead) = stream.state.gzhead.as_ref() {
            if !gzhead.name.is_null() {
                // SAFETY: user satisfies precondition that gzhead.name is a C string.
                let gzhead_name = unsafe { CStr::from_ptr(gzhead.name.cast()) };
                let bytes = gzhead_name.to_bytes_with_nul();
                if let ControlFlow::Break(err) = flush_bytes(stream, bytes) {
                    return err;
                }
            }
            stream.state.status = Status::Comment;
        }
    }

    if stream.state.status == Status::Comment {
        if let Some(gzhead) = stream.state.gzhead.as_ref() {
            if !gzhead.comment.is_null() {
                // SAFETY: user satisfies precondition that gzhead.name is a C string.
                let gzhead_comment = unsafe { CStr::from_ptr(gzhead.comment.cast()) };
                let bytes = gzhead_comment.to_bytes_with_nul();
                if let ControlFlow::Break(err) = flush_bytes(stream, bytes) {
                    return err;
                }
            }
            stream.state.status = Status::Hcrc;
        }
    }

    if stream.state.status == Status::Hcrc {
        if let Some(gzhead) = stream.state.gzhead.as_ref() {
            if gzhead.hcrc != 0 {
                let bytes = (stream.adler as u16).to_le_bytes();
                if let ControlFlow::Break(err) = flush_bytes(stream, &bytes) {
                    return err;
                }
            }
        }

        stream.state.status = Status::Busy;

        // compression must start with an empty pending buffer
        flush_pending(stream);
        if !stream.state.bit_writer.pending.pending().is_empty() {
            stream.state.last_flush = -1;
            return ReturnCode::Ok;
        }
    }

    // Start a new block or continue the current one.
    let state = &mut stream.state;
    if stream.avail_in != 0
        || state.lookahead != 0
        || (flush != DeflateFlush::NoFlush && state.status != Status::Finish)
    {
        let bstate = self::algorithm::run(stream, flush);

        let state = &mut stream.state;

        if matches!(bstate, BlockState::FinishStarted | BlockState::FinishDone) {
            state.status = Status::Finish;
        }

        match bstate {
            BlockState::NeedMore | BlockState::FinishStarted => {
                if stream.avail_out == 0 {
                    state.last_flush = -1; /* avoid BUF_ERROR next call, see above */
                }
                return ReturnCode::Ok;
                /* If flush != Z_NO_FLUSH && avail_out == 0, the next call
                 * of deflate should use the same flush parameter to make sure
                 * that the flush is complete. So we don't have to output an
                 * empty block here, this will be done at next call. This also
                 * ensures that for a very small output buffer, we emit at most
                 * one empty block.
                 */
            }
            BlockState::BlockDone => {
                match flush {
                    DeflateFlush::NoFlush => unreachable!("condition of inner surrounding if"),
                    DeflateFlush::PartialFlush => {
                        state.bit_writer.align();
                    }
                    DeflateFlush::SyncFlush => {
                        // add an empty stored block that is marked as not final. This is useful for
                        // parallel deflate where we want to make sure the intermediate blocks are not
                        // marked as "last block".
                        zng_tr_stored_block(state, 0..0, false);
                    }
                    DeflateFlush::FullFlush => {
                        // add an empty stored block that is marked as not final. This is useful for
                        // parallel deflate where we want to make sure the intermediate blocks are not
                        // marked as "last block".
                        zng_tr_stored_block(state, 0..0, false);

                        state.head.clear(); // forget history

                        if state.lookahead == 0 {
                            state.strstart = 0;
                            state.block_start = 0;
                            state.insert = 0;
                        }
                    }
                    DeflateFlush::Block => { /* fall through */ }
                    DeflateFlush::Finish => unreachable!("condition of outer surrounding if"),
                }

                flush_pending(stream);

                if stream.avail_out == 0 {
                    stream.state.last_flush = -1; /* avoid BUF_ERROR at next call, see above */
                    return ReturnCode::Ok;
                }
            }
            BlockState::FinishDone => { /* do nothing */ }
        }
    }

    if flush != DeflateFlush::Finish {
        return ReturnCode::Ok;
    }

    // write the trailer
    if stream.state.wrap == 2 {
        let crc_fold = core::mem::take(&mut stream.state.crc_fold);
        stream.adler = crc_fold.finish() as z_checksum;

        let adler = stream.adler as u32;
        stream.state.bit_writer.pending.extend(&adler.to_le_bytes());

        let total_in = stream.total_in as u32;
        stream
            .state
            .bit_writer
            .pending
            .extend(&total_in.to_le_bytes());
    } else if stream.state.wrap == 1 {
        let adler = stream.adler as u32;
        stream.state.bit_writer.pending.extend(&adler.to_be_bytes());
    }

    flush_pending(stream);

    // If avail_out is zero, the application will call deflate again to flush the rest.
    if stream.state.wrap > 0 {
        stream.state.wrap = -stream.state.wrap; /* write the trailer only once! */
    }

    if stream.state.bit_writer.pending.pending().is_empty() {
        assert_eq!(stream.state.bit_writer.bits_valid, 0, "bi_buf not flushed");
        return ReturnCode::StreamEnd;
    }
    ReturnCode::Ok
}

pub(crate) fn flush_pending(stream: &mut DeflateStream) {
    // SAFETY: next_out is writable for avail_out bytes and disjoint from pending.
    // The writer returns without accessing next_out when nothing can be copied.
    unsafe {
        stream.flush_to_raw_output();
    }
}

/// Compresses `input` into the provided `output` buffer.
///
/// Returns a subslice of `output` containing the compressed bytes and a
/// [`ReturnCode`] indicating the result of the operation. Returns [`ReturnCode::BufError`] if
/// there is insufficient output space.
///
/// Use [`compress_bound`] for an upper bound on how large the output buffer needs to be.
///
/// # Example
///
/// ```
/// # use zlib_rs::*;
/// # fn foo(input: &[u8]) {
/// let mut buf = vec![0u8; compress_bound(input.len())];
/// let (compressed, rc) = compress_slice(&mut buf, input, DeflateConfig::default());
/// # }
/// ```
pub fn compress_slice<'a>(
    output: &'a mut [u8],
    input: &[u8],
    config: DeflateConfig,
) -> (&'a mut [u8], ReturnCode) {
    // SAFETY: a [u8] is a valid [MaybeUninit<u8>].
    let output_uninit = unsafe {
        core::slice::from_raw_parts_mut(output.as_mut_ptr() as *mut MaybeUninit<u8>, output.len())
    };

    compress(output_uninit, input, config)
}

pub fn compress<'a>(
    output: &'a mut [MaybeUninit<u8>],
    input: &[u8],
    config: DeflateConfig,
) -> (&'a mut [u8], ReturnCode) {
    compress_with_flush(output, input, config, DeflateFlush::Finish)
}

pub fn compress_slice_with_flush<'a>(
    output: &'a mut [u8],
    input: &[u8],
    config: DeflateConfig,
    flush: DeflateFlush,
) -> (&'a mut [u8], ReturnCode) {
    // SAFETY: a [u8] is a valid [MaybeUninit<u8>], and `compress_with_flush` never uninitializes previously initialized memory.
    let output_uninit = unsafe {
        core::slice::from_raw_parts_mut(output.as_mut_ptr() as *mut MaybeUninit<u8>, output.len())
    };

    compress_with_flush(output_uninit, input, config, flush)
}

pub fn compress_with_flush<'a>(
    output: &'a mut [MaybeUninit<u8>],
    input: &[u8],
    config: DeflateConfig,
    final_flush: DeflateFlush,
) -> (&'a mut [u8], ReturnCode) {
    let mut stream = z_stream {
        next_in: input.as_ptr() as *mut u8,
        avail_in: 0, // for special logic in the first  iteration
        total_in: 0,
        next_out: output.as_mut_ptr() as *mut u8,
        avail_out: 0, // for special logic on the first iteration
        total_out: 0,
        msg: core::ptr::null_mut(),
        state: core::ptr::null_mut(),
        zalloc: None,
        zfree: None,
        opaque: core::ptr::null_mut(),
        data_type: 0,
        adler: 0,
        reserved: 0,
    };

    let err = init(&mut stream, config);
    if err != ReturnCode::Ok {
        return (&mut [], err);
    }

    let max = core::ffi::c_uint::MAX as usize;

    let mut left = output.len();
    let mut source_len = input.len();

    let return_code = loop {
        if stream.avail_out == 0 {
            stream.avail_out = Ord::min(left, max) as _;
            left -= stream.avail_out as usize;
        }

        if stream.avail_in == 0 {
            stream.avail_in = Ord::min(source_len, max) as _;
            source_len -= stream.avail_in as usize;
        }

        let flush = if source_len > 0 {
            DeflateFlush::NoFlush
        } else {
            final_flush
        };

        let err = if let Some(stream) = unsafe { DeflateStream::from_stream_mut(&mut stream) } {
            deflate(stream, flush)
        } else {
            ReturnCode::StreamError
        };

        match err {
            ReturnCode::Ok => continue,
            ReturnCode::StreamEnd => break ReturnCode::Ok,
            _ => break err,
        }
    };

    // SAFETY: we have now initialized these bytes
    let output_slice = unsafe {
        core::slice::from_raw_parts_mut(output.as_mut_ptr() as *mut u8, stream.total_out as usize)
    };

    // may DataError if insufficient output space
    let mut stream = MaybeUninit::new(stream);
    let _ = end(&mut stream);

    (output_slice, return_code)
}

/// Returns the upper bound on the compressed size for an input of `source_len` bytes.
///
/// When compression has this much space available, it will never fail because of insufficient
/// output space.
///
/// # Example
///
/// ```
/// # use zlib_rs::*;
///
/// assert_eq!(compress_bound(1024), 1161);
/// assert_eq!(compress_bound(4096), 4617);
/// assert_eq!(compress_bound(65536), 73737);
///
/// # fn foo(input: &[u8]) {
/// let mut buf = vec![0u8; compress_bound(input.len())];
/// let (compressed, rc) = compress_slice(&mut buf, input, DeflateConfig::default());
/// # }
/// ```
pub const fn compress_bound(source_len: usize) -> usize {
    compress_bound_help(source_len, ZLIB_WRAPLEN)
}

const fn compress_bound_help(source_len: usize, wrap_len: usize) -> usize {
    source_len // The source size itself */
        // Always at least one byte for any input
        .wrapping_add(if source_len == 0 { 1 } else { 0 })
        // One extra byte for lengths less than 9
        .wrapping_add(if source_len < 9 { 1 } else { 0 })
        // Source encoding overhead, padded to next full byte
        .wrapping_add(deflate_quick_overhead(source_len))
        // Deflate block overhead bytes
        .wrapping_add(DEFLATE_BLOCK_OVERHEAD)
        // none, zlib or gzip wrapper
        .wrapping_add(wrap_len)
}

#[cfg(test)]
impl Heap {
    /// Construct the initial heap, with least frequent element in
    /// heap[1]. The sons of heap[n] are heap[2*n] and heap[2*n+1]. heap[0] is not used.
    #[cfg(test)]
    fn initialize(&mut self, tree: &mut [Value]) -> isize {
        heap_init::initialize(
            tree,
            &mut self.heap,
            &mut self.depth,
            &mut self.heap_len,
            &mut self.heap_max,
        )
    }

    #[cfg(test)]
    fn pqdownheap(&mut self, tree: &[Value], k: usize) {
        heap_sift::sift(tree, &mut self.heap, &self.depth, self.heap_len, k);
    }
}

/// # Safety
///
/// The caller must guarantee:
///
/// * If `head` is `Some`
///     - `head.extra` is `NULL` or is readable for at least `head.extra_len` bytes
///     - `head.name` is `NULL` or satisfies the requirements of [`core::ffi::CStr::from_ptr`]
///     - `head.comment` is `NULL` or satisfies the requirements of [`core::ffi::CStr::from_ptr`]
pub unsafe fn set_header<'a>(
    stream: &mut DeflateStream<'a>,
    head: Option<&'a mut gz_header>,
) -> ReturnCode {
    if stream.state.wrap != 2 {
        ReturnCode::StreamError
    } else {
        stream.state.gzhead = head;
        ReturnCode::Ok
    }
}

// zlib format overhead
const ZLIB_WRAPLEN: usize = 6;
// gzip format overhead
const GZIP_WRAPLEN: usize = 18;

const DEFLATE_HEADER_BITS: usize = 3;
const DEFLATE_EOBS_BITS: usize = 15;
const DEFLATE_PAD_BITS: usize = 6;
const DEFLATE_BLOCK_OVERHEAD: usize =
    (DEFLATE_HEADER_BITS + DEFLATE_EOBS_BITS + DEFLATE_PAD_BITS) >> 3;

const DEFLATE_QUICK_LIT_MAX_BITS: usize = 9;
const fn deflate_quick_overhead(x: usize) -> usize {
    let sum = x
        .wrapping_mul(DEFLATE_QUICK_LIT_MAX_BITS - 8)
        .wrapping_add(7);

    // imitate zlib-ng rounding behavior (on windows, c_ulong is 32 bits)
    (sum as core::ffi::c_ulong >> 3) as usize
}

/// For the default windowBits of 15 and memLevel of 8, this function returns
/// a close to exact, as well as small, upper bound on the compressed size.
/// They are coded as constants here for a reason--if the #define's are
/// changed, then this function needs to be changed as well.  The return
/// value for 15 and 8 only works for those exact settings.
///
/// For any setting other than those defaults for windowBits and memLevel,
/// the value returned is a conservative worst case for the maximum expansion
/// resulting from using fixed blocks instead of stored blocks, which deflate
/// can emit on compressed data for some combinations of the parameters.
///
/// This function could be more sophisticated to provide closer upper bounds for
/// every combination of windowBits and memLevel.  But even the conservative
/// upper bound of about 14% expansion does not seem onerous for output buffer
/// allocation.
pub fn bound(stream: Option<&mut DeflateStream>, source_len: usize) -> usize {
    // on windows, c_ulong is only a 32-bit integer
    let mask = core::ffi::c_ulong::MAX as usize;

    // conservative upper bound for compressed data
    let comp_len = source_len
        .wrapping_add((source_len.wrapping_add(7) & mask) >> 3)
        .wrapping_add((source_len.wrapping_add(63) & mask) >> 6)
        .wrapping_add(5);

    let Some(stream) = stream else {
        // return conservative bound plus zlib wrapper
        return comp_len.wrapping_add(6);
    };

    /* compute wrapper length */
    let wrap_len = match stream.state.wrap {
        0 => {
            // raw deflate
            0
        }
        1 => {
            // zlib wrapper
            if stream.state.strstart != 0 {
                ZLIB_WRAPLEN + 4
            } else {
                ZLIB_WRAPLEN
            }
        }
        2 => {
            // gzip wrapper
            let mut gz_wrap_len = GZIP_WRAPLEN;

            if let Some(header) = &stream.state.gzhead {
                if !header.extra.is_null() {
                    gz_wrap_len += 2 + header.extra_len as usize;
                }

                let mut c_string = header.name;
                if !c_string.is_null() {
                    loop {
                        gz_wrap_len += 1;
                        // SAFETY: user guarantees header.name is a valid C string.
                        unsafe {
                            if *c_string == 0 {
                                break;
                            }
                            c_string = c_string.add(1);
                        }
                    }
                }

                let mut c_string = header.comment;
                if !c_string.is_null() {
                    loop {
                        gz_wrap_len += 1;
                        // SAFETY: user guarantees header.comment is a valid C string.
                        unsafe {
                            if *c_string == 0 {
                                break;
                            }
                            c_string = c_string.add(1);
                        }
                    }
                }

                if header.hcrc != 0 {
                    gz_wrap_len += 2;
                }
            }

            gz_wrap_len
        }
        _ => {
            // default
            ZLIB_WRAPLEN
        }
    };

    if stream.state.w_bits() != MAX_WBITS as u32 || HASH_BITS < 15 {
        if stream.state.level == 0 {
            /* upper bound for stored blocks with length 127 (memLevel == 1) ~4% overhead plus a small constant */
            source_len
                .wrapping_add(source_len >> 5)
                .wrapping_add(source_len >> 7)
                .wrapping_add(source_len >> 11)
                .wrapping_add(7)
                .wrapping_add(wrap_len)
        } else {
            comp_len.wrapping_add(wrap_len)
        }
    } else {
        compress_bound_help(source_len, wrap_len)
    }
}

/// # Safety
///
/// The `dictionary` must have enough space for the dictionary.
pub unsafe fn get_dictionary(stream: &DeflateStream<'_>, dictionary: *mut u8) -> usize {
    let s = &stream.state;
    let len = Ord::min(s.strstart + s.lookahead, s.w_size);

    if !dictionary.is_null() && len > 0 {
        unsafe {
            core::ptr::copy_nonoverlapping(
                s.window.as_ptr().add(s.strstart + s.lookahead - len),
                dictionary,
                len,
            );
        }
    }

    len
}

impl DeflateAllocOffsets {
    fn new(window_bits: usize, lit_bufsize: usize) -> Self {
        const {
            assert!(core::mem::size_of::<State>() <= allocation_layout::MAX_STATE_SIZE);
            assert!(core::mem::align_of::<State>() == allocation_layout::ALIGN_SIZE);
            assert!(core::mem::size_of::<Pos>() == allocation_layout::POS_SIZE);
        }
        allocation_layout::for_state_size(core::mem::size_of::<State>(), window_bits, lit_bufsize)
    }
}

#[cfg(test)]
mod test {
    use crate::{
        inflate::{decompress_slice, InflateConfig, InflateStream},
        InflateFlush,
    };

    use super::*;

    use core::{ffi::CStr, sync::atomic::AtomicUsize};

    #[test]
    fn detect_data_type_basic() {
        let empty = || [Value::new(0, 0); LITERALS];

        assert_eq!(State::detect_data_type(&empty()), DataType::Binary);

        let mut binary = empty();
        binary[0] = Value::new(1, 0);
        assert_eq!(State::detect_data_type(&binary), DataType::Binary);

        let mut text = empty();
        text[b'\r' as usize] = Value::new(1, 0);
        assert_eq!(State::detect_data_type(&text), DataType::Text);

        let mut text = empty();
        text[b'a' as usize] = Value::new(1, 0);
        assert_eq!(State::detect_data_type(&text), DataType::Text);

        let mut non_text = empty();
        non_text[7] = Value::new(1, 0);
        assert_eq!(State::detect_data_type(&non_text), DataType::Binary);
    }

    #[test]
    fn from_stream_mut() {
        unsafe {
            assert!(DeflateStream::from_stream_mut(core::ptr::null_mut()).is_none());

            let mut stream = z_stream::default();
            assert!(DeflateStream::from_stream_mut(&mut stream).is_none());

            // state is still NULL
            assert!(DeflateStream::from_stream_mut(&mut stream).is_none());

            init(&mut stream, DeflateConfig::default());
            let stream = DeflateStreamPartiallyInit::from_stream_mut(&mut stream).unwrap();

            assert!(end(stream.as_maybe_uninit()).is_ok());
        }
    }

    #[test]
    fn entry_validation_preserves_error_priority_and_stored_selection() {
        let mut raw = z_stream::default();
        assert_eq!(
            init(
                &mut raw,
                DeflateConfig {
                    level: 0,
                    window_bits: -15,
                    ..DeflateConfig::default()
                }
            ),
            ReturnCode::Ok
        );
        let stream = unsafe { DeflateStream::from_stream_mut(&mut raw) }.unwrap();
        let mut output = [0xa5; 16];
        for (null_output, input_len, capacity, status, flush, expected) in [
            (
                true,
                0,
                0,
                Status::Init,
                DeflateFlush::Finish,
                ReturnCode::StreamError,
            ),
            (
                false,
                1,
                0,
                Status::Init,
                DeflateFlush::Finish,
                ReturnCode::StreamError,
            ),
            (
                false,
                0,
                0,
                Status::Init,
                DeflateFlush::Finish,
                ReturnCode::BufError,
            ),
            (
                false,
                0,
                0,
                Status::Finish,
                DeflateFlush::NoFlush,
                ReturnCode::StreamError,
            ),
            (
                false,
                0,
                16,
                Status::Finish,
                DeflateFlush::NoFlush,
                ReturnCode::StreamError,
            ),
        ] {
            stream.next_in = core::ptr::null_mut();
            stream.avail_in = input_len;
            stream.next_out = if null_output {
                core::ptr::null_mut()
            } else {
                output.as_mut_ptr()
            };
            stream.avail_out = capacity;
            stream.state.status = status;
            assert_eq!(deflate(stream, flush), expected);
            assert_eq!(stream.msg, expected.error_message());
            assert_eq!(stream.avail_in, input_len);
            assert_eq!(stream.avail_out, capacity);
            assert_eq!((stream.total_in, stream.total_out), (0, 0));
            assert_eq!(stream.state.status, status);
            assert_eq!(output, [0xa5; 16]);
        }
        stream.state.status = Status::Init;
        assert_eq!(stream.classify_entry(0), stream::Entry::Stored);
        assert_eq!(stream.classify_entry(4), stream::Entry::Stored);
        assert_eq!(stream.classify_entry(2), stream::Entry::Other);
        stream.state.level = 1;
        assert_eq!(stream.classify_entry(4), stream::Entry::Other);
        assert!(end(unsafe { stream.as_partially_init().as_maybe_uninit() }).is_ok());
    }

    #[test]
    fn tune_small_chain_budgets_roundtrip() {
        use crate::inflate::{decompress_slice, InflateConfig};

        for level in [2, 6] {
            for good_length in [0, 258] {
                for max_chain in 0..=4 {
                    let mut raw = z_stream::default();
                    assert_eq!(
                        init(
                            &mut raw,
                            DeflateConfig {
                                level,
                                window_bits: -15,
                                ..DeflateConfig::default()
                            }
                        ),
                        ReturnCode::Ok
                    );
                    let stream = unsafe { DeflateStream::from_stream_mut(&mut raw) }.unwrap();
                    assert_eq!(
                        tune(stream, good_length, 258, 258, max_chain),
                        ReturnCode::Ok
                    );
                    let mut input = Vec::new();
                    for byte in 0..128 {
                        input.extend_from_slice(b"abcdefgh");
                        input.push(byte);
                    }
                    let original = input.clone();
                    let mut wire = vec![0xa5; input.len() * 2 + 64];
                    stream.next_in = input.as_mut_ptr();
                    stream.avail_in = input.len() as u32;
                    stream.next_out = wire.as_mut_ptr();
                    stream.avail_out = wire.len() as u32;
                    assert_eq!(deflate(stream, DeflateFlush::Finish), ReturnCode::StreamEnd);
                    let written = stream.total_out as usize;
                    assert_eq!(stream.total_in as usize, input.len());
                    assert!(wire[written..].iter().all(|byte| *byte == 0xa5));
                    let mut output = vec![0xa5; input.len() + 16];
                    let (decoded, code) = decompress_slice(
                        &mut output,
                        &wire[..written],
                        InflateConfig { window_bits: -15 },
                    );
                    assert_eq!(code, ReturnCode::Ok);
                    assert_eq!(decoded, original);
                    assert!(output[input.len()..].iter().all(|byte| *byte == 0xa5));
                    assert_eq!(input, original);
                    assert!(end(unsafe { stream.as_partially_init().as_maybe_uninit() }).is_ok());
                }
            }
        }
    }

    #[test]
    fn reset_keep_preserves_search_history_and_resets_wrapper_accounting() {
        for window_bits in [-15, 15, 31] {
            let mut raw = z_stream::default();
            assert_eq!(
                init(
                    &mut raw,
                    DeflateConfig {
                        window_bits,
                        ..DeflateConfig::default()
                    }
                ),
                ReturnCode::Ok
            );
            let stream = unsafe { DeflateStream::from_stream_mut(&mut raw) }.unwrap();
            let mut input = vec![b'a'; 512];
            let mut wire = vec![0; 1024];
            stream.next_in = input.as_mut_ptr();
            stream.avail_in = input.len() as u32;
            stream.next_out = wire.as_mut_ptr();
            stream.avail_out = wire.len() as u32;
            assert_eq!(deflate(stream, DeflateFlush::NoFlush), ReturnCode::Ok);
            assert_eq!(tune(stream, 17, 19, 23, 29), ReturnCode::Ok);

            let positions = |state: &State<'_>| {
                (
                    state.strstart,
                    state.block_start,
                    state.lookahead,
                    state.insert,
                    state.match_start,
                    state.prev_match,
                    state.prev_length,
                    state.match_available,
                    state.ins_h,
                    state.window_size,
                    state.block_open,
                )
            };
            let before = positions(stream.state);
            let heads = stream.state.head.as_mut_slice().to_vec();
            let io = (
                stream.next_in,
                stream.avail_in,
                stream.next_out,
                stream.avail_out,
            );
            stream.state.crc_fold.fold(b"retained checksum", 0);
            let previous_crc = stream.state.crc_fold.finish();
            assert_ne!(previous_crc, 0);
            stream.state.wrap = -stream.state.wrap;
            stream.state.bit_writer.bit_buffer = 1;
            stream.state.bit_writer.bits_valid = 1;

            assert_eq!(
                reset_keep(unsafe { stream.as_partially_init() }),
                ReturnCode::Ok
            );
            assert_eq!(positions(stream.state), before);
            assert_eq!(stream.state.head.as_mut_slice(), heads);
            assert_eq!(
                (
                    stream.state.good_match,
                    stream.state.max_lazy_match,
                    stream.state.nice_match,
                    stream.state.max_chain_length,
                ),
                (17, 19, 23, 29)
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
            assert_eq!(stream.total_in, 0);
            assert_eq!(stream.total_out, 0);
            assert!(stream.msg.is_null());
            assert_eq!(stream.data_type, crate::c_api::Z_UNKNOWN);
            assert_eq!(stream.state.last_flush, -2);
            assert_eq!(stream.state.bit_writer.bits_valid, 0);
            assert_eq!(stream.state.bit_writer.bit_buffer, 0);
            assert!(stream.state.bit_writer.pending.pending().is_empty());
            assert_eq!(
                stream.state.status,
                if window_bits == 31 {
                    Status::GZip
                } else {
                    Status::Init
                }
            );
            assert!(stream.state.wrap >= 0);
            assert_eq!(stream.adler, if window_bits == 31 { 0 } else { 1 });
            assert_eq!(
                stream.state.crc_fold.finish(),
                if window_bits == 31 { 0 } else { previous_crc }
            );
            assert!(end(unsafe { stream.as_partially_init().as_maybe_uninit() }).is_ok());
        }
    }

    #[test]
    fn reset_restores_search_configuration_and_reuses_raw_encoder() {
        for level in 0..=9 {
            let mut raw = z_stream::default();
            assert_eq!(
                init(
                    &mut raw,
                    DeflateConfig {
                        level,
                        window_bits: -15,
                        ..DeflateConfig::default()
                    }
                ),
                ReturnCode::Ok
            );
            let stream = unsafe { DeflateStream::from_stream_mut(&mut raw) }.unwrap();
            let settings = |state: &State<'_>| {
                (
                    state.good_match,
                    state.max_lazy_match,
                    state.nice_match,
                    state.max_chain_length,
                    matches!(state.hash_calc_variant, HashCalcVariant::Roll),
                )
            };
            let initial = settings(stream.state);
            let mut input: Vec<u8> = (0..512).map(|i| (i % 31) as u8).collect();
            let mut wire = vec![0xa5; 1024];
            let mut first = Vec::new();
            for pass in 0..2 {
                stream.next_in = input.as_mut_ptr();
                stream.avail_in = input.len() as u32;
                stream.next_out = wire.as_mut_ptr();
                stream.avail_out = wire.len() as u32;
                assert_eq!(deflate(stream, DeflateFlush::Finish), ReturnCode::StreamEnd);
                let length = stream.total_out as usize;
                if pass == 0 {
                    first.extend_from_slice(&wire[..length]);
                    assert_eq!(tune(stream, 17, 19, 23, 29), ReturnCode::Ok);
                    stream.state.head.as_mut_slice().fill(u16::MAX);
                    assert_eq!(reset(unsafe { stream.as_partially_init() }), ReturnCode::Ok);
                    assert_eq!(settings(stream.state), initial);
                    assert!(stream
                        .state
                        .head
                        .as_mut_slice()
                        .iter()
                        .all(|head| *head == 0));
                    assert_eq!(stream.total_in, 0);
                    assert_eq!(stream.total_out, 0);
                    wire.fill(0xa5);
                } else {
                    assert_eq!(&wire[..length], first);
                    let mut output = vec![0; input.len()];
                    let (decoded, code) = decompress_slice(
                        &mut output,
                        &wire[..length],
                        InflateConfig { window_bits: -15 },
                    );
                    assert_eq!(code, ReturnCode::Ok);
                    assert_eq!(decoded, input);
                }
            }
            assert!(end(unsafe { stream.as_partially_init().as_maybe_uninit() }).is_ok());
        }
    }

    #[test]
    fn stored_finish_roundtrip_with_exact_and_spare_capacity() {
        for length in [0usize, 1, 511, 512, 65535] {
            for spare in [0usize, 17] {
                let mut input: Vec<u8> = (0..length).map(|i| (i % 251) as u8).collect();
                let original = input.clone();
                let mut wire = vec![0xa5; length + 7 + spare];
                let mut raw = z_stream::default();
                assert_eq!(
                    init(
                        &mut raw,
                        DeflateConfig {
                            level: 0,
                            window_bits: -15,
                            ..DeflateConfig::default()
                        }
                    ),
                    ReturnCode::Ok
                );
                let encoder = unsafe { DeflateStream::from_stream_mut(&mut raw) }.unwrap();
                encoder.next_in = input.as_mut_ptr();
                encoder.avail_in = length as u32;
                encoder.next_out = wire[1..].as_mut_ptr();
                encoder.avail_out = (length + 5 + spare) as u32;
                assert_eq!(
                    deflate(encoder, DeflateFlush::Finish),
                    ReturnCode::StreamEnd
                );
                assert_eq!(encoder.avail_in, 0);
                assert_eq!(encoder.avail_out, spare as u32);
                assert_eq!(encoder.total_in as usize, length);
                assert_eq!(encoder.total_out as usize, length + 5);
                assert!(end(unsafe { encoder.as_partially_init().as_maybe_uninit() }).is_ok());
                assert_eq!(input, original);
                assert_eq!(wire[0], 0xa5);
                assert!(wire[length + 6..].iter().all(|byte| *byte == 0xa5));

                let mut output = vec![0x5a; length + 7 + spare];
                let (decoded, code) = decompress_slice(
                    &mut output[1..length + 6 + spare],
                    &wire[1..length + 6],
                    InflateConfig { window_bits: -15 },
                );
                assert_eq!(code, ReturnCode::Ok);
                assert_eq!(decoded, original);
                assert_eq!(output[0], 0x5a);
                assert!(output[length + 1..].iter().all(|byte| *byte == 0x5a));
            }
        }
    }

    #[test]
    #[cfg(feature = "rust-allocator")]
    fn stored_roundtrip_releases_in_place_state_view() {
        for length in [0usize, 37, 65535] {
            let layout = DeflateAllocOffsets::new(15, 16384);
            let mut arena = vec![MaybeUninit::new(0xa5u8); layout.total_size + 2];
            let allocation =
                core::ptr::NonNull::new(unsafe { arena.as_mut_ptr().add(1).cast::<u8>() }).unwrap();
            let parts = unsafe {
                allocation_partition::partition::<State<'static>>(
                    allocation.as_ptr(),
                    &layout,
                    32768,
                    16384,
                )
            };
            let storage = unsafe {
                allocation_partition::initialize_region(parts.window, 65536, 0);
                allocation_partition::initialize_region(parts.prev, 32768, 0);
                allocation_partition::initialize_region(
                    parts.head as *mut Pos,
                    hash_value::HASH_SIZE,
                    0,
                );
                state::StateStorage {
                    window: Window::from_raw_parts(parts.window, 15),
                    prev: hash_chain::HashChain::from_raw_parts(parts.prev, 32768),
                    head: hash_head::HashHead::from_ptr(parts.head),
                    pending: Pending::from_raw_parts(parts.pending.cast(), 65536),
                    sym_buf: SymBuf::from_raw_parts(parts.symbols, 16384),
                    allocation_start: allocation,
                    total_allocation_size: layout.total_size,
                }
            };
            let state: State<'static> = State::from_allocated_storage(
                storage,
                32768,
                16384,
                0,
                0,
                Strategy::Default,
                Crc32Fold::new(),
            );
            unsafe { allocation_partition::write_state(parts.state, state) };
            let mut input: Vec<u8> = (0..length).map(|i| (i % 251) as u8).collect();
            let original = input.clone();
            let mut wire = vec![0xa5; length + 22];
            {
                let mut stream = DeflateStreamView {
                    next_in: input.as_mut_ptr(),
                    avail_in: length as u32,
                    total_in: 0,
                    next_out: wire.as_mut_ptr(),
                    avail_out: wire.len() as u32,
                    total_out: 0,
                    msg: core::ptr::null(),
                    state: unsafe { &mut *parts.state },
                    alloc: crate::allocate::RUST,
                    data_type: 2,
                    adler: 1,
                    reserved: 0,
                };
                assert_eq!(
                    stream.reset_keep_with_crc(&Crc32Fold::new()),
                    ReturnCode::Ok
                );
                stream.state.initialize_match_state();
                assert_eq!(
                    unsafe { stream.deflate_stored_raw_controller(4) },
                    ReturnCode::StreamEnd
                );
                assert_eq!(stream.total_in as usize, length);
                assert_eq!(stream.total_out as usize, length + 5);
            }
            {
                let recovered = unsafe { parts.state.read() };
                assert_eq!(recovered.status, Status::Finish);
                assert_eq!(recovered.allocation_start, allocation);
                assert_eq!(recovered.total_allocation_size, layout.total_size);
            }
            assert_eq!(input, original);
            assert!(wire[length + 5..].iter().all(|byte| *byte == 0xa5));
            let mut output = vec![0x5a; length + 22];
            let (decoded, code) = decompress_slice(
                &mut output,
                &wire[..length + 5],
                InflateConfig { window_bits: -15 },
            );
            assert_eq!(code, ReturnCode::Ok);
            assert_eq!(decoded, original);
            assert!(output[length..].iter().all(|byte| *byte == 0x5a));
            assert_eq!(unsafe { arena[0].assume_init() }, 0xa5);
            assert_eq!(unsafe { arena[layout.total_size + 1].assume_init() }, 0xa5);
        }
    }

    #[test]
    fn stored_direct_selection_handles_finish_capacity_and_block_boundaries() {
        let mut raw = z_stream::default();
        let config = DeflateConfig {
            level: 0,
            window_bits: -15,
            ..DeflateConfig::default()
        };
        assert_eq!(init(&mut raw, config), ReturnCode::Ok);
        let stream = unsafe { DeflateStream::from_stream_mut(&mut raw) }.unwrap();
        let state = &mut stream.state;
        for (bits, left, input, output, no_flush, finish, expected) in [
            (0, 0, 0, 4, false, true, None),
            (0, 0, 0, 5, false, true, Some((0, 0, true))),
            (0, 0, 0, 5, true, false, None),
            (0, 3, 7, 15, false, true, Some((10, 3, true))),
            (0, 3, 7, 14, false, true, None),
            (0, 3, 70000, 65540, false, true, Some((65535, 3, false))),
            (0, 3, 7, 15, false, false, Some((10, 3, false))),
            (0, 0, 600, 605, true, false, Some((600, 0, false))),
            (0, 0, 10, 15, true, false, None),
            (0, 1000, 0, 1005, false, true, Some((1000, 1000, true))),
            (64, 0, 512, 524, true, false, None),
            (64, 0, 512, 525, true, false, Some((512, 0, false))),
        ] {
            state.bit_writer.bits_valid = bits;
            state.strstart = left + 17;
            state.block_start = 17;
            assert_eq!(
                state.plan_stored_direct(input, output, 512, no_flush, finish),
                expected
            );
            assert_eq!(state.strstart, left + 17);
            assert_eq!(state.block_start, 17);
            assert_eq!(state.bit_writer.bits_valid, bits);
        }
        assert!(end(unsafe { stream.as_partially_init().as_maybe_uninit() }).is_ok());
    }

    #[test]
    fn stored_buffered_selection_respects_pending_capacity_and_finish() {
        let mut raw = z_stream::default();
        let config = DeflateConfig {
            level: 0,
            window_bits: -15,
            mem_level: 1,
            ..DeflateConfig::default()
        };
        assert_eq!(init(&mut raw, config), ReturnCode::Ok);
        let stream = unsafe { DeflateStream::from_stream_mut(&mut raw) }.unwrap();
        let state = &mut stream.state;
        assert_eq!(state.bit_writer.pending.capacity(), 512);
        for (bits, left, input, no_flush, finish, expected) in [
            (0, 0, 0, false, true, Some((0, true))),
            (0, 0, 0, true, false, None),
            (0, 10, 0, true, false, None),
            (0, 10, 0, false, false, Some((10, false))),
            (0, 10, 0, false, true, Some((10, true))),
            (0, 10, 1, false, true, None),
            (0, 507, 100, true, false, Some((507, false))),
            (0, 508, 0, false, true, Some((507, false))),
            (64, 500, 0, false, true, Some((499, false))),
            (64, 499, 0, false, true, Some((499, true))),
        ] {
            state.bit_writer.bits_valid = bits;
            state.strstart = left + 17;
            state.block_start = 17;
            assert_eq!(
                state.plan_stored_buffered(input, no_flush, finish),
                expected
            );
            assert_eq!(state.strstart, left + 17);
            assert_eq!(state.block_start, 17);
            assert_eq!(state.bit_writer.bits_valid, bits);
        }
        assert!(end(unsafe { stream.as_partially_init().as_maybe_uninit() }).is_ok());
    }

    #[test]
    fn stored_state_sliding_preserves_history_and_other_fields() {
        for bits in [9, 15] {
            let mut raw = z_stream::default();
            let config = DeflateConfig {
                level: 0,
                window_bits: -bits,
                ..DeflateConfig::default()
            };
            assert_eq!(init(&mut raw, config), ReturnCode::Ok);
            let stream = unsafe { DeflateStream::from_stream_mut(&mut raw) }.unwrap();
            let state = &mut stream.state;
            let capacity = state.window.capacity();
            let w_size = state.w_size;
            let original: Vec<u8> = (0..capacity).map(|i| (i * 37 + i / 251) as u8).collect();
            for start in [0, 1, w_size - 1, w_size, capacity, usize::MAX] {
                for matches in [0, 1, 2, u8::MAX] {
                    unsafe {
                        state
                            .window
                            .copy_and_initialize(0..capacity, original.as_ptr())
                    };
                    state.strstart = start;
                    state.matches = matches;
                    state.block_start = -7;
                    state.insert = 3;
                    let mut expected = original.clone();
                    let count = core::cmp::min(start, capacity - w_size);
                    expected[..count].copy_from_slice(&original[w_size..w_size + count]);

                    state.slide_stored_bytes();

                    assert_eq!(state.window.filled(), expected);
                    assert_eq!(
                        state.matches,
                        if matches < 2 { matches + 1 } else { matches }
                    );
                    assert_eq!(state.strstart, start);
                    assert_eq!(state.block_start, -7);
                    assert_eq!(state.insert, 3);
                    assert_eq!(state.w_size, w_size);
                    assert_eq!(state.window.capacity(), capacity);
                }
            }
            assert!(end(unsafe { stream.as_partially_init().as_maybe_uninit() }).is_ok());
        }
    }

    #[test]
    fn stored_state_retains_consumed_tail_across_replace_append_and_slide() {
        for bits in [9, 15] {
            let mut raw = z_stream::default();
            let config = DeflateConfig {
                level: 0,
                window_bits: -bits,
                ..DeflateConfig::default()
            };
            assert_eq!(init(&mut raw, config), ReturnCode::Ok);
            let stream = unsafe { DeflateStream::from_stream_mut(&mut raw) }.unwrap();
            let state = &mut stream.state;
            let capacity = state.window.capacity();
            let w_size = state.w_size;
            let original: Vec<u8> = (0..capacity).map(|i| (i * 37 + i / 251) as u8).collect();
            for start in [0, w_size, capacity] {
                for used in [
                    1,
                    w_size as u32 - 1,
                    w_size as u32,
                    w_size as u32 + 3,
                    u32::MAX,
                ] {
                    for insert in [0, core::cmp::min(start, w_size)] {
                        for matches in [0, 1, 2] {
                            let count = core::cmp::min(used as usize, w_size);
                            let mut source: Vec<u8> =
                                (0..count).map(|i| (i * 19 + 7) as u8).collect();
                            let next = source.as_mut_ptr().wrapping_add(count);
                            unsafe {
                                state
                                    .window
                                    .copy_and_initialize(0..capacity, original.as_ptr())
                            };
                            state.strstart = start;
                            state.insert = insert;
                            state.matches = matches;
                            let replaced = used as usize >= w_size;
                            let slid = !replaced && capacity - start <= used as usize;
                            let base = if replaced {
                                0
                            } else if slid {
                                start - w_size
                            } else {
                                start
                            };
                            let mut expected = original.clone();
                            if slid {
                                expected[..base].copy_from_slice(&original[w_size..w_size + base]);
                            }
                            expected[base..base + count].copy_from_slice(&source);
                            let expected_insert = if replaced {
                                w_size
                            } else {
                                core::cmp::min(w_size, core::cmp::min(insert, base) + count)
                            };
                            let expected_matches = if replaced {
                                2
                            } else if slid && matches < 2 {
                                matches + 1
                            } else {
                                matches
                            };

                            unsafe { state.retain_stored_input(next, used) };

                            assert_eq!(state.window.filled(), expected);
                            assert_eq!(state.strstart, base + count);
                            assert_eq!(state.block_start, (base + count) as isize);
                            assert_eq!(state.insert, expected_insert);
                            assert_eq!(state.matches, expected_matches);
                            assert_eq!(state.wrap, 0);
                            assert_eq!(state.level, 0);
                        }
                    }
                }
            }
            assert!(end(unsafe { stream.as_partially_init().as_maybe_uninit() }).is_ok());
        }
    }

    #[cfg(feature = "c-allocator")]
    unsafe extern "C" fn fail_nth_allocation<const N: usize>(
        opaque: crate::c_api::voidpf,
        items: crate::c_api::uInt,
        size: crate::c_api::uInt,
    ) -> crate::c_api::voidpf {
        let count = unsafe { &*(opaque as *const AtomicUsize) };

        if count.fetch_add(1, core::sync::atomic::Ordering::Relaxed) != N {
            // must use the C allocator internally because (de)allocation is based on function
            // pointer values and because we don't use the rust allocator directly, the allocation
            // logic will store the pointer to the start at the start of the allocation.
            unsafe { (crate::allocate::C.zalloc)(opaque, items, size) }
        } else {
            core::ptr::null_mut()
        }
    }

    #[test]
    #[cfg(feature = "c-allocator")]
    fn init_invalid_allocator() {
        {
            let atomic = AtomicUsize::new(0);
            let mut stream = z_stream {
                zalloc: Some(fail_nth_allocation::<0>),
                zfree: Some(crate::allocate::C.zfree),
                opaque: &atomic as *const _ as *const core::ffi::c_void as *mut _,
                ..z_stream::default()
            };
            assert_eq!(
                init(&mut stream, DeflateConfig::default()),
                ReturnCode::MemError
            );
        }
    }

    #[test]
    fn copy_preserves_backing_and_resumes_independently() {
        for (level, window_bits, mem_level) in [
            (0, -9, 1),
            (6, -9, 1),
            (0, -9, 9),
            (6, -9, 9),
            (0, -15, 1),
            (6, -15, 1),
            (0, -15, 8),
            (6, -15, 8),
            (0, -15, 9),
            (6, -15, 9),
        ] {
            let mut raw = z_stream::default();
            assert_eq!(
                init(
                    &mut raw,
                    DeflateConfig {
                        level,
                        window_bits,
                        mem_level,
                        ..DeflateConfig::default()
                    }
                ),
                ReturnCode::Ok
            );
            let source = unsafe { DeflateStream::from_stream_mut(&mut raw) }.unwrap();
            let mut input: Vec<u8> = (0..8192).map(|i| (i * 37 + i / 17) as u8).collect();
            let original = input.clone();
            let mut wire = vec![0xa5; 16384];
            source.next_in = input.as_mut_ptr();
            source.avail_in = input.len() as u32;
            source.next_out = wire.as_mut_ptr();
            source.avail_out = wire.len() as u32;
            assert_eq!(deflate(source, DeflateFlush::NoFlush), ReturnCode::Ok);
            assert_eq!(source.avail_in, 0);
            let window = source.state.window.filled().to_vec();
            let prev = source.state.prev.as_slice().to_vec();
            let head = source.state.head.as_slice().to_vec();
            let prefix = source.total_out as usize;
            let mut destination = MaybeUninit::uninit();
            assert_eq!(
                copy(&mut destination, unsafe { source.as_partially_init() }),
                ReturnCode::Ok
            );
            // The source came from a fully initialized z_stream, including its I/O fields.
            let mut destination: DeflateStream<'_> =
                unsafe { core::mem::transmute(destination.assume_init()) };
            assert_eq!(destination.state.window.filled(), window);
            assert_eq!(destination.state.prev.as_slice(), prev);
            assert_eq!(destination.state.head.as_slice(), head);
            destination.state.window.filled_mut()[0] ^= 1;
            destination.state.prev.as_mut_slice()[0] ^= 1;
            destination.state.head.as_mut_slice()[0] ^= 1;
            assert_eq!(source.state.window.filled(), window);
            assert_eq!(source.state.prev.as_slice(), prev);
            assert_eq!(source.state.head.as_slice(), head);
            destination.state.window.filled_mut()[0] ^= 1;
            destination.state.prev.as_mut_slice()[0] ^= 1;
            destination.state.head.as_mut_slice()[0] ^= 1;

            let mut copied_wire = wire.clone();
            destination.next_out = copied_wire[prefix..].as_mut_ptr();
            destination.avail_out = (copied_wire.len() - prefix) as u32;
            assert_eq!(deflate(source, DeflateFlush::Finish), ReturnCode::StreamEnd);
            assert_eq!(
                deflate(&mut destination, DeflateFlush::Finish),
                ReturnCode::StreamEnd
            );
            assert_eq!(destination.total_out, source.total_out);
            let written = source.total_out as usize;
            assert_eq!(&wire[..written], &copied_wire[..written]);
            assert!(wire[written..].iter().all(|byte| *byte == 0xa5));
            assert!(copied_wire[written..].iter().all(|byte| *byte == 0xa5));
            let mut output = vec![0; input.len()];
            let (decoded, code) = decompress_slice(
                &mut output,
                &copied_wire[..written],
                InflateConfig { window_bits: -15 },
            );
            assert_eq!(code, ReturnCode::Ok);
            assert_eq!(decoded, original);
            assert_eq!(input, original);
            let finished_window = source.state.window.filled().to_vec();
            for _ in 0..2 {
                assert_eq!(
                    reset(unsafe { destination.as_partially_init() }),
                    ReturnCode::Ok
                );
                copied_wire.fill(0xa5);
                destination.next_in = input.as_mut_ptr();
                destination.avail_in = input.len() as u32;
                destination.next_out = copied_wire.as_mut_ptr();
                destination.avail_out = copied_wire.len() as u32;
                assert_eq!(
                    deflate(&mut destination, DeflateFlush::Finish),
                    ReturnCode::StreamEnd
                );
                let written = destination.total_out as usize;
                assert!(copied_wire[written..].iter().all(|byte| *byte == 0xa5));
                let (decoded, code) = decompress_slice(
                    &mut output,
                    &copied_wire[..written],
                    InflateConfig { window_bits: -15 },
                );
                assert_eq!(code, ReturnCode::Ok);
                assert_eq!(decoded, original);
                assert_eq!(source.state.window.filled(), finished_window);
                assert_eq!(input, original);
            }
            assert!(end(unsafe { source.as_partially_init().as_maybe_uninit() }).is_ok());
            assert!(end(unsafe { destination.as_partially_init().as_maybe_uninit() }).is_ok());
        }
    }

    #[test]
    fn copy_reset_stored_budget_boundaries() {
        for (window_bits, mem_level) in [(-9, 1), (-15, 9)] {
            let mut raw = z_stream::default();
            assert_eq!(
                init(
                    &mut raw,
                    DeflateConfig {
                        level: 0,
                        window_bits,
                        mem_level,
                        ..DeflateConfig::default()
                    }
                ),
                ReturnCode::Ok
            );
            let source = unsafe { DeflateStream::from_stream_mut(&mut raw) }.unwrap();
            let mut seed = [0x37; 257];
            let mut seed_wire = [0; 262];
            source.next_in = seed.as_mut_ptr();
            source.avail_in = seed.len() as u32;
            source.next_out = seed_wire.as_mut_ptr();
            source.avail_out = seed_wire.len() as u32;
            assert_eq!(deflate(source, DeflateFlush::Finish), ReturnCode::StreamEnd);
            let mut copied = MaybeUninit::uninit();
            assert_eq!(
                copy(&mut copied, unsafe { source.as_partially_init() }),
                ReturnCode::Ok
            );
            // The source came from a fully initialized z_stream, including its I/O fields.
            let mut copied: DeflateStream<'_> =
                unsafe { core::mem::transmute(copied.assume_init()) };
            for length in [0, 1, 65535] {
                assert_eq!(reset(unsafe { copied.as_partially_init() }), ReturnCode::Ok);
                let mut input: Vec<u8> = (0..length).map(|i| (i * 37 + i / 17) as u8).collect();
                let original = input.clone();
                let mut wire = vec![0xa5; length + 10];
                copied.next_in = input.as_mut_ptr();
                copied.avail_in = length as u32;
                copied.next_out = wire.as_mut_ptr();
                copied.avail_out = (length + 5) as u32;
                assert_eq!(
                    deflate(&mut copied, DeflateFlush::Finish),
                    ReturnCode::StreamEnd
                );
                assert_eq!(copied.total_in as usize, length);
                assert_eq!(copied.total_out as usize, length + 5);
                assert!(wire[length + 5..].iter().all(|byte| *byte == 0xa5));
                let mut output = vec![0xa5; length + 5];
                let (decoded, code) = decompress_slice(
                    &mut output,
                    &wire[..length + 5],
                    InflateConfig { window_bits: -15 },
                );
                assert_eq!(code, ReturnCode::Ok);
                assert_eq!(decoded, original);
                assert!(output[length..].iter().all(|byte| *byte == 0xa5));
                assert_eq!(input, original);
            }
            assert!(end(unsafe { source.as_partially_init().as_maybe_uninit() }).is_ok());
            assert!(end(unsafe { copied.as_partially_init().as_maybe_uninit() }).is_ok());
        }
    }

    #[test]
    #[cfg(feature = "c-allocator")]
    fn copy_invalid_allocator() {
        let mut stream = z_stream::default();

        let atomic = AtomicUsize::new(0);
        stream.opaque = &atomic as *const _ as *const core::ffi::c_void as *mut _;
        stream.zalloc = Some(fail_nth_allocation::<1>);
        stream.zfree = Some(crate::allocate::C.zfree);

        // init performs 6 allocations; we don't want those to fail
        assert_eq!(init(&mut stream, DeflateConfig::default()), ReturnCode::Ok);

        let Some(stream) = (unsafe { DeflateStreamPartiallyInit::from_stream_mut(&mut stream) })
        else {
            unreachable!()
        };

        let mut stream_copy = MaybeUninit::<DeflateStreamPartiallyInit>::zeroed();

        assert_eq!(copy(&mut stream_copy, stream), ReturnCode::MemError);

        assert!(end(unsafe { stream.as_maybe_uninit() }).is_ok());
    }

    mod invalid_deflate_config {
        use super::*;

        #[test]
        fn sanity_check() {
            let mut stream = z_stream::default();
            assert_eq!(init(&mut stream, DeflateConfig::default()), ReturnCode::Ok);

            assert!(stream.zalloc.is_some());
            assert!(stream.zfree.is_some());

            // this should be the default level
            let stream =
                unsafe { DeflateStreamPartiallyInit::from_stream_mut(&mut stream) }.unwrap();
            assert_eq!(stream.state.level, 6);

            assert!(end(unsafe { stream.as_maybe_uninit() }).is_ok());
        }

        #[test]
        fn window_bits_correction() {
            // window_bits of 8 gets turned into 9 internally
            let mut stream = z_stream::default();
            let config = DeflateConfig {
                window_bits: 8,
                ..Default::default()
            };
            assert_eq!(init(&mut stream, config), ReturnCode::Ok);
            let stream =
                unsafe { DeflateStreamPartiallyInit::from_stream_mut(&mut stream) }.unwrap();
            assert_eq!(stream.state.w_bits(), 9);

            assert!(end(unsafe { stream.as_maybe_uninit() }).is_ok());
        }

        #[test]
        fn window_bits_too_low() {
            let mut stream = z_stream::default();
            let config = DeflateConfig {
                window_bits: -16,
                ..Default::default()
            };
            assert_eq!(init(&mut stream, config), ReturnCode::StreamError);
        }

        #[test]
        fn window_bits_too_high() {
            // window bits too high
            let mut stream = z_stream::default();
            let config = DeflateConfig {
                window_bits: 42,
                ..Default::default()
            };
            assert_eq!(init(&mut stream, config), ReturnCode::StreamError);
        }
    }

    #[test]
    fn end_data_error() {
        let mut stream = z_stream::default();
        assert_eq!(init(&mut stream, DeflateConfig::default()), ReturnCode::Ok);
        let stream = unsafe { DeflateStream::from_stream_mut(&mut stream) }.unwrap();

        // next deflate into too little space
        let input = b"Hello World\n";
        stream.next_in = input.as_ptr() as *mut u8;
        stream.avail_in = input.len() as _;
        let output = &mut [0, 0, 0];
        stream.next_out = output.as_mut_ptr();
        stream.avail_out = output.len() as _;

        // the deflate is fine
        assert_eq!(deflate(stream, DeflateFlush::NoFlush), ReturnCode::Ok);

        // but end is not
        assert!(end(unsafe { stream.as_partially_init().as_maybe_uninit() }).is_err());
    }

    #[test]
    fn test_reset_keep() {
        let mut stream = z_stream::default();
        assert_eq!(init(&mut stream, DeflateConfig::default()), ReturnCode::Ok);
        let stream = unsafe { DeflateStream::from_stream_mut(&mut stream) }.unwrap();

        // next deflate into too little space
        let input = b"Hello World\n";
        stream.next_in = input.as_ptr() as *mut u8;
        stream.avail_in = input.len() as _;

        let output = &mut [0; 1024];
        stream.next_out = output.as_mut_ptr();
        stream.avail_out = output.len() as _;
        assert_eq!(deflate(stream, DeflateFlush::Finish), ReturnCode::StreamEnd);

        assert_eq!(
            reset_keep(unsafe { stream.as_partially_init() }),
            ReturnCode::Ok
        );

        let output = &mut [0; 1024];
        stream.next_out = output.as_mut_ptr();
        stream.avail_out = output.len() as _;
        assert_eq!(deflate(stream, DeflateFlush::Finish), ReturnCode::StreamEnd);

        assert!(end(unsafe { stream.as_partially_init().as_maybe_uninit() }).is_ok());
    }

    #[test]
    fn hello_world_huffman_only() {
        const EXPECTED: &[u8] = &[
            0x78, 0x01, 0xf3, 0x48, 0xcd, 0xc9, 0xc9, 0x57, 0x08, 0xcf, 0x2f, 0xca, 0x49, 0x51,
            0xe4, 0x02, 0x00, 0x20, 0x91, 0x04, 0x48,
        ];

        let input = "Hello World!\n";

        let mut output = vec![0; 128];

        let config = DeflateConfig {
            level: 6,
            method: Method::Deflated,
            window_bits: crate::MAX_WBITS,
            mem_level: DEF_MEM_LEVEL,
            strategy: Strategy::HuffmanOnly,
        };

        let (output, err) = compress_slice(&mut output, input.as_bytes(), config);

        assert_eq!(err, ReturnCode::Ok);

        assert_eq!(output.len(), EXPECTED.len());

        assert_eq!(EXPECTED, output);
    }

    #[test]
    fn hello_world_quick() {
        const EXPECTED: &[u8] = &[
            0x78, 0x01, 0xf3, 0x48, 0xcd, 0xc9, 0xc9, 0x57, 0x08, 0xcf, 0x2f, 0xca, 0x49, 0x51,
            0xe4, 0x02, 0x00, 0x20, 0x91, 0x04, 0x48,
        ];

        let input = "Hello World!\n";

        let mut output = vec![0; 128];

        let config = DeflateConfig {
            level: 1,
            method: Method::Deflated,
            window_bits: crate::MAX_WBITS,
            mem_level: DEF_MEM_LEVEL,
            strategy: Strategy::Default,
        };

        let (output, err) = compress_slice(&mut output, input.as_bytes(), config);

        assert_eq!(err, ReturnCode::Ok);

        assert_eq!(output.len(), EXPECTED.len());

        assert_eq!(EXPECTED, output);
    }

    #[test]
    fn hello_world_quick_random() {
        const EXPECTED: &[u8] = &[
            0x78, 0x01, 0x53, 0xe1, 0x50, 0x51, 0xe1, 0x52, 0x51, 0x51, 0x01, 0x00, 0x03, 0xec,
            0x00, 0xeb,
        ];

        let input = "$\u{8}$$\n$$$";

        let mut output = vec![0; 128];

        let config = DeflateConfig {
            level: 1,
            method: Method::Deflated,
            window_bits: crate::MAX_WBITS,
            mem_level: DEF_MEM_LEVEL,
            strategy: Strategy::Default,
        };

        let (output, err) = compress_slice(&mut output, input.as_bytes(), config);

        assert_eq!(err, ReturnCode::Ok);

        assert_eq!(output.len(), EXPECTED.len());

        assert_eq!(EXPECTED, output);
    }

    fn fuzz_based_test(input: &[u8], config: DeflateConfig, expected: &[u8]) {
        let mut output_rs = [0; 1 << 17];
        let (output_rs, err) = compress_slice(&mut output_rs, input, config);
        assert_eq!(err, ReturnCode::Ok);

        assert_eq!(output_rs, expected);
    }

    #[test]
    fn simple_rle() {
        fuzz_based_test(
            "\0\0\0\0\u{6}".as_bytes(),
            DeflateConfig {
                level: -1,
                method: Method::Deflated,
                window_bits: 11,
                mem_level: 4,
                strategy: Strategy::Rle,
            },
            &[56, 17, 99, 0, 2, 54, 0, 0, 11, 0, 7],
        )
    }

    #[test]
    fn fill_window_out_of_bounds() {
        const INPUT: &[u8] = &[
            0x71, 0x71, 0x71, 0x71, 0x71, 0x6a, 0x71, 0x71, 0x71, 0x71, 0x71, 0x71, 0x71, 0x71,
            0x71, 0x71, 0x71, 0x71, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x1d, 0x1d, 0x1d, 0x1d, 0x63,
            0x63, 0x63, 0x63, 0x63, 0x1d, 0x1d, 0x1d, 0x1d, 0x1d, 0x1d, 0x1d, 0x1d, 0x1d, 0x1d,
            0x1d, 0x27, 0x0, 0x0, 0x0, 0x1d, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x71, 0x71, 0x71,
            0x71, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x31, 0x0, 0x0,
            0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0,
            0x0, 0x0, 0x0, 0x0, 0x1d, 0x1d, 0x0, 0x0, 0x0, 0x0, 0x50, 0x50, 0x50, 0x50, 0x50, 0x50,
            0x50, 0x50, 0x50, 0x50, 0x50, 0x50, 0x50, 0x50, 0x50, 0x50, 0x50, 0x50, 0x48, 0x50,
            0x50, 0x50, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x2c, 0x0, 0x0, 0x0, 0x0, 0x4a,
            0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x71, 0x71, 0x71, 0x71, 0x71, 0x71,
            0x71, 0x71, 0x71, 0x71, 0x71, 0x71, 0x71, 0x71, 0x71, 0x71, 0x70, 0x71, 0x71, 0x0, 0x0,
            0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x71, 0x71, 0x71, 0x71, 0x6a, 0x0, 0x0, 0x0, 0x0,
            0x71, 0x0, 0x71, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0,
            0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0,
            0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0,
            0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x31, 0x0, 0x0, 0x0, 0x0,
            0x0, 0x0, 0x0, 0x0, 0x71, 0x71, 0x71, 0x71, 0x71, 0x71, 0x71, 0x71, 0x71, 0x71, 0x71,
            0x71, 0x71, 0x0, 0x4a, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x71, 0x71,
            0x71, 0x71, 0x71, 0x71, 0x71, 0x71, 0x71, 0x71, 0x71, 0x71, 0x71, 0x71, 0x71, 0x71,
            0x70, 0x71, 0x71, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x71, 0x71, 0x71, 0x71,
            0x6a, 0x0, 0x0, 0x0, 0x0, 0x71, 0x0, 0x71, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0,
            0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0,
            0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0,
            0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0,
            0x31, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x1d, 0x1d, 0x0, 0x0, 0x0, 0x0,
            0x50, 0x50, 0x50, 0x50, 0x50, 0x50, 0x50, 0x50, 0x50, 0x50, 0x50, 0x50, 0x50, 0x50,
            0x50, 0x50, 0x50, 0x50, 0x48, 0x50, 0x0, 0x0, 0x71, 0x71, 0x71, 0x71, 0x3b, 0x3f, 0x71,
            0x71, 0x71, 0x71, 0x71, 0x71, 0x71, 0x50, 0x50, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0,
            0x2c, 0x0, 0x0, 0x0, 0x0, 0x4a, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x71,
            0x71, 0x71, 0x71, 0x71, 0x71, 0x71, 0x71, 0x71, 0x71, 0x71, 0x71, 0x71, 0x71, 0x71,
            0x71, 0x70, 0x71, 0x71, 0x0, 0x0, 0x0, 0x6, 0x0, 0x0, 0x0, 0x0, 0x0, 0x71, 0x71, 0x71,
            0x71, 0x71, 0x71, 0x70, 0x71, 0x71, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0,
            0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x71, 0x71, 0x71, 0x71, 0x3b, 0x3f, 0x71, 0x71, 0x71,
            0x71, 0x71, 0x71, 0x71, 0x71, 0x71, 0x71, 0x71, 0x71, 0x71, 0x71, 0x71, 0x71, 0x71,
            0x71, 0x3b, 0x3f, 0x71, 0x71, 0x71, 0x71, 0x71, 0x71, 0x71, 0x20, 0x0, 0x0, 0x0, 0x0,
            0x0, 0x0, 0x0, 0x71, 0x75, 0x71, 0x71, 0x71, 0x71, 0x71, 0x71, 0x71, 0x71, 0x71, 0x71,
            0x71, 0x71, 0x71, 0x71, 0x71, 0x71, 0x71, 0x71, 0x71, 0x71, 0x10, 0x0, 0x71, 0x71,
            0x71, 0x71, 0x71, 0x71, 0x71, 0x71, 0x71, 0x71, 0x3b, 0x71, 0x71, 0x71, 0x71, 0x71,
            0x71, 0x76, 0x71, 0x34, 0x34, 0x34, 0x34, 0x34, 0x34, 0x71, 0x71, 0x71, 0x71, 0x71,
            0x71, 0x71, 0x71, 0x10, 0x0, 0x71, 0x71, 0x71, 0x71, 0x71, 0x71, 0x71, 0x71, 0x71,
            0x71, 0x3b, 0x71, 0x71, 0x71, 0x71, 0x71, 0x71, 0x76, 0x71, 0x34, 0x34, 0x34, 0x34,
            0x34, 0x34, 0x34, 0x34, 0x34, 0x34, 0x34, 0x34, 0x34, 0x34, 0x34, 0x34, 0x34, 0x34,
            0x34, 0x34, 0x34, 0x34, 0x34, 0x34, 0x0, 0x0, 0x0, 0x0, 0x0, 0x34, 0x34, 0x34, 0x34,
            0x34, 0x34, 0x34, 0x34, 0x34, 0x34, 0x34, 0x34, 0x34, 0x34, 0x34, 0x34, 0x34, 0x34,
            0x34, 0x34, 0x34, 0x34, 0x34, 0x34, 0x34, 0x34, 0x34, 0x34, 0x34, 0x34, 0x34, 0x34,
            0x34, 0x34, 0x34, 0x34, 0x34, 0x34, 0x34, 0x34, 0x34, 0x34, 0x34, 0x34, 0x34, 0x34,
            0x34, 0x34, 0x30, 0x34, 0x34, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0,
            0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0,
            0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0,
            0x0, 0x0, 0x71, 0x0, 0x0, 0x0, 0x0, 0x6,
        ];

        fuzz_based_test(
            INPUT,
            DeflateConfig {
                level: -1,
                method: Method::Deflated,
                window_bits: 9,
                mem_level: 1,
                strategy: Strategy::HuffmanOnly,
            },
            &[
                0x18, 0x19, 0x4, 0xc1, 0x21, 0x1, 0xc4, 0x0, 0x10, 0x3, 0xb0, 0x18, 0x29, 0x1e,
                0x7e, 0x17, 0x83, 0xf5, 0x70, 0x6c, 0xac, 0xfe, 0xc9, 0x27, 0xdb, 0xb6, 0x6f, 0xdb,
                0xb6, 0x6d, 0xdb, 0x80, 0x24, 0xb9, 0xbb, 0xbb, 0x24, 0x49, 0x92, 0x24, 0xf, 0x2,
                0xd8, 0x36, 0x0, 0xf0, 0x3, 0x0, 0x0, 0x24, 0xd0, 0xb6, 0x6d, 0xdb, 0xb6, 0x6d,
                0xdb, 0xbe, 0x6d, 0xf9, 0x13, 0x4, 0xc7, 0x4, 0x0, 0x80, 0x30, 0x0, 0xc3, 0x22,
                0x68, 0xf, 0x36, 0x90, 0xc2, 0xb5, 0xfa, 0x7f, 0x48, 0x80, 0x81, 0xb, 0x40, 0x55,
                0x55, 0x55, 0xd5, 0x16, 0x80, 0xaa, 0x7, 0x9, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0,
                0xe, 0x7c, 0x82, 0xe0, 0x98, 0x0, 0x0, 0x0, 0x4, 0x60, 0x10, 0xf9, 0x8c, 0xe2,
                0xe5, 0xfa, 0x3f, 0x2, 0x54, 0x55, 0x55, 0x65, 0x0, 0xa8, 0xaa, 0xaa, 0xaa, 0xba,
                0x2, 0x50, 0xb5, 0x90, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x78, 0x82, 0xe0, 0xd0,
                0x8a, 0x41, 0x0, 0x0, 0xa2, 0x58, 0x54, 0xb7, 0x60, 0x83, 0x9a, 0x6a, 0x4, 0x96,
                0x87, 0xba, 0x51, 0xf8, 0xfb, 0x9b, 0x26, 0xfc, 0x0, 0x1c, 0x7, 0x6c, 0xdb, 0xb6,
                0x6d, 0xdb, 0xb6, 0x6d, 0xf7, 0xa8, 0x3a, 0xaf, 0xaa, 0x6a, 0x3, 0xf8, 0xc2, 0x3,
                0x40, 0x55, 0x55, 0x55, 0xd5, 0x5b, 0xf8, 0x80, 0xaa, 0x7a, 0xb, 0x0, 0x7f, 0x82,
                0xe0, 0x98, 0x0, 0x40, 0x18, 0x0, 0x82, 0xd8, 0x49, 0x40, 0x2, 0x22, 0x7e, 0xeb,
                0x80, 0xa6, 0xc, 0xa0, 0x9f, 0xa4, 0x2a, 0x38, 0xf, 0x0, 0x0, 0xe7, 0x1, 0xdc,
                0x55, 0x95, 0x17, 0x0, 0x0, 0xae, 0x0, 0x38, 0xc0, 0x67, 0xdb, 0x36, 0x80, 0x2b,
                0x0, 0xe, 0xf0, 0xd9, 0xf6, 0x13, 0x4, 0xc7, 0x4, 0x0, 0x0, 0x30, 0xc, 0x83, 0x22,
                0x69, 0x7, 0xc6, 0xea, 0xff, 0x19, 0x0, 0x0, 0x80, 0xaa, 0x0, 0x0, 0x0, 0x0, 0x0,
                0x0, 0x8e, 0xaa, 0xaa, 0xaa, 0xaa, 0xaa, 0xaa, 0xaa, 0xaa, 0xaa, 0xaa, 0xaa, 0x6a,
                0xf5, 0x63, 0x60, 0x60, 0x3, 0x0, 0xee, 0x8a, 0x88, 0x67,
            ],
        )
    }

    #[test]
    fn gzip_no_header() {
        let config = DeflateConfig {
            level: 9,
            method: Method::Deflated,
            window_bits: 31, // gzip
            ..Default::default()
        };

        let input = b"Hello World!";
        let os = gz_header::OS_CODE;

        fuzz_based_test(
            input,
            config,
            &[
                31, 139, 8, 0, 0, 0, 0, 0, 2, os, 243, 72, 205, 201, 201, 87, 8, 207, 47, 202, 73,
                81, 4, 0, 163, 28, 41, 28, 12, 0, 0, 0,
            ],
        )
    }

    #[test]
    #[rustfmt::skip]
    fn gzip_stored_block_checksum() {
        fuzz_based_test(
            &[
                27, 27, 27, 27, 27, 27, 27, 27, 27, 27, 27, 27, 27, 27, 27, 27, 9, 0,
            ],
            DeflateConfig {
                level: 0,
                method: Method::Deflated,
                window_bits: 26,
                mem_level: 6,
                strategy: Strategy::Default,
            },
            &[
                31, 139, 8, 0, 0, 0, 0, 0, 4, gz_header::OS_CODE, 1, 18, 0, 237, 255, 27, 27, 27, 27, 27, 27, 27,
                27, 27, 27, 27, 27, 27, 27, 27, 27, 9, 0, 60, 101, 156, 55, 18, 0, 0, 0,
            ],
        )
    }

    #[test]
    fn gzip_header_pending_flush() {
        let extra = "aaaaaaaaaaaaaaaaaaaa\0";
        let name = "bbbbbbbbbbbbbbbbbbbb\0";
        let comment = "cccccccccccccccccccc\0";

        let mut header = gz_header {
            text: 0,
            time: 0,
            xflags: 0,
            os: 0,
            extra: extra.as_ptr() as *mut _,
            extra_len: extra.len() as _,
            extra_max: 0,
            name: name.as_ptr() as *mut _,
            name_max: 0,
            comment: comment.as_ptr() as *mut _,
            comm_max: 0,
            hcrc: 1,
            done: 0,
        };

        let config = DeflateConfig {
            window_bits: 31,
            mem_level: 1,
            ..Default::default()
        };

        let mut stream = z_stream::default();
        assert_eq!(init(&mut stream, config), ReturnCode::Ok);

        let Some(stream) = (unsafe { DeflateStream::from_stream_mut(&mut stream) }) else {
            unreachable!()
        };

        unsafe { set_header(stream, Some(&mut header)) };

        let input = b"Hello World\n";
        stream.next_in = input.as_ptr() as *mut _;
        stream.avail_in = input.len() as _;

        let mut output = [0u8; 1024];
        stream.next_out = output.as_mut_ptr();
        stream.avail_out = 100;

        assert_eq!(stream.state.bit_writer.pending.capacity(), 512);

        // only 12 bytes remain, so to write the name the pending buffer must be flushed.
        // but there is insufficient output space to flush (only 100 bytes)
        stream.state.bit_writer.pending.extend(&[0; 500]);

        assert_eq!(deflate(stream, DeflateFlush::Finish), ReturnCode::Ok);

        // now try that again but with sufficient output space
        stream.avail_out = output.len() as _;
        assert_eq!(deflate(stream, DeflateFlush::Finish), ReturnCode::StreamEnd);

        let n = stream.total_out as usize;

        assert!(end(unsafe { stream.as_partially_init().as_maybe_uninit() }).is_ok());

        let output_rs = &mut output[..n];

        assert_eq!(output_rs.len(), 500 + 99);
    }

    #[test]
    fn gzip_with_header() {
        // this test is here mostly so we get some MIRI action on the gzip header. A test that
        // compares behavior with zlib-ng is in the libz-rs-sys test suite

        let extra = "some extra stuff\0";
        let name = "nomen est omen\0";
        let comment = "such comment\0";

        let mut header = gz_header {
            text: 0,
            time: 0,
            xflags: 0,
            os: 0,
            extra: extra.as_ptr() as *mut _,
            extra_len: extra.len() as _,
            extra_max: 0,
            name: name.as_ptr() as *mut _,
            name_max: 0,
            comment: comment.as_ptr() as *mut _,
            comm_max: 0,
            hcrc: 1,
            done: 0,
        };

        let config = DeflateConfig {
            window_bits: 31,
            ..Default::default()
        };

        let mut stream = z_stream::default();
        assert_eq!(init(&mut stream, config), ReturnCode::Ok);

        let Some(stream) = (unsafe { DeflateStream::from_stream_mut(&mut stream) }) else {
            unreachable!()
        };

        unsafe { set_header(stream, Some(&mut header)) };

        let input = b"Hello World\n";
        stream.next_in = input.as_ptr() as *mut _;
        stream.avail_in = input.len() as _;

        let mut output = [0u8; 256];
        stream.next_out = output.as_mut_ptr();
        stream.avail_out = output.len() as _;

        assert_eq!(deflate(stream, DeflateFlush::Finish), ReturnCode::StreamEnd);

        let n = stream.total_out as usize;

        assert!(end(unsafe { stream.as_partially_init().as_maybe_uninit() }).is_ok());

        let output_rs = &mut output[..n];

        assert_eq!(output_rs.len(), 81);

        {
            let mut stream = z_stream::default();

            let config = InflateConfig {
                window_bits: config.window_bits,
            };

            assert_eq!(crate::inflate::init(&mut stream, config), ReturnCode::Ok);

            let Some(stream) = (unsafe { InflateStream::from_stream_mut(&mut stream) }) else {
                unreachable!();
            };

            stream.next_in = output_rs.as_mut_ptr() as _;
            stream.avail_in = output_rs.len() as _;

            let mut output = [0u8; 12];
            stream.next_out = output.as_mut_ptr();
            stream.avail_out = output.len() as _;

            let mut extra_buf = [0u8; 64];
            let mut name_buf = [0u8; 64];
            let mut comment_buf = [0u8; 64];

            let mut header = gz_header {
                text: 0,
                time: 0,
                xflags: 0,
                os: 0,
                extra: extra_buf.as_mut_ptr(),
                extra_len: 0,
                extra_max: extra_buf.len() as _,
                name: name_buf.as_mut_ptr(),
                name_max: name_buf.len() as _,
                comment: comment_buf.as_mut_ptr(),
                comm_max: comment_buf.len() as _,
                hcrc: 0,
                done: 0,
            };

            assert_eq!(
                unsafe { crate::inflate::get_header(stream, Some(&mut header)) },
                ReturnCode::Ok
            );

            assert_eq!(
                unsafe { crate::inflate::inflate(stream, InflateFlush::Finish) },
                ReturnCode::StreamEnd
            );

            crate::inflate::end(unsafe { stream.as_partially_init().as_maybe_uninit() });

            assert!(!header.comment.is_null());
            assert_eq!(
                unsafe { CStr::from_ptr(header.comment.cast()) }
                    .to_str()
                    .unwrap(),
                comment.trim_end_matches('\0')
            );

            assert!(!header.name.is_null());
            assert_eq!(
                unsafe { CStr::from_ptr(header.name.cast()) }
                    .to_str()
                    .unwrap(),
                name.trim_end_matches('\0')
            );

            assert!(!header.extra.is_null());
            assert_eq!(
                unsafe { CStr::from_ptr(header.extra.cast()) }
                    .to_str()
                    .unwrap(),
                extra.trim_end_matches('\0')
            );
        }
    }

    #[test]
    fn insufficient_compress_space() {
        const DATA: &[u8] = include_bytes!("deflate/test-data/inflate_buf_error.dat");

        fn helper(deflate_buf: &mut [u8], deflate_err: ReturnCode) -> ReturnCode {
            let config = DeflateConfig {
                level: 0,
                method: Method::Deflated,
                window_bits: 10,
                mem_level: 6,
                strategy: Strategy::Default,
            };

            let (output, err) = compress_slice(deflate_buf, DATA, config);
            assert_eq!(err, deflate_err);

            let config = InflateConfig {
                window_bits: config.window_bits,
            };

            let mut uncompr = [0; 1 << 17];
            let (uncompr, err) = decompress_slice(&mut uncompr, output, config);

            if err == ReturnCode::Ok {
                assert_eq!(DATA, uncompr);
            }

            err
        }

        let mut output = [0; 1 << 17];

        // this is too little space
        assert_eq!(
            helper(&mut output[..1 << 16], ReturnCode::BufError),
            ReturnCode::DataError
        );

        // this is sufficient space
        assert_eq!(helper(&mut output, ReturnCode::Ok), ReturnCode::Ok);
    }

    fn test_flush(flush: DeflateFlush, expected: &[u8]) {
        let input = b"Hello World!\n";

        let config = DeflateConfig {
            level: 6, // use gzip
            method: Method::Deflated,
            window_bits: 16 + crate::MAX_WBITS,
            mem_level: DEF_MEM_LEVEL,
            strategy: Strategy::Default,
        };

        let mut output_rs = vec![0; 128];

        // with the flush modes that we test here, the deflate process still has `Status::Busy`,
        // and the `deflate` function will return `BufError` because more input is needed before
        // the flush can occur.
        let expected_err = ReturnCode::BufError;

        let (rs, err) = compress_slice_with_flush(&mut output_rs, input, config, flush);
        assert_eq!(expected_err, err);

        assert_eq!(rs, expected);
    }

    #[test]
    #[rustfmt::skip]
    fn sync_flush() {
        test_flush(
            DeflateFlush::SyncFlush,
            &[
                31, 139, 8, 0, 0, 0, 0, 0, 0, gz_header::OS_CODE, 242, 72, 205, 201, 201, 87, 8, 207, 47, 202, 73,
                81, 228, 2, 0, 0, 0, 255, 255,
            ],
        )
    }

    #[test]
    #[rustfmt::skip]
    fn partial_flush() {
        test_flush(
            DeflateFlush::PartialFlush,
            &[
                31, 139, 8, 0, 0, 0, 0, 0, 0, gz_header::OS_CODE, 242, 72, 205, 201, 201, 87, 8, 207, 47, 202, 73,
                81, 228, 2, 8,
            ],
        );
    }

    #[test]
    #[rustfmt::skip]
    fn full_flush() {
        test_flush(
            DeflateFlush::FullFlush,
            &[
                31, 139, 8, 0, 0, 0, 0, 0, 0, gz_header::OS_CODE, 242, 72, 205, 201, 201, 87, 8, 207, 47, 202, 73,
                81, 228, 2, 0, 0, 0, 255, 255,
            ],
        );
    }

    #[test]
    #[rustfmt::skip]
    fn block_flush() {
        test_flush(
            DeflateFlush::Block,
            &[
                31, 139, 8, 0, 0, 0, 0, 0, 0, gz_header::OS_CODE, 242, 72, 205, 201, 201, 87, 8, 207, 47, 202, 73,
                81, 228, 2,
            ],
        );
    }

    #[test]
    // splits the input into two, deflates them seperately and then joins the deflated byte streams
    // into something that can be correctly inflated again. This is the basic idea behind pigz, and
    // allows for parallel compression.
    fn split_deflate() {
        let input = "Hello World!\n";

        let (input1, input2) = input.split_at(6);

        let mut output1 = vec![0; 128];
        let mut output2 = vec![0; 128];

        let config = DeflateConfig {
            level: 6, // use gzip
            method: Method::Deflated,
            window_bits: 16 + crate::MAX_WBITS,
            mem_level: DEF_MEM_LEVEL,
            strategy: Strategy::Default,
        };

        // see also the docs on `SyncFlush`. it makes sure everything is flushed, ends on a byte
        // boundary, and that the final block does not have the "last block" bit set.
        let (prefix, err) = compress_slice_with_flush(
            &mut output1,
            input1.as_bytes(),
            config,
            DeflateFlush::SyncFlush,
        );
        assert_eq!(err, ReturnCode::BufError);

        let (output2, err) = compress_slice_with_flush(
            &mut output2,
            input2.as_bytes(),
            config,
            DeflateFlush::Finish,
        );
        assert_eq!(err, ReturnCode::Ok);

        let inflate_config = crate::inflate::InflateConfig {
            window_bits: 16 + 15,
        };

        // cuts off the length and crc
        let (suffix, end) = output2.split_at(output2.len() - 8);
        let (crc2, len2) = end.split_at(4);
        let crc2 = u32::from_le_bytes(crc2.try_into().unwrap());

        // cuts off the gzip header (10 bytes) from the front
        let suffix = &suffix[10..];

        let mut result: Vec<u8> = Vec::new();
        result.extend(prefix.iter());
        result.extend(suffix);

        // it would be more proper to use `stream.total_in` here, but the slice helpers hide the
        // stream so we're cheating a bit here
        let len1 = input1.len() as u32;
        let len2 = u32::from_le_bytes(len2.try_into().unwrap());
        assert_eq!(len2 as usize, input2.len());

        let crc1 = crate::crc32::crc32(0, input1.as_bytes());
        let crc = crate::crc32::crc32_combine(crc1, crc2, len2 as u64);

        // combined crc of the parts should be the crc of the whole
        let crc_cheating = crate::crc32::crc32(0, input.as_bytes());
        assert_eq!(crc, crc_cheating);

        // write the trailer
        result.extend(crc.to_le_bytes());
        result.extend((len1 + len2).to_le_bytes());

        let mut output = vec![0; 128];
        let (output, err) = crate::inflate::decompress_slice(&mut output, &result, inflate_config);
        assert_eq!(err, ReturnCode::Ok);

        assert_eq!(output, input.as_bytes());
    }

    #[test]
    fn inflate_window_copy_slice() {
        let uncompressed = [
            9, 126, 0, 0, 0, 0, 0, 0, 9, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 4, 76, 33, 8, 2, 0, 0,
            0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 17, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
            0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
            0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
            0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 3, 0, 0, 0, 0, 0, 0, 0, 0, 0, 12,
            10, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 4, 76, 33, 8, 2, 0, 0, 0, 0, 0, 3, 0, 0, 0, 0, 0, 0,
            0, 0, 0, 12, 10, 0, 0, 0, 0, 14, 0, 0, 0, 0, 0, 69, 69, 69, 69, 69, 69, 69, 69, 69, 69,
            69, 69, 69, 69, 69, 69, 69, 69, 69, 69, 14, 0, 0, 0, 0, 0, 69, 69, 69, 69, 69, 69, 69,
            69, 69, 69, 69, 69, 69, 69, 69, 9, 69, 69, 69, 69, 69, 69, 69, 69, 69, 69, 69, 69, 69,
            69, 69, 69, 69, 69, 69, 69, 69, 69, 69, 69, 69, 69, 69, 69, 69, 69, 69, 69, 69, 69, 69,
            69, 69, 69, 69, 69, 69, 69, 69, 69, 69, 69, 69, 69, 69, 69, 69, 69, 69, 69, 69, 69, 69,
            69, 69, 69, 69, 69, 69, 69, 69, 69, 69, 69, 69, 12, 28, 0, 0, 3, 0, 0, 0, 0, 0, 0, 0,
            0, 0, 12, 10, 0, 0, 0, 0, 14, 0, 0, 0, 0, 0, 69, 69, 69, 69, 69, 69, 69, 69, 69, 69,
            69, 69, 69, 69, 69, 69, 69, 69, 69, 69, 14, 0, 0, 0, 0, 0, 69, 69, 69, 69, 69, 69, 69,
            69, 69, 69, 69, 69, 69, 69, 69, 9, 69, 69, 69, 69, 69, 69, 69, 69, 69, 69, 69, 69, 69,
            69, 69, 69, 69, 69, 69, 69, 69, 69, 69, 69, 69, 69, 69, 69, 69, 69, 69, 69, 69, 69, 69,
            69, 69, 69, 69, 69, 69, 69, 69, 69, 69, 69, 69, 69, 69, 69, 69, 69, 69, 69, 69, 69, 69,
            69, 69, 69, 69, 69, 69, 69, 69, 69, 69, 69, 69, 12, 28, 0, 2, 0, 0, 0, 63, 1, 0, 12, 2,
            36, 0, 28, 0, 0, 0, 1, 0, 0, 63, 63, 13, 0, 0, 0, 0, 0, 0, 0, 63, 63, 63, 63, 0, 0, 0,
            0, 0, 0, 65, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 16, 0,
            0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 45, 0, 0, 0, 0, 0, 0, 0, 0, 0,
            0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
            0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 91, 0, 0, 0, 9, 0, 0, 0, 9, 0, 0, 12, 33, 2, 0, 0, 8,
            0, 4, 0, 0, 0, 12, 10, 41, 12, 10, 47,
        ];

        let compressed = &[
            31, 139, 8, 0, 0, 0, 0, 0, 4, 3, 181, 193, 49, 14, 194, 32, 24, 128, 209, 175, 192, 0,
            228, 151, 232, 206, 66, 226, 226, 96, 60, 2, 113, 96, 235, 13, 188, 139, 103, 23, 106,
            104, 108, 100, 49, 169, 239, 185, 39, 11, 199, 7, 51, 39, 171, 248, 118, 226, 63, 52,
            157, 120, 86, 102, 78, 86, 209, 104, 58, 241, 84, 129, 166, 12, 4, 154, 178, 229, 202,
            30, 36, 130, 166, 19, 79, 21, 104, 202, 64, 160, 41, 91, 174, 236, 65, 34, 10, 200, 19,
            162, 206, 68, 96, 130, 156, 15, 188, 229, 138, 197, 157, 161, 35, 3, 87, 126, 245, 0,
            28, 224, 64, 146, 2, 139, 1, 196, 95, 196, 223, 94, 10, 96, 92, 33, 86, 2, 0, 0,
        ];

        let config = InflateConfig { window_bits: 25 };

        let mut dest_vec_rs = vec![0u8; uncompressed.len()];
        let (output_rs, error) =
            crate::inflate::decompress_slice(&mut dest_vec_rs, compressed, config);

        assert_eq!(ReturnCode::Ok, error);
        assert_eq!(output_rs, uncompressed);
    }

    #[test]
    fn hash_calc_difference() {
        let input = [
            0, 0, 0, 0, 0, 43, 0, 0, 0, 0, 0, 0, 43, 0, 0, 0, 0, 0, 0, 0, 0, 48, 0, 0, 0, 0, 0, 0,
            0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 49, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
            0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
            0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
            0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 29, 0, 0, 0,
            0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
            0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 19, 0, 0, 0, 0, 0,
            0, 0, 64, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 55, 0, 64, 0, 0,
            0, 0, 0, 0, 0, 0, 0, 0, 48, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 102, 102, 102, 102, 102,
            102, 102, 102, 102, 102, 102, 102, 102, 102, 102, 102, 102, 102, 102, 102, 102, 102,
            102, 102, 102, 102, 102, 102, 102, 102, 112, 102, 102, 102, 102, 102, 102, 102, 102,
            102, 102, 102, 102, 102, 102, 102, 102, 102, 102, 102, 102, 102, 102, 102, 102, 102, 0,
            0, 0, 0, 0, 0, 49, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
            0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
            0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
            0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
            0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
            0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 19, 0, 0, 0, 0, 0, 0, 0, 64, 0, 0,
            0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 55, 0, 64, 0, 0, 0, 0, 0, 0, 0,
            0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 42, 0, 0, 0,
            50, 0,
        ];

        let config = DeflateConfig {
            level: 6,
            method: Method::Deflated,
            window_bits: 9,
            mem_level: 8,
            strategy: Strategy::Default,
        };

        let expected = [
            24, 149, 99, 96, 96, 96, 96, 208, 6, 17, 112, 138, 129, 193, 128, 1, 29, 24, 50, 208,
            1, 200, 146, 169, 79, 24, 74, 59, 96, 147, 52, 71, 22, 70, 246, 88, 26, 94, 80, 128,
            83, 6, 162, 219, 144, 76, 183, 210, 5, 8, 67, 105, 36, 159, 35, 128, 57, 118, 97, 100,
            160, 197, 192, 192, 96, 196, 0, 0, 3, 228, 25, 128,
        ];

        fuzz_based_test(&input, config, &expected);
    }

    #[cfg(any(target_arch = "x86_64", target_arch = "aarch64"))]
    mod _cache_lines {
        use super::State;
        // FIXME: once zlib-rs Minimum Supported Rust Version >= 1.77, switch to core::mem::offset_of
        // and move this _cache_lines module from up a level from tests to super::
        use memoffset::offset_of;

        const _: () = assert!(offset_of!(State, status) == 0);
        const _: () = assert!(offset_of!(State, _cache_line_0) == 64);
        const _: () = assert!(offset_of!(State, _cache_line_1) == 128);
        #[cfg(not(feature = "ZLIB_DEBUG"))] // ZLIB_DEBUG adds 16 bytes
        const _: () = assert!(offset_of!(State, _cache_line_2) == 192);
        #[cfg(not(feature = "ZLIB_DEBUG"))] // ZLIB_DEBUG adds 16 bytes
        const _: () = assert!(offset_of!(State, _cache_line_3) == 256);
    }
}

include!("stored_history_cases.rs");
#[cfg(target_arch = "x86")]
use crate::match_prefix;
#[cfg(target_arch = "x86")]
#[path = "../../zlib-rs/src/deflate/longest_match.rs"]
mod longest_match;
use crate::weak_slice::StoragePermission;

#[path = "../../zlib-rs/src/deflate/stream.rs"]
mod stream;
use stream::{DeflateStream, DeflateStreamView};

#[path = "../../zlib-rs/src/deflate/stored_direct_stream.rs"]
mod stored_direct_stream;

#[path = "../../zlib-rs/src/deflate/stored_direct_history.rs"]
mod stored_direct_history;

#[path = "../../zlib-rs/src/deflate/stored_buffered_stream.rs"]
mod stored_buffered_stream;

#[path = "../../zlib-rs/src/deflate/stored_raw_stream.rs"]
mod stored_raw_stream;

#[path = "../../zlib-rs/src/deflate/stored_controller.rs"]
mod stored_controller;

#[path = "../../zlib-rs/src/deflate/stored_stream_history.rs"]
mod stored_stream_history;

#[path = "../../zlib-rs/src/inflate/stored_decode.rs"]
mod stored_decode;

#[path = "stored_roundtrip_cases.rs"]
mod stored_roundtrip_cases;

#[path = "fixed_decoder_cases.rs"]
mod fixed_decoder_cases;

#[path = "stored_decoder_state_cases.rs"]
mod stored_decoder_state_cases;

#[path = "encoder_copy_state_cases.rs"]
mod encoder_copy_state_cases;

verus! {

// Callback values are framed, not called or assumed to allocate resources.
#[verifier::external_type_specification]
#[verifier::external_body]
pub struct ExAllocator<'a>(crate::allocate::Allocator<'a>);

struct EncoderBufferPointers {
    window: *mut u8,
    prev: *mut u16,
    head: *mut u16,
    pending: *mut u8,
    symbols: *mut u8,
    allocation_start: core::ptr::NonNull<u8>,
    allocation_size: usize,
}

tracked struct EncoderBufferPermissions {
    window: PointsToSlice<u8>,
    prev: PointsToSlice<u16>,
    head: PointsToSlice<u16>,
    pending: PointsToSlice<u8>,
    symbols: PointsToSlice<u8>,
}

impl EncoderBufferPermissions {
    spec fn matches(&self, ptrs: EncoderBufferPointers) -> bool {
        self.window.matches_range(ptrs.window, 0, 65536) && self.window.len() == 65536
            && self.prev.matches_range(ptrs.prev, 0, 32768) && self.prev.len() == 32768
            && self.head.matches_range(ptrs.head, 0, state::HASH_SIZE as nat)
            && self.head.len() == state::HASH_SIZE
            && self.pending.matches_range(ptrs.pending, 0, 65536) && self.pending.len() == 65536
            && self.symbols.matches_range(ptrs.symbols, 0, 49152) && self.symbols.len() == 49152
    }
}

fn constructed_raw_encoder_state<'a>(
    storage: state::StateStorage<'a>, w_size: usize, lit_bufsize: usize,
    crc_fold: crate::crc32::Crc32Fold,
) -> (result: State<'a>)
    requires
        storage.pending.valid(), storage.pending.pending_spec() == 0,
        storage.pending.out_spec() == 0, storage.pending.capacity_spec() > 5,
        storage.window.valid(), storage.window.storage_initialized(),
        storage.sym_buf.valid(), storage.head.valid(),
        512 <= w_size <= 32768, storage.window.capacity_spec() == 2 * w_size,
    ensures
        result.raw_stored_stream_valid(), result.status == state::Status::Init,
        result.block_start == 0, result.strstart == 0,
        result.bit_writer.pending.pending_spec() == 0,
        result.bit_writer.pending == storage.pending,
        result.window == storage.window, result.prev == storage.prev,
        result.head.valid(), result.block_initialized(),
        result.head.pointer_spec() == storage.head.pointer_spec(),
        result.head.owns_storage() == storage.head.owns_storage(),
        result.head.released() == storage.head.released(),
        forall|i: int| 0 <= i < state::HASH_SIZE ==>
            #[trigger] result.head.contents()[i] == vstd::raw_ptr::MemContents::Init(0u16),
        result.level == 0, result.good_match == 0, result.max_lazy_match == 0,
        result.nice_match == 0, result.max_chain_length == 0,
        result.hash_calc_variant == state::HashCalcVariant::Standard,
        result.sym_buf.pointer_spec() == storage.sym_buf.pointer_spec(),
        result.sym_buf.capacity_spec() == storage.sym_buf.capacity_spec(),
        result.sym_buf.owns_storage() == storage.sym_buf.owns_storage(),
        result.sym_buf.released() == storage.sym_buf.released(),
        result.allocation_start == storage.allocation_start,
        result.total_allocation_size == storage.total_allocation_size,
        result.crc_fold == crc_fold,
{
    let mut result = State::from_allocated_storage(
        storage, w_size, lit_bufsize, 0, 0, state::Strategy::Default, crc_fold);
    result.zng_tr_init();
    result.initialize_match_state();
    result
}

spec fn unwrapped_width(width: nat) -> bool {
    crate::encoder_match_prefix_specs::hash_window_width(width)
}

proof fn unwrapped_index(width: usize, position: usize)
    requires unwrapped_width(width as nat), position < width,
    ensures position & ((width - 1) as usize) == position,
{
    assert(position & ((width - 1) as usize) == position) by (bit_vector)
        requires position < width,
            width == 512 || width == 1024 || width == 2048 || width == 4096
                || width == 8192 || width == 16384 || width == 32768;
}

proof fn retained_indices(width: usize, position: usize, earlier: usize)
    requires unwrapped_width(width as nat), earlier <= position < 65536,
        position < earlier as int + width,
    ensures position & ((width - 1) as usize) < width,
        earlier & ((width - 1) as usize) < width,
        earlier < position ==>
            earlier & ((width - 1) as usize) != position & ((width - 1) as usize),
{
    crate::encoder_match_prefix_proofs::recent_indices(width, position, earlier);
}

spec fn retained_links(links: Seq<u16>, upper: nat) -> bool {
    unwrapped_width(links.len()) && 1 <= upper <= 65536
        && forall|i: int| 1 <= i < upper && upper <= i + links.len() ==>
            (#[trigger] links[((i as usize) & ((links.len() - 1) as usize)) as int] as int) < i
}

proof fn retained_link_insert(links: Seq<u16>, position: usize, previous: u16)
    requires retained_links(links, position as nat), position < 65536, previous < position,
    ensures retained_links(links.update(
        (position & ((links.len() - 1) as usize)) as int, previous), position as nat + 1),
{
    crate::encoder_match_prefix_proofs::recent_link_insert(links, position, previous);
}

proof fn retained_batch_from(
    bytes: Seq<u8>, heads: Seq<u16>, links: Seq<u16>, start: nat, count: nat,
)
    requires
        heads.len() == 65536, retained_links(links, start),
        crate::hash_batch::past(heads, start as int),
        start + count <= 65536, start + count + 3 <= bytes.len(),
    ensures
        crate::hash_batch::prefix(bytes, start as int, (links.len() - 1) as usize,
            heads, links, count).0.len() == 65536,
        crate::hash_batch::prefix(bytes, start as int, (links.len() - 1) as usize,
            heads, links, count).1.len() == links.len(),
        crate::hash_batch::past(
            crate::hash_batch::prefix(bytes, start as int, (links.len() - 1) as usize,
                heads, links, count).0, (start + count) as int),
        retained_links(
            crate::hash_batch::prefix(bytes, start as int, (links.len() - 1) as usize,
                heads, links, count).1, start + count),
    decreases count,
{
    reveal(crate::hash_batch::prefix);
    reveal(crate::hash_batch::past);
    if count > 0 {
        retained_batch_from(bytes, heads, links, start, (count - 1) as nat);
        let mask = (links.len() - 1) as usize;
        let before = crate::hash_batch::prefix(bytes, start as int, mask, heads, links,
            (count - 1) as nat);
        let position = (start + count - 1) as usize;
        retained_indices(links.len() as usize, position, position);
        let hash = ((crate::hash_batch::word(bytes, position as int) * 2654435761)
            % 4294967296) / 65536;
        assert(0 <= hash < 65536);
        assert(before.0[hash] < position);
        let after = crate::hash_batch::prefix(bytes, start as int, mask, heads, links, count);
        assert forall|i: int| 0 <= i < after.0.len() implies
            #[trigger] after.0[i] == 0 || (after.0[i] as int) < start + count by {
            if i != hash {
                assert(before.0[i] == 0 || (before.0[i] as int) < position);
            }
        }
        retained_link_insert(before.1, position, before.0[hash]);
    }
}

proof fn retained_rolling_batch_from(
    bytes: Seq<u8>, heads: Seq<u16>, links: Seq<u16>,
    history: u32, start: nat, count: nat,
)
    requires
        heads.len() == 65536, retained_links(links, start),
        crate::hash_batch::past(heads, start as int),
        start + count <= 65536, start + count + 2 <= bytes.len(),
    ensures
        crate::hash_roll_batch::prefix(bytes, start as int, (links.len() - 1) as usize,
            heads, links, history, count).0.len() == 65536,
        crate::hash_roll_batch::prefix(bytes, start as int, (links.len() - 1) as usize,
            heads, links, history, count).1.len() == links.len(),
        crate::hash_batch::past(
            crate::hash_roll_batch::prefix(bytes, start as int, (links.len() - 1) as usize,
                heads, links, history, count).0, (start + count) as int),
        retained_links(
            crate::hash_roll_batch::prefix(bytes, start as int, (links.len() - 1) as usize,
                heads, links, history, count).1, start + count),
    decreases count,
{
    reveal(crate::hash_roll_batch::prefix);
    reveal(crate::hash_batch::past);
    if count > 0 {
        retained_rolling_batch_from(bytes, heads, links, history, start, (count - 1) as nat);
        let mask = (links.len() - 1) as usize;
        let before = crate::hash_roll_batch::prefix(bytes, start as int, mask, heads, links,
            history, (count - 1) as nat);
        let position = (start + count - 1) as usize;
        retained_indices(links.len() as usize, position, position);
        let previous_history = before.2;
        let byte = bytes[position as int + 2] as u32;
        let hash = ((previous_history << 5u32) ^ byte) & 32767u32;
        assert(hash < 32768u32) by (bit_vector)
            requires hash == ((previous_history << 5u32) ^ byte) & 32767u32;
        assert(before.0[hash as int] < position);
        let after = crate::hash_roll_batch::prefix(bytes, start as int, mask, heads, links,
            history, count);
        assert forall|i: int| 0 <= i < after.0.len() implies
            #[trigger] after.0[i] == 0 || (after.0[i] as int) < start + count by {
            if i != hash {
                assert(before.0[i] == 0 || (before.0[i] as int) < position);
            }
        }
        retained_link_insert(before.1, position, before.0[hash as int]);
    }
}

proof fn retained_batch_links(
    bytes: Seq<u8>, heads: Seq<u16>, links: Seq<u16>, count: nat,
)
    requires
        heads.len() == 65536, unwrapped_width(links.len()), count < 65536,
        count + 4 <= bytes.len(),
        forall|i: int| 0 <= i < heads.len() ==> #[trigger] heads[i] == 0,
    ensures
        crate::hash_batch::prefix(bytes, 1, (links.len() - 1) as usize, heads, links, count).0.len() == 65536,
        crate::hash_batch::prefix(bytes, 1, (links.len() - 1) as usize, heads, links, count).1.len()
            == links.len(),
        crate::hash_batch::past(
            crate::hash_batch::prefix(bytes, 1, (links.len() - 1) as usize, heads, links, count).0,
            1 + count as int),
        retained_links(
            crate::hash_batch::prefix(bytes, 1, (links.len() - 1) as usize, heads, links, count).1,
            1 + count),
    decreases count,
{
    reveal(crate::hash_batch::prefix);
    reveal(crate::hash_batch::past);
    if count > 0 {
        retained_batch_links(bytes, heads, links, (count - 1) as nat);
        let mask = (links.len() - 1) as usize;
        let before = crate::hash_batch::prefix(bytes, 1, mask, heads, links, (count - 1) as nat);
        let position = count as usize;
        retained_indices(links.len() as usize, position, position);
        let hash = ((crate::hash_batch::word(bytes, count as int) * 2654435761)
            % 4294967296) / 65536;
        assert(0 <= hash < 65536);
        assert(before.0[hash] < count);
        let after = crate::hash_batch::prefix(bytes, 1, mask, heads, links, count);
        assert forall|i: int| 0 <= i < after.0.len() implies
            #[trigger] after.0[i] == 0 || (after.0[i] as int) < 1 + count by {
            if i != hash {
                assert(before.0[i] == 0 || (before.0[i] as int) < count);
            }
        }
        retained_link_insert(before.1, position, before.0[hash]);
    }
}

proof fn retained_rolling_batch_links(
    bytes: Seq<u8>, heads: Seq<u16>, links: Seq<u16>, history: u32, count: nat,
)
    requires
        heads.len() == 65536, unwrapped_width(links.len()), count < 65536,
        count + 3 <= bytes.len(),
        forall|i: int| 0 <= i < heads.len() ==> #[trigger] heads[i] == 0,
    ensures
        crate::hash_roll_batch::prefix(bytes, 1, (links.len() - 1) as usize,
            heads, links, history, count).0.len() == 65536,
        crate::hash_roll_batch::prefix(bytes, 1, (links.len() - 1) as usize,
            heads, links, history, count).1.len() == links.len(),
        crate::hash_batch::past(
            crate::hash_roll_batch::prefix(bytes, 1, (links.len() - 1) as usize,
                heads, links, history, count).0,
            1 + count as int),
        retained_links(
            crate::hash_roll_batch::prefix(bytes, 1, (links.len() - 1) as usize,
                heads, links, history, count).1,
            1 + count),
    decreases count,
{
    reveal(crate::hash_roll_batch::prefix);
    reveal(crate::hash_batch::past);
    if count > 0 {
        retained_rolling_batch_links(bytes, heads, links, history, (count - 1) as nat);
        let mask = (links.len() - 1) as usize;
        let before = crate::hash_roll_batch::prefix(bytes, 1, mask, heads, links, history,
            (count - 1) as nat);
        let position = count as usize;
        retained_indices(links.len() as usize, position, position);
        let previous_history = before.2;
        let byte = bytes[count as int + 2] as u32;
        let hash = ((previous_history << 5u32) ^ byte) & 32767u32;
        assert(hash < 32768u32) by (bit_vector)
            requires hash == ((previous_history << 5u32) ^ byte) & 32767u32;
        assert(before.0[hash as int] < count);
        let after = crate::hash_roll_batch::prefix(bytes, 1, mask, heads, links, history, count);
        assert forall|i: int| 0 <= i < after.0.len() implies
            #[trigger] after.0[i] == 0 || (after.0[i] as int) < 1 + count by {
            if i != hash {
                assert(before.0[i] == 0 || (before.0[i] as int) < count);
            }
        }
        retained_link_insert(before.1, position, before.0[hash as int]);
    }
}

proof fn retained_ordered_chain(
    links: Seq<u16>, upper: nat, current: u16, limit: u16, budget: nat,
)
    requires retained_links(links, upper), 0 < current < upper,
        limit <= current, upper <= limit as int + links.len(),
    ensures crate::encoder_match_prefix_specs::ordered_chain(links, current, limit, budget),
    decreases current,
{
    reveal_with_fuel(crate::encoder_match_prefix_specs::ordered_chain, 1);
    if budget > 1 {
        retained_indices(links.len() as usize, current as usize, current as usize);
        let next = links[((current as usize) & ((links.len() - 1) as usize)) as int];
        if next > limit {
            retained_ordered_chain(links, upper, next, limit, (budget - 1) as nat);
        }
    }
}

proof fn retained_shift_index(width: usize, position: usize)
    requires unwrapped_width(width as nat), width <= position < 65536,
    ensures position & ((width - 1) as usize)
        == ((position - width) as usize) & ((width - 1) as usize),
{
    assert(position & ((width - 1) as usize)
        == ((position - width) as usize) & ((width - 1) as usize)) by (bit_vector)
        requires width <= position, position < 65536,
            width == 512 || width == 1024 || width == 2048 || width == 4096
                || width == 8192 || width == 16384 || width == 32768;
}

proof fn retained_slide_links(before: Seq<u16>, after: Seq<u16>, upper: nat)
    requires retained_links(before, upper), before.len() < upper,
        after.len() == before.len(),
        forall|i: int| 0 <= i < before.len() ==> #[trigger] after[i] as int ==
            if before[i] >= before.len() { before[i] as int - before.len() } else { 0 },
    ensures retained_links(after, (upper - before.len()) as nat),
{
    let width = before.len() as usize;
    let mask = (width - 1) as usize;
    assert forall|i: int| 1 <= i < upper - before.len()
        && upper - before.len() <= i + before.len() implies
            (#[trigger] after[((i as usize) & mask) as int] as int) < i by {
        let previous_position = (i + width) as usize;
        retained_shift_index(width, previous_position);
        retained_indices(width, previous_position, previous_position);
        assert(before[(previous_position & mask) as int] < previous_position);
        assert(after[((i as usize) & mask) as int] as int ==
            if before[((i as usize) & mask) as int] >= width {
                before[((i as usize) & mask) as int] as int - width
            } else { 0 });
    }
}

#[cfg(target_arch = "x86")]
fn slide_retained_hashes(state: &mut State<'_>, upper: Ghost<nat>)
    requires old(state).head.valid(), old(state).prev.valid(),
        old(state).w_size == old(state).prev.capacity_spec(),
        retained_links(old(state).prev.values(), upper@),
        old(state).w_size < upper@,
        crate::hash_batch::past(old(state).head.values(), upper@ as int),
    ensures hash_calc::hash_storage(old(state), final(state)),
        (State { head: old(state).head, prev: old(state).prev, ..*final(state) }) == *old(state),
        retained_links(final(state).prev.values(), (upper@ - old(state).w_size) as nat),
        crate::hash_batch::past(final(state).head.values(), upper@ as int - old(state).w_size),
{
    let ghost heads = state.head.values();
    let ghost links = state.prev.values();
    proof {
        state.head.storage_values();
        state.prev.storage_values();
    }
    slide_hash::slide_hash(state);
    proof {
        state.head.storage_values();
        state.prev.storage_values();
        retained_slide_links(links, state.prev.values(), upper@);
        reveal(crate::hash_batch::past);
        assert forall|i: int| 0 <= i < state.head.values().len() implies
            #[trigger] state.head.values()[i] == 0
                || (state.head.values()[i] as int) < upper@ - state.w_size by {
            assert(heads[i] == 0 || (heads[i] as int) < upper@);
        }
    }
}

proof fn lz_window_slide(
    input: Seq<u8>, before: Seq<u8>, after: Seq<u8>,
    start: nat, position: nat, lookahead: nat, width: nat,
)
    requires crate::encoder_match_prefix_specs::lz_window(input, before, start, position, lookahead),
        width < start, start + lookahead <= 2 * width,
        before.len() == 2 * width, after.len() == before.len(),
        after.take(width as int) == before.subrange(width as int, 2 * width as int),
    ensures crate::encoder_match_prefix_specs::lz_window(
        input, after, (start - width) as nat, position, lookahead),
{
    let readable = if lookahead < 258 { lookahead } else { 258 };
    let end = start - width + readable;
    assert forall|i: int| 0 <= i < end implies
        after[i] == input[position - (start - width) + i] by {
        assert(0 <= i < width);
        assert(0 <= width + i < start + readable);
        assert(after[i] == after.take(width as int)[i]);
        assert(after.take(width as int)[i] == before.subrange(width as int, 2 * width as int)[i]);
        assert(before.subrange(width as int, 2 * width as int)[i] == before[width + i]);
        assert(before[width + i] == before.take((start + readable) as int)[width + i]);
        assert(before.take((start + readable) as int)[width + i]
            == input.subrange((position - start) as int, (position + readable) as int)[width + i]);
        assert(input.subrange((position - start) as int, (position + readable) as int)[width + i]
            == input[position - start + width + i]);
    }
    assert(after.take(end as int) =~=
        input.subrange((position - (start - width)) as int, (position + readable) as int));
}

#[cfg(target_arch = "x86")]
fn slide_retained_window(
    state: &mut State<'_>, upper: Ghost<nat>, input: Ghost<Seq<u8>>, position: Ghost<nat>,
)
    requires old(state).head.valid(), old(state).prev.valid(),
        old(state).window.valid(), old(state).window.storage_initialized(),
        old(state).w_size == old(state).prev.capacity_spec(),
        old(state).window.capacity_spec() == 2 * old(state).w_size,
        retained_links(old(state).prev.values(), upper@), old(state).w_size < upper@,
        crate::hash_batch::past(old(state).head.values(), upper@ as int),
        old(state).w_size < old(state).strstart,
        old(state).strstart as int + old(state).lookahead <= 2 * old(state).w_size,
        crate::encoder_match_prefix_specs::lz_window(input@, old(state).window.values(),
            old(state).strstart as nat, position@, old(state).lookahead as nat),
    ensures slide_hash::hash_tables_shifted(old(state), final(state)),
        (State {
            window: old(state).window, head: old(state).head, prev: old(state).prev,
            strstart: old(state).strstart, match_start: old(state).match_start,
            prev_length: old(state).prev_length, block_start: old(state).block_start,
            insert: old(state).insert, ..*final(state)
        }) == *old(state),
        final(state).window.valid(), final(state).window.storage_initialized(),
        final(state).window.pointer_spec() == old(state).window.pointer_spec(),
        final(state).window.capacity_spec() == old(state).window.capacity_spec(),
        final(state).window.owns_storage() == old(state).window.owns_storage(),
        final(state).window.released() == old(state).window.released(),
        final(state).strstart == old(state).strstart - old(state).w_size,
        final(state).match_start as int == if old(state).match_start >= old(state).w_size {
            old(state).match_start as int - old(state).w_size
        } else { 0 },
        final(state).prev_length == if old(state).match_start >= old(state).w_size {
            old(state).prev_length
        } else { 0 },
        retained_links(final(state).prev.values(), (upper@ - old(state).w_size) as nat),
        crate::hash_batch::past(final(state).head.values(), upper@ as int - old(state).w_size),
        crate::encoder_match_prefix_specs::lz_window(input@, final(state).window.values(),
            final(state).strstart as nat, position@, final(state).lookahead as nat),
        crate::encoder_match_prefix_specs::full_lz_window(input@, old(state).window.values(),
            old(state).strstart as nat, position@, old(state).lookahead as nat)
            ==> crate::encoder_match_prefix_specs::full_lz_window(input@, final(state).window.values(),
                final(state).strstart as nat, position@, final(state).lookahead as nat),
{
    let ghost heads = state.head.values();
    let ghost links = state.prev.values();
    let ghost window = state.window.values();
    let ghost start = state.strstart;
    proof {
        state.head.storage_values();
        state.prev.storage_values();
        state.window.storage_values();
    }
    slide_hash::slide_match_window(state);
    proof {
        state.head.storage_values();
        state.prev.storage_values();
        state.window.storage_values();
        retained_slide_links(links, state.prev.values(), upper@);
        lz_window_slide(input@, window, state.window.values(), start as nat, position@,
            state.lookahead as nat, state.w_size as nat);
        reveal(crate::hash_batch::past);
        assert forall|i: int| 0 <= i < state.head.values().len() implies
            #[trigger] state.head.values()[i] == 0
                || (state.head.values()[i] as int) < upper@ - state.w_size by {
            assert(heads[i] == 0 || (heads[i] as int) < upper@);
        }
    }
}

#[cfg(target_arch = "x86")]
fn retained_state_batch(state: &mut State<'_>, start: usize, count: usize)
    requires old(state).head.valid(), old(state).prev.valid(),
        old(state).window.valid(), old(state).window.storage_initialized(),
        old(state).w_size == old(state).prev.capacity_spec(),
        retained_links(old(state).prev.values(), start as nat),
        crate::hash_batch::past(old(state).head.values(), start as int),
        start as int + count + 3 <= old(state).window.capacity_spec() <= 65536,
    ensures hash_calc::hash_storage(old(state), final(state)),
        (State { head: old(state).head, prev: old(state).prev,
            ins_h: old(state).ins_h, ..*final(state) }) == *old(state),
        retained_links(final(state).prev.values(), start as nat + count as nat),
        crate::hash_batch::past(final(state).head.values(), start as int + count),
{
    let ghost heads = state.head.values();
    let ghost links = state.prev.values();
    let ghost history = state.ins_h;
    proof {
        state.head.storage_values();
        state.prev.storage_values();
        state.window.storage_values();
    }
    state.insert_string(start, count);
    proof {
        match state.hash_calc_variant {
            state::HashCalcVariant::Standard => {
                retained_batch_from(state.window.values(), heads, links, start as nat, count as nat);
            },
            state::HashCalcVariant::Roll => {
                retained_rolling_batch_from(state.window.values(), heads, links, history,
                    start as nat, count as nat);
            },
        }
    }
}

#[cfg(target_arch = "x86")]
fn slide_and_resume_candidate_search(
    state: &mut State<'_>, insertion_start: usize, input: Ghost<Seq<u8>>, position: Ghost<nat>,
    slow: bool,
) -> (result: Option<(usize, u16)>)
    requires old(state).head.valid(), old(state).prev.valid(),
        old(state).window.valid(), old(state).window.storage_initialized(),
        old(state).w_size == old(state).prev.capacity_spec(),
        old(state).window.capacity_spec() == 2 * old(state).w_size,
        old(state).window_size == old(state).window.capacity_spec(),
        retained_links(old(state).prev.values(), insertion_start as nat),
        crate::hash_batch::past(old(state).head.values(), insertion_start as int),
        old(state).w_size < insertion_start <= old(state).strstart,
        old(state).strstart as int + MIN_LOOKAHEAD <= old(state).window.capacity_spec(),
        old(state).strstart as int + old(state).lookahead <= old(state).window.capacity_spec(),
        old(state).prev_length == 2, old(state).match_start == 0,
        slow ==> old(state).lookahead >= 3,
        crate::encoder_match_prefix_specs::lz_window(input@, old(state).window.values(),
            old(state).strstart as nat, position@, old(state).lookahead as nat),
    ensures hash_calc::hash_storage(old(state), final(state)),
        (State {
            window: old(state).window, head: old(state).head, prev: old(state).prev,
            strstart: old(state).strstart, match_start: old(state).match_start,
            prev_length: old(state).prev_length, block_start: old(state).block_start,
            insert: old(state).insert, ins_h: old(state).ins_h, ..*final(state)
        }) == *old(state),
        final(state).window.valid(), final(state).window.storage_initialized(),
        final(state).window.pointer_spec() == old(state).window.pointer_spec(),
        final(state).window.capacity_spec() == old(state).window.capacity_spec(),
        final(state).window.owns_storage() == old(state).window.owns_storage(),
        final(state).window.released() == old(state).window.released(),
        final(state).strstart == old(state).strstart - old(state).w_size,
        retained_links(final(state).prev.values(), final(state).strstart as nat + 1),
        crate::encoder_match_prefix_specs::recent_links(
            final(state).prev.values(), final(state).strstart as nat + 1),
        crate::hash_batch::past(final(state).head.values(), final(state).strstart as int + 1),
        crate::encoder_match_prefix_specs::lz_window(input@, final(state).window.values(),
            final(state).strstart as nat, position@, final(state).lookahead as nat),
        crate::encoder_match_prefix_specs::full_lz_window(input@, old(state).window.values(),
            old(state).strstart as nat, position@, old(state).lookahead as nat)
            ==> crate::encoder_match_prefix_specs::full_lz_window(input@, final(state).window.values(),
                final(state).strstart as nat, position@, final(state).lookahead as nat),
        result.is_some() <==>
            final(state).prev.values()[(final(state).strstart & ((final(state).w_size - 1) as usize)) as int] != 0
            && final(state).prev.values()[(final(state).strstart & ((final(state).w_size - 1) as usize)) as int]
                >= longest_match::initial_limit(final(state)),
        result.is_some() ==> result.unwrap() == (2usize, 0u16)
            || longest_match::found_match(final(state), result.unwrap().0, result.unwrap().1),
        result.is_some() && result.unwrap().0 >= 3 ==>
            input@.take(position@ as int)
                + crate::match_copy_specs::repeated(input@.take(position@ as int),
                    (final(state).strstart - result.unwrap().1) as nat, result.unwrap().0 as nat)
                == input@.take((position@ + result.unwrap().0) as int),
{
    proof {
        state.head.storage_values();
        state.prev.storage_values();
        state.window.storage_values();
    }
    slide_retained_window(state, Ghost(insertion_start as nat), input, position);
    let start = insertion_start - state.w_size;
    let scan = state.strstart;
    retained_state_batch(state, start, scan - start);
    proof {
        reveal(crate::hash_batch::past);
        state.head.storage_values();
        state.prev.storage_values();
        state.window.storage_values();
    }
    let ghost links = state.prev.values();
    let candidate = state.quick_insert_string(scan);
    proof {
        state.head.storage_values();
        state.prev.storage_values();
        reveal(crate::hash_batch::past);
        assert(candidate < scan);
        retained_indices(state.w_size, scan, scan);
        let index = (scan & ((state.w_size - 1) as usize)) as int;
        assert(state.prev.values() =~= links.update(index, candidate));
        retained_link_insert(links, scan, candidate);
        assert(crate::hash_batch::past(state.head.values(), scan as int + 1));
    }
    if candidate != 0 && scan - candidate as usize <= state.w_size - MIN_LOOKAHEAD {
        proof {
            retained_ordered_chain(state.prev.values(), scan as nat + 1, candidate,
                longest_match::initial_limit(state),
                crate::encoder_match_prefix_specs::chain_budget(longest_match::initial_chain(state)));
            assert(state.prev.values().take(state.w_size as int) =~= state.prev.values());
        }
        if slow {
            Some(longest_match::longest_match_slow(state, candidate))
        } else {
            Some(longest_match::longest_match(state, candidate))
        }
    } else {
        None
    }
}

#[cfg(target_arch = "x86")]
fn advance_slide_and_search(
    state: &mut State<'_>, count: usize, insertion_start: usize,
    input: Ghost<Seq<u8>>, position: Ghost<nat>, slow: bool,
) -> (result: Option<(usize, u16)>)
    requires old(state).head.valid(), old(state).prev.valid(),
        old(state).window.valid(), old(state).window.storage_initialized(),
        old(state).w_size == old(state).prev.capacity_spec(),
        old(state).window.capacity_spec() == 2 * old(state).w_size,
        old(state).window_size == old(state).window.capacity_spec(),
        retained_links(old(state).prev.values(), insertion_start as nat),
        crate::hash_batch::past(old(state).head.values(), insertion_start as int),
        old(state).w_size < insertion_start <= old(state).strstart,
        old(state).strstart as int + count + MIN_LOOKAHEAD <= old(state).window.capacity_spec(),
        count <= old(state).lookahead, slow ==> count + 3 <= old(state).lookahead,
        old(state).prev_length == 2, old(state).match_start == 0,
        crate::encoder_match_prefix_specs::full_lz_window(input@, old(state).window.values(),
            old(state).strstart as nat, position@, old(state).lookahead as nat),
    ensures final(state).strstart as int == old(state).strstart as int + count - old(state).w_size,
        final(state).lookahead as int == old(state).lookahead as int - count,
        final(state).window.valid(), final(state).window.storage_initialized(),
        final(state).window.pointer_spec() == old(state).window.pointer_spec(),
        final(state).window.owns_storage() == old(state).window.owns_storage(),
        final(state).window.released() == old(state).window.released(),
        crate::encoder_match_prefix_specs::full_lz_window(input@, final(state).window.values(),
            final(state).strstart as nat, position@ + count as nat, final(state).lookahead as nat),
        result.is_some() ==> result.unwrap() == (2usize, 0u16)
            || longest_match::found_match(final(state), result.unwrap().0, result.unwrap().1),
        result.is_some() && result.unwrap().0 >= 3 ==>
            input@.take((position@ + count) as int)
                + crate::match_copy_specs::repeated(input@.take((position@ + count) as int),
                    (final(state).strstart - result.unwrap().1) as nat, result.unwrap().0 as nat)
                == input@.take((position@ + count + result.unwrap().0) as int),
{
    proof { state.window.storage_values(); }
    state.advance_match_input(count);
    proof {
        crate::encoder_match_prefix_proofs::full_lz_search_window(input@, state.window.values(),
            state.strstart as nat, position@ + count as nat, state.lookahead as nat);
    }
    slide_and_resume_candidate_search(state, insertion_start, input,
        Ghost(position@ + count as nat), slow)
}

#[cfg(target_arch = "x86")]
fn finish_retained_previous_match(state: &mut State<'_>, max_insert: usize) -> (frontier: usize)
    requires old(state).head.valid(), old(state).prev.valid(),
        old(state).window.valid(), old(state).window.storage_initialized(),
        old(state).w_size == old(state).prev.capacity_spec(),
        retained_links(old(state).prev.values(), old(state).strstart as nat + 1),
        crate::hash_batch::past(old(state).head.values(), old(state).strstart as int + 1),
        old(state).strstart as int + 260 <= old(state).window.capacity_spec() <= 65536,
        old(state).strstart as int + old(state).lookahead <= old(state).window.capacity_spec(),
        3 <= old(state).prev_length <= 258, old(state).lookahead >= 4,
        old(state).prev_length as int - 1 <= old(state).lookahead,
        max_insert as int == old(state).strstart as int + old(state).lookahead - 3,
    ensures hash_calc::hash_storage(old(state), final(state)),
        (State {
            head: old(state).head, prev: old(state).prev, ins_h: old(state).ins_h,
            strstart: old(state).strstart, lookahead: old(state).lookahead,
            prev_length: old(state).prev_length, match_available: old(state).match_available,
            ..*final(state)
        }) == *old(state),
        final(state).strstart as int == old(state).strstart as int + old(state).prev_length - 1,
        final(state).lookahead as int == old(state).lookahead as int - old(state).prev_length + 1,
        final(state).prev_length == 0, !final(state).match_available,
        retained_links(final(state).prev.values(), frontier as nat),
        crate::hash_batch::past(final(state).head.values(), frontier as int),
        1 <= frontier <= final(state).strstart <= frontier as int + 2,
        final(state).lookahead >= 2 ==> frontier == final(state).strstart,
        forall|input: Seq<u8>, position: nat|
            #[trigger] crate::encoder_match_prefix_specs::full_lz_window(input,
                old(state).window.values(), old(state).strstart as nat, position, old(state).lookahead as nat)
            ==> crate::encoder_match_prefix_specs::full_lz_window(input,
                final(state).window.values(), final(state).strstart as nat,
                (position + old(state).prev_length - 1) as nat, final(state).lookahead as nat),
{
    proof {
        state.head.storage_values();
        state.prev.storage_values();
        state.window.storage_values();
    }
    let start = state.strstart + 1;
    let count = Ord::min(state.prev_length as usize - 2, max_insert - state.strstart);
    let ghost bytes = state.window.values();
    let ghost heads = state.head.values();
    let ghost links = state.prev.values();
    let ghost history = state.ins_h;
    state.finish_previous_match(max_insert);
    proof {
        match state.hash_calc_variant {
            state::HashCalcVariant::Standard =>
                retained_batch_from(bytes, heads, links, start as nat, count as nat),
            state::HashCalcVariant::Roll =>
                retained_rolling_batch_from(bytes, heads, links, history, start as nat, count as nat),
        }
    }
    start + count
}

#[cfg(target_arch = "x86")]
spec fn lazy_history(state: &State<'_>, input: Seq<u8>, origin: nat, position: nat) -> bool {
    state.window.valid() && state.window.storage_initialized()
        && state.head.valid() && state.prev.valid()
        && unwrapped_width(state.w_size as nat)
        && state.w_size == state.prev.capacity_spec()
        && state.window_size == 2 * state.w_size
        && state.window_size == state.window.capacity_spec()
        && state.strstart + state.lookahead <= state.window_size
        && state.prev_length <= 258
        && (state.lookahead >= 4 && state.strstart > 0 ==>
            retained_links(state.prev.values(), state.strstart as nat))
        && crate::hash_batch::past(state.head.values(), state.strstart as int)
        && (state.match_available ==> state.strstart > 0)
        && (!state.match_available ==> state.prev_length < 3)
        && (state.prev_length >= 3 ==> longest_match::deferred_match(state))
        && state.token_tally_ready()
        && crate::encoder_match_prefix_specs::full_lz_window(input, state.window.values(),
            state.strstart as nat, position, state.lookahead as nat)
        && crate::encoder_history_specs::prefix(input, origin, state.sym_buf.records(),
            if state.match_available { (position - 1) as nat } else { position })
}

#[cfg(target_arch = "x86")]
fn lazy_nonflushing_step(
    state: &mut State<'_>, slow: bool,
    input: Ghost<Seq<u8>>, origin: Ghost<nat>, position: Ghost<nat>,
) -> (consumed: usize)
    requires lazy_history(old(state), input@, origin@, position@),
        old(state).strstart as int + MIN_LOOKAHEAD <= old(state).window_size,
        old(state).lookahead > 0,
        old(state).sym_buf.filled_spec() as int + 6 < old(state).sym_buf.capacity_spec(),
    ensures 1 <= consumed <= 258, consumed <= old(state).lookahead,
        final(state).level == old(state).level,
        final(state).allocation_start == old(state).allocation_start,
        final(state).total_allocation_size == old(state).total_allocation_size,
        lazy_history(final(state), input@, origin@, position@ + consumed as nat),
        final(state).sym_buf.filled_spec() <= old(state).sym_buf.filled_spec() + 3 * consumed,
        final(state).strstart as int == old(state).strstart as int + consumed,
        final(state).lookahead as int + consumed == old(state).lookahead,
        final(state).window == old(state).window, final(state).bit_writer == old(state).bit_writer,
        hash_calc::hash_storage(old(state), final(state)),
        final(state).w_size == old(state).w_size, final(state).window_size == old(state).window_size,
        final(state).lookahead >= 4 ==>
            retained_links(final(state).prev.values(), final(state).strstart as nat),
        crate::hash_batch::past(final(state).head.values(), final(state).strstart as int),
        final(state).prev_length <= 258,
        final(state).match_available ==> final(state).strstart > 0,
        !final(state).match_available ==> final(state).prev_length < 3,
        final(state).prev_length >= 3 ==> longest_match::deferred_match(final(state)),
        final(state).token_tally_ready(),
        final(state).sym_buf.pointer_spec() == old(state).sym_buf.pointer_spec(),
        final(state).sym_buf.capacity_spec() == old(state).sym_buf.capacity_spec(),
        final(state).sym_buf.owns_storage() == old(state).sym_buf.owns_storage(),
        final(state).sym_buf.released() == old(state).sym_buf.released(),
        crate::encoder_match_prefix_specs::full_lz_window(input@, final(state).window.values(),
            final(state).strstart as nat, position@ + consumed as nat, final(state).lookahead as nat),
        crate::encoder_history_specs::prefix(input@, origin@, final(state).sym_buf.records(),
            if final(state).match_available { (position@ + consumed - 1) as nat }
            else { position@ + consumed as nat }),
{
    proof {
        state.head.storage_values();
        state.prev.storage_values();
        state.window.storage_values();
        reveal(crate::hash_batch::past);
    }
    let previous = state.prev_length;
    let lookahead = state.lookahead;
    let distance = state.max_dist();
    let length = longest_match::lazy_match(state, slow, distance);
    proof { state.prev.storage_values(); }
    if state.prev_length >= 3 && length <= state.prev_length as usize {
        let max_insert = state.strstart + state.lookahead - 3;
        let flush = state.tally_previous_match();
        assert(!flush);
        if lookahead >= 4 {
            let _ = finish_retained_previous_match(state, max_insert);
        } else {
            state.finish_previous_match(max_insert);
            proof {
                reveal_with_fuel(crate::hash_batch::prefix, 1);
                reveal_with_fuel(crate::hash_roll_batch::prefix, 1);
            }
        }
        (previous - 1) as usize
    } else {
        if state.match_available {
            let flush = state.tally_previous_literal();
            assert(!flush);
        } else {
            state.match_available = true;
        }
        state.defer_match_input(length);
        1
    }
}

#[cfg(target_arch = "x86")]
fn lazy_nonflushing_tokens(
    state: &mut State<'_>, slow: bool,
    input: Ghost<Seq<u8>>, origin: Ghost<nat>, position: Ghost<nat>,
) -> (consumed: usize)
    requires lazy_history(old(state), input@, origin@, position@),
        old(state).strstart as int + old(state).lookahead + MIN_LOOKAHEAD <= old(state).window_size,
        old(state).sym_buf.filled_spec() as int + 3 * old(state).lookahead + 9
            <= old(state).sym_buf.capacity_spec(),
    ensures consumed == old(state).lookahead, final(state).lookahead == 0,
        final(state).level == old(state).level,
        final(state).allocation_start == old(state).allocation_start,
        final(state).total_allocation_size == old(state).total_allocation_size,
        !final(state).match_available,
        final(state).sym_buf.filled_spec() <= old(state).sym_buf.filled_spec() + 3 * consumed + 3,
        lazy_history(final(state), input@, origin@, position@ + consumed as nat),
        final(state).strstart as int == old(state).strstart as int + consumed,
        final(state).window == old(state).window, final(state).bit_writer == old(state).bit_writer,
        hash_calc::hash_storage(old(state), final(state)),
        final(state).sym_buf.pointer_spec() == old(state).sym_buf.pointer_spec(),
        final(state).sym_buf.capacity_spec() == old(state).sym_buf.capacity_spec(),
        final(state).sym_buf.owns_storage() == old(state).sym_buf.owns_storage(),
        final(state).sym_buf.released() == old(state).sym_buf.released(),
        crate::encoder_history_specs::prefix(input@, origin@, final(state).sym_buf.records(),
            position@ + consumed as nat),
{
    let initial = state.lookahead;
    let ghost before = *state;
    while state.lookahead > 0
        invariant state.lookahead <= initial,
            state.level == before.level,
            state.allocation_start == before.allocation_start,
            state.total_allocation_size == before.total_allocation_size,
            lazy_history(state, input@, origin@, position@ + (initial - state.lookahead) as nat),
            state.strstart + state.lookahead == before.strstart + initial,
            state.strstart + state.lookahead + MIN_LOOKAHEAD <= state.window_size,
            state.sym_buf.filled_spec() + 3 * state.lookahead + 9 <= state.sym_buf.capacity_spec(),
            state.sym_buf.filled_spec() <= before.sym_buf.filled_spec() + 3 * (initial - state.lookahead),
            state.window == before.window, state.bit_writer == before.bit_writer,
            hash_calc::hash_storage(&before, state),
            state.sym_buf.pointer_spec() == before.sym_buf.pointer_spec(),
            state.sym_buf.capacity_spec() == before.sym_buf.capacity_spec(),
            state.sym_buf.owns_storage() == before.sym_buf.owns_storage(),
            state.sym_buf.released() == before.sym_buf.released(),
        decreases state.lookahead,
    {
        let ghost current = position@ + (initial - state.lookahead) as nat;
        let _ = lazy_nonflushing_step(state, slow, input, origin, Ghost(current));
    }
    if state.match_available {
        let flush = state.tally_previous_literal();
        assert(!flush);
        state.match_available = false;
    }
    initial
}

#[cfg(target_arch = "x86")]
#[verifier::prophetic]
spec fn lazy_storage_frame(storage: state::StateStorage<'_>, result: &State<'_>) -> bool {
    result.allocation_start == storage.allocation_start
        && result.total_allocation_size == storage.total_allocation_size
        && result.window.valid() && result.window.storage_initialized()
        && result.window.pointer_spec() == storage.window.pointer_spec()
        && result.window.capacity_spec() == storage.window.capacity_spec()
        && result.window.owns_storage() == storage.window.owns_storage()
        && result.window.released() == storage.window.released()
        && result.head.valid() && result.prev.valid() && result.sym_buf.valid()
        && result.head.pointer_spec() == storage.head.pointer_spec()
        && result.head.owns_storage() == storage.head.owns_storage()
        && result.head.released() == storage.head.released()
        && result.prev.pointer_spec() == storage.prev.pointer_spec()
        && result.prev.capacity_spec() == storage.prev.capacity_spec()
        && result.prev.owns_storage() == storage.prev.owns_storage()
        && result.prev.released() == storage.prev.released()
        && result.sym_buf.pointer_spec() == storage.sym_buf.pointer_spec()
        && result.sym_buf.capacity_spec() == storage.sym_buf.capacity_spec()
        && result.sym_buf.owns_storage() == storage.sym_buf.owns_storage()
        && result.sym_buf.released() == storage.sym_buf.released()
        && result.bit_writer.valid()
        && result.bit_writer.pending.pointer_spec() == storage.pending.pointer_spec()
        && result.bit_writer.pending.capacity_spec() == storage.pending.capacity_spec()
        && result.bit_writer.pending.owns_storage() == storage.pending.owns_storage()
        && result.bit_writer.pending.released() == storage.pending.released()
}

#[cfg(target_arch = "x86")]
fn constructed_lazy_prefix_records<'a>(
    storage: state::StateStorage<'a>, lit_bufsize: usize,
    crc_fold: crate::crc32::Crc32Fold, level: i8, length: usize,
) -> (result: State<'a>)
    requires storage.pending.valid(), storage.pending.pending_spec() == 0,
        storage.pending.out_spec() == 0, storage.pending.capacity_spec() > 5,
        storage.window.valid(), storage.window.storage_initialized(),
        storage.sym_buf.valid(), 3 * length as int + 9 <= storage.sym_buf.capacity_spec(),
        storage.head.valid(), storage.prev.valid(),
        unwrapped_width(storage.prev.capacity_spec() as nat),
        storage.window.capacity_spec() == 2 * storage.prev.capacity_spec(),
        length as int + MIN_LOOKAHEAD <= storage.window.capacity_spec(),
        4 <= level <= 9,
    ensures result.window == storage.window, result.strstart == length, result.lookahead == 0,
        lazy_storage_frame(storage, &result),
        !result.match_available, result.level == level, result.token_tally_ready(),
        result.bit_writer.valid(), result.bit_writer.bits_valid == 0,
        result.bit_writer.pending == storage.pending,
        result.head.valid(), result.prev.valid(),
        result.head.pointer_spec() == storage.head.pointer_spec(),
        result.head.owns_storage() == storage.head.owns_storage(),
        result.head.released() == storage.head.released(),
        result.prev.pointer_spec() == storage.prev.pointer_spec(),
        result.prev.capacity_spec() == storage.prev.capacity_spec(),
        result.prev.owns_storage() == storage.prev.owns_storage(),
        result.prev.released() == storage.prev.released(),
        result.sym_buf.pointer_spec() == storage.sym_buf.pointer_spec(),
        result.sym_buf.capacity_spec() == storage.sym_buf.capacity_spec(),
        result.sym_buf.owns_storage() == storage.sym_buf.owns_storage(),
        result.sym_buf.released() == storage.sym_buf.released(),
        result.sym_buf.records().len() <= length as int + 1,
        crate::encoder_history_specs::prefix(result.window.values(), 0,
            result.sym_buf.records(), length as nat),
{
    let width = storage.prev.len();
    let mut state = State::from_allocated_storage(
        storage, width, lit_bufsize, level, 0, state::Strategy::Default, crc_fold);
    state.zng_tr_init();
    state.initialize_match_state();
    state.lookahead = length;
    let ghost input = state.window.values();
    proof {
        state.head.storage_values();
        state.prev.storage_values();
        state.window.storage_values();
        reveal(crate::hash_batch::past);
        assert forall|i: int| 0 <= i < state.head.values().len() implies
            #[trigger] state.head.values()[i] == 0 by {
            assert(state.head.contents()[i] == vstd::raw_ptr::MemContents::Init(0u16));
        }
        crate::encoder_history_proofs::empty(input, 0);
        assert(input.take(length as int) =~= input.subrange(0, length as int));
    }
    let slow = state.max_chain_length > 1024;
    let _ = lazy_nonflushing_tokens(&mut state, slow, Ghost(input), Ghost(0nat), Ghost(0nat));
    proof { state.sym_buf.storage_shape(); }
    state
}

#[cfg(target_arch = "x86")]
fn constructed_lazy_fixed_frame<'a>(
    storage: state::StateStorage<'a>, lit_bufsize: usize,
    crc_fold: crate::crc32::Crc32Fold, level: i8, length: usize,
) -> (result: State<'a>)
    requires storage.pending.valid(), storage.pending.pending_spec() == 0,
        storage.pending.out_spec() == 0,
        4 * (length as int + 1) + 16 <= storage.pending.capacity_spec(),
        storage.window.valid(), storage.window.storage_initialized(),
        storage.sym_buf.valid(), 3 * length as int + 9 <= storage.sym_buf.capacity_spec(),
        storage.head.valid(), storage.prev.valid(),
        unwrapped_width(storage.prev.capacity_spec() as nat),
        storage.window.capacity_spec() == 2 * storage.prev.capacity_spec(),
        length as int + MIN_LOOKAHEAD <= storage.window.capacity_spec(),
        4 <= level <= 9,
    ensures result.window == storage.window, result.strstart == length, result.lookahead == 0,
        lazy_storage_frame(storage, &result),
        !result.match_available, result.level == level, result.token_tally_ready(),
        result.bit_writer.valid(), result.bit_writer.bits_valid == 0,
        result.bit_writer.bit_buffer == 0,
        result.bit_writer.pending.out_spec() == 0,
        result.bit_writer.pending.capacity_spec() == storage.pending.capacity_spec(),
        result.bit_writer.pending.pointer_spec() == storage.pending.pointer_spec(),
        result.bit_writer.pending.owns_storage() == storage.pending.owns_storage(),
        result.bit_writer.pending.released() == storage.pending.released(),
        1 <= result.bit_writer.pending.pending_spec() <= 4 * (length as int + 1) + 16,
        forall|i: int| result.bit_writer.pending.pending_spec() <= i
            < storage.pending.capacity_spec() ==>
            #[trigger] result.bit_writer.pending.contents()[i] == storage.pending.contents()[i],
        exists|body: Seq<bool>|
            #[trigger] crate::payload_history_specs::payload(
                crate::fixed_tree_specs::literal_lengths(), crate::fixed_tree_specs::distance_lengths(),
                body, Seq::<u8>::empty(), result.window.values().take(length as int))
            && crate::bit_specs::input_bits(result.bit_writer.pending.bytes())
                == crate::bit_specs::octet_padded(
                    crate::block_header_specs::bits(crate::block_header::BlockType::StaticTrees, true)
                        + body),
{
    hide(crate::payload_history_specs::payload);
    hide(crate::encoder_history_specs::prefix);
    hide(crate::encoder_symbol_specs::fixed_record_fields);
    hide(crate::encoder_symbol_specs::field_bits);
    let mut state = constructed_lazy_prefix_records(storage, lit_bufsize, crc_fold, level, length);
    let ghost before = state.bit_writer;
    let ghost tokens = state.sym_buf.records();
    proof {
        state.sym_buf.storage_shape();
        state.bit_writer.pending.release_frame();
        crate::encoder_symbol_proofs::fixed_record_sum_bounds(tokens);
        assert(state.bit_writer.pending.bytes() =~= Seq::<u8>::empty());
    }
    state.bit_writer.emit_fixed_frame(state.sym_buf.as_bytes(), true);
    let ghost (emitted, fields) = choose|emitted: Seq<u8>, fields: Seq<(u64, u8)>|
        #[trigger] crate::encoder_symbol_specs::fixed_record_fields(tokens, fields)
        && (forall|input: Seq<u8>, origin: nat, position: nat|
            #[trigger] crate::encoder_history_specs::prefix(input, origin, tokens, position) ==>
                crate::payload_history_specs::payload(
                    crate::fixed_tree_specs::literal_lengths(), crate::fixed_tree_specs::distance_lengths(),
                    crate::encoder_symbol_specs::field_bits(fields)
                        + crate::bit_specs::buffered_bits(crate::encoder_fixed_specs::literal(256).a as u64, 7),
                    input.take(origin as int), input.take(position as int)))
        && state.bit_writer.pending.bytes() == before.pending.bytes() + emitted
        && #[trigger] crate::bit_specs::input_bits(emitted)
            + crate::bit_specs::buffered_bits(state.bit_writer.bit_buffer, state.bit_writer.bits_valid)
            == crate::bit_specs::buffered_bits(before.bit_buffer, before.bits_valid)
                + crate::block_header_specs::bits(crate::block_header::BlockType::StaticTrees, true)
                + crate::encoder_symbol_specs::field_bits(fields)
                + crate::bit_specs::buffered_bits(crate::encoder_fixed_specs::literal(256).a as u64, 7);
    let ghost body = crate::encoder_symbol_specs::field_bits(fields)
        + crate::bit_specs::buffered_bits(crate::encoder_fixed_specs::literal(256).a as u64, 7);
    proof {
        assert(state.window.values().take(0) =~= Seq::<u8>::empty());
        assert(crate::payload_history_specs::payload(
            crate::fixed_tree_specs::literal_lengths(), crate::fixed_tree_specs::distance_lengths(),
            body, Seq::<u8>::empty(), state.window.values().take(length as int)));
        assert(state.bit_writer.stream_bits() =~=
            crate::block_header_specs::bits(crate::block_header::BlockType::StaticTrees, true) + body);
    }
    state.bit_writer.emit_align();
    proof {
        state.bit_writer.pending.release_frame();
        assert(crate::payload_history_specs::payload(
            crate::fixed_tree_specs::literal_lengths(), crate::fixed_tree_specs::distance_lengths(),
            body, Seq::<u8>::empty(), state.window.values().take(length as int)));
        assert(crate::bit_specs::input_bits(state.bit_writer.pending.bytes())
            == crate::bit_specs::octet_padded(
                crate::block_header_specs::bits(crate::block_header::BlockType::StaticTrees, true)
                    + body));
        assert(exists|candidate: Seq<bool>|
            #[trigger] crate::payload_history_specs::payload(
                crate::fixed_tree_specs::literal_lengths(), crate::fixed_tree_specs::distance_lengths(),
                candidate, Seq::<u8>::empty(), state.window.values().take(length as int))
            && crate::bit_specs::input_bits(state.bit_writer.pending.bytes())
                == crate::bit_specs::octet_padded(
                    crate::block_header_specs::bits(crate::block_header::BlockType::StaticTrees, true)
                        + candidate));
    }
    state
}

#[cfg(target_arch = "x86")]
fn copied_lazy_fixed_frame<'a>(
    storage: state::StateStorage<'a>, lit_bufsize: usize,
    crc_fold: crate::crc32::Crc32Fold, level: i8,
    next: &mut *mut u8, available: &mut u32, total: &mut core::ffi::c_ulong,
    Ghost(source_start): Ghost<nat>, Tracked(input): Tracked<&PointsToSlice<u8>>,
) -> (result: State<'a>)
    requires storage.pending.valid(), storage.pending.pending_spec() == 0,
        storage.pending.out_spec() == 0,
        4 * (*old(available) as int + 1) + 16 <= storage.pending.capacity_spec(),
        storage.window.valid(), storage.window.storage_initialized(),
        storage.sym_buf.valid(), 3 * *old(available) as int + 9 <= storage.sym_buf.capacity_spec(),
        storage.head.valid(), storage.prev.valid(),
        unwrapped_width(storage.prev.capacity_spec() as nat),
        storage.window.capacity_spec() == 2 * storage.prev.capacity_spec(),
        *old(available) as int + MIN_LOOKAHEAD <= storage.window.capacity_spec(),
        4 <= level <= 9,
        *old(available) > 0 ==> input.matches_range(*old(next), source_start, *old(available) as nat)
            && input.initialized(source_start, *old(available) as nat)
            && ((*old(next)).addr() + *old(available) <= storage.window.pointer_spec().addr()
                || storage.window.pointer_spec().addr() + *old(available) <= (*old(next)).addr()),
    ensures *final(available) == 0, lazy_storage_frame(storage, &result),
        (*final(next))@.provenance == (*old(next))@.provenance,
        (*final(next)).addr() == ((*old(next)).addr() as int + *old(available)) % (usize::MAX as int + 1),
        *final(total) == (*old(total) as int + *old(available)) % (core::ffi::c_ulong::MAX as int + 1),
        *old(available) == 0 ==> *final(next) == *old(next) && *final(total) == *old(total),
        result.strstart == *old(available), result.lookahead == 0, !result.match_available,
        1 <= result.bit_writer.pending.pending_spec() <= 4 * (*old(available) as int + 1) + 16,
        result.window.valid(), result.window.storage_initialized(),
        result.window.pointer_spec() == storage.window.pointer_spec(),
        result.window.capacity_spec() == storage.window.capacity_spec(),
        result.window.owns_storage() == storage.window.owns_storage(),
        result.window.released() == storage.window.released(),
        forall|i: int| *old(available) <= i < storage.window.capacity_spec() ==>
            #[trigger] result.window.contents()[i] == storage.window.contents()[i],
        result.bit_writer.valid(), result.bit_writer.bits_valid == 0,
        result.bit_writer.pending.out_spec() == 0,
        result.bit_writer.pending.capacity_spec() == storage.pending.capacity_spec(),
        result.bit_writer.pending.pointer_spec() == storage.pending.pointer_spec(),
        result.bit_writer.pending.owns_storage() == storage.pending.owns_storage(),
        result.bit_writer.pending.released() == storage.pending.released(),
        forall|i: int| result.bit_writer.pending.pending_spec() <= i < storage.pending.capacity_spec() ==>
            #[trigger] result.bit_writer.pending.contents()[i] == storage.pending.contents()[i],
        exists|body: Seq<bool>, original: Seq<u8>|
            #[trigger] crate::payload_history_specs::payload(
                crate::fixed_tree_specs::literal_lengths(), crate::fixed_tree_specs::distance_lengths(),
                body, Seq::<u8>::empty(), original)
            && original == if *old(available) == 0 { Seq::<u8>::empty() }
                else { input.values(source_start, *old(available) as nat) }
            && crate::bit_specs::input_bits(result.bit_writer.pending.bytes())
                == crate::bit_specs::octet_padded(
                    crate::block_header_specs::bits(crate::block_header::BlockType::StaticTrees, true)
                        + body),
{
    let length = *available as usize;
    let mut prepared = storage;
    let _ = crate::raw_window_input_cases::copy_to_window_and_settle(
        &mut prepared.window, next, available, total, 0, length, Ghost(source_start), Tracked(input));
    proof {
        prepared.window.storage_values();
        assert(prepared.window.values().take(length as int)
            =~= prepared.window.values().subrange(0, length as int));
        if length == 0 {
            assert(prepared.window.values().take(0) =~= Seq::<u8>::empty());
        }
    }
    constructed_lazy_fixed_frame(prepared, lit_bufsize, crc_fold, level, length)
}

#[cfg(target_arch = "x86")]
fn lazy_input_to_raw_output<'a>(
    storage: state::StateStorage<'a>, lit_bufsize: usize,
    crc_fold: crate::crc32::Crc32Fold, level: i8,
    next: &mut *mut u8, available: &mut u32, total: &mut core::ffi::c_ulong,
    Ghost(source_start): Ghost<nat>, Tracked(input): Tracked<&PointsToSlice<u8>>,
    destination: *mut u8, capacity: u32,
    Ghost(output_start): Ghost<nat>, Tracked(output): Tracked<&mut PointsToSlice<u8>>,
) -> (result: (State<'a>, usize))
    requires storage.pending.valid(), storage.pending.pending_spec() == 0,
        storage.pending.out_spec() == 0,
        4 * (*old(available) as int + 1) + 16 <= storage.pending.capacity_spec(),
        4 * (*old(available) as int + 1) + 16 <= capacity,
        storage.window.valid(), storage.window.storage_initialized(),
        storage.sym_buf.valid(), 3 * *old(available) as int + 9 <= storage.sym_buf.capacity_spec(),
        storage.head.valid(), storage.prev.valid(),
        unwrapped_width(storage.prev.capacity_spec() as nat),
        storage.window.capacity_spec() == 2 * storage.prev.capacity_spec(),
        *old(available) as int + MIN_LOOKAHEAD <= storage.window.capacity_spec(),
        4 <= level <= 9,
        old(output).matches_range(destination, output_start, capacity as nat),
        *old(available) > 0 ==> input.matches_range(*old(next), source_start, *old(available) as nat)
            && input.initialized(source_start, *old(available) as nat)
            && ((*old(next)).addr() + *old(available) <= storage.window.pointer_spec().addr()
                || storage.window.pointer_spec().addr() + *old(available) <= (*old(next)).addr()),
    ensures *final(available) == 0, lazy_storage_frame(storage, &result.0),
        (*final(next))@.provenance == (*old(next))@.provenance,
        (*final(next)).addr() == ((*old(next)).addr() as int + *old(available)) % (usize::MAX as int + 1),
        *final(total) == (*old(total) as int + *old(available)) % (core::ffi::c_ulong::MAX as int + 1),
        *old(available) == 0 ==> *final(next) == *old(next) && *final(total) == *old(total),
        result.0.strstart == *old(available), result.0.lookahead == 0, !result.0.match_available,
        result.0.bit_writer.valid(), result.0.bit_writer.bits_valid == 0,
        result.0.bit_writer.pending.pending_spec() == 0, result.0.bit_writer.pending.out_spec() == 0,
        result.0.bit_writer.pending.pointer_spec() == storage.pending.pointer_spec(),
        result.0.bit_writer.pending.capacity_spec() == storage.pending.capacity_spec(),
        result.0.bit_writer.pending.owns_storage() == storage.pending.owns_storage(),
        result.0.bit_writer.pending.released() == storage.pending.released(),
        1 <= result.1 <= capacity, result.1 <= 4 * (*old(available) as int + 1) + 16,
        final(output).ptr() == old(output).ptr(), final(output).len() == old(output).len(),
        final(output).initialized(output_start, result.1 as nat),
        forall|i: int| 0 <= i < old(output).len() && !(output_start <= i < output_start + result.1) ==>
            #[trigger] final(output)@.contents[i] == old(output)@.contents[i],
        exists|body: Seq<bool>, original: Seq<u8>|
            #[trigger] crate::payload_history_specs::payload(
                crate::fixed_tree_specs::literal_lengths(), crate::fixed_tree_specs::distance_lengths(),
                body, Seq::<u8>::empty(), original)
            && original == if *old(available) == 0 { Seq::<u8>::empty() }
                else { input.values(source_start, *old(available) as nat) }
            && crate::bit_specs::input_bits(final(output).values(output_start, result.1 as nat))
                == crate::bit_specs::octet_padded(
                    crate::block_header_specs::bits(crate::block_header::BlockType::StaticTrees, true)
                        + body),
{
    let mut state = copied_lazy_fixed_frame(
        storage, lit_bufsize, crc_fold, level, next, available, total, Ghost(source_start), Tracked(input));
    let mut cursor = destination;
    let mut remaining = capacity;
    let mut written_total = 0;
    let written = unsafe {
        state.bit_writer.flush_to_raw_output(
            &mut cursor, &mut written_total, &mut remaining, Ghost(output_start), Tracked(output))
    };
    proof {
        state.bit_writer.pending.release_frame();
        assert(state.bit_writer.pending.bytes() =~= Seq::<u8>::empty());
        assert(state.bit_writer.stream_bits() =~= Seq::<bool>::empty());
    }
    (state, written)
}

#[cfg(target_arch = "x86")]
struct ReclaimedLazyOutput {
    arena: Tracked<vstd::raw_ptr::PointsToRaw>,
    output: Tracked<PointsToSlice<u8>>,
    written: usize,
    consumed: core::ffi::c_ulong,
}

#[cfg(target_arch = "x86")]
#[verifier::spinoff_prover]
fn partitioned_lazy_input_to_output(
    allocation: core::ptr::NonNull<u8>, layout: &allocation_layout::DeflateAllocOffsets,
    arena: Tracked<vstd::raw_ptr::PointsToRaw>,
    input_ptr: *mut u8, input_len: u32, input: Tracked<&PointsToSlice<u8>>,
    output_ptr: *mut u8, output_capacity: u32, output: Tracked<PointsToSlice<u8>>,
    encoder_crc: crate::crc32::Crc32Fold, level: i8,
) -> (result: ReclaimedLazyOutput)
    requires allocation.as_ptr().addr() != 0,
        allocation.as_ptr().addr() + layout.total_size <= usize::MAX,
        arena@.is_range(allocation.as_ptr().addr() as int, layout.total_size as int),
        arena@.provenance() == allocation.as_ptr()@.provenance,
        layout.state_pos == 0,
        vstd::layout::size_of::<State<'static>>() <= layout.window_pos,
        layout.window_pos + 65536 <= layout.prev_pos,
        layout.prev_pos + 65536 <= layout.head_pos,
        layout.head_pos + 2 * state::HASH_SIZE <= layout.pending_pos,
        layout.pending_pos + 65536 <= layout.sym_buf_pos,
        layout.sym_buf_pos + 49152 + 63 <= layout.total_size <= isize::MAX,
        layout.window_pos % 64 == 0, layout.prev_pos % 64 == 0,
        layout.head_pos % 64 == 0, layout.pending_pos % 64 == 0,
        layout.sym_buf_pos % 64 == 0,
        64nat % vstd::layout::align_of::<State<'static>>() == 0,
        4 <= level <= 9, input_len <= 16379,
        4 * (input_len as int + 1) + 16 <= output_capacity,
        input_len > 0 ==> input@.matches_range(input_ptr, 0, input_len as nat)
            && input@.initialized(0, input_len as nat)
            && (input_ptr.addr() + input_len <= allocation.as_ptr().addr()
                || allocation.as_ptr().addr() + layout.total_size <= input_ptr.addr()),
        output@.matches_range(output_ptr, 0, output_capacity as nat),
    ensures result.arena@.is_range(allocation.as_ptr().addr() as int, layout.total_size as int),
        result.arena@.provenance() == allocation.as_ptr()@.provenance,
        result.consumed == input_len,
        1 <= result.written <= output_capacity,
        result.written <= 4 * (input_len as int + 1) + 16,
        result.output@.ptr() == output@.ptr(), result.output@.len() == output@.len(),
        result.output@.initialized(0, result.written as nat),
        forall|i: int| result.written <= i < output@.len() ==>
            #[trigger] result.output@.view().contents[i] == output@.view().contents[i],
        exists|body: Seq<bool>, original: Seq<u8>|
            #[trigger] crate::payload_history_specs::payload(
                crate::fixed_tree_specs::literal_lengths(), crate::fixed_tree_specs::distance_lengths(),
                body, Seq::<u8>::empty(), original)
            && original == if input_len == 0 { Seq::<u8>::empty() }
                else { input@.values(0, input_len as nat) }
            && crate::bit_specs::input_bits(result.output@.values(0, result.written as nat))
                == crate::bit_specs::octet_padded(
                    crate::block_header_specs::bits(crate::block_header::BlockType::StaticTrees, true)
                        + body),
{
    let parts = unsafe {
        allocation_partition::partition::<State<'static>>(
            allocation.as_ptr(), layout, 32768, 16384, arena)
    };
    let tracked mut owners = parts.permission.get();
    unsafe {
        allocation_partition::initialize_region(
            parts.window, 65536, 0u8, Tracked(&mut owners.window));
        allocation_partition::initialize_region(
            parts.prev, 32768, 0u16, Tracked(&mut owners.prev));
        allocation_partition::initialize_region(
            parts.head as *mut u16, state::HASH_SIZE, 0u16, Tracked(&mut owners.head));
    }
    assert(1usize << 15 == 32768usize) by (bit_vector);
    let window = unsafe { Window::from_raw_parts(
        parts.window, 15, Tracked(StoragePermission::Owned(owners.window))) };
    let prev = unsafe { hash_chain::HashChain::from_raw_parts(
        parts.prev, 32768, Tracked(StoragePermission::Owned(owners.prev))) };
    let head = unsafe { hash_head::HashHead::<{ state::HASH_SIZE }>::from_ptr(
        parts.head, Tracked(StoragePermission::Owned(owners.head))) };
    let pending = unsafe { Pending::from_raw_parts(
        parts.pending as *mut core::mem::MaybeUninit<u8>, 65536,
        Tracked(StoragePermission::Owned(owners.pending))) };
    let sym_buf = unsafe { SymBuf::from_raw_parts(
        parts.symbols, 16384, Tracked(StoragePermission::Owned(owners.symbols))) };
    let storage = state::StateStorage {
        window, prev, head, pending, sym_buf,
        allocation_start: allocation, total_allocation_size: layout.total_size,
    };
    let mut next = input_ptr;
    let mut available = input_len;
    let mut total = 0;
    let tracked mut destination = output.get();
    let (encoder, written) = lazy_input_to_raw_output(
        storage, 16384, encoder_crc, level, &mut next, &mut available, &mut total,
        Ghost(0nat), input, output_ptr, output_capacity, Ghost(0nat), Tracked(&mut destination));
    unsafe { allocation_partition::write_state(parts.state, encoder, Tracked(&mut owners.state)); }
    let encoder = vstd::raw_ptr::ptr_mut_read(parts.state, Tracked(&mut owners.state));
    let original_base = encoder.allocation_start;
    let original_size = encoder.total_allocation_size;
    let mut returned_window = Tracked(None);
    let mut returned_prev = Tracked(None);
    let mut returned_head = Tracked(None);
    let mut returned_pending = Tracked(None);
    let mut returned_symbols = Tracked(None);
    let _ = encoder.window.into_owned_raw_parts(&mut returned_window);
    let _ = encoder.prev.into_owned_raw_parts(&mut returned_prev);
    let _ = encoder.head.into_owned_raw_parts(&mut returned_head);
    let _ = encoder.bit_writer.pending.into_owned_raw_parts(&mut returned_pending);
    let _ = encoder.sym_buf.into_owned_raw_parts(&mut returned_symbols);
    let tracked window = match returned_window.get() {
        Some(permission) => permission, None => proof_from_false(),
    };
    let tracked prev = match returned_prev.get() {
        Some(permission) => permission, None => proof_from_false(),
    };
    let tracked head = match returned_head.get() {
        Some(permission) => permission, None => proof_from_false(),
    };
    let tracked pending = match returned_pending.get() {
        Some(permission) => permission, None => proof_from_false(),
    };
    let tracked symbols = match returned_symbols.get() {
        Some(permission) => permission, None => proof_from_false(),
    };
    proof {
        owners.window = window;
        owners.prev = prev;
        owners.head = head;
        owners.pending = pending;
        owners.symbols = symbols;
        owners.window.leak_contents();
        owners.prev.leak_contents();
        owners.head.leak_contents();
        owners.pending.leak_contents();
        owners.symbols.leak_contents();
    }
    let tracked arena = owners.reclaim(original_base.as_ptr(), original_size);
    ReclaimedLazyOutput {
        arena: Tracked(arena), output: Tracked(destination), written, consumed: total,
    }
}

#[cfg(target_arch = "x86")]
fn partitioned_lazy_roundtrip(
    allocation: core::ptr::NonNull<u8>, layout: &allocation_layout::DeflateAllocOffsets,
    arena: Tracked<vstd::raw_ptr::PointsToRaw>,
    input_ptr: *mut u8, input_len: u32, input: Tracked<&PointsToSlice<u8>>,
    output_ptr: *mut u8, output_capacity: u32, output: Tracked<PointsToSlice<u8>>,
    encoder_crc: crate::crc32::Crc32Fold, level: i8,
    decoded: &mut crate::writer_owned::Writer<'_>,
) -> (result: ReclaimedLazyOutput)
    requires allocation.as_ptr().addr() != 0,
        allocation.as_ptr().addr() + layout.total_size <= usize::MAX,
        arena@.is_range(allocation.as_ptr().addr() as int, layout.total_size as int),
        arena@.provenance() == allocation.as_ptr()@.provenance,
        layout.state_pos == 0,
        vstd::layout::size_of::<State<'static>>() <= layout.window_pos,
        layout.window_pos + 65536 <= layout.prev_pos,
        layout.prev_pos + 65536 <= layout.head_pos,
        layout.head_pos + 2 * state::HASH_SIZE <= layout.pending_pos,
        layout.pending_pos + 65536 <= layout.sym_buf_pos,
        layout.sym_buf_pos + 49152 + 63 <= layout.total_size <= isize::MAX,
        layout.window_pos % 64 == 0, layout.prev_pos % 64 == 0,
        layout.head_pos % 64 == 0, layout.pending_pos % 64 == 0,
        layout.sym_buf_pos % 64 == 0,
        64nat % vstd::layout::align_of::<State<'static>>() == 0,
        4 <= level <= 9, input_len <= 16379,
        4 * (input_len as int + 1) + 16 <= output_capacity,
        input_len > 0 ==> input@.matches_range(input_ptr, 0, input_len as nat)
            && input@.initialized(0, input_len as nat)
            && (input_ptr.addr() + input_len <= allocation.as_ptr().addr()
                || allocation.as_ptr().addr() + layout.total_size <= input_ptr.addr()),
        output@.matches_range(output_ptr, 0, output_capacity as nat),
        old(decoded).valid(), old(decoded).filled_spec() == 0,
        input_len <= old(decoded).capacity_spec(),
    ensures result.arena@.is_range(allocation.as_ptr().addr() as int, layout.total_size as int),
        result.arena@.provenance() == allocation.as_ptr()@.provenance,
        result.consumed == input_len,
        1 <= result.written <= output_capacity,
        result.written <= 4 * (input_len as int + 1) + 16,
        result.output@.ptr() == output@.ptr(), result.output@.len() == output@.len(),
        result.output@.initialized(0, result.written as nat),
        forall|i: int| result.written <= i < output@.len() ==>
            #[trigger] result.output@.view().contents[i] == output@.view().contents[i],
        final(decoded).valid(), final(decoded).filled_spec() == input_len,
        final(decoded).bytes() == if input_len == 0 { Seq::<u8>::empty() }
            else { input@.values(0, input_len as nat) },
        final(decoded).pointer_spec() == old(decoded).pointer_spec(),
        final(decoded).capacity_spec() == old(decoded).capacity_spec(),
        final(decoded).released() == old(decoded).released(),
        final(decoded).contents().skip(input_len as int)
            == old(decoded).contents().skip(input_len as int),
{
    let encoded = partitioned_lazy_input_to_output(
        allocation, layout, arena, input_ptr, input_len, input,
        output_ptr, output_capacity, output, encoder_crc, level);
    let ghost (body, original) = choose|body: Seq<bool>, original: Seq<u8>|
        #[trigger] crate::payload_history_specs::payload(
            crate::fixed_tree_specs::literal_lengths(), crate::fixed_tree_specs::distance_lengths(),
            body, Seq::<u8>::empty(), original)
        && original == if input_len == 0 { Seq::<u8>::empty() }
            else { input@.values(0, input_len as nat) }
        && crate::bit_specs::input_bits(encoded.output@.values(0, encoded.written as nat))
            == crate::bit_specs::octet_padded(
                crate::block_header_specs::bits(crate::block_header::BlockType::StaticTrees, true)
                    + body);
    let mut reader = crate::bitreader_owned::BitReader::empty();
    unsafe {
        reader.update_slice(output_ptr, encoded.written, Ghost(0nat),
            Tracked(Some(encoded.output.borrow())));
    }
    fixed_decoder_cases::decode_frame(&mut reader, decoded,
        Ghost(body), Ghost(original));
    encoded
}

#[cfg(target_arch = "x86")]
fn searched_deferred_token(
    state: &mut State<'_>, candidate: u16, slow: bool, use_match: bool,
    input: Ghost<Seq<u8>>, origin: Ghost<nat>, position: Ghost<nat>,
) -> (result: (usize, bool))
    requires longest_match::fast_entry(old(state), candidate),
        slow ==> longest_match::slow_entry(old(state), candidate),
        old(state).token_tally_ready(), old(state).head.valid(), old(state).prev_length == 2,
        old(state).lookahead >= 3,
        crate::encoder_match_prefix_specs::full_lz_window(input@, old(state).window.values(),
            old(state).strstart as nat, position@, old(state).lookahead as nat),
        crate::encoder_history_specs::prefix(input@, origin@, old(state).sym_buf.records(), position@),
    ensures 1 <= result.0 <= 258, result.0 <= old(state).lookahead,
        final(state).strstart as int == old(state).strstart as int + result.0,
        final(state).lookahead as int == old(state).lookahead as int - result.0,
        final(state).window == old(state).window, hash_calc::hash_storage(old(state), final(state)),
        final(state).bit_writer == old(state).bit_writer,
        final(state).sym_buf.valid(), final(state).sym_buf.storage_initialized(),
        final(state).sym_buf.pointer_spec() == old(state).sym_buf.pointer_spec(),
        final(state).sym_buf.capacity_spec() == old(state).sym_buf.capacity_spec(),
        final(state).sym_buf.owns_storage() == old(state).sym_buf.owns_storage(),
        final(state).sym_buf.released() == old(state).sym_buf.released(),
        final(state).sym_buf.filled_spec() == old(state).sym_buf.filled_spec() + 3,
        result.1 == (final(state).sym_buf.filled_spec() == final(state).sym_buf.capacity_spec() - 3),
        !result.1 ==> final(state).token_tally_ready(),
        crate::encoder_match_prefix_specs::full_lz_window(input@, final(state).window.values(),
            final(state).strstart as nat, position@ + result.0 as nat, final(state).lookahead as nat),
        crate::encoder_history_specs::prefix(input@, origin@, final(state).sym_buf.records(),
            position@ + result.0 as nat),
        !use_match ==> result.0 == 1,
{
    proof { state.window.storage_values(); }
    let found = if slow {
        longest_match::longest_match_slow(state, candidate)
    } else {
        longest_match::longest_match(state, candidate)
    };
    state.prev_length = found.0 as u16;
    state.match_start = found.1;
    state.advance_match_input(1);
    state.prev_match = state.match_start;
    if use_match && found.0 >= 3 {
        let max_insert = state.strstart + state.lookahead - 3;
        let flush = state.tally_previous_match();
        state.finish_previous_match(max_insert);
        (found.0, flush)
    } else {
        let flush = state.tally_previous_literal();
        (1, flush)
    }
}

#[cfg(target_arch = "x86")]
fn constructed_batch_candidate_search<'a>(
    storage: state::StateStorage<'a>, lit_bufsize: usize,
    crc_fold: crate::crc32::Crc32Fold, scan: usize, budget: u16,
    rolling: bool, history: u32, slow: bool,
) -> (result: (State<'a>, Option<(usize, u16)>))
    requires
        storage.pending.valid(), storage.pending.pending_spec() == 0,
        storage.pending.out_spec() == 0, storage.pending.capacity_spec() > 5,
        storage.window.valid(), storage.window.storage_initialized(),
        storage.sym_buf.valid(), storage.head.valid(), storage.prev.valid(),
        unwrapped_width(storage.prev.capacity_spec() as nat),
        storage.window.capacity_spec() == 2 * storage.prev.capacity_spec(),
        1 <= scan, scan as int + MIN_LOOKAHEAD <= storage.window.capacity_spec(),
    ensures
        result.0.window == storage.window, result.0.prev.valid(), result.0.head.valid(),
        result.0.strstart == scan, result.0.lookahead == 258,
        result.0.max_chain_length == budget,
        result.0.prev.pointer_spec() == storage.prev.pointer_spec(),
        result.0.prev.owns_storage() == storage.prev.owns_storage(),
        result.0.prev.released() == storage.prev.released(),
        result.0.head.pointer_spec() == storage.head.pointer_spec(),
        result.0.head.owns_storage() == storage.head.owns_storage(),
        result.0.head.released() == storage.head.released(),
        retained_links(result.0.prev.values(), scan as nat + 1),
        crate::hash_batch::past(result.0.head.values(), scan as int + 1),
        result.1.is_some() <==>
            result.0.prev.values()[(scan & ((storage.prev.capacity_spec() - 1) as usize)) as int] != 0
            && result.0.prev.values()[(scan & ((storage.prev.capacity_spec() - 1) as usize)) as int]
                >= longest_match::initial_limit(&result.0),
        result.1.is_some() ==>
            result.1.unwrap() == (2usize, 0u16)
                || longest_match::found_match(&result.0, result.1.unwrap().0, result.1.unwrap().1),
        result.1.is_some() && result.1.unwrap().0 >= 3 ==>
            result.0.window.values().take(scan as int)
                + crate::match_copy_specs::repeated(result.0.window.values().take(scan as int),
                    (scan - result.1.unwrap().1) as nat, result.1.unwrap().0 as nat)
                == result.0.window.values().take(scan as int + result.1.unwrap().0),
{
    let w_size = storage.prev.len();
    let mut state = constructed_raw_encoder_state(storage, w_size, lit_bufsize, crc_fold);
    state.strstart = scan;
    state.lookahead = 258;
    state.prev_length = 2;
    state.match_start = 0;
    state.good_match = 3;
    state.max_chain_length = budget;
    state.nice_match = 258;
    state.level = 6;
    state.hash_calc_variant = if rolling {
        state::HashCalcVariant::Roll
    } else {
        state::HashCalcVariant::Standard
    };
    state.ins_h = history;
    let ghost heads = state.head.values();
    let ghost links = state.prev.values();
    proof {
        state.head.storage_values();
        state.prev.storage_values();
        state.window.storage_values();
        assert forall|i: int| 0 <= i < heads.len() implies #[trigger] heads[i] == 0 by {
            assert(state.head.contents()[i] == vstd::raw_ptr::MemContents::Init(0u16));
        }
        retained_indices(w_size, scan, scan);
    }
    state.insert_string(1, scan - 1);
    proof {
        if rolling {
            retained_rolling_batch_links(state.window.values(), heads, links, history,
                (scan - 1) as nat);
        } else {
            retained_batch_links(state.window.values(), heads, links, (scan - 1) as nat);
        }
        assert(retained_links(state.prev.values(), scan as nat));
        reveal(crate::hash_batch::past);
    }
    let ghost batch_links = state.prev.values();
    let candidate = state.quick_insert_string(scan);
    proof {
        state.head.storage_values();
        state.prev.storage_values();
        assert(candidate < scan);
        let index = (scan & ((w_size - 1) as usize)) as int;
        assert(state.prev.values() =~= batch_links.update(index, candidate));
        retained_link_insert(batch_links, scan, candidate);
        assert(retained_links(state.prev.values(), scan as nat + 1));
        assert(crate::hash_batch::past(state.head.values(), scan as int + 1));
    }
    let found = if candidate != 0 && state.strstart - candidate as usize <= state.w_size - MIN_LOOKAHEAD {
        proof {
            retained_ordered_chain(state.prev.values(), scan as nat + 1, candidate,
                longest_match::initial_limit(&state),
                crate::encoder_match_prefix_specs::chain_budget(longest_match::initial_chain(&state)));
            assert(state.prev.values().take(w_size as int) =~= state.prev.values());
        }
        let matched = if slow {
            longest_match::longest_match_slow(&state, candidate)
        } else {
            longest_match::longest_match(&state, candidate)
        };
        proof {
            let window = state.window.values();
            assert(window.take(scan as int + 258) =~= window.subrange(0, scan as int + 258));
            assert(crate::encoder_match_prefix_specs::lz_window(
                window, window, scan as nat, scan as nat, 258));
        }
        Some(matched)
    } else {
        None
    };
    (state, found)
}

#[cfg(target_arch = "x86")]
fn constructed_single_candidate_search<'a>(
    storage: state::StateStorage<'a>, w_size: usize, lit_bufsize: usize,
    crc_fold: crate::crc32::Crc32Fold,
) -> (result: (State<'a>, (usize, u16)))
    requires
        storage.pending.valid(), storage.pending.pending_spec() == 0,
        storage.pending.out_spec() == 0, storage.pending.capacity_spec() > 5,
        storage.window.valid(), storage.window.storage_initialized(),
        storage.sym_buf.valid(), storage.head.valid(), storage.prev.valid(),
        512 <= w_size <= 32768, storage.window.capacity_spec() == 2 * w_size,
        w_size <= storage.prev.capacity_spec(),
    ensures
        result.0.window == storage.window, result.0.prev == storage.prev,
        longest_match::fast_entry(&result.0, 0),
        result.1 == (2usize, 0u16)
            || longest_match::found_match(&result.0, result.1.0, result.1.1),
        result.1.0 >= 3 ==>
            result.0.window.values().take(1)
                + crate::match_copy_specs::repeated(
                    result.0.window.values().take(1), 1, result.1.0 as nat)
                == result.0.window.values().take(1 + result.1.0 as int),
{
    let mut state = constructed_raw_encoder_state(storage, w_size, lit_bufsize, crc_fold);
    state.strstart = 1;
    state.lookahead = 258;
    state.prev_length = 2;
    state.match_start = 0;
    state.good_match = 3;
    state.max_chain_length = 1;
    state.nice_match = 258;
    state.level = 6;
    proof { reveal_with_fuel(crate::encoder_match_prefix_specs::ordered_chain, 1); }
    let found = longest_match::longest_match(&state, 0);
    proof {
        state.window.storage_values();
        let window = state.window.values();
        assert(window.take(259) =~= window.subrange(0, 259));
        assert(crate::encoder_match_prefix_specs::lz_window(window, window, 1, 1, 258));
    }
    (state, found)
}

#[cfg(target_arch = "x86")]
fn constructed_hash_candidate_search<'a>(
    storage: state::StateStorage<'a>, lit_bufsize: usize,
    crc_fold: crate::crc32::Crc32Fold, budget: u16,
) -> (result: (State<'a>, Option<(usize, u16)>))
    requires
        storage.pending.valid(), storage.pending.pending_spec() == 0,
        storage.pending.out_spec() == 0, storage.pending.capacity_spec() > 5,
        storage.window.valid(), storage.window.storage_initialized(),
        storage.sym_buf.valid(), storage.head.valid(), storage.prev.valid(),
        storage.window.capacity_spec() == 1024, 512 <= storage.prev.capacity_spec(),
    ensures
        result.0.window == storage.window, result.0.prev.valid(), result.0.head.valid(),
        result.0.block_initialized(), result.0.w_size == 512,
        result.0.strstart == 2, result.0.lookahead == 258,
        result.0.max_chain_length == budget,
        result.0.bit_writer.valid(), result.0.bit_writer.bits_valid == 0,
        result.0.bit_writer.pending == storage.pending,
        result.0.sym_buf.capacity_spec() == storage.sym_buf.capacity_spec(),
        result.0.prev.pointer_spec() == storage.prev.pointer_spec(),
        result.0.prev.owns_storage() == storage.prev.owns_storage(),
        result.0.prev.released() == storage.prev.released(),
        result.0.head.pointer_spec() == storage.head.pointer_spec(),
        result.0.head.owns_storage() == storage.head.owns_storage(),
        result.0.head.released() == storage.head.released(),
        hash_calc::standard_word(storage.window.values(), 1)
            == hash_calc::standard_word(storage.window.values(), 2) ==> result.1.is_some(),
        result.1.is_some() ==> longest_match::fast_entry(&result.0, 1)
            && (result.1.unwrap() == (2usize, 0u16)
                || longest_match::found_match(&result.0, result.1.unwrap().0, result.1.unwrap().1)),
        result.1.is_some() && result.1.unwrap().0 >= 3 ==>
            result.0.window.values().take(2)
                + crate::match_copy_specs::repeated(result.0.window.values().take(2),
                    (2 - result.1.unwrap().1) as nat, result.1.unwrap().0 as nat)
                == result.0.window.values().take(2 + result.1.unwrap().0 as int),
{
    let mut state = constructed_raw_encoder_state(storage, 512, lit_bufsize, crc_fold);
    state.strstart = 2;
    state.lookahead = 258;
    state.prev_length = 2;
    state.match_start = 0;
    state.good_match = 3;
    state.max_chain_length = budget;
    state.nice_match = 258;
    state.level = 6;
    proof {
        assert(state.w_size == 512);
        assert(1usize & 511usize == 1usize) by (bit_vector);
        assert(2usize & 511usize == 2usize) by (bit_vector);
        state.head.storage_values();
        assert forall|i: int| 0 <= i < 65536 implies
            #[trigger] state.head.values()[i] == 0 by {
            assert(state.head.contents()[i] == vstd::raw_ptr::MemContents::Init(0u16));
        }
    }
    let first = state.quick_insert_string(1);
    proof {
        assert(first == 0);
        state.prev.storage_values();
        assert(state.prev.values()[1] == 0);
        assert forall|i: int| 0 <= i < 65536 implies
            #[trigger] state.head.values()[i] <= 1 by {}
    }
    let candidate = state.quick_insert_string(2);
    let found = if candidate != 0 {
        proof {
            assert(candidate == 1);
            state.prev.storage_values();
            assert(state.prev.values()[1] == 0);
            reveal_with_fuel(crate::encoder_match_prefix_specs::ordered_chain, 1);
        }
        let matched = longest_match::longest_match(&state, candidate);
        proof {
            state.window.storage_values();
            let window = state.window.values();
            assert(window.take(260) =~= window.subrange(0, 260));
            assert(crate::encoder_match_prefix_specs::lz_window(window, window, 2, 2, 258));
        }
        Some(matched)
    } else {
        None
    };
    (state, found)
}

#[cfg(target_arch = "x86")]
fn constructed_hash_match_record<'a>(
    storage: state::StateStorage<'a>, lit_bufsize: usize,
    crc_fold: crate::crc32::Crc32Fold, budget: u16,
) -> (result: (State<'a>, Option<(usize, bool)>))
    requires
        storage.pending.valid(), storage.pending.pending_spec() == 0,
        storage.pending.out_spec() == 0, storage.pending.capacity_spec() > 5,
        storage.window.valid(), storage.window.storage_initialized(),
        storage.sym_buf.valid(), storage.sym_buf.capacity_spec() >= 6,
        storage.head.valid(), storage.prev.valid(),
        storage.window.capacity_spec() == 1024, 512 <= storage.prev.capacity_spec(),
    ensures
        result.0.window == storage.window,
        result.0.sym_buf.valid(), result.0.sym_buf.storage_initialized(),
        crate::encoder_symbol_specs::valid_records(result.0.sym_buf.records()),
        result.0.sym_buf.records().len() == if result.1.is_some() { 1int } else { 0int },
        result.1.is_some() ==> 3 <= result.1.unwrap().0 <= 258
            && crate::encoder_history_specs::prefix(result.0.window.values(), 2,
                result.0.sym_buf.records(), (2 + result.1.unwrap().0) as nat)
            && result.1.unwrap().1
                == (result.0.sym_buf.filled_spec() == result.0.sym_buf.capacity_spec() - 3),
        result.1.is_some() && !result.1.unwrap().1 ==> result.0.token_tally_ready(),
        result.1.is_none() ==> result.0.block_initialized(),
{
    let (mut state, found) =
        constructed_hash_candidate_search(storage, lit_bufsize, crc_fold, budget);
    if let Some((length, start)) = found {
        if length >= 3 {
            proof {
                state.window.storage_values();
                crate::encoder_history_proofs::empty(state.window.values(), 2);
            }
            let distance = state.strstart - start as usize;
            let flush = state.tally_dist(distance, length - 3);
            return (state, Some((length, flush)));
        }
    }
    (state, None)
}

#[cfg(target_arch = "x86")]
fn constructed_hash_prefix_records<'a>(
    storage: state::StateStorage<'a>, lit_bufsize: usize,
    crc_fold: crate::crc32::Crc32Fold, budget: u16,
) -> (result: (State<'a>, usize, bool))
    requires
        storage.pending.valid(), storage.pending.pending_spec() == 0,
        storage.pending.out_spec() == 0, storage.pending.capacity_spec() > 5,
        storage.window.valid(), storage.window.storage_initialized(),
        storage.sym_buf.valid(), storage.sym_buf.capacity_spec() >= 12,
        storage.head.valid(), storage.prev.valid(),
        storage.window.capacity_spec() == 1024, 512 <= storage.prev.capacity_spec(),
    ensures
        result.0.window == storage.window, 2 <= result.1 <= 260,
        result.0.bit_writer.valid(), result.0.bit_writer.bits_valid == 0,
        result.0.bit_writer.pending == storage.pending,
        result.0.sym_buf.valid(), result.0.sym_buf.storage_initialized(),
        crate::encoder_symbol_specs::valid_records(result.0.sym_buf.records()),
        result.0.sym_buf.records().len() == if result.1 > 2 { 3int } else { 2int },
        crate::encoder_history_specs::prefix(result.0.window.values(), 0,
            result.0.sym_buf.records(), result.1 as nat),
        crate::encoder_symbol_specs::literal_histogram(
            result.0.l_desc.dyn_tree@, result.0.sym_buf.records()),
        crate::encoder_symbol_specs::length_histogram(
            result.0.l_desc.dyn_tree@, result.0.sym_buf.records()),
        crate::encoder_symbol_specs::distance_histogram(
            result.0.d_desc.dyn_tree@, result.0.sym_buf.records()),
        result.2 == (result.0.sym_buf.filled_spec() == result.0.sym_buf.capacity_spec() - 3),
        !result.2 ==> result.0.token_tally_ready(),
{
    let (mut state, found) =
        constructed_hash_candidate_search(storage, lit_bufsize, crc_fold, budget);
    proof {
        state.window.storage_values();
        crate::encoder_history_proofs::empty(state.window.values(), 0);
    }
    let first = state.window.filled()[0];
    let first_flush = state.tally_lit(first);
    proof {
        assert(!first_flush);
        assert(crate::encoder_history_specs::prefix(
            state.window.values(), 0, state.sym_buf.records(), 1));
    }
    let second = state.window.filled()[1];
    let second_flush = state.tally_lit(second);
    proof {
        assert(!second_flush);
        assert(crate::encoder_history_specs::prefix(
            state.window.values(), 0, state.sym_buf.records(), 2));
    }
    if let Some((length, start)) = found {
        if length >= 3 {
            let distance = state.strstart - start as usize;
            let flush = state.tally_dist(distance, length - 3);
            return (state, 2 + length, flush);
        }
    }
    (state, 2, false)
}

#[cfg(target_arch = "x86")]
fn constructed_hash_fixed_frame<'a>(
    storage: state::StateStorage<'a>, lit_bufsize: usize,
    crc_fold: crate::crc32::Crc32Fold, budget: u16,
) -> (result: (State<'a>, usize))
    requires
        storage.pending.valid(), storage.pending.pending_spec() == 0,
        storage.pending.out_spec() == 0, storage.pending.capacity_spec() >= 16,
        storage.window.valid(), storage.window.storage_initialized(),
        storage.sym_buf.valid(), storage.sym_buf.capacity_spec() >= 12,
        storage.head.valid(), storage.prev.valid(),
        storage.window.capacity_spec() == 1024, 512 <= storage.prev.capacity_spec(),
    ensures
        result.0.window == storage.window, 2 <= result.1 <= 260,
        result.0.bit_writer.valid(), result.0.bit_writer.bits_valid == 0,
        result.0.bit_writer.bit_buffer == 0,
        result.0.bit_writer.pending.out_spec() == 0,
        result.0.bit_writer.pending.capacity_spec() == storage.pending.capacity_spec(),
        result.0.bit_writer.pending.pointer_spec() == storage.pending.pointer_spec(),
        result.0.bit_writer.pending.owns_storage() == storage.pending.owns_storage(),
        result.0.bit_writer.pending.released() == storage.pending.released(),
        1 <= result.0.bit_writer.pending.pending_spec() <= 13,
        forall|i: int| result.0.bit_writer.pending.pending_spec() <= i
            < storage.pending.capacity_spec() ==>
            #[trigger] result.0.bit_writer.pending.contents()[i] == storage.pending.contents()[i],
        exists|body: Seq<bool>|
            #[trigger] crate::payload_history_specs::payload(
                crate::fixed_tree_specs::literal_lengths(), crate::fixed_tree_specs::distance_lengths(),
                body, Seq::<u8>::empty(), result.0.window.values().take(result.1 as int))
            && crate::bit_specs::input_bits(result.0.bit_writer.pending.bytes())
                == crate::bit_specs::octet_padded(
                    crate::block_header_specs::bits(crate::block_header::BlockType::StaticTrees, true)
                        + body),
{
    hide(crate::payload_history_specs::payload);
    hide(crate::encoder_history_specs::prefix);
    hide(crate::encoder_symbol_specs::fixed_record_fields);
    hide(crate::encoder_symbol_specs::field_bits);
    let (mut state, consumed, _) =
        constructed_hash_prefix_records(storage, lit_bufsize, crc_fold, budget);
    let ghost before = state.bit_writer;
    let ghost tokens = state.sym_buf.records();
    proof {
        state.sym_buf.storage_shape();
        state.bit_writer.pending.release_frame();
        crate::encoder_symbol_proofs::fixed_record_sum_bounds(state.sym_buf.records());
        assert(state.bit_writer.pending.bytes() =~= Seq::<u8>::empty());
    }
    state.bit_writer.emit_fixed_frame(state.sym_buf.as_bytes(), true);
    let ghost (emitted, fields) = choose|emitted: Seq<u8>, fields: Seq<(u64, u8)>|
        #[trigger] crate::encoder_symbol_specs::fixed_record_fields(tokens, fields)
        && (forall|input: Seq<u8>, origin: nat, position: nat|
            #[trigger] crate::encoder_history_specs::prefix(input, origin, tokens, position) ==>
                crate::payload_history_specs::payload(
                    crate::fixed_tree_specs::literal_lengths(), crate::fixed_tree_specs::distance_lengths(),
                    crate::encoder_symbol_specs::field_bits(fields)
                        + crate::bit_specs::buffered_bits(crate::encoder_fixed_specs::literal(256).a as u64, 7),
                    input.take(origin as int), input.take(position as int)))
        && state.bit_writer.pending.bytes() == before.pending.bytes() + emitted
        && #[trigger] crate::bit_specs::input_bits(emitted)
            + crate::bit_specs::buffered_bits(state.bit_writer.bit_buffer, state.bit_writer.bits_valid)
            == crate::bit_specs::buffered_bits(before.bit_buffer, before.bits_valid)
                + crate::block_header_specs::bits(crate::block_header::BlockType::StaticTrees, true)
                + crate::encoder_symbol_specs::field_bits(fields)
                + crate::bit_specs::buffered_bits(crate::encoder_fixed_specs::literal(256).a as u64, 7);
    let ghost body = crate::encoder_symbol_specs::field_bits(fields)
        + crate::bit_specs::buffered_bits(crate::encoder_fixed_specs::literal(256).a as u64, 7);
    proof {
        assert(state.window.values().take(0) =~= Seq::<u8>::empty());
        assert(crate::payload_history_specs::payload(
            crate::fixed_tree_specs::literal_lengths(), crate::fixed_tree_specs::distance_lengths(),
            body, Seq::<u8>::empty(), state.window.values().take(consumed as int)));
        assert(state.bit_writer.stream_bits() =~=
            crate::block_header_specs::bits(crate::block_header::BlockType::StaticTrees, true) + body);
    }
    state.bit_writer.emit_align();
    proof {
        state.bit_writer.pending.release_frame();
        assert(crate::payload_history_specs::payload(
            crate::fixed_tree_specs::literal_lengths(), crate::fixed_tree_specs::distance_lengths(),
            body, Seq::<u8>::empty(), state.window.values().take(consumed as int)));
        assert(crate::bit_specs::input_bits(state.bit_writer.pending.bytes())
            == crate::bit_specs::octet_padded(
                crate::block_header_specs::bits(crate::block_header::BlockType::StaticTrees, true)
                    + body));
        assert(exists|candidate: Seq<bool>|
            #[trigger] crate::payload_history_specs::payload(
                crate::fixed_tree_specs::literal_lengths(), crate::fixed_tree_specs::distance_lengths(),
                candidate, Seq::<u8>::empty(), state.window.values().take(consumed as int))
            && crate::bit_specs::input_bits(state.bit_writer.pending.bytes())
                == crate::bit_specs::octet_padded(
                    crate::block_header_specs::bits(crate::block_header::BlockType::StaticTrees, true)
                        + candidate));
    }
    (state, consumed)
}

#[verifier::spinoff_prover]
fn constructed_bounded_finish_roundtrip(
    ptrs: EncoderBufferPointers, backing: Tracked<EncoderBufferPermissions>,
    input_ptr: *mut u8, input_len: u32, input: Tracked<&PointsToSlice<u8>>,
    wire_ptr: *mut u8, wire_capacity: u32, wire: Tracked<PointsToSlice<u8>>,
    output_ptr: *mut u8, output_capacity: usize, output: Tracked<PointsToSlice<u8>>,
    alloc: crate::allocate::Allocator<'_>,
    encoder_crc: crate::crc32::Crc32Fold, decoder_crc: crate::crc32::Crc32Fold,
) -> (result: (Tracked<EncoderBufferPermissions>,
    (Tracked<PointsToSlice<u8>>, Tracked<PointsToSlice<u8>>, usize,
        core::ffi::c_ulong, core::ffi::c_ulong, crate::ReturnCode)))
    requires
        backing@.matches(ptrs),
        backing@.window.initialized(0, 65536),
        backing@.prev.initialized(0, 32768),
        backing@.head.initialized(0, state::HASH_SIZE as nat),
        input_len <= 65535, input_len as int + 5 <= wire_capacity,
        input@.matches_range(input_ptr, 0, input_len as nat),
        input@.initialized(0, input_len as nat),
        wire@.matches_range(wire_ptr, 0, wire_capacity as nat),
        ptrs.window.addr() + 65536 <= wire_ptr.addr()
            || wire_ptr.addr() + wire_capacity <= ptrs.window.addr(),
        input_ptr.addr() + input_len <= wire_ptr.addr()
            || wire_ptr.addr() + wire_capacity <= input_ptr.addr(),
        input@.ptr().addr() + input@.len() <= ptrs.window.addr()
            || ptrs.window.addr() + 65536 <= input@.ptr().addr(),
        input_len as int + 5 <= output_capacity <= u32::MAX,
        output@.matches_range(output_ptr, 0, output_capacity as nat),
        output@.len() == output_capacity,
    ensures
        result.0@.matches(ptrs),
        result.0@.window.initialized(0, 65536),
        result.0@.prev.view().contents == backing@.prev.view().contents,
        forall|i: int| 0 <= i < state::HASH_SIZE ==>
            #[trigger] result.0@.head.view().contents[i] == vstd::raw_ptr::MemContents::Init(0u16),
        result.0@.symbols.initialized(0, 49152),
        result.1.5 == crate::ReturnCode::StreamEnd,
        result.1.2 == input_len, result.1.3 == input_len as int + 5, result.1.4 == input_len,
        result.1.0@.ptr() == wire@.ptr(), result.1.0@.len() == wire@.len(),
        result.1.0@.initialized(0, input_len as nat + 5),
        result.1.0@.view().contents.skip(input_len as int + 5)
            == wire@.view().contents.skip(input_len as int + 5),
        result.1.1@.matches_range(output_ptr, 0, output_capacity as nat),
        result.1.1@.len() == output_capacity,
        result.1.1@.initialized(0, input_len as nat),
        result.1.1@.values(0, input_len as nat) == input@.values(0, input_len as nat),
        result.1.1@.view().contents.skip(input_len as int)
            == output@.view().contents.skip(input_len as int),
{
    assert(1usize << 15 == 32768usize) by (bit_vector);
    let tracked mut memory = backing.get();
    let ghost released;
    let result;
    {
        let window = unsafe { Window::from_raw_parts(ptrs.window, 15,
            Tracked(StoragePermission::Borrowed(&mut memory.window))) };
        let prev = unsafe { hash_chain::HashChain::from_raw_parts(ptrs.prev, 32768,
            Tracked(StoragePermission::Borrowed(&mut memory.prev))) };
        let head = unsafe { hash_head::HashHead::<{ state::HASH_SIZE }>::from_ptr(
            ptrs.head as *mut [u16; state::HASH_SIZE],
            Tracked(StoragePermission::Borrowed(&mut memory.head))) };
        let pending = unsafe { Pending::from_raw_parts(
            ptrs.pending as *mut core::mem::MaybeUninit<u8>, 65536,
            Tracked(StoragePermission::Borrowed(&mut memory.pending))) };
        let sym_buf = unsafe { SymBuf::from_raw_parts(ptrs.symbols, 16384,
            Tracked(StoragePermission::Borrowed(&mut memory.symbols))) };
        let storage = state::StateStorage {
            window, prev, head, pending, sym_buf,
            allocation_start: ptrs.allocation_start, total_allocation_size: ptrs.allocation_size,
        };
        let mut encoder = State::from_allocated_storage(
            storage, 32768, 16384, 0, 0, state::Strategy::Default, encoder_crc);
        {
            let mut stream = DeflateStream {
                next_in: input_ptr, avail_in: input_len, total_in: 0,
                next_out: wire_ptr, avail_out: wire_capacity, total_out: 0,
                msg: core::ptr::null(), state: &mut encoder, alloc,
                data_type: 2, adler: 1, reserved: 0,
            };
            let code = stream.reset_keep_with_crc(&encoder_crc);
            if matches!(code, crate::ReturnCode::Ok) {
                stream.state.initialize_match_state();
            }
            result = stored_decoder_state_cases::bounded_finish_roundtrip(
                &mut stream, input, wire, output_ptr, output_capacity, output, decoder_crc);
        }
        proof {
            encoder.window.storage_values();
            encoder.head.storage_values();
            encoder.sym_buf.storage_shape();
            encoder.window.release_frame();
            encoder.prev.release_frame();
            encoder.head.release_frame();
            encoder.bit_writer.pending.release_frame();
            encoder.sym_buf.release_frame();
            released = encoder;
        }
    }
    proof {
        assert(has_resolved(released.window));
        assert(has_resolved(released.prev));
        assert(has_resolved(released.head));
        assert(has_resolved(released.bit_writer.pending));
        assert(has_resolved(released.sym_buf));
        assert(memory.window.view().contents == released.window.contents());
        assert(memory.prev.view().contents == released.prev.contents());
        assert(memory.head.view().contents == released.head.contents());
        assert(memory.pending.view().contents == released.bit_writer.pending.contents());
        assert(memory.symbols.view().contents == released.sym_buf.contents());
        assert(memory.window.ptr() == ptrs.window);
        assert(memory.window.len() == 65536);
    }
    (Tracked(memory), result)
}

struct ReclaimedEncoderRoundtrip {
    arena: Tracked<vstd::raw_ptr::PointsToRaw>,
    wire: Tracked<PointsToSlice<u8>>,
    output: Tracked<PointsToSlice<u8>>,
    written: usize,
    decoder_total_in: core::ffi::c_ulong,
    decoder_total_out: core::ffi::c_ulong,
    code: crate::ReturnCode,
}

struct ReclaimedEncoderCopy {
    arena: Tracked<vstd::raw_ptr::PointsToRaw>,
    observed: Ghost<State<'static>>,
}

#[verifier::spinoff_prover]
fn partitioned_clone_reclaim(
    source: &State<'static>,
    allocation: core::ptr::NonNull<u8>, layout: &allocation_layout::DeflateAllocOffsets,
    arena: Tracked<vstd::raw_ptr::PointsToRaw>,
) -> (result: ReclaimedEncoderCopy)
    requires
        allocation.as_ptr().addr() != 0,
        allocation.as_ptr().addr() + layout.total_size <= usize::MAX,
        arena@.is_range(allocation.as_ptr().addr() as int, layout.total_size as int),
        arena@.provenance() == allocation.as_ptr()@.provenance,
        layout.state_pos == 0,
        vstd::layout::size_of::<State<'static>>() <= layout.window_pos,
        layout.window_pos + 2 * source.w_size <= layout.prev_pos,
        layout.prev_pos + 2 * source.w_size <= layout.head_pos,
        layout.head_pos + 2 * state::HASH_SIZE <= layout.pending_pos,
        layout.pending_pos + 4 * source.lit_bufsize <= layout.sym_buf_pos,
        layout.sym_buf_pos + 3 * source.lit_bufsize + 63 <= layout.total_size <= isize::MAX,
        layout.window_pos % 64 == 0, layout.prev_pos % 64 == 0,
        layout.head_pos % 64 == 0, layout.pending_pos % 64 == 0,
        layout.sym_buf_pos % 64 == 0,
        64nat % vstd::layout::align_of::<State<'static>>() == 0,
        1 <= source.w_size <= 32768, 128 <= source.lit_bufsize <= 32768,
        source.window.valid(), source.window.storage_initialized(),
        source.window.capacity_spec() == 2 * source.w_size,
        source.prev.valid(), source.prev.capacity_spec() == source.w_size,
        source.head.valid(),
        source.bit_writer.pending.valid(),
        source.bit_writer.pending.capacity_spec() == 4 * source.lit_bufsize,
        source.sym_buf.valid(), source.sym_buf.capacity_spec() == 3 * source.lit_bufsize,
        source.window.pointer_spec().addr() + 2 * source.w_size <= allocation.as_ptr().addr()
            || allocation.as_ptr().addr() + layout.total_size <= source.window.pointer_spec().addr(),
        source.prev.pointer_spec().addr() + 2 * source.w_size <= allocation.as_ptr().addr()
            || allocation.as_ptr().addr() + layout.total_size <= source.prev.pointer_spec().addr(),
        source.head.pointer_spec().addr() + 2 * state::HASH_SIZE <= allocation.as_ptr().addr()
            || allocation.as_ptr().addr() + layout.total_size <= source.head.pointer_spec().addr(),
    ensures
        result.arena@.is_range(allocation.as_ptr().addr() as int, layout.total_size as int),
        result.arena@.provenance() == allocation.as_ptr()@.provenance,
        result.observed@.window.contents() == source.window.contents(),
        result.observed@.prev.contents() == source.prev.contents(),
        result.observed@.head.contents() == source.head.contents(),
        result.observed@.bit_writer.pending.contents() == source.bit_writer.pending.contents(),
        result.observed@.sym_buf.contents() == source.sym_buf.contents(),
        result.observed@.bit_writer.bit_buffer == source.bit_writer.bit_buffer,
        result.observed@.bit_writer.bits_valid == source.bit_writer.bits_valid,
        result.observed@.bit_writer.bits_used == source.bit_writer.bits_used,
        result.observed@.allocation_start == allocation,
        result.observed@.total_allocation_size == layout.total_size,
        result.observed@.gzhead.is_none(),
        (State {
            window: source.window, prev: source.prev, head: source.head,
            sym_buf: source.sym_buf, bit_writer: source.bit_writer,
            allocation_start: source.allocation_start,
            total_allocation_size: source.total_allocation_size,
            gzhead: source.gzhead, ..result.observed@
        }) == *source,
{
    let copy = encoder_copy_state_cases::retain_copy(source, allocation, layout, arena);
    encoder_copy_state_cases::retire_copy(copy)
}

#[verifier::spinoff_prover]
fn partitioned_bounded_finish_roundtrip(
    allocation: core::ptr::NonNull<u8>, layout: &allocation_layout::DeflateAllocOffsets,
    arena: Tracked<vstd::raw_ptr::PointsToRaw>,
    input_ptr: *mut u8, input_len: u32, input: Tracked<&PointsToSlice<u8>>,
    wire_ptr: *mut u8, wire_capacity: u32, wire: Tracked<PointsToSlice<u8>>,
    output_ptr: *mut u8, output_capacity: usize, output: Tracked<PointsToSlice<u8>>,
    alloc: crate::allocate::Allocator<'_>,
    encoder_crc: crate::crc32::Crc32Fold, decoder_crc: crate::crc32::Crc32Fold,
) -> (result: ReclaimedEncoderRoundtrip)
    requires
        allocation.as_ptr().addr() != 0,
        allocation.as_ptr().addr() + layout.total_size <= usize::MAX,
        arena@.is_range(allocation.as_ptr().addr() as int, layout.total_size as int),
        arena@.provenance() == allocation.as_ptr()@.provenance,
        layout.state_pos == 0,
        vstd::layout::size_of::<State<'static>>() <= layout.window_pos,
        layout.window_pos + 65536 <= layout.prev_pos,
        layout.prev_pos + 65536 <= layout.head_pos,
        layout.head_pos + 2 * state::HASH_SIZE <= layout.pending_pos,
        layout.pending_pos + 65536 <= layout.sym_buf_pos,
        layout.sym_buf_pos + 49152 + 63 <= layout.total_size <= isize::MAX,
        layout.window_pos % 64 == 0, layout.prev_pos % 64 == 0,
        layout.head_pos % 64 == 0, layout.pending_pos % 64 == 0,
        layout.sym_buf_pos % 64 == 0,
        64nat % vstd::layout::align_of::<State<'static>>() == 0,
        input_len <= 65535, input_len as int + 5 <= wire_capacity,
        input@.matches_range(input_ptr, 0, input_len as nat),
        input@.initialized(0, input_len as nat),
        wire@.matches_range(wire_ptr, 0, wire_capacity as nat),
        allocation.as_ptr().addr() + layout.total_size <= wire_ptr.addr()
            || wire_ptr.addr() + wire_capacity <= allocation.as_ptr().addr(),
        input_ptr.addr() + input_len <= wire_ptr.addr()
            || wire_ptr.addr() + wire_capacity <= input_ptr.addr(),
        input@.ptr().addr() + input@.len() <= allocation.as_ptr().addr()
            || allocation.as_ptr().addr() + layout.total_size <= input@.ptr().addr(),
        input_len as int + 5 <= output_capacity <= u32::MAX,
        output@.matches_range(output_ptr, 0, output_capacity as nat),
        output@.len() == output_capacity,
    ensures
        result.arena@.is_range(allocation.as_ptr().addr() as int, layout.total_size as int),
        result.arena@.provenance() == allocation.as_ptr()@.provenance,
        result.code == crate::ReturnCode::StreamEnd,
        result.written == input_len,
        result.decoder_total_in == input_len as int + 5, result.decoder_total_out == input_len,
        result.wire@.ptr() == wire@.ptr(), result.wire@.len() == wire@.len(),
        result.wire@.initialized(0, input_len as nat + 5),
        result.wire@.view().contents.skip(input_len as int + 5)
            == wire@.view().contents.skip(input_len as int + 5),
        result.output@.matches_range(output_ptr, 0, output_capacity as nat),
        result.output@.len() == output_capacity,
        result.output@.initialized(0, input_len as nat),
        result.output@.values(0, input_len as nat) == input@.values(0, input_len as nat),
        result.output@.view().contents.skip(input_len as int)
            == output@.view().contents.skip(input_len as int),
{
    let parts = unsafe {
        allocation_partition::partition::<State<'static>>(
            allocation.as_ptr(), layout, 32768, 16384, arena)
    };
    let tracked mut owners = parts.permission.get();
    unsafe {
        allocation_partition::initialize_region(
            parts.window, 65536, 0u8, Tracked(&mut owners.window));
        allocation_partition::initialize_region(
            parts.prev, 32768, 0u16, Tracked(&mut owners.prev));
        allocation_partition::initialize_region(
            parts.head as *mut u16, state::HASH_SIZE, 0u16, Tracked(&mut owners.head));
    }
    assert(1usize << 15 == 32768usize) by (bit_vector);
    let window = unsafe { Window::from_raw_parts(
        parts.window, 15, Tracked(StoragePermission::Owned(owners.window))) };
    let prev = unsafe { hash_chain::HashChain::from_raw_parts(
        parts.prev, 32768, Tracked(StoragePermission::Owned(owners.prev))) };
    let head = unsafe { hash_head::HashHead::<{ state::HASH_SIZE }>::from_ptr(
        parts.head, Tracked(StoragePermission::Owned(owners.head))) };
    let pending = unsafe { Pending::from_raw_parts(
        parts.pending as *mut core::mem::MaybeUninit<u8>, 65536,
        Tracked(StoragePermission::Owned(owners.pending))) };
    let sym_buf = unsafe { SymBuf::from_raw_parts(
        parts.symbols, 16384, Tracked(StoragePermission::Owned(owners.symbols))) };
    let storage = state::StateStorage {
        window, prev, head, pending, sym_buf,
        allocation_start: allocation, total_allocation_size: layout.total_size,
    };
    let encoder: State<'static> = State::from_allocated_storage(
        storage, 32768, 16384, 0, 0, state::Strategy::Default, encoder_crc);
    unsafe { allocation_partition::write_state(parts.state, encoder, Tracked(&mut owners.state)); }
    let result;
    {
        let encoder = vstd::raw_ptr::ptr_mut_ref(parts.state, Tracked(&mut owners.state));
        let mut stream = DeflateStreamView {
            next_in: input_ptr, avail_in: input_len, total_in: 0,
            next_out: wire_ptr, avail_out: wire_capacity, total_out: 0,
            msg: core::ptr::null(), state: encoder, alloc,
            data_type: 2, adler: 1, reserved: 0,
        };
        let code = stream.reset_keep_with_crc(&encoder_crc);
        if matches!(code, crate::ReturnCode::Ok) {
            stream.state.initialize_match_state();
        }
        result = stored_decoder_state_cases::bounded_finish_roundtrip(
            &mut stream, input, wire, output_ptr, output_capacity, output, decoder_crc);
    }
    let encoder = vstd::raw_ptr::ptr_mut_read(parts.state, Tracked(&mut owners.state));
    let original_base = encoder.allocation_start;
    let original_size = encoder.total_allocation_size;
    let mut returned_window = Tracked(None);
    let mut returned_prev = Tracked(None);
    let mut returned_head = Tracked(None);
    let mut returned_pending = Tracked(None);
    let mut returned_symbols = Tracked(None);
    let _ = encoder.window.into_owned_raw_parts(&mut returned_window);
    let _ = encoder.prev.into_owned_raw_parts(&mut returned_prev);
    let _ = encoder.head.into_owned_raw_parts(&mut returned_head);
    let _ = encoder.bit_writer.pending.into_owned_raw_parts(&mut returned_pending);
    let _ = encoder.sym_buf.into_owned_raw_parts(&mut returned_symbols);
    let tracked window = match returned_window.get() {
        Some(permission) => permission, None => proof_from_false(),
    };
    let tracked prev = match returned_prev.get() {
        Some(permission) => permission, None => proof_from_false(),
    };
    let tracked head = match returned_head.get() {
        Some(permission) => permission, None => proof_from_false(),
    };
    let tracked pending = match returned_pending.get() {
        Some(permission) => permission, None => proof_from_false(),
    };
    let tracked symbols = match returned_symbols.get() {
        Some(permission) => permission, None => proof_from_false(),
    };
    proof {
        owners.window = window;
        owners.prev = prev;
        owners.head = head;
        owners.pending = pending;
        owners.symbols = symbols;
        owners.window.leak_contents();
        owners.prev.leak_contents();
        owners.head.leak_contents();
        owners.pending.leak_contents();
        owners.symbols.leak_contents();
    }
    let tracked arena = owners.reclaim(original_base.as_ptr(), original_size);
    ReclaimedEncoderRoundtrip {
        arena: Tracked(arena), wire: result.0, output: result.1, written: result.2,
        decoder_total_in: result.3, decoder_total_out: result.4, code: result.5,
    }
}

}

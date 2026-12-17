#![forbid(unsafe_code)]

use super::flush_block;
use crate::{
    deflate::{fill_window, BlockState, DeflateStream, MIN_LOOKAHEAD},
    DeflateFlush,
};

pub fn deflate_rle(stream: &mut DeflateStream, flush: DeflateFlush) -> BlockState {
    let mut match_len = 0;
    let mut bflush;

    loop {
        // Make sure that we always have enough lookahead, except
        // at the end of the input file. We need STD_MAX_MATCH bytes
        // for the next match, plus WANT_MIN_MATCH bytes to insert the
        // string following the next match.
        if stream.state.lookahead < MIN_LOOKAHEAD {
            fill_window(stream);
            if stream.state.lookahead < MIN_LOOKAHEAD && flush == DeflateFlush::NoFlush {
                return BlockState::NeedMore;
            }
            if stream.state.lookahead == 0 {
                break; /* flush the current block */
            }
        }

        let state = &mut stream.state;
        bflush = state.sym_buf.rle_batch(
            state.window.filled(),
            state.window_size,
            state.w_size,
            &mut state.l_desc.dyn_tree,
            &mut state.d_desc.dyn_tree,
            &mut state.matches,
            &mut state.lookahead,
            &mut state.strstart,
            &mut match_len,
        );

        if bflush {
            flush_block!(stream, false);
        }
    }

    stream.state.insert = 0;

    if flush == DeflateFlush::Finish {
        flush_block!(stream, true);
        return BlockState::FinishDone;
    }

    if !stream.state.sym_buf.is_empty() {
        flush_block!(stream, false);
    }

    BlockState::BlockDone
}

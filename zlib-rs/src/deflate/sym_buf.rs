// taken from https://docs.rs/tokio/latest/src/tokio/io/read_buf.rs.html#23-27
// based on https://rust-lang.github.io/rfcs/2930-read-buf.html

mod owned;
pub(crate) use owned::SymBuf;

impl<'a> SymBuf<'a> {
    #[cfg(test)]
    #[inline]
    pub fn iter(&self) -> impl Iterator<Item = (u16, u8)> + '_ {
        super::symbol_buffer::iter(self.as_bytes())
    }

    #[cfg(test)]
    #[inline]
    pub fn should_flush_block(&self) -> bool {
        self.filled == self.buf.len() - 3
    }

    #[cfg(test)]
    #[inline(always)]
    pub fn push_lit(&mut self, byte: u8) {
        super::symbol_buffer::literal(self.buf.as_mut_slice(), &mut self.filled, byte);
    }

    #[cfg(test)]
    #[inline(always)]
    pub fn huff_step(
        &mut self,
        window: &[u8],
        tree: &mut [super::Value],
        lookahead: &mut usize,
        start: &mut usize,
    ) -> bool {
        super::huff_token::step(
            window,
            self.buf.as_mut_slice(),
            &mut self.filled,
            tree,
            lookahead,
            start,
        )
    }

    #[cfg(test)]
    #[inline(always)]
    pub fn finish_match(
        &self,
        literal: &mut [super::Value],
        distance: &mut [super::Value],
        len: usize,
        dist: usize,
    ) -> bool {
        super::symbol_tally::finish_match(literal, distance, self.filled, self.buf.len(), len, dist)
    }

    #[cfg(test)]
    #[inline(always)]
    #[allow(clippy::too_many_arguments)]
    pub fn rle_step(
        &mut self,
        window: &[u8],
        window_size: usize,
        history_size: usize,
        literal: &mut [super::Value],
        distance: &mut [super::Value],
        matches: &mut u8,
        lookahead: &mut usize,
        start: &mut usize,
        prior: &mut usize,
    ) -> bool {
        super::rle_token::step(
            window,
            window_size,
            history_size,
            self.buf.as_mut_slice(),
            &mut self.filled,
            literal,
            distance,
            matches,
            lookahead,
            start,
            prior,
        )
    }

    #[cfg(test)]
    #[inline(always)]
    pub fn push_dist(&mut self, dist: u16, len: u8) {
        super::symbol_buffer::matched(self.buf.as_mut_slice(), &mut self.filled, dist, len);
    }
}

#[cfg(test)]
mod tests {
    use super::SymBuf;
    use crate::deflate::Value;
    use core::mem::MaybeUninit;
    use std::{boxed::Box, vec};

    fn allocated(lit_bufsize: usize) -> SymBuf<'static> {
        let storage = vec![MaybeUninit::<u8>::uninit(); lit_bufsize * 3].into_boxed_slice();
        let ptr = Box::into_raw(storage).cast::<u8>();
        unsafe { SymBuf::from_raw_parts(ptr, lit_bufsize) }
    }

    fn reclaim(buffer: SymBuf<'static>) {
        let (ptr, capacity) = buffer.into_owned_raw_parts();
        unsafe {
            drop(Box::from_raw(core::ptr::slice_from_raw_parts_mut(
                ptr.cast::<MaybeUninit<u8>>(),
                capacity,
            )));
        }
    }

    #[test]
    fn owned_symbols_survive_return_tally_clone_and_recovery() {
        for lit_bufsize in [1, 2, 3, 256, 32768] {
            let mut buffer = allocated(lit_bufsize);
            let mut literal = [Value::new(u16::MAX, 91); 286];
            let mut distance = [Value::new(u16::MAX, 92); 30];
            let mut codes = [Value::new(u16::MAX, 93); 19];
            let (mut optimal, mut fixed) = (usize::MAX, usize::MAX);
            buffer.initialize_block(
                &mut literal,
                &mut distance,
                &mut codes,
                &mut optimal,
                &mut fixed,
            );
            assert_eq!((optimal, fixed), (0, 0));
            for i in 0..lit_bufsize - 1 {
                let byte = (i.wrapping_mul(37)) as u8;
                let flush = buffer.tally_lit(&mut literal, byte);
                assert_eq!(flush, i + 2 == lit_bufsize);
            }
            let storage = vec![MaybeUninit::<u8>::uninit(); lit_bufsize * 3].into_boxed_slice();
            let ptr = Box::into_raw(storage).cast::<u8>();
            let mut copy = unsafe { buffer.clone_to(ptr) };
            reclaim(buffer);
            let bytes = copy.as_bytes();
            assert_eq!(bytes.len(), (lit_bufsize - 1) * 3);
            for (i, record) in bytes.chunks_exact(3).enumerate() {
                assert_eq!(record, [0, 0, (i.wrapping_mul(37)) as u8]);
            }
            assert!(copy.buf.as_slice()[bytes.len()..]
                .iter()
                .all(|&byte| byte == 0));
            assert_eq!(
                literal
                    .iter()
                    .map(|value| usize::from(value.a))
                    .sum::<usize>(),
                lit_bufsize
            );
            copy.clear();
            assert!(copy.is_empty());
            assert!(copy.buf.as_slice().iter().all(|&byte| byte == 0));
            reclaim(copy);
        }
    }
}

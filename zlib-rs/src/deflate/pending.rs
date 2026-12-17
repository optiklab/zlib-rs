mod owned;
pub use owned::Pending;

#[cfg(test)]
#[path = "pending_tests.rs"]
mod tests;

impl<'a> Pending<'a> {
    #[cfg(test)]
    pub(super) fn emit_stored_block(
        &mut self,
        bytes: &[u8],
        #[cfg(feature = "ZLIB_DEBUG")] compressed: &mut usize,
        #[cfg(feature = "ZLIB_DEBUG")] sent: &mut usize,
    ) {
        super::stored_block::emit(
            self.buf.as_mut_slice(),
            self.out,
            &mut self.pending,
            bytes,
            #[cfg(feature = "ZLIB_DEBUG")]
            compressed,
            #[cfg(feature = "ZLIB_DEBUG")]
            sent,
        );
    }

    #[cfg(test)]
    pub(super) fn emit_header_token(
        &mut self,
        word: &mut u64,
        count: &mut u8,
        tree: &[super::Value],
        symbol: usize,
        extra: u16,
        #[cfg(feature = "ZLIB_DEBUG")] bits_sent: &mut usize,
    ) {
        super::header_token::emit(
            self.buf.as_mut_slice(),
            self.out,
            &mut self.pending,
            word,
            count,
            tree,
            symbol,
            extra,
            #[cfg(feature = "ZLIB_DEBUG")]
            bits_sent,
        );
    }

    #[cfg(test)]
    pub(super) fn emit_header_run(
        &mut self,
        word: &mut u64,
        count: &mut u8,
        tree: &[super::Value],
        run: super::tree_run::Run,
        #[cfg(feature = "ZLIB_DEBUG")] bits_sent: &mut usize,
    ) {
        super::header_run::emit(
            self.buf.as_mut_slice(),
            self.out,
            &mut self.pending,
            word,
            count,
            tree,
            run,
            #[cfg(feature = "ZLIB_DEBUG")]
            bits_sent,
        );
    }

    #[cfg(test)]
    pub(super) fn emit_header_tree(
        &mut self,
        word: &mut u64,
        count: &mut u8,
        tree: &[super::Value],
        codes: &[super::Value],
        max_code: usize,
        #[cfg(feature = "ZLIB_DEBUG")] bits_sent: &mut usize,
    ) {
        super::header_tree::emit(
            self.buf.as_mut_slice(),
            self.out,
            &mut self.pending,
            word,
            count,
            tree,
            codes,
            max_code,
            #[cfg(feature = "ZLIB_DEBUG")]
            bits_sent,
        );
    }

    #[allow(clippy::too_many_arguments)]
    #[cfg(test)]
    pub(super) fn emit_header_prefix(
        &mut self,
        word: &mut u64,
        count: &mut u8,
        tree: &[super::Value],
        lcodes: usize,
        dcodes: usize,
        blcodes: usize,
        #[cfg(feature = "ZLIB_DEBUG")] bits_sent: &mut usize,
    ) {
        super::header_prefix::emit(
            self.buf.as_mut_slice(),
            self.out,
            &mut self.pending,
            word,
            count,
            tree,
            lcodes,
            dcodes,
            blcodes,
            #[cfg(feature = "ZLIB_DEBUG")]
            bits_sent,
        );
    }

    #[allow(clippy::too_many_arguments)]
    #[cfg(test)]
    pub(super) fn emit_header(
        &mut self,
        word: &mut u64,
        count: &mut u8,
        literal: &[super::Value],
        distance: &[super::Value],
        codes: &[super::Value],
        lcodes: usize,
        dcodes: usize,
        blcodes: usize,
        #[cfg(feature = "ZLIB_DEBUG")] bits_sent: &mut usize,
    ) {
        super::header_stream::emit(
            self.buf.as_mut_slice(),
            self.out,
            &mut self.pending,
            word,
            count,
            literal,
            distance,
            codes,
            lcodes,
            dcodes,
            blcodes,
            #[cfg(feature = "ZLIB_DEBUG")]
            bits_sent,
        );
    }

    #[cfg(test)]
    pub(super) fn emit_fixed_records(
        &mut self,
        word: &mut u64,
        count: &mut u8,
        bytes: &[u8],
        #[cfg(feature = "ZLIB_DEBUG")] bits_sent: &mut usize,
    ) {
        super::fixed_block::emit(
            self.buf.as_mut_slice(),
            self.out,
            &mut self.pending,
            word,
            count,
            bytes,
            #[cfg(feature = "ZLIB_DEBUG")]
            bits_sent,
        );
    }

    #[cfg(test)]
    pub(super) fn emit_dynamic_records(
        &mut self,
        word: &mut u64,
        count: &mut u8,
        bytes: &[u8],
        ltree: &[super::Value],
        dtree: &[super::Value],
        #[cfg(feature = "ZLIB_DEBUG")] bits_sent: &mut usize,
    ) {
        super::dynamic_block::emit(
            self.buf.as_mut_slice(),
            self.out,
            &mut self.pending,
            word,
            count,
            bytes,
            ltree,
            dtree,
            #[cfg(feature = "ZLIB_DEBUG")]
            bits_sent,
        );
    }

    #[allow(clippy::too_many_arguments)]
    #[cfg(test)]
    pub(super) fn emit_dynamic_stream(
        &mut self,
        word: &mut u64,
        count: &mut u8,
        bytes: &[u8],
        literal: &[super::Value],
        distance: &[super::Value],
        codes: &[super::Value],
        lcodes: usize,
        dcodes: usize,
        blcodes: usize,
        #[cfg(feature = "ZLIB_DEBUG")] bits_sent: &mut usize,
    ) {
        super::dynamic_stream::emit(
            self.buf.as_mut_slice(),
            self.out,
            &mut self.pending,
            word,
            count,
            bytes,
            literal,
            distance,
            codes,
            lcodes,
            dcodes,
            blcodes,
            #[cfg(feature = "ZLIB_DEBUG")]
            bits_sent,
        );
    }
}

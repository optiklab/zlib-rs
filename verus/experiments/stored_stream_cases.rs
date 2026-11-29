include!("stored_history_cases.rs");

#[path = "../../zlib-rs/src/deflate/stream.rs"]
mod stream;
use stream::DeflateStream;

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

#[path = "stored_decoder_state_cases.rs"]
mod stored_decoder_state_cases;

verus! {

// Callback values are framed, not called or assumed to allocate resources.
#[verifier::external_type_specification]
#[verifier::external_body]
pub struct ExAllocator<'a>(crate::allocate::Allocator<'a>);

}

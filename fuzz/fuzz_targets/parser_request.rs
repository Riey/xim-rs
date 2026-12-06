//! Invariant: every `Request` that parses writes back to exactly `size()` bytes and
//! reads back equal. Guards the generated parser, xim-parser/src/parser.rs
//! (`Request` read/write/size, from xim-gen); the server and client both build and
//! decode every packet through it.
#![no_main]

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    xim_fuzz::check_roundtrip::<xim_parser::Request>(data);
});

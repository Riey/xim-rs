//! Invariants of `compound_text_to_utf8` (xim-ctext/src/lib.rs:316-333): it never
//! panics on any input, and an input without an ESC byte decodes as plain ISO 8859-1
//! (GL = ASCII, GR = the right half of ISO 8859-1, controls pass through), never as
//! an error.
#![no_main]

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let result = xim_ctext::compound_text_to_utf8(data);

    if !data.contains(&0x1b) {
        let latin1 = data.iter().map(|&b| char::from(b)).collect::<String>();
        match result {
            Ok(text) => assert_eq!(text, latin1, "input {data:02x?}"),
            Err(e) => panic!("ESC-free input {data:02x?} failed with {e:?}"),
        }
    }
});

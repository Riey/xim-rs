//! Invariant: what `utf8_to_compound_text` / `CText` encode, `compound_text_to_utf8`
//! decodes back to the same text, after any ESC-free ISO 8859-1 prefix (the decoder's
//! default state). Also `CText::len()` and `CText::write()` agree with
//! `utf8_to_compound_text`. Guards xim-ctext/src/lib.rs (encoder and decoder).
//!
//! ESC (0x1B) is removed from the inputs: it cannot occur inside a ctext UTF-8
//! segment, because the decoder splits on every ESC and the segment would end there.
#![no_main]

use arbitrary::Arbitrary;
use libfuzzer_sys::fuzz_target;
use xim_ctext::{compound_text_to_utf8, utf8_to_compound_text, CText};

#[derive(Arbitrary, Debug)]
struct Input {
    prefix: Vec<u8>,
    parts: Vec<String>,
}

fuzz_target!(|input: Input| {
    let prefix: Vec<u8> = input.prefix.iter().copied().filter(|&b| b != 0x1b).collect();
    let parts: Vec<String> = input.parts.iter().map(|p| p.replace('\x1b', "")).collect();

    let mut encoded = prefix.clone();
    let mut expected: String = prefix.iter().map(|&b| char::from(b)).collect();
    for part in &parts {
        let ctext = utf8_to_compound_text(part);

        assert_eq!(CText::new(part).len(), ctext.len(), "len of {part:?}");
        let mut written = Vec::new();
        let n = CText::new(part)
            .write(&mut written)
            .expect("writing to a Vec cannot fail");
        assert_eq!(written, ctext, "CText::write of {part:?}");
        assert_eq!(n, written.len(), "CText::write count for {part:?}");

        encoded.extend_from_slice(&ctext);
        expected.push_str(part);
    }

    match compound_text_to_utf8(&encoded) {
        Ok(text) => assert_eq!(text, expected, "input {input:?} encoded as {encoded:02x?}"),
        Err(e) => panic!("input {input:?} encoded as {encoded:02x?} failed with {e:?}"),
    }
});

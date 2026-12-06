//! Invariant: every value type the protocol nests inside requests (and the server
//! decodes out of attribute payloads, src/server/connection.rs:100-130) writes back
//! to exactly `size()` bytes and reads back equal. The first input byte (mod 14)
//! picks the type, the rest is its input. Guards xim-parser/src/parser.rs.
//!
//! All 14 types implement `XimRead + XimWrite + PartialEq + Debug`; none was dropped.
#![no_main]

use libfuzzer_sys::fuzz_target;
use xim_fuzz::check_roundtrip;
use xim_parser::*;

fuzz_target!(|data: &[u8]| {
    let Some((&selector, rest)) = data.split_first() else {
        return;
    };
    match selector % 14 {
        0 => check_roundtrip::<InputStyle>(rest),
        1 => check_roundtrip::<u32>(rest),
        2 => check_roundtrip::<Attribute>(rest),
        3 => check_roundtrip::<Point>(rest),
        4 => check_roundtrip::<Rectangle>(rest),
        5 => check_roundtrip::<InputStyleList>(rest),
        6 => check_roundtrip::<FontSet>(rest),
        7 => check_roundtrip::<Attr>(rest),
        8 => check_roundtrip::<Extension>(rest),
        9 => check_roundtrip::<HotKeyTriggers>(rest),
        10 => check_roundtrip::<StatusTextContent>(rest),
        11 => check_roundtrip::<TriggerKey>(rest),
        12 => check_roundtrip::<XEvent>(rest),
        13 => check_roundtrip::<CommitData>(rest),
        _ => unreachable!(),
    }
});

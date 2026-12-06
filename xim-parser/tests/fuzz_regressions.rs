//! Regressions for inputs that `cargo fuzz` (fuzz/) found. Malformed input must give
//! an `Err`, and every value must write exactly `size()` bytes.

use xim_parser::{
    Extension, HotKeyState, HotKeyTriggers, Request, StatusTextContent, TriggerKey, XimWrite, read,
    write_to_vec,
};

/// A list length larger than the rest of the input underflowed `reader.cursor() - len`
/// and panicked. One case per list shape: 2-byte length (`@list`), 2-byte length
/// with 2 unused bytes (`@list22`), 4-byte length (`@list04`) and a list in a struct.
#[test]
fn list_length_past_input_end_is_err() {
    // OpenReply: input-method-ID, then im_attrs claiming 0xffff bytes
    assert!(read::<Request>(&[31, 0, 0, 0, 0, 0, 0xff, 0xff]).is_err());
    // SetIcValues: input-method-ID, input-context-ID, ic_attributes claiming 0xffff bytes
    assert!(read::<Request>(&[54, 0, 0, 0, 0, 0, 0, 0, 0xff, 0xff, 0, 0]).is_err());
    // RegisterTriggerKeys: input-method-ID, 2 unused, on_keys claiming 0xffffffff bytes
    assert!(read::<Request>(&[34, 0, 0, 0, 0, 0, 0, 0, 0xff, 0xff, 0xff, 0xff]).is_err());
    // StatusTextContent: status, empty status_string and its pad, feedbacks claiming
    // 0xffff bytes
    assert!(read::<StatusTextContent>(&[0, 0, 0, 0, 0, 0, 0, 0, 0xff, 0xff, 0, 0]).is_err());
}

/// `QueryExtension` padded its extension list as if the list started 4-aligned, but
/// it starts 2 bytes in (after input-method-ID) and read/write pad to the offset:
/// spec `XIM_QUERY_EXTENSION` is `2 + 2 + n` bytes then `Pad(n)`. size() was 2 bytes
/// short when `n % 4` is 1 or 2 (write then ran past the buffer that `write_to_vec`
/// sized from it) and 2 bytes long when it is 0 or 3.
#[test]
fn query_extension_size_pads_list_to_offset() {
    for name in ["a", "ab", "abc", "abcd"] {
        let req = Request::QueryExtension {
            input_method_id: 1,
            extensions: vec![name.into()],
        };
        let n = 1 + name.len(); // one string1: length byte and name
        let pad = [0u8; 3];
        let body = [
            &1u16.to_ne_bytes()[..],
            &(n as u16).to_ne_bytes(),
            &[name.len() as u8],
            name.as_bytes(),
            &pad[..(4 - n % 4) % 4],
        ]
        .concat();
        let expected = [
            &[40, 0][..],
            &((body.len() / 4) as u16).to_ne_bytes(),
            &body,
        ]
        .concat();
        assert_eq!(req.size(), expected.len(), "{name:?}");
        assert_eq!(write_to_vec(&req), expected, "{name:?}");
        assert_eq!(read::<Request>(&expected).unwrap(), req, "{name:?}");
    }
}

/// Spec XIM_ENCODING_NEGOTIATION, byte for byte: the LISTofSTR starts 4 bytes into
/// the body and is followed by `Pad(n)`; each ENCODINGINFO is `2 + n` bytes then
/// `Pad(2 + n)`, padded from its own start, which is 4-aligned because the list
/// starts aligned and every element before it ends aligned. One case per `n % 4`
/// on both sides. `@padadd2` was on the LISTofSTR, never on ENCODINGINFO.
#[test]
fn encoding_negotiation_matches_spec_layout() {
    let pad = [0u8; 3];
    let pad_to_4 = |len: usize| &pad[..(4 - len % 4) % 4];
    for name in ["a", "ab", "abc", "abcd"] {
        for info in ["", "x", "xy", "xyz"] {
            let infos = [info, "COMPOUND_TEXT"];
            let req = Request::EncodingNegotiation {
                input_method_id: 1,
                encodings: vec![name.into()],
                encoding_infos: infos.iter().map(|&s| s.into()).collect(),
            };
            let n = 1 + name.len(); // one STR: length byte and name
            let info_bytes = infos
                .iter()
                .flat_map(|s| {
                    [
                        &(s.len() as u16).to_ne_bytes()[..],
                        s.as_bytes(),
                        pad_to_4(2 + s.len()),
                    ]
                    .concat()
                })
                .collect::<Vec<u8>>();
            let body = [
                &1u16.to_ne_bytes()[..],
                &(n as u16).to_ne_bytes(),
                &[name.len() as u8],
                name.as_bytes(),
                pad_to_4(n),
                &(info_bytes.len() as u16).to_ne_bytes(),
                &[0, 0],
                &info_bytes,
            ]
            .concat();
            let expected = [
                &[38, 0][..],
                &((body.len() / 4) as u16).to_ne_bytes(),
                &body,
            ]
            .concat();
            assert_eq!(req.size(), expected.len(), "{name:?} {info:?}");
            assert_eq!(write_to_vec(&req), expected, "{name:?} {info:?}");
            assert_eq!(
                read::<Request>(&expected).unwrap(),
                req,
                "{name:?} {info:?}"
            );
        }
    }
}

/// `Extension` padded its name as if the name started 4-aligned, but it starts 2
/// bytes in: spec `EXT` is `1 + 1 + 2 + n` bytes then `Pad(n)`. size() was 6 for a
/// 2-byte name that writes 8, and `QueryExtensionReply` summed it into both its
/// size() and the list length it writes.
#[test]
fn extension_size_pads_name_to_offset() {
    let ext = Extension {
        major_opcode: 128,
        minor_opcode: 0,
        name: "ab".into(),
    };
    let ext_bytes = [&[128, 0][..], &2u16.to_ne_bytes(), b"ab", &[0, 0]].concat();
    assert_eq!(ext.size(), 8);
    assert_eq!(write_to_vec(&ext), ext_bytes);
    assert_eq!(read::<Extension>(&ext_bytes).unwrap(), ext);

    let empty = Extension {
        major_opcode: 128,
        minor_opcode: 0,
        name: String::new(),
    };
    assert_eq!(empty.size(), 4);
    assert_eq!(
        write_to_vec(&empty),
        [&[128, 0][..], &0u16.to_ne_bytes()].concat()
    );

    let reply = Request::QueryExtensionReply {
        input_method_id: 1,
        extensions: vec![ext.clone()],
    };
    let expected = [
        &[41, 0][..],
        &3u16.to_ne_bytes(), // body length in 4-byte units
        &1u16.to_ne_bytes(),
        &8u16.to_ne_bytes(), // byte length of the extension list
        &ext_bytes,
    ]
    .concat();
    assert_eq!(reply.size(), 16);
    assert_eq!(write_to_vec(&reply), expected);
    assert_eq!(read::<Request>(&expected).unwrap(), reply);
}

fn trigger_key(keysym: u32) -> TriggerKey {
    TriggerKey {
        keysym,
        modifier: 4,
        modifier_mask: 4,
    }
}

/// Spec `XIMHotKeyTriggers`: `n` as CARD32, `n` XIMTRIGGERKEY (12 bytes each), then
/// `n` XIMHOTKEYSTATE (4 bytes each), the i-th state for the i-th key.
fn hot_key_triggers_bytes(triggers: &[(TriggerKey, HotKeyState)]) -> Vec<u8> {
    let mut out = (triggers.len() as u32).to_ne_bytes().to_vec();
    for (key, _) in triggers {
        for word in [key.keysym, key.modifier, key.modifier_mask] {
            out.extend(word.to_ne_bytes());
        }
    }
    for (_, state) in triggers {
        out.extend((*state as u32).to_ne_bytes());
    }
    out
}

/// `HotKeyTriggers::read` stored every state into `out[n]`, one past the end, so any
/// input with at least one trigger panicked.
#[test]
fn hot_key_triggers_read_pairs_states_with_keys() {
    let triggers = vec![
        (trigger_key(0x20), HotKeyState::On),
        (trigger_key(0xff21), HotKeyState::Off),
    ];
    assert_eq!(
        read::<HotKeyTriggers>(&hot_key_triggers_bytes(&triggers)).unwrap(),
        HotKeyTriggers { triggers }
    );
}

/// `HotKeyTriggers::size` counted 8 bytes per trigger, but write emits 16 (a 12-byte
/// key and a 4-byte state), so write ran past a buffer sized from size().
#[test]
fn hot_key_triggers_size_counts_key_and_state() {
    let value = HotKeyTriggers {
        triggers: vec![
            (trigger_key(0x20), HotKeyState::On),
            (trigger_key(0xff21), HotKeyState::Off),
        ],
    };
    let expected = hot_key_triggers_bytes(&value.triggers);
    assert_eq!(expected.len(), 4 + 2 * 16);
    assert_eq!(value.size(), expected.len());
    assert_eq!(write_to_vec(&value), expected);
}

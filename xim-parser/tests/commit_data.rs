//! XIM_COMMIT's flag: #0001 synchronous, #0002 XLookupChars, #0004 XLookupKeySym
//! (xim.xml). A synchronous commit must read as synchronous, so the client
//! answers it with XIM_SYNC_REPLY.

use xim_parser::{CommitData, read, write_to_vec};

#[test]
fn synchronous_flag_is_read_back() {
    for syncronous in [false, true] {
        for data in [
            CommitData::Chars {
                commited: b"ab".to_vec(),
                syncronous,
            },
            CommitData::Keysym {
                keysym: 0x61,
                syncronous,
            },
            CommitData::Both {
                keysym: 0x61,
                commited: b"ab".to_vec(),
                syncronous,
            },
        ] {
            let bytes = write_to_vec(&data);
            assert_eq!(read::<CommitData>(&bytes).unwrap(), data);
        }
    }
}

#[test]
fn synchronous_chars_and_keysym_from_the_wire() {
    // flag 3 = synchronous | XLookupChars: byte length 1, "a", pad
    let chars = read::<CommitData>(&[3, 0, 1, 0, b'a', 0, 0, 0]).unwrap();
    assert!(matches!(
        chars,
        CommitData::Chars {
            syncronous: true,
            ..
        }
    ));
    // flag 5 = synchronous | XLookupKeySym: 2 unused, keysym
    let keysym = read::<CommitData>(&[5, 0, 0, 0, 0x61, 0, 0, 0]).unwrap();
    assert!(matches!(
        keysym,
        CommitData::Keysym {
            syncronous: true,
            ..
        }
    ));
}

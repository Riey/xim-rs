//! Regressions for inputs that `cargo fuzz` (fuzz/) found. Malformed input must give
//! an `Err`, and every value must write exactly `size()` bytes.

use xim_parser::{Request, StatusTextContent, read};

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

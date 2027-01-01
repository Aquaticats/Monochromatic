//! What:
//! Reading and writing the messages of an agent.
//! Why:
//! Any program of the person can send anything here.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('messages of an agent', () => {});
//! ```

/// What:
/// The functions under test.
/// Why:
/// The messages are put together by hand.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readRequest, signed, theList } from './messages_of_an_agent.ts';
/// ```
use super::{
    Request,
    read_request,
    signed,
    the_list,
};

/// A request to sign is taken apart.
#[test]
fn a_request_to_sign_is_read() {
    let message = [
        &[13, 0, 0, 0, 2][..],
        b"ab",
        &[0, 0, 0, 3],
        b"xyz",
        &[0, 0, 0, 4],
    ]
    .concat();
    assert_eq!(
        read_request(&message),
        Request::Sign {
            key: b"ab".to_vec(),
            data: b"xyz".to_vec(),
            flags: 4
        }
    );
    assert_eq!(read_request(&[11]), Request::List);
}

/// A message that breaks off,
/// lies about a length or asks for something else does no harm.
#[test]
fn broken_messages_do_no_harm() {
    let whole = [
        &[13, 0, 0, 0, 2][..],
        b"ab",
        &[0, 0, 0, 3],
        b"xyz",
        &[0, 0, 0, 4],
    ]
    .concat();
    for length in 0..whole.len() {
        assert_eq!(
            read_request(&whole[..length]),
            Request::SomethingElse,
            "{length}"
        );
    }
    assert_eq!(
        read_request(&[13, 0xff, 0xff, 0xff, 0xff, 1]),
        Request::SomethingElse
    );
    for number in [0, 17, 18, 19, 25, 27, 255] {
        assert_eq!(read_request(&[number]), Request::SomethingElse);
    }
}

/// The answers have a length before every part.
#[test]
fn answers_have_lengths() {
    assert_eq!(
        the_list(&[(b"k".to_vec(), String::from("né"))]),
        [
            12, 0, 0, 0, 1, 0, 0, 0, 1, b'k', 0, 0, 0, 3, b'n', 0xc3, 0xa9
        ]
    );
    assert_eq!(the_list(&[]), [12, 0, 0, 0, 0]);
    assert_eq!(signed(b"s"), [14, 0, 0, 0, 1, b's']);
}

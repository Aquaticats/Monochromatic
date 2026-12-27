//! What:
//! Collecting the keys of a hidden value.
//! Why:
//! Nobody sees what they typed,
//! so the keys have to do what is expected.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('reading a hidden value', () => {});
//! ```

/// What:
/// The function under test.
/// Why:
/// Every test sends it some keys.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { collect } from './reading_a_hidden_value.ts';
/// ```
use super::collect;

/// Enter ends the value and is no part of it.
#[test]
fn enter_ends_the_value() {
    for keys in [&b"abc\nrest"[..], &b"abc\rrest"[..], &b"abc"[..]] {
        assert_eq!(collect(keys).expect("is a value").as_slice(), b"abc");
    }
}

/// Whole characters are taken back,
/// and taking back too often does no harm.
#[test]
fn keys_take_characters_back() {
    assert_eq!(
        collect(&b"\x7faX\x7f\xc3\xa9\x08b\n"[..])
            .expect("is a value")
            .as_slice(),
        b"ab"
    );
    assert_eq!(
        collect(&b"wrong\x15right\n"[..])
            .expect("is a value")
            .as_slice(),
        b"right"
    );
}

/// Ctrl and C gives no value.
#[test]
fn it_can_be_cancelled() {
    collect(&b"abc\x03\n"[..]).expect_err("was cancelled");
}

/// A value longer than a terminal line comes through whole.
#[test]
fn a_long_value_is_whole() {
    let long: Vec<u8> = vec![b'a'; 3 * 4096];
    assert_eq!(
        collect([long.as_slice(), b"\n"].concat().as_slice())
            .expect("is a value")
            .as_slice(),
        long
    );
}

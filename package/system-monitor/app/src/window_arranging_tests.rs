//! What:
//!     The controls of `window_arranging.rs`.
//!     What needs a window is tested by using it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('keyOf', () => { ... });
//! ```

/// Everything of the file under test;
/// `super` is that file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as underTest from './window_arranging.ts';
/// ```
use super::*;

/// Keys come as the letter they write or one that stands for them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('keys are known by their letters', () => ...);
/// ```
#[test]
fn keys_are_known_by_their_letters() {
    for (text, key) in [
        (
            String::from(char::from(SlintKey::LeftArrow)),
            Some(Key::Left),
        ),
        (
            String::from(char::from(SlintKey::Delete)),
            Some(Key::Delete),
        ),
        (" ".to_string(), Some(Key::Space)),
        ("m".to_string(), Some(Key::M)),
        // With Shift held down the letter is a capital.
        ("M".to_string(), Some(Key::M)),
        ("q".to_string(), None),
        (String::new(), None),
    ] {
        assert_eq!(key_of(&text), key);
    }
}

/// A size from the menu stays on the page.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('tenths stay between one and ten', () => ...);
/// ```
#[test]
fn tenths_stay_between_one_and_ten() {
    assert_eq!([-5, 1, 7, 300].map(tenths), [1, 1, 7, 10]);
}

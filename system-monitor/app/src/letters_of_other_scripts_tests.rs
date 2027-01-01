//! What:
//!     The controls of `letters_of_other_scripts.rs`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('OtherLetters', () => { ... });
//! ```

/// Everything of the file under test;
/// `super` is that file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as underTest from './letters_of_other_scripts.ts';
/// ```
use super::*;

/// The computer's fonts are only looked at for letters the own font lacks.
/// Everything the program itself writes is in it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('only other scripts need other fonts', () => ...);
/// ```
#[test]
fn only_other_scripts_need_other_fonts() {
    for text in ["RX 7600", "45 °C · –", "Größe…", "диск", "/\u{200b}home"] {
        assert_eq!(scripts_without_letters(text), Vec::<&str>::new(), "{text}");
    }
    assert_eq!(scripts_without_letters("写真 1"), ["Hani"]);
    assert_eq!(scripts_without_letters("صور"), ["Arab"]);
}

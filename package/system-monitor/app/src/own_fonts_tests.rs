//! What:
//!     The controls of `own_fonts.rs`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('useOwnFonts', () => { ... });
//! ```

/// Everything of the file under test;
/// `super` is that file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as underTest from './own_fonts.ts';
/// ```
use super::*;

/// The names in the window's markup are those of the fonts.
/// A name that no font has would quietly give another font.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('the window asks for the fonts that are there', () => ...);
/// ```
#[test]
fn the_window_asks_for_the_fonts_that_are_there() {
    /// The markup with the names of the fonts.
    const THEME: &str = include_str!("../ui/theme.slint");
    let mut fonts: Collection = own_fonts();
    for kind in [GenericFamily::SansSerif, GenericFamily::Monospace] {
        let family: FamilyId = fonts
            .generic_families(kind)
            .next()
            .expect("a font of each kind");
        let name: String = fonts.family_name(family).expect("a name").to_string();
        assert!(THEME.contains(&format!("\"{name}\"")), "{name}");
    }
}

/// Nothing of the computer is looked at.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('only the two fonts are there', () => ...);
/// ```
#[test]
fn only_the_two_fonts_are_there() {
    let mut fonts: Collection = own_fonts();
    let mut names: Vec<String> = fonts.family_names().map(str::to_string).collect();
    names.sort();
    names.dedup();
    assert_eq!(names, ["Roboto Flex", "Roboto Mono"]);
}

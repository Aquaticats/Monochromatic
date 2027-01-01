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
fn only_the_own_fonts_are_there() {
    let mut fonts: Collection = own_fonts();
    let mut names: Vec<String> = fonts.family_names().map(str::to_string).collect();
    names.sort();
    names.dedup();
    assert_eq!(
        names,
        ["Monochromatic Check Mark", "Roboto Flex", "Roboto Mono"]
    );
}

/// What:
///     The text font is the shared package's Roboto Flex file,
///     byte for byte,
///     and that file is a TrueType font and not a Git LFS pointer.
/// Why:
///     Every program in the repository draws with the one Roboto Flex in `package/font/roboto-flex`.
///     A second copy,
///     an edited file or a pointer file would make the window draw other letters or no letters at all.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('the text font is the shared Roboto Flex', () => {
///   const shared = readFileSync('../../font/roboto-flex/android-res/font/roboto_flex.ttf');
///   expect(FOR_TEXT).toEqual(shared);
/// });
/// ```
#[test]
fn the_text_font_is_the_shared_roboto_flex() {
    // What: `std::fs::read` reads the whole file into a `Vec<u8>`, a growable list of bytes.
    //       `concat!` joins the path pieces at compile time and `env!("CARGO_MANIFEST_DIR")` is the package folder.
    // Why: The path stays right when the test runs from another folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const shared = readFileSync(join(import.meta.dirname, '../../font/roboto-flex/android-res/font/roboto_flex.ttf'));
    // ```
    let shared: Vec<u8> = std::fs::read(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../font/roboto-flex/android-res/font/roboto_flex.ttf",
    ))
    // `.expect(text)` takes the bytes out of the success case or stops the test with that text.
    .expect("the shared package holds Roboto Flex");
    // What: A TrueType file starts with the four bytes 00 01 00 00; a Git LFS pointer starts with text.
    // Why: `include_bytes!` takes a pointer without an error, so this check shows a whole font travels in Git.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(shared.subarray(0, 4)).toEqual(Buffer.from([0, 1, 0, 0]));
    // expect(FOR_TEXT).toEqual(shared);
    // ```
    assert!(
        shared.starts_with(&[0x00, 0x01, 0x00, 0x00]),
        "the shared Roboto Flex is a TrueType font"
    );
    assert_eq!(
        FOR_TEXT,
        shared.as_slice(),
        "the program embeds the shared Roboto Flex"
    );
}

/// Slint writes this sign into a menu itself,
/// so nothing else in the program would show that it is missing.
#[test]
fn the_check_mark_of_a_menu_can_be_drawn() {
    const CHECK_MARK: char = '✓';
    let mut fonts: Collection = own_fonts();
    // Slint asks these two for whatever the font of the text does not have.
    for kind in [GenericFamily::SystemUi, GenericFamily::SansSerif] {
        let families: Vec<FamilyId> = fonts.generic_families(kind).collect();
        let mut has_it: Vec<bool> = Vec::new();
        for (family, content) in families.into_iter().zip([FOR_TEXT, FOR_CHECK_MARKS]) {
            let font = fonts
                .family(family)
                .and_then(|known| return known.default_font().cloned())
                .expect("a font");
            let letters = font.charmap_index().charmap(content).expect("letters");
            has_it.push(letters.map(CHECK_MARK).is_some());
        }
        assert_eq!(has_it, [false, true], "{kind:?}");
    }
}

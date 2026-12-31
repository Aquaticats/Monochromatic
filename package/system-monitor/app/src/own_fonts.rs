//! What:
//!     The two fonts the program brings along.
//! Why:
//!     To look through the fonts of a computer takes longer than to draw the first picture,
//!     and with them the page looks the same everywhere.
//!     Names can have letters these two lack:
//!     `letters_of_other_scripts.rs` gets those from the computer.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export const useOwnFonts = (): void => ...;
//! ```

/// What:
///     The list of fonts Slint draws with,
///     and the way to hand it one that is ready.
///     `GenericFamily` names a kind of font,
///     and `Blob` is the content of a font file.
/// Why:
///     Slint would look through all fonts of the computer otherwise.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // In a browser: `document.fonts.add(new FontFace(...))`.
/// ```
use slint::{
    PlatformError,
    fontique_012::{
        fontique::{
            Blob,
            Collection,
            CollectionOptions,
            FamilyId,
            GenericFamily,
        },
        set_shared_collection,
    },
};
/// What:
///     `Arc` lets several threads own one value.
/// Why:
///     A font's content is shared like this.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Not needed: objects are shared anyway.
/// ```
use std::sync::Arc;

/// What:
///     Roboto Flex,
///     for all text.
///     `include_bytes!` puts the file into the program while it is built.
pub const FOR_TEXT: &[u8] =
    include_bytes!("../../../font/roboto-flex/android-res/font/roboto_flex.ttf");

/// What:
///     Roboto Mono,
///     for the numbers of a scale.
/// Why:
///     The drawing starts right behind the numbers of its scale.
///     With signs that are all equally wide the room for them follows from how many there are,
///     so the drawing stands still while the numbers change.
const FOR_SCALES: &[u8] = include_bytes!("../font/roboto-mono-variable.ttf");

/// What:
///     A font with a single sign:
///     the check mark that Slint writes in front of what is switched on in a menu.
///     [How it was made](../font/how-the-check-mark-font-was-made.md).
/// Why:
///     The font for text does not have this sign,
///     and an empty box stood in its place.
const FOR_CHECK_MARKS: &[u8] = include_bytes!("../font/check-mark.otf");

/// Adds a font and tells the names it goes by.
pub fn add(
    fonts: &mut Collection,
    content: Blob<u8>,
) -> Vec<FamilyId> {
    let mut families: Vec<FamilyId> = Vec::new();
    for (family, _fonts) in fonts.register_fonts(content, None) {
        families.push(family);
    }
    return families;
}

/// What:
///     A list with the two fonts and nothing else.
///     Text that asks for no font or for the system's own gets the first one.
fn own_fonts() -> Collection {
    let mut fonts: Collection = Collection::new(CollectionOptions {
        shared: true,
        system_fonts: false,
    });
    let text: Vec<FamilyId> = add(&mut fonts, Blob::new(Arc::new(FOR_TEXT)));
    let scales: Vec<FamilyId> = add(&mut fonts, Blob::new(Arc::new(FOR_SCALES)));
    let marks: Vec<FamilyId> = add(&mut fonts, Blob::new(Arc::new(FOR_CHECK_MARKS)));
    for kind in [
        GenericFamily::SansSerif,
        GenericFamily::SystemUi,
        GenericFamily::UiSansSerif,
    ] {
        // The second font is asked for what the first one does not have.
        fonts.set_generic_families(kind, text.iter().chain(&marks).copied());
    }
    for kind in [GenericFamily::Monospace, GenericFamily::UiMonospace] {
        fonts.set_generic_families(kind, scales.iter().copied());
    }
    return fonts;
}

/// What:
///     Lets the window draw with the two fonts.
///     It has to be called before anything of the window is made.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const useOwnFonts = (): void => ...;
/// ```
pub fn use_own_fonts() -> Result<(), PlatformError> {
    return set_shared_collection(own_fonts());
}

/// The controls of this file,
/// compiled only for a test run.
#[cfg(test)]
#[path = "own_fonts_tests.rs"]
mod tests;

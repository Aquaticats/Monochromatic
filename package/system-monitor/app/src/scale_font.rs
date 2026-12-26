//! What:
//!     Finds the font whose signs are all equally wide.
//! Why:
//!     The drawing starts right behind the numbers of its scale.
//!     With such a font the room for them follows from how many signs they have,
//!     so the drawing stands still while the numbers change.
//!     Slint takes "monospace" for the name of a font and uses its normal one when no font is called that,
//!     so the real name has to be asked for.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export const monospaceFont = (fonts: Collection): string => ...;
//! ```

/// What:
///     The list of installed fonts that Slint uses itself.
///     `GenericFamily` names a kind of font,
///     and the system decides which one that is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type Collection, GenericFamily } from 'fontique';
/// ```
use slint::fontique_012::fontique::{
    Collection,
    FamilyId,
    GenericFamily,
};

/// What:
///     The name of the font that the system uses where all signs have to be equally wide,
///     or an empty text when there is none.
///     The window takes an empty name for its normal font.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const monospaceFont = (fonts: Collection): string => ...;
/// ```
pub fn monospace_font(fonts: &mut Collection) -> String {
    // The first one is the system's choice, and the others only fill in signs that it lacks.
    let first: Option<FamilyId> = fonts.generic_families(GenericFamily::Monospace).next();
    let Some(family) = first else {
        return String::new();
    };
    return fonts.family_name(family).unwrap_or_default().to_string();
}

/// The controls of this file,
/// compiled only for a test run.
#[cfg(test)]
#[path = "scale_font_tests.rs"]
mod tests;

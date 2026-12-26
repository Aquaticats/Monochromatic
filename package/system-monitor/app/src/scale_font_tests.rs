//! What:
//!     The controls of `scale_font.rs`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('monospaceFont', () => { ... });
//! ```

/// Everything of the file under test;
/// `super` is that file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as underTest from './scale_font.ts';
/// ```
use super::*;
/// How a list of fonts is made.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type CollectionOptions } from 'fontique';
/// ```
use slint::fontique_012::fontique::CollectionOptions;

/// A list of fonts,
/// with those of the system or without any.
fn fonts(system_fonts: bool) -> Collection {
    return Collection::new(CollectionOptions {
        shared: false,
        system_fonts,
    });
}

/// Without such a font the window falls back to its normal one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('no monospace font gives no name', () => ...);
/// ```
#[test]
fn no_monospace_font_gives_no_name() {
    assert_eq!(monospace_font(&mut fonts(false)), "");
}

/// The answer is the name of a font that is installed,
/// and not the word for its kind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('the name is that of an installed font', () => ...);
/// ```
#[test]
fn the_name_is_that_of_an_installed_font() {
    let mut installed: Collection = fonts(true);
    let name: String = monospace_font(&mut installed);
    // A computer without any font at all has none to name.
    if installed.family_names().next().is_none() {
        assert_eq!(name, "");
        return;
    }
    assert!(installed.family_id(&name).is_some(), "{name}");
}

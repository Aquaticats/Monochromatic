//! Which font files the desktop's interface font is,
//! asked of fontconfig.
//!
//! "The interface font" is the font the picker's text is drawn in.
//! The markup names no family,
//! so Slint takes the first family fontconfig sorts for `system-ui`.
//! Slint's font library,
//! `fontique` 0.12.0,
//! asks that in its `src/backend/fontconfig.rs`,
//! and the calls here are the same ones in the same order,
//! so the answer is the font a process that loaded every system font draws with.
//!
//! `fc-match system-ui` answers something else:
//! fontconfig reads the `-` in that pattern as the start of a size,
//! and matches a family named `system`.

/// The calls into fontconfig,
/// from this crate.
/// What:
///     `crate::` starts a path at this crate's own top;
/// `Configuration` is a loaded fontconfig configuration.
/// Why:
///     Every question here is asked of one configuration.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Configuration } from './fontconfig_calls_on_linux.ts';
/// ```
use crate::fontconfig_calls::Configuration;
/// The name of fontconfig's "family" property.
/// What:
///     `FC_FAMILY` is the C text "family".
/// Why:
///     The found fonts are read by it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FC_FAMILY } from './fontconfig.node';
/// ```
use fontconfig_sys::constants::FC_FAMILY;
/// The name of fontconfig's "file" property.
/// What:
///     `FC_FILE` is the C text "file".
/// Why:
///     The path of each font file is read by it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FC_FILE } from './fontconfig.node';
/// ```
use fontconfig_sys::constants::FC_FILE;
/// Text of the operating system,
/// borrowed.
/// What:
///     `OsStr` is text which need not be valid Unicode.
/// Its siblings are `str` and the owned `OsString`.
/// Why:
///     A file path is bytes,
/// and is taken as fontconfig gives it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a `string`.
/// ```
use std::ffi::OsStr;
/// The way Unix text is bytes.
/// What:
///     `OsStrExt` is a trait (a set of methods,
/// like a TS interface) that adds `from_bytes` to `OsStr`.
/// Why:
///     A method of a trait can be called only where the trait is imported.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: `Buffer` and `string` convert.
/// ```
use std::os::unix::ffi::OsStrExt;
/// An owned path.
/// What:
///     `PathBuf` is a path this value owns,
/// the sibling of the borrowed `Path`.
/// Why:
///     The paths outlive fontconfig's configuration,
/// which holds their text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a `string`.
/// ```
use std::path::PathBuf;

/// What:
///     The desktop's interface font:
///     its family name and its files.
///     `pub(crate)` offers it to the files of this crate only.
///     `String` is owned UTF-8 text (its sibling `&str` is borrowed);
///     `Vec<PathBuf>` is an owned list.
/// Why:
///     Slint is given exactly these files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type InterfaceFont = { family: string; files: string[] };
/// ```
pub(crate) struct InterfaceFont {
    /// The family's name,
    /// such as "Adwaita Sans".
    pub(crate) family: String,
    /// Every file of the family.
    pub(crate) files: Vec<PathBuf>,
}

/// What:
///     The interface font of this desktop,
///     or nothing when fontconfig cannot say.
///     `Option<InterfaceFont>` is "a font or nothing".
/// Why:
///     With nothing,
///     the picker loads every system font as it did before.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function ofThisDesktop(): InterfaceFont | undefined
/// ```
pub(crate) fn of_this_desktop() -> Option<InterfaceFont> {
    // `?` returns nothing at once when there is no configuration.
    let configuration = Configuration::load()?;
    // What:     `c"system-ui"` is C text written in the source. `true` leaves out fonts that add no characters,
    //           as `fontique` does when it sorts a generic family. `let (pattern, sorted)` takes the pair apart.
    // Why:      The first of these is the desktop's interface font.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [pattern, sorted] = configuration.sorted('system-ui', true) ?? fail();
    // ```
    let (pattern, sorted) = configuration.sorted(c"system-ui", true)?;
    // What:     `.to_owned()` copies the borrowed C text into an owned `CString`, which outlives the pattern it
    //           was read from. `&pattern` and `&sorted` lend the two.
    // Why:      The family is asked about next.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const family = configuration.prepared(pattern, sorted, 0).first('family');
    // ```
    let family = configuration
        .prepared(&pattern, &sorted, 0)?
        .first_text(FC_FAMILY)?
        .to_owned();
    // `&family` lends the name; `false` keeps every font of the sort.
    let (family_pattern, family_sorted) = configuration.sorted(&family, false)?;
    let mut files: Vec<PathBuf> = Vec::new();
    let mut place = 0;
    // What:     `while let Some(font) = ...` takes the fonts of the sort one by one until there is none.
    // Why:      The family's own fonts stand first; the first of another family ends them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const font of familySorted) { if (font.first('family') !== family) break; files.push(font.first('file')); }
    // ```
    while let Some(font) = configuration.prepared(&family_pattern, &family_sorted, place) {
        place += 1;
        // `.as_c_str()` views the owned name as borrowed C text to compare with.
        if font.first_text(FC_FAMILY) != Some(family.as_c_str()) {
            break;
        }
        // `let Some(file) = ... else { continue; };` skips a font without a file.
        let Some(file) = font.first_text(FC_FILE) else {
            continue;
        };
        // What:     `.to_bytes()` is the text without its zero byte; `OsStr::from_bytes` views the bytes as the
        //           operating system's text, and `PathBuf::from` copies them into an owned path.
        // Why:      A path need not be valid Unicode.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const path = file;
        // ```
        let path = PathBuf::from(OsStr::from_bytes(file.to_bytes()));
        // `&path` lends it; one file holds several of a variable font's named weights.
        if !files.contains(&path) {
            files.push(path);
        }
    }
    if files.is_empty() {
        return None;
    }
    // What:     `.to_str().ok()?` views the C text as UTF-8, or returns nothing when it is not.
    //           `Some(InterfaceFont { ... })` is "there is a value"; `.to_owned()` copies the name into an
    //           owned `String`.
    // Why:      Slint's font library looks a family up by UTF-8 text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { family, files };
    // ```
    return Some(InterfaceFont {
        family: family.to_str().ok()?.to_owned(),
        files,
    });
}

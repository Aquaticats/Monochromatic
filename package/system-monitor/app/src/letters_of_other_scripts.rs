//! What:
//!     Gets letters from the computer's fonts that the program's own font lacks.
//! Why:
//!     A disk can be called `写真`.
//!     To look through all fonts of a computer takes a while,
//!     so it is only done when such a name turns up.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export class OtherLetters { makeReadable(text: string): void }
//! ```

/// The program's own font,
/// and how a font is added.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { add, FOR_TEXT } from './own_fonts.ts';
/// ```
use crate::own_fonts::{
    FOR_TEXT,
    add,
};
/// What:
///     The list of fonts Slint draws with.
///     `Script` names a kind of writing with four letters like `Hani`,
///     `FamilyInfo` is a font with all its weights,
///     and `SourceCache` reads font files.
/// Why:
///     Slint asks this list which font has the letters of a script.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a browser does this by itself.
/// ```
use slint::fontique_012::{
    fontique::{
        Blob,
        Collection,
        CollectionOptions,
        FallbackKey,
        FamilyId,
        FamilyInfo,
        FontInfo,
        GenericFamily,
        Script,
        SourceCache,
    },
    shared_collection,
};
/// What:
///     `HashSet` remembers which values it holds,
///     each one once.
/// Why:
///     The fonts of a script are added once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `Set`.
/// ```
use std::collections::HashSet;
/// What:
///     Tells which script a letter belongs to.
/// Why:
///     Fonts are found by script and not by letter.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `/\p{Script=Han}/u`.
/// ```
use unicode_script::UnicodeScript;

/// What:
///     The scripts whose fonts were added,
///     and the computer's fonts once they were needed.
#[derive(Default)]
pub struct OtherLetters {
    /// The fonts of the computer.
    installed: Option<Collection>,
    /// The scripts that were looked for already.
    done: HashSet<&'static str>,
}

/// What:
///     The scripts of all letters in a text that the program's own font lacks,
///     as names of four letters.
fn scripts_without_letters(text: &str) -> Vec<&'static str> {
    let mut scripts: Vec<&'static str> = Vec::new();
    // Nearly every text has only signs that are in every font.
    if text.is_ascii() {
        return scripts;
    }
    let mut own: Collection = Collection::new(CollectionOptions {
        shared: false,
        system_fonts: false,
    });
    let found: Vec<(FamilyId, Vec<FontInfo>)> =
        own.register_fonts(Blob::new(std::sync::Arc::new(FOR_TEXT)), None);
    let Some((_family, fonts)) = found.first() else {
        return scripts;
    };
    let Some(font) = fonts.first() else {
        return scripts;
    };
    let Some(letters) = font.charmap_index().charmap(FOR_TEXT) else {
        return scripts;
    };
    for letter in text.chars() {
        let script: &'static str = letter.script().short_name();
        if letters.map(letter).is_none() && !scripts.contains(&script) {
            scripts.push(script);
        }
    }
    return scripts;
}

/// Every font of the computer.
fn installed_fonts() -> Collection {
    return Collection::new(CollectionOptions::default());
}

/// The content of the file with a family's usual font.
fn file_of(
    installed: &mut Collection,
    family: FamilyId,
) -> Option<Blob<u8>> {
    // `?` ends the function with `None` when there is no such family or no font in it.
    let known: FamilyInfo = installed.family(family)?;
    let font: &FontInfo = known.default_font()?;
    return SourceCache::default().get(font.source());
}

/// The methods of the letters.
impl OtherLetters {
    /// What:
    ///     Makes sure that every letter of a text can be drawn,
    ///     if any font of the computer has it.
    ///     It has to be called before the text is shown.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// makeReadable(text: string): void
    /// ```
    pub fn make_readable(
        &mut self,
        text: &str,
    ) {
        for script in scripts_without_letters(text) {
            // `insert` says whether the script is new.
            if self.done.insert(script) {
                self.add_fonts_for(script);
            }
        }
    }

    /// Adds the font the system prefers for a script.
    fn add_fonts_for(
        &mut self,
        script: &'static str,
    ) {
        // Every script has a name of four letters.
        let Ok(letters) = <[u8; 4]>::try_from(script.as_bytes()) else {
            return;
        };
        let key: FallbackKey = FallbackKey::from(Script::from_bytes(letters));
        let installed: &mut Collection = self.installed.get_or_insert_with(installed_fonts);
        let mut wanted: Option<FamilyId> = installed.fallback_families(key).next();
        if wanted.is_none() {
            // Little pictures belong to no script.
            wanted = installed.generic_families(GenericFamily::Emoji).next();
        }
        let mut content: Option<Blob<u8>> = None;
        if let Some(family) = wanted {
            content = file_of(installed, family);
        }
        let Some(file) = content else {
            tracing::debug!(script, "no installed font has these letters");
            return;
        };
        let mut shown: Collection = shared_collection();
        let families: Vec<FamilyId> = add(&mut shown, file);
        if !shown.append_fallbacks(key, families.iter().copied()) {
            shown.append_generic_families(GenericFamily::Emoji, families.iter().copied());
        }
        tracing::debug!(
            script,
            "letters of another script come from an installed font"
        );
    }
}

/// The controls of this file,
/// compiled only for a test run.
#[cfg(test)]
#[path = "letters_of_other_scripts_tests.rs"]
mod tests;

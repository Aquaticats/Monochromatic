//! Remembers the fallback font families that draw names the bundled font lacks.
//!
//! What:
//! `put_remembered_families_first` reads the family names a previous start wrote in the cache
//! folder,
//! keeps those still installed,
//! and puts them at the head of Slint's `SystemUi` family
//! through `set_generic_families`.
//! `remember_families_that_draw_texts` walks today's system `SystemUi` order for the visible
//! characters the bundled Roboto Flex font lacks,
//! finds the first family that draws each one,
//! and writes those family names to the same file.
//! Why:
//! the system `SystemUi` list holds up to hundreds of families and the first row with Chinese,
//! Japanese or Arabic characters opens every face of every earlier family until one covers the
//! character.
//! Trying the remembered families first gives the same fonts by construction while skipping that
//! walk,
//! and recording after the first picture keeps the walk out of the start.

/// Import the shared collection type,
/// generic family,
/// family identifier,
/// attributes,
/// query types
/// and query status from Slint's unstable fontique re-export.
/// What:
/// `Collection` holds the installed and registered families,
/// `GenericFamily::SystemUi` names the generic fallback family,
/// `FamilyId` identifies one family in that collection,
/// `Attributes` carries the weight,
/// width and style a query matches,
/// `QueryFamily` and `QueryStatus` select families and stop or continue a font walk.
/// Why:
/// the feature `unstable-fontique-013` exposes the exact fontique release Slint draws with,
/// so the change reaches the collection the window measures and draws through.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Attributes, Collection, FamilyId, GenericFamily, QueryFamily, QueryStatus } from "fontique";
/// ```
use slint::fontique_013::fontique::{
    Attributes,
    Collection,
    FamilyId,
    GenericFamily,
    QueryFamily,
    QueryStatus,
};

/// Import the Slint context helpers that reach the running window's font context.
/// What:
/// `with_existing_context` runs a closure with the platform's existing Slint context and does
/// nothing when no platform exists.
/// `SlintContext::font_context` lends the shared Parley font context holding the collection and
/// its source cache.
/// Why:
/// both functions work on the collection Slint measures and draws with,
/// on whatever platform the player runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { withExistingContext, SlintContext } from "@slint/core";
/// ```
use i_slint_core::context::{
    SlintContext,
    with_existing_context,
};
/// Import the shared Parley and fontique types from Slint's shared text layout module.
/// What:
/// `parley::FontContext` holds the `Collection` and `SourceCache` text shaping reads,
/// `fontique::Charmap` maps characters to glyph numbers.
/// Why:
/// the walk uses the same query Slint's shaping uses,
/// so the first covering family is the one today's order draws with.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { parley } from "@slint/core/textlayout/sharedparley";
/// ```
use i_slint_core::textlayout::sharedparley::{
    fontique,
    parley,
};

/// The family the window draws with (`default-font-family` in `app_window.slint`).
const BUNDLED_FAMILY: &str = "Roboto Flex";

/// The file under the cache folder holding one remembered family name per line.
const REMEMBERED_FILE_NAME: &str = "font-families-that-draw-names.txt";

thread_local! {
    /// What:
    /// the family names the last call of `put_remembered_families_first` read from the file.
    /// Why:
    /// a call that finds the same file content skips replacing the generic families and the
    /// layout invalidation that follows a collection change.
    static APPLIED_NAMES: std::cell::RefCell<Option<Vec<String>>> =
        const { std::cell::RefCell::new(None) };
    /// What:
    /// the family identifiers that call put at the head of `SystemUi`.
    /// Why:
    /// the recording walk needs today's system order,
    /// which is the generic list after this
    /// prefix.
    static APPLIED_FAMILIES: std::cell::RefCell<Vec<FamilyId>> =
        const { std::cell::RefCell::new(Vec::new()) };
}

/// What:
/// `read_remembered_names` reads the remembered family names from the cache file.
/// Why:
/// a missing or broken file holds no names and must not stop the player;
/// `Vec<String>` owns the names because the file text is dropped here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readRememberedNames(): string[] {
///   try { return readFileSync(file, "utf8").split("\n").map(line => line.trim()).filter(Boolean); }
///   catch { return []; }
/// }
/// ```
fn read_remembered_names() -> Vec<String> {
    // What:
    // `folder` is the app's cache folder, or nothing when the platform exposes none.
    // Why:
    // the remembered file stands beside the other records that can be made again.
    let Some(folder) = crate::identity::cache_folder() else {
        return Vec::new();
    };
    // What:     `path` is the remembered file's full path inside that folder.
    // Why:      reading and writing name one place.
    let path = folder.join(REMEMBERED_FILE_NAME);
    // What:     `text` is the file's text, or empty when it is missing or cannot be read.
    // Why:      a missing or broken file means no families are remembered.
    let text: String = match std::fs::read_to_string(&path) {
        Ok(text) => text,
        Err(error) => {
            // A missing file is the ordinary first start; any other error is logged and treated
            // as no remembered names so the player still starts.
            if error.kind() != std::io::ErrorKind::NotFound {
                tracing::debug!(%error, path = %path.display(), "remembered font family file could not be read");
            }
            return Vec::new();
        }
    };
    // What:     `names` collects the non-empty lines as owned strings.
    // Why:      one family name is written per line.
    let mut names: Vec<String> = Vec::new();
    for line in text.lines() {
        // What:     `name` is the line without surrounding spaces.
        // Why:      a trailing newline or stray space must not change the family name.
        let name: &str = line.trim();
        if !name.is_empty() {
            names.push(name.to_owned());
        }
    }
    return names;
}

/// What:
/// `write_remembered_names` writes the family names to the cache file,
/// one per line,
/// when its text differs.
/// Why:
/// the next start reads these names,
/// and an unchanged file is left alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeRememberedNames(names: string[]): void {
///   const file = join(cacheFolder(), REMEMBERED_FILE_NAME);
///   const text = names.map(n => n + "\n").join("");
///   if (readFileIfPresent(file) === text) return;
///   mkdirSync(dirname(file), { recursive: true });
///   writeFileSync(file + ".tmp", text);
///   renameSync(file + ".tmp", file);
/// }
/// ```
fn write_remembered_names(names: &[String]) {
    // What:     `text` is the file content: every name followed by a newline.
    // Why:      one line per family keeps the format small and readable.
    let mut text: String = String::new();
    for name in names {
        text.push_str(name);
        text.push('\n');
    }
    // What:     `folder` is the app's cache folder, or nothing.
    // Why:      the file has no home without a cache folder.
    let Some(folder) = crate::identity::cache_folder() else {
        return;
    };
    // What:     `path` is the full path of the remembered file.
    // Why:      the write and the comparison name the same file.
    let path = folder.join(REMEMBERED_FILE_NAME);
    // What:     `existing` is the file's current text, or empty when it is missing or unreadable.
    // Why:      an unchanged content needs no write, and a broken file is replaced.
    let existing: String = match std::fs::read_to_string(&path) {
        Ok(existing) => existing,
        Err(error) => {
            if error.kind() != std::io::ErrorKind::NotFound {
                tracing::debug!(%error, path = %path.display(), "remembered font family file could not be read before writing");
            }
            String::new()
        }
    };
    if existing == text {
        return;
    }
    if let Err(error) = std::fs::create_dir_all(&folder) {
        tracing::warn!(%error, path = %folder.display(), "cache folder for remembered font families could not be made");
        return;
    }
    // What:     `temporary` is a sibling path with this process's number in its name.
    // Why:      writing there first and renaming leaves no half-written file at `path`.
    let temporary = folder.join(format!(
        "{}.tmp-{}",
        REMEMBERED_FILE_NAME,
        std::process::id()
    ));
    if let Err(error) = std::fs::write(&temporary, text.as_bytes()) {
        tracing::warn!(%error, path = %temporary.display(), "remembered font family file could not be written");
        return;
    }
    if let Err(error) = std::fs::rename(&temporary, &path) {
        tracing::warn!(%error, path = %path.display(), "remembered font family file could not be replaced");
    }
}

/// What:
/// `put_remembered_families_first` puts the installed remembered families at the head of
/// Slint's `SystemUi` generic family before names are measured.
/// Why:
/// a later start then tries the families today's system order chose for the last visible names
/// before it walks every installed family.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function putRememberedFamiliesFirst(): void {
///   const names = readRememberedNames();
///   if (unchanged(names)) return;
///   const collection = sharedCollection();
///   const ids = names.map(n => collection.familyId(n)).filter(id => id !== undefined).filter(unique);
///   collection.setGenericFamilies(GenericFamily.SystemUi, ids);
///   appliedFamilies = ids;
/// }
/// ```
pub fn put_remembered_families_first() {
    // What:     `wanted_names` are the family names the last start wrote.
    // Why:      only those may stand at the head.
    let wanted_names: Vec<String> = read_remembered_names();
    // What:     `unchanged` is true when this thread already applied the same file content.
    // Why:      putting the same families again would invalidate Slint's font layout for nothing.
    let unchanged: bool = APPLIED_NAMES.with(|slot| {
        return slot.borrow().as_ref() == Some(&wanted_names);
    });
    if unchanged {
        return;
    }
    // What:     `collection` is a shared clone of the collection the window draws with.
    // Why:      `set_generic_families` through the clone changes Slint's measuring and drawing.
    let mut collection = slint::fontique_013::shared_collection();
    // What:     `ids` holds each installed family identifier once, in remembered order.
    // Why:      a family gone from the machine is left out, and a duplicate adds nothing.
    let mut ids: Vec<FamilyId> = Vec::new();
    for name in &wanted_names {
        // What:     `family_id` is the installed family's identifier, if the collection has it.
        // Why:      only installed families can be put into the generic list.
        if let Some(family_id) = collection.family_id(name) {
            if !ids.contains(&family_id) {
                ids.push(family_id);
            }
        }
    }
    collection.set_generic_families(GenericFamily::SystemUi, ids.clone().into_iter());
    APPLIED_NAMES.with(|slot| {
        *slot.borrow_mut() = Some(wanted_names);
    });
    APPLIED_FAMILIES.with(|slot| {
        *slot.borrow_mut() = ids;
    });
}

/// What:
/// `remember_families_that_draw_texts` asks today's `SystemUi` order which family draws each
/// visible character the bundled font lacks and writes those family names to the cache file.
/// Why:
/// the next start can put those families first and draw with the same fonts;
/// this runs after the first picture,
/// when the font files are already open.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function rememberFamiliesThatDrawTexts(texts: Iterable<string>): void {
///   withExistingContext(context => {
///     const fontContext = context.fontContext();
///     const missing = charactersNotDrawnByBundled(texts, fontContext);
///     const today = systemUiFamilies().slice(appliedFamilies.length);
///     const chosen = firstFamilyDrawingEach(today, missing, fontContext);
///     writeRememberedNames(chosen.map(id => collection.familyName(id)!));
///   });
/// }
/// ```
pub fn remember_families_that_draw_texts<'a>(texts: impl IntoIterator<Item = &'a str>) {
    // What:     `result` is the closure's answer from the existing Slint context.
    // Why:      without a platform there is no font collection to ask.
    let result = with_existing_context(move |context: &SlintContext| {
        // What:     `font_context` is the shared Parley font context Slint shapes with.
        // Why:      it holds the collection and source cache the walk reads.
        let mut font_context = context.font_context().borrow_mut();
        remember_in_font_context(&mut font_context.inner, texts);
    });
    if let Err(error) = result {
        tracing::debug!(%error, "no Slint font context, so no font families were remembered");
    }
}

/// What:
/// `remember_in_font_context` does the bundled-coverage check,
/// the system-order walk and the
/// file write on one borrowed Parley font context.
/// Why:
/// the caller has already borrowed the window's font context,
/// so this function takes it by mutable borrow.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function rememberInFontContext(fontContext: parley.FontContext, texts: Iterable<string>): void
/// ```
fn remember_in_font_context<'a>(
    font_context: &mut parley::FontContext,
    texts: impl IntoIterator<Item = &'a str>,
) {
    // What:     `collection` and `source_cache` are the two fields of the Parley font context.
    // Why:      a fontique query borrows both mutably at once.
    let parley::FontContext {
        collection,
        source_cache,
    } = font_context;
    // What:     `bundled_id` is the identifier of the bundled Roboto Flex family.
    // Why:      its character map is what decides a character is missing.
    let Some(bundled_id): Option<FamilyId> = collection.family_id(BUNDLED_FAMILY) else {
        return;
    };
    // What:     `bundled_font` is the first font of the bundled family.
    // Why:      its character map stays alive after the query ends.
    let bundled_font: Option<fontique::QueryFont> = {
        // What:     `query` searches only the bundled family.
        // Why:      the bundled family is the one the window draws first.
        let mut query = collection.query(source_cache);
        query.set_families(std::iter::once(QueryFamily::Id(bundled_id)));
        let mut found: Option<fontique::QueryFont> = None;
        query.matches_with(|font| {
            found = Some(font.clone());
            return QueryStatus::Stop;
        });
        found
    };
    // What:     `bundled_font` is the bundled face, or the function ends when it is absent.
    // Why:      a missing bundled font means nothing can be classified as missing.
    let Some(bundled_font) = bundled_font else {
        return;
    };
    // What:     `bundled_charmap` maps characters the bundled font can draw.
    // Why:      a character absent from it needs a fallback family.
    let bundled_charmap: Option<fontique::Charmap<'_>> = bundled_font.charmap();
    // What:     `missing` holds each visible character the bundled font lacks, once.
    // Why:      the walk asks only for the characters a row actually shows.
    let mut missing: Vec<char> = Vec::new();
    for text in texts {
        for character in text.chars() {
            if character.is_whitespace() || character.is_control() {
                continue;
            }
            if missing.contains(&character) {
                continue;
            }
            // What:     `covered` is true when the bundled font has a glyph for `character`.
            // Why:      only a missing glyph reaches the system fallback walk.
            let covered: bool = bundled_font.in_unicode_range(character)
                && bundled_charmap
                    .as_ref()
                    .and_then(|charmap| return charmap.map(character))
                    .is_some_and(|glyph| return glyph != 0);
            if !covered {
                missing.push(character);
            }
        }
    }
    if missing.is_empty() {
        return;
    }
    // What:     `all_families` is the whole SystemUi list: our head families then the system list.
    // Why:      today's order is the system part after the remembered head.
    let all_families: Vec<FamilyId> = collection
        .generic_families(GenericFamily::SystemUi)
        .collect();
    // What:     `head_count` is how many families this thread put at the head.
    // Why:      removing that prefix gives today's system order.
    let head_count: usize = APPLIED_FAMILIES.with(|slot| {
        return slot.borrow().len();
    });
    // What:     `today` is today's system order, or the whole list when no head was inserted.
    // Why:      the walk must ask the families the system order holds today.
    let today: Vec<FamilyId> = if head_count <= all_families.len() {
        all_families[head_count..].to_vec()
    } else {
        all_families
    };
    // What:     `remaining` is the missing characters no family has drawn yet.
    // Why:      each family is tried only until every character has a family.
    let mut remaining: Vec<char> = missing;
    // What:     `selected` holds the first drawing family of each character in today's order.
    // Why:      putting these families at the head reproduces today's first choice.
    let mut selected: Vec<FamilyId> = Vec::new();
    {
        // What:     `query` walks `today` in order with the normal weight, width and style.
        // Why:      this is the same walk shape Text shaping uses for SystemUi.
        let mut query = collection.query(source_cache);
        query.set_families(today.iter().copied().map(QueryFamily::Id));
        query.set_attributes(Attributes::default());
        query.matches_with(|font| {
            // What:     `font_charmap` maps one font's characters to glyph numbers.
            // Why:      a font covers a character only when its map gives a nonzero glyph.
            let font_charmap: Option<fontique::Charmap<'_>> = font.charmap();
            // What:     `resolved_any` records whether this font draws a remaining character.
            // Why:      its family joins `selected` once when it does.
            let mut resolved_any: bool = false;
            remaining.retain(|character| {
                let covers: bool = font.in_unicode_range(*character)
                    && font_charmap
                        .as_ref()
                        .and_then(|charmap| return charmap.map(*character))
                        .is_some_and(|glyph| return glyph != 0);
                if covers {
                    resolved_any = true;
                    return false;
                }
                return true;
            });
            if resolved_any {
                let family_id: FamilyId = font.family.0;
                if !selected.contains(&family_id) {
                    selected.push(family_id);
                }
            }
            if remaining.is_empty() {
                return QueryStatus::Stop;
            }
            return QueryStatus::Continue;
        });
    }
    // What:     `names` are the selected family names in today's order.
    // Why:      the cache file stores names rather than identifiers, which change per start.
    let mut names: Vec<String> = Vec::new();
    for family_id in selected {
        if let Some(name) = collection.family_name(family_id) {
            names.push(name.to_owned());
        }
    }
    write_remembered_names(&names);
}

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
//! Trying the remembered families first gives the same fonts while skipping that walk,
//! and recording after the first picture keeps the walk out of the start.
//! They stand first for the first picture only:
//! a remembered family also holds signs that an earlier family draws today,
//! such as a star,
//! and a name seen later must look as it always did.

/// Import the types that describe installed fonts.
/// What:
/// `GenericFamily::SystemUi` names the list of families the system offers for user interfaces,
/// `FamilyId` and `FamilyInfo` are one family by number and with its fonts,
/// `FontInfo` is one font file of it,
/// `Attributes` carries width,
/// style and weight,
/// and `SourceCache` keeps font files that were opened.
/// They come from `fontique`,
/// the font finder of Slint,
/// which Slint hands on under `fontique_013`.
/// Why:
/// the feature `unstable-fontique-013` exposes the exact release Slint draws with,
/// so the change reaches the collection the window measures and draws through.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Attributes, FamilyId, FamilyInfo, FontInfo, GenericFamily, SourceCache } from "fontique";
/// ```
use slint::fontique_013::fontique::{
    Attributes,
    FamilyId,
    FamilyInfo,
    FontInfo,
    GenericFamily,
    SourceCache,
};

/// Import the way to the running window's font context.
/// What:
/// `with_existing_context` hands the platform's Slint context to a function and answers an error when there is none;
/// `SlintContext` is that context.
/// Why:
/// the fonts are asked in the collection Slint measures and draws with.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { withExistingContext, SlintContext } from "@slint/core";
/// ```
use i_slint_core::context::{
    SlintContext,
    with_existing_context,
};
/// Import the text library Slint shapes with.
/// What:
/// `parley::FontContext` holds the list of installed families and the opened font files.
/// Why:
/// both are needed at once to ask a family what it can draw.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { parley } from "@slint/core/textlayout/sharedparley";
/// ```
use i_slint_core::textlayout::sharedparley::parley;

/// The family the window draws with (`default-font-family` in `app_window.slint`).
const BUNDLED_FAMILY: &str = "Roboto Flex";

/// The file under the cache folder holding one remembered family name per line.
const REMEMBERED_FILE_NAME: &str = "font-families-that-draw-names.txt";

thread_local! {
    /// What:
    /// whether remembered families stand at the head of `SystemUi` now.
    /// Why:
    /// the first walk takes them away again,
    /// and every later one finds today's order already there.
    static REMEMBERED_FAMILIES_STAND_FIRST: std::cell::Cell<bool> =
        const { std::cell::Cell::new(false) };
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
/// the first picture then tries the families today's system order chose for the last visible names
/// before it walks every installed family.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function putRememberedFamiliesFirst(): void {
///   const collection = sharedCollection();
///   const ids = unique(readRememberedNames().map(n => collection.familyId(n)).filter(id => id !== undefined));
///   if (ids.length === 0) return;
///   collection.setGenericFamilies(GenericFamily.SystemUi, ids);
///   rememberedFamiliesStandFirst = true;
/// }
/// ```
pub fn put_remembered_families_first() {
    // What:     `collection` is a shared clone of the collection the window draws with.
    // Why:      `set_generic_families` through the clone changes Slint's measuring and drawing.
    let mut collection = slint::fontique_013::shared_collection();
    // What:     `ids` holds each installed family identifier once, in remembered order.
    // Why:      a family gone from the machine is left out, and a duplicate adds nothing.
    let mut ids: Vec<FamilyId> = Vec::new();
    for name in read_remembered_names() {
        // What:     `family_id` is the installed family's identifier, if the collection has it.
        // Why:      only installed families can be put into the generic list.
        if let Some(family_id) = collection.family_id(&name)
            && !ids.contains(&family_id)
        {
            ids.push(family_id);
        }
    }
    if ids.is_empty() {
        return;
    }
    collection.set_generic_families(GenericFamily::SystemUi, ids.into_iter());
    REMEMBERED_FAMILIES_STAND_FIRST.set(true);
}

/// What:
/// `fonts_for_normal_text` lists the fonts of one family the window asks for a name in normal weight:
/// every font as close to normal as the closest one,
/// and the one the family calls its default.
/// Why:
/// a family such as Noto Sans CJK has nine weights with the same characters,
/// and opening more of them than the window does would only cost time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function fontsForNormalText(family: FamilyInfo): FontInfo[]
/// ```
fn fonts_for_normal_text(family: &FamilyInfo) -> Vec<&FontInfo> {
    // What:     `normal` is width, style and weight of ordinary text.
    // Why:      the bold titles are a grade of the bundled font, so no name asks for another weight.
    let normal = Attributes::default();
    let mut fonts: Vec<&FontInfo> = Vec::new();
    // What:     `match_font` picks the font closest to those three; `true` lets a slanted one stand in for italics.
    // Why:      these are the values Slint's own question has.
    if let Some(closest) = family.match_font(normal.width, normal.style, normal.weight, true) {
        for font in family.fonts() {
            if font.width() == closest.width()
                && font.style() == closest.style()
                && font.weight() == closest.weight()
            {
                fonts.push(font);
            }
        }
    }
    if let Some(default) = family.default_font() {
        // What:     `std::ptr::eq` asks whether both are the same item in memory, as `===` does for objects in TS.
        // Why:      the default is often the closest one already.
        let mut is_listed: bool = false;
        for font in &fonts {
            is_listed = is_listed || std::ptr::eq(*font, default);
        }
        if !is_listed {
            fonts.push(default);
        }
    }
    return fonts;
}

/// What:
/// `without_what_the_family_draws` gives back those of `characters` no font of `family` has a glyph for.
/// `&mut SourceCache` is a borrow that may change:
/// font files that were opened are kept in it.
/// Why:
/// what one family cannot draw is asked of the next,
/// and a file opened here is open already when the window needs it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function withoutWhatTheFamilyDraws(family: FamilyInfo, sourceCache: SourceCache, characters: string[]): string[]
/// ```
fn without_what_the_family_draws(
    family: &FamilyInfo,
    source_cache: &mut SourceCache,
    characters: Vec<char>,
) -> Vec<char> {
    let mut left: Vec<char> = characters;
    for font in fonts_for_normal_text(family) {
        if left.is_empty() {
            return left;
        }
        // What:     `load` opens the font's file, or answers `None` when it cannot be read.
        // Why:      a broken font file is passed over, as Slint passes over it.
        let Some(data) = font.load(Some(source_cache)) else {
            continue;
        };
        // What:     `charmap` is the font's table from characters to glyph numbers.
        // Why:      it alone says what the font can draw.
        let Some(charmap) = font.charmap_index().charmap(data.as_ref()) else {
            continue;
        };
        let mut not_drawn: Vec<char> = Vec::new();
        for character in left {
            // What:     `matches!(…, Some(glyph) if glyph != 0)` is true for a glyph number that is not 0.
            // Why:      glyph 0 is the empty box a font shows for what it does not have.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const glyph = charmap.map(character); if (glyph === undefined || glyph === 0) notDrawn.push(character);
            // ```
            if !matches!(charmap.map(character), Some(glyph) if glyph != 0) {
                not_drawn.push(character);
            }
        }
        left = not_drawn;
    }
    return left;
}

/// What:
/// `remember_families_that_draw_texts` asks the system's order which family draws each
/// character of `texts` the bundled font lacks and writes those family names to the cache file.
/// Why:
/// the next start can put those families first and draw with the same fonts;
/// this runs after the first picture,
/// when nothing waits for it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function rememberFamiliesThatDrawTexts(texts: string[]): void {
///   if (rememberedFamiliesStandFirst) { collection.setGenericFamilies(GenericFamily.SystemUi, []); rememberedFamiliesStandFirst = false; }
///   let missing = withoutWhatTheFamilyDraws(bundledFamily, sourceCache, charactersOf(texts));
///   const isAsked = missing.length > 0;
///   const names: string[] = [];
///   for (const family of collection.genericFamilies(GenericFamily.SystemUi)) {
///     if (missing.length === 0) break;
///     const left = withoutWhatTheFamilyDraws(family, sourceCache, missing);
///     if (left.length < missing.length) names.push(family.name);
///     missing = left;
///   }
///   if (isAsked) writeRememberedNames(names);
/// }
/// ```
pub fn remember_families_that_draw_texts(texts: &[&str]) {
    // What:     `context` is a second handle to this thread's Slint context, or an error without a window.
    // Why:      it holds the fonts the window draws with.
    let context: SlintContext = match with_existing_context(SlintContext::clone) {
        Ok(context) => context,
        Err(error) => {
            tracing::debug!(%error, "no Slint font context, so no font families were remembered");
            return;
        }
    };
    // What:     `.borrow_mut()` takes the shared font context for changing until this function ends.
    //           `collection` lists the installed families, `source_cache` keeps opened font files.
    // Why:      asking for a family and opening its file both change them.
    let mut font_context = context.font_context().borrow_mut();
    let parley::FontContext {
        collection,
        source_cache,
    } = &mut font_context.inner;
    // What:     `.replace(false)` answers whether remembered families stood first and says they no longer do;
    //           an empty list for `SystemUi` leaves the system's own.
    // Why:      they have served the first picture. A sign they also hold, such as a star, is drawn by an earlier
    //           family today, and a name that is scrolled into view must look as it always did.
    if REMEMBERED_FAMILIES_STAND_FIRST.replace(false) {
        collection.set_generic_families(GenericFamily::SystemUi, std::iter::empty());
    }
    let mut missing: Vec<char> = Vec::new();
    for text in texts {
        for character in text.chars() {
            if !character.is_whitespace()
                && !character.is_control()
                && !missing.contains(&character)
            {
                missing.push(character);
            }
        }
    }
    // What:     `bundled` is the family of the font that comes with the player.
    // Why:      it is asked first for every name, so what it draws needs no other font.
    if let Some(bundled) = collection.family_by_name(BUNDLED_FAMILY) {
        missing = without_what_the_family_draws(&bundled, source_cache, missing);
    }
    // What:     `is_asked` is true when a visible name has a character the bundled font lacks.
    // Why:      names it draws alone say nothing about other scripts, so what was remembered stays.
    let is_asked: bool = !missing.is_empty();
    // What:     `order` is the system's own order of the families behind `SystemUi`.
    // Why:      the window asks them in this order, and the first that has a character draws it.
    let order: Vec<FamilyId> = collection
        .generic_families(GenericFamily::SystemUi)
        .collect();
    let mut names: Vec<String> = Vec::new();
    for family_id in order {
        if missing.is_empty() {
            break;
        }
        let Some(family) = collection.family(family_id) else {
            continue;
        };
        let count_before: usize = missing.len();
        missing = without_what_the_family_draws(&family, source_cache, missing);
        if missing.len() < count_before {
            names.push(family.name().to_owned());
        }
    }
    // An empty answer is written as well: on Windows and macOS the system finds such fonts on another way, and a family
    // that is gone must not be remembered for ever.
    if is_asked {
        write_remembered_names(&names);
    }
}

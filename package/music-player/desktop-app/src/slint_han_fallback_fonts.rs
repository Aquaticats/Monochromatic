//! Adds the installed Windows Chinese font families to Slint's fallback families for the Han script.
//!
//! What:
//! `families_to_add` selects the wanted family names that a font collection has,
//! and `append_installed_chinese_fallbacks` appends their identifiers after Slint's existing
//! fallback families for the Han script.
//! Why:
//! Slint asks Windows for one fallback family for all Han characters and gets a Japanese one,
//! which lacks simplified Chinese glyphs (slint-ui/slint#14829).
//! The Chinese families are added after Slint's own fallback families,
//! so Japanese,
//! Korean and traditional Chinese names keep the font they already use.

/// Import fontique's shared collection type,
/// fallback key,
/// family identifier and script type from Slint's unstable re-export.
/// What:
/// `fontique` is the font enumeration and fallback library that Slint and parley use.
/// `Collection` holds the installed and registered families,
/// `FallbackKey` names a script and optional locale whose fallback list we change,
/// `FamilyId` identifies one family inside that collection,
/// and `Script` identifies the writing system (`Hani` for Han characters).
/// Why:
/// the feature `unstable-fontique-012` exposes this exact fontique release from Slint,
/// so the change reaches the collection Slint draws with.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Collection, FallbackKey, FamilyId, Script } from "fontique";
/// ```
use slint::fontique_012::fontique::{
    Collection,
    FallbackKey,
    FamilyId,
    Script,
};

/// What:
/// `CHINESE_FONT_FAMILIES` names the Chinese font families to add,
/// in the order they are appended after Slint's existing Han fallback families.
/// Why:
/// Windows installs simplified Chinese text in Microsoft YaHei UI or Microsoft YaHei,
/// traditional Chinese in Microsoft JhengHei UI,
/// and a fallback Chinese face in SimSun;
/// appending them after Slint's families keeps Japanese,
/// Korean and traditional Chinese text on its current font.
pub const CHINESE_FONT_FAMILIES: [&str; 4] = [
    "Microsoft YaHei UI",
    "Microsoft YaHei",
    "Microsoft JhengHei UI",
    "SimSun",
];

/// What:
/// `families_to_add` returns the names in `wanted_families` that occur in `available_families`,
/// keeping the order of `wanted_families`.
/// Why:
/// a font family that is not installed must be left out silently,
/// and taking the families there are and the families wanted as arguments
/// lets any system test the selection without Windows fonts installed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function familiesToAdd(availableFamilies: string[], wantedFamilies: string[]): string[] {
///   return wantedFamilies.filter((name) => availableFamilies.includes(name));
/// }
/// ```
pub fn families_to_add(
    available_families: &[String],
    wanted_families: &[&str],
) -> Vec<String> {
    // What:
    // `chosen` collects the wanted names found in the available families, as owned strings.
    // Why:
    // `String` owns the returned names; the sibling `&str` would borrow `wanted_families`
    // and could not outlive this function when the caller keeps it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const chosen: string[] = [];
    // ```
    let mut chosen: Vec<String> = Vec::new();
    // What:
    // `for wanted_name in wanted_families` visits each wanted family name in its declared order.
    // Why:
    // the output order must match the wanted order so Microsoft YaHei UI is tried before older faces.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const wantedName of wantedFamilies) { ... }
    // ```
    for wanted_name in wanted_families {
        // What:
        // `is_present` is true when any available family name equals `wanted_name`.
        // Why:
        // only installed families have an identifier in the collection.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const isPresent = availableFamilies.some((availableName) => availableName === wantedName);
        // ```
        let is_present: bool = available_families
            .iter()
            .any(|available_name| return available_name.as_str() == *wanted_name);
        // What:
        // `if is_present` pushes an owned copy of the wanted name into `chosen`.
        // Why:
        // absent families are left out without any message.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (isPresent) chosen.push(wantedName);
        // ```
        if is_present {
            // What:
            // `(*wanted_name).to_owned()` makes an owned `String` from the borrowed name;
            // the sibling `.clone()` on `&str` would return another `&str` unless auto-deref picked `String`.
            // Why:
            // `chosen` owns its strings.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // chosen.push(wantedName);
            // ```
            chosen.push((*wanted_name).to_owned());
        }
    }
    // What:
    // `return chosen;` hands the owned list back to the caller.
    // Why:
    // the caller uses the selected families to resolve their identifiers.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return chosen;
    // ```
    return chosen;
}

/// What:
/// `append_installed_chinese_fallbacks` reads the family names in `collection`,
/// selects `wanted_families` that are installed,
/// and appends their identifiers after the collection's existing fallback families
/// for the `Hani` script.
/// Why:
/// Slint's `FontContext` shares this collection,
/// so setting the `Hani` fallback list changes both drawing and the deck's text measuring;
/// the existing families stay first so Japanese,
/// Korean and traditional Chinese keep their current font.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function appendInstalledChineseFallbacks(collection: Collection, wantedFamilies: string[]): string[] {
///   const available = [...collection.familyNames()];
///   const wantedPresent = familiesToAdd(available, wantedFamilies);
///   ...
/// }
/// ```
pub fn append_installed_chinese_fallbacks(
    collection: &mut Collection,
    wanted_families: &[&str],
) -> Vec<String> {
    // What:
    // `available_families` owns every family name in `collection`;
    // `collection.family_names()` returns an iterator borrowing the collection,
    // so collecting owned `String`s lets the later calls borrow `collection` mutably again.
    // Why:
    // the selection needs the names before the fallback list is read and changed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const availableFamilies = [...collection.familyNames()];
    // ```
    let available_families: Vec<String> = collection.family_names().map(str::to_owned).collect();
    // What:
    // `wanted_present` is the wanted families that `collection` actually has, in wanted order.
    // Why:
    // a family that is not installed is left out before the fallback list is touched.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const wantedPresent = familiesToAdd(availableFamilies, wantedFamilies);
    // ```
    let wanted_present: Vec<String> = families_to_add(&available_families, wanted_families);
    // What:
    // `if wanted_present.is_empty()` returns an empty `Vec` early.
    // Why:
    // a collection with none of the wanted families needs no fallback query or update.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (wantedPresent.length === 0) return [];
    // ```
    if wanted_present.is_empty() {
        return Vec::new();
    }
    // What:
    // `key` selects the default fallback list for the `Hani` script,
    // with `None` for the locale.
    // Why:
    // Slint asks parley for the `Hani` fallback with no locale in its shaping call,
    // so the default key is the list that drawing and measuring read.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const key = new FallbackKey(Script.fromBytes("Hani"), null);
    // ```
    let key: FallbackKey = FallbackKey::new(Script::from_bytes(*b"Hani"), None);
    // What:
    // `families` is a mutable list of the family identifiers Slint already falls back to for `Hani`;
    // `.collect()` turns the iterator into an owned `Vec`.
    // Why:
    // the wanted identifiers are appended to this list and the whole list is set back,
    // preserving the current font for Japanese,
    // Korean and traditional Chinese names.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const families: FamilyId[] = [...collection.fallbackFamilies(key)];
    // ```
    let mut families: Vec<FamilyId> = collection.fallback_families(key).collect();
    // What:
    // `added` holds the names that were actually appended, as owned strings.
    // Why:
    // the caller logs exactly what was added and nothing for families that were absent or already present.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const added: string[] = [];
    // ```
    let mut added: Vec<String> = Vec::new();
    // What:
    // `for family_name in wanted_present` visits each installed wanted family name.
    // Why:
    // each one is resolved to its identifier and appended once.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const familyName of wantedPresent) { ... }
    // ```
    for family_name in wanted_present {
        // What:
        // `let Some(family_id) = collection.family_id(&family_name) else { continue; }`
        // resolves the name to its collection identifier,
        // or skips the name when the collection has no such identifier
        // (`Option` is Rust's present-or-absent type; `Some` is the present variant and `None` the absent one).
        // Why:
        // only identifiers can be put in a fallback list;
        // the `continue` guards against a family name that disappeared between listing and lookup.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const familyId = collection.familyId(familyName);
        // if (familyId === undefined) continue;
        // ```
        let Some(family_id): Option<FamilyId> = collection.family_id(&family_name) else {
            continue;
        };
        // What:
        // `if families.contains(&family_id)` checks whether that identifier is already in the fallback list.
        // Why:
        // a family already present is not added a second time.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (families.includes(familyId)) continue;
        // ```
        if families.contains(&family_id) {
            continue;
        }
        // What:
        // `families.push(family_id)` appends the identifier to the end of the fallback list.
        // Why:
        // the Chinese font is tried only after Slint's existing Han fallback families.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // families.push(familyId);
        // ```
        families.push(family_id);
        // What:
        // `added.push(family_name)` records that this family name was appended.
        // Why:
        // the caller logs exactly these names.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // added.push(familyName);
        // ```
        added.push(family_name);
    }
    // What:
    // `if added.is_empty()` returns the empty list early.
    // Why:
    // when every installed wanted family was already in the list,
    // there is nothing new to set.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (added.length === 0) return added;
    // ```
    if added.is_empty() {
        return added;
    }
    // What:
    // `set_fallbacks(key, families.into_iter())` replaces the `Hani` fallback list with the combined list;
    // it returns `true` when fontique tracks that key.
    // Why:
    // `append_fallbacks` would not carry the system fallback family that `fallback_families` found,
    // because that family is stored outside the shared fallback map;
    // setting the whole list keeps that family first and adds the Chinese ones after it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const tracked = collection.setFallbacks(key, families);
    // ```
    let tracked: bool = collection.set_fallbacks(key, families.into_iter());
    // What:
    // `if !tracked` clears `added` and returns it empty.
    // Why:
    // the default `Hani` key is always tracked,
    // so this is a defensive guard that never fires;
    // if a future fontique removes the key,
    // the caller must not log families that were not set.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!tracked) return [];
    // ```
    if !tracked {
        return Vec::new();
    }
    // What:
    // `return added;` hands the appended family names back to the caller.
    // Why:
    // the caller logs the families that were appended.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return added;
    // ```
    return added;
}

/// Unit tests in `slint_han_fallback_fonts_tests.rs`,
/// pulled in at this point.
#[cfg(test)]
#[path = "slint_han_fallback_fonts_tests.rs"]
mod tests;

//! UniFFI surface of the shared folder rail model,
//! folding rule and letter-follow rule behind the `uniffi` feature.
//!
//! What:
//! `rail_indices_for` builds the rail's sections and cells in one call,
//! naming each folder only by its position in the input list,
//! `folded_latin_initial` exposes the accented-Latin folding rule,
//! and `rail_offset_showing_letters` exposes the letter-follow rule.
//! Why:
//! Android keeps its folder names in Kotlin,
//! so positions let it reuse those names instead of keeping a second copy across the boundary,
//! while the rail model,
//! folding and follow rule stay owned by one crate.

/// What:
/// `use crate::folder_rail::RailScript;` imports the writing-system enum UniFFI exports to Kotlin.
/// Why:
/// each FFI section carries the same script value the desktop model uses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { RailScript } from "./folder_rail";
/// ```
use crate::folder_rail::RailScript;

/// What:
/// `use crate::folder_rail::rail_indices_for;` brings the rail builder whose cells hold name positions.
/// Why:
/// the Android surface must not copy every folder name into Rust-owned records that stay in memory afterwards.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { railIndicesFor } from "./folder_rail";
/// ```
use crate::folder_rail::rail_indices_for as crate_rail_indices_for;

/// What:
/// `use crate::folder_rail::rail_indices_for_initials as crate_rail_indices_for_initials;` brings the compact
/// initial-character rail builder.
/// Why:
/// Kotlin sends one string of leading characters,
/// so the rail call copies no folder names and needs one boundary call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { railIndicesForInitials as crateRailIndicesForInitials } from "./folder_rail";
/// ```
use crate::folder_rail::rail_indices_for_initials as crate_rail_indices_for_initials;

/// What:
/// `use crate::latin_initial::folded_latin_initial as fold_latin_initial;` brings the folding rule under a
/// name that leaves this module's exported `folded_latin_initial` free for the text-taking wrapper.
/// Why:
/// the Kotlin caller hands over a whole name string and the wrapper reads its first character.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { foldedLatinInitial as foldLatinInitial } from "./latin_initial";
/// ```
use crate::latin_initial::folded_latin_initial as fold_latin_initial;

/// What:
/// `use crate::rail_follow::RailLetterPlace;` imports the record of one rail cell's drawn edges.
/// Why:
/// the Android follow call passes the same places the desktop passes to the shared rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { RailLetterPlace } from "./rail_follow";
/// ```
use crate::rail_follow::RailLetterPlace;

/// What:
/// `pub struct RailCellIndices { key, label, name_indices }` is one rail cell whose names are input positions.
/// Why:
/// UniFFI records cross the boundary by value,
/// so carrying packed positions instead of strings avoids keeping a second copy of every folder name in the generated
/// Kotlin objects.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RailCellIndices = { key: string; label: string; nameIndices: Uint8Array };
/// ```
#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct RailCellIndices {
    /// Unique key made from the script id and the label.
    pub key: String,
    /// Glyph shown on the rail button.
    pub label: String,
    /// Positions of the names in the caller's input list,
    ///  in library order,
    ///  each as four little-endian bytes.
    pub name_indices: Vec<u8>,
}

/// What:
/// `pub struct RailSectionIndices { script, label, cells }` is one writing-system section of position-based cells.
/// Why:
/// the Kotlin picker needs the section's script and label plus its ordered cells,
/// without the names crossing back a second time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RailSectionIndices = { script: RailScript; label: string; cells: RailCellIndices[] };
/// ```
#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct RailSectionIndices {
    /// Writing system this section represents.
    pub script: RailScript,
    /// Glyph shown as the section label.
    pub label: String,
    /// Cells of this section,
    ///  sorted by the shared Search root order of their labels.
    pub cells: Vec<RailCellIndices>,
}

/// What:
/// `fn shared_records(indexed: Vec<crate::folder_rail::RailSectionIndices>) -> Vec<RailSectionIndices>` copies the
/// crate's internal rail records into the UniFFI record types.
/// Why:
/// both exported builders return the same FFI shape,
/// so one mapping keeps their keys,
/// labels and name positions in step.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const sharedRecords = (indexed) => indexed.map((section) => ({
///   script: section.script, label: section.label,
///   cells: section.cells.map((cell) => ({ key: cell.key, label: cell.label, nameIndices: cell.nameIndices })),
/// }));
/// ```
fn shared_records(indexed: Vec<crate::folder_rail::RailSectionIndices>) -> Vec<RailSectionIndices> {
    // What:     `sections` is the vector of UniFFI records filled from `indexed` in section order.
    // Why:      the FFI records have public fields UniFFI can export, while the crate's internal records map directly.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const sections: RailSectionIndices[] = [];
    // ```
    let mut sections: Vec<RailSectionIndices> = Vec::with_capacity(indexed.len());
    for section in indexed {
        // What:     `cells` is the FFI record list for this section's cells, in the same sorted order.
        // Why:      each cell keeps its key, label and input positions for Kotlin to bind to its own names.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const cells: RailCellIndices[] = [];
        // ```
        let mut cells: Vec<RailCellIndices> = Vec::with_capacity(section.cells.len());
        for cell in section.cells {
            // What:     `encoded_indices` writes each `u32` name position as four little-endian bytes.
            // Why:      a byte array crosses UniFFI without boxing 10,000 unsigned integers into Kotlin objects.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const encodedIndices = new Uint8Array(cell.nameIndices.length * 4);
            // cell.nameIndices.forEach((value, i) => { /* write little-endian */ });
            // ```
            let mut encoded_indices: Vec<u8> = Vec::with_capacity(cell.name_indices.len() * 4);
            for index in cell.name_indices {
                encoded_indices.extend_from_slice(&index.to_le_bytes());
            }
            cells.push(RailCellIndices {
                key: cell.key,
                label: cell.label,
                name_indices: encoded_indices,
            });
        }
        // What:     `sections.push(...)` adds this section's record at the end of the section list.
        // Why:      the crate's rail built the sections in the fixed rail order.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // sections.push({ script: section.script, label: section.label, cells });
        // ```
        sections.push(RailSectionIndices {
            script: section.script,
            label: section.label,
            cells,
        });
    }
    // What:     `sections` is returned to the UniFFI scaffolding.
    // Why:      Kotlin receives every section and cell from this one call.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return sections;
    // ```
    return sections;
}

/// What:
/// `pub fn rail_indices_for(names: Vec<String>) -> Vec<RailSectionIndices>` builds the rail for Kotlin from names.
/// Why:
/// Android builds its folder rail from a list that can be long,
/// so one call computes every section and cell and returns only positions for the names it already holds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function railIndicesFor(names: string[]): RailSectionIndices[] {
///   return railIndicesForImpl(names).map(/* copy key, label and indices */);
/// }
/// ```
#[uniffi::export]
pub fn rail_indices_for(names: Vec<String>) -> Vec<RailSectionIndices> {
    // What:     `shared_records(crate_rail_indices_for(&names))` builds the crate rail and returns the FFI records.
    // Why:      one implementation builds the sections, cells, labels and their order for both apps.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return sharedRecords(railIndicesForImpl(names));
    // ```
    return shared_records(crate_rail_indices_for(&names));
}

/// What:
/// `pub fn rail_indices_for_initials(initials: String) -> Vec<RailSectionIndices>` builds the rail from one leading
/// character per folder name in one string.
/// Why:
/// Kotlin builds a 10,000-folder rail inside a frame budget,
/// so the long list crosses as one packed string of leading characters and carries only positions back;
/// the crate still decides each script and cell label.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function railIndicesForInitials(initials: string): RailSectionIndices[] {
///   return sharedRecords(railIndicesForInitialsImpl(initials));
/// }
/// ```
#[uniffi::export]
pub fn rail_indices_for_initials(initials: String) -> Vec<RailSectionIndices> {
    // What:     `shared_records(crate_rail_indices_for_initials(&initials))` builds the crate rail from packed
    //           leading characters and returns the FFI records.
    // Why:      one boundary call and one small string copy serve a whole folder list.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return sharedRecords(railIndicesForInitialsImpl(initials));
    // ```
    return shared_records(crate_rail_indices_for_initials(&initials));
}

/// What:
/// `pub fn folded_latin_initial(name: String) -> Option<String>` folds the first letter of `name` to its plain
/// Latin base letter when it has one.
/// Why:
/// Android's loose-track letter pages use the same D216 folding rule as the rail,
/// so the Kotlin copy of the rule can go;
/// taking the whole name avoids a temporary one-character string on the Kotlin side.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function foldedLatinInitial(name: string): string | null {
///   const first = [...name][0];
///   return first === undefined ? null : foldLatinInitial(first);
/// }
/// ```
#[uniffi::export]
pub fn folded_latin_initial(name: String) -> Option<String> {
    // What:     `name.chars().next()` reads the first Unicode scalar value, or `None` for an empty string.
    // Why:      the rail and letter pages file a name by its first character.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const first = [...name][0];
    // ```
    let first = name.chars().next();
    // What:     `.and_then(fold_latin_initial)` folds that character when present, keeping `None` for an empty name.
    // Why:      both the absent character and a letter with no plain base answer `None`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const base = first === undefined ? null : foldLatinInitial(first);
    // ```
    let base = first.and_then(fold_latin_initial);
    // What:     `.map(String::from)` wraps a folded character in an owned `String`, leaving `None` as `None`.
    // Why:      UniFFI carries Kotlin strings across as owned text, not Rust `char`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return base === null ? null : base;
    // ```
    return base.map(String::from);
}

/// What:
/// `pub fn rail_offset_showing_letters(...) -> i32` exposes the D206 letter-follow rule to Kotlin.
/// Why:
/// Android asks where the rail should scroll while a finger moves the names list,
/// and the same crate rule and table of cases decide both apps' answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function railOffsetShowingLetters(firstInView: number, lastInView: number,
///   places: RailLetterPlace[], railOffsetPx: number, railHeightPx: number): number {
///   return railOffsetShowingLettersImpl(firstInView, lastInView, places, railOffsetPx, railHeightPx);
/// }
/// ```
#[uniffi::export]
pub fn rail_offset_showing_letters(
    first_in_view: i32,
    last_in_view: i32,
    places: Vec<RailLetterPlace>,
    rail_offset_px: i32,
    rail_height_px: i32,
) -> i32 {
    // What:     The call delegates to the crate's one follow rule with the drawn places and rail offset.
    // Why:      UniFFI only wraps the existing rule, so the desktop and Android answers cannot drift.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return railOffsetShowingLettersImpl(firstInView, lastInView, places, railOffsetPx, railHeightPx);
    // ```
    return crate::rail_follow::rail_offset_showing_letters(
        first_in_view,
        last_in_view,
        &places,
        rail_offset_px,
        rail_height_px,
    );
}

/// What:
/// `#[cfg(test)] #[path = "uniffi_ffi_tests.rs"] mod tests;` declares the test-only sibling module.
/// Why:
/// the FFI wrappers' answers sit beside the surface without enlarging the production file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // uniffiFfi.unit.test.ts
/// ```
#[cfg(test)]
#[path = "uniffi_ffi_tests.rs"]
mod tests;

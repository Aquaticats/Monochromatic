//! What:
//!  The sentences rounds 10 and 11 print about a library's lift.
//! Why:
//!  A sentence names every fact that does not hold in reading order,
//!  and the counts are the plan's named places and the files still standing in the program crate.
//!  Captured from `package/git-policy/cli/bin/the-crate-split-rounds-left-the-sentence-a-librarys-line-prints.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! oneLibrarySentenceOf({ reading }); everyLibrarySentenceOf({ readings });
//! ```

/// Import the program package folder and manifest constants.
use crate::crate_loop_placement_data::{
    MANIFEST as PROGRAM_MANIFEST,
    PACKAGE as PACKAGE_FOLDER,
};
/// Import the core-rust folder constant.
use crate::source_layout_layout_block::CORE_RUST_FOLDER;
/// Import serialization for captured sentence inputs.
use serde::Serialize;

/// The page step 10 asks a lift to write beside its manifest.
const README_FILE: &str = "README.md";
/// The task file step 10 asks a lift to write beside its manifest.
const BUILD_FILE: &str = "BUILD";

/// What:
///  The facts of one library's lift that its line prints.
/// Why:
///  A sentence stands apart from the reading that fills it through these fields.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SentenceReading = {
///   library: string; manifest: string; packageSources: number; namedPlaces: number;
///   stillStanding: readonly string[]; lifted: boolean; why: readonly string[];
/// };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SentenceReading {
    /// The library's job name,
    /// which gives its package folder.
    pub library: String,
    /// The manifest's path as a reader opens it from the repository's top level.
    pub manifest: String,
    /// How many Rust sources the package holds under `package/<job>/core-rust`.
    pub package_sources: usize,
    /// How many rows of the plan's data name the library.
    pub named_places: usize,
    /// The files the placing gives it that still stand in the program crate.
    pub still_standing: Vec<String>,
    /// Whether every fact the reading asks holds.
    pub lifted: bool,
    /// One sentence for each fact that does not hold.
    pub why: Vec<String>,
}

/// How far one library's lift has come.
fn counts_sentence_of(reading: &SentenceReading) -> String {
    // The files the placing gives it that still stand in the program crate.
    let files_standing: usize = reading.still_standing.len();
    return format!(
        "{}: places {}, standing {}",
        reading.library, reading.named_places, files_standing
    );
}

/// What:
///  One library's line about its own lift.
/// Why:
///  The round that asks about one library prints every fact that does not hold.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// oneLibrarySentenceOf({ reading })
/// ```
pub fn one_library_sentence_of(reading: &SentenceReading) -> String {
    let counts: String = counts_sentence_of(reading);
    if !reading.lifted {
        // The facts that do not hold, as one sentence.
        let why: String = reading.why.join("; ");
        return format!(
            "{} does not read lifted: {}; files the placing gives it: {}",
            reading.library, why, counts
        );
    }
    return format!(
        "{} reads lifted: its manifest stands at {} with a {README_FILE} and a {BUILD_FILE} beside it, its package holds {} Rust sources of its own that name no crate of the program and owe their own library crates a path dependency pinned to one version, and none of the files the placing gives it stands in {PACKAGE_FOLDER}/src; files the placing gives it: {}",
        reading.library, reading.manifest, reading.package_sources, counts
    );
}

/// What:
///  Every library's line about their lifts.
/// Why:
///  The round that asks about all libraries names every one that does not read lifted.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// everyLibrarySentenceOf({ readings })
/// ```
pub fn every_library_sentence_of(readings: &[SentenceReading]) -> String {
    // Each library's counts sentence, joined in reading order.
    let counts: String = readings
        .iter()
        .map(|reading| return counts_sentence_of(reading))
        .collect::<Vec<String>>()
        .join("; ");
    // The readings that do not read lifted.
    let absent: Vec<&SentenceReading> = readings
        .iter()
        .filter(|reading| return !reading.lifted)
        .collect();
    if !absent.is_empty() {
        // Each absent library with the facts that do not hold for it.
        let named: String = absent
            .iter()
            .map(|reading| {
                return format!("{} ({})", reading.library, reading.why.join("; "));
            })
            .collect::<Vec<String>>()
            .join("; ");
        return format!(
            "{} of {} libraries do not read lifted: {}; files the placing gives each library: {}",
            absent.len(),
            readings.len(),
            named,
            counts
        );
    }
    // How many files the placing gives the libraries together still stand.
    let standing_now: usize = readings
        .iter()
        .map(|reading| return reading.still_standing.len())
        .sum();
    // The clause naming the files that still stand.
    let standing_clause: String = if standing_now == 0 {
        "none of the files the placing gives them stands".to_string()
    } else {
        format!("files the placing gives them that still stand: {standing_now}")
    };
    return format!(
        "every one of the {} libraries reads lifted: each holds a manifest under package/<job>/{CORE_RUST_FOLDER} with a {README_FILE} and a {BUILD_FILE} beside it, source of its own that names no crate of the program and holds a path dependency pinned to one version for each library crate its files name, {standing_clause} in {PACKAGE_FOLDER}/src, and {PROGRAM_MANIFEST} names every library a file of the program names; files the placing gives each library: {counts}",
        readings.len()
    );
}

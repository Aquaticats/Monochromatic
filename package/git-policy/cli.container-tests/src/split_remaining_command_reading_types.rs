//! What:
//!  The conversions between the shared reader records and the records
//!  the crate-split round readers take.
//! Why:
//!  The command reads the crate's sources once and hands the same walk to all
//!  thirteen rounds,
//!  while round eight and the placement readers keep their own record shapes.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // readEveryRound({ root }) passes one CrateSources to every round.
//! ```

/// Import the shared crate source record.
use crate::split_placement_inputs::{
    CrateSources,
    ReadReading,
    RoundReading,
};
/// Import the round eight reading record.
use crate::split_printed_manifest_names_round_eight::{
    RoundReading as RoundEightReading,
};
/// Import the repair placement source record.
use crate::source_layout_repair_placement::RepairCrateSources;
/// Import the ordered text map.
use std::collections::BTreeMap;

/// What:
///  Convert the shared crate source walk into round eight's source record.
/// Why:
///  Round eight reads the same files and texts but its record keys them by
///  path text rather than by `PathBuf`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // { files: files.map(String), sources: sources.map(String), texts: new Map(...) }
/// ```
pub fn repair_sources_of(sources: &CrateSources) -> RepairCrateSources {
    // Every file under `src`, as path text.
    let files: Vec<String> = sources
        .files
        .iter()
        .map(|path| return path.to_string_lossy().into_owned())
        .collect();
    // The Rust sources under `src`, as path text.
    let source_paths: Vec<String> = sources
        .sources
        .iter()
        .map(|path| return path.to_string_lossy().into_owned())
        .collect();
    // Each source's text, keyed by its path text.
    let mut texts: BTreeMap<String, String> = BTreeMap::new();
    for (path, text) in &sources.texts {
        let _ = texts.insert(path.to_string_lossy().into_owned(), text.clone());
    }
    return RepairCrateSources {
        files,
        sources: source_paths,
        texts,
    };
}

/// What:
///  Convert round eight's reading record into the shared round reading record.
/// Why:
///  Every other round and the command's line printer share one reading shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // The round records are one TypeScript type.
/// ```
pub fn shared_round_reading(reading: RoundEightReading) -> RoundReading {
    return RoundReading {
        number: reading.number as usize,
        round: reading.round,
        done: reading.done,
        read: ReadReading {
            count: reading.read.count,
            noun: reading.read.noun,
        },
        reason: reading.reason,
        tool_failure: reading.tool_failure,
    };
}

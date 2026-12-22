//! What:
//!  The conversion from a lifted library reading into the sentence fields
//!  rounds ten and eleven print.
//! Why:
//!  The sentence helper reads only the fields a line names,
//!  while the lift reading carries every path and dependency fact.
//!  One conversion keeps both rounds from copying those fields by hand.
//!  Captured from
//!  `package/git-policy/cli/bin/the-crate-split-rounds-left-the-sentence-a-librarys-line-prints.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // SentenceReading is the subset of LiftedLibraryReading the sentence reads.
//! ```

/// Import the lifted library reading record.
use crate::split_lifted_path_claims_types::LiftedLibraryReading;
/// Import the sentence input record.
use crate::split_lifted_crate_names_sentences::SentenceReading;

/// What:
///  The sentence fields of one lifted library reading.
/// Why:
///  Round ten prints one library's sentence and round eleven prints all of
///  them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function sentenceReadingOf(reading: LiftedLibraryReading): SentenceReading
/// ```
pub fn sentence_reading_of(reading: &LiftedLibraryReading) -> SentenceReading {
    return SentenceReading {
        library: reading.library.clone(),
        manifest: reading.manifest.clone(),
        package_sources: reading.package_sources,
        named_places: reading.named_places,
        still_standing: reading.still_standing.clone(),
        lifted: reading.lifted,
        why: reading.why.clone(),
    };
}

/// What:
///  The sentence fields of every lifted library reading.
/// Why:
///  Round eleven prints every library's line in the plan's lift order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function sentenceReadingsOf(readings: readonly LiftedLibraryReading[]): SentenceReading[]
/// ```
pub fn sentence_readings_of(readings: &[LiftedLibraryReading]) -> Vec<SentenceReading> {
    // The sentence records in reading order.
    let mut sentences: Vec<SentenceReading> = Vec::new();
    for reading in readings {
        sentences.push(sentence_reading_of(reading));
    }
    return sentences;
}

//! Reads everything a sound file says about itself from its header
//! and gives it as one ordered list of rows,
//! in the order of D188.
//!
//! The package reads the header once,
//! never decodes sound,
//! and lets both music player apps add what only they know through `KnownByTheApp`.

/// The chapters a file tells.
mod chapter_facts;

// The format readers all return the same typed facts for the app's ordering step.
mod aiff_info;
/// Decode captured reference results for regression tests only.
#[cfg(test)]
mod ffprobe_facts;
mod flac_info;
mod id3v1;
mod id3v2;
mod matroska;
mod mp4;
/// Builds the finished rows in D188 order.
mod ordering;
/// Gathers paired number rows.
mod pair_rows;
/// The text facts of pictures,
/// never their data.
mod picture_facts;
/// The public row and facts types.
mod public_types;
/// Gives well-known raw tag names their standard meanings.
mod raw_tag_meanings;
mod rear_tags;
mod vorbis_comments;

// Share the meaning of a text tag among all container readers.
mod ogg;
/// Reads the header,
/// tags,
/// pictures and chapters from a source.
mod reading;
/// Rows collected by label with duplicate values removed.
mod row_bag;
/// The table of standard tags placed in each section.
mod standard_tag_entry;
/// Standard tags placed in the comments part.
mod standard_tags_comments;
/// Standard tags placed in the file part.
mod standard_tags_file;
/// Standard tags placed in the written levels part.
mod standard_tags_levels;
/// Standard tags placed in the links part.
mod standard_tags_links;
/// Standard tags placed in the people part.
mod standard_tags_people;
/// Standard tags placed in the recording and file parts.
mod standard_tags_recording;
/// Standard tags placed in the release part.
mod standard_tags_release;
mod tag_dictionary;
/// Sorts tags into the row bags of their D188 sections.
mod tag_gathering;
mod tag_values;
/// The tags read from every metadata revision.
mod tags;
/// Walks WAV chunks before the probe for RIFF INFO and id3 tags.
mod wave_info;
/// The words and number formats shared by the package.
mod words;

/// Compare the stored metadata answers with the previous reader.
#[cfg(test)]
use ffprobe_facts::facts_from_ffprobe_json;
/// Re-export the row orderer.
pub use ordering::ordered_groups;
/// Re-export the public types both apps build on.
pub use public_types::AudioFileFacts;
/// Re-export the public group type.
pub use public_types::FactGroup;
/// Re-export the public row type.
pub use public_types::FactRow;
/// Re-export the app-known values type.
pub use public_types::KnownByTheApp;
/// Re-export the header reader.
pub use reading::read_facts;

/// The UniFFI surface the Android app binds to,
/// behind the `uniffi` feature.
#[cfg(feature = "uniffi")]
pub mod uniffi_ffi;

// What: `uniffi::setup_scaffolding!()` declares the crate's UniFFI namespace and buffer helpers.
// Why: The JNI backend reads the namespace and generated scaffolding from this crate's exports,
//      so the macro runs exactly when the surface is compiled.
//
// In TS you'd write (pseudocode):
// ```ts
// // No direct equivalent: the binding generator reads the module's exported metadata instead.
// ```
#[cfg(feature = "uniffi")]
uniffi::setup_scaffolding!();

/// Tests of FFmpeg answers turned into the package's facts.
#[cfg(test)]
#[path = "ffprobe_facts_tests.rs"]
mod ffprobe_facts_tests;
/// Tests over small invented sound files.
#[cfg(test)]
#[path = "file_fixtures_tests.rs"]
mod file_fixtures_tests;
/// Builders of invented MP4 and Matroska files for the tests.
#[cfg(test)]
mod invented_container_builders;
/// Builders of small invented sound files for the tests.
#[cfg(test)]
mod invented_file_builders;
/// Speed test over a file with a thousand tags.
#[cfg(test)]
#[path = "speed_tests.rs"]
mod speed_tests;
/// Tests of the package,
/// in the sidecar file `lib_tests.rs`.
#[cfg(test)]
#[path = "lib_tests.rs"]
mod tests;
/// Tests of WAV chunk walking and its read and seek counts.
#[cfg(test)]
#[path = "wave_tests.rs"]
mod wave_tests;

#[cfg(test)]
mod fixture_rows_tests;

#[cfg(test)]
mod tag_boundaries_tests;

#[cfg(test)]
mod file_access_tests;

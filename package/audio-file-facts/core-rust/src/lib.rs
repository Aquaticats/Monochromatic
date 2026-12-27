//! Reads everything a sound file says about itself from its header and gives it as one ordered
//! list of rows,
//! in the order of D188.
//!
//! The package reads the header once,
//! never decodes sound,
//! and lets both music player apps add what only they know through `KnownByTheApp`.

/// The words and number formats shared by the package.
mod words;
/// The public row and facts types.
mod public_types;
/// The tags read from every metadata revision.
mod tags;
/// The text facts of pictures,
/// never their data.
mod picture_facts;
/// The chapters a file tells.
mod chapter_facts;
/// The table of standard tags placed in each section.
mod standard_tag_entry;
/// Standard tags placed in the recording and file parts.
mod standard_tags_recording;
/// Standard tags placed in the file part.
mod standard_tags_file;
/// Standard tags placed in the people part.
mod standard_tags_people;
/// Standard tags placed in the release part.
mod standard_tags_release;
/// Standard tags placed in the written levels part.
mod standard_tags_levels;
/// Standard tags placed in the comments part.
mod standard_tags_comments;
/// Standard tags placed in the links part.
mod standard_tags_links;
/// Rows collected by label with duplicate values removed.
mod row_bag;
/// Sorts tags into the row bags of their D188 sections.
mod tag_gathering;
/// Reads the header,
/// tags,
/// pictures and chapters from a source.
mod reading;
/// Captures the header once and recovers WAV RIFF INFO tags.
mod wave_info;
/// Builds the finished rows in D188 order.
mod ordering;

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
/// Re-export the row orderer.
pub use ordering::ordered_groups;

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

/// Builders of small invented sound files for the tests.
#[cfg(test)]
mod invented_file_builders;
/// Builders of invented MP4 and Matroska files for the tests.
#[cfg(test)]
mod invented_container_builders;
/// Tests of the package,
/// in the sidecar file `lib_tests.rs`.
#[cfg(test)]
#[path = "lib_tests.rs"]
mod tests;
/// Tests over small invented sound files.
#[cfg(test)]
#[path = "file_fixtures_tests.rs"]
mod file_fixtures_tests;
/// Speed test over a file with a thousand tags.
#[cfg(test)]
#[path = "speed_tests.rs"]
mod speed_tests;

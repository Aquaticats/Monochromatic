//! What:
//!     The crate reads everything a sound file says about itself from its header,
//!     its tags,
//!     its pictures and its chapters,
//!     and gives it as one ordered list of rows in the order of D188.
//!     The package reads the header once and never decodes sound.
//!     Both music player apps add what only they know through `KnownByTheApp`.
//! Why:
//!     File details must show every fact without launching ffprobe or a decoder.
//!     One crate serves the desktop and Android dialogs,
//!     so both show the same labels,
//!     values and order for one file.
//!     The crate declares the public types and entry points both apps call.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export { orderedGroups } from './ordering.rs';
//! export { readFacts } from './reading.rs';
//! export type { AudioFileFacts, FactGroup, FactRow, KnownByTheApp } from './public_types.rs';
//! ```

/// What:
///     The `chapter_facts` module holds `ChapterFacts`,
///     one timed chapter with its start time and optional title.
/// Why:
///     Every format reader parses its own chapter layout into this one small record
///     so the ordering step can filter and sort chapters by a single rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import './chapter_facts.rs';
/// ```
mod chapter_facts;

/// What:
///     The `aiff_info` module walks AIFF and AIFF-C chunks by their declared extent.
///     It reads the common form description and can skip sound data while finding an embedded ID3 tag.
/// Why:
///     AIFF stores technical facts in COMM and may carry tags in an ID3 chunk after the sound,
///     and File details reads both without decoding audio.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import './aiff_info.rs';
/// ```
mod aiff_info;
/// What:
///     The `ffprobe_facts` module turns a captured ffprobe JSON answer into the same facts this package builds.
///     It is compiled only for tests,
///     where it compares stored reference answers with the current reader.
/// Why:
///     The previous File details reader used ffprobe,
///     and regression tests keep its answers available without launching any external program in production.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // test-only module: import './ffprobe_facts.rs';
/// ```
#[cfg(test)]
mod ffprobe_facts;
/// What:
///     The `flac_info` module reads FLAC metadata blocks,
///     including stream information,
///     cues,
///     Vorbis comments and pictures.
/// Why:
///     RFC 9639 sections 8.2 to 8.8 define those blocks,
///     and FLAC articulates duration and Vorbis comment fields that File details shows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import './flac_info.rs';
/// ```
mod flac_info;
/// What:
///     The `id3v1` module holds the shared ID3v1 numeric genre table and its lookup.
/// Why:
///     ID3v1,
///     iTunes `gnre` atoms and ID3v2 `TCON` frames all store the same numeric genre index,
///     and one table keeps their words equal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import './id3v1.rs';
/// ```
mod id3v1;
/// What:
///     The `id3v2` module reads ID3v2.2,
///     v2.3 and v2.4 tag framing and hands each frame payload to the field interpreter.
/// Why:
///     ID3v2 is the common tag format on MP3 files and can also sit inside WAVE or AIFF chunks,
///     so one checked framing reader serves several containers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import './id3v2.rs';
/// ```
mod id3v2;
/// What:
///     The `matroska` module reads Matroska and WebM headers,
///     tags,
///     chambers and track facts without reading cluster bodies.
/// Why:
///     RFC 9559 section 5 defines the identifiers and defaults,
///     and File details can describe a film or song from those headers alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import './matroska.rs';
/// ```
mod matroska;
/// What:
///     The `mp4` module reads MP4 boxes for the first sound track,
///     movie metadata lists,
///     pictures and chapters.
/// Why:
///     ISO base media metadata and tags are spread across nested boxes,
///     and the shared playback library supplies the box bounds and codec description this module follows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import './mp4.rs';
/// ```
mod mp4;
/// What:
///     The `ordering` module builds the finished rows and groups in D188 order.
/// Why:
///     Both apps ask for the same ordered groups,
///     and one ordering step keeps their section headings and row sequence identical.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import './ordering.rs';
/// ```
mod ordering;
/// What:
///     The `pair_rows` module gathers paired numbers such as Track and Disc with their totals.
/// Why:
///     A number and its total can arrive in separate tags,
///     so they are collected apart and joined into one row value later.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import './pair_rows.rs';
/// ```
mod pair_rows;
/// What:
///     The `picture_facts` module holds the text facts of one embedded picture without its pixel data.
/// Why:
///     File details shows a picture's kind,
///     format and size,
///     and every container reader can record those same fields without retaining artwork bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import './picture_facts.rs';
/// ```
mod picture_facts;
/// What:
///     The `public_types` module defines the row,
///     group and facts shapes both apps build their dialogs on.
/// Why:
///     These types cross the UniFFI boundary and define what the apps can read from one file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import './public_types.rs';
/// ```
mod public_types;
/// What:
///     The `raw_tag_meanings` module normalizes a raw tag key and asks the standard table what it means.
/// Why:
///     Raw keys arrive with different case and separators,
///     and one normalization keeps unknown tags and known meanings consistent for every format.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import './raw_tag_meanings.rs';
/// ```
mod raw_tag_meanings;
/// What:
///     The `rear_tags` module reads APEv2 fields before and after the sound and ID3v1 footers at the end.
/// Why:
///     Those tags sit outside the container,
///     and File details must read them in file order and give ID3v1 its low priority.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import './rear_tags.rs';
/// ```
mod rear_tags;
/// What:
///     The `vorbis_comments` module reads Vorbis comments shared by FLAC and Ogg,
///     including timed chapters and cover art.
/// Why:
///     Xiph Vorbis I section 5 and RFC 9639 section 8.8 define the fields,
///     and both containers use this one parser.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import './vorbis_comments.rs';
/// ```
mod vorbis_comments;

/// What:
///     The `ogg` module reads Ogg pages and preserves the container clock for File details.
/// Why:
///     The shared page reader checks identification,
///     comments and final granules,
///     and this module collects Vorbis comments and codec facts from an Ogg stream.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import './ogg.rs';
/// ```
mod ogg;
/// What:
///     The `reading` module dispatches a file by signature and reads its header,
///     tags,
///     pictures and chapters.
/// Why:
///     Both apps call its `read_facts` entry point,
///     which wraps the handle and chooses the container reader without decoding sound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import './reading.rs';
/// ```
mod reading;
/// What:
///     The `row_bag` module collects values by label and removes duplicate values.
/// Why:
///     Different tags can name the same row and carry equal or different values,
///     and one bag keeps the first value order and joins different values with a separator.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import './row_bag.rs';
/// ```
mod row_bag;
/// What:
///     The `standard_tag_entry` module turns one standard tag into the row File details shows.
/// Why:
///     It resolves a standard tag kind to its label,
///     section and formatted value through the one tag table.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import './standard_tag_entry.rs';
/// ```
mod standard_tag_entry;
/// What:
///     The `standard_tag_table` module holds the one table of standard tag kinds with their words,
///     groups and value rules.
/// Why:
///     Every lookup and every finished row reads this table,
///     so a tag kind's label and rules cannot drift between code paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import './standard_tag_table.rs';
/// ```
mod standard_tag_table;
/// What:
///     The `tag_gathering` module sorts tag records into the row bags of their D188 sections.
/// Why:
///     Tags from many formats and standards must land in the same groups,
///     and one gathering step applies ID3v1 priority and pairing rules uniformly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import './tag_gathering.rs';
/// ```
mod tag_gathering;
/// What:
///     The `tag_values` module defines the kinds and typed values of standard tags.
/// Why:
///     The standard tag table and tag records share these types for kinds and value shapes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import './tag_values.rs';
/// ```
mod tag_values;
/// What:
///     The `tags` module defines the tag record type and the bounded helpers that add records.
/// Why:
///     Every format reader builds the same record shape with the same record and text limits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import './tags.rs';
/// ```
mod tags;
/// What:
///     The `wave_info` module walks WAV chunks before the probe for RIFF INFO and ID3 tags.
/// Why:
///     The shared audio reader owns the WAVE format and clock,
///     while this module collects the informational chunks File details shows without crossing sample bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import './wave_info.rs';
/// ```
mod wave_info;
/// What:
///     The `words` module holds the words and number formats shared by the package.
/// Why:
///     Both apps show the same formatted sizes,
///     durations and bit rates,
///     and one place builds those words and cleans tag text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import './words.rs';
/// ```
mod words;

/// What:
///     Import the stored ffprobe conversion for the comparison tests.
///     `facts_from_ffprobe_json` turns a captured ffprobe answer into an `AudioFileFacts` value.
/// Why:
///     Tests compare the current reader's rows with the previous reader's captured answers,
///     so the conversion function must be reachable under the test build.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { factsFromFfprobeJson } from './ffprobe_facts.rs';
/// ```
#[cfg(test)]
use ffprobe_facts::facts_from_ffprobe_json;
/// What:
///     Re-export the row orderer `ordered_groups`.
///     It turns optional facts and the app-known values into the final D188 groups.
/// Why:
///     Both apps call this function directly,
///     and re-exporting it keeps the public path short without a wrapper module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { orderedGroups } from './ordering.rs';
/// ```
pub use ordering::ordered_groups;
/// What:
///     Re-export the public `AudioFileFacts` type that holds one read's result.
/// Why:
///     The apps pass this value from the reader to the orderer,
///     so it belongs at the crate's public surface.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export type { AudioFileFacts } from './public_types.rs';
/// ```
pub use public_types::AudioFileFacts;
/// What:
///     Re-export the public `FactGroup` type.
/// Why:
///     The apps build their dialogs from this group list,
///     so it belongs at the crate's public surface.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export type { FactGroup } from './public_types.rs';
/// ```
pub use public_types::FactGroup;
/// What:
///     Re-export the public `FactRow` type.
/// Why:
///     Each displayed fact is one row of this type,
///     and both apps read it directly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export type { FactRow } from './public_types.rs';
/// ```
pub use public_types::FactRow;
/// What:
///     Re-export the public `KnownByTheApp` type.
/// Why:
///     The apps supply file size,
///     dates and measured levels through this type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export type { KnownByTheApp } from './public_types.rs';
/// ```
pub use public_types::KnownByTheApp;
/// What:
///     Re-export the header reader `read_facts`.
/// Why:
///     It is the package's main entry point that both apps call with an open file handle.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { readFacts } from './reading.rs';
/// ```
pub use reading::read_facts;

/// What:
///     The `uniffi_ffi` module exposes the UniFFI surface the Android app binds to.
///     It is compiled only when the `uniffi` feature is on.
/// Why:
///     The Android app generates Kotlin bindings from this module and reads one file through its handle.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // native binding surface, absent from plain TypeScript builds.
/// ```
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

/// What:
///     The `ffprobe_facts_tests` module tests FFmpeg answers turned into the package's facts.
/// Why:
///     Captured ffprobe outputs must keep producing the same rows after refactors,
///     and the tests live in a sidecar file beside the code.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import './ffprobe_facts_tests.rs';
/// ```
#[cfg(test)]
#[path = "ffprobe_facts_tests.rs"]
mod ffprobe_facts_tests;
/// What:
///     The `file_fixtures_tests` module tests small invented sound files.
/// Why:
///     The tests cover FLAC,
///     WAV,
///     MP3 with three tag kinds,
///     MP4 and Matroska without depending on a real recording.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import './file_fixtures_tests.rs';
/// ```
#[cfg(test)]
#[path = "file_fixtures_tests.rs"]
mod file_fixtures_tests;
/// What:
///     The `invented_container_builders` module builds invented MP4 and Matroska files for tests.
/// Why:
///     The tests need exact control over box and element bytes,
///     and builders keep those fixtures readable and valid.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import './invented_container_builders.rs';
/// ```
#[cfg(test)]
mod invented_container_builders;
/// What:
///     The `invented_file_builders` module builds small invented sound files for tests.
/// Why:
///     Reading a file needs real header bytes,
///     and the builders produce them without checked-in binaries for every case.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import './invented_file_builders.rs';
/// ```
#[cfg(test)]
mod invented_file_builders;
/// What:
///     The `speed_tests` module tests a file with a thousand tags against reading alone in turns.
/// Why:
///     Ordering many unknown tags must stay within a bounded multiple of reading them,
///     which is the speed check D203 asks for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import './speed_tests.rs';
/// ```
#[cfg(test)]
#[path = "speed_tests.rs"]
mod speed_tests;
/// What:
///     The `tests` module holds the package's unit tests in the sidecar file `lib_tests.rs`.
/// Why:
///     The tests cover made-up tag lists and shared display words while the shipped modules stay focused.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import './lib_tests.rs';
/// ```
#[cfg(test)]
#[path = "lib_tests.rs"]
mod tests;
/// What:
///     The `wave_tests` module tests WAV chunk walking and its read and seek counts.
/// Why:
///     The WAV reader must stop before sample bytes,
///     and the tests pin its access counts and raw key meanings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import './wave_tests.rs';
/// ```
#[cfg(test)]
#[path = "wave_tests.rs"]
mod wave_tests;

/// What:
///     The `fixture_rows_tests` module checks that every captured fixture keeps every File details row.
/// Why:
///     The captured rows come from the previous reader,
///     and the regression test triggers when a fixture is added without its recorded rows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import './fixture_rows_tests.rs';
/// ```
#[cfg(test)]
mod fixture_rows_tests;

/// What:
///     The `tag_boundaries_tests` module tests tag text and number boundaries.
/// Why:
///     Malformed ID3 frames and oversized decompression must stay bounded without dropping later fields.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import './tag_boundaries_tests.rs';
/// ```
#[cfg(test)]
mod tag_boundaries_tests;

/// What:
///     The `file_access_tests` module tests how many reads and seeks the header reader makes.
/// Why:
///     Slow drives and Android content descriptors count backing requests,
///     and the tests keep the buffered reader inside the recorded budget.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import './file_access_tests.rs';
/// ```
#[cfg(test)]
mod file_access_tests;

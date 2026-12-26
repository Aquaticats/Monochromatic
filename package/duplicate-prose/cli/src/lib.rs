//! What:
//!     Library behind the `duplicate-prose` command:
//!     it reads the repository settings,
//!     lists tracked Markdown files,
//!     extracts passages
//!     and prints them as JSON Lines.
//! Why:
//!     Keeping the scan in a library lets integration tests and speed tests call the same code
//!     while the binary only parses arguments and reports errors.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // export { listPassages, passagesOfMarkdown, MINIMUM_PASSAGE_WORDS } from './scan.ts';
//! ```

/// Declare the module that asks `file-enforcer outputs` for generated whole-file paths.
/// What:
///     `mod generated_paths;` links `src/generated_paths.rs` into this crate as a private module.
/// Why:
///     The output-line parser is needed by the listing and tested through its own sidecar.
mod generated_paths;
/// Declare the module that runs the passage scan.
/// What:
///     `mod listing;` links `src/listing.rs` as a private module.
/// Why:
///     The scan needs settings,
/// generated paths,
/// tracked files and passage extraction together.
mod listing;
/// Declare the module that extracts passages from one Markdown document.
/// What:
///     `mod passages;` links `src/passages.rs` as a private module.
/// Why:
///     Both the listing and the speed tests extract passages from source text.
mod passages;
/// Declare the module that reads and checks the settings file.
/// What:
///     `mod settings;` links `src/settings.rs` as a private module.
/// Why:
///     The listing calls its loader,
/// matcher and pair validation.
mod settings;
/// Declare the module that lists tracked paths and recognizes Markdown files.
/// What:
///     `mod tracked_files;` links `src/tracked_files.rs` as a private module.
/// Why:
///     The listing reads only paths Git reports as tracked.
mod tracked_files;

/// Re-export the passage record for tests and library callers.
/// What:
///     `pub use` exposes an item from a private module at the crate root.
/// Why:
///     The speed test and unit tests build expected passages by name.
pub use listing::list_passages;
/// Re-export the named minimum word count.
/// What:
///     `pub use` makes the threshold constant part of the public API.
/// Why:
///     Tests and future comparison steps should use the one named setting instead of repeating 12.
pub use passages::MINIMUM_PASSAGE_WORDS;
/// Re-export the passage extractor and its record.
/// What:
///     `pub use` marks both items as public at the crate root.
/// Why:
///     Callers can extract passages from text without touching the file system.
pub use passages::{
    Passage,
    passages_of_markdown,
};

/// Declare the speed test of passage extraction.
/// What:
///     `mod passages_speed_tests;` compiles `src/passages_speed_tests.rs` only in tests on Unix,
///     where the helper's processor clock exists.
/// Why:
///     Every crate this repository builds has an automatic test of how fast its work is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // passages-speed.unit.test.ts
/// ```
#[cfg(all(test, unix))]
#[path = "passages_speed_tests.rs"]
mod passages_speed_tests;

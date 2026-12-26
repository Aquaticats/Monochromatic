//! What:
//!     Library behind the `duplicate-prose` command:
//!     it reads the repository settings,
//!     lists tracked Markdown files,
//!     extracts passages,
//!     prints them as JSON Lines
//!     and embeds them with Voyage into one SQLite file.
//! Why:
//!     Keeping the scan and embedding in a library lets integration tests and speed tests call the same code
//!     while the binary only parses arguments and reports errors.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // export { embedPassages, listPassages, passagesOfMarkdown, MINIMUM_PASSAGE_WORDS } from './scan.ts';
//! ```

/// Declare the module that embeds missing passage texts with Voyage.
/// What:
///     `mod embeddings;` links `src/embeddings.rs` into this crate as a private module.
/// Why:
///     The binary calls its entry point for the `embed` subcommand and tests time its per-passage work.
mod embeddings;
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
/// Declare the module that keeps vectors and request costs in SQLite.
/// What:
///     `mod vector_store;` links `src/vector_store.rs` into this crate as a private module.
/// Why:
///     The embedding command reads stored hashes and records each answer's vectors and cost through it.
mod vector_store;
/// Declare the module that owns Voyage's model,
/// price,
/// limits and HTTP client.
/// What:
///     `mod voyage_api;` links `src/voyage_api.rs` into this crate as a private module.
/// Why:
///     The embedding command needs the client and tests read the public retry constant and names.
mod voyage_api;

/// Re-export the embedding command entry point.
/// What:
///     `pub use` exposes the function from the private embeddings module at the crate root.
/// Why:
///     The binary and integration tests can run the command without process startup.
pub use embeddings::embed_passages;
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
/// Re-export the database names and schema version that tests and callers name directly.
/// What:
///     The hidden folder name,
/// database file name and schema version are public constants.
/// Why:
///     Integration tests create a newer database and inspect the file without repeating both strings.
pub use vector_store::{
    DATABASE_DIRECTORY,
    DATABASE_FILE_NAME,
    SCHEMA_VERSION,
};
/// Re-export the Voyage constants that tests and callers name directly.
/// What:
///     The API key variable,
/// endpoint override variable,
/// first retry wait,
/// model name and vector width are public constants.
/// Why:
///     Integration tests use the exact variable names and wait value rather than repeating literals.
pub use voyage_api::{
    VOYAGE_API_KEY_ENV,
    VOYAGE_ENDPOINT_ENV,
    VOYAGE_FIRST_RETRY_WAIT,
    VOYAGE_MODEL,
    VOYAGE_VECTOR_WIDTH,
};

/// Declare the speed test of the per-passage embedding preparation.
/// What:
///     `mod embeddings_speed_tests;` compiles `src/embeddings_speed_tests.rs` only in tests on Unix,
///     where the helper's processor clock exists.
/// Why:
///     Every crate this repository builds has an automatic test of how fast its work is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // embeddings-speed.unit.test.ts
/// ```
#[cfg(all(test, unix))]
#[path = "embeddings_speed_tests.rs"]
mod embeddings_speed_tests;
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

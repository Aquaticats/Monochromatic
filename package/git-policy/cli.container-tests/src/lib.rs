//! Git wrapper release checks,
//! test images and gate evidence.
//!
//! Uses the same process supervisor as the Git wrapper to run verification commands.
//! See the accepted comparison and removal protocol in
//! `doc/planning/git-policy-cli-typescript-to-rust.md`.

/// The two refusal classes and the stable TypeScript error names.
pub mod release_smoke_error;

/// Lexical absolute-path resolution shared by the release smoke modules.
pub mod release_smoke_paths;

/// Route outcomes,
/// their answer summary and bounded one-shot command starts.
pub mod release_smoke_running_a_command;

/// Option parsing for the release smoke command line.
pub mod release_smoke_arguments;

/// The three wrapper routes,
/// their checks and their verdicts.
pub mod release_smoke_checks;

/// Real tar archive extraction and executable discovery for release archives.
pub mod release_smoke_archive;

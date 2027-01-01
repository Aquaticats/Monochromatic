//! The real Git a control starts,
//! the stand-in that writes one line per start and then runs the real Git,
//! and the fixture repositories,
//! servers and programs a control needs.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // the_real_git_and_the_stand_ins_a_control_starts/index.ts: one `export * from './file'` per module below.
//! ```
/// A loopback HTTP server that serves `git http-backend`,
/// for the controls of a push over HTTP.
#[cfg(test)]
#[cfg(unix)]
pub(crate) mod smart_http_support;

/// Disposable fixtures shared by unit tests;
///  never part of the release executable.
#[cfg(test)]
pub(crate) mod git_fixtures_shared_by_the_controls;

/// The unit tests' own wrapper for the fixture root that takes any name;
/// never part of the release executable,
/// and never included by the binary controls' crate,
/// which has a fixture root of its own.
#[cfg(all(test, target_os = "linux"))]
pub(crate) use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::fixture_root_taking_any_name_of_unit_tests;

/// The controls of the fixture root that takes any name.
#[cfg(all(test, target_os = "linux"))]
#[path = "fixture_root_taking_any_name_of_unit_tests_tests.rs"]
mod fixture_root_taking_any_name_of_unit_tests_tests;

/// The variables that isolate a fixture's Git children from the person's configuration,
/// and the cache place a fixture's work records its facts in;
/// never part of the release executable.
#[cfg(test)]
pub(crate) use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::fixture_environment_naming_a_cache_place;

/// The controls of the parser a printed command is read with,
/// whose subject left this crate for the test-folders library in the crate split's round 10:
/// they read every awkward value back through a real shell with the quoting this crate's repair folder holds,
/// so they stay here and take a name that is no sidecar;
/// never part of the release executable.
#[cfg(test)]
#[path = "the_words_a_printed_command_holds_tests.rs"]
pub(crate) mod the_words_a_printed_command_holds_tests;

/// The controls of the one way a control copies a fixture's Git repository,
/// whose subject left this crate for the test-folders library in the crate split's round 10:
/// they build their repository through this crate's own Git fixture,
/// so they stay here and take a name
/// that is no sidecar;
/// never part of the release executable.
#[cfg(test)]
#[cfg(unix)]
#[path = "copying_a_fixture_repository_tests.rs"]
pub(crate) mod copying_a_fixture_repository_tests;

/// A Git stand-in that logs each start and runs the real Git;
///  never part of the release executable.
#[cfg(test)]
#[cfg(unix)]
pub(crate) mod recording_git;

/// The object name the host's own Git gives a byte string,
///  read through one bounded query,
///  for a control whose subject writes those names in process;
///  never part of the release executable.
#[cfg(test)]
#[cfg(unix)]
pub(crate) mod a_blob_name_the_host_git_gives;

/// The real `git-lfs` a control proves the upload against,
/// and what a control does in a run that has none;
/// never part of the release executable.
#[cfg(test)]
pub(crate) mod real_git_lfs_the_run_requires;

/// The controls of the decision above;
/// never part of the release executable.
#[cfg(test)]
#[path = "real_git_lfs_the_run_requires_tests.rs"]
pub(crate) mod real_git_lfs_the_run_requires_tests;

/// The three facts the test-folders library keeps as copies of this program's own,
/// held to the values they copy;
/// never part of the release executable,
/// and kept out of the binary controls' crate,
/// which names neither of the two readers.
#[cfg(test)]
pub(crate) mod the_copies_the_test_folders_library_keeps_tests;

/// The statements this program's test runs make about themselves,
/// read from this program's own environment and handed to the test-folders library;
/// never part of the release executable,
/// and included by path in the binary controls' crate,
/// which reads the same six names.
#[cfg(test)]
pub(crate) use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::the_statements_of_the_run;

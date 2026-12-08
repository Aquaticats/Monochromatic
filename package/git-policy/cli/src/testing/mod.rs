//! What:
//!  Test-only fixtures shared by many unit tests,
//!  never part of the release executable.
//! Why:
//!  Shared fixtures need one obvious home.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // testing/index.ts: one `export * from './file'` per module below.
//! ```

/// A loopback HTTP server that serves `git http-backend`,
/// for the controls of a push over HTTP.
#[cfg(test)]
#[cfg(unix)]
pub(crate) mod smart_http_support;

/// What:
///  The two variable names this program's run states a btrfs fixture root through,
///  and the one call a control that needs one makes.
/// Why:
///  The library that asks for a btrfs fixture root takes the names as a value,
///  so the program's side of that stands in a file of its own here,
///  beside the fixture root's name in the file above.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // the-btrfs-fixture-root-a-run-states.ts: btrfsFixture(name), BTRFS_ABSENT_ACKNOWLEDGED_VARIABLE
/// ```
#[cfg(test)]
#[cfg(unix)]
pub(crate) mod the_btrfs_fixture_root_a_run_states;

/// Disposable fixtures shared by unit tests;
///  never part of the release executable.
#[cfg(test)]
pub(crate) mod test_support;

/// A fixture's configuration file,
/// written with the mode the root modes' reader requires rather than the mode a shell's umask gives it;
///  never part of the release executable.
#[cfg(test)]
#[cfg(unix)]
pub(crate) mod a_fixture_configuration_only_this_account_may_write;

/// The pending journal a control writes so a folder at a freed name is shown to be a copy's leftovers;
///  never part of the release executable.
#[cfg(test)]
#[cfg(unix)]
#[path = "a_copy_journal_a_control_writes.rs"]
pub(crate) mod a_copy_journal_a_control_writes;

/// The arm a control hands a forwarded run or a removal when its subject is not what the arm does:
/// one that answers every question with no ending;
///  never part of the release executable.
#[cfg(test)]
pub(crate) mod an_arm_that_ends_nothing;

/// The unit tests' own wrapper for the fixture root that takes any name;
/// never part of the release executable,
/// and never included by the binary controls' crate,
/// which has a fixture root of its own.
#[cfg(all(test, target_os = "linux"))]
pub(crate) mod fixture_root_taking_any_name_of_unit_tests;

/// A mount table whose text a control writes,
///  for the rules that count mounted datasets;
///  never part of the release executable.
#[cfg(test)]
pub(crate) mod mounted_dataset_table;

/// Which folder a runtime directory stands in,
/// and the runtime directory built to a length inside it;
///  never part of the release executable.
#[cfg(test)]
pub(crate) mod runtime_directory_folders;

/// The owner of a process that really started and was then killed,
/// a fixture of the controls beside `test_support.rs`.
#[cfg(test)]
pub(crate) mod test_support_dead_copy_owner;

/// The configuration and attribute locations a content decision reads in a fixture;
/// never part of the release executable.
#[cfg(all(test, target_os = "linux"))]
pub(crate) mod fixture_content_decision;

/// The variables that isolate a fixture's Git children from the person's configuration,
/// and the cache place a fixture's work records its facts in;
/// never part of the release executable.
#[cfg(test)]
pub(crate) mod fixture_environment_naming_a_cache_place;

/// The controls of the parser a printed command is read with,
/// whose subject left this crate for the test-folders library in the crate split's round 10:
/// they read every awkward value back through a real shell with the quoting this crate's repair folder
/// holds,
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

/// A test body run in a child process of its own,
/// for a control whose state belongs to the whole process,
/// and the only process a test may set that state in;
/// never part of the release executable.
#[cfg(test)]
pub(crate) mod process_wide_state_child_test_support;

/// The journal socket one control binds to read back the entry a shipped call sends,
/// and the readers that turn one entry and one line of an act into their pairs;
/// never part of the release executable.
#[cfg(test)]
pub(crate) mod a_journal_socket_of_a_control;

/// A point where threads must all arrive,
/// for controls that prove work overlapped.
#[cfg(test)]
pub(crate) mod parallel_test_support;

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

/// The control that a build made without the `test-only-switches` feature reads none of the crate's test-only
/// variables;
/// never part of the release executable.
#[cfg(all(test, target_os = "linux"))]
#[path = "no_switch_is_read_without_its_feature_tests.rs"]
pub(crate) mod no_switch_is_read_without_its_feature_tests;

/// One binding record whose slot,
/// registration and pointer are a fixture's own paths,
/// and the publication that puts it under a fixture's Git common directory;
/// never part of the release executable.
#[cfg(test)]
pub(crate) mod fixture_zfs_binding_record;

/// One tmpfs mounted at a fixture slot,
/// and a standing-mount reader whose table names it as a clone's own mount;
/// never part of the release executable.
#[cfg(test)]
#[cfg(target_os = "linux")]
pub(crate) mod standing_slot_mounts;

/// The destruction plan's writer,
/// named once here for the plan helper both test targets include by `#[path]`:
/// that helper reaches these names through `super::`,
/// and the `native_binary` crate declares the same module over its own paths to them;
/// never part of the release executable,
/// which holds no test-only module to mark this one against.
pub(crate) mod the_destruction_plans_writer {
    pub(crate) use crate::worktree_clone_removal_proof_and_plan::plan_record::{
        PlanAttempt,
        PlanSnapshot,
    };
    pub(crate) use crate::worktree_clone_removal_proof_and_plan::plan_words::SnapshotOutcome;
}

/// The destruction plan a control plants,
/// published by the removal's own writer;
/// never part of the release executable,
/// and included by path in the binary controls' crate,
/// which cannot reach this one.
#[cfg(test)]
pub(crate) mod the_destruction_plan_a_control_plants;

/// The unit files the releases before this one left on a machine:
/// the folder they were written in
/// and the two names of the shared service,
/// as that release spelled them;
///  never part of the release executable,
///  and included by path in the binary controls' crate,
/// which cannot reach this one.
#[cfg(test)]
pub(crate) mod the_unit_files_an_earlier_release_left;

/// One line of a planted plan's own snapshot,
/// for the controls that plant a history of more than a first write;
/// never part of the release executable,
/// and kept out of the binary controls' crate,
/// which plants a removal's first write and no history.
#[cfg(test)]
pub(crate) mod a_planted_plans_snapshot_line;

/// The controls of the plan helper above;
/// never part of the release executable,
/// and kept out of the binary controls' crate,
/// which plants plans through the same helper.
#[cfg(test)]
#[path = "the_destruction_plan_a_control_plants_tests.rs"]
pub(crate) mod the_destruction_plan_a_control_plants_tests;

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
pub(crate) mod the_statements_of_the_run;

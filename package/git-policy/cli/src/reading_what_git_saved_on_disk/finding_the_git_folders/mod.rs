//! Finds the Git folder and the shared Git folder of a command without starting Git.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `disk_and_directory_facts.rs`:
//!   small file system and command line facts a layout read needs:
//!   owner,
//!   device,
//!   small file text,
//!   the `-C` directory.
//! - `environment_rules_of_repository_discovery.rs`:
//!   the rules about the environment of a Git command:
//!   which variables can move discovery,
//!   and the effective environment.
//! - `git_folder_roots.rs`:
//!   the Git directories a command works in,
//!   found without starting Git.
//! - `repo_read_object_format.rs`:
//!   the object name hash a repository's configuration selects,
//!   SHA-1 or SHA-256,
//!   and the name and length each one gives.
//! - `blob_name.rs`:
//!   the object name Git gives a blob made of some bytes,
//!   under the repository's object format.
//! - `repo_read_layout_git_entry_and_head.rs`:
//!   the `.git` entry a directory names,
//!   and the `HEAD` text a plain layout must hold.
//! - `repo_read_layout_repository_format.rs`:
//!   the repository format keys a layout read needs:
//!   the object format,
//!   whether `extensions.worktreeConfig` is on,
//!   and the configuration entries once the last `core.bare` has settled.
//! - `service_work_common_directory.rs`:
//!   the common Git directory a linked worktree's Git directory names,
//!   and whether it belongs to a repository with no main worktree.
//! - `the_switch_that_turns_the_answers_off.rs`:
//!   the environment switch that turns the in-process answers off,
//!   and the overlay entry a control writes to set it.
//! - `reusable_thread_for_a_bounded_location_read.rs`:
//!   one ceiling thread reused by the next location read when idle.
//! - `repository_location_without_git.rs`:
//!   in-process repository reads:
//!   the location,
//!   Git paths and object format found from the file system.
//! - `repository_git_path_inside_a_layout.rs`:
//!   the known paths inside a layout,
//!   and the link lookup that leaves an unanswered name to Git.
//! - `repository_location_for_a_forwarded_command.rs`:
//!   the location read for a command replaced by real Git,
//!   which starts no ceiling thread.
//! - `repo_read_layout_beside_a_pathspec_mode.rs`:
//!   the layout read beside an environment that sets a pathspec mode,
//!   which none of the four mode variables can move.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // finding_the_git_folders/index.ts: one `export * from './file'` per module below.
//! ```
/// The common Git directory a linked worktree's Git directory names,
/// and whether it belongs to a repository with no main worktree.
pub mod service_work_common_directory;

/// The environment switch that turns the in-process answers off,
/// and the overlay entry a control writes to set it.
pub mod the_switch_that_turns_the_answers_off;

/// The Git directories a command works in,
/// found without starting Git.
pub mod git_folder_roots;

/// The object name hash a repository's configuration selects,
/// SHA-1 or SHA-256,
/// and the name and length each one gives.
pub mod repo_read_object_format;

/// The object name Git gives a blob made of some bytes,
/// under the repository's object format.
pub(crate) mod blob_name;

/// The repository format keys a layout read needs:
/// the object format,
/// whether `extensions.worktreeConfig` is on,
/// and the configuration entries once the last `core.bare` has settled.
pub mod repo_read_layout_repository_format;

/// The `.git` entry a directory names,
/// and the `HEAD` text a plain layout must hold.
pub mod repo_read_layout_git_entry_and_head;

/// In-process repository reads:
/// the location,
/// Git paths and object format found from the file system.
/// One ceiling thread reused by the next location read when idle.
pub mod reusable_thread_for_a_bounded_location_read;

/// In-process repository reads:
/// the location,
/// Git paths and object format found from the file system.
pub mod repository_location_without_git;

/// The known paths inside a layout,
/// and the link lookup that leaves an unanswered name to Git.
pub mod repository_git_path_inside_a_layout;

/// The location read for a command replaced by real Git,
/// which starts no ceiling thread.
pub mod repository_location_for_a_forwarded_command;

/// The layout of a repository whose places Git already answered,
///  which the walk-up reader cannot find.
pub mod repo_read_layout_beside_a_pathspec_mode;

/// The rules about the environment of a Git command:
/// which variables can move discovery,
/// and the effective environment.
pub mod environment_rules_of_repository_discovery;

/// Small file system and command line facts a layout read needs:
/// owner,
/// device,
/// small file text,
/// the `-C` directory.
pub mod disk_and_directory_facts;

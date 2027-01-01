//! What:
//! Reads every segment value that is known when the prompt appears:
//! the folder,
//! Git's branch and operation in progress from Git's own files,
//! the user and host under Starship's conditions,
//! and the container or network-namespace marker.
//! Why:
//! These values need no child process,
//! so the prompt can draw them at once.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `the_machine_the_prompt_runs_on.rs`:
//!   the environment and file-tree root the readers inspect.
//! - `reading_the_user.rs`:
//!   the user name and its Starship conditions.
//! - `reading_the_host.rs`:
//!   the host name and its Starship SSH condition.
//! - `reading_the_user_and_host.rs`:
//!   the user and host values together.
//! - `reading_the_container_name.rs`:
//!   Starship's container marker names.
//! - `reading_the_network_namespace_name.rs`:
//!   Starship's network-namespace marker name without running `ip`.
//! - `reading_the_container_or_network_namespace_marker.rs`:
//!   the one container-or-namespace marker the design names.
//! - `checking_a_git_folder.rs`:
//!   checks that a folder has the files Git requires of a Git folder.
//! - `reading_a_gitfile.rs`:
//!   the folder named on a `.git` file's `gitdir:` line.
//! - `reading_the_ceiling_directories.rs`:
//!   the ancestor where Git's upward search stops.
//! - `finding_gits_folder.rs`:
//!   Git's folder discovery from `GIT_DIR` or upward `.git` files.
//! - `reading_the_branch_from_head.rs`:
//!   the branch or detached short id from `HEAD`.
//! - `what_operation_is_in_progress.rs`:
//!   the shapes of a Git operation in progress.
//! - `reading_the_operation_in_progress.rs`:
//!   reads Git's operation marker files as `git-prompt.sh` does.
//! - `the_segments_known_at_once.rs`:
//!   gathers every known-at-once value into one answer.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // reading_what_is_known_at_once/index.ts
//! export * from './the_machine_the_prompt_runs_on';
//! export * from './reading_the_user';
//! export * from './reading_the_host';
//! export * from './reading_the_user_and_host';
//! export * from './reading_the_container_name';
//! export * from './reading_the_network_namespace_name';
//! export * from './reading_the_container_or_network_namespace_marker';
//! export * from './checking_a_git_folder';
//! export * from './reading_a_gitfile';
//! export * from './reading_the_ceiling_directories';
//! export * from './finding_gits_folder';
//! export * from './reading_the_branch_from_head';
//! export * from './what_operation_is_in_progress';
//! export * from './reading_the_operation_in_progress';
//! export * from './the_segments_known_at_once';
//! ```

/// The environment and file-tree root that every reader uses.
pub mod the_machine_the_prompt_runs_on;

/// The user name and the conditions under which Starship shows it.
pub mod reading_the_user;

/// The host name and the condition under which Starship shows it.
pub mod reading_the_host;

/// The user and host values together.
pub mod reading_the_user_and_host;

/// The container name Starship detects.
pub mod reading_the_container_name;

/// The named network namespace Starship detects.
pub mod reading_the_network_namespace_name;

/// The one container-or-network-namespace marker the design names.
pub mod reading_the_container_or_network_namespace_marker;

/// Checks that a folder has the files Git requires of a Git folder.
pub mod checking_a_git_folder;

/// Reads the Git folder named on a `.git` file's `gitdir:` line.
pub mod reading_a_gitfile;

/// Finds the ceiling ancestor that stops Git's upward search.
pub mod reading_the_ceiling_directories;

/// Finds the Git folder the way Git does.
pub mod finding_gits_folder;

/// Reads the branch or detached short id from `HEAD`.
pub mod reading_the_branch_from_head;

/// The shapes of a Git operation in progress.
pub mod what_operation_is_in_progress;

/// Reads the Git operation in progress from marker files.
pub mod reading_the_operation_in_progress;

/// Gathers every segment value known at once.
pub mod the_segments_known_at_once;

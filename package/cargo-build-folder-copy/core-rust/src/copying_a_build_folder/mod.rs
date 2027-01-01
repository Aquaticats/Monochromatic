//! What:
//!  Copies one Cargo workspace's build folder from a source checkout into a new worktree,
//!  cleans the worktree's own crates out of the copy,
//!  and publishes the copy under the new worktree's build folder name.
//! Why:
//!  A new worktree's first Cargo build can reuse every dependency build the source checkout made,
//!  and must not reuse a unit of the worktree's own crates or a stale unit of anything else.
//!  One folder holds the door,
//!  the clone,
//!  the leave-out rules,
//!  the clean,
//!  the publish and the lock
//!  that clean must not write.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `tool_command_and_its_end.rs`:
//!   the command one tool run is asked for,
//!   the two bounds it runs under,
//!   how it ended,
//!   what it left,
//!   and the runner its caller hands in.
//! - `a_tools_ceiling_reason.rs`:
//!   the names of the tools and the reason one stopped at the ceiling.
//! - `what_pwsh_reads_differently_and_the_note_about_it.rs`:
//!   which characters pwsh takes for quotes,
//!   and the sentence a printed command gets that is not for pwsh.
//! - `shell_quotes.rs`:
//!   the one spelling of a path or a word inside a command a person reads.
//! - `clean_arguments.rs`:
//!   the arguments of the clean,
//!   and the command a person can run instead.
//! - `cargo_lock_names.rs`:
//!   the names a displaced lock's bytes are kept under.
//! - `cargo_lock_keeping_the_bytes.rs`:
//!   the copy that survives the clean,
//!   and the staging of the checked-out bytes beside them.
//! - `cargo_lock_never_replacing.rs`:
//!   putting the checked-out lock back without replacing a file nobody kept.
//! - `cargo_lock.rs`:
//!   the reading of `Cargo.lock` before a clean and its restoring afterwards.
//! - `the_names_a_filling_works_in.rs`:
//!   the names one filling of a workspace works in,
//!   the two variables a clean is given,
//!   and the marker that proves them this job's.
//! - `staged_state.rs`:
//!   the add's own move of the worktree's copied build state,
//!   under that marker.
//! - `packages_in_the_lock.rs`:
//!   the package names and name-version pairs a worktree's `Cargo.lock` lists.
//! - `unit_fingerprint.rs`:
//!   the fingerprint fields that identify a unit and those that make an older result unusable.
//! - `tree_clone_open_files.rs`:
//!   the share of the process open-file limit every tree clone holds together.
//! - `newest_unit_folders.rs`:
//!   the choice of the unit folders a filling leaves out for every profile and package.
//! - `what_the_clone_leaves_out.rs`:
//!   which folders of a source build directory a filling does not clone.
//! - `tree_clone_entries_and_places.rs`:
//!   what a walk of the source finds,
//!   what a clone made,
//!   and which places its steps take.
//! - `tree_clone_walk.rs`:
//!   the walk,
//!   the destination's directories,
//!   and the modes they take last.
//! - `tree_clone_cmake_cache.rs`:
//!   removing from a clone a CMake cache that names another folder.
//! - `tree_clone_placing.rs`:
//!   placing one entry of a clone and one slice of its entries.
//! - `tree_clone.rs`:
//!   cloning one directory tree with its modes,
//!   times and links.
//! - `what_a_filling_answers.rs`:
//!   what the filling of a build folder answers,
//!   and the words about a clean that stopped.
//! - `build_folder_filling.rs`:
//!   the clone,
//!   the clean and the publish of one workspace's build folder.
//! - `the_crate_door.rs`:
//!   the one function the crate opens with,
//!   and the manifest values it takes in.

/// The command one tool run is asked for,
/// the two bounds it runs under,
/// how it ended,
/// what it left,
/// and the runner a filling calls.
pub mod tool_command_and_its_end;

/// The names of the repair tools and the reason one stopped at the ceiling.
pub mod a_tools_ceiling_reason;

/// What pwsh reads differently in a printed command,
/// and the sentence about it.
pub mod what_pwsh_reads_differently_and_the_note_about_it;

/// Quoting of bytes printed inside a shell command for a person to run.
pub mod shell_quotes;

/// The arguments of the clean,
/// and the command a person can run instead.
pub mod clean_arguments;

/// The names under a worktree's Git directory that hold the bytes a clean displaced.
pub mod cargo_lock_names;

/// The copy that survives the clean,
/// and the staging of the checked-out bytes beside it.
pub mod cargo_lock_keeping_the_bytes;

/// Putting the checked-out lock back without replacing a file nobody kept.
pub mod cargo_lock_never_replacing;

/// The reading of `Cargo.lock` before a clean and its restoring afterwards.
pub mod cargo_lock;

/// The names one filling of a workspace works in,
/// the two variables a clean is given,
/// and the marker that proves them this job's.
pub mod the_names_a_filling_works_in;

/// The add's own move of the worktree's copied build state,
/// under that marker.
pub mod staged_state;

/// The package names and name-version pairs a worktree's `Cargo.lock` lists.
pub mod packages_in_the_lock;

/// The fingerprint fields that identify a unit and those that make an older result unusable.
pub mod unit_fingerprint;

/// The share of the process open-file limit every tree clone holds together.
pub mod tree_clone_open_files;

/// The choice of the unit folders a filling leaves out for every profile and package.
pub mod newest_unit_folders;

/// Which folders of a source build directory a filling does not clone,
/// because no build in the new worktree could use them.
pub mod what_the_clone_leaves_out;

/// What a walk of the source finds,
/// what a clone made,
/// and which places its steps take.
pub mod tree_clone_entries_and_places;

/// The walk,
/// the destination's directories,
/// and the modes they take last.
pub mod tree_clone_walk;

/// Removing from a clone a CMake cache that names another folder.
pub mod tree_clone_cmake_cache;

/// Placing one entry of a clone and one slice of its entries.
pub mod tree_clone_placing;

/// Cloning one directory tree with its modes,
/// times and links.
pub mod tree_clone;

/// What the filling of one build folder answers,
/// and the words about a clean that stopped.
pub mod what_a_filling_answers;

/// The clone,
/// the clean and the publish of one workspace's build folder.
pub mod build_folder_filling;

/// The door of the crate:
/// one function from the package's manifest in the source checkout and its manifest in the destination.
pub mod the_crate_door;

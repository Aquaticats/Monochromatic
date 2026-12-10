//! Judges and removes the reference lock files a killed Git left behind.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `identity_of_a_lock_file_when_judged.rs`:
//!   a file's identity at the moment it was judged,
//!   so the removal can tell it from a new file at the same path.
//! - `lock_birth_times.rs`:
//!   when a lock and its PID file were born,
//!   with the arm a control hides or coarsens.
//! - `stale_ref_lock_judge_environment.rs`:
//!   what one judgement reads of the machine it runs on:
//!   its boot time,
//!   what its process table shows,
//!   and the time a file carries.
//! - `stale_ref_lock_judge_words.rs`:
//!   the sentences an unproven verdict is reported in:
//!   what the pid file's number is now,
//!   why it proves nothing,
//!   and that the lock looks older than the boot.
//! - `stale_ref_lock_names.rs`:
//!   the names a lock and its pid file are written under,
//!   where the pid file sits,
//!   and the process number it names.
//! - `finding_reference_lock_files.rs`:
//!   which files below a Git directory are reference locks.
//! - `judging_one_reference_lock.rs`:
//!   how one reference lock is judged.
//! - `setting_aside_and_removing_a_stale_lock.rs`:
//!   removal of a proven stale lock with its companions.
//! - `clearing_all_stale_reference_locks.rs`:
//!   the reference locks a killed Git left behind:
//!   judged one by one,
//!   removed on a proof,
//!   otherwise described.
//! - `locks_a_stopped_git_may_leave.rs`:
//!   the lock files a stopped Git child leaves behind,
//!   found and removed once the child and what it started are gone.
//! - `stale_ref_lock_judge_staging.rs`:
//!   how the staging file `packed-refs.new` is judged when no lock stands beside it.
//! - `sweeping_the_locks_a_stopped_step_left.rs`:
//!   the lock files one watched Git step can leave,
//!   taken before the step starts and swept once a stop has ended it,
//!   as one value a caller outside this folder hands the watch.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // clearing_leftover_reference_locks/index.ts: one `export * from './file'` per module below.
//! ```
/// Controls for the lock files a stopped Git child must not leave behind.
#[cfg(test)]
mod git_stop_lock_tests;

/// The lock files a stopped Git child leaves behind,
/// found and removed once the child and what it started are gone.
pub mod locks_a_stopped_git_may_leave;

/// The reference locks a killed Git left behind:
/// judged one by one,
/// removed on a proof,
/// otherwise described.
pub mod clearing_all_stale_reference_locks;

/// The names a lock and its pid file are written under,
/// where the pid file sits,
/// and the process number it names.
pub mod stale_ref_lock_names;

/// Which files below a Git directory are reference locks.
pub mod finding_reference_lock_files;

/// A file's identity at the moment it was judged,
/// so the removal can tell it from a new file at the same path.
pub mod identity_of_a_lock_file_when_judged;

/// What one judgement reads of the machine it runs on:
/// its boot time,
/// what its process table shows,
/// and the time a file carries.
pub mod stale_ref_lock_judge_environment;

/// How one reference lock is judged.
pub mod judging_one_reference_lock;

/// The sentences an unproven verdict is reported in:
/// what the pid file's number is now,
/// why it proves nothing,
/// and that the lock looks older than the boot.
pub mod stale_ref_lock_judge_words;

/// How the staging file `packed-refs.new` is judged when no lock stands beside it.
pub mod stale_ref_lock_judge_staging;

/// Removal of a proven stale lock with its companions.
pub mod setting_aside_and_removing_a_stale_lock;

/// When a lock and its PID file were born,
/// with the arm a control hides or coarsens.
pub mod lock_birth_times;

/// Real Git processes killed with `SIGKILL` while they hold reference locks,
/// for the controls.
#[cfg(test)]
pub(crate) mod stale_ref_lock_killed_git;

/// The disposable repository a control builds so a real Git takes a reference lock in it,
/// for the controls.
#[cfg(test)]
pub(crate) mod stale_ref_lock_stage;

/// The lock files one watched Git step can leave,
/// taken before the step starts and swept once a stop has ended it,
/// as one value a caller outside this folder hands the watch.
pub mod sweeping_the_locks_a_stopped_step_left;

//! What:
//! The small file and process helpers every installer shares:
//! the artifact row this host installs from (`the_artifact_row_of_this_host`),
//! the failure a program that did not succeed becomes (`the_failure_a_run_becomes`),
//! a download checked against the lock's SHA-256 (`the_download_a_lock_checks`),
//! the archives an installer unpacks (`the_archive_an_installer_unpacks`),
//! the execute bit of what an archive placed (`the_execute_bits_of_unpacked_files`),
//! an atomic symlink (`the_atomic_symlink`),
//! and the name a link is held under while it is written (`the_temporary_link_of_an_installer`).
//! Why:
//! Each helper has one behaviour the installers rely on,
//! and one place to test it.
//! The work is one file per part,
//! named for what it holds,
//! and a caller imports from this file and never from a part.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // install-support.ts
//! export * from './install_support/the_artifact_row_of_this_host.ts';
//! export * from './install_support/the_failure_a_run_becomes.ts';
//! export * from './install_support/the_download_a_lock_checks.ts';
//! export * from './install_support/the_archive_an_installer_unpacks.ts';
//! export * from './install_support/the_execute_bits_of_unpacked_files.ts';
//! export * from './install_support/the_atomic_symlink.ts';
//! export * from './install_support/the_temporary_link_of_an_installer.ts';
//! ```

/// The one rename of a link write a build made for controls can refuse.
mod a_control_refuses_the_link_move;
/// The archive endings an installer recognises,
/// and the two ways this command unpacks one.
mod the_archive_an_installer_unpacks;
/// The artifact row of this host for a tool,
/// or the sentence naming the tool and the platform when the lock holds no such row.
mod the_artifact_row_of_this_host;
/// The one atomic link write every installer shares,
/// and the failure its rename answers with.
mod the_atomic_symlink;
/// The download every installer shares,
/// refused unless its SHA-256 equals the value the lock holds.
mod the_download_a_lock_checks;
/// How deep below an install directory a launcher is looked for,
/// the marking of one file executable,
/// and the walk that marks every launcher a row names.
mod the_execute_bits_of_unpacked_files;
/// The sentence a failed program's step becomes,
/// the run that turns an ended program into its own failure,
/// and the long sentence a question ended at its deadline becomes.
mod the_failure_a_run_becomes;
/// The controls that every step that sentence prints is one carried out on a fixture plan and lock.
#[cfg(test)]
mod the_steps_the_refusal_prints_tests;
/// The name a link is written under while its write is between its two steps,
/// and what that name says about the install that holds it.
mod the_temporary_link_of_an_installer;

/// Imports the refusal of a link move a control plants,
/// and the function that plants it.
#[cfg(test)]
pub(crate) use self::a_control_refuses_the_link_move::{
    HowOften,
    refusing_the_next_link_move,
};
/// Re-exports the archive endings,
/// and the two ways this command unpacks one.
pub use self::the_archive_an_installer_unpacks::{
    ARCHIVE_SUFFIXES,
    extract_archive,
    extract_conda,
};
/// Re-exports the artifact row of this host for a tool.
pub use self::the_artifact_row_of_this_host::artifact_for_host;
/// Re-exports the link write every installer shares.
pub use self::the_atomic_symlink::atomic_symlink;
/// Re-exports the download every installer shares.
pub use self::the_download_a_lock_checks::download_verified;
/// Re-exports the marking of a program executable,
/// and the walk that marks every launcher a row names.
pub use self::the_execute_bits_of_unpacked_files::{
    make_executable,
    restore_exec_bits,
};
/// Re-exports the three sentences a failed or an ended program becomes.
pub use self::the_failure_a_run_becomes::{
    failed_step,
    run_checked,
    the_deadline_failure,
};
/// Re-exports the name a held link carries,
/// the purpose its name records,
/// and the question the farm's rebuild asks of such a name.
pub(crate) use self::the_temporary_link_of_an_installer::{
    TEMPORARY_PURPOSE,
    liveness_of_the_installer,
    the_temporary_link_of,
};

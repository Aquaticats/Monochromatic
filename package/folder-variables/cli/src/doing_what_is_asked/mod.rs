//! What:
//! The things the program does:
//! put the hook into the shells,
//! apply variables and doctor.
//! Why:
//! The command line only reads the options and hands them over.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export * from './reading_the_setup';
//! export * from './offering_to_every_shell';
//! export * from './apply';
//! export * from './doctor';
//! ```

/// Loads the two files through the shared checks.
pub mod reading_the_setup;

/// Puts the hook into the shells or takes it out.
pub mod offering_to_every_shell;

/// Runs the hidden `apply` command the hooks call.
pub mod apply;

/// Runs `doctor`.
pub mod doctor;

/// Reads the record and writes the lines that change the environment.
pub mod the_record_in_apply;

//! What:
//! The library behind the `secret` program:
//! a folder for each part of the work.
//! Why:
//! Kept apart from `main.rs`,
//! so tests can call each part without starting a process.
//! Each folder uses only folders declared before it,
//! and the links in its `uses` folder say which.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // index.ts
//! export * from './keeping_secrets_in_files';
//! export * from './reading_the_rules';
//! export * from './making_stand_ins';
//! export * from './putting_secrets_into_requests';
//! ```

/// Keeps each secret in an encrypted file of its own,
/// so one can be read,
/// changed or removed without opening another.
pub mod keeping_secrets_in_files;

/// Reads the rules file and refuses mistakes in it,
/// so everything after it can rely on the rules.
pub mod reading_the_rules;

/// Makes the texts that programs get instead of secrets,
/// and recognises them again.
pub mod making_stand_ins;

/// Puts real values into a request in the place of stand-ins,
/// where the rules allow it.
pub mod putting_secrets_into_requests;

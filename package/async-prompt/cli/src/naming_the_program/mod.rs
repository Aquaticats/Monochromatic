//! What:
//! Names the program:
//! the one text a person types and a version line starts with.
//! Why:
//! Everything that prints the program's name reads it from this folder,
//! so the text is written once and cannot drift between places.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `program_name.rs`:
//!   the name as one fixed text.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // naming_the_program/index.ts
//! export * from './program_name';
//! ```

/// The name the program is called by.
pub mod program_name;

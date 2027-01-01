//! What:
//! Where everything is on this computer,
//! and whose it is.
//! Why:
//! The installation puts things in places,
//! and everything else has to find them there.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `a_person.rs`
//! - `where_everything_is.rs`
//! - `the_person_outside_a_user_namespace.rs`
//! - `the_folder_of_a_person.rs`
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // index.ts
//! export * from './a_person';
//! export * from './where_everything_is';
//! export * from './the_folder_of_a_person';
//! ```

/// One person who uses this computer.
pub mod a_person;

/// The paths of all files.
pub mod where_everything_is;

/// The number of the person outside a user namespace.
pub mod the_person_outside_a_user_namespace;

/// Opens the folder with the secrets of a person,
/// and makes sure that it is the right one.
pub mod the_folder_of_a_person;

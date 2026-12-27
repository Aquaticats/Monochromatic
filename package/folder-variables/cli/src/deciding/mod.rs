//! What:
//! Finds the files,
//! works out values and decides each project variable.
//! Why:
//! Both the hook's apply and doctor use the same decisions.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export * from './places_on_disk';
//! export * from './suggested_line';
//! export * from './working_out_values';
//! export * from './deciding_one_variable';
//! ```

/// Finds the nearest project file,
/// the allowed file and their real folders.
pub mod places_on_disk;

/// Builds the allowed line the person could paste.
pub mod suggested_line;

/// Inserts variables and the project folder into project values.
pub mod working_out_values;

/// Decides one variable against the allowed entries.
pub mod deciding_one_variable;

//! What:
//! The one name the program is called by.
//! Why:
//! The command line and the version line it prints both name the program,
//! so the name is written here once and both read it from here.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // naming_the_program/program_name.ts
//! export const PROGRAM_NAME = 'async-prompt';
//! ```

/// What:
/// `PROGRAM_NAME` is the name a person types to start the program,
/// as a borrowed text slice that lives for the whole run.
/// Its sibling `String` is a growable,
/// owned text buffer;
/// `&str` avoids allocating a buffer for a fixed literal.
/// Why:
/// The command line parser and the version line must name the program the same way,
/// and a second copy of the text could drift from this one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PROGRAM_NAME: string = 'async-prompt';
/// ```
pub const PROGRAM_NAME: &str = "async-prompt";

//! What:
//! Reads a value from the terminal without showing it.
//! Why:
//! The code lives in the package that runs the shell list,
//! which needs the same hidden keys.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export { Hidden, readAHiddenValue } from '@monochromatic-dev/putting-a-hook-into-every-shell-core-rust';
//! ```

/// What:
/// The terminal hiding and its reader.
/// Why:
/// `secret set` reads a value and the shell list reads keys with the same code.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { Hidden, readAHiddenValue } from '@monochromatic-dev/putting-a-hook-into-every-shell-core-rust';
/// ```
pub use monochromatic_putting_a_hook_into_every_shell::reading_a_hidden_value::{
    Hidden,
    read_a_hidden_value,
};

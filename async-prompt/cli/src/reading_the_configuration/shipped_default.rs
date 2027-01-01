//! What:
//! The configuration the program ships with.
//! Why:
//! A person writes only what they change,
//! and this is the base every file is merged onto.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export const SHIPPED_DEFAULT = readFileSync('./shipped_default.jsonc', 'utf8');
//! ```

/// What:
/// The shipped default configuration as JSONC text.
/// `include_str!` copies the file into the program while it is built,
/// so the running program reads no file beside the binary.
/// Why:
/// The default must be present before any person's file is read,
/// and keeping it in a `.jsonc` file lets the same reader check it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SHIPPED_DEFAULT: string = fs.readFileSync(new URL('./shipped_default.jsonc', import.meta.url), 'utf8');
/// ```
pub const SHIPPED_DEFAULT: &str = include_str!("shipped_default.jsonc");

/// What:
/// The name a notice uses for the shipped default.
/// Why:
/// A noticed mistake in the shipped default has to say where it came from,
/// and no real file holds it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SHIPPED_DEFAULT_NAME = '<shipped default>';
/// ```
pub const SHIPPED_DEFAULT_NAME: &str = "<shipped default>";

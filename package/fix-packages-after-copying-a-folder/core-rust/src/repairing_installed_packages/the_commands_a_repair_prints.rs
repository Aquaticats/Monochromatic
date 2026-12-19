//! What:
//!  The command a repair prints for a person to run by hand.
//! Why:
//!  A repair that cannot finish says what the person runs to finish it,
//!  and the words that say so are printed by more than one file:
//!  the toolchain repair and its install report the command in their findings,
//!  and the relink notice prints the same command for a relink given up on.
//!  The command therefore lives in a file of its own that both name,
//!  rather than in either one,
//!  so neither file uses the other to say one word.
//!  A checkout keeps the root `//:chromapm.install` target,
//!  so the command names that target and nothing else.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export const MANUAL_COMMAND = 'pants --no-pantsd export-codegen //:chromapm.install';
//! ```

/// What:
///  `MANUAL_COMMAND` is a name bound to a borrowed string literal:
///  `&str` is a read-only view of UTF-8 bytes baked into the binary,
///  and its sibling `String` would be an owned buffer on the heap.
/// Why:
///  The command is a fixed word this release prints,
///  so nothing here needs to grow or be freed.
/// Gotcha:
///  `&str` is not a character list:
///  it is a byte view that must be valid UTF-8.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MANUAL_COMMAND = "pants --no-pantsd export-codegen //:chromapm.install";
/// ```
pub const MANUAL_COMMAND: &str = "pants --no-pantsd export-codegen //:chromapm.install";

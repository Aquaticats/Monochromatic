//! The one place the name a person reads is written.

/// What:
///     `pub const APP_NAME: &str = "Music Player";` is the name shown to a person.
///     `&str` is a borrowed text baked into the binary;
///     its sibling `String` is an owned heap text.
/// Why:
///     The Windows version resource (read by `build.rs`),
///     notifications and media controls (through `identity.rs`)
///     all need the same words,
///     so this small file holds them once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const APP_NAME = "Music Player";
/// ```
pub const APP_NAME: &str = "Music Player";

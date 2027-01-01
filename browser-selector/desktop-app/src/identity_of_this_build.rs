//! The identity of this build of the picker's programs,
//! which the client puts first into each request and the server compares with its own.
//!
//! The library (which the server links) and the client's program each include this file,
//! so both read the one value the build script made:
//! `build.rs` hands every target of this package the same variable.

/// What:
///     The identity of this build,
///     as text built into the program.
///     `env!("...")` reads a variable while the program is compiled,
///     not while it runs;
///     the `!` marks a macro,
///     code that writes code.
///     `&str` is borrowed text,
///     the sibling of the owned `String`;
///     `pub const` is a fixed value other files may read.
/// Why:
///     `build.rs` makes it from the sources,
///     so the client and the server of one build send and expect the same text,
///     and two different builds do not.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const BUILD_ID: string = import.meta.env.BROWSER_SELECTOR_BUILD_ID;
/// ```
pub const BUILD_ID: &str = env!("BROWSER_SELECTOR_BUILD_ID");

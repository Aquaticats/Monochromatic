//! Desktop Text size setting:
//! the shared types and stored-field rule,
//! re-exported.

/// What:
/// Re-exports the shared Text size types,
/// their limits and their stored-field fallback from `play_session::text_size`.
/// Why:
/// the window,
/// the session record and the tests import these names from this module,
/// and the shared crate is their one definition.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { MAX_TEXT_SIZE_PX, MIN_TEXT_SIZE_PX, TextElement, TextSizes, sizeOrDefault } from "music-player/play-session/src/text_size";
/// ```
pub use play_session::text_size::{
    MAX_TEXT_SIZE_PX,
    MIN_TEXT_SIZE_PX,
    TextElement,
    TextSizes,
    size_or_default,
};

/// Tests of the shared Text size limits,
/// defaults and stored-field fallback,
/// in the sidecar file `text_size_tests.rs`.
#[cfg(test)]
#[path = "text_size_tests.rs"]
mod tests;

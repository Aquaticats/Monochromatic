//! Desktop Text size setting:
//! the shared types and stored-field rule,
//! re-exported.

pub use play_session::text_size::{
    MAX_TEXT_SIZE_PX,
    MIN_TEXT_SIZE_PX,
    TextElement,
    TextSizes,
    size_or_default,
};

#[cfg(test)]
#[path = "text_size_tests.rs"]
mod tests;

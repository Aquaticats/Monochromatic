// Monochromatic: keep only the errors reported by the Layer III decoder.
//! Dependency-free error type for the MP3 codec.
//!
use std::fmt;

/// Crate-wide result alias.
pub type Result<T> = std::result::Result<T, Error>;

/// Failures reported by the frame decoder.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Error {
    /// The input bytes were malformed for the expected format/codec.
    InvalidData(String),

    /// A requested capability exists in concept but isn't supported here.
    Unsupported(String),
}

impl Error {
    /// Convenience constructor for `InvalidData`.
    pub fn invalid(msg: impl Into<String>) -> Self {
        return Self::InvalidData(msg.into());
    }

    /// Convenience constructor for `Unsupported`.
    pub fn unsupported(msg: impl Into<String>) -> Self {
        return Self::Unsupported(msg.into());
    }
}

impl fmt::Display for Error {
    fn fmt(
        &self,
        f: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        match self {
            Self::InvalidData(msg) => return write!(f, "invalid data: {msg}"),
            Self::Unsupported(msg) => return write!(f, "unsupported: {msg}"),
        }
    }
}

impl std::error::Error for Error {}

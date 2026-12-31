//! Errors at the Android audio boundary.
//! Decoders return ordinary I/O errors,
//! preserving the original cause when a file disappears or a read is cancelled.

use std::{
    fmt,
    io,
};

#[derive(Debug)]
pub enum PlayerError {
    Io(io::Error),
    Unsupported(String),
    Audio(String),
}

impl fmt::Display for PlayerError {
    fn fmt(
        &self,
        formatter: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        return match self {
            Self::Io(cause) => write!(formatter, "i/o error: {cause}"),
            Self::Unsupported(message) => write!(formatter, "unsupported: {message}"),
            Self::Audio(message) => write!(formatter, "audio output error: {message}"),
        };
    }
}

impl std::error::Error for PlayerError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        return match self {
            Self::Io(cause) => Some(cause),
            _ => None,
        };
    }
}

impl From<io::Error> for PlayerError {
    fn from(error: io::Error) -> PlayerError {
        return Self::Io(error);
    }
}

impl PlayerError {
    /// What:
    /// Distinguish a lost drive from malformed audio or cancellation.
    /// Why:
    /// The worker must not treat an unsupported seek as media removal.
    /// In TypeScript,
    /// `return isIoError(error) && isDeviceFailure(error.code)`.
    pub(crate) fn is_failed_read(&self) -> bool {
        let Self::Io(error) = self else {
            return false;
        };
        return !matches!(
            error.kind(),
            io::ErrorKind::UnexpectedEof
                | io::ErrorKind::InvalidData
                | io::ErrorKind::InvalidInput
                | io::ErrorKind::Unsupported
                | io::ErrorKind::Interrupted
                | io::ErrorKind::WouldBlock
        );
    }

    pub(crate) fn no_audio_track() -> PlayerError {
        return Self::Unsupported("no audio track".to_string());
    }

    pub(crate) fn engine_worker_gone<SendFailure>(_failure: SendFailure) -> PlayerError {
        return Self::Unsupported("engine worker gone".to_string());
    }
}

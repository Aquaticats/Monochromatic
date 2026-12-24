//! The one warning of a poster,
//! the same on every system.

/// Imports the reason that is logged.
use crate::what_every_system_shares::notification_error::NotificationError;

/// Whether the one warning was already logged.
/// A desktop without notifications would otherwise warn on every report.
#[derive(Debug, Default)]
pub struct OneWarning {
    /// Set by the first failure that was warned about.
    warned: bool,
}

/// Methods of `OneWarning`.
impl OneWarning {
    /// Whether the warning was logged.
    pub fn warned(&self) -> bool {
        return self.warned;
    }

    /// Log the first failure as a warning and the later ones as debug lines.
    /// A system this crate cannot notify on yet is not warned about:
    /// nothing is wrong with the computer.
    /// `&'static str` is a text built into the program.
    pub fn failed(
        &mut self,
        what: &'static str,
        // `&` lends the error for the log line.
        error: &NotificationError,
    ) {
        // `*error ==` compares the value behind the reference.
        if self.warned || *error == NotificationError::NotBuilt {
            // `%error` writes the error as its readable text.
            tracing::debug!(error = %error, "{what}");
            return;
        }
        self.warned = true;
        tracing::warn!(error = %error, "{what}");
    }
}

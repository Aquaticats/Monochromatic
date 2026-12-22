//! What:
//!  The typed errors one slot-state guest driver run returns.
//! Why:
//!  The TypeScript driver throws either a plain `Error`,
//!  a `GuestDriverError` or a `NativeVerificationError`,
//!  and each captured refusal compares its class name beside its sentence.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! throw new Error('...');
//! throw new GuestDriverError('...');
//! throw new NativeVerificationError('...');
//! ```

use git_policy_cli_container_tests::guest_script_refusal::GuestScriptRefusal;
use git_policy_cli_container_tests::remote_prepare_verification_error::NativeVerificationError;
use std::fmt;

/// What:
///  One refusal of the slot-state driver with the TypeScript class name kept.
/// Why:
///  A person reads the class and sentence,
///  and tests compare both against the captured outcome records.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type DriverRefusal = { name: string; message: string };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CheckGuestSlotMoveError {
    /// A refusal a shared guest helper built,
    /// carrying `GuestDriverError` or plain `Error`.
    Refusal(GuestScriptRefusal),
    /// A snapshot copy refusal carrying `NativeVerificationError`.
    NativeVerification(NativeVerificationError),
}

impl CheckGuestSlotMoveError {
    /// What:
    ///  Build a plain `Error` with one sentence.
    /// Why:
    ///  Unknown steps and missing markers throw a plain `Error`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// throw new Error(message);
    /// ```
    pub fn plain(message: String) -> Self {
        return Self::Refusal(GuestScriptRefusal::plain(message));
    }

    /// What:
    ///  Build a `GuestDriverError` with one sentence.
    /// Why:
    ///  A refused guest step throws the named guest-driver class.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// throw new GuestDriverError(message);
    /// ```
    pub fn guest_driver(message: String) -> Self {
        return Self::Refusal(GuestScriptRefusal::guest_driver(message));
    }

    /// What:
    ///  The TypeScript error class name.
    /// Why:
    ///  Captured outcomes compare this name beside the sentence.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// error.name;
    /// ```
    pub fn name(&self) -> &'static str {
        return match self {
            Self::Refusal(refusal) => refusal.name(),
            Self::NativeVerification(error) => error.name(),
        };
    }

    /// What:
    ///  The refusal sentence.
    /// Why:
    ///  Captured outcomes and terminal output show this sentence.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// error.message;
    /// ```
    pub fn message(&self) -> &str {
        return match self {
            Self::Refusal(refusal) => refusal.message(),
            Self::NativeVerification(error) => error.message(),
        };
    }
}

impl From<GuestScriptRefusal> for CheckGuestSlotMoveError {
    fn from(refusal: GuestScriptRefusal) -> Self {
        return Self::Refusal(refusal);
    }
}

impl From<NativeVerificationError> for CheckGuestSlotMoveError {
    fn from(error: NativeVerificationError) -> Self {
        return Self::NativeVerification(error);
    }
}

impl fmt::Display for CheckGuestSlotMoveError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        return formatter.write_str(self.message());
    }
}

impl std::error::Error for CheckGuestSlotMoveError {}

/// Sidecar tests for the driver error records.
#[cfg(test)]
#[path = "check_guest_slot_move_error_tests.rs"]
mod tests;

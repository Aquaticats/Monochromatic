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

/// Import the shared script refusal record.
/// What:
///     `GuestScriptRefusal` keeps the original error class,
///     `GuestDriverError` or a plain `Error`,
///     beside the exact sentence a person reads.
/// Why:
///     The driver's `Refusal` variant wraps one and its constructors build one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// throw new GuestDriverError('mvm exec exited 1; see guest-crate-build.log');
/// ```
use git_policy_cli_container_tests::guest_script_refusal::GuestScriptRefusal;
/// Import the snapshot verification error record.
/// What:
///     `NativeVerificationError` keeps the `NativeVerificationError` class name beside the sentence a refused snapshot
///     copy states.
/// Why:
///     The driver's `NativeVerification` variant wraps one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// throw new NativeVerificationError('the snapshot copy refused ...');
/// ```
use git_policy_cli_container_tests::remote_prepare_verification_error::NativeVerificationError;
/// Import `fmt` for the display implementation.
/// What:
///     `fmt::Display` prints the error as its refusal sentence.
/// Why:
///     A failure printed through Rust's error formatting still shows the one sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// error.message;
/// ```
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
    Refusal(
        /// The shared refusal whose class name and sentence the driver prints.
        GuestScriptRefusal,
    ),
    /// A snapshot copy refusal carrying `NativeVerificationError`.
    NativeVerification(
        /// The verification error naming the refused snapshot copy.
        NativeVerificationError,
    ),
}

/// What:
///     `impl CheckGuestSlotMoveError` gives the error record its plain and guest-driver constructors
///     plus the `name` and `message` accessors the captured outcomes compare.
/// Why:
///     The driver builds refusals through the constructors and prints the class name and sentence through the accessors.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// new Error(message); new GuestDriverError(message); error.name; error.message;
/// ```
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

/// What:
///     `impl From<GuestScriptRefusal> for CheckGuestSlotMoveError` wraps a shared refusal in the `Refusal` variant.
/// Why:
///     The `?` operator converts every shared helper's refusal into the driver's error record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// return { name: refusal.name, message: refusal.message };
/// ```
impl From<GuestScriptRefusal> for CheckGuestSlotMoveError {
    /// Wrap the shared refusal in this driver's `Refusal` variant.
    fn from(refusal: GuestScriptRefusal) -> Self {
        return Self::Refusal(refusal);
    }
}

/// What:
///     `impl From<NativeVerificationError> for CheckGuestSlotMoveError` wraps a snapshot verification error in the
///     `NativeVerification` variant.
/// Why:
///     The snapshot copy's `?` answers the driver's error record directly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// return { name: error.name, message: error.message };
/// ```
impl From<NativeVerificationError> for CheckGuestSlotMoveError {
    /// Wrap the verification error in this driver's `NativeVerification` variant.
    fn from(error: NativeVerificationError) -> Self {
        return Self::NativeVerification(error);
    }
}

/// What:
///     `impl fmt::Display for CheckGuestSlotMoveError` prints the error as its refusal sentence.
/// Why:
///     Anyone who prints the error with `{}` shows the same sentence the driver prints itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// error.message;
/// ```
impl fmt::Display for CheckGuestSlotMoveError {
    /// Write the refusal sentence.
    fn fmt(
        &self,
        formatter: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        return formatter.write_str(self.message());
    }
}

/// What:
///     `impl std::error::Error for CheckGuestSlotMoveError` marks the record as a standard library error.
/// Why:
///     Callers can box it as `Box<dyn Error>` or print it through the error trait.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class CheckGuestSlotMoveError extends Error {}
/// ```
impl std::error::Error for CheckGuestSlotMoveError {}

/// Sidecar tests for the driver error records.
#[cfg(test)]
#[path = "check_guest_slot_move_error_tests.rs"]
mod tests;

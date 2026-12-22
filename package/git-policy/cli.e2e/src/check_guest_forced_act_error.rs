//! Typed failures of the forced-act guest driver.
//!
//! What:
//!  One error record with the JavaScript error class name and the sentence a
//!  person reads,
//!  covering `GuestDriverError`,
//!  plain `Error` and the snapshot
//!  `NativeVerificationError` class.
//! Why:
//!  The captured TypeScript cases compare both the error name and its message,
//!  while the shared guest helpers return `GuestScriptRefusal`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! class GuestDriverError extends Error { name = 'GuestDriverError'; }
//! throw new Error(message);
//! ```

use git_policy_cli_container_tests::guest_script_refusal::GuestScriptRefusal;
use std::fmt;

/// What:
///  One failure of the forced-act guest driver:
///  `name: &'static str` is the JavaScript error class name baked into the
///  binary (sibling `String` would allocate for a fixed class),
///  and `message: String` owns the sentence (sibling `&str` would borrow a
///  temporary).
/// Why:
///  The CLI prints `name: message` to standard error,
///  matching the captured
///  rejection fixtures.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ForcedActError = { name: string; message: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CheckGuestForcedActError {
    /// The JavaScript error class name this failure stands for.
    name: &'static str,
    /// The sentence a person reads.
    message: String,
}

impl CheckGuestForcedActError {
    /// What:
    ///  Build a `GuestDriverError` failure.
    /// Why:
    ///  Guest step helpers throw `GuestDriverError` for a refusal a person acts
    ///  on.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// new GuestDriverError(message);
    /// ```
    pub fn guest_driver(message: String) -> Self {
        return Self {
            name: "GuestDriverError",
            message,
        };
    }

    /// What:
    ///  Build a plain `Error` failure.
    /// Why:
    ///  Marker checks and JavaScript filesystem refusals throw `Error`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// new Error(message);
    /// ```
    pub fn plain(message: String) -> Self {
        return Self {
            name: "Error",
            message,
        };
    }

    /// What:
    ///  Build a failure with an explicit class name.
    /// Why:
    ///  The shared snapshot copy reports `NativeVerificationError`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// class NativeVerificationError extends Error {}
    /// ```
    pub fn named(
        name: &'static str,
        message: String,
    ) -> Self {
        return Self {
            name,
            message,
        };
    }

    /// What:
    ///  The JavaScript error class name.
    /// Why:
    ///  Fixtures compare `error.name`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// error.name;
    /// ```
    pub fn name(&self) -> &'static str {
        return self.name;
    }

    /// What:
    ///  The failure sentence.
    /// Why:
    ///  Fixtures compare `error.message` and the CLI prints it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// error.message;
    /// ```
    pub fn message(&self) -> &str {
        return self.message.as_str();
    }

    /// What:
    ///  Build a failure from one shared guest script refusal.
    /// Why:
    ///  Shared guest helpers already carry the TypeScript class name and
    ///  sentence.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return caught;
    /// ```
    pub fn from_refusal(refusal: GuestScriptRefusal) -> Self {
        let name: &'static str = if refusal.name() == "GuestDriverError" {
            "GuestDriverError"
        } else {
            "Error"
        };
        return Self {
            name,
            message: refusal.message().to_owned(),
        };
    }

    /// What:
    ///  Convert this failure back to one shared guest script refusal.
    /// Why:
    ///  The shared whole-run lifecycle carries `GuestScriptRefusal`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return caught;
    /// ```
    pub fn into_refusal(self) -> GuestScriptRefusal {
        if self.name == "GuestDriverError" {
            return GuestScriptRefusal::guest_driver(self.message);
        }
        return GuestScriptRefusal::plain(self.message);
    }
}

impl From<GuestScriptRefusal> for CheckGuestForcedActError {
    /// Convert a shared refusal into the recorded error shape.
    fn from(refusal: GuestScriptRefusal) -> Self {
        return CheckGuestForcedActError::from_refusal(refusal);
    }
}

impl fmt::Display for CheckGuestForcedActError {
    /// Print the class name and sentence as JavaScript `String(error)` does.
    fn fmt(
        &self,
        formatter: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        return write!(formatter, "{}: {}", self.name, self.message);
    }
}

impl std::error::Error for CheckGuestForcedActError {}

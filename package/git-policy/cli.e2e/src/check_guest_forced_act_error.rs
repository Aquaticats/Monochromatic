//! Typed failures of the forced-act guest driver.
//!
//! What:
//!  One error record with the JavaScript error class name and the sentence a person reads,
//!  covering `GuestDriverError`,
//!  plain `Error` and the snapshot `NativeVerificationError` class.
//! Why:
//!  The captured TypeScript cases compare both the error name and its message,
//!  while the shared guest helpers return `GuestScriptRefusal`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! class GuestDriverError extends Error { name = 'GuestDriverError'; }
//! throw new Error(message);
//! ```

/// Import the shared guest refusal this error converts to and from.
/// What:
///     `GuestScriptRefusal` keeps the original error class,
///     `GuestDriverError` or a plain `Error`,
///     beside the exact sentence a person reads.
/// Why:
///     The shared whole-run lifecycle carries that type,
///     so `from_refusal` and `into_refusal`,
/// and the `From` impl,
/// convert between the two shapes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GuestScriptRefusal } from './mvm-guest-error.ts';
/// ```
use git_policy_cli_container_tests::guest_script_refusal::GuestScriptRefusal;
/// Import the display-formatting trait and its formatter.
/// What:
///     `fmt` is the standard library's display-formatting trait,
///     whose `fmt` method receives a `Formatter` and writes the text into it;
///     implementing it is what lets `{}` print a value.
/// Why:
///     The failure implements it so its class name and sentence print as one `name: message` line,
///     as JavaScript's `String(error)` does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// `${error.name}: ${error.message}`;
/// ```
use std::fmt;

/// What:
///  One failure of the forced-act guest driver:
///  `name: &'static str` is the JavaScript error class name baked into the
///  binary (sibling `String` would allocate for a fixed class),
///  and `message: String` owns the sentence (sibling `&str` would borrow a temporary).
/// Why:
///  The CLI prints `name: message` to standard error,
///  matching the captured rejection fixtures.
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

/// What:
///     `impl CheckGuestForcedActError` gives the error record its constructors and readers:
///     `guest_driver` and `plain` build the two captured classes,
///     `named` builds one with an explicit class name,
///     `name` and `message` read the two parts,
///     and `from_refusal` and `into_refusal` convert to and from the shared refusal type.
/// Why:
///     The captured TypeScript cases compare both the class name and the message,
///     so one record carries both and every refusal path builds it one of these ways.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class CheckGuestForcedActError extends Error { static guestDriver(...) {} static plain(...) {} }
/// ```
impl CheckGuestForcedActError {
    /// What:
    ///  Build a `GuestDriverError` failure.
    /// Why:
    ///  Guest step helpers throw `GuestDriverError` for a refusal a person acts on.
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
    ///  Shared guest helpers already carry the TypeScript class name and sentence.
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

/// What:
///     `impl From<GuestScriptRefusal> for CheckGuestForcedActError` lets `?` turn the shared refusal into this driver's
///     error record.
/// Why:
///     The shared guest helpers return `GuestScriptRefusal`,
///     and the driver's signatures return `CheckGuestForcedActError`,
///     so one conversion lets every shared call be followed by `?` without a manual map.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// try { await sharedHelper(); } catch (error) { throw CheckGuestForcedActError.fromRefusal(error); }
/// ```
impl From<GuestScriptRefusal> for CheckGuestForcedActError {
    /// Convert a shared refusal into the recorded error shape.
    fn from(refusal: GuestScriptRefusal) -> Self {
        return CheckGuestForcedActError::from_refusal(refusal);
    }
}

/// What:
///     `impl fmt::Display for CheckGuestForcedActError` prints the error as `<class>: <sentence>`.
/// Why:
///     The CLI prints that form to standard error,
///     matching the captured rejection fixtures.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// `${error.name}: ${error.message}`;
/// ```
impl fmt::Display for CheckGuestForcedActError {
    /// Print the class name and sentence as JavaScript `String(error)` does.
    fn fmt(
        &self,
        formatter: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        return write!(formatter, "{}: {}", self.name, self.message);
    }
}

/// What:
///     `impl std::error::Error for CheckGuestForcedActError` marks the record as a standard error.
/// Why:
///     That lets a caller hold it as `Box<dyn Error>` or return it from the binary's entry point.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Error.captureStackTrace(error);
/// ```
impl std::error::Error for CheckGuestForcedActError {}

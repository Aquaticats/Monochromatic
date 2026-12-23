//! What:
//!  Typed refusals the guest script modules build for a person to read.
//! Why:
//!  The TypeScript modules throw either `GuestDriverError` or a plain `Error`;
//!  a refusal keeps that class name beside its exact sentence so a port can test both without catching strings.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! class GuestDriverError extends Error { override name = 'GuestDriverError'; }
//! throw new Error(message);
//! ```

/// Import the formatting module:
/// the `Display` impl below writes the refusal sentence through a `Formatter`.
use std::fmt;

/// Which error class a refusal stands for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type GuestScriptErrorClass = 'GuestDriverError' | 'Error';
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GuestScriptRefusalKind {
    /// The guest driver error class.
    GuestDriverError,
    /// A plain error class.
    PlainError,
}

/// One refusal from a guest script helper.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface GuestScriptRefusal { name: string; message: string }
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GuestScriptRefusal {
    /// The error class this refusal stands for.
    kind: GuestScriptRefusalKind,
    /// The sentence a person reads.
    message: String,
}

/// Builds one refusal of either class and reads back its class name,
/// sentence and kind.
impl GuestScriptRefusal {
    /// A refusal thrown as `GuestDriverError`.
    pub fn guest_driver(message: String) -> Self {
        return Self {
            kind: GuestScriptRefusalKind::GuestDriverError,
            message,
        };
    }

    /// A refusal thrown as a plain `Error`.
    pub fn plain(message: String) -> Self {
        return Self {
            kind: GuestScriptRefusalKind::PlainError,
            message,
        };
    }

    /// The TypeScript error class name this refusal stands for.
    pub fn name(&self) -> &'static str {
        return match self.kind {
            GuestScriptRefusalKind::GuestDriverError => "GuestDriverError",
            GuestScriptRefusalKind::PlainError => "Error",
        };
    }

    /// The refusal sentence.
    pub fn message(&self) -> &str {
        return self.message.as_str();
    }

    /// The error class this refusal stands for.
    pub fn kind(&self) -> GuestScriptRefusalKind {
        return self.kind;
    }
}

/// Prints the refusal sentence so callers can format it like an ordinary error.
impl fmt::Display for GuestScriptRefusal {
    /// Render the refusal sentence.
    fn fmt(
        &self,
        formatter: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        return formatter.write_str(self.message.as_str());
    }
}

/// Marks the refusal as a standard error so error bounds and `?` accept it;
/// every method has its default.
impl std::error::Error for GuestScriptRefusal {}

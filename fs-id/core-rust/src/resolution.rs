//! What:
//!     What a caller gets back:
//!     the identity with where it came from,
//!     or an error.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export type FsIdResolution = { value: FsId; source: FsIdSource; reason?: string };
//! export class FsIdError extends Error {}
//! ```

/// What:
///     The identity and its mechanism,
///     from `identity_text.rs` of this crate.
/// Why:
///     They are two of the three fields of an answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { FsId, FsIdSource } from './identity_text.ts';
/// ```
use crate::identity_text::{
    FsId,
    FsIdSource,
};
/// What:
///     `Display` is the trait behind `{}`,
///     and `Formatter` the output it writes to.
/// Why:
///     Every error needs a message.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a class defines `toString()`.
/// ```
use std::fmt::{
    Display,
    Formatter,
};
/// What:
///     A path that owns its text.
/// Why:
///     An error outlives the call that lent the path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // A plain string.
/// ```
use std::path::PathBuf;

/// What:
///     One answer.
/// Why:
///     The identity alone does not say whether it may be kept past a reboot.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FsIdResolution = { value: FsId; source: FsIdSource; reason?: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FsIdResolution {
    /// The identity to compare and store.
    pub value: FsId,
    /// The mechanism that supplied it.
    pub source: FsIdSource,
    /// What:
    ///     Why there is no stable identity.
    ///     `Option<String>` is a text or `None`.
    /// Why:
    ///     `None` here means that the identity is the stable one.
    pub reason: Option<String>,
}

/// What a caller asks of an answer.
impl FsIdResolution {
    /// What:
    ///     Whether the identity survives a reboot.
    /// Why:
    ///     It follows from the mechanism,
    ///     so it is worked out rather than stored beside it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// get isStable(): boolean { return this.source.isStable; }
    /// ```
    pub fn is_stable(&self) -> bool {
        return self.source.is_stable();
    }
}

/// What:
///     Why there is no identity at all.
/// Why:
///     A caller can fix a path,
///     but not an operating system this package does not know.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FsIdError = PathError | UnsupportedOperatingSystemError | UnresolvedError;
/// ```
#[derive(Debug)]
pub enum FsIdError {
    /// The path does not exist or may not be read.
    Path {
        /// The path as the caller gave it.
        path: PathBuf,
        /// The system's own error.
        source: std::io::Error,
    },
    /// No mechanism is known for this operating system.
    UnsupportedOperatingSystem(
        /// Its name.
        &'static str,
    ),
    /// Neither the stable identity nor the one until the next reboot could be read.
    Unresolved {
        /// The path that was asked about.
        path: PathBuf,
        /// Why there is no stable identity.
        stable_failure: String,
        /// Why there is no identity until the next reboot either.
        runtime_failure: String,
    },
}

/// The messages of the errors.
impl Display for FsIdError {
    /// What:
    ///     Writes one sentence naming the path and everything that was tried.
    /// Why:
    ///     The first failure is often the one a person can fix.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// toString(): string
    /// ```
    fn fmt(
        &self,
        output: &mut Formatter<'_>,
    ) -> std::fmt::Result {
        // `match` picks the arm of the variant and names its fields.
        match self {
            FsIdError::Path {
                path,
                source,
            } => return write!(output, "cannot read the path {}: {source}", path.display()),
            FsIdError::UnsupportedOperatingSystem(name) => {
                return write!(
                    output,
                    "filesystems cannot be told apart on {name}: only linux, macos and windows are supported"
                );
            }
            FsIdError::Unresolved {
                path,
                stable_failure,
                runtime_failure,
            } => {
                return write!(
                    output,
                    "cannot tell which filesystem holds {}: {stable_failure}; {runtime_failure}",
                    path.display()
                );
            }
        }
    }
}

/// What:
///     Marks the type as an error and links the system's error where there is one.
/// Why:
///     Programs print the whole chain.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// new Error(message, { cause: source });
/// ```
impl std::error::Error for FsIdError {
    /// The error behind this one.
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            // `Some` wraps a value that is there and `None` says that there is none.
            FsIdError::Path {
                source,
                ..
            } => return Some(source),
            FsIdError::UnsupportedOperatingSystem(_)
            | FsIdError::Unresolved {
                ..
            } => return None,
        }
    }
}

//! What:
//!     What the way back from an identity answers,
//!     and why it can fail.
//! Why:
//!     A volume that stayed silent is told apart from one that is not mounted.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export type MountPoints = { found: string[]; unanswered: Unanswered[] };
//! export class MountPointsError extends Error {}
//! ```

/// The identity and its mechanism.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FsId, type FsIdSource } from './identity_text.ts';
/// ```
use crate::identity_text::FsId;
/// What:
///     `Display` and `Formatter` are what printing with `{}` uses.
/// Why:
///     The error is shown to people.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `toString()`.
/// ```
use std::fmt::{
    Display,
    Formatter,
};
/// What:
///     `io` holds the file errors.
/// Why:
///     Reading the mount list and starting programs fail that way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in.
/// ```
use std::io;
/// What:
///     A borrowed path and an owned one.
/// Why:
///     Mount points are paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Strings.
/// ```
use std::path::PathBuf;

/// A volume that did not say which it is,
/// so it may or may not be the one asked for.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Unanswered {
    /// Where it is mounted.
    pub mount_point: PathBuf,
    /// Why it said nothing.
    pub reason: String,
}

/// What:
///     The answer:
///     where the volume is mounted,
///     in the order of the system's list,
///     and which volumes could not be asked.
/// Why:
///     An empty `found` means "not mounted" only when `unanswered` is empty too.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct MountPoints {
    /// Every mount point of a volume with the identity.
    pub found: Vec<PathBuf>,
    /// The volumes that stayed silent or failed to answer.
    pub unanswered: Vec<Unanswered>,
}

/// Why no answer could be given at all.
#[derive(Debug)]
pub enum MountPointsError {
    /// The identity changes at a restart,
    /// so another volume may carry it by now.
    NotLasting {
        /// The refused identity.
        identity: FsId,
    },
    /// This operating system never names a volume by that mechanism.
    OfAnotherSystem {
        /// The refused identity.
        identity: FsId,
        /// The system asked,
        /// as `std::env::consts::OS` spells it.
        operating_system: &'static str,
    },
    /// The list of mounted volumes could not be read.
    MountTable(
        /// What failed.
        io::Error,
    ),
    /// The one program that names all volumes failed.
    Question(
        /// What failed.
        io::Error,
    ),
}

/// The messages of the errors.
impl Display for MountPointsError {
    /// `match` picks the arm of the variant,
    /// like an exhaustive `switch`.
    fn fmt(
        &self,
        output: &mut Formatter<'_>,
    ) -> std::fmt::Result {
        match self {
            MountPointsError::NotLasting {
                identity,
            } => {
                return write!(
                    output,
                    "{identity} is a number of the running system, which another volume may carry after a restart: keep a path instead, or a mark stored on the volume"
                );
            }
            MountPointsError::OfAnotherSystem {
                identity,
                operating_system,
            } => {
                return write!(
                    output,
                    "{identity} was not made on {operating_system}, which names volumes another way: ask on the system that made it, or resolve the folder again here"
                );
            }
            MountPointsError::MountTable(source) => {
                return write!(output, "cannot read which volumes are mounted: {source}");
            }
            MountPointsError::Question(source) => {
                return write!(output, "cannot ask which volumes these are: {source}");
            }
        }
    }
}

/// Marks the type as an error,
/// and hands out the error behind it.
impl std::error::Error for MountPointsError {
    /// `Option<&(dyn Error)>` lends some error or nothing.
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            MountPointsError::MountTable(source) | MountPointsError::Question(source) => {
                return Some(source);
            }
            MountPointsError::NotLasting {
                ..
            }
            | MountPointsError::OfAnotherSystem {
                ..
            } => return None,
        }
    }
}

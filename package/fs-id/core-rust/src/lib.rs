//! What:
//!     Names the filesystem or volume that holds a path,
//!     and says whether that name survives a reboot.
//! Why:
//!     A record about one volume must not match another volume mounted later at the same path.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `identity_text.rs`:
//!   the identity type and the characters it may hold.
//! - `reading_command_output.rs`:
//!   finds the one value needed in what `df` and `diskutil` print and in a Windows path.
//! - `asking_this_computer.rs`:
//!   every question put to the operating system,
//!   behind one trait a test can answer itself.
//! - `resolution.rs`:
//!   what a caller gets back,
//!   and the errors.
//! - `resolving_an_identity.rs`:
//!   asks for the reboot-proof name first,
//!   then for the number that lasts until a reboot.
//! - `the_answer_about_mount_points.rs`:
//!   what the way back answers,
//!   and its errors.
//! - `asking_about_mounted_volumes.rs`:
//!   the questions of the way back,
//!   behind a trait a test can answer itself.
//! - `finding_mount_points.rs`:
//!   the way back,
//!   from an identity to where that volume is mounted now.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // src/index.ts
//! export { type FsId, type FsIdSource, InvalidFsId } from './identity_text.ts';
//! export { FsIdError, type FsIdResolution } from './resolution.ts';
//! export { resolveFsId, resolveFsIdWith, type ResolveOptions } from './resolving_an_identity.ts';
//! ```

/// Gives this test binary an empty home before main.
#[cfg(test)]
use monochromatic_empty_home as _;

/// The questions about mounted volumes.
mod asking_about_mounted_volumes;
/// The questions put to the operating system.
mod asking_this_computer;
/// From an identity to the mount points of its volume.
mod finding_mount_points;
/// The identity type and the characters it may hold.
mod identity_text;
/// The parsers of command output and Windows paths.
mod reading_command_output;
/// What a caller gets back.
mod resolution;
/// The order in which the mechanisms are tried.
mod resolving_an_identity;
/// What the way back gives.
mod the_answer_about_mount_points;

/// What:
///     The way back and what it answers.
/// Why:
///     A drive mounts at another path tomorrow.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { mountPointsOf, type MountPoints, MountPointsError } from './finding_mount_points.ts';
/// ```
pub use finding_mount_points::mount_points_of;
/// What:
///     `pub use` passes a name from a private file on to users of the crate,
///     like `export { ... } from` in TypeScript.
///     `FsId` is the identity,
///     `FsIdSource` names the mechanism behind it,
///     and `InvalidFsId` is the error for text that is no identity.
/// Why:
///     Callers store an identity and read it back,
///     so they need the type and its parse error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { type FsId, type FsIdSource, InvalidFsId } from './identity_text.ts';
/// ```
pub use identity_text::{
    FsId,
    FsIdSource,
    InvalidFsId,
};
/// What:
///     The answer and the error of a resolution.
/// Why:
///     Callers read `is_stable` before they keep an identity past a reboot.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { FsIdError, type FsIdResolution } from './resolution.ts';
/// ```
pub use resolution::{
    FsIdError,
    FsIdResolution,
};
/// What:
///     The two entry points and the options of the second.
/// Why:
///     Most callers want the defaults and one argument.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { resolveFsId, resolveFsIdWith, type ResolveOptions } from './resolving_an_identity.ts';
/// ```
pub use resolving_an_identity::{
    ResolveOptions,
    resolve_fs_id,
    resolve_fs_id_with,
};
/// What the way back gives.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { type MountPoints, MountPointsError } from './the_answer_about_mount_points.ts';
/// ```
pub use the_answer_about_mount_points::{
    MountPoints,
    MountPointsError,
    Unanswered,
};

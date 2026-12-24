//! What:
//!     The questions the way back from an identity puts to the computer,
//!     and their real answers.
//! Why:
//!     The search is tested with made-up answers for all three systems.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export type MountedComputer = { operatingSystem(): string; mountedVolumes(deadline: number): MountedVolume[]; ... };
//! ```

/// What:
///     The questions of the other direction;
///     `Computer` is used for the one about ZFS.
/// Why:
///     The number of a ZFS dataset is read the same way in both directions.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type Computer, thisComputer } from './asking_this_computer.ts';
/// ```
use crate::asking_this_computer::{
    Computer,
    ThisComputer,
};
/// The record of a mounted volume.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type MountedVolume } from 'monochromatic-mounted-volumes';
/// ```
use monochromatic_mounted_volumes::a_mounted_volume::MountedVolume;
/// Running a program with a deadline.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { outputWithin, type ProgramOutput } from 'monochromatic-mounted-volumes';
/// ```
use monochromatic_mounted_volumes::answering_within_a_deadline::{
    ProgramOutput,
    output_within,
};
/// What:
///     `OsStr` is borrowed operating-system text.
/// Why:
///     A device name becomes a command argument unchanged.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // A string.
/// ```
use std::ffi::OsStr;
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
use std::path::Path;
/// What:
///     `Command` describes a program to start.
/// Why:
///     `findmnt` and `diskutil` are programs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawn } from 'node:child_process';
/// ```
use std::process::Command;
/// What:
///     `Duration` is a length of time and `Instant` a point in time.
/// Why:
///     One deadline covers every step of one call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Milliseconds and `performance.now()`.
/// ```
use std::time::Duration;

/// What:
///     The questions to the computer.
///     `Send + Sync + 'static` lets the asking threads share the value for as long as they live.
/// Why:
///     A test answers from captures and never answers where it plays a silent drive.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface MountedComputer { ... }
/// ```
pub(crate) trait MountedComputer: Send + Sync + 'static {
    /// As `std::env::consts::OS` spells it.
    fn operating_system(&self) -> &'static str;

    /// The list of mounted volumes.
    fn mounted_volumes(
        &self,
        deadline: Duration,
    ) -> io::Result<Vec<MountedVolume>>;

    /// What a program prints,
    /// or an error when it fails or outlasts the deadline.
    fn command_output_within(
        &self,
        program: &str,
        arguments: &[&OsStr],
        deadline: Duration,
    ) -> io::Result<String>;

    /// The number ZFS stores for the dataset at a path,
    /// or nothing when it is no ZFS.
    /// It may wait for as long as the file system does.
    fn zfs_number(
        &self,
        path: &Path,
    ) -> io::Result<Option<String>>;
}

/// The answers of the computer the program runs on.
impl MountedComputer for ThisComputer {
    /// Fixed when the program is built.
    fn operating_system(&self) -> &'static str {
        return std::env::consts::OS;
    }

    /// The call of the crate beside this one.
    fn mounted_volumes(
        &self,
        deadline: Duration,
    ) -> io::Result<Vec<MountedVolume>> {
        return monochromatic_mounted_volumes::mounted_volumes(deadline);
    }

    /// Runs a program that is stopped at the deadline.
    fn command_output_within(
        &self,
        program: &str,
        arguments: &[&OsStr],
        deadline: Duration,
    ) -> io::Result<String> {
        // `?` returns the error at once; `&mut` lends the command for changing.
        let output: ProgramOutput = output_within(Command::new(program).args(arguments), deadline)?;
        if !output.status.success() {
            // `from_utf8_lossy` reads bytes as text; `Err` is the failure side of a result.
            return Err(io::Error::other(format!(
                "{program} ended with {}: {}",
                output.status,
                String::from_utf8_lossy(&output.stderr).trim()
            )));
        }
        return Ok(String::from_utf8_lossy(&output.stdout).into_owned());
    }

    /// The same two kernel questions the forward direction asks.
    fn zfs_number(
        &self,
        path: &Path,
    ) -> io::Result<Option<String>> {
        let kernel = Computer::kernel_filesystem(self, path)?;
        // `then_some` gives `Some(value)` when the condition holds and `None` otherwise.
        return Ok(kernel.is_zfs.then_some(kernel.f_fsid));
    }
}

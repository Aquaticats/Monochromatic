//! What:
//!     Asks for the identity stored on the volume first,
//!     and for the number the running system gives it when there is none.
//! Why:
//!     Every call asks again,
//!     because another volume may have been mounted at the same path.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function resolveFsId(path: string): FsIdResolution; // throws FsIdError
//! ```

/// What:
///     The questions to the operating system and their real answers.
/// Why:
///     The public functions ask `ThisComputer`,
///     and the tests hand in answers of their own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type Computer, type KernelFilesystem, thisComputer } from './asking_this_computer.ts';
/// ```
use crate::asking_this_computer::{
    Computer,
    KernelFilesystem,
    ThisComputer,
};
/// What:
///     The identity and its mechanism.
/// Why:
///     Checking the text is part of trying a mechanism:
///     an unusable answer sends the resolution on to the next one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FsId, type FsIdSource } from './identity_text.ts';
/// ```
use crate::identity_text::{
    FsId,
    FsIdSource,
};
/// What:
///     The parsers for macOS and Windows.
/// Why:
///     macOS takes two programs,
///     and the answer of the first is an argument of the second.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mountedDevice, volumeUuid, windowsDrive } from './reading_command_output.ts';
/// ```
use crate::reading_command_output::{
    mounted_device,
    volume_uuid,
    windows_drive,
};
/// What:
///     The answer and the error of this file's functions.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FsIdError, type FsIdResolution } from './resolution.ts';
/// ```
use crate::resolution::{
    FsIdError,
    FsIdResolution,
};
/// What:
///     Text in the operating system's own form.
/// Why:
///     A path becomes a command argument without passing through Unicode.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // A plain string.
/// ```
use std::ffi::OsStr;
/// What:
///     A borrowed path and an owning one.
/// Why:
///     The caller lends its path,
///     and the resolved one is made here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Plain strings.
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// What:
///     Any error at all.
///     `Box<dyn Error + Send + Sync>` owns one whose type is known only while running;
///     `Rc` and `Arc` would share it,
///     which nobody needs here.
/// Why:
///     A mechanism fails with a file error,
///     a refused text or a fixed message,
///     and only the words are kept.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AnyError = Error;
/// ```
type AnyError = Box<dyn std::error::Error + Send + Sync>;

/// What:
///     The choices a caller has.
/// Why:
///     Named fields keep two booleans from being swapped.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ResolveOptions = { emitDiagnostics?: boolean; preserveTargetPath?: boolean };
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ResolveOptions {
    /// Whether to log what happened.
    /// Turn it off when the caller reports the answer itself.
    pub emit_diagnostics: bool,
    /// What:
    ///     Whether to skip canonicalizing the path.
    ///     Its sibling `emit_diagnostics` controls logging.
    /// Why:
    ///     A path such as `/proc/<pid>/fd/<number>` of a deleted file cannot be canonicalized,
    ///     but its filesystem can still be asked about.
    ///     A relative path is made absolute without resolving links,
    ///     and the operating system may still follow a link when it is asked.
    pub preserve_target_path: bool,
}

/// What:
///     The choices when a caller makes none.
/// Why:
///     They are those of the TypeScript package.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function resolveFsId({ path, emitDiagnostics = true, preserveTargetPath = false })
/// ```
impl Default for ResolveOptions {
    /// Log,
    /// and canonicalize the path.
    fn default() -> ResolveOptions {
        return ResolveOptions {
            emit_diagnostics: true,
            preserve_target_path: false,
        };
    }
}

/// What:
///     Names the filesystem that holds `path`.
///     It waits for up to two programs of the operating system,
///     so an async program calls it from a thread that may block.
/// Why:
///     This is the call for nearly everyone.
///
/// # Errors
///
/// When the path cannot be read,
/// the operating system is not supported,
/// or no mechanism gives a usable answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function resolveFsId(path: string): FsIdResolution
/// ```
pub fn resolve_fs_id(path: &Path) -> Result<FsIdResolution, FsIdError> {
    return resolve_fs_id_with(path, ResolveOptions::default());
}

/// What:
///     `resolve_fs_id` with choices.
///
/// # Errors
///
/// As for `resolve_fs_id`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function resolveFsIdWith(path: string, options: ResolveOptions): FsIdResolution
/// ```
pub fn resolve_fs_id_with(
    path: &Path,
    options: ResolveOptions,
) -> Result<FsIdResolution, FsIdError> {
    // `&` lends a value without giving it away.
    return resolve_on(&ThisComputer, path, options);
}

/// What:
///     The whole resolution on a given computer.
///     `&impl Computer` borrows any value that has the methods of the trait.
/// Why:
///     This is where a test puts its own answers in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function resolveOn(computer: Computer, path: string, options: ResolveOptions): FsIdResolution
/// ```
fn resolve_on(
    computer: &impl Computer,
    path: &Path,
    options: ResolveOptions,
) -> Result<FsIdResolution, FsIdError> {
    let target: PathBuf = if options.preserve_target_path {
        // What: `std::path::absolute` makes a relative path absolute without resolving links.
        // Why: a relative path on Windows would reach `windows_drive` without a drive letter.
        // `Ok` and `Err` are the two sides of a `Result`; `match` looks inside.
        match std::path::absolute(path) {
            Ok(absolute) => absolute,
            Err(source) => {
                return Err(FsIdError::Path {
                    path: path.to_path_buf(),
                    source,
                });
            }
        }
    } else {
        match computer.canonical_path(path) {
            Ok(canonical) => canonical,
            Err(source) => {
                return Err(FsIdError::Path {
                    path: path.to_path_buf(),
                    source,
                });
            }
        }
    };
    let outcome: Result<FsIdResolution, FsIdError> = resolve_target(computer, &target);
    if options.emit_diagnostics {
        log_outcome(&target, &outcome);
    }
    return outcome;
}

/// What:
///     Logs one line about an outcome through `tracing`,
///     the library Rust programs share for log lines.
/// Why:
///     A name that changes at the next reboot deserves a warning even when the caller does not look.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// l.warn(`...`);
/// ```
fn log_outcome(
    target: &Path,
    outcome: &Result<FsIdResolution, FsIdError>,
) {
    let path: std::path::Display<'_> = target.display();
    // The arms are tried from the top. The first fits only an answer with a reason, and `..` skips its other fields.
    // The names ending in `!` are macros: they read `{path}` and `{reason}` from the variables around them.
    match outcome {
        Ok(FsIdResolution {
            reason: Some(reason),
            ..
        }) => {
            tracing::warn!(
                tag = "fsId",
                "the identity of the filesystem holding {path} may change after a reboot: {reason}"
            );
        }
        Ok(resolution) => {
            tracing::debug!(tag = "fsId", "{path} is on {}", resolution.value);
        }
        Err(error) => {
            tracing::error!(tag = "fsId", "{error}");
        }
    }
}

/// What:
///     Tries the stable mechanism of the operating system and then the one that lasts until a reboot.
///     On Linux a ZFS dataset answers first,
///     because `findmnt` has no UUID for it.
///     The kernel's answer about the target's filesystem is asked once and lent to both the ZFS check and the
///     runtime number.
/// Why:
///     Each failure is kept in words,
///     because it is either the reason a caller reads or half of the error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const kernel = operatingSystem === 'linux' ? kernelFilesystem(target) : undefined;
/// try { return zfsDataset(kernel) ?? stable(); } catch (stableFailure) { return runtime(stableFailure, kernel); }
/// ```
fn resolve_target(
    computer: &impl Computer,
    target: &Path,
) -> Result<FsIdResolution, FsIdError> {
    // What:     `Option<KernelFilesystem>` is the kernel's answer when Linux gave one, or `None`;
    //           its sibling `Result` would also keep the reason it failed.
    //           `.ok()` turns a failure into `None`, and the `if` asks Linux first.
    // Why:      The ZFS question and the runtime number need the same answer,
    //           so asking the kernel once keeps the second question from repeating the first.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const kernel: KernelFilesystem | undefined =
    //   computer.operatingSystem() === 'linux' ? computer.kernelFilesystem(target) ?? undefined : undefined;
    // ```
    let kernel: Option<KernelFilesystem> = if computer.operating_system() == "linux" {
        computer.kernel_filesystem(target).ok()
    } else {
        None
    };
    // `if let Some(value) = ...` runs the block only when the call gives a value, and names it.
    // `kernel.as_ref()` lends the answer as a reference without taking it away from the runtime question.
    if let Some(value) = linux_zfs_dataset(kernel.as_ref()) {
        return Ok(FsIdResolution {
            value,
            source: FsIdSource::ZfsFsid,
            reason: None,
        });
    }
    // `(a, b)` is a tuple, a pair made and taken apart on the spot. `other` fits every name not listed before it.
    let (source, output): (FsIdSource, Result<String, AnyError>) = match computer.operating_system()
    {
        "linux" => (FsIdSource::FsUuid, linux_filesystem_uuid(computer, target)),
        "macos" => (FsIdSource::VolumeUuid, macos_volume_uuid(computer, target)),
        "windows" => (
            FsIdSource::VolumeSerial,
            windows_volume_serial(computer, target),
        ),
        other => return Err(FsIdError::UnsupportedOperatingSystem(other)),
    };
    let failure: AnyError = match output {
        Ok(text) => match FsId::from_output(source, &text) {
            Ok(value) => {
                return Ok(FsIdResolution {
                    value,
                    source,
                    reason: None,
                });
            }
            // `.into()` turns the refused text into `AnyError`.
            Err(refused) => refused.into(),
        },
        Err(error) => error,
    };
    let stable_failure: String = format!("no {}: {failure}", source.name());
    // `kernel.as_ref()` lends the one kernel answer to the runtime question too.
    match runtime_identity(computer, target, kernel.as_ref()) {
        Ok((value, runtime_source)) => {
            return Ok(FsIdResolution {
                value,
                source: runtime_source,
                reason: Some(stable_failure),
            });
        }
        Err(error) => {
            return Err(FsIdError::Unresolved {
                path: target.to_path_buf(),
                stable_failure,
                runtime_failure: format!("no runtime number: {error}"),
            });
        }
    }
}

/// What:
///     The number ZFS stores on the dataset holding a path,
///     or nothing when the filesystem is not ZFS or the kernel did not answer.
///     `Option<&KernelFilesystem>` is a borrowed kernel answer (`Some`) or nothing (`None`);
///     its sibling `Option<KernelFilesystem>` would own the answer and take it away from its other user.
///     `Option<FsId>` is an `FsId` (`Some`) or nothing (`None`);
///     its sibling `Result` would also carry why.
/// Why:
///     OpenZFS reads this number from the dataset whenever it opens it,
///     so it survives a reboot
///     (`doc/decision/the-filesystem-identity-of-a-zfs-dataset-survives-a-reboot.md`).
///     Nothing is lost by dropping a failure here:
///     `findmnt` and the runtime number are asked next and report their own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function zfsDataset(kernel: KernelFilesystem | undefined): FsId | undefined
/// ```
fn linux_zfs_dataset(
    kernel: Option<&KernelFilesystem>,
) -> Option<FsId> {
    // `?` gives the borrowed answer, or returns `None` at once when the kernel gave none.
    let kernel: &KernelFilesystem = kernel?;
    // OpenZFS never hands out zero, so a zero is no number of a dataset.
    if !kernel.is_zfs || kernel.f_fsid == "0" {
        return None;
    }
    // A refused text becomes `None` the same way.
    return FsId::from_output(FsIdSource::ZfsFsid, &kernel.f_fsid).ok();
}

/// What:
///     The UUID `findmnt` prints for the mount that holds a path.
/// Why:
///     It needs no special rights.
///     Filesystems without a UUID,
///     such as ZFS and `tmpfs`,
///     give an empty line,
///     which becomes an error saying so in words:
///     shown as refused text it would read `""`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const uuid = spawnSync('findmnt', ['--target', path, '--output=UUID', '--noheadings']).stdout;
/// if (uuid.trim() === '') throw new Error('findmnt printed no UUID for this filesystem');
/// return uuid;
/// ```
fn linux_filesystem_uuid(
    computer: &impl Computer,
    target: &Path,
) -> Result<String, AnyError> {
    // `&[...]` lends a list made on the spot.
    // `?` returns a file error as `AnyError`.
    let uuid: String = computer.command_output(
        "findmnt",
        &[
            OsStr::new("--target"),
            target.as_os_str(),
            OsStr::new("--output=UUID"),
            OsStr::new("--noheadings"),
        ],
    )?;
    // `.trim()` drops the spaces and line break around the text, as in TS.
    if uuid.trim().is_empty() {
        // `.into()` turns the text into `AnyError`.
        return Err("findmnt printed no UUID for this filesystem".into());
    }
    // `Ok(...)` wraps the text that passed.
    return Ok(uuid);
}

/// What:
///     The Volume UUID `diskutil` prints for the device `df` names.
/// Why:
///     `diskutil` takes a device or a mount point but not a folder inside one
///     (`doc/troubleshooting/macos-diskutil-info-subpath.md`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// volumeUuid(run('diskutil', ['info', '-plist', mountedDevice(run('df', ['-P', path]))]))
/// ```
fn macos_volume_uuid(
    computer: &impl Computer,
    target: &Path,
) -> Result<String, AnyError> {
    let mounts: String = computer.command_output("df", &[OsStr::new("-P"), target.as_os_str()])?;
    let device: &str = mounted_device(&mounts)?;
    let plist: String = computer.command_output(
        "diskutil",
        &[OsStr::new("info"), OsStr::new("-plist"), OsStr::new(device)],
    )?;
    return Ok(volume_uuid(&plist)?.to_string());
}

/// What:
///     The serial number of the volume that holds a path on a drive of this computer,
///     read from the opened path.
/// Why:
///     A volume mounted in a folder of `C:` resolves to a path on `C:`,
///     so asking about the drive would give it the identity of `C:`.
///     The opened path names its own volume.
///     A mapped network drive resolves to `\\server\share`,
///     which has no drive and gets the runtime number:
///     the server reports that serial,
///     and Samba makes it from the names of the share and the server
///     (`doc/decision/windows-reads-the-volume-serial-of-the-file-itself.md`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// windowsDrive(path); // throws for a network share
/// return statSync(path, { bigint: true }).dev.toString(16).padStart(8, '0');
/// ```
fn windows_volume_serial(
    computer: &impl Computer,
    target: &Path,
) -> Result<String, AnyError> {
    // Only the check counts here, so the drive it returns is not kept.
    windows_drive(&target.to_string_lossy())?;
    let serial: String = computer.volume_serial(target)?;
    // A serial of zero names no volume, because many share it.
    if serial.trim_start_matches('0').is_empty() {
        return Err("the volume serial is zero, which many volumes share".into());
    }
    return Ok(serial);
}

/// What:
///     The identity that lasts until a reboot:
///     on Linux `f_fsid`,
///     and the device number on the other systems and wherever `f_fsid` is zero.
///     `Option<&KernelFilesystem>` is the kernel answer already asked for this path,
///     or nothing when there was none.
/// Why:
///     Linux gives every FUSE mount the `f_fsid` zero,
///     so it would call two of them the same filesystem.
///     A device number of zero is refused for the same reason.
///     Reusing the earlier answer keeps the kernel from being asked the same filesystem question twice.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runtimeIdentity(computer: Computer, path: string, kernel: KernelFilesystem | undefined): [FsId, FsIdSource] // throws
/// ```
fn runtime_identity(
    computer: &impl Computer,
    target: &Path,
    kernel: Option<&KernelFilesystem>,
) -> Result<(FsId, FsIdSource), AnyError> {
    if computer.operating_system() == "linux" {
        // What:     `match` takes the answer from `Some` and copies its `f_fsid` text,
        //           or asks the kernel when it gave none earlier and returns its error with `?`;
        //           `.clone()` copies the owned text so it outlives the borrow.
        // Why:      One resolution asks the kernel once, and asks again only after that first question failed.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const f_fsid: string = kernel !== undefined ? kernel.f_fsid : computer.kernelFilesystem(target).f_fsid;
        // ```
        let f_fsid: String = match kernel {
            Some(kernel) => kernel.f_fsid.clone(),
            None => computer.kernel_filesystem(target)?.f_fsid,
        };
        if f_fsid != "0" {
            return Ok((
                FsId::from_output(FsIdSource::FFsid, &f_fsid)?,
                FsIdSource::FFsid,
            ));
        }
    }
    let number: String = computer.device_number(target)?;
    if number == "0" {
        return Err("the device number is zero, which many volumes share".into());
    }
    return Ok((
        FsId::from_output(FsIdSource::DeviceNumber, &number)?,
        FsIdSource::DeviceNumber,
    ));
}

/// The controls of this file,
/// compiled only for a test run.
#[cfg(test)]
#[path = "resolving_an_identity_tests.rs"]
mod tests;

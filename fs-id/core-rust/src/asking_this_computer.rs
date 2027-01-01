//! What:
//!     Every question this package puts to the operating system.
//! Why:
//!     The order of the questions is tested with made-up answers for Linux,
//!     macOS and Windows on any one of them,
//!     so the real answers stand behind a trait.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export type Computer = { operatingSystem(): string; canonicalPath(path: string): string; ... };
//! export const thisComputer: Computer = { ... };
//! ```

/// What:
///     `OsStr` is borrowed text in the operating system's own form.
///     Its siblings are `str`,
///     which is always valid Unicode,
///     and `OsString`,
///     which owns its text.
/// Why:
///     A path may hold bytes that are not Unicode and still has to reach a command unchanged.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // A plain `string`; Node replaces bytes that are not Unicode.
/// ```
use std::ffi::OsStr;
/// What:
///     The file errors:
///     `io::Error`,
///     and `io::Result<T>`,
///     which is a `T` or that error.
/// Why:
///     Every question here can fail the way a file call fails.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: `NodeJS.ErrnoException`.
/// ```
use std::io;
/// What:
///     `MetadataExt` adds `dev()` to what `std::fs::metadata` returns.
///     A trait's methods can be called only where the trait is imported.
/// Why:
///     The device number exists on Unix systems only,
///     so the standard library keeps it apart.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: `statSync(path).dev`.
/// ```
#[cfg(unix)]
use std::os::unix::fs::MetadataExt;
/// What:
///     `OpenOptionsExt` adds `access_mode` and `custom_flags` to `std::fs::OpenOptions` on Windows.
///     A trait's methods can be called only where the trait is imported.
/// Why:
///     The volume serial is read from a path opened with no rights to its contents,
///     as Rust's own `canonicalize` and `metadata` open it,
///     so a file that another program holds open still names its volume.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: Node chooses the rights itself.
/// ```
#[cfg(windows)]
use std::os::windows::fs::OpenOptionsExt;
/// What:
///     `Path` is a borrowed path and `PathBuf` one that owns its text.
/// Why:
///     Callers lend the path;
///     a resolved one is new.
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
///     `Command` starts a program,
///     `Output` is what it left behind,
///     and `Stdio` says where its input comes from.
/// Why:
///     The stable names come from programs of the operating system.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawnSync } from 'node:child_process';
/// ```
use std::process::{
    Command,
    Output,
    Stdio,
};

/// What:
///     The flag of `CreateFileW` that lets it open a folder as well as a file,
///     `FILE_FLAG_BACKUP_SEMANTICS` in the Windows headers.
///     `u32` is an unsigned 32-bit number;
///     its siblings `i32` and `u64` are not the type `custom_flags` takes.
/// Why:
///     A path may name a folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FILE_FLAG_BACKUP_SEMANTICS = 0x02000000;
/// ```
#[cfg(windows)]
const FILE_FLAG_BACKUP_SEMANTICS: u32 = 0x0200_0000;

/// What:
///     Opens a file or folder with no rights to its contents,
///     which is enough to read its volume serial.
///     `winapi_util::Handle` owns the open file and closes it when it goes out of scope.
/// Why:
///     `winapi_util::Handle::from_path_any` asks for the right to read,
///     which a file another program holds open for itself refuses.
///     Rust's own `canonicalize` opens the path this way,
///     so every path that resolved can be opened here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const opened = openSync(path, 'r'); // `openSync` asks to read or write; this asks for neither
/// ```
#[cfg(windows)]
fn opened_without_rights(path: &Path) -> io::Result<winapi_util::Handle> {
    // Each call returns the options again, so the calls chain.
    let file: std::fs::File = std::fs::OpenOptions::new()
        .access_mode(0)
        .custom_flags(FILE_FLAG_BACKUP_SEMANTICS)
        .open(path)?;
    return Ok(winapi_util::Handle::from_file(file));
}

/// What:
///     What the Linux kernel says about the filesystem holding a path.
///     `pub(crate)` shows the struct and its fields to the rest of this crate only.
///     The `derive` line writes copying,
///     printing for developers and comparing,
///     which the tests use.
/// Why:
///     The type decides whether the number survives a reboot,
///     so both travel together.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type KernelFilesystem = { isZfs: boolean; fFsid: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct KernelFilesystem {
    /// Whether the kernel names the filesystem ZFS,
    /// which stores the number on the dataset.
    pub(crate) is_zfs: bool,
    /// What:
    ///     The `f_fsid`,
    ///     spelled as GNU `stat --file-system --format=%i` spells it.
    ///     `String` is owned text;
    ///     its sibling `&str` borrows text and could not outlive the call that made it.
    /// Why:
    ///     It becomes the value of an identity.
    pub(crate) f_fsid: String,
}

/// What:
///     The type number the Linux kernel reports for a ZFS filesystem,
///     `ZFS_SUPER_MAGIC` in OpenZFS's `include/sys/fs/zfs.h`.
///     `i128` is a signed 128-bit number;
///     its siblings `i64`,
///     `u32` and `u64` are each the field's own type on some processor.
/// Why:
///     Every one of those fits in `i128` unchanged,
///     so `i128::from` compares them on every processor without a conversion that could cut a number.
///     `rustix` does not name the field's type outside itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ZFS_SUPER_MAGIC = 0x2fc12fc1;
/// ```
#[cfg(target_os = "linux")]
const ZFS_SUPER_MAGIC: i128 = 0x2fc1_2fc1;

/// What:
///     The questions,
///     as a trait:
///     a list of methods a type promises to have,
///     like a TypeScript interface.
/// Why:
///     `ThisComputer` answers for real and the tests answer from a list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface Computer { ... }
/// ```
pub(crate) trait Computer {
    /// The operating system,
    /// spelled as `std::env::consts::OS` spells it:
    /// `linux`,
    /// `macos`,
    /// `windows` and others.
    fn operating_system(&self) -> &'static str;

    /// The absolute path with every link followed.
    fn canonical_path(
        &self,
        path: &Path,
    ) -> io::Result<PathBuf>;

    /// What a program prints,
    /// or an error when it cannot start or ends with a failure.
    fn command_output(
        &self,
        program: &str,
        arguments: &[&OsStr],
    ) -> io::Result<String>;

    /// Whether the filesystem holding a path is ZFS,
    /// and its `f_fsid`.
    fn kernel_filesystem(
        &self,
        path: &Path,
    ) -> io::Result<KernelFilesystem>;

    /// The number of the device holding a path.
    fn device_number(
        &self,
        path: &Path,
    ) -> io::Result<String>;

    /// The serial number of the volume holding a path,
    /// in hexadecimal,
    /// on Windows.
    fn volume_serial(
        &self,
        path: &Path,
    ) -> io::Result<String>;
}

/// What:
///     The real answers.
///     A struct without fields holds nothing and only carries the methods.
/// Why:
///     Nothing is remembered between calls:
///     another volume may be mounted at the same path by then.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const thisComputer: Computer = { ... };
/// ```
pub(crate) struct ThisComputer;

/// The answers of the computer the program runs on.
impl Computer for ThisComputer {
    /// Fixed when the program is built.
    fn operating_system(&self) -> &'static str {
        return std::env::consts::OS;
    }

    /// What:
    ///     Follows every link,
    ///     and on Windows removes the prefix Rust adds.
    ///     `cfg!(windows)` is a constant the compiler fills in.
    /// Why:
    ///     Two names of one folder must give one answer.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return realpathSync(path);
    /// ```
    fn canonical_path(
        &self,
        path: &Path,
    ) -> io::Result<PathBuf> {
        // `?` hands an error straight back to the caller; on success it gives the value.
        let canonical: PathBuf = std::fs::canonicalize(path)?;
        // `#[cfg(windows)]` keeps the next statement out of every build but the Windows one.
        #[cfg(windows)]
        // `to_str` gives `None` for a path that is not Unicode, which then keeps its prefix.
        if let Some(text) = canonical.to_str() {
            return Ok(PathBuf::from(
                crate::reading_command_output::without_verbatim_prefix(text),
            ));
        }
        return Ok(canonical);
    }

    /// What:
    ///     Runs a program to its end with no input and returns what it printed.
    /// Why:
    ///     The error carries the program's own words,
    ///     because it becomes the reason a caller reads.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const { status, stdout, stderr } = spawnSync(program, args);
    /// ```
    fn command_output(
        &self,
        program: &str,
        arguments: &[&OsStr],
    ) -> io::Result<String> {
        // `match` takes the value out of `Ok` and leaves the function with `Err`.
        // The standard error does not say which program is missing.
        let output: Output = match Command::new(program)
            .args(arguments)
            .stdin(Stdio::null())
            .output()
        {
            Ok(output) => output,
            Err(error) => {
                return Err(io::Error::new(
                    error.kind(),
                    format!("{program} did not start: {error}"),
                ));
            }
        };
        if !output.status.success() {
            // `from_utf8_lossy` reads bytes as text and puts a replacement mark where they are not Unicode.
            let complaint: String = String::from_utf8_lossy(&output.stderr).trim().to_string();
            return Err(io::Error::other(format!(
                "{program} ended with {}: {complaint}",
                output.status
            )));
        }
        // `&` lends the bytes, and `into_owned` gives a text of its own that outlives them.
        return Ok(String::from_utf8_lossy(&output.stdout).into_owned());
    }

    /// What:
    ///     Asks the kernel twice about the path:
    ///     `statfs` for the type of its filesystem and `statvfs` for the number,
    ///     spelled in hexadecimal.
    ///     `rotate_left(32)` swaps the two halves of the 64-bit number.
    /// Why:
    ///     `rustix` keeps the number `statfs` reads to itself and hands it out only through `statvfs`,
    ///     which leaves the type out.
    ///     `rustix` puts the kernel's first half at the bottom and `stat` prints it on top;
    ///     a test compares the two.
    /// Gotcha:
    ///     Something mounted on the path between the two questions would mix two filesystems;
    ///     the next call asks again.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const [type, fFsid] = spawnSync('stat', ['--file-system', '--format=%t %i', path]).stdout.trim().split(' ');
    /// return { isZfs: type === '2fc12fc1', fFsid };
    /// ```
    #[cfg(target_os = "linux")]
    fn kernel_filesystem(
        &self,
        path: &Path,
    ) -> io::Result<KernelFilesystem> {
        // `?` hands an error back to the caller.
        // `i128::from` widens the type field to `i128` without changing it.
        let kind: i128 = i128::from(rustix::fs::statfs(path)?.f_type);
        // `u64` is an unsigned 64-bit number, the type `rustix` gives this field.
        let number: u64 = rustix::fs::statvfs(path)?.f_fsid;
        return Ok(KernelFilesystem {
            is_zfs: kind == ZFS_SUPER_MAGIC,
            f_fsid: format!("{:x}", number.rotate_left(32)),
        });
    }

    /// Other systems use the device number instead.
    #[cfg(not(target_os = "linux"))]
    fn kernel_filesystem(
        &self,
        _path: &Path,
    ) -> io::Result<KernelFilesystem> {
        return Err(io::Error::from(io::ErrorKind::Unsupported));
    }

    /// What:
    ///     The `st_dev` number of a file.
    /// Why:
    ///     `stat` prints the same number,
    ///     and this starts no program.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// statSync(path, { bigint: true }).dev.toString()
    /// ```
    #[cfg(unix)]
    fn device_number(
        &self,
        path: &Path,
    ) -> io::Result<String> {
        let number: u64 = std::fs::metadata(path)?.dev();
        if cfg!(target_os = "macos") {
            // macOS numbers have 32 bits and may be negative, as that of `/dev` is.
            // Rust fills the upper half of a negative one with ones; `as u32` cuts that half off again.
            return Ok((number as u32).to_string());
        }
        return Ok(number.to_string());
    }

    /// What:
    ///     The serial number of the volume,
    ///     read from the opened file or folder.
    /// Why:
    ///     Node's `stat` gives exactly this number as `dev` on Windows
    ///     (`st_dev` in libuv's `src/win/fs.c`),
    ///     so both packages write the same text.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// statSync(path, { bigint: true }).dev.toString()
    /// ```
    #[cfg(windows)]
    fn device_number(
        &self,
        path: &Path,
    ) -> io::Result<String> {
        let opened: winapi_util::Handle = opened_without_rights(path)?;
        return Ok(winapi_util::file::information(&opened)?
            .volume_serial_number()
            .to_string());
    }

    /// What:
    ///     The same serial number as `device_number`,
    ///     as eight hexadecimal digits.
    ///     `{serial:08x}` writes `serial` in hexadecimal and pads it with zeros to eight digits.
    ///     `u64` is the unsigned 64-bit number `winapi-util` hands out;
    ///     Windows stores the serial in its lower 32 bits.
    /// Why:
    ///     WMI prints the serial of a drive this way,
    ///     so a path on a drive keeps the text it had when this package asked PowerShell;
    ///     a test compares the two.
    ///     The opened file knows its own volume,
    ///     also when that volume is mounted in a folder of another drive.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// statSync(path, { bigint: true }).dev.toString(16).padStart(8, '0')
    /// ```
    #[cfg(windows)]
    fn volume_serial(
        &self,
        path: &Path,
    ) -> io::Result<String> {
        let opened: winapi_util::Handle = opened_without_rights(path)?;
        let serial: u64 = winapi_util::file::information(&opened)?.volume_serial_number();
        return Ok(format!("{serial:08x}"));
    }

    /// Other systems name a volume in other ways.
    #[cfg(not(windows))]
    fn volume_serial(
        &self,
        _path: &Path,
    ) -> io::Result<String> {
        return Err(io::Error::from(io::ErrorKind::Unsupported));
    }
}

/// The controls of this file,
/// compiled only for a test run.
#[cfg(test)]
#[path = "asking_this_computer_tests.rs"]
mod tests;

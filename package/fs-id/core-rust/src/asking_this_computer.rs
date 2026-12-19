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

    /// The `f_fsid` of the filesystem holding a path,
    /// spelled as GNU `stat --file-system --format=%i` spells it.
    fn f_fsid(
        &self,
        path: &Path,
    ) -> io::Result<String>;

    /// The number of the device holding a path.
    fn device_number(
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
    ///     Asks the kernel and spells the number in hexadecimal.
    ///     `rotate_left(32)` swaps the two halves of the 64-bit number.
    /// Why:
    ///     `rustix` puts the kernel's first half at the bottom and `stat` prints it on top;
    ///     a test compares the two.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// spawnSync('stat', ['--file-system', '--format=%i', path]).stdout.trim()
    /// ```
    #[cfg(target_os = "linux")]
    fn f_fsid(
        &self,
        path: &Path,
    ) -> io::Result<String> {
        return Ok(format!(
            "{:x}",
            rustix::fs::statvfs(path)?.f_fsid.rotate_left(32)
        ));
    }

    /// Other systems use the device number instead.
    #[cfg(not(target_os = "linux"))]
    fn f_fsid(
        &self,
        _path: &Path,
    ) -> io::Result<String> {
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
        let opened: winapi_util::Handle = winapi_util::Handle::from_path_any(path)?;
        return Ok(winapi_util::file::information(&opened)?
            .volume_serial_number()
            .to_string());
    }
}

/// The controls of this file,
/// compiled only for a test run.
#[cfg(test)]
#[path = "asking_this_computer_tests.rs"]
mod tests;

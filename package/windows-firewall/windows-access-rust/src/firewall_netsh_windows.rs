//! What:
//!     Running netsh delete rule commands from one temporary script file.
//! Why:
//!     One netsh call removes hundreds of same-named Windows rules at once,
//!     far faster than deleting them one by one through COM.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function runNetshDeleteScript(lines: string[]): void
//! ```

/// What:
///     `std::ffi::OsString` holds the `-f` argument and script path for the command.
/// Why:
///     The command takes its arguments without a shell.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: strings.
/// ```
use std::ffi::OsString;
/// What:
///     `std::io::Write` writes the CRLF-terminated command lines into the script file.
/// Why:
///     netsh reads one command per line from the script file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { writeFileSync } from 'node:fs';
/// ```
use std::io::Write;
/// What:
///     `std::os::windows::process::CommandExt` sets `CREATE_NO_WINDOW` on the child process.
/// Why:
///     Starting netsh must not open a console window.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Node's `child_process.spawn` with `windowsHide: true`.
/// ```
use std::os::windows::process::CommandExt;
/// What:
///     `std::path::PathBuf` owns the full netsh path and the script file path.
/// Why:
///     Both paths are built from Windows system and temporary folders.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import path from 'node:path';
/// ```
use std::path::PathBuf;
/// What:
///     `std::process::{Command, Stdio}` starts netsh with arguments and captured output.
/// Why:
///     The exit code and netsh's own message are checked after every call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawnSync } from 'node:child_process';
/// ```
use std::process::{
    Command,
    Stdio,
};

/// What:
///     `crate::error::AccessError` is this crate's one error value.
/// Why:
///     A netsh failure carries its exit code and output in the error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { AccessError } from './error.ts';
/// ```
use crate::error::AccessError;
/// What:
///     `crate::version_value::string_from_wide_units` decodes the UTF-16 folder path Windows returns.
/// Why:
///     Both Win32 path calls fill UTF-16 buffers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { stringFromWideUnits } from './version_value.ts';
/// ```
use crate::version_value::string_from_wide_units;
/// What:
///     `windows::Win32::Storage::FileSystem::GetTempPathW` finds the system temporary folder.
/// Why:
///     The temporary script file lives in the system temporary folder and is removed after the call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Node's `os.tmpdir()`.
/// ```
use windows::Win32::Storage::FileSystem::GetTempPathW;
/// What:
///     `windows::Win32::System::SystemInformation::GetSystemDirectoryW` finds the system folder.
/// Why:
///     netsh is started by its full path in the system folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native FFI binding to GetSystemDirectoryW.
/// ```
use windows::Win32::System::SystemInformation::GetSystemDirectoryW;
/// What:
///     `windows::Win32::System::Threading::CREATE_NO_WINDOW` hides the child's console window.
/// Why:
///     A firewall change must not flash a console window.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CREATE_NO_WINDOW = 0x08000000;
/// ```
use windows::Win32::System::Threading::CREATE_NO_WINDOW;

/// What:
///     `SCRIPT_FILE_NUMBER` names each temporary netsh script uniquely inside this process.
/// Why:
///     Two calls in one process must never share one temporary script file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// let nextScript = 0n;
/// ```
static SCRIPT_FILE_NUMBER: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

/// What:
///     `ScriptFile` owns one temporary netsh script file and deletes it when dropped.
/// Why:
///     The script file must be removed on both success and failure paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class ScriptFile { close(): void { unlinkSync(this.path); } }
/// ```
struct ScriptFile {
    /// The full path of the temporary netsh script file.
    path: PathBuf,
}

/// The delete-on-drop of `ScriptFile`.
impl Drop for ScriptFile {
    /// What:
    ///     `drop` removes the temporary script file if it still exists.
    /// Why:
    ///     The temporary folder must not keep a stray netsh script after the call.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// close(): void { unlinkSync(this.path); }
    /// ```
    fn drop(&mut self) {
        let _removed = std::fs::remove_file(self.path.as_path());
    }
}

/// What:
///     `run_netsh_delete_script` writes `lines` into one temporary UTF-8 script and runs
///     `%SystemRoot%\System32\netsh.exe -f <script>` with no console window.
///     The exit code must be zero;
///     otherwise netsh's output becomes the error.
/// Why:
///     One netsh call removes same-named rules at once and removes exact rules by criteria.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runNetshDeleteScript(lines: string[]): void
/// ```
pub(crate) fn run_netsh_delete_script(lines: &[String]) -> Result<(), AccessError> {
    if lines.is_empty() {
        return Ok(());
    }
    let netsh: PathBuf = netsh_path()?;
    let script: ScriptFile = write_script(lines)?;
    let args: [OsString; 2] = [OsString::from("-f"), script.path.as_os_str().to_os_string()];
    let output = Command::new(netsh.as_path())
        .args(args.iter())
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .creation_flags(CREATE_NO_WINDOW.0)
        .output()
        .map_err(|error| return AccessError::io("running netsh", &error))?;
    if output.status.success() {
        return Ok(());
    }
    let stdout: String = String::from_utf8_lossy(output.stdout.as_slice())
        .trim()
        .to_string();
    let stderr: String = String::from_utf8_lossy(output.stderr.as_slice())
        .trim()
        .to_string();
    let mut message: String = format!("netsh exited with {}", output.status.code().unwrap_or(-1));
    if !stdout.is_empty() {
        message.push_str(": ");
        message.push_str(stdout.as_str());
    }
    if !stderr.is_empty() {
        message.push_str(": ");
        message.push_str(stderr.as_str());
    }
    let code: i32 = output.status.code().unwrap_or(-1);
    return Err(AccessError::with_code(
        "netsh advfirewall firewall delete rule",
        code,
        message,
    ));
}

/// What:
///     `netsh_path` returns the full path of netsh in the Windows system folder.
/// Why:
///     The command must start the system netsh by its full path rather than one found on `PATH`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function netshPath(): string { return join(systemDirectory(), 'netsh.exe'); }
/// ```
fn netsh_path() -> Result<PathBuf, AccessError> {
    let system_directory: PathBuf = system_directory()?;
    return Ok(system_directory.join("netsh.exe"));
}

/// What:
///     `system_directory` reads the Windows system folder with `GetSystemDirectoryW`.
/// Why:
///     The system folder may be on another drive than the default Windows path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function systemDirectory(): string
/// ```
fn system_directory() -> Result<PathBuf, AccessError> {
    // SAFETY: a null buffer asks only for the required size.
    let needed: u32 = unsafe { GetSystemDirectoryW(None) };
    if needed == 0 {
        let error = windows::core::Error::from_thread();
        return Err(AccessError::with_code(
            "GetSystemDirectoryW",
            error.code().0,
            error.message(),
        ));
    }
    // `+ 2` leaves room for the terminating zero unit in both the probe and full forms.
    let mut buffer: Vec<u16> = vec![0u16; needed as usize + 2];
    // SAFETY: the buffer holds at least `needed` units.
    let written: u32 = unsafe { GetSystemDirectoryW(Some(buffer.as_mut_slice())) };
    if written == 0 || written as usize >= buffer.len() {
        let error = windows::core::Error::from_thread();
        return Err(AccessError::with_code(
            "GetSystemDirectoryW",
            error.code().0,
            error.message(),
        ));
    }
    let text: String = string_from_wide_units(&buffer[..written as usize]);
    return Ok(PathBuf::from(text));
}

/// What:
///     `write_script` creates one uniquely named UTF-8 netsh script file in the temporary folder,
///     with each command on its own CRLF line.
/// Why:
///     netsh reads one command per line from the file given to `-f`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeScript(lines: string[]): ScriptFile
/// ```
fn write_script(lines: &[String]) -> Result<ScriptFile, AccessError> {
    let temp_directory: PathBuf = temp_directory()?;
    // `String::new()` starts the whole script text.
    let mut text: String = String::new();
    for line in lines {
        text.push_str(line);
        text.push_str("\r\n");
    }
    loop {
        let number: u64 = SCRIPT_FILE_NUMBER.fetch_add(1, std::sync::atomic::Ordering::Relaxed) + 1;
        let name: String = format!("wfwc-netsh-{}-{number}.txt", std::process::id());
        let path: PathBuf = temp_directory.join(name.as_str());
        match std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(path.as_path())
        {
            Ok(mut file) => {
                // `write_all` writes the script before netsh starts; a failed write reports the OS message.
                file.write_all(text.as_bytes())
                    .map_err(|error| return AccessError::io("writing the netsh script", &error))?;
                let _flushed = file.flush();
                return Ok(ScriptFile {
                    path,
                });
            }
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(error) => {
                return Err(AccessError::io("creating the netsh script", &error));
            }
        }
    }
}

/// What:
///     `temp_directory` reads the Windows temporary folder with `GetTempPathW`.
/// Why:
///     The temporary script file lives in the folder Windows selects for temporary files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function tempDirectory(): string
/// ```
fn temp_directory() -> Result<PathBuf, AccessError> {
    // SAFETY: a null buffer asks only for the required size.
    let needed: u32 = unsafe { GetTempPathW(None) };
    if needed == 0 {
        let error = windows::core::Error::from_thread();
        return Err(AccessError::with_code(
            "GetTempPathW",
            error.code().0,
            error.message(),
        ));
    }
    // `+ 2` leaves room for the terminating zero unit.
    let mut buffer: Vec<u16> = vec![0u16; needed as usize + 2];
    // SAFETY: the buffer holds at least `needed` units.
    let written: u32 = unsafe { GetTempPathW(Some(buffer.as_mut_slice())) };
    if written == 0 {
        let error = windows::core::Error::from_thread();
        return Err(AccessError::with_code(
            "GetTempPathW",
            error.code().0,
            error.message(),
        ));
    }
    let text: String = string_from_wide_units(&buffer[..written as usize]);
    return Ok(PathBuf::from(text));
}

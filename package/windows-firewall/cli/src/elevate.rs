//! What:
//! re-running under `sudo` when a command needs Administrator.
//! Why:
//! refusing with `re-run this from an elevated terminal` is correct but useless because the user then does exactly what wfwc could have done for them,
//! and Windows 11 ships `sudo.exe`,
//! so wfwc asks.
//!
//! Three things make this safe rather than merely convenient:
//!
//! * **It is announced,
//!   never silent.**
//!   Elevation is a privilege boundary and a tool that crosses it without saying so is a tool you cannot reason about.
//! * **It cannot loop.**
//!   The child is marked and a marked child that still finds itself unelevated reports that rather than spawning another.
//! * **It runs `System32\sudo.exe` by path**,
//!   not whatever `sudo` happens to be first on `PATH`.
//!   Resolving an elevation helper through `PATH` is how you get a hijack.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function retryWithSudo(operation: string): Outcome;
//! ```

/// What:
/// imports `OsString`,
/// an owned platform-native string used for process arguments.
/// Why:
/// `args_os` returns process arguments as `OsString` values that may not be valid UTF-8.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // process.argv entries are strings in Node.
/// ```
use std::ffi::OsString;
/// What:
/// imports `PathBuf`,
/// the owned growable filesystem path whose sibling `Path` is a borrowed slice.
/// Why:
/// `system_sudo` builds and returns the absolute path to `sudo.exe`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PathBuf } from 'std/path';
/// ```
use std::path::PathBuf;
/// What:
/// imports `Command`,
/// the std child-process builder.
/// Why:
/// `retry_with_sudo` launches the elevated copy of the CLI.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawnSync } from 'node:child_process';
/// ```
use std::process::Command;

/// What:
/// `RETRY_ENV: &str` is the environment variable that marks the elevated child so a failure to elevate cannot recurse.
/// Why:
/// the guard stops an endless loop of failed elevation attempts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RETRY_ENV = 'WFWC_SUDO_RETRY';
/// ```
const RETRY_ENV: &str = "WFWC_SUDO_RETRY";

/// What:
/// `enum SudoMode` represents how `sudo` is configured machine-wide,
/// as a tagged set of four known modes and `Unknown`.
/// Why:
/// the answer changes what the user should expect because in `new window` mode the elevated output goes somewhere else and silently appearing to do nothing is worse than refusing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SudoMode = 'Disabled' | 'NewWindow' | 'InputDisabled' | 'Inline' | 'Unknown';
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SudoMode {
    /// `Disabled` means Windows sudo is turned off and elevation cannot be tried.
    Disabled,
    /// `NewWindow` means the elevated run appears in a separate window.
    NewWindow,
    /// `InputDisabled` means sudo will ask for input where the user cannot supply it.
    InputDisabled,
    /// `Inline` means the elevated run stays in the same console.
    Inline,
    /// `Unknown` means the registry value was missing or unrecognized.
    Unknown,
}

/// What:
/// `impl SudoMode` reads the machine-wide sudo setting from the registry.
/// Why:
/// a known non-inline mode needs an explanation before the elevation attempt.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// namespace SudoMode { export function read(): SudoMode; }
/// ```
impl SudoMode {
    /// What:
    /// `fn read` opens the Windows sudo registry key and maps its `Enabled` value to a `SudoMode`.
    /// Why:
    /// the mode decides whether a separate window will hide the elevated run's output.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function read(): SudoMode;
    /// ```
    fn read() -> Self {
        // The policy value lives under HKLM. Reading it through `reg.exe` would
        // mean a subprocess; the `windows` crate is already a dependency here.
        /// What:
        /// `use windows::Win32::System::Registry::{ ... }` imports the registry handle,
        /// key,
        /// access and query function names used below.
        /// Why:
        /// this reads the policy directly from the registry without spawning another program.
        ///
        /// In TS you'd write (pseudocode):
        /// ```ts
        /// // Node has no built-in registry API; a native addon would expose these calls.
        /// ```
        use windows::Win32::System::Registry::{
            HKEY,
            HKEY_LOCAL_MACHINE,
            KEY_READ,
            REG_VALUE_TYPE,
            RegCloseKey,
            RegOpenKeyExW,
            RegQueryValueExW,
        };
        /// What:
        /// `use windows::core::{ HSTRING, PCWSTR }` imports the owned wide string
        /// and borrowed wide-string pointer types.
        /// Why:
        /// Windows registry APIs take UTF-16 pointers and `HSTRING` owns the buffer for the call.
        ///
        /// In TS you'd write (pseudocode):
        /// ```ts
        /// // strings are converted to UTF-16 buffers by the native layer.
        /// ```
        use windows::core::{
            HSTRING,
            PCWSTR,
        };

        // `HSTRING::from(r"...")` converts the literal to a Windows wide string; `HKEY::default()` creates an empty handle value.
        let path = HSTRING::from(r"SOFTWARE\Microsoft\Windows\CurrentVersion\Sudo");
        let mut key = HKEY::default();

        // SAFETY: `path` outlives the call; `key` is closed below.
        // What: `unsafe { RegOpenKeyExW(...) }` calls the Windows registry open function; `PCWSTR(path.as_ptr())` borrows the wide string pointer and `&mut key` lends a mutable handle destination.
        // Why: reading the value requires an open key handle.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const key = openRegistryKey(HKEY_LOCAL_MACHINE, path);
        // ```
        let opened = unsafe {
            RegOpenKeyExW(
                HKEY_LOCAL_MACHINE,
                PCWSTR(path.as_ptr()),
                None,
                KEY_READ,
                &mut key,
            )
        };
        if opened.is_err() {
            return Self::Unknown;
        }

        // `HSTRING::from("Enabled")` owns the value name; `value`, `size` and `kind` are output buffers for the query.
        let name = HSTRING::from("Enabled");
        let mut value: u32 = 0;
        let mut size = size_of::<u32>() as u32;
        let mut kind = REG_VALUE_TYPE::default();

        // SAFETY: the buffer is a u32 and `size` says so.
        // What: `unsafe { RegQueryValueExW(...) }` reads the value into `value`; `Some(&mut kind)` and `Some(&mut size)` lend mutable metadata slots and `(&raw mut value).cast()` casts the output pointer.
        // Why: the numeric value tells which sudo mode is configured.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const value = queryRegistryValue(key, name);
        // ```
        let read = unsafe {
            RegQueryValueExW(
                key,
                PCWSTR(name.as_ptr()),
                None,
                Some(&mut kind),
                Some((&raw mut value).cast()),
                Some(&mut size),
            )
        };
        // SAFETY: closing a key we opened.
        // `let _ = RegCloseKey(key);` closes the registry handle and deliberately discards the status.
        unsafe {
            let _ = RegCloseKey(key);
        }

        if read.is_err() {
            return Self::Unknown;
        }
        // `match value` maps the numeric registry setting to the five known interpretations.
        match value {
            0 => return Self::Disabled,
            1 => return Self::NewWindow,
            2 => return Self::InputDisabled,
            3 => return Self::Inline,
            _ => return Self::Unknown,
        }
    }
}

/// What:
/// `fn system_sudo` returns `%SystemRoot%\System32\sudo.exe` if it exists.
/// Why:
/// resolving the helper by absolute path prevents a PATH entry from hijacking elevation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function systemSudo(): string | null;
/// ```
fn system_sudo() -> Option<PathBuf> {
    // What: `std::env::var("SystemRoot").unwrap_or_else(|_| return r"C:\Windows".into())` reads the Windows root or falls back to `C:\Windows`; `.into()` converts the literal to `PathBuf` in the fallback closure.
    // Why: `sudo.exe` lives under that root's `System32` folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const root = process.env.SystemRoot ?? 'C:\\Windows';
    // ```
    let root = std::env::var("SystemRoot").unwrap_or_else(|_| return r"C:\Windows".into());
    // `PathBuf::from(root).join("System32").join("sudo.exe")` builds the absolute executable path.
    let p = PathBuf::from(root).join("System32").join("sudo.exe");
    // `.exists().then_some(p)` returns `Some(p)` when the file exists and `None` otherwise.
    return p.exists().then_some(p);
}

/// What:
/// `enum Outcome` is the result of trying to re-run elevated,
/// either the child's exit code or why elevation could not even be tried.
/// Why:
/// the caller needs either an exit status or an explanation to print beside the original elevation message.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Outcome = { kind: 'Ran'; code: number } | { kind: 'Unavailable'; why: string };
/// ```
pub enum Outcome {
    /// What:
    /// `Ran(i32)` carries the elevated child's exit code;
    /// `i32` is a 32-bit signed integer whose siblings are `u32` and `i64`.
    /// Why:
    /// Windows exit codes are signed 32-bit integers returned by the process API.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: 'Ran'; code: number }
    /// ```
    Ran(/** Holds the child exit code as a signed 32-bit integer. */ i32),
    /// What:
    /// `Unavailable(String)` carries an owned explanation of why elevation could not be attempted;
    /// its sibling `&str` would borrow.
    /// Why:
    /// the caller prints the reason alongside the original `needs Administrator` message.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: 'Unavailable'; why: string }
    /// ```
    Unavailable(/** Holds the elevation failure reason in a growable text buffer. */ String),
}

/// What:
/// `fn retry_with_sudo` re-runs this exact command under `sudo`,
/// using `operation` only in the warning.
/// Why:
/// Windows 11's sudo can elevate without the person opening another terminal,
/// while the retry marker prevents a loop.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function retryWithSudo(operation: string): Outcome;
/// ```
pub fn retry_with_sudo(operation: &str) -> Outcome {
    // What: `std::env::var_os(RETRY_ENV).is_some()` checks whether the retry marker is set; `var_os` returns an optional OS string.
    // Why: a marked child that still finds itself unelevated must report instead of spawning again.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (process.env[RETRY_ENV]) return { kind: 'Unavailable', why: '...' };
    // ```
    if std::env::var_os(RETRY_ENV).is_some() {
        // `.to_string()` converts the literal message to an owned string inside `Unavailable`.
        return Outcome::Unavailable(
            "already re-ran under sudo and the process is still not elevated\n\
             (this usually means the account is not an Administrator)"
                .to_string(),
        );
    }

    // `let Some(sudo) = system_sudo() else { ... }` extracts the absolute sudo path or returns the unavailable outcome.
    let Some(sudo) = system_sudo() else {
        return Outcome::Unavailable(
            "sudo.exe was not found in System32 (it ships with Windows 11 24H2 and later)"
                .to_string(),
        );
    };

    // `match SudoMode::read()` warns for the new-window mode, refuses disabled mode and ignores the rest.
    match SudoMode::read() {
        SudoMode::Disabled => {
            return Outcome::Unavailable(
                "sudo is disabled on this machine\n\
                 hint: Settings > System > For developers > Enable sudo"
                    .to_string(),
            );
        }
        SudoMode::NewWindow => {
            // Worth saying before the window appears and vanishes.
            eprintln!(
                "note: sudo is set to \"in a new window\", so the elevated run's output\n\
                 \x20     will appear there and not here."
            );
        }
        _ => {}
    }

    // `let Ok(exe) = std::env::current_exe() else { ... }` borrows the current executable path or returns an unavailable outcome.
    let Ok(exe) = std::env::current_exe() else {
        return Outcome::Unavailable("cannot determine the path to wfwc.exe".to_string());
    };

    // Announced, every time. Crossing a privilege boundary is not something to
    // do quietly, however convenient.
    eprintln!("{operation} requires Administrator — re-running under sudo.");
    eprintln!("(you may see a UAC prompt; press Ctrl+C to cancel)");

    // What: `std::env::args_os().skip(1).collect()` skips the program name and collects the remaining arguments as `OsString` values.
    // Why: the elevated copy must receive the same command parameters.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const args = process.argv.slice(2);
    // ```
    let args: Vec<OsString> = std::env::args_os().skip(1).collect();

    // What: `Command::new(&sudo).arg(&exe).args(&args).env(RETRY_ENV, "1").status()` builds the child command with borrowed paths, marks the child and waits; `match` handles `Ok(status)` or `Err(e)`.
    // Why: running the child synchronously lets this process exit with the child's status.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const status = spawnSync(sudo, [exe, ...args], { env: { ...process.env, [RETRY_ENV]: '1' }, stdio: 'inherit' });
    // ```
    match Command::new(&sudo)
        .arg(&exe)
        .args(&args)
        .env(RETRY_ENV, "1")
        .status()
    {
        // `Ok(status)` returns the child's exit code; `code().unwrap_or(1)` substitutes 1 when the process was killed by a signal with no code.
        Ok(status) => return Outcome::Ran(status.code().unwrap_or(1)),
        // `Err(e) => return Outcome::Unavailable(format!("..."))` reports why the child could not start; `sudo.display()` borrows the path for display.
        Err(e) => return Outcome::Unavailable(format!("could not run {}: {e}", sudo.display())),
    }
}

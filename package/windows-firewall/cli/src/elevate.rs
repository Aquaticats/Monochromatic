//! Re-running under `sudo` when a command needs Administrator.
//!
//! Refusing with "re-run this from an elevated terminal" is correct but useless:
//! the user then does exactly what wfwc could have done for them.
//! Windows 11 ships `sudo.exe`,
//! so wfwc asks.
//!
//! Three things make this safe rather than merely convenient:
//!
//! * **It is announced,
//!   never silent.**
//!   Elevation is a privilege boundary;
//!   a tool that crosses it without saying so is a tool you cannot reason about.
//! * **It cannot loop.**
//!   The child is marked,
//!   and a marked child that *still*
//!   finds itself unelevated reports that rather than spawning another.
//! * **It runs `System32\sudo.exe` by path**,
//!   not whatever `sudo` happens to be
//!   first on `PATH`.
//!   Resolving an elevation helper through `PATH` is how you get
//!   a hijack.

use std::ffi::OsString;
use std::path::PathBuf;
use std::process::Command;

/// Marks the elevated child,
/// so a failure to elevate cannot recurse.
const RETRY_ENV: &str = "WFWC_SUDO_RETRY";

/// How `sudo` is configured machine-wide.
///
/// Read because the answer changes what the user should expect:
/// in "new window"
/// mode the elevated run's output goes somewhere else entirely,
/// and silently appearing to do nothing is worse than refusing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SudoMode {
    Disabled,
    NewWindow,
    InputDisabled,
    Inline,
    Unknown,
}

impl SudoMode {
    fn read() -> Self {
        // The policy value lives under HKLM. Reading it through `reg.exe` would
        // mean a subprocess; the `windows` crate is already a dependency here.
        use windows::Win32::System::Registry::{
            HKEY,
            HKEY_LOCAL_MACHINE,
            KEY_READ,
            REG_VALUE_TYPE,
            RegCloseKey,
            RegOpenKeyExW,
            RegQueryValueExW,
        };
        use windows::core::{
            HSTRING,
            PCWSTR,
        };

        let path = HSTRING::from(r"SOFTWARE\Microsoft\Windows\CurrentVersion\Sudo");
        let mut key = HKEY::default();

        // SAFETY: `path` outlives the call; `key` is closed below.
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

        let name = HSTRING::from("Enabled");
        let mut value: u32 = 0;
        let mut size = size_of::<u32>() as u32;
        let mut kind = REG_VALUE_TYPE::default();

        // SAFETY: the buffer is a u32 and `size` says so.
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
        unsafe {
            let _ = RegCloseKey(key);
        }

        if read.is_err() {
            return Self::Unknown;
        }
        match value {
            0 => return Self::Disabled,
            1 => return Self::NewWindow,
            2 => return Self::InputDisabled,
            3 => return Self::Inline,
            _ => return Self::Unknown,
        }
    }
}

/// `%SystemRoot%\System32\sudo.exe`,
/// if it is there.
///
/// Resolved by absolute path on purpose.
/// `Get-Command sudo` on a developer
/// machine can just as easily find `gsudo`,
/// a scoop shim,
/// or something a user
/// dropped in their profile — and handing an arbitrary PATH entry the job of
/// elevating us is a hijack waiting to happen.
fn system_sudo() -> Option<PathBuf> {
    let root = std::env::var("SystemRoot").unwrap_or_else(|_| return r"C:\Windows".into());
    let p = PathBuf::from(root).join("System32").join("sudo.exe");
    return p.exists().then_some(p);
}

/// Outcome of trying to re-run elevated.
pub enum Outcome {
    /// The elevated run completed;
    /// this is its exit code.
    Ran(i32),
    /// Could not even try.
    /// Carries the reason,
    /// for the caller to print alongside
    /// the original "needs Administrator" message.
    Unavailable(String),
}

/// Re-run this exact command under `sudo`.
///
/// `operation` is what the caller was trying to do,
/// used only in the warning.
pub fn retry_with_sudo(operation: &str) -> Outcome {
    if std::env::var_os(RETRY_ENV).is_some() {
        return Outcome::Unavailable(
            "already re-ran under sudo and the process is still not elevated\n\
             (this usually means the account is not an Administrator)"
                .to_string(),
        );
    }

    let Some(sudo) = system_sudo() else {
        return Outcome::Unavailable(
            "sudo.exe was not found in System32 (it ships with Windows 11 24H2 and later)"
                .to_string(),
        );
    };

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

    let Ok(exe) = std::env::current_exe() else {
        return Outcome::Unavailable("cannot determine the path to wfwc.exe".to_string());
    };

    // Announced, every time. Crossing a privilege boundary is not something to
    // do quietly, however convenient.
    eprintln!("{operation} requires Administrator — re-running under sudo.");
    eprintln!("(you may see a UAC prompt; press Ctrl+C to cancel)");

    let args: Vec<OsString> = std::env::args_os().skip(1).collect();

    match Command::new(&sudo)
        .arg(&exe)
        .args(&args)
        .env(RETRY_ENV, "1")
        .status()
    {
        Ok(status) => return Outcome::Ran(status.code().unwrap_or(1)),
        Err(e) => return Outcome::Unavailable(format!("could not run {}: {e}", sudo.display())),
    }
}

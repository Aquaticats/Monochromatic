//! Where the watch list lives,
//! and why its permissions are a security control.
//!
//! # The escalation
//!
//! The service runs as LocalSystem and creates whatever firewall rules the watch list describes.
//! If an unprivileged user can write that file,
//! they can make a LocalSystem process create arbitrary firewall rules — including disabling
//! protection for a program of their choosing.
//!
//! `%ProgramData%` makes this easy to get wrong:
//! its default ACL grants `CREATOR OWNER` rights over subdirectories to whoever creates them,
//! and inherits write access for `Users` in some configurations.
//! So wfwc does not rely on the inherited ACL — it writes an explicit,
//! **protected** (inheritance disabled) DACL,
//! and the service refuses to start if the directory does not carry it.

/// What:
///     `use std::path::{ Path, PathBuf, };` imports `Path`,
///     `PathBuf` from Rust's standard filesystem path module.
/// Why:
///     This file needs `Path`,
///     `PathBuf` for its job:
///     Where the watch list lives,
///     and why its permissions are a security control.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import path from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// What:
///     `use crate::config::WatchConfig;` imports `WatchConfig` from the sibling module `crate::config::WatchConfig` inside this crate.
/// Why:
///     This file needs `WatchConfig` for its job:
///     Where the watch list lives,
///     and why its permissions are a security control.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { WatchConfig } from './config';
/// ```
use crate::config::WatchConfig;
/// What:
///     `use crate::error::{ Result, WfwcError, };` imports `Result`,
///     `WfwcError` from the sibling module `crate::error` inside this crate.
/// Why:
///     This file needs `Result`,
///     `WfwcError` for its job:
///     Where the watch list lives,
///     and why its permissions are a security control.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Result, WfwcError } from './error';
/// ```
use crate::error::{
    Result,
    WfwcError,
};

/// The directory holding `watches.json`,
/// the policy backup,
/// and the logs.
pub fn data_dir() -> PathBuf {
    // %ProgramData% rather than %APPDATA%: the service runs as LocalSystem and
    // has no user profile, so a per-user path would be invisible to it.
    return std::env::var_os("ProgramData")
        .map(PathBuf::from)
        .unwrap_or_else(|| return PathBuf::from(r"C:\ProgramData"))
        .join("wfwc");
}

/// What:
///     `pub fn config_path() -> PathBuf` computes `config path` as part of this file.
/// Why:
///     This file needs `config_path` to config path as part of its job:
///     Where the watch list lives,
///     and why its permissions are a security control.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function config_path(): string;
/// ```
pub fn config_path() -> PathBuf {
    return data_dir().join("watches.json");
}

/// What:
///     `pub fn policy_backup_path() -> PathBuf` computes `policy backup path` as part of this file.
/// Why:
///     This file needs `policy_backup_path` to policy backup path as part of its job:
///     Where the watch list lives,
///     and why its permissions are a security control.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function policy_backup_path(): string;
/// ```
pub fn policy_backup_path() -> PathBuf {
    return data_dir().join("policy-backup.json");
}

/// What:
///     `pub fn log_dir() -> PathBuf` computes `log dir` as part of this file.
/// Why:
///     This file needs `log_dir` to log dir as part of its job:
///     Where the watch list lives,
///     and why its permissions are a security control.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function log_dir(): string;
/// ```
pub fn log_dir() -> PathBuf {
    return data_dir().join("logs");
}

/// SDDL for the data directory.
///
/// * `D:P` — a DACL with inheritance from the parent **blocked**.
///   This is the important part:
///   without `P`,
///   `%ProgramData%`'s inherited entries apply and may grant write access to `Users`.
/// * `(A;OICI;FA;;;SY)` — Local System,
///   full,
///   inherited by files and folders.
/// * `(A;OICI;FA;;;BA)` — Builtin Administrators,
///   full.
/// * `(A;OICI;FR;;;BU)` — Builtin Users,
///   **read only**.
///   Read is deliberate:
///   the unelevated CLI reads the watch list directly for `wfwc rules`,
///   so no privileged round trip is needed just to display it.
const DATA_DIR_SDDL: &str = "D:P(A;OICI;FA;;;SY)(A;OICI;FA;;;BA)(A;OICI;FR;;;BU)";

/// Create the data directory if absent and apply the protective DACL.
///
/// Idempotent,
/// and re-applies the DACL every time rather than only on creation —
/// a directory whose permissions were loosened by hand is exactly the case worth repairing.
pub fn ensure_data_dir() -> Result<PathBuf> {
    let dir = data_dir();
    std::fs::create_dir_all(&dir)?;
    #[cfg(windows)]
    apply_dacl(&dir)?;
    return Ok(dir);
}

/// What:
///     `#[cfg(windows)] fn apply_dacl(dir: &Path) -> Result<()>` computes `apply dacl` as part of this file.
/// Why:
///     This file needs `apply_dacl` to apply dacl as part of its job:
///     Where the watch list lives,
///     and why its permissions are a security control.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function apply_dacl(dir: Path): void;
/// ```
#[cfg(windows)]
fn apply_dacl(dir: &Path) -> Result<()> {
    /// What:
    ///     `use windows::Win32::Security::Authorization::{ ConvertStringSecurityDescriptorToSecurityDescriptorW, SDDL_REVISION_1, SE_FILE_OBJECT, SetNamedSecurityInfoW, };` imports `ConvertStringSecurityDescriptorToSecurityDescriptorW`,
    ///     `SDDL_REVISION_1`,
    ///     `SE_FILE_OBJECT`,
    ///     `SetNamedSecurityInfoW` from Microsoft's official `windows` crate binding for `windows::Win32::Security::Authorization`,
    ///     the same Win32 API the firewall itself uses.
    /// Why:
    ///     This file needs `ConvertStringSecurityDescriptorToSecurityDescriptorW`,
    ///     `SDDL_REVISION_1`,
    ///     `SE_FILE_OBJECT`,
    ///     `SetNamedSecurityInfoW` for its job:
    ///     Where the watch list lives,
    ///     and why its permissions are a security control.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // No built-in Node module; native FFI bindings to the same Win32 functions.
    /// ```
    use windows::Win32::Security::Authorization::{
        ConvertStringSecurityDescriptorToSecurityDescriptorW,
        SDDL_REVISION_1,
        SE_FILE_OBJECT,
        SetNamedSecurityInfoW,
    };
    /// What:
    ///     `use windows::Win32::Security::{ ACL, DACL_SECURITY_INFORMATION, PROTECTED_DACL_SECURITY_INFORMATION, PSECURITY_DESCRIPTOR, };` imports `ACL`,
    ///     `DACL_SECURITY_INFORMATION`,
    ///     `PROTECTED_DACL_SECURITY_INFORMATION`,
    ///     `PSECURITY_DESCRIPTOR` from Microsoft's official `windows` crate binding for `windows::Win32::Security`,
    ///     the same Win32 API the firewall itself uses.
    /// Why:
    ///     This file needs `ACL`,
    ///     `DACL_SECURITY_INFORMATION`,
    ///     `PROTECTED_DACL_SECURITY_INFORMATION`,
    ///     `PSECURITY_DESCRIPTOR` for its job:
    ///     Where the watch list lives,
    ///     and why its permissions are a security control.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // No built-in Node module; native FFI bindings to the same Win32 functions.
    /// ```
    use windows::Win32::Security::{
        ACL,
        DACL_SECURITY_INFORMATION,
        PROTECTED_DACL_SECURITY_INFORMATION,
        PSECURITY_DESCRIPTOR,
    };
    /// What:
    ///     `use windows::core::{ HSTRING, PCWSTR, };` imports `HSTRING`,
    ///     `PCWSTR` from Microsoft's official `windows` crate binding for `windows::core`,
    ///     the same Win32 API the firewall itself uses.
    /// Why:
    ///     This file needs `HSTRING`,
    ///     `PCWSTR` for its job:
    ///     Where the watch list lives,
    ///     and why its permissions are a security control.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // No built-in Node module; native FFI bindings to the same Win32 functions.
    /// ```
    use windows::core::{
        HSTRING,
        PCWSTR,
    };

    let mut security_descriptor = PSECURITY_DESCRIPTOR::default();
    let sddl = HSTRING::from(DATA_DIR_SDDL);

    // SAFETY: `sddl` outlives the call; `security_descriptor` receives a LocalAlloc'd descriptor
    // that must be freed with LocalFree, which happens below.
    unsafe {
        ConvertStringSecurityDescriptorToSecurityDescriptorW(
            PCWSTR(sddl.as_ptr()),
            SDDL_REVISION_1,
            &mut security_descriptor,
            None,
        )
        .map_err(|e| {
            return WfwcError::Invalid(format!("could not build the data directory ACL: {e}"));
        })?;
    }

    // Pull the DACL out of the descriptor. Rather than walking the descriptor
    // structure by hand, ask the API for it.
    //
    // `BOOL` here is `windows::core::BOOL`, not the `Win32::Foundation` one —
    // windows-rs moved the primitive into the core crate.
    let mut dacl_present = windows::core::BOOL(0);
    let mut dacl: *mut ACL = std::ptr::null_mut();
    let mut defaulted = windows::core::BOOL(0);

    // SAFETY: security_descriptor is a valid descriptor produced by the call above.
    let got = unsafe {
        windows::Win32::Security::GetSecurityDescriptorDacl(
            security_descriptor,
            &mut dacl_present,
            &mut dacl,
            &mut defaulted,
        )
    };

    let result = if got.is_ok() && dacl_present.as_bool() {
        let path = HSTRING::from(dir.as_os_str());
        // SAFETY: `path` and `dacl` (owned by security_descriptor) both outlive this call.
        unsafe {
            SetNamedSecurityInfoW(
                PCWSTR(path.as_ptr()),
                SE_FILE_OBJECT,
                // PROTECTED_DACL_SECURITY_INFORMATION is what actually severs
                // inheritance from %ProgramData%. Without it the explicit
                // entries are merged with the inherited ones rather than
                // replacing them, and a Users-write entry could survive.
                DACL_SECURITY_INFORMATION | PROTECTED_DACL_SECURITY_INFORMATION,
                None,
                None,
                Some(dacl),
                None,
            )
        }
        .ok()
        .map_err(|e| {
            return WfwcError::Invalid(format!(
                "could not lock down {}: {e}\n\
                 hint: this needs Administrator; the watch list must not be writable \
                 by unprivileged users",
                dir.display()
            ));
        })
    } else {
        Err(WfwcError::Invalid(
            "built an ACL with no DACL in it — this is a bug".to_string(),
        ))
    };

    // SAFETY: security_descriptor came from a LocalAlloc inside the conversion call.
    unsafe {
        let _ = windows::Win32::Foundation::LocalFree(Some(windows::Win32::Foundation::HLOCAL(
            security_descriptor.0,
        )));
    }

    return result;
}

/// Load the watch list.
/// A missing file is an empty config,
/// not an error — that is simply a machine where no watch has been added yet.
pub fn load() -> Result<WatchConfig> {
    let path = config_path();
    match std::fs::read_to_string(&path) {
        Ok(text) => return WatchConfig::parse(&text),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(WatchConfig::default()),
        Err(e) => return Err(WfwcError::Io(e)),
    }
}

/// Write the watch list atomically.
///
/// Writes a temporary file beside the target and renames over it.
/// A plain truncate-and-write leaves a window in which the file is empty or partial;
/// if the service reloads during that window it would see zero watches and remove every rule it manages.
pub fn save(cfg: &WatchConfig) -> Result<()> {
    ensure_data_dir()?;
    let path = config_path();
    let tmp = path.with_extension("json.tmp");

    std::fs::write(&tmp, cfg.serialise()?)?;

    // `fs::rename` on Windows maps to MoveFileEx with MOVEFILE_REPLACE_EXISTING,
    // so it overwrites atomically rather than failing because the target exists.
    std::fs::rename(&tmp, &path).map_err(|e| {
        let _ = std::fs::remove_file(&tmp);
        return WfwcError::Io(e);
    })?;

    return Ok(());
}

/// Report whether the data directory is safe for the service to trust.
///
/// Deliberately conservative:
/// it reports the state rather than repairing it,
/// so `doctor` can explain the problem and the service can refuse to start,
/// instead of silently changing permissions someone may have set on purpose.
#[cfg(windows)]
pub fn acl_is_protected(dir: &Path) -> Result<bool> {
    /// What:
    ///     `use windows::Win32::Security::Authorization::{ GetNamedSecurityInfoW, SE_FILE_OBJECT, };` imports `GetNamedSecurityInfoW`,
    ///     `SE_FILE_OBJECT` from Microsoft's official `windows` crate binding for `windows::Win32::Security::Authorization`,
    ///     the same Win32 API the firewall itself uses.
    /// Why:
    ///     This file needs `GetNamedSecurityInfoW`,
    ///     `SE_FILE_OBJECT` for its job:
    ///     Where the watch list lives,
    ///     and why its permissions are a security control.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // No built-in Node module; native FFI bindings to the same Win32 functions.
    /// ```
    use windows::Win32::Security::Authorization::{
        GetNamedSecurityInfoW,
        SE_FILE_OBJECT,
    };
    /// What:
    ///     `use windows::Win32::Security::{ ACL, DACL_SECURITY_INFORMATION, PSECURITY_DESCRIPTOR, SE_DACL_PROTECTED, SECURITY_DESCRIPTOR_CONTROL, };` imports `ACL`,
    ///     `DACL_SECURITY_INFORMATION`,
    ///     `PSECURITY_DESCRIPTOR`,
    ///     `SE_DACL_PROTECTED`,
    ///     `SECURITY_DESCRIPTOR_CONTROL` from Microsoft's official `windows` crate binding for `windows::Win32::Security`,
    ///     the same Win32 API the firewall itself uses.
    /// Why:
    ///     This file needs `ACL`,
    ///     `DACL_SECURITY_INFORMATION`,
    ///     `PSECURITY_DESCRIPTOR`,
    ///     `SE_DACL_PROTECTED`,
    ///     `SECURITY_DESCRIPTOR_CONTROL` for its job:
    ///     Where the watch list lives,
    ///     and why its permissions are a security control.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // No built-in Node module; native FFI bindings to the same Win32 functions.
    /// ```
    use windows::Win32::Security::{
        ACL,
        DACL_SECURITY_INFORMATION,
        PSECURITY_DESCRIPTOR,
        SE_DACL_PROTECTED,
        SECURITY_DESCRIPTOR_CONTROL,
    };
    /// What:
    ///     `use windows::core::{ HSTRING, PCWSTR, };` imports `HSTRING`,
    ///     `PCWSTR` from Microsoft's official `windows` crate binding for `windows::core`,
    ///     the same Win32 API the firewall itself uses.
    /// Why:
    ///     This file needs `HSTRING`,
    ///     `PCWSTR` for its job:
    ///     Where the watch list lives,
    ///     and why its permissions are a security control.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // No built-in Node module; native FFI bindings to the same Win32 functions.
    /// ```
    use windows::core::{
        HSTRING,
        PCWSTR,
    };

    if !dir.exists() {
        return Ok(false);
    }

    let path = HSTRING::from(dir.as_os_str());
    let mut security_descriptor = PSECURITY_DESCRIPTOR::default();
    let mut dacl: *mut ACL = std::ptr::null_mut();

    // SAFETY: `path` outlives the call; security_descriptor receives a descriptor freed below.
    let rc = unsafe {
        GetNamedSecurityInfoW(
            PCWSTR(path.as_ptr()),
            SE_FILE_OBJECT,
            DACL_SECURITY_INFORMATION,
            None,
            None,
            Some(&mut dacl),
            None,
            &mut security_descriptor,
        )
    };
    if rc.is_err() {
        return Ok(false);
    }

    // The control word is taken as a bare `*mut u16`, not as the
    // SECURITY_DESCRIPTOR_CONTROL newtype, so read into a u16 and wrap after.
    let mut control_raw: u16 = 0;
    let mut revision = 0u32;
    // SAFETY: security_descriptor is valid until the LocalFree below.
    let ok = unsafe {
        windows::Win32::Security::GetSecurityDescriptorControl(
            security_descriptor,
            &mut control_raw,
            &mut revision,
        )
    }
    .is_ok();
    let control = SECURITY_DESCRIPTOR_CONTROL(control_raw);

    // SAFETY: security_descriptor came from GetNamedSecurityInfoW, which LocalAllocs it.
    unsafe {
        let _ = windows::Win32::Foundation::LocalFree(Some(windows::Win32::Foundation::HLOCAL(
            security_descriptor.0,
        )));
    }

    // SE_DACL_PROTECTED is the bit that says inheritance is severed. Its absence
    // means %ProgramData%'s inherited entries still apply.
    return Ok(ok && (control.0 & SE_DACL_PROTECTED.0) != 0);
}

/// What:
///     `mod tests;` declares the sidecar test module for this file.
/// Why:
///     It keeps tests in their own file and out of the shipped binary,
///     and the child module can reach private items in its parent.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `config_store.test.ts` next to the source file; tests may import internal helpers.
/// ```
#[cfg(test)]
#[path = "config_store_tests.rs"]
mod tests;

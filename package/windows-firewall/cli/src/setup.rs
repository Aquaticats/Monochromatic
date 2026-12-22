//! `wfwc setup` — deploy wfwc itself.
//!
//! Until this existed the README said "copy these two files somewhere, then run
//! everything by full path", which is not an installation story, it is an
//! apology. This does the deployment wfwc was already telling people to do by
//! hand:
//!
//! 1. copy both binaries somewhere only administrators can write, because
//!    `service install` refuses a user-writable path (a LocalSystem service whose
//!    exe you can rewrite is a privilege-escalation path);
//! 2. put that directory on the machine `PATH`.
//!
//! Installing the *service* stays a separate, explicit command. Deploying a
//! program is not the same decision as registering a LocalSystem daemon.
//!
//! # On editing the machine PATH
//!
//! This is the most destructive thing in the codebase, and not because it is
//! complicated. `PATH` is a single string every process on the machine depends
//! on; truncating it, or rewriting `REG_EXPAND_SZ` as `REG_SZ` so `%SystemRoot%`
//! stops expanding, breaks the machine broadly and confusingly. So:
//!
//! * the existing value's registry **type is read and preserved**, never assumed;
//! * the new entry is **appended**, never substituted;
//! * the previous value is **written to a backup file first**;
//! * a value that does not parse as a string is left alone entirely.

use std::path::{Path, PathBuf};

use wfwc_core::Result;
use wfwc_core::config_store;
use wfwc_core::elevation::is_elevated;
use wfwc_core::error::WfwcError;
use windows::Win32::System::Registry::{
    HKEY, HKEY_LOCAL_MACHINE, KEY_READ, KEY_SET_VALUE, REG_EXPAND_SZ, REG_SZ, REG_VALUE_TYPE,
    RegCloseKey, RegOpenKeyExW, RegQueryValueExW, RegSetValueExW,
};
use windows::core::{HSTRING, PCWSTR};

/// Where the machine-wide `PATH` lives. Not the per-user one under HKCU: the
/// service and any elevated shell need to find wfwc too.
const ENV_KEY: &str = r"SYSTEM\CurrentControlSet\Control\Session Manager\Environment";

pub const DEFAULT_PREFIX: &str = r"C:\Program Files\wfwc";

pub fn run(prefix: Option<&Path>, skip_path: bool) -> Result<()> {
    if !is_elevated() {
        // main() catches this and re-runs the whole command under sudo.
        return Err(WfwcError::NotElevated("setting up wfwc"));
    }

    let prefix = prefix
        .map(Path::to_path_buf)
        .unwrap_or_else(|| PathBuf::from(DEFAULT_PREFIX));

    if prefix.to_string_lossy().to_lowercase().contains(r"\users\") {
        return Err(WfwcError::Invalid(format!(
            "refusing to set up under {}\n\n\
             Anything below C:\\Users can be rewritten by an unprivileged account, and \
             `wfwc service install`\n\
             would then refuse to register a LocalSystem service pointing there.\n\
             hint: use the default ({DEFAULT_PREFIX}) or another administrators-only directory",
            prefix.display()
        )));
    }

    std::fs::create_dir_all(&prefix)?;
    copy_binaries(&prefix)?;

    if skip_path {
        outln!("\nskipped the PATH change (--no-path)");
    } else {
        add_to_machine_path(&prefix)?;
    }

    outln!("\nwfwc is set up in {}", prefix.display());
    outln!("open a NEW terminal, then: wfwc doctor");
    Ok(())
}

fn copy_binaries(prefix: &Path) -> Result<()> {
    let source_dir = std::env::current_exe()?
        .parent()
        .ok_or_else(|| WfwcError::Invalid("cannot locate the running wfwc.exe".into()))?
        .to_path_buf();

    if same_dir(&source_dir, prefix) {
        outln!("binaries are already in {} — nothing to copy", prefix.display());
        return Ok(());
    }

    for name in ["wfwc.exe", "wfwc-svc.exe"] {
        let from = source_dir.join(name);
        if !from.exists() {
            return Err(WfwcError::Invalid(format!(
                "{} not found beside the running executable",
                from.display()
            )));
        }
        let to = prefix.join(name);
        std::fs::copy(&from, &to).map_err(|e| {
            // The overwhelmingly likely cause is the service holding
            // wfwc-svc.exe open, and "Access is denied" alone does not say that.
            WfwcError::Invalid(format!(
                "cannot copy {name} to {}: {e}\n\
                 hint: if the wfwc service is running it holds wfwc-svc.exe open — \
                 `wfwc service stop` first",
                to.display()
            ))
        })?;
        outln!("copied {name} -> {}", to.display());
    }
    Ok(())
}

fn same_dir(a: &Path, b: &Path) -> bool {
    let canon = |p: &Path| {
        std::fs::canonicalize(p)
            .map(|c| c.to_string_lossy().to_lowercase())
            .unwrap_or_else(|_| p.to_string_lossy().to_lowercase())
    };
    canon(a) == canon(b)
}

/// Append `prefix` to the machine PATH, if it is not already there.
fn add_to_machine_path(prefix: &Path) -> Result<()> {
    let (current, kind) = read_machine_path()?;

    let entry = prefix.to_string_lossy().to_string();
    let already = current
        .split(';')
        .any(|part| part.trim().trim_end_matches('\\').eq_ignore_ascii_case(entry.trim_end_matches('\\')));

    if already {
        outln!("{} is already on the machine PATH", entry);
        return Ok(());
    }

    // Back up before touching it. PATH is one string the whole machine depends
    // on; a copy on disk costs nothing and is worth a great deal on the day
    // something goes wrong.
    config_store::ensure_data_dir()?;
    let backup = config_store::data_dir().join("path-backup.txt");
    std::fs::write(&backup, &current)?;
    outln!("saved the previous PATH to {}", backup.display());

    // Append. Never substitute, never reorder — other entries' order is somebody
    // else's contract.
    let separator = if current.is_empty() || current.ends_with(';') {
        ""
    } else {
        ";"
    };
    let updated = format!("{current}{separator}{entry}");

    write_machine_path(&updated, kind)?;
    outln!("added {} to the machine PATH", entry);

    broadcast_environment_change();
    outln!("(existing terminals keep the old PATH — open a new one)");
    Ok(())
}

fn read_machine_path() -> Result<(String, REG_VALUE_TYPE)> {
    let path = HSTRING::from(ENV_KEY);
    let mut key = HKEY::default();

    // SAFETY: `path` outlives the call; `key` is closed before returning.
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
        return Err(WfwcError::Invalid(
            "cannot read the machine environment key".to_string(),
        ));
    }

    let name = HSTRING::from("Path");
    let mut kind = REG_VALUE_TYPE::default();
    let mut size: u32 = 0;

    // First call sizes the buffer.
    // SAFETY: passing None for the data pointer is the documented way to ask.
    let sized = unsafe {
        RegQueryValueExW(
            key,
            PCWSTR(name.as_ptr()),
            None,
            Some(&mut kind),
            None,
            Some(&mut size),
        )
    };
    if sized.is_err() {
        // SAFETY: closing a key we opened.
        unsafe {
            let _ = RegCloseKey(key);
        }
        return Err(WfwcError::Invalid("cannot size the machine PATH".to_string()));
    }

    // A PATH that is not one of the string types is not something to rewrite.
    if kind != REG_EXPAND_SZ && kind != REG_SZ {
        unsafe {
            let _ = RegCloseKey(key);
        }
        return Err(WfwcError::Invalid(format!(
            "the machine PATH has registry type {kind:?}, which wfwc will not rewrite\n\
             hint: add {DEFAULT_PREFIX} to PATH by hand"
        )));
    }

    let mut buffer = vec![0u8; size as usize];
    // SAFETY: the buffer is exactly the size the call above reported.
    let read = unsafe {
        RegQueryValueExW(
            key,
            PCWSTR(name.as_ptr()),
            None,
            Some(&mut kind),
            Some(buffer.as_mut_ptr()),
            Some(&mut size),
        )
    };
    // SAFETY: closing a key we opened.
    unsafe {
        let _ = RegCloseKey(key);
    }
    if read.is_err() {
        return Err(WfwcError::Invalid("cannot read the machine PATH".to_string()));
    }

    // The registry hands back bytes; PATH is UTF-16. A trailing odd byte (which
    // would mean a malformed value) is dropped rather than guessed at.
    let wide: Vec<u16> = buffer
        .as_chunks::<2>()
        .0
        .iter()
        .map(|pair| u16::from_ne_bytes(*pair))
        .collect();
    let text = String::from_utf16_lossy(&wide);
    Ok((text.trim_end_matches('\0').to_string(), kind))
}

fn write_machine_path(value: &str, kind: REG_VALUE_TYPE) -> Result<()> {
    let path = HSTRING::from(ENV_KEY);
    let mut key = HKEY::default();

    // SAFETY: `path` outlives the call; `key` is closed below.
    let opened = unsafe {
        RegOpenKeyExW(
            HKEY_LOCAL_MACHINE,
            PCWSTR(path.as_ptr()),
            None,
            KEY_SET_VALUE,
            &mut key,
        )
    };
    if opened.is_err() {
        return Err(WfwcError::Invalid(
            "cannot open the machine environment key for writing".to_string(),
        ));
    }

    let mut wide: Vec<u16> = value.encode_utf16().collect();
    wide.push(0);
    let bytes = unsafe {
        std::slice::from_raw_parts(wide.as_ptr().cast::<u8>(), std::mem::size_of_val(&wide[..]))
    };

    let name = HSTRING::from("Path");
    // SAFETY: `bytes` describes `wide` exactly, and `kind` is the type the value
    // already had — preserving REG_EXPAND_SZ is what keeps %SystemRoot% working
    // for every other entry.
    let written = unsafe {
        RegSetValueExW(key, PCWSTR(name.as_ptr()), None, kind, Some(bytes))
    };
    // SAFETY: closing a key we opened.
    unsafe {
        let _ = RegCloseKey(key);
    }

    if written.is_err() {
        return Err(WfwcError::Invalid("cannot write the machine PATH".to_string()));
    }
    Ok(())
}

/// Tell running processes the environment changed.
///
/// Without this, even newly-launched shells inherit the old PATH from their
/// parent (Explorer) until the next sign-out. Best-effort by design: a hung
/// top-level window must not make setup fail, hence the timeout.
fn broadcast_environment_change() {
    use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
    use windows::Win32::UI::WindowsAndMessaging::{
        HWND_BROADCAST, SMTO_ABORTIFHUNG, SendMessageTimeoutW, WM_SETTINGCHANGE,
    };

    let param = HSTRING::from("Environment");
    // SAFETY: `param` outlives the call, and SMTO_ABORTIFHUNG plus a 5s timeout
    // bounds how long an unresponsive window can hold us up.
    unsafe {
        let _ = SendMessageTimeoutW(
            HWND(HWND_BROADCAST.0),
            WM_SETTINGCHANGE,
            WPARAM(0),
            LPARAM(param.as_ptr() as isize),
            SMTO_ABORTIFHUNG,
            5000,
            None,
        );
    }
}

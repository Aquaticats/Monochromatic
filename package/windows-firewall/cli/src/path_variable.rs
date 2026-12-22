//! The machine-wide `PATH`:
//! every program depends on it,
//! so it is backed up,
//! appended to and never retyped.

use std::path::Path;

use wfwc_core::Result;
use wfwc_core::config_store;
use wfwc_core::error::WfwcError;
use windows::Win32::System::Registry::{
    HKEY,
    HKEY_LOCAL_MACHINE,
    KEY_READ,
    KEY_SET_VALUE,
    REG_EXPAND_SZ,
    REG_SZ,
    REG_VALUE_TYPE,
    RegCloseKey,
    RegOpenKeyExW,
    RegQueryValueExW,
    RegSetValueExW,
};
use windows::core::{
    HSTRING,
    PCWSTR,
};

/// Where the machine-wide `PATH` lives.
const ENV_KEY: &str = r"SYSTEM\CurrentControlSet\Control\Session Manager\Environment";

/// Take `prefix` out of the machine PATH,
/// if it is there.
pub fn remove(prefix: &Path) -> Result<()> {
    let (current, kind) = read_machine_path()?;
    let entry = prefix.to_string_lossy().to_string();
    let kept: Vec<&str> = current
        .split(';')
        .filter(|part| {
            return !part
                .trim()
                .trim_end_matches('\\')
                .eq_ignore_ascii_case(entry.trim_end_matches('\\'));
        })
        .collect();
    let updated = kept.join(";");
    if updated != current {
        write_machine_path(&updated, kind)?;
        broadcast_environment_change();
        outln!("removed {entry} from the PATH");
    }
    return Ok(());
}

/// Append `prefix` to the machine PATH,
/// if it is not already there.
pub fn add(prefix: &Path) -> Result<()> {
    let (current, kind) = read_machine_path()?;

    let entry = prefix.to_string_lossy().to_string();
    let already = current.split(';').any(|part| {
        return part
            .trim()
            .trim_end_matches('\\')
            .eq_ignore_ascii_case(entry.trim_end_matches('\\'));
    });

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
    return Ok(());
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
        return Err(WfwcError::Invalid(
            "cannot size the machine PATH".to_string(),
        ));
    }

    // A PATH that is not one of the string types is not something to rewrite.
    if kind != REG_EXPAND_SZ && kind != REG_SZ {
        unsafe {
            let _ = RegCloseKey(key);
        }
        return Err(WfwcError::Invalid(format!(
            "the machine PATH has registry type {kind:?}, which wfwc will not rewrite\n\
             hint: add the wfwc folder to PATH by hand"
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
        return Err(WfwcError::Invalid(
            "cannot read the machine PATH".to_string(),
        ));
    }

    // The registry hands back bytes; PATH is UTF-16. A trailing odd byte (which
    // would mean a malformed value) is dropped rather than guessed at.
    let wide: Vec<u16> = buffer
        .as_chunks::<2>()
        .0
        .iter()
        .map(|pair| return u16::from_ne_bytes(*pair))
        .collect();
    let text = String::from_utf16_lossy(&wide);
    return Ok((text.trim_end_matches('\0').to_string(), kind));
}

fn write_machine_path(
    value: &str,
    kind: REG_VALUE_TYPE,
) -> Result<()> {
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
    let written = unsafe { RegSetValueExW(key, PCWSTR(name.as_ptr()), None, kind, Some(bytes)) };
    // SAFETY: closing a key we opened.
    unsafe {
        let _ = RegCloseKey(key);
    }

    if written.is_err() {
        return Err(WfwcError::Invalid(
            "cannot write the machine PATH".to_string(),
        ));
    }
    return Ok(());
}

/// Tell running processes the environment changed.
///
/// Without this,
/// even newly-launched shells inherit the old PATH from their
/// parent (Explorer) until the next sign-out.
/// Best-effort by design:
/// a hung top-level window must not make setup fail,
/// hence the timeout.
fn broadcast_environment_change() {
    use windows::Win32::Foundation::{
        HWND,
        LPARAM,
        WPARAM,
    };
    use windows::Win32::UI::WindowsAndMessaging::{
        HWND_BROADCAST,
        SMTO_ABORTIFHUNG,
        SendMessageTimeoutW,
        WM_SETTINGCHANGE,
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

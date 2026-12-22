//! What:
//! the machine-wide `PATH`,
//! which every program depends on.
//! Why:
//! the variable is backed up,
//! appended to and never retyped so setup cannot destroy other entries.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function add(prefix: Path): void;
//! function remove(prefix: Path): void;
//! ```

/// What:
/// imports `Path`,
/// the borrowed filesystem path slice whose sibling `PathBuf` is the owned path.
/// Why:
/// `add` and `remove` take a borrowed prefix from the caller.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // path: string;
/// ```
use std::path::Path;

/// What:
/// imports `Result`,
/// the crate's success-or-error return type.
/// Why:
/// registry reads and writes can fail.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // failures throw.
/// ```
use wfwc_core::Result;
/// What:
/// imports `config_store`,
/// the module holding the protected data folder and its backup path.
/// Why:
/// `add` saves the old PATH into that data folder before changing anything.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as configStore from './config_store';
/// ```
use wfwc_core::config_store;
/// What:
/// imports `WfwcError`,
/// the crate's error enum whose `Invalid` variant carries user-facing text.
/// Why:
/// unreadable or unexpected registry values are reported as validation errors.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { WfwcError } from './error';
/// ```
use wfwc_core::error::WfwcError;
/// What:
/// imports the registry names `HKEY`,
/// `HKEY_LOCAL_MACHINE`,
/// `KEY_READ`,
/// `KEY_SET_VALUE`,
/// `REG_EXPAND_SZ`,
/// `REG_SZ`,
/// `REG_VALUE_TYPE`,
/// `RegCloseKey`,
/// `RegOpenKeyExW`,
/// `RegQueryValueExW` and `RegSetValueExW`.
/// Why:
/// reading and writing the machine PATH uses the Windows registry API directly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // registry access comes from the native Windows layer.
/// ```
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
/// What:
/// imports `HSTRING` and `PCWSTR` from `windows::core`;
/// they are an owned wide string and a borrowed wide-string pointer.
/// Why:
/// the registry API takes UTF-16 pointers and the key path and value name are converted to wide strings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // strings are converted to UTF-16 buffers by the native layer.
/// ```
use windows::core::{
    HSTRING,
    PCWSTR,
};

/// What:
/// `ENV_KEY: &str` is where the machine-wide `PATH` lives in the registry.
/// Why:
/// every read and write opens the same environment key.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ENV_KEY = 'SYSTEM\\CurrentControlSet\\Control\\Session Manager\\Environment';
/// ```
const ENV_KEY: &str = r"SYSTEM\CurrentControlSet\Control\Session Manager\Environment";

/// What:
/// `fn remove` takes `prefix` out of the machine PATH if it is there.
/// Why:
/// uninstall should not leave a dead folder on the machine search path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function remove(prefix: Path): void;
/// ```
pub fn remove(prefix: &Path) -> Result<()> {
    // `read_machine_path()?` returns the current PATH text and its registry type, returning early on failure.
    let (current, kind) = read_machine_path()?;
    // `.to_string_lossy().to_string()` converts the borrowed prefix path into owned text for comparison.
    let entry = prefix.to_string_lossy().to_string();
    // What: `.split(';').filter(|part| { ... }).collect()` splits PATH on semicolons, keeps every part whose trimmed and slash-trimmed spelling differs from `entry`, and collects borrowed slices.
    // Why: other PATH entries must stay untouched and directory comparison ignores a trailing backslash.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const kept = current.split(';').filter(part => !samePath(part, entry));
    // ```
    let kept: Vec<&str> = current
        .split(';')
        .filter(|part| {
            return !part
                .trim()
                .trim_end_matches('\\')
                .eq_ignore_ascii_case(entry.trim_end_matches('\\'));
        })
        .collect();
    // `kept.join(";")` rebuilds the PATH string from the surviving parts.
    let updated = kept.join(";");
    if updated != current {
        // `write_machine_path(&updated, kind)?` borrows the new text and preserves the original registry value type.
        write_machine_path(&updated, kind)?;
        broadcast_environment_change();
        outln!("removed {entry} from the PATH");
    }
    return Ok(());
}

/// What:
/// `fn add` appends `prefix` to the machine PATH if it is not already there.
/// Why:
/// setup makes the installed `wfwc` command available in new terminals.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function add(prefix: Path): void;
/// ```
pub fn add(prefix: &Path) -> Result<()> {
    // `read_machine_path()?` reads the current PATH text and registry value type.
    let (current, kind) = read_machine_path()?;

    // `.to_string_lossy().to_string()` copies the prefix path into owned text for the entry.
    let entry = prefix.to_string_lossy().to_string();
    // `.split(';').any(|part| { ... })` borrows each PATH part and tests whether it matches the entry ignoring case and a trailing slash.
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
    // `ensure_data_dir()?` creates the protected data folder before writing the backup.
    config_store::ensure_data_dir()?;
    // `config_store::data_dir().join("path-backup.txt")` builds the owned backup path.
    let backup = config_store::data_dir().join("path-backup.txt");
    // `std::fs::write(&backup, &current)?` borrows both the path and current text and writes the backup.
    std::fs::write(&backup, &current)?;
    outln!("saved the previous PATH to {}", backup.display());

    // Append. Never substitute, never reorder — other entries' order is somebody
    // else's contract.
    // `if current.is_empty() || current.ends_with(';') { "" } else { ";" }` chooses no separator only for an empty or already terminated PATH.
    let separator = if current.is_empty() || current.ends_with(';') {
        ""
    } else {
        ";"
    };
    // `format!("{current}{separator}{entry}")` builds the new owned PATH text.
    let updated = format!("{current}{separator}{entry}");

    // `write_machine_path(&updated, kind)?` borrows the new text and preserves the original registry type.
    write_machine_path(&updated, kind)?;
    outln!("added {} to the machine PATH", entry);

    broadcast_environment_change();
    outln!("(existing terminals keep the old PATH — open a new one)");
    return Ok(());
}

/// What:
/// `fn read_machine_path` reads the machine PATH text and its registry value type.
/// Why:
/// both add and remove need the current text and must preserve whether it is expandable or plain.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readMachinePath(): [string, RegistryType];
/// ```
fn read_machine_path() -> Result<(String, REG_VALUE_TYPE)> {
    // `HSTRING::from(ENV_KEY)` owns the wide key path; `HKEY::default()` initializes the handle output.
    let path = HSTRING::from(ENV_KEY);
    let mut key = HKEY::default();

    // SAFETY: `path` outlives the call; `key` is closed before returning.
    // What: `unsafe { RegOpenKeyExW(...) }` opens the environment key read-only with a mutable handle output.
    // Why: reading the PATH value needs an open key.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const { key, opened } = openRegistryKey(HKEY_LOCAL_MACHINE, ENV_KEY, KEY_READ);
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
        return Err(WfwcError::Invalid(
            "cannot read the machine environment key".to_string(),
        ));
    }

    // `HSTRING::from("Path")` owns the value name; `kind`, `size` are output buffers.
    let name = HSTRING::from("Path");
    let mut kind = REG_VALUE_TYPE::default();
    let mut size: u32 = 0;

    // First call sizes the buffer.
    // SAFETY: passing None for the data pointer is the documented way to ask.
    // What: `unsafe { RegQueryValueExW(...) }` queries only the type and required byte size with `None` for the data pointer and `Some(&mut size)` for the size output.
    // Why: the next read needs a buffer of exactly this size.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const { kind, size } = queryRegistrySize(key, name);
    // ```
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
        // `let _ = RegCloseKey(key);` releases the handle and discards the status.
        unsafe {
            let _ = RegCloseKey(key);
        }
        return Err(WfwcError::Invalid(
            "cannot size the machine PATH".to_string(),
        ));
    }

    // A PATH that is not one of the string types is not something to rewrite.
    if kind != REG_EXPAND_SZ && kind != REG_SZ {
        // `let _ = RegCloseKey(key)` closes the handle before returning the validation error.
        unsafe {
            let _ = RegCloseKey(key);
        }
        // `format!("... {kind:?}")` prints the unexpected registry type for the user.
        return Err(WfwcError::Invalid(format!(
            "the machine PATH has registry type {kind:?}, which wfwc will not rewrite\n\
             hint: add the wfwc folder to PATH by hand"
        )));
    }

    // `vec![0u8; size as usize]` allocates a zeroed byte buffer of the reported size.
    let mut buffer = vec![0u8; size as usize];
    // SAFETY: the buffer is exactly the size the call above reported.
    // What: `unsafe { RegQueryValueExW(...) }` reads the value into `buffer`; `Some(buffer.as_mut_ptr())` lends the raw output pointer and `Some(&mut size)` receives the copied size.
    // Why: the registry returns PATH as raw UTF-16 bytes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const read = queryRegistryValue(key, name, buffer);
    // ```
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
    // The handle is closed before error checking because both result paths are done with it.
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
    // What: `.as_chunks::<2>().0.iter().map(|pair| return u16::from_ne_bytes(*pair)).collect()` splits the byte buffer into pairs, decodes each pair natively and collects the wide code units.
    // Why: Windows stores text as UTF-16 code units and the last odd byte is ignored.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const wide = decodeUtf16Bytes(buffer);
    // ```
    let wide: Vec<u16> = buffer
        .as_chunks::<2>()
        .0
        .iter()
        .map(|pair| return u16::from_ne_bytes(*pair))
        .collect();
    // `String::from_utf16_lossy(&wide)` borrows the wide units and replaces malformed units.
    let text = String::from_utf16_lossy(&wide);
    // `text.trim_end_matches('\0').to_string()` removes the trailing null and owns the result; `Ok((..., kind))` returns both text and type.
    return Ok((text.trim_end_matches('\0').to_string(), kind));
}

/// What:
/// `fn write_machine_path` writes `value` back to the machine PATH under its original registry `kind`.
/// Why:
/// preserving `REG_EXPAND_SZ` keeps variables like `%SystemRoot%` working for every other entry.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeMachinePath(value: string, kind: RegistryType): void;
/// ```
fn write_machine_path(
    value: &str,
    kind: REG_VALUE_TYPE,
) -> Result<()> {
    // `HSTRING::from(ENV_KEY)` owns the wide key path; `HKEY::default()` initializes the handle output.
    let path = HSTRING::from(ENV_KEY);
    let mut key = HKEY::default();

    // SAFETY: `path` outlives the call; `key` is closed below.
    // What: `unsafe { RegOpenKeyExW(...) }` opens the environment key for writing with a mutable handle output.
    // Why: writing the PATH value needs a key with `KEY_SET_VALUE`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const { key, opened } = openRegistryKey(HKEY_LOCAL_MACHINE, ENV_KEY, KEY_SET_VALUE);
    // ```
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

    // What: `value.encode_utf16().collect()` encodes the text into owned UTF-16 units and `.push(0)` appends the terminating null.
    // Why: the registry expects a null-terminated UTF-16 string.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const wide = [...encodeUtf16(value), 0];
    // ```
    let mut wide: Vec<u16> = value.encode_utf16().collect();
    wide.push(0);
    // What: `unsafe { std::slice::from_raw_parts(wide.as_ptr().cast::<u8>(), std::mem::size_of_val(&wide[..])) }` views the UTF-16 vector as raw bytes sized in bytes, not code units.
    // Why: `RegSetValueExW` takes a byte pointer and byte count.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const bytes = Buffer.from(wide.buffer);
    // ```
    let bytes = unsafe {
        std::slice::from_raw_parts(wide.as_ptr().cast::<u8>(), std::mem::size_of_val(&wide[..]))
    };

    // `HSTRING::from("Path")` owns the value name.
    let name = HSTRING::from("Path");
    // SAFETY: `bytes` describes `wide` exactly, and `kind` is the type the value
    // already had — preserving REG_EXPAND_SZ is what keeps %SystemRoot% working
    // for every other entry.
    // What: `unsafe { RegSetValueExW(key, PCWSTR(name.as_ptr()), None, kind, Some(bytes)) }` writes the value under the original registry type and returns the status.
    // Why: writing under the original type avoids breaking expandable variables.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const written = setRegistryValue(key, name, kind, bytes);
    // ```
    let written = unsafe { RegSetValueExW(key, PCWSTR(name.as_ptr()), None, kind, Some(bytes)) };
    // SAFETY: closing a key we opened.
    // `let _ = RegCloseKey(key)` releases the handle and discards the status.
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

/// What:
/// `fn broadcast_environment_change` tells running processes the environment changed.
/// Why:
/// without this even newly-launched shells inherit the old PATH from their parent (Explorer) until the next sign-out.
///
/// Best-effort by design:
/// a hung top-level window must not make setup fail,
/// hence the timeout.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function broadcastEnvironmentChange(): void;
/// ```
fn broadcast_environment_change() {
    /// What:
    /// `use windows::Win32::Foundation::{ HWND, LPARAM, WPARAM }` imports the
    /// window handle and parameter wrapper types used by the broadcast call.
    /// Why:
    /// `SendMessageTimeoutW` takes those wrapper types.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // native window-message types would come from an addon.
    /// ```
    use windows::Win32::Foundation::{
        HWND,
        LPARAM,
        WPARAM,
    };
    /// What:
    /// `use windows::Win32::UI::WindowsAndMessaging::{ HWND_BROADCAST, SMTO_ABORTIFHUNG, SendMessageTimeoutW, WM_SETTINGCHANGE }`
    /// imports the broadcast target,
    /// the abort-if-hung flag,
    /// the timed send function and the setting-change message.
    /// Why:
    /// telling every top-level window about an environment change uses those names.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // broadcastMessage(HWND_BROADCAST, WM_SETTINGCHANGE, 'Environment', 5000);
    /// ```
    use windows::Win32::UI::WindowsAndMessaging::{
        HWND_BROADCAST,
        SMTO_ABORTIFHUNG,
        SendMessageTimeoutW,
        WM_SETTINGCHANGE,
    };

    // `HSTRING::from("Environment")` owns the wide parameter string sent with the message.
    let param = HSTRING::from("Environment");
    // SAFETY: `param` outlives the call, and SMTO_ABORTIFHUNG plus a 5s timeout
    // bounds how long an unresponsive window can hold us up.
    // What: `unsafe { SendMessageTimeoutW(...) }` sends the setting-change message to every top-level window; `HWND(HWND_BROADCAST.0)` wraps the broadcast handle and `LPARAM(param.as_ptr() as isize)` borrows the parameter pointer as an integer.
    // Why: notifying Explorer and running shells makes the new PATH visible sooner.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // sendMessageTimeout(HWND_BROADCAST, WM_SETTINGCHANGE, 0, 'Environment', SMTO_ABORTIFHUNG, 5000);
    // ```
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

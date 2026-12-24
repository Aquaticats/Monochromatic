//! What Windows needs before it shows a toast of a program that was not installed as a package:
//! its AppUserModelID,
//! with a name,
//! under the current person's registry.
//! No Start menu shortcut and no COM class:
//! on Windows Server 2025 (build 26100) this key alone lets a toast be shown,
//! updated and pressed while the program runs.
//!
//! The entry shows nowhere by itself,
//! and `unregister` takes it away again.
//! Nothing in this crate calls `register` by itself:
//! the app does.

/// What:
///     `OsStrExt` is the standard library's trait that gives the 16 bit units of a path or name,
///     which exists on Windows only;
///     `as _` brings its methods into scope without a name.
/// Why:
///     The registry takes text as those units.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `text.charCodeAt(index)`.
/// ```
use std::os::windows::ffi::OsStrExt as _;

/// Imports the outside library's text type that Windows calls take.
use ::windows::core::HSTRING;
/// Imports the registry calls and their constants;
/// a `use` with braces takes several names from one place.
use ::windows::Win32::System::Registry::{
    HKEY,
    HKEY_CLASSES_ROOT,
    HKEY_CURRENT_USER,
    KEY_READ,
    KEY_WRITE,
    REG_OPTION_NON_VOLATILE,
    REG_SZ,
    RegCloseKey,
    RegCreateKeyExW,
    RRF_RT_REG_SZ,
    RegDeleteKeyValueW,
    RegDeleteKeyW,
    RegGetValueW,
    RegOpenKeyExW,
    RegSetValueExW,
};
/// Imports the manager of the toasts that are up,
/// which `unregister` empties.
use ::windows::UI::Notifications::ToastNotificationManager;
/// Imports the Windows answer "there is no such key".
use ::windows::Win32::Foundation::ERROR_FILE_NOT_FOUND;

/// Imports what the app says of itself.
use crate::what_every_system_shares::notice::AppIdentity;
/// Imports the reason a registration could not be made.
use crate::what_every_system_shares::notification_error::NotificationError;
/// Imports the sorting of a Windows error.
use crate::windows::toast_errors::explain;

/// The key under which Windows looks up app ids,
/// inside the current person's part of the registry.
const APP_IDS: &str = "Software\\Classes\\AppUserModelId";

/// What:
///     `key_path` is the registry key of this app's id,
///     or an error when the id cannot name one key:
///     a backslash would make keys inside keys,
///     and an empty id would name the list of all apps,
///     which `unregister` must never delete.
///     `Result<HSTRING, NotificationError>` is "a text or the reason".
/// Why:
///     Both functions write or delete exactly this key.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function keyPath(id: string): string // throws
/// ```
pub fn key_path(id: &str) -> Result<HSTRING, NotificationError> {
    // `.contains('\\')` looks for one backslash character.
    if id.is_empty() || id.contains('\\') {
        // `Err` is the failure case; `format!` builds the sentence.
        return Err(NotificationError::Other(format!("not an AppUserModelID: {id:?}")));
    }
    // `Ok` is the success case; `HSTRING::from` makes Windows' kind of text.
    return Ok(HSTRING::from(format!("{APP_IDS}\\{id}")));
}

/// The bytes Windows stores a text value as:
/// 16 bit units ending in a zero.
fn registry_bytes(value: &std::ffi::OsStr) -> Vec<u8> {
    // `.chain([0])` adds the ending zero; `.flat_map` splits each unit into its two bytes.
    return value.encode_wide().chain([0]).flat_map(u16::to_le_bytes).collect();
}

/// Write one text value of an open key.
fn set_text(
    key: HKEY,
    name: &str,
    value: &std::ffi::OsStr,
) -> Result<(), NotificationError> {
    let bytes = registry_bytes(value);
    // `unsafe`: Rust cannot check a call into Windows; the arguments live until it returns.
    let answered = unsafe { RegSetValueExW(key, &HSTRING::from(name), None, REG_SZ, Some(&bytes)) };
    // `.ok()` turns Windows' number into `Result`; `.map_err(explain)` into the caller's reason.
    return answered.ok().map_err(explain);
}

/// The stored bytes of the text value `name` of the current person's key `path`,
/// or `None` when there is none.
fn stored_text(
    path: &HSTRING,
    name: &str,
) -> Option<Vec<u8>> {
    // What:
    //     `let mut size` is filled by Windows with how many bytes the value holds; a first call with no buffer asks
    //     only that. `&mut size` lends it to be written.
    // Why:
    //     A buffer of the right size can then be made.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const stored = registry.get(path, name);
    // ```
    let mut size: u32 = 0;
    let asked = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            path,
            &HSTRING::from(name),
            RRF_RT_REG_SZ,
            None,
            None,
            Some(&mut size),
        )
    };
    // `.ok().is_err()` is "Windows said no".
    if asked.ok().is_err() {
        return None;
    }
    // `vec![0; n]` is a list of n zeros; `usize::try_from` converts the number or fails.
    let mut bytes = vec![0_u8; usize::try_from(size).ok()?];
    // `.as_mut_ptr().cast()` hands Windows the address of the buffer to fill.
    let read = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            path,
            &HSTRING::from(name),
            RRF_RT_REG_SZ,
            None,
            Some(bytes.as_mut_ptr().cast()),
            Some(&mut size),
        )
    };
    if read.ok().is_err() {
        return None;
    }
    // `.truncate` drops what the second call did not fill.
    bytes.truncate(usize::try_from(size).ok()?);
    return Some(bytes);
}

/// What:
///     `is_registered` says whether the key of the app called `id` is there,
///     for the current person or for the whole machine
///     (`HKEY_CLASSES_ROOT` is Windows' joined view of both).
/// Why:
///     Windows accepts a toast of an unknown app and drops it without a word,
///     and `ToastNotifier.Setting` cannot tell an unknown app from a known one that never showed a toast:
///     both answer "Element not found" (seen on Windows Server 2025,
///     build 26100).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isRegistered(id: string): boolean
/// ```
pub fn is_registered(id: &str) -> bool {
    // The part of the path under `Software\\Classes` is the one the joined view starts at.
    if key_path(id).is_err() {
        return false;
    }
    let mut key = HKEY::default();
    // `unsafe`: a call into Windows; `&mut key` lends the handle to be filled.
    let opened = unsafe {
        RegOpenKeyExW(
            HKEY_CLASSES_ROOT,
            &HSTRING::from(format!("AppUserModelId\\{id}")),
            None,
            KEY_READ,
            &mut key,
        )
    };
    if opened.ok().is_err() {
        return false;
    }
    // `let _`: closing an opened key has no answer worth acting on.
    let _ = unsafe { RegCloseKey(key) };
    return true;
}

/// What:
///     `register` makes this app known to Windows' notifications,
///     for the current person only:
///     its id,
///     the name shown on a toast (`app_name`) and,
///     when there is one,
///     the picture shown beside it (`icon_file`).
///     It writes only when the entry is missing or different,
///     and answers whether it wrote.
/// Why:
///     Without the entry every post answers `NoService`,
///     and an app may call this at every start.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function register(identity: AppIdentity): boolean // throws
/// ```
///
/// # Errors
/// An id that is empty or holds a backslash,
/// or a registry call Windows refuses.
pub fn register(identity: &AppIdentity) -> Result<bool, NotificationError> {
    // `?` returns the error to the caller at once.
    let path = key_path(&identity.windows_app_user_model_id)?;
    let name = std::ffi::OsStr::new(&identity.app_name);
    // `.as_ref().map(..)` turns "a file or nothing" into "its bytes or nothing".
    let icon = identity.icon_file.as_ref().map(|file| return registry_bytes(file.as_os_str()));
    // `Some(..)` wraps the expected bytes, so "no value" and "another value" both differ.
    if stored_text(&path, "DisplayName") == Some(registry_bytes(name)) && stored_text(&path, "IconUri") == icon {
        return Ok(false);
    }
    // `HKEY::default()` is an empty handle for Windows to fill.
    let mut key = HKEY::default();
    // `unsafe`: a call into Windows; `&mut key` lends the handle to be filled.
    let opened = unsafe {
        RegCreateKeyExW(
            HKEY_CURRENT_USER,
            &path,
            None,
            None,
            REG_OPTION_NON_VOLATILE,
            KEY_WRITE,
            None,
            &mut key,
            None,
        )
    };
    opened.ok().map_err(explain)?;
    let mut written = set_text(key, "DisplayName", name);
    // `if let Some(file)` runs only when there is an icon file.
    if written.is_ok()
        && let Some(file) = identity.icon_file.as_ref()
    {
        written = set_text(key, "IconUri", file.as_os_str());
    }
    // `unsafe`: the handle is closed once, also after a failed write; its answer changes nothing.
    let _ = unsafe { RegCloseKey(key) };
    if identity.icon_file.is_none() {
        // `let _`: deleting a value that is not there answers "not found", which is as wanted.
        let _ = unsafe { RegDeleteKeyValueW(HKEY_CURRENT_USER, &path, &HSTRING::from("IconUri")) };
    }
    // `.map(|()| true)` swaps the empty success for "it wrote".
    return written.map(|()| return true);
}

/// What:
///     `unregister` takes this app's toasts out of the notification center
///     and deletes the key `register` made.
///     An app that was never registered is left as it is.
/// Why:
///     The undoing of `register`,
///     for an uninstaller or a setting.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function unregister(identity: AppIdentity): void // throws
/// ```
///
/// # Errors
/// As `register`.
pub fn unregister(identity: &AppIdentity) -> Result<(), NotificationError> {
    let path = key_path(&identity.windows_app_user_model_id)?;
    let id = HSTRING::from(identity.windows_app_user_model_id.as_str());
    // `.and_then` goes on only after a success; the toasts must go while the id is still known.
    let cleared = ToastNotificationManager::History().and_then(|history| return history.ClearWithId(&id));
    if let Err(error) = cleared {
        // `%error` writes the error as its readable text.
        tracing::debug!(error = %error, "the app's toasts could not be cleared before unregistering");
    }
    // `unsafe`: a call into Windows; it deletes a key that has no keys inside, which ours never has.
    let deleted = unsafe { RegDeleteKeyW(HKEY_CURRENT_USER, &path) };
    if deleted == ERROR_FILE_NOT_FOUND {
        // `Ok(())` is success with nothing to hand back.
        return Ok(());
    }
    return deleted.ok().map_err(explain);
}

/// Tests of the key's name.
#[cfg(test)]
#[path = "registration_tests.rs"]
mod tests;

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
///     `OsStrExt` is the standard library's Windows-only trait that gives the 16 bit units of a path or name;
///     `as _` brings its methods in without a name.
/// Why:
///     The registry takes text as those units.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `text.charCodeAt(index)`.
/// ```
use std::os::windows::ffi::OsStrExt as _;

/// What:
///     `HSTRING` is Windows' own kind of text,
///     in 16 bit units.
/// Why:
///     The registry calls take names in it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a string.
/// ```
use ::windows::core::HSTRING;

/// What:
///     `HKEY` is a handle of an open registry key.
/// Why:
///     A key is opened before it is written.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type KeyHandle = number;
/// ```
use ::windows::Win32::System::Registry::HKEY;

/// What:
///     `HKEY_CLASSES_ROOT` is Windows' joined view of the classes of the person and of the machine.
/// Why:
///     An app registered for the whole machine counts too.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // A constant of the registry.
/// ```
use ::windows::Win32::System::Registry::HKEY_CLASSES_ROOT;

/// What:
///     `HKEY_CURRENT_USER` is the part of the registry that belongs to the signed-in person.
/// Why:
///     The entry is the person's own and needs no raised rights.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // A constant of the registry.
/// ```
use ::windows::Win32::System::Registry::HKEY_CURRENT_USER;

/// What:
///     `KEY_READ` asks for a key that can be read.
/// Why:
///     The question whether the key is there only reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// 'r'
/// ```
use ::windows::Win32::System::Registry::KEY_READ;

/// What:
///     `KEY_WRITE` asks for a key that can be written.
/// Why:
///     The values are written.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// 'w'
/// ```
use ::windows::Win32::System::Registry::KEY_WRITE;

/// What:
///     `REG_OPTION_NON_VOLATILE` makes a key that outlasts a restart.
/// Why:
///     The registration stays after a restart.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // An ordinary file, not a temporary one.
/// ```
use ::windows::Win32::System::Registry::REG_OPTION_NON_VOLATILE;

/// What:
///     `REG_SZ` marks a value as text.
/// Why:
///     The name and the icon path are texts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// 'string'
/// ```
use ::windows::Win32::System::Registry::REG_SZ;

/// What:
///     `RegCloseKey` closes an open key.
/// Why:
///     Each opened key is closed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// handle.close()
/// ```
use ::windows::Win32::System::Registry::RegCloseKey;

/// What:
///     `RegCreateKeyExW` opens a key,
///     making it when it is not there.
/// Why:
///     The first registration makes the key.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// mkdirSync(path, { recursive: true })
/// ```
use ::windows::Win32::System::Registry::RegCreateKeyExW;

/// What:
///     `RRF_RT_REG_SZ` asks to read a value only if it is text.
/// Why:
///     Only a text can be equal to what would be written.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// typeof value === 'string'
/// ```
use ::windows::Win32::System::Registry::RRF_RT_REG_SZ;

/// What:
///     `RegDeleteKeyValueW` deletes one value of a key.
/// Why:
///     An icon the app no longer names is taken away.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// delete key[name]
/// ```
use ::windows::Win32::System::Registry::RegDeleteKeyValueW;

/// What:
///     `RegDeleteKeyW` deletes a key that holds no keys.
/// Why:
///     `unregister` removes the key.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// rmdirSync(path)
/// ```
use ::windows::Win32::System::Registry::RegDeleteKeyW;

/// What:
///     `RegGetValueW` reads one value of a key.
/// Why:
///     An entry that is already right is not written again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// key[name]
/// ```
use ::windows::Win32::System::Registry::RegGetValueW;

/// What:
///     `RegOpenKeyExW` opens a key that is already there.
/// Why:
///     The question whether the app is registered.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// openSync(path)
/// ```
use ::windows::Win32::System::Registry::RegOpenKeyExW;

/// What:
///     `RegSetValueExW` writes one value of an open key.
/// Why:
///     The name and the icon are written.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// key[name] = value
/// ```
use ::windows::Win32::System::Registry::RegSetValueExW;

/// What:
///     `ToastNotificationManager` is Windows' door to an app's toasts:
///     it shows them and lists and removes the ones that are up.
/// Why:
///     `unregister` takes the app's toasts away first.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // The Notification constructor and registration.getNotifications().
/// ```
use ::windows::UI::Notifications::ToastNotificationManager;

/// What:
///     `ERROR_FILE_NOT_FOUND` is the Windows number for "there is no such thing".
/// Why:
///     Undoing what was never done succeeds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// 'ENOENT'
/// ```
use ::windows::Win32::Foundation::ERROR_FILE_NOT_FOUND;

/// What:
///     `AppIdentity` is who the app is to each system.
/// Why:
///     It holds the id,
///     the name and the icon.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { AppIdentity } from '../what_every_system_shares/notice';
/// ```
use crate::what_every_system_shares::notice::AppIdentity;

/// What:
///     `NotificationError` is this crate's closed set of reasons a notification could not be had.
/// Why:
///     The calls of this file fail with it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { NotificationError } from '../what_every_system_shares/notification_error';
/// ```
use crate::what_every_system_shares::notification_error::NotificationError;

/// What:
///     `explain` sorts a Windows error into a reason a caller can act on.
/// Why:
///     A refused registry call gets a reason.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { explain } from './toast_errors';
/// ```
use crate::windows::toast_errors::explain;

/// What:
///     The key under which Windows looks up app ids,
///     inside the current person's part of the registry.
///     `const` is a value fixed when the program is built;
///     its type is written after the colon.
/// Why:
///     Both the writing and the reading use this path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NAME = value;
/// ```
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
    // What:
    //     `Err(...)` builds the failure case of `Result`.
    // Why:
    //     Such an id is refused.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // throw error;
    // ```
    if id.is_empty() || id.contains('\\') {
        // `Err` is the failure case; `format!` builds the sentence.
        return Err(NotificationError::Other(format!(
            "not an AppUserModelID: {id:?}"
        )));
    }
    // What:
    //     `Ok(...)` builds the success case of `Result`.
    // Why:
    //     The path goes to the registry calls.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return value;
    // ```
    return Ok(HSTRING::from(format!("{APP_IDS}\\{id}")));
}

/// What:
///     The bytes Windows stores a text value as:
///     16 bit units ending in a zero.
///     `Vec<T>` is a growable list;
///     `Vec::new()` and `vec![..]` build one.
///     Its sibling `&[T]` only borrows a list.
/// Why:
///     The registry takes bytes,
///     and the stored value is compared in the same form.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// T[]
/// ```
fn registry_bytes(value: &std::ffi::OsStr) -> Vec<u8> {
    // `.chain([0])` adds the ending zero; `.flat_map` splits each unit into its two bytes.
    return value
        .encode_wide()
        .chain([0])
        .flat_map(u16::to_le_bytes)
        .collect();
}

/// Write one text value of an open key.
fn set_text(
    key: HKEY,
    name: &str,
    value: &std::ffi::OsStr,
) -> Result<(), NotificationError> {
    let bytes = registry_bytes(value);
    // What:
    //     `unsafe { ... }` marks a call Rust cannot check, here a call straight into Windows.
    // Why:
    //     The arguments live until the call returns.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // // No counterpart: a native add-on call.
    // ```
    let answered = unsafe { RegSetValueExW(key, &HSTRING::from(name), None, REG_SZ, Some(&bytes)) };
    // What:
    //     `.map(f)` changes the value inside a `Result` or `Option` and leaves failure or nothing as it is; `.map_err(f)` changes only the failure.
    // Why:
    //     Windows' error becomes the caller's reason.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // value === undefined ? undefined : f(value)
    // ```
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
    // What:
    //     `&value` lends the value to the call without giving it away; `&mut value` lends it so it can be changed.
    // Why:
    //     Windows writes the needed size into `size`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // // Built in: TS passes objects by reference.
    // ```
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
        // What:
        //     `None` is the empty case of `Option`.
        // Why:
        //     No value is stored.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // undefined
        // ```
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
    // What:
    //     `Option<T>` is a value of type `T` or nothing; `Some(...)` is the case with a value.
    // Why:
    //     These are the stored bytes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // T | undefined
    // ```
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
    // What:
    //     `?` after a `Result`: on success it takes the value out, on failure it leaves this function at once with that error.
    // Why:
    //     A bad id ends the call before anything is written.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const value = call(); // a throw leaves the function
    // ```
    let path = key_path(&identity.windows_app_user_model_id)?;
    let name = std::ffi::OsStr::new(&identity.app_name);
    // What:
    //     `|input| ...` is a function written in place; `move` before it makes it take the variables it uses with it instead of borrowing them.
    // Why:
    //     The path is turned into the bytes it would be stored as.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // (input) => ...
    // ```
    let icon = identity
        .icon_file
        .as_ref()
        .map(|file| return registry_bytes(file.as_os_str()));
    // `Some(..)` wraps the expected bytes, so "no value" and "another value" both differ.
    if stored_text(&path, "DisplayName") == Some(registry_bytes(name))
        && stored_text(&path, "IconUri") == icon
    {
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
        // What:
        //     `if let Some(x) = value` runs its block only when there is a value, and names it `x`.
        // Why:
        //     The icon is written only when there is one.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (value !== undefined) { const x = value; }
        // ```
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

/// The value name Windows requires on a URI scheme's key.
const URL_PROTOCOL: &str = "URL Protocol";

/// The default value name of a registry key.
const DEFAULT_VALUE: &str = "";

/// What:
///     `toast_body_command` is the command of the toast click scheme:
///     the quoted path of the player and nothing else,
///     with no `%1` and so no argument taken from the address.
/// Why:
///     Any page or program can call the scheme,
///     so the address is a constant and nothing in it is used.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const toastBodyCommand = (executable: string): string => `"${executable}"`;
/// ```
fn toast_body_command(executable: &std::path::Path) -> std::ffi::OsString {
    let mut command = std::ffi::OsString::from("\"");
    command.push(executable);
    command.push("\"");
    return command;
}

/// Delete `path` when it is there;
/// a missing key is already what was wanted.
fn delete_key_if_there(path: &HSTRING) -> Result<(), NotificationError> {
    let deleted = unsafe { RegDeleteKeyW(HKEY_CURRENT_USER, path) };
    if deleted == ERROR_FILE_NOT_FOUND {
        return Ok(());
    }
    return deleted.ok().map_err(explain);
}

/// What:
///     `scheme_key_path` names the registry key of the app's toast body scheme,
///     or an error when the scheme cannot name one key under `Software\Classes`.
/// Why:
///     Both the writing and the reading use this path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function schemeKeyPath(scheme: string): string // throws
/// ```
fn scheme_key_path(scheme: &str) -> Result<String, NotificationError> {
    let valid = scheme
        .as_bytes()
        .first()
        .is_some_and(u8::is_ascii_alphabetic)
        && scheme
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'+' | b'-' | b'.'));
    if !valid {
        return Err(NotificationError::Other(format!(
            "not a URI scheme: {scheme:?}"
        )));
    }
    return Ok(format!("Software\\Classes\\{scheme}"));
}

/// What:
///     `register_toast_body_scheme` writes the identity's Windows toast body scheme for the current person:
///     `URL Protocol` on the scheme key,
///     and under `shell\open\command` the app's quoted path alone.
///     It writes only when an entry is missing or different,
///     and answers whether it wrote.
///     An identity with no scheme writes nothing.
/// Why:
///     A click on a toast's body launches the scheme,
///     which is a later start of the app with the right to take the foreground.
///     The installer writes the same entries and its uninstaller removes them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function registerToastBodyScheme(identity: AppIdentity, executable: string): boolean // throws
/// ```
///
/// # Errors
/// An empty executable path,
/// a scheme that cannot name a registry key,
/// or a registry call Windows refuses.
pub fn register_toast_body_scheme(
    identity: &AppIdentity,
    executable: &std::path::Path,
) -> Result<bool, NotificationError> {
    let Some(scheme) = identity.windows_toast_body_scheme.as_deref() else {
        return Ok(false);
    };
    if executable.as_os_str().is_empty() {
        return Err(NotificationError::Other("the app's path is empty".to_string()));
    }
    let scheme_path = HSTRING::from(scheme_key_path(scheme)?);
    let command_path = HSTRING::from(format!("{}\\shell\\open\\command", scheme_key_path(scheme)?));
    let empty = std::ffi::OsStr::new("");
    let command = toast_body_command(executable);
    if stored_text(&scheme_path, URL_PROTOCOL) == Some(registry_bytes(empty))
        && stored_text(&command_path, DEFAULT_VALUE) == Some(registry_bytes(command.as_os_str()))
    {
        return Ok(false);
    }
    let mut key = HKEY::default();
    let opened = unsafe {
        RegCreateKeyExW(
            HKEY_CURRENT_USER,
            &scheme_path,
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
    let protocol_set = set_text(key, URL_PROTOCOL, empty);
    let _ = unsafe { RegCloseKey(key) };
    protocol_set?;
    let mut command_key = HKEY::default();
    let opened = unsafe {
        RegCreateKeyExW(
            HKEY_CURRENT_USER,
            &command_path,
            None,
            None,
            REG_OPTION_NON_VOLATILE,
            KEY_WRITE,
            None,
            &mut command_key,
            None,
        )
    };
    opened.ok().map_err(explain)?;
    let command_set = set_text(command_key, DEFAULT_VALUE, command.as_os_str());
    let _ = unsafe { RegCloseKey(command_key) };
    command_set?;
    return Ok(true);
}

/// What:
///     `unregister_toast_body_scheme` deletes the identity's toast body scheme keys,
///     innermost first.
///     A scheme that is not there is left as it is;
///     an identity with no scheme has nothing to delete.
/// Why:
///     The undoing of `register_toast_body_scheme`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function unregisterToastBodyScheme(identity: AppIdentity): void // throws
/// ```
///
/// # Errors
/// As `register`.
pub fn unregister_toast_body_scheme(identity: &AppIdentity) -> Result<(), NotificationError> {
    let Some(scheme) = identity.windows_toast_body_scheme.as_deref() else {
        return Ok(());
    };
    let base = scheme_key_path(scheme)?;
    for path in [
        format!("{base}\\shell\\open\\command"),
        format!("{base}\\shell\\open"),
        format!("{base}\\shell"),
        base,
    ] {
        delete_key_if_there(&HSTRING::from(path))?;
    }
    return Ok(());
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
    // What:
    //     `.and_then(f)` goes on with a second step that can itself fail, only when the first succeeded.
    // Why:
    //     The toasts go while the id is still known.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await first().then(second)
    // ```
    let cleared =
        ToastNotificationManager::History().and_then(|history| return history.ClearWithId(&id));
    // What:
    //     `tracing::debug!` writes a log line with named values; `%value` writes it as readable text and `?value` in its debugging form.
    // Why:
    //     A failed clearing is noted and the key is still deleted.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // logger.debug({ value });
    // ```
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

/// What:
///     Tests of the key's name.
///     `#[cfg(test)]` compiles the next item only for tests;
///     `#[path]` names the file the module is read from.
/// Why:
///     The tests see the key path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // progress.test.ts beside progress.ts
/// ```
#[cfg(test)]
#[path = "registration_tests.rs"]
mod tests;

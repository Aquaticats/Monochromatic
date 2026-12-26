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
/// The COM class id Windows activates when a toast is clicked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { WINDOWS_TOAST_ACTIVATOR_CLASS_ID } from '../lib';
/// ```
use crate::WINDOWS_TOAST_ACTIVATOR_CLASS_ID;
/// Shell link and property store calls for the Start menu shortcut.
use windows::Win32::Storage::EnhancedStorage::{
    PKEY_AppUserModel_ID,
    PKEY_AppUserModel_ToastActivatorCLSID,
};
use windows::Win32::System::Com::StructuredStorage::{
    PROPVARIANT,
    PROPVARIANT_0,
    PROPVARIANT_0_0,
    PROPVARIANT_0_0_0,
};
use windows::Win32::System::Com::{
    CLSCTX_INPROC_SERVER,
    CoCreateInstance,
    CoTaskMemFree,
    IPersistFile,
};
use windows::Win32::System::Variant::{
    VT_CLSID,
    VT_LPWSTR,
};
use windows::Win32::UI::Shell::PropertiesSystem::IPropertyStore;
use windows::Win32::UI::Shell::{
    FOLDERID_Programs,
    IShellLinkW,
    SHGetKnownFolderPath,
    ShellLink,
};
use windows::core::{
    Interface as _,
    PWSTR,
};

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
    return stored_text_at(HKEY_CURRENT_USER, path, name);
}

/// The stored bytes of the text value `name` of `root`'s key `path`.
fn stored_text_at(
    root: HKEY,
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
            root,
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
            root,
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

/// The registry path of the toast activator class.
fn activator_class_path() -> HSTRING {
    return HSTRING::from(format!("Software\\Classes\\CLSID\\{WINDOWS_TOAST_ACTIVATOR_CLASS_ID}"));
}

/// The registry path of the toast activator class's LocalServer32 key.
fn activator_local_server_path() -> HSTRING {
    return HSTRING::from(format!(
        "Software\\Classes\\CLSID\\{WINDOWS_TOAST_ACTIVATOR_CLASS_ID}\\LocalServer32"
    ));
}

/// The command Windows runs to start the toast activator when the player is not running.
fn activator_command() -> Option<String> {
    let exe = std::env::current_exe().ok()?;
    return Some(format!("\"{}\" -Embedding", exe.display()));
}

/// Write the LocalServer32 default value of the toast activator class.
fn write_activator_command(command: &str) -> Result<(), NotificationError> {
    let mut key = HKEY::default();
    let path = activator_local_server_path();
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
    let written = set_text(key, "", std::ffi::OsStr::new(command));
    let _ = unsafe { RegCloseKey(key) };
    return written;
}

/// Delete one key of the current person,
/// ignoring one that is not there.
fn delete_key(path: &HSTRING) -> Result<(), NotificationError> {
    let deleted = unsafe { RegDeleteKeyW(HKEY_CURRENT_USER, path) };
    if deleted == ERROR_FILE_NOT_FOUND {
        return Ok(());
    }
    return deleted.ok().map_err(explain);
}

/// The CLSID in the binary form the shortcut property takes.
fn activator_guid() -> windows::core::GUID {
    return windows::core::GUID::from_u128(0x6530226e_3368_47d6_8c3e_a6292772aec8);
}

/// Write the Start menu shortcut that names the app's toast activator class.
/// Works with and without the setup file;
/// the setup's own shortcut has the same path.
fn ensure_start_menu_shortcut(
    identity: &AppIdentity,
    exe: &std::path::Path,
) {
    let name = format!("{}.lnk", identity.app_name);
    let programs = match unsafe { SHGetKnownFolderPath(&FOLDERID_Programs, Default::default(), None) } {
        Ok(path) => path,
        Err(error) => {
            tracing::warn!(%error, "the Start menu folder could not be found");
            return;
        }
    };
    let folder = unsafe { programs.to_string() }.unwrap_or_default();
    unsafe { CoTaskMemFree(Some(programs.0.cast())) };
    let shortcut = std::path::Path::new(&folder).join(name);
    tracing::debug!(path = %shortcut.display(), "preparing the Start menu shortcut for toasts");
    if let Some(parent) = shortcut.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let exe_text = HSTRING::from(exe.as_os_str());
    let shortcut_text = HSTRING::from(shortcut.as_os_str());
    let created = unsafe {
        CoCreateInstance::<_, IShellLinkW>(&ShellLink, None, CLSCTX_INPROC_SERVER)
            .and_then(|link| {
                tracing::debug!("the shell link object was created");
                link.SetPath(&exe_text)?;
                link.SetArguments(&HSTRING::from(""))?;
                let store: IPropertyStore = link.cast()?;
                tracing::debug!("the shell link has a property store");
                let id = HSTRING::from(identity.windows_app_user_model_id.as_str());
                let id_value = PROPVARIANT {
                    Anonymous: PROPVARIANT_0 {
                        Anonymous: std::mem::ManuallyDrop::new(PROPVARIANT_0_0 {
                            vt: VT_LPWSTR,
                            Anonymous: PROPVARIANT_0_0_0 {
                                pwszVal: PWSTR(id.as_ptr() as *mut u16),
                            },
                            ..Default::default()
                        }),
                    },
                };
                let key_id = PKEY_AppUserModel_ID;
                store.SetValue(&raw const key_id, &raw const id_value)?;
                tracing::debug!("the shortcut has the app id");
                let mut class_id = activator_guid();
                let class_value = PROPVARIANT {
                    Anonymous: PROPVARIANT_0 {
                        Anonymous: std::mem::ManuallyDrop::new(PROPVARIANT_0_0 {
                            vt: VT_CLSID,
                            Anonymous: PROPVARIANT_0_0_0 {
                                puuid: &raw mut class_id,
                            },
                            ..Default::default()
                        }),
                    },
                };
                let key_class = PKEY_AppUserModel_ToastActivatorCLSID;
                store.SetValue(&raw const key_class, &raw const class_value)?;
                tracing::debug!("the shortcut has the toast activator class");
                store.Commit()?;
                let file: IPersistFile = link.cast()?;
                file.Save(&shortcut_text, true)?;
                Ok(())
            })
    };
    match created {
        Ok(()) => tracing::debug!(path = %shortcut.display(), "the Start menu shortcut carries the toast activator"),
        Err(error) => tracing::warn!(%error, "the Start menu shortcut for toasts could not be written"),
    }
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
    let command = activator_command();
    let activator_matches = stored_text(&path, "CustomActivator")
        == Some(registry_bytes(std::ffi::OsStr::new(WINDOWS_TOAST_ACTIVATOR_CLASS_ID)));
    let server_matches = command.as_deref().is_some_and(|text| {
        return stored_text_at(HKEY_CURRENT_USER, &activator_local_server_path(), "")
            == Some(registry_bytes(std::ffi::OsStr::new(text)));
    });
    if let Ok(exe) = std::env::current_exe() {
        ensure_start_menu_shortcut(identity, &exe);
    }
    // `Some(..)` wraps the expected bytes, so "no value" and "another value" both differ.
    if stored_text(&path, "DisplayName") == Some(registry_bytes(name))
        && stored_text(&path, "IconUri") == icon
        && activator_matches
        && server_matches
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
    if written.is_ok() {
        written = set_text(
            key,
            "CustomActivator",
            std::ffi::OsStr::new(WINDOWS_TOAST_ACTIVATOR_CLASS_ID),
        );
    }
    // `unsafe`: the handle is closed once, also after a failed write; its answer changes nothing.
    let _ = unsafe { RegCloseKey(key) };
    if identity.icon_file.is_none() {
        // `let _`: deleting a value that is not there answers "not found", which is as wanted.
        let _ = unsafe { RegDeleteKeyValueW(HKEY_CURRENT_USER, &path, &HSTRING::from("IconUri")) };
    }
    if written.is_ok() {
        if let Some(text) = command.as_deref() {
            written = write_activator_command(text);
        } else {
            written = Err(NotificationError::Other(
                "the player's executable path could not be read".to_string(),
            ));
        }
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
    let app_deleted = if deleted == ERROR_FILE_NOT_FOUND {
        Ok(())
    } else {
        deleted.ok().map_err(explain)
    };
    app_deleted?;
    delete_key(&activator_local_server_path())?;
    return delete_key(&activator_class_path());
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

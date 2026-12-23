//! What:
//!     The one machine-wide registry place where wfwc keeps the few values that must survive removal:
//!     kept decisions,
//!     the unfinished-removal marker,
//!     its counts and the recording state before setup.
//! Why:
//!     HKLM\SOFTWARE\wfwc can be changed only by the system account and administrators,
//!     goes in one step and leaves no file directly in ProgramData for an ordinary user to pre-create.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function readValue(name: string): string | undefined
//! export function writeValue(name: string, text: string): void
//! export function deleteValue(name: string): void
//! export function deleteKeyWhenEmpty(): void
//! ```

/// What:
///     `ERROR_FILE_NOT_FOUND, ERROR_PATH_NOT_FOUND, ERROR_SUCCESS` are the registry status values this file checks.
/// Why:
///     An absent key or value is normal and only success proceeds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native Win32 error constants.
/// ```
use windows::Win32::Foundation::{
    ERROR_FILE_NOT_FOUND,
    ERROR_PATH_NOT_FOUND,
    ERROR_SUCCESS,
};
/// What:
///     `HKEY, HKEY_LOCAL_MACHINE, KEY_READ, KEY_WRITE, REG_OPTION_NON_VOLATILE, REG_SZ, REG_VALUE_TYPE, RegCloseKey, RegCreateKeyExW, RegDeleteTreeW, RegDeleteValueW, RegOpenKeyExW, RegQueryValueExW, RegSetValueExW`
///     are the registry handles,
///     access rights,
///     value types and calls this file uses.
/// Why:
///     Every value under the one key is read,
///     written and deleted through these raw Windows calls.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native Win32 registry calls.
/// ```
use windows::Win32::System::Registry::{
    HKEY,
    HKEY_LOCAL_MACHINE,
    KEY_READ,
    KEY_WRITE,
    REG_OPTION_NON_VOLATILE,
    REG_SZ,
    REG_VALUE_TYPE,
    RegCloseKey,
    RegCreateKeyExW,
    RegDeleteTreeW,
    RegDeleteValueW,
    RegOpenKeyExW,
    RegQueryValueExW,
    RegSetValueExW,
};
/// What:
///     `HSTRING, PCWSTR` own and lend the UTF-16 key and value names given to Windows.
/// Why:
///     Registry calls take wide names that live through each call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // UTF-16 string helpers for the Win32 boundary.
/// ```
use windows::core::{
    HSTRING,
    PCWSTR,
};

/// What:
///     `STORE_KEY` is the registry key only administrators and the system account may change.
/// Why:
///     It sits under HKLM\SOFTWARE so an ordinary user can read it but never write what wfwc believes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const STORE_KEY = 'SOFTWARE\\wfwc';
/// ```
pub(crate) const STORE_KEY: &str = r"SOFTWARE\wfwc";
/// What:
///     `KEPT_ANSWERS_VALUE` holds the decisions a person chose to keep when removing wfwc.
/// Why:
///     Setup reads it back and gives those decisions back to the service.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const KEPT_ANSWERS_VALUE = 'KeptAnswers';
/// ```
pub(crate) const KEPT_ANSWERS_VALUE: &str = "KeptAnswers";
/// What:
///     `UNINSTALL_IN_PROGRESS_VALUE` marks a removal that stopped before finishing.
/// Why:
///     Every command sees the mark and points the person to finish the removal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const UNINSTALL_IN_PROGRESS_VALUE = 'UninstallInProgress';
/// ```
pub(crate) const UNINSTALL_IN_PROGRESS_VALUE: &str = "UninstallInProgress";
/// What:
///     `UNINSTALL_SNAPSHOT_VALUE` holds the decision counts of a removal that stopped.
/// Why:
///     A retry shows the same counts after the service is already stopped.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const UNINSTALL_SNAPSHOT_VALUE = 'UninstallSnapshot';
/// ```
pub(crate) const UNINSTALL_SNAPSHOT_VALUE: &str = "UninstallSnapshot";
/// What:
///     `RECORDING_MARKER_VALUE` holds whether Windows recorded refusals before setup switched it on.
/// Why:
///     Removal restores that setting when setup changed it and must read it from a protected place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RECORDING_MARKER_VALUE = 'RecordingWasOnBeforeSetup';
/// ```
pub(crate) const RECORDING_MARKER_VALUE: &str = "RecordingWasOnBeforeSetup";

/// What:
///     `RECORDING_STATE_VALUE` holds whether setup last left Windows recording refusals.
/// Why:
///     A stopped service cannot answer,
///     and a non-elevated prompt may not read Windows' audit policy.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RECORDING_STATE_VALUE = 'RecordingState';
/// ```
pub(crate) const RECORDING_STATE_VALUE: &str = "RecordingState";
/// What:
///     `VALUE_NAMES` lists every value this store may hold.
/// Why:
///     Deleting the key when it is empty checks that no value wfwc knows still needs to stay.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const VALUE_NAMES = [KEPT_ANSWERS_VALUE, UNINSTALL_IN_PROGRESS_VALUE, UNINSTALL_SNAPSHOT_VALUE, RECORDING_MARKER_VALUE, RECORDING_STATE_VALUE];
/// ```
const VALUE_NAMES: [&str; 5] = [
    KEPT_ANSWERS_VALUE,
    UNINSTALL_IN_PROGRESS_VALUE,
    UNINSTALL_SNAPSHOT_VALUE,
    RECORDING_MARKER_VALUE,
    RECORDING_STATE_VALUE,
];

/// What:
///     `store_key` is the path of the key every function here works on.
/// Why:
///     One place decides it,
///     so that the tests can put another key in its place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function storeKey(): string { return STORE_KEY; }
/// ```
#[cfg(not(test))]
fn store_key() -> HSTRING {
    return HSTRING::from(STORE_KEY);
}

/// What:
///     `store_key` is a key of its own for each test,
///     named after the process and the thread the test runs in.
/// Why:
///     The real key holds what the owner of a PC decided,
///     and a test that cleans up after itself would delete it.
///     Tests that run at the same time would read each other's decisions as well.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function storeKey(): string { return `${STORE_KEY}-test-${process.pid}-${threadId}`; }
/// ```
#[cfg(test)]
fn store_key() -> HSTRING {
    let process: u32 = std::process::id();
    let thread: std::thread::ThreadId = std::thread::current().id();
    return HSTRING::from(format!("{STORE_KEY}-test-{process}-{thread:?}"));
}

/// What:
///     `open_key` opens the wfwc store key for reading or writing and treats absence as no key.
/// Why:
///     Reading an absent store means empty state,
///     while every other Windows error is reported plainly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function openKey(access: REG_SAM_FLAGS): HKEY | undefined
/// ```
fn open_key(
    access: windows::Win32::System::Registry::REG_SAM_FLAGS
) -> Result<Option<HKEY>, String> {
    let path: HSTRING = store_key();
    let mut key: HKEY = HKEY::default();
    // SAFETY: the wide key path outlives the call and the opened key is returned or closed by the caller.
    let opened = unsafe {
        RegOpenKeyExW(
            HKEY_LOCAL_MACHINE,
            PCWSTR(path.as_ptr()),
            None,
            access,
            &mut key,
        )
    };
    if opened == ERROR_SUCCESS {
        return Ok(Some(key));
    }
    if opened == ERROR_FILE_NOT_FOUND || opened == ERROR_PATH_NOT_FOUND {
        return Ok(None);
    }
    return Err(format!(
        "cannot open the wfwc registry key: Windows error {}",
        opened.0
    ));
}

/// What:
///     `write_string_value` writes one text value into the wfwc store key,
///     creating the key when it does not exist.
/// Why:
///     One write path keeps every value a plain REG_SZ that needs no temporary file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeStringValue(name: string, value: string): void
/// ```
pub(crate) fn write_string_value(
    name: &str,
    value: &str,
) -> Result<(), String> {
    let path: HSTRING = store_key();
    let mut key: HKEY = HKEY::default();
    // SAFETY: the wide key path outlives the call and the opened key is closed below.
    let status = unsafe {
        RegCreateKeyExW(
            HKEY_LOCAL_MACHINE,
            PCWSTR(path.as_ptr()),
            None,
            PCWSTR::null(),
            REG_OPTION_NON_VOLATILE,
            KEY_WRITE,
            None,
            &mut key,
            None,
        )
    };
    if status != ERROR_SUCCESS {
        return Err(format!(
            "cannot create the wfwc registry key: Windows error {}",
            status.0
        ));
    }
    let name_wide: HSTRING = HSTRING::from(name);
    let mut wide: Vec<u16> = value.encode_utf16().collect();
    wide.push(0);
    let mut bytes: Vec<u8> = Vec::new();
    for unit in &wide {
        bytes.extend_from_slice(&unit.to_le_bytes());
    }
    // SAFETY: the key is open and the wide name and value bytes outlive the call.
    let written = unsafe {
        RegSetValueExW(
            key,
            PCWSTR(name_wide.as_ptr()),
            None,
            REG_SZ,
            Some(bytes.as_slice()),
        )
    };
    // SAFETY: the key came from RegCreateKeyExW and is closed once.
    unsafe {
        let _ = RegCloseKey(key);
    }
    if written != ERROR_SUCCESS {
        return Err(format!(
            "cannot write the wfwc registry value {name}: Windows error {}",
            written.0
        ));
    }
    return Ok(());
}

/// What:
///     `read_string_value` reads one text value from the wfwc store key.
/// Why:
///     An absent key,
///     absent value or other registry type all mean no value to wfwc.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readStringValue(name: string): string | undefined
/// ```
pub(crate) fn read_string_value(name: &str) -> Option<String> {
    let key: HKEY = match open_key(KEY_READ) {
        Ok(Some(key)) => key,
        _ => return None,
    };
    let name_wide: HSTRING = HSTRING::from(name);
    let mut kind: REG_VALUE_TYPE = REG_VALUE_TYPE::default();
    let mut size: u32 = 0;
    // SAFETY: the key is open and the first query asks only for type and size.
    let sized = unsafe {
        RegQueryValueExW(
            key,
            PCWSTR(name_wide.as_ptr()),
            None,
            Some(&mut kind),
            None,
            Some(&mut size),
        )
    };
    if sized != ERROR_SUCCESS || kind != REG_SZ || size == 0 {
        // SAFETY: the key came from RegOpenKeyExW and is closed once.
        unsafe {
            let _ = RegCloseKey(key);
        }
        return None;
    }
    let mut bytes: Vec<u8> = vec![0u8; size as usize];
    // SAFETY: the buffer has the size the first query asked for.
    let read = unsafe {
        RegQueryValueExW(
            key,
            PCWSTR(name_wide.as_ptr()),
            None,
            Some(&mut kind),
            Some(bytes.as_mut_ptr()),
            Some(&mut size),
        )
    };
    // SAFETY: the key came from RegOpenKeyExW and is closed once.
    unsafe {
        let _ = RegCloseKey(key);
    }
    if read != ERROR_SUCCESS || kind != REG_SZ {
        return None;
    }
    let usable: usize = (size as usize / 2) * 2;
    let mut words: Vec<u16> = Vec::new();
    let (pairs, _) = bytes[..usable].as_chunks::<2>();
    for pair in pairs {
        words.push(u16::from_le_bytes(*pair));
    }
    while words.last() == Some(&0) {
        words.pop();
    }
    return Some(String::from_utf16_lossy(words.as_slice()));
}

/// What:
///     `value_exists` says whether one named value is present in the wfwc store key.
/// Why:
///     The unfinished-removal mark and kept decisions are signs by their presence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function valueExists(name: string): boolean
/// ```
pub(crate) fn value_exists(name: &str) -> bool {
    return read_string_value(name).is_some();
}

/// What:
///     `delete_value` removes one named value from the wfwc store key.
/// Why:
///     Clearing a mark or a finished decision removes exactly that value and keeps the others.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function deleteValue(name: string): void
/// ```
pub(crate) fn delete_value(name: &str) -> Result<(), String> {
    let key: HKEY = match open_key(KEY_WRITE)? {
        Some(key) => key,
        None => return Ok(()),
    };
    let name_wide: HSTRING = HSTRING::from(name);
    // SAFETY: the key is open and the wide name outlives the call.
    let deleted = unsafe { RegDeleteValueW(key, PCWSTR(name_wide.as_ptr())) };
    // SAFETY: the key came from RegOpenKeyExW and is closed once.
    unsafe {
        let _ = RegCloseKey(key);
    }
    if deleted == ERROR_SUCCESS || deleted == ERROR_FILE_NOT_FOUND {
        return Ok(());
    }
    return Err(format!(
        "cannot delete the wfwc registry value {name}: Windows error {}",
        deleted.0
    ));
}

/// What:
///     `key_exists` says whether the wfwc store key is present in the registry.
/// Why:
///     Removing all its values must delete the key too so nothing of wfwc stays behind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function keyExists(): boolean
/// ```
#[cfg(test)]
pub(crate) fn key_exists() -> bool {
    let key: HKEY = match open_key(KEY_READ) {
        Ok(Some(key)) => key,
        _ => return false,
    };
    // SAFETY: the key came from RegOpenKeyExW and is closed once.
    unsafe {
        let _ = RegCloseKey(key);
    }
    return true;
}

/// What:
///     `delete_key_when_empty` removes the whole wfwc store key when none of its values remains.
/// Why:
///     Removing wfwc completely leaves nothing of it in the registry.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function deleteKeyWhenEmpty(): void
/// ```
pub(crate) fn delete_key_when_empty() -> Result<(), String> {
    for name in VALUE_NAMES {
        if value_exists(name) {
            return Ok(());
        }
    }
    let path: HSTRING = store_key();
    // SAFETY: the wide key path outlives the call; an absent key is already removed.
    let status = unsafe { RegDeleteTreeW(HKEY_LOCAL_MACHINE, PCWSTR(path.as_ptr())) };
    if status == ERROR_SUCCESS || status == ERROR_FILE_NOT_FOUND || status == ERROR_PATH_NOT_FOUND {
        return Ok(());
    }
    return Err(format!(
        "cannot delete the wfwc registry key: Windows error {}",
        status.0
    ));
}

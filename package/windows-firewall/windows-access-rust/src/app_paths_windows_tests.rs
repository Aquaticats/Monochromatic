//! Controls for reading App Paths registry entries.

/// Everything in the file under test,
/// its private names included.
use super::*;

/// `windows::core::PCWSTR` passes null-terminated wide strings to registry calls.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native FFI wide string pointer.
/// ```
use windows::core::PCWSTR;

/// `REG_SZ` names a plain registry string value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const REG_SZ = 1;
/// ```
use windows::Win32::System::Registry::{
    KEY_WRITE,
    REG_SZ,
    RegCloseKey,
    RegCreateKeyExW,
    RegDeleteTreeW,
    RegSetValueExW,
};

/// Deletes the App Paths key this test created when the test ends or panics.
struct KeyCleanup {
    /// Full subkey path under HKEY_CURRENT_USER to remove.
    path: String,
}

impl Drop for KeyCleanup {
    fn drop(&mut self) {
        // The key holds only this test's entry; the result cannot be returned
        // from Drop, so it is held and ignored.
        let wide: Vec<u16> = self.path.encode_utf16().chain(std::iter::once(0)).collect();
        // SAFETY: `wide` is null-terminated and names this test's own subkey.
        let _removed = unsafe { RegDeleteTreeW(HKEY_CURRENT_USER, PCWSTR(wide.as_ptr())) };
    }
}

/// Writes one default App Paths value under HKEY_CURRENT_USER and returns its full path.
fn write_test_app_path(
    exe_name: &str,
    target: &str,
) -> String {
    let path = format!(r"SOFTWARE\Microsoft\Windows\CurrentVersion\App Paths\{exe_name}");
    let wide_path: Vec<u16> = path.encode_utf16().chain(std::iter::once(0)).collect();
    let mut key = HKEY::default();
    // SAFETY: `wide_path` is null-terminated and `key` receives the created handle.
    let status = unsafe {
        RegCreateKeyExW(
            HKEY_CURRENT_USER,
            PCWSTR(wide_path.as_ptr()),
            Some(0),
            PCWSTR::null(),
            windows::Win32::System::Registry::REG_OPTION_NON_VOLATILE,
            KEY_WRITE,
            None,
            &mut key,
            None,
        )
    };
    assert_eq!(status, ERROR_SUCCESS, "creating the test App Paths key");
    let quoted = format!("\"{target}\"");
    let wide_value: Vec<u16> = quoted.encode_utf16().chain(std::iter::once(0)).collect();
    let bytes: Vec<u8> = wide_value
        .iter()
        .flat_map(|unit| return unit.to_le_bytes())
        .collect();
    // SAFETY: the default value name is null and the data is a wide REG_SZ string.
    let written =
        unsafe { RegSetValueExW(key, PCWSTR::null(), None, REG_SZ, Some(bytes.as_slice())) };
    // `RegCloseKey` closes the handle on both success and failure paths.
    // SAFETY: `key` was opened above and is closed exactly once here.
    let _closed = unsafe { RegCloseKey(key) };
    assert_eq!(written, ERROR_SUCCESS, "writing the test App Paths value");
    return path;
}

/// An App Paths entry added under HKEY_CURRENT_USER appears with its quotes stripped.
#[test]
fn app_paths_lists_the_added_entry() {
    let unique = crate::com::next_counter();
    let exe_name = format!("wfwc-build4-{unique}.exe");
    let target = format!(r"C:\wfwc-build4-{unique}\program.exe");
    let path = write_test_app_path(&exe_name, &target);
    let _cleanup = KeyCleanup {
        path,
    };
    let programs = app_path_programs().expect("listing App Paths programs");
    assert!(
        programs.iter().any(|entry| return entry == &target),
        "added App Paths target missing from {programs:?}"
    );
}

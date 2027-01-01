//! Controls for reading App Paths registry entries.

/// What:
///     `use super::*;` pulls every name of the file under test into this test module,
///     `app_paths_windows.rs` itself,
///     its private helpers `write_test_app_path` and `app_path_programs` included.
/// Why:
///     The controls below call the App Paths reader and the raw registry calls from one module,
///     so the sidecar test module sits as a child of it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as appPathsWindows from './app_paths_windows.ts';
/// ```
use super::*;

/// What:
///     `windows::core::PCWSTR` is the pointer type Win32 registry calls take
///     for a null-terminated UTF-16 string.
/// Why:
///     The test's registry calls pass the wide path and value names through it,
///     because Win32 reads a raw pointer and no length.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native FFI wide string pointer.
/// ```
use windows::core::PCWSTR;

/// What:
///     `windows::Win32::System::Registry::{ KEY_WRITE, REG_SZ, RegCloseKey, RegCreateKeyExW, RegDeleteTreeW, RegSetValueExW }`
///     are the registry calls and values this test uses:
///     `RegCreateKeyExW` creates the test key,
///     `RegSetValueExW` writes its default value with `REG_SZ`,
///     `KEY_WRITE` asks for write access,
///     and `RegCloseKey` and `RegDeleteTreeW` close and then remove the key.
/// Why:
///     The test adds a real App Paths entry under the current user's registry
///     and must delete only that key afterwards.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native FFI bindings to the Windows registry API.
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
        // What:     `self.path.encode_utf16()` yields the UTF-16 units of the path,
        //           `.chain(std::iter::once(0))` appends one zero unit as the string terminator,
        //           and `.collect()` gathers them into an owned `Vec<u16>`.
        // Why:      `RegDeleteTreeW` reads until that zero unit.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const wide = Buffer.from(this.path, 'utf16le');
        // wide.writeUInt16LE(0, wide.length);
        // ```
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
    // `encode_utf16().chain(...).collect()` builds the null-terminated wide key name as in `drop`.
    let wide_path: Vec<u16> = path.encode_utf16().chain(std::iter::once(0)).collect();
    // `HKEY::default()` starts the empty handle `RegCreateKeyExW` fills.
    let mut key = HKEY::default();
    // What:     The `unsafe` block calls the raw create function.
    //           `Some(0)` wraps the reserved zero options,
    //           `PCWSTR::null()` passes a null class name,
    //           and `&mut key` lends the handle slot the call writes into.
    // Why:      Creating the key under the current user needs no administrator rights.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const status = RegCreateKeyExW(HKEY_CURRENT_USER, widePath, 0, null, REG_OPTION_NON_VOLATILE, KEY_WRITE, null, keySlot, null);
    // ```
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
    // `encode_utf16().chain(...).collect()` builds the null-terminated wide value text.
    let wide_value: Vec<u16> = quoted.encode_utf16().chain(std::iter::once(0)).collect();
    // What:     `.iter()` walks the UTF-16 units by reference,
    //           the closure `|unit| return unit.to_le_bytes()` turns each unit into its two little-endian bytes,
    //           `.flat_map` joins those pairs, and `.collect()` gathers them into one byte list.
    // Why:      `RegSetValueExW` takes a `REG_SZ` value as a byte slice.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const bytes = new Uint8Array(wideValue.flatMap((unit) => [unit & 0xff, unit >>> 8]));
    // ```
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
    // `return path;` hands the full subkey path to the caller's cleanup guard.
    return path;
}

/// An App Paths entry added under HKEY_CURRENT_USER appears with its quotes stripped.
#[test]
fn app_paths_lists_the_added_entry() {
    let unique = crate::com::next_counter();
    let exe_name = format!("wfwc-build4-{unique}.exe");
    let target = format!(r"C:\wfwc-build4-{unique}\program.exe");
    let path = write_test_app_path(&exe_name, &target);
    // `KeyCleanup { path }` moves the path into the guard that deletes the key on drop.
    let _cleanup = KeyCleanup {
        path,
    };
    let programs = app_path_programs().expect("listing App Paths programs");
    // What:     `.iter().any(|entry| return entry == &target)` walks the listed programs,
    //           the closure returns whether one equals the target (lent by `&target`).
    // Why:      The test only needs this entry to be present,
    //           and the message prints the whole list when it is not.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // assert(programs.some((entry) => entry === target), `added App Paths target missing from ${programs}`);
    // ```
    assert!(
        programs.iter().any(|entry| return entry == &target),
        "added App Paths target missing from {programs:?}"
    );
}

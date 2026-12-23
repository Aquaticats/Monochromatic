//! What:
//!     Reading the product name stored in one file's version resource.
//! Why:
//!     A person knows some programs by product name,
//!     and the name comes from this Windows resource.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function productName(path: string): string | undefined
//! ```

/// What:
///     `crate::com::windows_error` turns a Windows COM or API error into this crate's error value.
/// Why:
///     Every Windows call here keeps its operation and Windows' own message.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { windowsError } from './com.ts';
/// ```
use crate::com::windows_error;
/// What:
///     `crate::error::AccessError` is this crate's one error value.
/// Why:
///     A missing file or a failed version read is returned as a value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { AccessError } from './error.ts';
/// ```
use crate::error::AccessError;
/// What:
///     `crate::version_value::{ choose_translation, product_name_query, string_from_wide_units }`
///     choose the language block,
///     build its query and decode wide text.
/// Why:
///     Those parts contain no Windows call and are tested on Linux.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { chooseTranslation, productNameQuery, stringFromWideUnits } from './version_value.ts';
/// ```
use crate::version_value::{
    choose_translation,
    product_name_query,
    string_from_wide_units,
};
/// What:
///     `std::path::Path` is a borrowed filesystem path.
/// Why:
///     The caller names the file whose version resource is read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import path from 'node:path';
/// ```
use std::path::Path;
/// What:
///     `windows::Win32::Storage::FileSystem::{ GetFileVersionInfoSizeW, GetFileVersionInfoW, VerQueryValueW }`
///     read a file's version resource and query one string from it.
/// Why:
///     Windows stores the product name in the file's version resource.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native FFI bindings to the version resource API.
/// ```
use windows::Win32::Storage::FileSystem::{
    GetFileVersionInfoSizeW,
    GetFileVersionInfoW,
    VerQueryValueW,
};
/// What:
///     `windows::core::{ HSTRING, PCWSTR }` own and lend the UTF-16 strings those calls take.
/// Why:
///     Version calls take a null-terminated wide path and return wide text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native FFI wide-string types.
/// ```
use windows::core::{
    HSTRING,
    PCWSTR,
};

/// What:
///     `DEFAULT_LANGUAGE_ID` is the English (United States) language id used when no translation table exists.
///     `u16` matches the language id width in a translation pair;
///     its sibling `u32` would be wider than Windows stores.
/// Why:
///     A version resource with no translation table often still answers this default block.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DEFAULT_LANGUAGE_ID = 0x0409;
/// ```
const DEFAULT_LANGUAGE_ID: u16 = 0x0409;
/// What:
///     `DEFAULT_CODEPAGE` is the Unicode code page id used with the default language.
/// Why:
///     The default query path needs both numbers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DEFAULT_CODEPAGE = 0x04B0;
/// ```
const DEFAULT_CODEPAGE: u16 = 0x04B0;

/// What:
///     `product_name` reads the `ProductName` string from the version resource stored in `path`.
///     It returns `Option<String>`:
///     the name or nothing when the file has no version resource or no such string.
///     A missing file is an error keeping the system's message.
/// Why:
///     People type product names such as `ShareX`,
///     and Windows stores them in this string.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function productName(path: string): string | undefined
/// ```
pub fn product_name(path: &Path) -> Result<Option<String>, AccessError> {
    let metadata = std::fs::metadata(path).map_err(|error| {
        return AccessError::io("reading file metadata for product name", &error);
    })?;
    if !metadata.is_file() {
        return Ok(None);
    }
    // `to_string_lossy` gives a wide string path for the Windows API; `.into_owned()` owns the text.
    let path_text: String = path.to_string_lossy().into_owned();
    let wide_path: HSTRING = HSTRING::from(path_text.as_str());
    // SAFETY: the wide path is null-terminated and lives through the call.
    let size: u32 = unsafe { GetFileVersionInfoSizeW(PCWSTR(wide_path.as_ptr()), None) };
    if size == 0 {
        return Ok(None);
    }
    // `vec![0u8; size]` allocates the version-info block Windows says it needs.
    let mut block: Vec<u8> = vec![0u8; size as usize];
    // SAFETY: the block has exactly `size` bytes and the path is null-terminated.
    unsafe {
        GetFileVersionInfoW(
            PCWSTR(wide_path.as_ptr()),
            None,
            size,
            block.as_mut_ptr().cast(),
        )
    }
    .map_err(|error| return windows_error("GetFileVersionInfoW", &error))?;
    let (language, codepage): (u16, u16) = translation_pair(block.as_slice())?;
    let query: String = product_name_query(language, codepage);
    let query_wide: HSTRING = HSTRING::from(query.as_str());
    // `null_mut` starts the output pointer and `0` the length `VerQueryValueW` fills.
    let mut value_ptr: *mut core::ffi::c_void = core::ptr::null_mut();
    let mut length: u32 = 0;
    // SAFETY: the block is live and the query string is null-terminated.
    let found = unsafe {
        VerQueryValueW(
            block.as_ptr().cast(),
            PCWSTR(query_wide.as_ptr()),
            &mut value_ptr,
            &mut length,
        )
    };
    if !found.as_bool() || value_ptr.is_null() || length == 0 {
        return Ok(None);
    }
    // SAFETY: VerQueryValueW points at `length` UTF-16 units inside the live block.
    let units: &[u16] =
        unsafe { core::slice::from_raw_parts(value_ptr.cast::<u16>(), length as usize) };
    let name: String = string_from_wide_units(units);
    if name.trim().is_empty() {
        return Ok(None);
    }
    return Ok(Some(name));
}

/// What:
///     `translation_pair` reads the first `(language, codepage)` pair from a version-info block,
///     or the default English Unicode pair when the block holds no translation table.
/// Why:
///     The `ProductName` query path includes the language and codepage chosen by that table.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function translationPair(block: Uint8Array): [number, number]
/// ```
fn translation_pair(block: &[u8]) -> Result<(u16, u16), AccessError> {
    let query: HSTRING = HSTRING::from("\\VarFileInfo\\Translation");
    // `null_mut` starts the output pointer and `0` the length `VerQueryValueW` fills.
    let mut value_ptr: *mut core::ffi::c_void = core::ptr::null_mut();
    let mut length: u32 = 0;
    // SAFETY: the block is live and the translation query is null-terminated.
    let found = unsafe {
        VerQueryValueW(
            block.as_ptr().cast(),
            PCWSTR(query.as_ptr()),
            &mut value_ptr,
            &mut length,
        )
    };
    if found.as_bool() && !value_ptr.is_null() && length >= 4 {
        // SAFETY: VerQueryValueW points at `length` bytes of translation pairs in the live block.
        let bytes: &[u8] =
            unsafe { core::slice::from_raw_parts(value_ptr.cast::<u8>(), length as usize) };
        if let Some(pair) = choose_translation(bytes) {
            return Ok(pair);
        }
    }
    return Ok((DEFAULT_LANGUAGE_ID, DEFAULT_CODEPAGE));
}

/// What:
///     `mod tests` declares `src/file_versions_windows_tests.rs` as this file's sidecar test module,
///     wired in only while tests are built through `#[cfg(test)]`.
/// Why:
///     Its controls read product names of real files,
///     including one with no version resource and a missing file,
///     so they need the Windows version API.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `file_versions_windows_tests.rs` beside `file_versions_windows.rs`.
/// ```
#[cfg(test)]
#[path = "file_versions_windows_tests.rs"]
mod tests;

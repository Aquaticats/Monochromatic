//! Windows DPAPI adapter storing the wrapped peak-cache secret under the config directory.

/// Import the owned path type for the wrapped secret file.
use std::path::PathBuf;
/// Import the normalized keystore answer from `truepeak-core`.
use truepeak_core::KeystoreAnswer;
/// Import the Win32 local-free helper and handle type.
use windows::Win32::Foundation::{
    HLOCAL,
    LocalFree,
};
/// Import the DPAPI blob and protection functions.
use windows::Win32::Security::Cryptography::{
    CRYPT_INTEGER_BLOB,
    CRYPTPROTECT_UI_FORBIDDEN,
    CryptProtectData,
    CryptUnprotectData,
};
/// Import the wide string pointer type for DPAPI descriptions.
use windows::core::PCWSTR;

/// File name of the wrapped secret under the peak-cache config folder.
const DPAPI_FILE: &str = "secret.dpapi";
/// Fixed entropy binding the wrapped secret to this application.
const ENTROPY: &[u8] = b"monochromatic-music-player-peak-cache-v1";

/// Resolve the wrapped secret path under the peak-cache config folder.
fn dpapi_path() -> Option<PathBuf> {
    return crate::peakcache::cache_root().map(|dir| return dir.join(DPAPI_FILE));
}

/// Build a DPAPI blob borrowing one byte slice.
fn make_blob(bytes: &[u8]) -> CRYPT_INTEGER_BLOB {
    return CRYPT_INTEGER_BLOB {
        cbData: bytes.len() as u32,
        pbData: bytes.as_ptr().cast_mut(),
    };
}

/// Load the secret from the wrapped DPAPI file at the config path.
pub(super) fn load_quiet() -> KeystoreAnswer {
    let Some(path) = dpapi_path() else {
        return KeystoreAnswer::Unreachable;
    };
    return load_quiet_at(&path);
}

/// Load the secret from the wrapped DPAPI file at one path.
pub(super) fn load_quiet_at(path: &std::path::Path) -> KeystoreAnswer {
    let sealed = match std::fs::read(path) {
        Ok(bytes) => bytes,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            return KeystoreAnswer::Lost;
        }
        Err(error) => {
            tracing::debug!(%error, "could not read DPAPI peak-cache secret");
            return KeystoreAnswer::Unreachable;
        }
    };
    let input = make_blob(&sealed);
    let entropy = make_blob(ENTROPY);
    let mut output = CRYPT_INTEGER_BLOB::default();
    let result = unsafe {
        CryptUnprotectData(
            &raw const input,
            None,
            Some(&raw const entropy),
            None,
            None,
            CRYPTPROTECT_UI_FORBIDDEN,
            &raw mut output,
        )
    };
    if let Err(error) = result {
        tracing::debug!(%error, "DPAPI CryptUnprotectData failed");
        return KeystoreAnswer::Lost;
    }
    let key_opt = if output.cbData == 32 && !output.pbData.is_null() {
        let mut key: [u8; 32] = [0_u8; 32];
        let slice = unsafe { std::slice::from_raw_parts(output.pbData, 32) };
        key.copy_from_slice(slice);
        Some(key)
    } else {
        None
    };
    if !output.pbData.is_null() {
        unsafe {
            let _ = LocalFree(Some(HLOCAL(output.pbData.cast())));
        }
    }
    return match key_opt {
        Some(key) => KeystoreAnswer::Opened(key),
        None => KeystoreAnswer::Lost,
    };
}

/// Seal the secret into the wrapped DPAPI file at the config path.
pub(super) fn seal(secret: [u8; 32]) -> bool {
    let Some(path) = dpapi_path() else {
        return false;
    };
    return seal_at(&path, secret);
}

/// Seal the secret into the wrapped DPAPI file at one path.
pub(super) fn seal_at(
    path: &std::path::Path,
    secret: [u8; 32],
) -> bool {
    if let Some(parent) = path.parent()
        && let Err(error) = std::fs::create_dir_all(parent)
    {
        tracing::debug!(%error, "could not create peak-cache dir for DPAPI secret");
        return false;
    }
    let input = make_blob(&secret);
    let entropy = make_blob(ENTROPY);
    let mut output = CRYPT_INTEGER_BLOB::default();
    let result = unsafe {
        CryptProtectData(
            &raw const input,
            PCWSTR::null(),
            Some(&raw const entropy),
            None,
            None,
            CRYPTPROTECT_UI_FORBIDDEN,
            &raw mut output,
        )
    };
    if let Err(error) = result {
        tracing::debug!(%error, "DPAPI CryptProtectData failed");
        return false;
    }
    let written = if !output.pbData.is_null() && output.cbData > 0 {
        let slice = unsafe { std::slice::from_raw_parts(output.pbData, output.cbData as usize) };
        crate::session::replace_file(path, slice)
    } else {
        Err(std::io::Error::other("DPAPI returned empty output buffer"))
    };
    if !output.pbData.is_null() {
        unsafe {
            let _ = LocalFree(Some(HLOCAL(output.pbData.cast())));
        }
    }
    if let Err(error) = written {
        tracing::debug!(%error, "could not persist DPAPI peak-cache secret");
        return false;
    }
    return true;
}

/// Unit tests for the Windows DPAPI peak-cache keystore adapter.
#[cfg(test)]
#[path = "windows_dpapi_tests.rs"]
mod tests;

//! Platform OS keystore adapter for the desktop encrypted peak cache.
//!
//! Quiet-first policy:
//! launch calls never raise a system unlock dialog.
//! - Linux:
//!   Freedesktop Secret Service over D-Bus (`zbus`) under `dbus_step_bound`.
//!   `SearchItems` returns unlocked and locked paths without prompting;
//!   secrets are read only from unlocked items,
//!   mapping locked items to `KeystoreAnswer::NeedsYou`.
//! - macOS:
//!   `Security.framework` generic-password Keychain item via direct FFI (`SecItemCopyMatching`
//!   with `kSecUseAuthenticationUI = kSecUseAuthenticationUIFail`,
//!   returning `NeedsYou` on `errSecInteractionNotAllowed` without prompting;
//!   `SecItemAdd` / `SecItemUpdate` with `kSecAttrAccessibleAfterFirstUnlockThisDeviceOnly`).
//! - Windows:
//!   DPAPI (`CryptProtectData` / `CryptUnprotectData` with `CRYPTPROTECT_UI_FORBIDDEN`)
//!   storing the wrapped blob atomically at `config_dir/peak-cache/secret.dpapi`.

/// Import the normalized keystore answer from `truepeak-core`.
use truepeak_core::KeystoreAnswer;

/// Load the 32-byte library secret quietly without raising any OS unlock prompt.
#[cfg(target_os = "linux")]
pub(crate) fn load_quiet() -> KeystoreAnswer {
    return linux_secret_service::load_quiet();
}

/// Best-effort seal of a 32-byte library secret into the OS keystore.
#[cfg(target_os = "linux")]
pub(crate) fn seal(secret: [u8; 32]) -> bool {
    return linux_secret_service::seal(secret);
}

/// Load the 32-byte library secret quietly from the macOS Keychain.
#[cfg(target_os = "macos")]
pub(crate) fn load_quiet() -> KeystoreAnswer {
    return macos_keychain::load_quiet();
}

/// Best-effort seal of a 32-byte library secret into the macOS Keychain.
#[cfg(target_os = "macos")]
pub(crate) fn seal(secret: [u8; 32]) -> bool {
    return macos_keychain::seal(secret);
}

/// Load the 32-byte library secret quietly via Windows DPAPI.
#[cfg(target_os = "windows")]
pub(crate) fn load_quiet() -> KeystoreAnswer {
    return windows_dpapi::load_quiet();
}

/// Best-effort seal of a 32-byte library secret via Windows DPAPI.
#[cfg(target_os = "windows")]
pub(crate) fn seal(secret: [u8; 32]) -> bool {
    return windows_dpapi::seal(secret);
}

/// Fallback for unsupported targets.
#[cfg(not(any(target_os = "linux", target_os = "macos", target_os = "windows")))]
pub(crate) fn load_quiet() -> KeystoreAnswer {
    return KeystoreAnswer::Unreachable;
}

/// Fallback for unsupported targets.
#[cfg(not(any(target_os = "linux", target_os = "macos", target_os = "windows")))]
pub(crate) fn seal(_secret: [u8; 32]) -> bool {
    return false;
}

/// Linux Secret Service adapter over D-Bus.
#[cfg(target_os = "linux")]
#[path = "peakcache_keystore/linux_secret_service.rs"]
mod linux_secret_service;
/// macOS Keychain adapter over Security.framework FFI.
#[cfg(target_os = "macos")]
#[path = "peakcache_keystore/macos_keychain.rs"]
mod macos_keychain;
/// Windows DPAPI adapter storing the wrapped secret under the config directory.
#[cfg(target_os = "windows")]
#[path = "peakcache_keystore/windows_dpapi.rs"]
mod windows_dpapi;

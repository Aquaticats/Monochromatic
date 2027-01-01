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

/// What:
///     `KeystorePromptResult` is what asking the system to unlock the keystore produced.
/// Why:
///     the window tells the shared decider either the keystore answer a completed prompt yielded
///     or that the person dismissed the prompt,
///     because a dismissal forbids another automatic prompt this launch.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type KeystorePromptResult =
///   | { kind: "answered"; answer: KeystoreAnswer }
///   | { kind: "dismissed" };
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KeystorePromptResult {
    /// The prompt closed and the platform read its keystore again.
    Answered(
        /// Normalized answer from the platform's keystore adapter.
        KeystoreAnswer,
    ),
    /// The person dismissed or cancelled the system prompt.
    Dismissed,
}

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

/// Let the system ask the person to unlock the Linux Secret Service keyring.
#[cfg(target_os = "linux")]
pub fn prompt_unlock() -> KeystorePromptResult {
    return linux_secret_service::prompt_unlock();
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

/// Let the system ask the person to unlock the macOS Keychain item.
#[cfg(target_os = "macos")]
pub fn prompt_unlock() -> KeystorePromptResult {
    return macos_keychain::prompt_unlock();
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

/// Windows DPAPI shows no unlock prompt;
/// read the keystore answer again.
#[cfg(target_os = "windows")]
pub fn prompt_unlock() -> KeystorePromptResult {
    return KeystorePromptResult::Answered(windows_dpapi::load_quiet());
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

/// Fallback for unsupported targets:
/// no system prompt exists.
#[cfg(not(any(target_os = "linux", target_os = "macos", target_os = "windows")))]
pub fn prompt_unlock() -> KeystorePromptResult {
    return KeystorePromptResult::Answered(KeystoreAnswer::Unreachable);
}

/// Linux Secret Service adapter over D-Bus.
#[cfg(target_os = "linux")]
#[path = "peakcache_keystore/linux_secret_service.rs"]
mod linux_secret_service;
/// macOS Keychain adapter over Security.framework FFI.
#[cfg(target_os = "macos")]
#[path = "peakcache_keystore/macos_keychain.rs"]
mod macos_keychain;
/// The switch that keeps the dialogs of the macOS keychain away during a call.
#[cfg(target_os = "macos")]
#[path = "peakcache_keystore/macos_keychain_without_dialogs.rs"]
mod macos_keychain_without_dialogs;
/// Windows DPAPI adapter storing the wrapped secret under the config directory.
#[cfg(target_os = "windows")]
#[path = "peakcache_keystore/windows_dpapi.rs"]
mod windows_dpapi;

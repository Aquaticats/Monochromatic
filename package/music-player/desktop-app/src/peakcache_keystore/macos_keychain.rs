//! macOS Keychain adapter using Security.framework FFI.

/// Import the prompt result type the platform adapter answers.
use super::KeystorePromptResult;
/// Import the switch that keeps the system's dialogs away during a call,
/// and the lock that a call which may show one takes.
use super::macos_keychain_without_dialogs::{
    keychain_to_ourselves,
    turn_keychain_dialogs_off,
};
/// Import the opaque C void pointer for CoreFoundation types.
use std::ffi::c_void;
/// Import null pointer construction for CoreFoundation calls.
use std::ptr;
/// Import the normalized keystore answer from `truepeak-core`.
use truepeak_core::KeystoreAnswer;

/// Opaque CoreFoundation object reference.
type CfTypeRef = *const c_void;
/// Opaque CoreFoundation string reference.
type CfStringRef = *const c_void;
/// Opaque CoreFoundation data reference.
type CfDataRef = *const c_void;
/// Opaque CoreFoundation dictionary reference.
type CfDictionaryRef = *const c_void;
/// Opaque CoreFoundation Boolean reference.
type CfBooleanRef = *const c_void;
/// CoreFoundation signed index type.
type CfIndex = isize;
/// Security.framework status code type.
type OsStatus = i32;

/// CoreFoundation encoding constant for UTF-8 strings.
const K_CF_STRING_ENCODING_UTF8: u32 = 0x0800_0100;
/// Security.framework success status.
const ERR_SEC_SUCCESS: OsStatus = 0;
/// Security.framework authentication failure status.
const ERR_SEC_AUTH_FAILED: OsStatus = -25293;
/// Security.framework duplicate-item status.
const ERR_SEC_DUPLICATE_ITEM: OsStatus = -25299;
/// Security.framework item-not-found status.
const ERR_SEC_ITEM_NOT_FOUND: OsStatus = -25300;
/// Security.framework interaction-not-allowed status.
const ERR_SEC_INTERACTION_NOT_ALLOWED: OsStatus = -25308;
/// Security.framework user-cancelled status.
const ERR_SEC_USER_CANCELED: OsStatus = -128;

/// Service name stored in the Keychain item.
const SERVICE_NAME: &str = "dev.monochromatic.music-player";
/// Account name stored in the Keychain item.
const ACCOUNT_NAME: &str = "peak-cache-secret-v1";

// CoreFoundation functions and constants used to build Keychain queries.
#[link(name = "CoreFoundation", kind = "framework")]
unsafe extern "C" {
    /// CoreFoundation singleton true Boolean value.
    static kCFBooleanTrue: CfBooleanRef;
    /// Release one retained CoreFoundation object.
    fn CFRelease(cf: CfTypeRef);
    /// Create a CoreFoundation string from UTF-8 bytes.
    fn CFStringCreateWithBytes(
        alloc: CfTypeRef,
        bytes: *const u8,
        num_bytes: CfIndex,
        encoding: u32,
        is_external_representation: u8,
    ) -> CfStringRef;
    /// Create a CoreFoundation data object from bytes.
    fn CFDataCreate(
        alloc: CfTypeRef,
        bytes: *const u8,
        length: CfIndex,
    ) -> CfDataRef;
    /// Return the byte pointer of a CoreFoundation data object.
    fn CFDataGetBytePtr(the_data: CfDataRef) -> *const u8;
    /// Return the byte length of a CoreFoundation data object.
    fn CFDataGetLength(the_data: CfDataRef) -> CfIndex;
    /// Create a CoreFoundation dictionary from parallel key and value arrays.
    fn CFDictionaryCreate(
        allocator: CfTypeRef,
        keys: *const CfTypeRef,
        values: *const CfTypeRef,
        num_values: CfIndex,
        key_call_backs: *const c_void,
        value_call_backs: *const c_void,
    ) -> CfDictionaryRef;
    /// CoreFoundation dictionary key callbacks.
    static kCFTypeDictionaryKeyCallBacks: c_void;
    /// CoreFoundation dictionary value callbacks.
    static kCFTypeDictionaryValueCallBacks: c_void;
}

// Security.framework functions and constants used for Keychain queries.
#[link(name = "Security", kind = "framework")]
unsafe extern "C" {
    /// Keychain item class attribute key.
    static kSecClass: CfStringRef;
    /// Generic-password Keychain item class value.
    static kSecClassGenericPassword: CfStringRef;
    /// Keychain item service attribute key.
    static kSecAttrService: CfStringRef;
    /// Keychain item account attribute key.
    static kSecAttrAccount: CfStringRef;
    /// Keychain item accessibility attribute key.
    static kSecAttrAccessible: CfStringRef;
    /// Accessibility value for after-first-unlock device-only storage.
    static kSecAttrAccessibleAfterFirstUnlockThisDeviceOnly: CfStringRef;
    /// Keychain item value data attribute key.
    static kSecValueData: CfStringRef;
    /// Keychain query return-data attribute key.
    static kSecReturnData: CfStringRef;
    /// Keychain query match-limit attribute key.
    static kSecMatchLimit: CfStringRef;
    /// Keychain match-limit value returning one item.
    static kSecMatchLimitOne: CfStringRef;
    /// Keychain authentication-UI attribute key.
    static kSecUseAuthenticationUI: CfStringRef;
    /// Keychain authentication-UI value refusing prompts.
    static kSecUseAuthenticationUIFail: CfStringRef;

    /// Look up one Keychain item matching a query.
    fn SecItemCopyMatching(
        query: CfDictionaryRef,
        result: *mut CfTypeRef,
    ) -> OsStatus;
    /// Add one Keychain item.
    fn SecItemAdd(
        attributes: CfDictionaryRef,
        result: *mut CfTypeRef,
    ) -> OsStatus;
    /// Update one Keychain item matching a query.
    fn SecItemUpdate(
        query: CfDictionaryRef,
        attributes_to_update: CfDictionaryRef,
    ) -> OsStatus;
}

/// RAII wrapper releasing non-null CoreFoundation objects on drop.
struct CfOwned(
    /// The retained CoreFoundation pointer.
    CfTypeRef,
);

/// Release the wrapped CoreFoundation object when it is non-null.
impl Drop for CfOwned {
    /// Release a non-null CoreFoundation object.
    fn drop(&mut self) {
        if !self.0.is_null() {
            unsafe {
                CFRelease(self.0);
            }
        }
    }
}

/// Create a CoreFoundation string from a Rust string.
fn cf_string(text: &str) -> Option<CfOwned> {
    let ptr = unsafe {
        CFStringCreateWithBytes(
            ptr::null(),
            text.as_ptr(),
            text.len() as CfIndex,
            K_CF_STRING_ENCODING_UTF8,
            0,
        )
    };
    if ptr.is_null() {
        return None;
    }
    return Some(CfOwned(ptr));
}

/// Create a CoreFoundation data object from raw bytes.
fn cf_data(bytes: &[u8]) -> Option<CfOwned> {
    let ptr = unsafe { CFDataCreate(ptr::null(), bytes.as_ptr(), bytes.len() as CfIndex) };
    if ptr.is_null() {
        return None;
    }
    return Some(CfOwned(ptr));
}

/// Create a CoreFoundation dictionary from key and value pairs.
fn cf_dict(pairs: &[(CfTypeRef, CfTypeRef)]) -> Option<CfOwned> {
    let mut keys: Vec<CfTypeRef> = Vec::with_capacity(pairs.len());
    let mut values: Vec<CfTypeRef> = Vec::with_capacity(pairs.len());
    for pair in pairs {
        keys.push(pair.0);
        values.push(pair.1);
    }
    let ptr = unsafe {
        CFDictionaryCreate(
            ptr::null(),
            keys.as_ptr(),
            values.as_ptr(),
            pairs.len() as CfIndex,
            &raw const kCFTypeDictionaryKeyCallBacks,
            &raw const kCFTypeDictionaryValueCallBacks,
        )
    };
    if ptr.is_null() {
        return None;
    }
    return Some(CfOwned(ptr));
}

/// Read the macOS Keychain item,
/// either refusing authentication UI or allowing it.
/// What:
///     `read_keychain` runs `SecItemCopyMatching` with the quiet refusal key when `allow_ui` is false,
///     and omits that key when `allow_ui` is true so the system may ask the person.
/// Why:
///     launch must never prompt,
///     while step 3 of the design needs one prompt only after waiting rows exist.
///
fn read_keychain(allow_ui: bool) -> KeystoreAnswer {
    tracing::debug!(allow_ui, "macOS Keychain read requested");
    let _exclusive = if allow_ui {
        Some(keychain_to_ourselves())
    } else {
        None
    };
    let _quiet = if allow_ui {
        None
    } else {
        let Some(quiet) = turn_keychain_dialogs_off() else {
            return KeystoreAnswer::Unreachable;
        };
        Some(quiet)
    };
    let Some(service) = cf_string(SERVICE_NAME) else {
        return KeystoreAnswer::Unreachable;
    };
    let Some(account) = cf_string(ACCOUNT_NAME) else {
        return KeystoreAnswer::Unreachable;
    };
    let query_opt = if allow_ui {
        unsafe {
            cf_dict(&[
                (kSecClass, kSecClassGenericPassword),
                (kSecAttrService, service.0),
                (kSecAttrAccount, account.0),
                (kSecReturnData, kCFBooleanTrue),
                (kSecMatchLimit, kSecMatchLimitOne),
            ])
        }
    } else {
        unsafe {
            cf_dict(&[
                (kSecClass, kSecClassGenericPassword),
                (kSecAttrService, service.0),
                (kSecAttrAccount, account.0),
                (kSecReturnData, kCFBooleanTrue),
                (kSecMatchLimit, kSecMatchLimitOne),
                (kSecUseAuthenticationUI, kSecUseAuthenticationUIFail),
            ])
        }
    };
    let Some(query) = query_opt else {
        return KeystoreAnswer::Unreachable;
    };
    let mut raw_result: CfTypeRef = ptr::null();
    let status = unsafe { SecItemCopyMatching(query.0, &raw mut raw_result) };
    let result = CfOwned(raw_result);
    match status {
        ERR_SEC_SUCCESS => {
            if result.0.is_null() {
                return KeystoreAnswer::Lost;
            }
            let len = unsafe { CFDataGetLength(result.0) };
            if len != 32 {
                return KeystoreAnswer::Lost;
            }
            let ptr = unsafe { CFDataGetBytePtr(result.0) };
            if ptr.is_null() {
                return KeystoreAnswer::Lost;
            }
            let mut key: [u8; 32] = [0_u8; 32];
            let slice = unsafe { std::slice::from_raw_parts(ptr, 32) };
            key.copy_from_slice(slice);
            return KeystoreAnswer::Opened(key);
        }
        ERR_SEC_ITEM_NOT_FOUND => return KeystoreAnswer::Lost,
        ERR_SEC_AUTH_FAILED if !allow_ui => {
            tracing::debug!(status, "macOS Keychain item refused this signature");
            return KeystoreAnswer::Lost;
        }
        ERR_SEC_USER_CANCELED | ERR_SEC_INTERACTION_NOT_ALLOWED | ERR_SEC_AUTH_FAILED => {
            return KeystoreAnswer::NeedsYou;
        }
        other => {
            tracing::debug!(status = other, "macOS Keychain SecItemCopyMatching failed");
            return KeystoreAnswer::Unreachable;
        }
    }
}

/// Load the secret from the macOS Keychain without prompting for unlock.
pub(super) fn load_quiet() -> KeystoreAnswer {
    return read_keychain(false);
}

/// Let macOS show the Keychain alert for the item and report what the read answered.
pub(super) fn prompt_unlock() -> KeystorePromptResult {
    let answer = read_keychain(true);
    if answer == KeystoreAnswer::NeedsYou {
        return KeystorePromptResult::Dismissed;
    }
    return KeystorePromptResult::Answered(answer);
}

/// Store the secret in the macOS Keychain,
/// adding a new item or updating an existing one.
pub(super) fn seal(secret: [u8; 32]) -> bool {
    tracing::debug!("macOS Keychain seal requested");
    let Some(_quiet) = turn_keychain_dialogs_off() else {
        return false;
    };
    let Some(service) = cf_string(SERVICE_NAME) else {
        return false;
    };
    let Some(account) = cf_string(ACCOUNT_NAME) else {
        return false;
    };
    let Some(data) = cf_data(&secret) else {
        return false;
    };
    let add_opt = unsafe {
        cf_dict(&[
            (kSecClass, kSecClassGenericPassword),
            (kSecAttrService, service.0),
            (kSecAttrAccount, account.0),
            (
                kSecAttrAccessible,
                kSecAttrAccessibleAfterFirstUnlockThisDeviceOnly,
            ),
            (kSecValueData, data.0),
        ])
    };
    let Some(add_attrs) = add_opt else {
        return false;
    };
    let status = unsafe { SecItemAdd(add_attrs.0, ptr::null_mut()) };
    if status == ERR_SEC_SUCCESS {
        return true;
    }
    if status == ERR_SEC_DUPLICATE_ITEM {
        let query_opt = unsafe {
            cf_dict(&[
                (kSecClass, kSecClassGenericPassword),
                (kSecAttrService, service.0),
                (kSecAttrAccount, account.0),
            ])
        };
        let update_opt = unsafe { cf_dict(&[(kSecValueData, data.0)]) };
        if let (Some(query), Some(update)) = (query_opt, update_opt) {
            let upd_status = unsafe { SecItemUpdate(query.0, update.0) };
            if upd_status == ERR_SEC_SUCCESS {
                return true;
            }
            tracing::debug!(status = upd_status, "macOS Keychain SecItemUpdate failed");
        }
        return false;
    }
    tracing::debug!(status, "macOS Keychain SecItemAdd failed");
    return false;
}

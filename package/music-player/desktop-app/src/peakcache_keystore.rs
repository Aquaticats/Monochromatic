//! Platform OS keystore adapter for the desktop encrypted peak cache.
//!
//! Quiet-first policy: launch calls never raise a system unlock dialog.
//! - Linux: Freedesktop Secret Service over D-Bus (`zbus`) under `dbus_step_bound`.
//!   `SearchItems` returns unlocked and locked paths without prompting; secrets are read only
//!   from unlocked items, mapping locked items to `KeystoreAnswer::NeedsYou`.
//! - macOS: `Security.framework` generic-password Keychain item via direct FFI (`SecItemCopyMatching`
//!   with `kSecUseAuthenticationUI = kSecUseAuthenticationUIFail`, returning `NeedsYou` on
//!   `errSecInteractionNotAllowed` without prompting; `SecItemAdd` / `SecItemUpdate` with
//!   `kSecAttrAccessibleAfterFirstUnlockThisDeviceOnly`).
//! - Windows: DPAPI (`CryptProtectData` / `CryptUnprotectData` with `CRYPTPROTECT_UI_FORBIDDEN`)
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

#[cfg(target_os = "linux")]
mod linux_secret_service {
    use std::collections::HashMap;
    use truepeak_core::KeystoreAnswer;
    use zbus::{
        OwnedObjectPath,
        OwnedVariant,
        Variant,
    };

    const SERVICE: &str = "org.freedesktop.secrets";
    const ROOT_PATH: &str = "/org/freedesktop/secrets";
    const SERVICE_IFACE: &str = "org.freedesktop.Secret.Service";
    const PROP_LABEL: &str = "org.freedesktop.Secret.Item.Label";
    const PROP_ATTRS: &str = "org.freedesktop.Secret.Item.Attributes";
    const COLLECTION_PATH: &str = "/org/freedesktop/secrets/aliases/default";
    const COLLECTION_IFACE: &str = "org.freedesktop.Secret.Collection";
    const ATTR_APP: &str = "application";
    const ATTR_APP_VAL: &str = "dev.monochromatic.music-player";
    const ATTR_PURPOSE: &str = "purpose";
    const ATTR_PURPOSE_VAL: &str = "peak-cache-secret-v1";

    fn attrs() -> HashMap<&'static str, &'static str> {
        let mut map: HashMap<&'static str, &'static str> = HashMap::new();
        map.insert(ATTR_APP, ATTR_APP_VAL);
        map.insert(ATTR_PURPOSE, ATTR_PURPOSE_VAL);
        return map;
    }

    fn open_session() -> Option<zbus::Connection> {
        let builder = zbus::connection::Builder::session();
        match crate::dbus_step_bound::connect(builder, crate::dbus_step_bound::DBUS_STEP_BOUND) {
            Ok(conn) => return Some(conn),
            Err(error) => {
                tracing::debug!(%error, "secret service session connect failed");
                return None;
            }
        }
    }

    fn open_plain_secret_session(conn: &zbus::Connection) -> Option<OwnedObjectPath> {
        let reply = crate::dbus_step_bound::step(conn.call_method(
            Some(SERVICE),
            ROOT_PATH,
            Some(SERVICE_IFACE),
            "OpenSession",
            &("plain", Variant::from("")),
        ))
        .ok()?;
        let (_, session_path): (OwnedVariant, OwnedObjectPath) = reply.body().deserialize().ok()?;
        return Some(session_path);
    }

    pub(super) fn load_quiet() -> KeystoreAnswer {
        let Some(conn) = open_session() else {
            return KeystoreAnswer::Unreachable;
        };
        let search = crate::dbus_step_bound::step(conn.call_method(
            Some(SERVICE),
            ROOT_PATH,
            Some(SERVICE_IFACE),
            "SearchItems",
            &(attrs(),),
        ));
        let Ok(search_msg) = search else {
            tracing::debug!("secret service SearchItems failed");
            return KeystoreAnswer::Unreachable;
        };
        let Ok((unlocked, locked)): Result<(Vec<OwnedObjectPath>, Vec<OwnedObjectPath>), _> =
            search_msg.body().deserialize()
        else {
            return KeystoreAnswer::Unreachable;
        };
        if unlocked.is_empty() {
            if locked.is_empty() {
                return KeystoreAnswer::Lost;
            }
            return KeystoreAnswer::NeedsYou;
        }
        let Some(session_path) = open_plain_secret_session(&conn) else {
            return KeystoreAnswer::Unreachable;
        };
        let secrets_reply = crate::dbus_step_bound::step(conn.call_method(
            Some(SERVICE),
            ROOT_PATH,
            Some(SERVICE_IFACE),
            "GetSecrets",
            &(&unlocked, &session_path),
        ));
        let Ok(secrets_msg) = secrets_reply else {
            return KeystoreAnswer::Unreachable;
        };
        // Secret Service Secret struct: (session_path, params_bytes, value_bytes, content_type).
        let Ok(map): Result<HashMap<OwnedObjectPath, (OwnedObjectPath, Vec<u8>, Vec<u8>, String)>, _> =
            secrets_msg.body().deserialize()
        else {
            return KeystoreAnswer::Lost;
        };
        for item_path in unlocked {
            if let Some((_, _, secret_bytes, _)) = map.get(&item_path)
                && secret_bytes.len() == 32
            {
                let mut key: [u8; 32] = [0_u8; 32];
                key.copy_from_slice(secret_bytes);
                return KeystoreAnswer::Opened(key);
            }
        }
        return KeystoreAnswer::Lost;
    }

    pub(super) fn seal(secret: [u8; 32]) -> bool {
        let Some(conn) = open_session() else {
            return false;
        };
        let Some(session_path) = open_plain_secret_session(&conn) else {
            return false;
        };
        let mut props: HashMap<&str, Variant<'_>> = HashMap::new();
        props.insert(PROP_LABEL, Variant::from("Monochromatic Music Player peak cache"));
        let mut item_attrs: HashMap<&str, &str> = HashMap::new();
        item_attrs.insert(ATTR_APP, ATTR_APP_VAL);
        item_attrs.insert(ATTR_PURPOSE, ATTR_PURPOSE_VAL);
        props.insert(PROP_ATTRS, Variant::from(item_attrs));
        let secret_tuple = (
            session_path,
            Vec::<u8>::new(),
            secret.to_vec(),
            "application/octet-stream",
        );
        let call = crate::dbus_step_bound::step(conn.call_method(
            Some(SERVICE),
            COLLECTION_PATH,
            Some(COLLECTION_IFACE),
            "CreateItem",
            &(props, secret_tuple, true),
        ));
        match call {
            Ok(_) => return true,
            Err(error) => {
                tracing::debug!(%error, "secret service CreateItem failed");
                return false;
            }
        }
    }
}

#[cfg(target_os = "macos")]
mod macos_keychain {
    use std::ffi::c_void;
    use std::ptr;
    use truepeak_core::KeystoreAnswer;

    type CfTypeRef = *const c_void;
    type CfStringRef = *const c_void;
    type CfDataRef = *const c_void;
    type CfDictionaryRef = *const c_void;
    type CfBooleanRef = *const c_void;
    type CfIndex = isize;
    type OsStatus = i32;

    const K_CF_STRING_ENCODING_UTF8: u32 = 0x0800_0100;
    const ERR_SEC_SUCCESS: OsStatus = 0;
    const ERR_SEC_AUTH_FAILED: OsStatus = -25293;
    const ERR_SEC_DUPLICATE_ITEM: OsStatus = -25299;
    const ERR_SEC_ITEM_NOT_FOUND: OsStatus = -25300;
    const ERR_SEC_INTERACTION_NOT_ALLOWED: OsStatus = -25308;

    const SERVICE_NAME: &str = "dev.monochromatic.music-player";
    const ACCOUNT_NAME: &str = "peak-cache-secret-v1";

    #[link(name = "CoreFoundation", kind = "framework")]
    unsafe extern "C" {
        static kCFBooleanTrue: CfBooleanRef;
        fn CFRelease(cf: CfTypeRef);
        fn CFStringCreateWithBytes(
            alloc: CfTypeRef,
            bytes: *const u8,
            num_bytes: CfIndex,
            encoding: u32,
            is_external_representation: u8,
        ) -> CfStringRef;
        fn CFDataCreate(alloc: CfTypeRef, bytes: *const u8, length: CfIndex) -> CfDataRef;
        fn CFDataGetBytePtr(the_data: CfDataRef) -> *const u8;
        fn CFDataGetLength(the_data: CfDataRef) -> CfIndex;
        fn CFDictionaryCreate(
            allocator: CfTypeRef,
            keys: *const CfTypeRef,
            values: *const CfTypeRef,
            num_values: CfIndex,
            key_call_backs: *const c_void,
            value_call_backs: *const c_void,
        ) -> CfDictionaryRef;
        static kCFTypeDictionaryKeyCallBacks: c_void;
        static kCFTypeDictionaryValueCallBacks: c_void;
    }

    #[link(name = "Security", kind = "framework")]
    unsafe extern "C" {
        static kSecClass: CfStringRef;
        static kSecClassGenericPassword: CfStringRef;
        static kSecAttrService: CfStringRef;
        static kSecAttrAccount: CfStringRef;
        static kSecAttrAccessible: CfStringRef;
        static kSecAttrAccessibleAfterFirstUnlockThisDeviceOnly: CfStringRef;
        static kSecValueData: CfStringRef;
        static kSecReturnData: CfStringRef;
        static kSecMatchLimit: CfStringRef;
        static kSecMatchLimitOne: CfStringRef;
        static kSecUseAuthenticationUI: CfStringRef;
        static kSecUseAuthenticationUIFail: CfStringRef;

        fn SecItemCopyMatching(query: CfDictionaryRef, result: *mut CfTypeRef) -> OsStatus;
        fn SecItemAdd(attributes: CfDictionaryRef, result: *mut CfTypeRef) -> OsStatus;
        fn SecItemUpdate(query: CfDictionaryRef, attributes_to_update: CfDictionaryRef) -> OsStatus;
    }

    /// RAII wrapper releasing non-null CoreFoundation objects on drop.
    struct CfOwned(CfTypeRef);

    impl Drop for CfOwned {
        fn drop(&mut self) {
            if !self.0.is_null() {
                unsafe {
                    CFRelease(self.0);
                }
            }
        }
    }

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

    fn cf_data(bytes: &[u8]) -> Option<CfOwned> {
        let ptr = unsafe { CFDataCreate(ptr::null(), bytes.as_ptr(), bytes.len() as CfIndex) };
        if ptr.is_null() {
            return None;
        }
        return Some(CfOwned(ptr));
    }

    fn cf_dict(pairs: &[(CfTypeRef, CfTypeRef)]) -> Option<CfOwned> {
        let keys: Vec<CfTypeRef> = pairs.iter().map(|pair| return pair.0).collect();
        let values: Vec<CfTypeRef> = pairs.iter().map(|pair| return pair.1).collect();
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

    pub(super) fn load_quiet() -> KeystoreAnswer {
        let Some(service) = cf_string(SERVICE_NAME) else {
            return KeystoreAnswer::Unreachable;
        };
        let Some(account) = cf_string(ACCOUNT_NAME) else {
            return KeystoreAnswer::Unreachable;
        };
        let query_opt = unsafe {
            cf_dict(&[
                (kSecClass, kSecClassGenericPassword),
                (kSecAttrService, service.0),
                (kSecAttrAccount, account.0),
                (kSecReturnData, kCFBooleanTrue),
                (kSecMatchLimit, kSecMatchLimitOne),
                (kSecUseAuthenticationUI, kSecUseAuthenticationUIFail),
            ])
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
            ERR_SEC_INTERACTION_NOT_ALLOWED | ERR_SEC_AUTH_FAILED => return KeystoreAnswer::NeedsYou,
            other => {
                tracing::debug!(status = other, "macOS Keychain SecItemCopyMatching failed");
                return KeystoreAnswer::Unreachable;
            }
        }
    }

    pub(super) fn seal(secret: [u8; 32]) -> bool {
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
                (kSecAttrAccessible, kSecAttrAccessibleAfterFirstUnlockThisDeviceOnly),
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
}

#[cfg(target_os = "windows")]
mod windows_dpapi {
    use std::path::PathBuf;
    use truepeak_core::KeystoreAnswer;
    use windows::Win32::Foundation::{
        HLOCAL,
        LocalFree,
    };
    use windows::Win32::Security::Cryptography::{
        CRYPT_INTEGER_BLOB,
        CRYPTPROTECT_UI_FORBIDDEN,
        CryptProtectData,
        CryptUnprotectData,
    };
    use windows::core::PCWSTR;

    const DPAPI_FILE: &str = "secret.dpapi";
    const ENTROPY: &[u8] = b"monochromatic-music-player-peak-cache-v1";

    fn dpapi_path() -> Option<PathBuf> {
        return super::super::cache_root().map(|dir| return dir.join(DPAPI_FILE));
    }

    fn make_blob(bytes: &[u8]) -> CRYPT_INTEGER_BLOB {
        return CRYPT_INTEGER_BLOB {
            cbData: bytes.len() as u32,
            pbData: bytes.as_ptr().cast_mut(),
        };
    }

    pub(super) fn load_quiet() -> KeystoreAnswer {
        let Some(path) = dpapi_path() else {
            return KeystoreAnswer::Unreachable;
        };
        return load_quiet_at(&path);
    }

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

    pub(super) fn seal(secret: [u8; 32]) -> bool {
        let Some(path) = dpapi_path() else {
            return false;
        };
        return seal_at(&path, secret);
    }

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

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn dpapi_round_trips_and_rejects_missing_or_corrupt_blob() {
            let nanos = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .expect("clock is after the epoch")
                .as_nanos();
            let dir = crate::test_scratch::scratch_root().join(format!("dpapi-probe-{nanos}"));
            let blob_path = dir.join(DPAPI_FILE);

            assert_eq!(load_quiet_at(&blob_path), KeystoreAnswer::Lost);

            let secret: [u8; 32] = [0x5A_u8; 32];
            assert!(seal_at(&blob_path, secret), "DPAPI seal must succeed");
            let raw = std::fs::read(&blob_path).expect("DPAPI blob written");
            assert!(!raw.is_empty());
            assert!(
                !raw.windows(secret.len()).any(|win| return win == secret),
                "DPAPI blob must not contain plaintext secret bytes"
            );
            assert_eq!(load_quiet_at(&blob_path), KeystoreAnswer::Opened(secret));

            let mut corrupt = raw.clone();
            let last = corrupt.len() - 1;
            corrupt[last] ^= 0xFF;
            std::fs::write(&blob_path, &corrupt).expect("corrupt blob written");
            assert_eq!(load_quiet_at(&blob_path), KeystoreAnswer::Lost);

            let _ = std::fs::remove_dir_all(&dir);
        }
    }
}

//! Platform OS keystore adapter for the desktop encrypted peak cache.
//!
//! Quiet-first policy: launch calls never raise a system unlock dialog.
//! - Linux: queries Freedesktop Secret Service over D-Bus (`zbus`) under `dbus_step_bound`.
//!   `SearchItems` returns unlocked and locked paths without prompting; secrets are read only
//!   from unlocked items, mapping locked items to `KeystoreAnswer::NeedsYou`.
//! - Windows / macOS: returns `KeystoreAnswer::Unreachable` until platform bindings are wired
//!   (time and Opus locks carry the secret meanwhile).

/// Import the normalized keystore answer and secret key type from `truepeak-core`.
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

/// Non-Linux fallback until Windows DPAPI (`Win32_Security_Cryptography`) and macOS Keychain (`objc2-security`) are wired.
#[cfg(not(target_os = "linux"))]
pub(crate) fn load_quiet() -> KeystoreAnswer {
    return KeystoreAnswer::Unreachable;
}

/// Non-Linux fallback for sealing.
#[cfg(not(target_os = "linux"))]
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

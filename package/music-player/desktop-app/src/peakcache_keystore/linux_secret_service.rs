//! Linux Secret Service adapter over D-Bus (`zbus`).
//!
//! Secrets are read only from unlocked items,
//! and searches never prompt for unlock.

/// Import the prompt result type the platform adapter answers.
use super::KeystorePromptResult;
/// Import the stream extension that reads one signal message at a time.
use futures_util::StreamExt;
/// Import the map type for item attributes and returned secrets.
use std::collections::HashMap;
/// Import the non-zero queue bound type used when subscribing to the prompt's completion signal.
use std::num::NonZeroUsize;
/// Import the normalized keystore answer from `truepeak-core`.
use truepeak_core::KeystoreAnswer;
/// Import the D-Bus signal stream that carries the prompt's completion.
use zbus::MessageStream;
/// Import the D-Bus match-rule builder and message-kind constant used to follow the prompt signal.
use zbus::match_rule::MatchRule;
/// Import the D-Bus message kind constant that selects signals.
use zbus::message::Type;
/// Import the D-Bus object path and variant types from `zbus`.
use zbus::{
    OwnedObjectPath,
    OwnedVariant,
    Variant,
};

/// Well-known D-Bus service name of the Secret Service.
const SERVICE: &str = "org.freedesktop.secrets";
/// Object path of the Secret Service root.
const ROOT_PATH: &str = "/org/freedesktop/secrets";
/// Interface name of the Secret Service.
const SERVICE_IFACE: &str = "org.freedesktop.Secret.Service";
/// Interface name of the Secret Service prompt object.
const PROMPT_IFACE: &str = "org.freedesktop.Secret.Prompt";
/// D-Bus property name for the item label.
const PROP_LABEL: &str = "org.freedesktop.Secret.Item.Label";
/// D-Bus property name for the item attributes.
const PROP_ATTRS: &str = "org.freedesktop.Secret.Item.Attributes";
/// Object path of the default collection alias.
const COLLECTION_PATH: &str = "/org/freedesktop/secrets/aliases/default";
/// Interface name of the Secret Service collection.
const COLLECTION_IFACE: &str = "org.freedesktop.Secret.Collection";
/// Attribute key naming the owning application.
const ATTR_APP: &str = "application";
/// Application identifier stored in the item attributes.
const ATTR_APP_VAL: &str = "dev.monochromatic.music-player";
/// Attribute key naming the stored secret's purpose.
const ATTR_PURPOSE: &str = "purpose";
/// Purpose value identifying the peak-cache secret.
const ATTR_PURPOSE_VAL: &str = "peak-cache-secret-v1";

/// Build the secret item attributes identifying this application and purpose.
fn attrs() -> HashMap<&'static str, &'static str> {
    let mut map: HashMap<&'static str, &'static str> = HashMap::new();
    map.insert(ATTR_APP, ATTR_APP_VAL);
    map.insert(ATTR_PURPOSE, ATTR_PURPOSE_VAL);
    return map;
}

/// Open a bounded session-bus connection to the Secret Service.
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

/// Open a plain Secret Service session and return its object path.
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

/// Load the secret from the first unlocked matching item without prompting.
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

/// Wait for the Secret Service prompt object at `stream` to report completion.
/// What:
///     `await_prompt_completion` reads the prompt's `Completed` signal and returns whether it was dismissed.
/// Why:
///     `Prompt.Prompt` returns before the person answers,
///     so the adapter follows the signal to learn whether an unlock happened or the dialog was dismissed.
///
async fn await_prompt_completion(mut stream: MessageStream) -> Option<bool> {
    while let Some(received) = stream.next().await {
        let message = match received {
            Ok(message) => message,
            Err(error) => {
                tracing::debug!(%error, "secret service prompt signal stream ended with an error");
                return None;
            }
        };
        if message
            .header()
            .member()
            .map(ToString::to_string)
            .as_deref()
            != Some("Completed")
        {
            continue;
        }
        let (dismissed,) = match message.body().deserialize::<(bool,)>() {
            Ok(parsed) => parsed,
            Err(_) => return None,
        };
        return Some(dismissed);
    }
    return None;
}

/// Ask the Secret Service to unlock the matching locked item,
/// letting its own prompt appear,
/// and report what the keystore answered afterward.
pub(super) fn prompt_unlock() -> KeystorePromptResult {
    let Some(conn) = open_session() else {
        return KeystorePromptResult::Answered(KeystoreAnswer::Unreachable);
    };
    let search = crate::dbus_step_bound::step(conn.call_method(
        Some(SERVICE),
        ROOT_PATH,
        Some(SERVICE_IFACE),
        "SearchItems",
        &(attrs(),),
    ));
    let Ok(search_msg) = search else {
        return KeystorePromptResult::Answered(KeystoreAnswer::Unreachable);
    };
    let Ok((unlocked, locked)): Result<(Vec<OwnedObjectPath>, Vec<OwnedObjectPath>), _> =
        search_msg.body().deserialize()
    else {
        return KeystorePromptResult::Answered(KeystoreAnswer::Unreachable);
    };
    if !unlocked.is_empty() {
        return KeystorePromptResult::Answered(load_quiet());
    }
    if locked.is_empty() {
        return KeystorePromptResult::Answered(load_quiet());
    }
    let unlock_call = crate::dbus_step_bound::step(conn.call_method(
        Some(SERVICE),
        ROOT_PATH,
        Some(SERVICE_IFACE),
        "Unlock",
        &(&locked,),
    ));
    let Ok(unlock_msg) = unlock_call else {
        return KeystorePromptResult::Answered(KeystoreAnswer::Unreachable);
    };
    let Ok((unlocked_now, prompt_path)): Result<(Vec<OwnedObjectPath>, OwnedObjectPath), _> =
        unlock_msg.body().deserialize()
    else {
        return KeystorePromptResult::Answered(KeystoreAnswer::Unreachable);
    };
    if prompt_path.as_str() == "/" || unlocked_now.len() >= locked.len() {
        return KeystorePromptResult::Answered(load_quiet());
    }
    let rule = match MatchRule::builder()
        .msg_type(Type::Signal)
        .interface(PROMPT_IFACE)
        .member("Completed")
        .path(prompt_path.as_str())
        .build()
    {
        Ok(rule) => rule,
        Err(error) => {
            tracing::debug!(%error, "secret service prompt match rule failed");
            return KeystorePromptResult::Answered(KeystoreAnswer::Unreachable);
        }
    };
    let queue = NonZeroUsize::new(4);
    let stream =
        match crate::dbus_step_bound::step(MessageStream::for_match_rule(rule, &conn, queue)) {
            Ok(stream) => stream,
            Err(error) => {
                tracing::debug!(%error, "secret service prompt subscription failed");
                return KeystorePromptResult::Answered(KeystoreAnswer::Unreachable);
            }
        };
    let prompt_call = crate::dbus_step_bound::step(conn.call_method(
        Some(SERVICE),
        prompt_path.as_str(),
        Some(PROMPT_IFACE),
        "Prompt",
        &("",),
    ));
    if let Err(error) = prompt_call {
        tracing::debug!(%error, "secret service Prompt call failed");
        return KeystorePromptResult::Answered(load_quiet());
    }
    match zbus::block_on(await_prompt_completion(stream)) {
        Some(false) => {
            let answer = load_quiet();
            if answer == KeystoreAnswer::NeedsYou {
                return KeystorePromptResult::Dismissed;
            }
            return KeystorePromptResult::Answered(answer);
        }
        Some(true) | None => return KeystorePromptResult::Dismissed,
    }
}

/// Create the secret item with the plain session's sealed secret value.
pub(super) fn seal(secret: [u8; 32]) -> bool {
    let Some(conn) = open_session() else {
        return false;
    };
    let Some(session_path) = open_plain_secret_session(&conn) else {
        return false;
    };
    let mut props: HashMap<&str, Variant<'_>> = HashMap::new();
    props.insert(
        PROP_LABEL,
        Variant::from("Monochromatic Music Player peak cache"),
    );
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

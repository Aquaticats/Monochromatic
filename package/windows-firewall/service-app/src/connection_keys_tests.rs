//! Controls for keys and caps of honest and hidden-identity pipe clients.

/// Everything in the file under test.
use super::*;

/// A client with a normal thread identity uses the unspoofable process owner as its user key.
#[test]
fn honest_client_uses_process_owner_when_known() {
    let key: String = connection_key(Some("claimed"), Some("alice"));
    assert_eq!(key, "alice");
    let no_process: String = connection_key(Some("alice"), None);
    assert_eq!(no_process, "alice");
    assert_eq!(cap_for_key("alice", 8), 8);
}

/// A client that hid its identity is still attributed to its process owner with a small cap.
#[test]
fn hidden_identity_client_gets_untrusted_key_for_process_owner() {
    let key: String = connection_key(None, Some("alice"));
    assert_eq!(key, format!("{UNTRUSTED_PREFIX}alice"));
    assert_eq!(cap_for_key(key.as_str(), 8), MAX_UNTRUSTED_CLIENTS);
}

/// When even the process owner is unknown all such clients share one small key.
#[test]
fn unknown_client_gets_shared_unidentified_key() {
    let first: String = connection_key(None, None);
    let second: String = connection_key(None, None);
    assert_eq!(first, UNIDENTIFIED_KEY);
    assert_eq!(second, first);
    assert_eq!(cap_for_key(first.as_str(), 8), MAX_UNTRUSTED_CLIENTS);
}

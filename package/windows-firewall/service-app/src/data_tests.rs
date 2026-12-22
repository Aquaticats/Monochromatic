//! Controls for the service state value.

/// Everything in the file under test,
/// its private names included.
use super::*;

/// A fresh state carries the current format version and no entries.
#[test]
fn fresh_state_is_empty_and_versioned() {
    let data: ServiceData = ServiceData::new();
    assert_eq!(data.version, STATE_FILE_VERSION);
    assert!(data.rules.is_empty());
    assert!(data.undo.is_none());
    assert!(data.present.is_empty());
    assert!(data.managed_rule_names.is_empty());
    assert_eq!(data.older_rule_count, 0);
}

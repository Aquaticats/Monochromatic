//! What:
//! Finding out which program started this one.
//! Why:
//! An app password is good for that one only.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('who started this', () => {});
//! ```

/// What:
/// The functions under test.
/// Why:
/// Each test calls one of them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { asLabel, whoStartedThis } from './who_started_this.ts';
/// ```
use super::{
    as_label,
    who_started_this,
};

/// Labels of AppArmor and SELinux are read,
/// and one that is not enforced does not count.
#[test]
fn labels_are_read() {
    for (text, expected) in [
        ("tool (enforce)\n", Some("tool")),
        ("/opt/a b (x) (enforce)\n", Some("/opt/a b (x)")),
        ("tool (complain)\n", None),
        ("unconfined\n", None),
        (
            "system_u:system_r:tool_t:s0\0",
            Some("system_u:system_r:tool_t:s0"),
        ),
        ("", None),
    ] {
        assert_eq!(as_label(text).as_deref(), expected, "{text:?}");
    }
}

/// The program that runs the tests is found by its full path.
#[test]
fn the_starter_is_found() {
    let starter = who_started_this().expect("can be seen");
    assert!(starter.program.starts_with('/'), "{starter:?}");
}

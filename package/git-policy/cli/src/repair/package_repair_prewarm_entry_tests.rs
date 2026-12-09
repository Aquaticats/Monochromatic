//! Controls of the prewarm entry and the one text a record carries it in:
//! what it carries,
//! and what it refuses.

use super::{
    PrewarmEntry,
    decode,
    encode,
};
use std::path::PathBuf;

/// One workspace whose build directory is to be filled,
/// with two members so the payload holds more than one name.
fn entry(
    root: &str,
    from: &str,
    to: &str,
) -> PrewarmEntry {
    return PrewarmEntry {
        root: PathBuf::from(root),
        from: Some(PathBuf::from(from)),
        to: PathBuf::from(to),
        members: vec![
            String::from("monochromatic-lint"),
            String::from("monochromatic-lint-closure"),
        ],
        staged_in: None,
    };
}

/// What:
///  A payload with two workspaces round-trips,
/// and the entries come back in the order the add made them.
/// Why:
///   The record is the only thing the service reads,
/// so what it carries must survive being written and read back.
#[test]
fn two_entries_round_trip_through_the_payload() {
    let entries: Vec<PrewarmEntry> = vec![
        entry(
            "/w/package/linter/rust",
            "/var/mnt/encrypted/cargo-build/ae/b0b48f8399eb6a",
            "/var/mnt/encrypted/cargo-build/6f/0123456789abcd",
        ),
        entry(
            "/w/package/git-policy/cli",
            "/var/mnt/encrypted/cargo-build/2b/89abcdef012345",
            "/var/mnt/encrypted/cargo-build/7c/ba9876543210fe",
        ),
    ];
    let text: String = encode(entries.as_slice()).expect("the payload");
    assert_eq!(decode(text.as_str()).expect("the entries"), entries);
}

/// What:
///  An entry with no member is refused.
/// Why:
///   A clean with nothing to clean would publish the source's own artifacts under the worktree's
/// name,
/// which is exactly what the repair exists to prevent.
#[test]
fn a_payload_that_names_no_member_is_refused() {
    let text: &str = "[{\"root\":\"/w\",\"from\":\"/a\",\"to\":\"/b\",\"members\":[]}]";
    let refused: Result<Vec<PrewarmEntry>, String> = decode(text);
    assert!(refused.is_err(), "{refused:?}");
}

/// What:
///  A payload of no workspace,
/// or of text that is not the array,
/// is refused.
/// Why:
///   A record a person or another release wrote must be reported rather than acted on.
#[test]
fn a_payload_of_nothing_is_refused() {
    for text in [
        "[]",
        "not json",
        "{}",
        "[{\"root\":\"/w\",\"from\":\"/a\",\"to\":\"/b\",\"members\":[\"x\"]",
        "{\"root\":\"/w\"}",
    ] {
        let refused: Result<Vec<PrewarmEntry>, String> = decode(text);
        assert!(refused.is_err(), "{text} was accepted as {refused:?}");
    }
}

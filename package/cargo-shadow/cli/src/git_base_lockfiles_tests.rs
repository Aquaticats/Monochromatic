//! Checks for the wire format of a group of base lockfiles and the failure boundary.

use super::{
    LockBaseRead,
    ReadBaseLockfiles,
    Reply,
    base_lockfile_texts,
    parse_replies,
};

/// Empty blobs and binary contents are distinct from a path Git could not resolve.
#[test]
fn a_payload_can_contain_both_a_delimiter_and_a_copy_of_the_next_header() {
    let missing = "HEAD:./folder\nwith spaces/Cargo.lock";
    let payload = format!("embedded\0{missing} missing\0blob 0\0");
    let stream = format!(
        "blob {}\0{payload}\0{missing} missing\0blob 0\0\0",
        payload.len()
    );
    let requests = ["first".to_string(), missing.to_string(), "last".to_string()];
    let replies = parse_replies(&requests, stream.as_bytes()).expect("all three replies");
    let [Reply::Blob(first), Reply::Missing, Reply::Blob(last)] = replies.as_slice() else {
        panic!("the three replies changed kind or order");
    };
    assert_eq!(*first, payload.as_bytes());
    assert!(last.is_empty());
}

/// A truncated record or an unexpected extra one invalidates the group.
/// The caller
/// falls back to individual reads,
/// including any apparently valid prefix.
#[test]
fn a_partial_or_misaligned_group_cannot_contribute_even_a_prefix() {
    let requests = ["one".to_string(), "two".to_string()];
    let prefix = "blob 1\0a\0";
    let overflow = format!("blob {}0\0", usize::MAX);
    for suffix in [
        "",
        "two missing",
        "one missing\0",
        "two missing\0trailing",
        "two ambiguous\0",
        "tree 1\0x\0",
        "blob \0\0",
        "blob -1\0x\0",
        "blob +1\0x\0",
        "blob 1\0x",
        "blob 1\0xy\0",
        "blob 2\0x",
        overflow.as_str(),
    ] {
        let stream = format!("{prefix}{suffix}");
        assert!(
            parse_replies(&requests, stream.as_bytes()).is_none(),
            "an invalid suffix was accepted: {suffix:?}"
        );
    }
}

/// An injected reader must keep the same cardinality as the Git implementation.
struct WrongCount {
    /// A short list or an extra reply would shift associations at the comparison.
    count: usize,
}

impl ReadBaseLockfiles for WrongCount {
    fn read_lockfiles(
        &self,
        _roots: &[&str],
    ) -> Vec<LockBaseRead> {
        return vec![LockBaseRead::Absent; self.count];
    }
}

#[test]
fn a_mismatch_between_the_answer_count_and_the_requested_roots_refuses_the_comparison() {
    let roots = ["one", "two"];
    for count in [roots.len() - 1, roots.len() + 1] {
        let problem = base_lockfile_texts(
            &WrongCount {
                count,
            },
            &roots,
        )
        .expect_err("cannot identify the missing or extra reply");
        assert!(problem.contains("no versions were checked"), "{problem}");
    }
}

//! Exact names pick worktrees.
//! A case-folded collision can only refuse a removal.

use super::*;

/// The match that picks the worktree to remove starts at a directory boundary,
/// compares the bytes,
/// and needs a non-empty name.
/// Why:
///  Git's own comparison (`fspathcmp` in `dir.c`) folds case only when `core.ignorecase` is set,
/// so a byte comparison is the widest match that cannot pick a worktree Git would refuse.
#[test]
fn the_last_components_match_at_a_directory_boundary_byte_for_byte() {
    for (candidate, operand, expected) in [
        ("/a/b/topic", "topic", true),
        ("/a/b/topic", "b/topic", true),
        ("/a/b/topic", "/a/b/topic", true),
        ("/a/b/mytopic", "topic", false),
        ("/a/b/topic", "Topic", false),
        ("/a/b/TOPIC", "topic", false),
        ("/a/b/topic", "", false),
        ("/b/topic", "/a/b/topic", false),
        ("/a/b/topic", "topic/", false),
    ] {
        assert_eq!(
            ends_with_name(candidate.as_bytes(), operand.as_bytes()),
            expected,
            "{candidate} against {operand}"
        );
    }
}

/// The guard that declines a removal matches ignoring ASCII case,
/// which is at least every name Git's own comparison can match under any `core.ignorecase` setting;
/// a match here only sends the removal to Git.
#[test]
fn the_guard_match_ignores_ascii_case() {
    for (candidate, operand, expected) in [
        ("/a/b/topic", "topic", true),
        ("/a/b/topic", "Topic", true),
        ("/a/b/TOPIC", "topic", true),
        ("/a/b/mytopic", "Topic", false),
        ("/a/b/topic", "", false),
        ("/a/b/topic", "topic/", false),
    ] {
        assert_eq!(
            ends_with_name_ignoring_case(candidate.as_bytes(), operand.as_bytes()),
            expected,
            "{candidate} against {operand}"
        );
    }
}

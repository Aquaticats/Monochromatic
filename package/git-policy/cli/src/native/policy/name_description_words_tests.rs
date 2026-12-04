//! What:
//!  Controls of the splitter:
//!  which words a name is made of,
//!  and what their lowercase copies are.
//! Why:
//!  The rule's verdict is a fact about these words,
//!  so a splitter that answered differently on one name would move the policy's judgement away from the rule's.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(splitDescriptionWords('feat/ccc-push')).toEqual(['feat', 'ccc', 'push']);
//! ```

/// The two readings this control covers.
use super::{
    lower_words,
    split_description_words,
};

/// One name,
/// split into the words the lint rule's classifier would count.
#[test]
fn a_name_is_split_where_the_lint_rule_splits_it() {
    for (name, words) in [
        ("feat/ccc-push", vec!["feat", "ccc", "push"]),
        (
            "feat/git-policy-cli-btrfs-worktree-add",
            vec!["feat", "git", "policy", "cli", "btrfs", "worktree", "add"],
        ),
        ("main", vec!["main"]),
        (
            "changeset-release/main",
            vec!["changeset", "release", "main"],
        ),
        ("bench/fs-B", vec!["bench", "fs", "B"]),
        // A case change inside a run of letters begins a word.
        ("runWithContext", vec!["run", "With", "Context"]),
        (
            "HTTP 304 not modified",
            vec!["HTTP", "304", "not", "modified"],
        ),
        // Everything that is neither a letter nor a digit separates words, and a run of separators is one gap.
        ("a--b__c  d", vec!["a", "b", "c", "d"]),
        ("", Vec::<&str>::new()),
        ("---", Vec::<&str>::new()),
        // A letter outside ASCII is a letter, not a separator.
        ("фикс/что-то-ещё", vec!["фикс", "что", "то", "ещё"]),
    ] {
        assert_eq!(split_description_words(name,), words, "{name}");
    }
}

/// Casing is kept for the check that reads it,
/// and the lowercase copies are what the comparisons read.
#[test]
fn casing_is_kept_and_lowered_separately() {
    let words: Vec<String> = split_description_words("STATE IS UNKNOWN");
    assert_eq!(words, vec!["STATE", "IS", "UNKNOWN"]);
    assert_eq!(
        lower_words(words.as_slice(),),
        vec!["state", "is", "unknown"]
    );
}

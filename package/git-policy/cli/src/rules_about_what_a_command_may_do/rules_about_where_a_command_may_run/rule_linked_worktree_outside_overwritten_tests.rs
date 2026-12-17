//! What:
//!  The notice that names files overwritten outside the worktree,
//!  its bound and count of the rest,
//!  and the comparison that names only entries whose identity changed.
//! Why:
//!  The owner's answer is that the command runs and the wrapper names the overwritten file afterwards;
//!  the notice must stay short,
//!  say no copy was kept,
//!  and never name a file Git left alone.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // outsideOverwrittenNotice(paths)?.includes('and 2 more') === true;
//! // overwrittenOutside(standing) === ['/tmp/fixture/person.txt'];
//! ```

/// The shapes under test.
use super::{
    OUTSIDE_OVERWRITTEN_LIMIT,
    outside_look_failed_notice,
    outside_overwritten_notice,
    overwritten_outside_entries,
    standing_outside_entries,
};
use crate::understanding_the_git_command_you_typed::what_each_git_command_accepts::command_test_support::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove;
use std::path::PathBuf;

/// What:
///  A notice names at most five paths,
///  counts the rest,
///  says the files were overwritten and that the wrapper kept no copy of them,
///  and a single path reads as one.
/// Why:
///  A prefix could write many files and the notice stays short without hiding how many were left out.
#[test]
fn the_notice_lists_a_bounded_number_and_says_no_copy_was_kept() {
    let paths: Vec<String> = (0..OUTSIDE_OVERWRITTEN_LIMIT + 2)
        .map(|index| format!("/outside/file-{index}.txt"))
        .collect();
    let notice: String = outside_overwritten_notice(paths.as_slice()).expect("a notice");
    assert!(notice.contains("overwrote"), "{notice}");
    assert!(notice.contains("no copy"), "{notice}");
    assert!(notice.contains("and 2 more"), "{notice}");
    for (index, path) in paths.iter().enumerate() {
        let listed: bool = notice.contains(path.as_str());
        assert_eq!(
            listed,
            index < OUTSIDE_OVERWRITTEN_LIMIT,
            "path {index} in {notice}"
        );
    }
    let one: String =
        outside_overwritten_notice(&[String::from("/outside/person.txt")]).expect("a notice");
    assert!(one.contains("/outside/person.txt") && one.contains("kept no copy of it"), "{one}");
    assert_eq!(outside_overwritten_notice(&[]), None);
    let failed: String = outside_look_failed_notice("permission denied");
    assert!(failed.contains("could not tell what stood"), "{failed}");
}

/// What:
///  Only an entry whose identity changed between the look and the read after Git ran is named:
///  an unchanged file is left out,
///  a rewritten one is named,
///  and a missing one is named.
/// Why:
///  Git may write some of the places and leave others alone,
///  and the notice names none that Git left alone.
#[test]
fn only_entries_whose_identity_changed_are_named() {
    let root: PathBuf = fixture("outside-overwritten-identity");
    let kept: PathBuf = root.join("kept.txt");
    let changed: PathBuf = root.join("changed.txt");
    let gone: PathBuf = root.join("gone.txt");
    std::fs::write(kept.as_path(), b"person\n").expect("the kept file");
    std::fs::write(changed.as_path(), b"person\n").expect("the changed file");
    std::fs::write(gone.as_path(), b"person\n").expect("the file Git removes");
    let standing = standing_outside_entries(&[kept.clone(), changed.clone(), gone.clone()])
        .expect("the look answered");
    assert_eq!(standing.len(), 3);
    assert!(overwritten_outside_entries(standing.as_slice()).is_empty());
    std::fs::write(changed.as_path(), b"written by Git\n").expect("the overwritten file");
    std::fs::remove_file(gone.as_path()).expect("the removed file");
    let named: Vec<String> = overwritten_outside_entries(standing.as_slice());
    assert_eq!(
        named,
        vec![
            changed.display().to_string(),
            gone.display().to_string()
        ],
        "only the changed and the missing entry are named"
    );
    remove(root.as_path());
}

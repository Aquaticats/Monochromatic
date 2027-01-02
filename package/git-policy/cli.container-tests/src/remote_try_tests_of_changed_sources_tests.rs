//! What:
//!  Unit checks of the tests a `tests` try adds for changed source files.
//! Why:
//!  A branch that changes one source file can break the tests of that file
//!  while the call's words name only others,
//!  as happened on 2026-12-29 when a plan was green and main went red.

use super::*;
use crate::rented_commit_git_query::{
    GitQueries,
    GitQueryOutcome,
};
use std::path::{
    Path,
    PathBuf,
};

/// The source file whose changed enum value left its test behind on 2026-12-29.
const PHASE_SOURCE: &str = "package/git-policy/cli/src/waits_logs_names_and_checksums_used_everywhere/stopping_the_program_at_a_named_step_for_tests/phase_markers_for_crash_tests.rs";
/// Its test sidecar file.
const PHASE_TEST_FILE: &str = "package/git-policy/cli/src/waits_logs_names_and_checksums_used_everywhere/stopping_the_program_at_a_named_step_for_tests/phase_markers_for_crash_tests_tests.rs";
/// The test word the crate's declarations give that test sidecar.
const PHASE_TEST_WORD: &str = "waits_logs_names_and_checksums_used_everywhere::stopping_the_program_at_a_named_step_for_tests::phase_markers_for_crash_tests::tests";
/// The test word of the rules' folder every changed source file brings.
const GUARD_TEST_WORD: &str = "checking_the_source_tree_against_the_rules::";
/// A wrapper source file with no test of its own.
const SOURCE_WITHOUT_TEST: &str = "package/git-policy/cli/src/a_hidden_copy_of_git_data_for_preparing_commits/keeping_the_queue_of_work_a_landed_commit_leaves/claim_expiry_and_temporary_names.rs";

/// A Git stand-in answering the two questions the try asks.
struct FixedGit {
    /// Answer for `git merge-base`.
    merge_base: GitQueryOutcome,
    /// Answer for `git diff`.
    diff: GitQueryOutcome,
}

/// Answer the two changed-file questions from the fixed outcomes.
impl GitQueries for FixedGit {
    fn query(
        &self,
        root: &str,
        args: &[&str],
    ) -> GitQueryOutcome {
        return match args.first() {
            Some(first) if *first == "merge-base" => GitQueryOutcome {
                status: self.merge_base.status,
                stdout: self.merge_base.stdout.clone(),
            },
            Some(first) if *first == "diff" => GitQueryOutcome {
                status: self.diff.status,
                stdout: self.diff.stdout.clone(),
            },
            Some(first) if *first == "ls-tree" => {
                let mut stdout: String = String::new();
                for changed in self.diff.stdout.split('\0') {
                    let Some(mut folder) = Path::new(changed).parent() else {
                        continue;
                    };
                    while !folder.as_os_str().is_empty() {
                        let manifest: PathBuf = folder.join("Cargo.toml");
                        if Path::new(root).join(manifest.as_path()).is_file() {
                            stdout.push_str(manifest.to_string_lossy().as_ref());
                            stdout.push('\0');
                        }
                        let Some(parent) = folder.parent() else {
                            break;
                        };
                        folder = parent;
                    }
                }
                return outcome_of(0, stdout.as_str());
            }
            other => panic!("unexpected Git question: {other:?}"),
        };
    }
}

/// One Git outcome with a status and printed text.
fn outcome_of(
    status: i32,
    stdout: &str,
) -> GitQueryOutcome {
    return GitQueryOutcome {
        status,
        stdout: String::from(stdout),
    };
}

/// A Git that answers a merge base and lists the changed paths.
fn git_with_changed_paths(paths: &[&str]) -> FixedGit {
    let mut stdout: String = String::new();
    for path in paths {
        stdout.push_str(*path);
        stdout.push('\0');
    }
    return FixedGit {
        merge_base: outcome_of(0, "a-base-commit\n"),
        diff: outcome_of(0, stdout.as_str()),
    };
}

/// The repository root holding the wrapper crate's sources.
fn repository_root() -> String {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..");
    return std::fs::canonicalize(root.as_path())
        .expect("the repository root")
        .to_string_lossy()
        .into_owned();
}

/// Run one selection over the changed paths and caller words.
fn selected_for(
    paths: &[&str],
    words: &[&str],
) -> SelectedTests {
    let root: String = repository_root();
    let git: FixedGit = git_with_changed_paths(paths);
    let owned_words: Vec<String> = words
        .iter()
        .map(|word| return String::from(*word))
        .collect();
    return selected_tests_for_commit(
        &git,
        root.as_str(),
        root.as_str(),
        "the-commit",
        owned_words.as_slice(),
    );
}

#[test]
fn a_changed_source_file_brings_its_test_beside_the_words() {
    let selection = selected_for(&[PHASE_SOURCE], &["some_other_word"]);
    assert_eq!(selection.problem, None);
    assert_eq!(
        selection.words,
        vec![
            String::from("some_other_word"),
            String::from(GUARD_TEST_WORD),
            String::from(PHASE_TEST_WORD),
        ]
    );
    let phase_entry = selection
        .added
        .iter()
        .find(|entry| return entry.word == PHASE_TEST_WORD)
        .expect("the phase test word is added");
    assert_eq!(phase_entry.because, PHASE_SOURCE);
}

#[test]
fn a_changed_test_file_selects_that_one_test_module() {
    let selection = selected_for(&[PHASE_TEST_FILE], &["some_other_word"]);
    assert_eq!(selection.problem, None);
    assert_eq!(
        selection.words,
        vec![
            String::from("some_other_word"),
            String::from(GUARD_TEST_WORD),
            String::from(PHASE_TEST_WORD),
        ]
    );
    let phase_entry = selection
        .added
        .iter()
        .find(|entry| return entry.word == PHASE_TEST_WORD)
        .expect("the test file's own test word is added");
    assert_eq!(phase_entry.because, PHASE_TEST_FILE);
}

#[test]
fn a_changed_file_without_a_test_adds_no_test_of_its_own_but_keeps_the_guard() {
    let selection = selected_for(&[SOURCE_WITHOUT_TEST], &["some_other_word"]);
    assert_eq!(selection.problem, None);
    assert_eq!(
        selection.words,
        vec![
            String::from("some_other_word"),
            String::from(GUARD_TEST_WORD),
        ]
    );
    assert_eq!(selection.added.len(), 1);
    assert_eq!(selection.added[0].word, GUARD_TEST_WORD);
}

#[test]
fn a_renamed_file_selects_the_test_of_the_new_path_only() {
    let old_path: &str = "package/git-policy/cli/src/waits_logs_names_and_checksums_used_everywhere/stopping_the_program_at_a_named_step_for_tests/phase_markers_for_crash_tests_renamed_from.rs";
    let selection = selected_for(&[old_path, PHASE_SOURCE], &["some_other_word"]);
    assert_eq!(selection.problem, None);
    assert_eq!(
        selection.words,
        vec![
            String::from("some_other_word"),
            String::from(GUARD_TEST_WORD),
            String::from(PHASE_TEST_WORD),
        ]
    );
    assert!(
        selection
            .words
            .iter()
            .all(|word| return !word.contains("renamed_from")),
        "{:?}",
        selection.words
    );
    let phase_entry = selection
        .added
        .iter()
        .find(|entry| return entry.word == PHASE_TEST_WORD)
        .expect("the new path's test word is added");
    assert_eq!(phase_entry.because, PHASE_SOURCE);
}

#[test]
fn a_deleted_file_adds_no_test_of_its_own_but_still_keeps_the_guard() {
    let deleted: &str = "package/git-policy/cli/src/waits_logs_names_and_checksums_used_everywhere/stopping_the_program_at_a_named_step_for_tests/a_deleted_source_with_tests.rs";
    let selection = selected_for(&[deleted], &["some_other_word"]);
    assert_eq!(selection.problem, None);
    assert_eq!(
        selection.words,
        vec![
            String::from("some_other_word"),
            String::from(GUARD_TEST_WORD),
        ]
    );
    assert_eq!(selection.added.len(), 1);
    assert_eq!(selection.added[0].word, GUARD_TEST_WORD);
}

#[test]
fn words_and_changed_files_that_name_the_same_test_run_once() {
    for word in [PHASE_TEST_WORD, "phase_markers_for_crash_tests"] {
        let selection = selected_for(&[PHASE_SOURCE], &[word]);
        assert_eq!(selection.problem, None);
        assert_eq!(
            selection.words,
            vec![String::from(word), String::from(GUARD_TEST_WORD)]
        );
        assert_eq!(
            selection
                .words
                .iter()
                .filter(|existing| return *existing == word)
                .count(),
            1,
            "{word}"
        );
        assert!(
            selection
                .added
                .iter()
                .all(|entry| return entry.word != PHASE_TEST_WORD),
            "{word}: {:?}",
            selection.added
        );
    }
}

#[test]
fn the_added_tests_are_printed_once_with_the_file_that_brought_each() {
    let selection = selected_for(&[PHASE_SOURCE], &["some_other_word"]);
    let lines: Vec<String> = added_lines_of(&selection);
    assert_eq!(lines.len(), 2, "{lines:?}");
    let phase_lines: Vec<&String> = lines
        .iter()
        .filter(|line| return line.contains(PHASE_TEST_WORD))
        .collect();
    assert_eq!(phase_lines.len(), 1, "{lines:?}");
    assert!(phase_lines[0].contains(PHASE_SOURCE), "{lines:?}");
    let guard_lines: Vec<&String> = lines
        .iter()
        .filter(|line| return line.contains(GUARD_TEST_WORD))
        .collect();
    assert_eq!(guard_lines.len(), 1, "{lines:?}");
    assert!(guard_lines[0].contains(GUARD_REASON), "{lines:?}");
}

#[test]
fn a_changed_library_rust_file_adds_the_source_rules_and_no_wrapper_test_word() {
    let selection = selected_for(
        &["package/fix-packages-after-copying-a-folder/core-rust/src/lib.rs"],
        &["some_other_word"],
    );
    assert_eq!(selection.problem, None);
    assert_eq!(
        selection.words,
        vec![
            String::from("some_other_word"),
            String::from(GUARD_TEST_WORD),
        ]
    );
}

#[test]
fn a_changed_library_file_names_its_rust_package() {
    let root: String = repository_root();
    let git: FixedGit = git_with_changed_paths(&[
        "package/fix-packages-after-copying-a-folder/core-rust/src/lib.rs",
        "README.md",
    ]);
    let packages: Vec<String> = crate::remote_try_changed_source_files::changed_packages_of(
        &git,
        root.as_str(),
        root.as_str(),
        "the-commit",
    )
    .expect("the changed packages read");
    assert_eq!(
        packages,
        vec![String::from(
            "package/fix-packages-after-copying-a-folder/core-rust"
        )]
    );
}

#[test]
fn a_changed_wrapper_file_names_only_the_wrapper_package() {
    let root: String = repository_root();
    let git: FixedGit = git_with_changed_paths(&[PHASE_SOURCE]);
    let packages: Vec<String> = crate::remote_try_changed_source_files::changed_packages_of(
        &git,
        root.as_str(),
        root.as_str(),
        "the-commit",
    )
    .expect("the changed packages read");
    assert_eq!(packages, vec![String::from("package/git-policy/cli")]);
}

#[test]
fn unreadable_changed_files_leave_the_words_alone_and_mark_a_problem() {
    let root: String = repository_root();
    let words: Vec<String> = vec![String::from("some_word")];
    let no_merge_base = FixedGit {
        merge_base: outcome_of(1, ""),
        diff: outcome_of(0, ""),
    };
    let selection = selected_tests_for_commit(
        &no_merge_base,
        root.as_str(),
        root.as_str(),
        "the-commit",
        words.as_slice(),
    );
    assert_eq!(selection.words, words);
    assert!(selection.added.is_empty(), "{:?}", selection.added);
    let problem: String = selection.problem.expect("the unreadable changes are named");
    assert!(problem.contains("merge-base"), "{problem}");
    assert!(problem.contains("origin/main"), "{problem}");
    let no_origin_main = FixedGit {
        merge_base: outcome_of(0, "a-base-commit\n"),
        diff: outcome_of(1, ""),
    };
    let diff_selection = selected_tests_for_commit(
        &no_origin_main,
        root.as_str(),
        root.as_str(),
        "the-commit",
        words.as_slice(),
    );
    assert_eq!(diff_selection.words, words);
    assert!(
        diff_selection.added.is_empty(),
        "{:?}",
        diff_selection.added
    );
    let diff_problem: String = diff_selection.problem.expect("the failed diff is named");
    assert!(diff_problem.contains("git diff exited 1"), "{diff_problem}");
}

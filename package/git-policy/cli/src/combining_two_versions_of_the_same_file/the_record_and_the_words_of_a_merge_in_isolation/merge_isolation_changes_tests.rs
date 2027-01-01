//! Controls for the raw difference reader and the worktree states.

use super::*;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::bounded_query::real_git_within;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::query_answer::QueryAnswer;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::query_bounds::FIXTURE_GIT_BOUND;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_repository_makers::repository;
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::git_context;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::git_text;

/// Two NUL-separated entries read into their sides.
#[test]
fn raw_entries_are_read_with_exact_path_bytes() {
    let zero: String = "0".repeat(40);
    let mut output: Vec<u8> = Vec::new();
    output.extend_from_slice(
        format!(
            ":100644 100755 {} {} M\0a b.txt\0",
            "1".repeat(40),
            "2".repeat(40)
        )
        .as_bytes(),
    );
    output.extend_from_slice(format!(":000000 100644 {zero} {} A\0", "3".repeat(40)).as_bytes());
    output.extend_from_slice(b"dir/\xff.bin\0");
    output.extend_from_slice(
        format!(":120000 000000 {} {zero} D\0link\0", "4".repeat(40)).as_bytes(),
    );
    let changes: Vec<Change> = parse_raw_changes(&output).expect("well-formed output");
    assert_eq!(changes.len(), 3);
    assert_eq!(changes[0].path, b"a b.txt".to_vec());
    assert_eq!(
        (changes[0].old_mode.as_str(), changes[0].new_mode.as_str()),
        ("100644", "100755")
    );
    assert!(changes[0].existed() && changes[0].exists_after());
    assert_eq!(changes[1].path, b"dir/\xff.bin".to_vec());
    assert!(!changes[1].existed() && changes[1].exists_after());
    assert_eq!(changes[1].new_oid, "3".repeat(40));
    assert!(changes[2].existed() && !changes[2].exists_after());
    assert_eq!(changes[2].old_oid, "4".repeat(40));
}

/// Output that is not raw differences is a failure.
#[test]
fn malformed_raw_output_is_refused() {
    assert_eq!(
        parse_raw_changes(b"").expect("empty output is no change"),
        Vec::<Change>::new()
    );
    assert!(parse_raw_changes(b"path-without-header\0x\0").is_err());
    assert!(parse_raw_changes(b":100644 100644 aa bb\0path\0").is_err());
    assert!(parse_raw_changes(b":100644 100644 aa bb M\0").is_err());
}

/// The state of a path is the object Git would record for it.
#[test]
fn a_worktree_path_is_hashed_the_way_git_records_it() {
    let parent: PathBuf = fixture("merge-changes-states");
    let repo: PathBuf = repository(parent.as_path(), "repo");
    std::fs::write(repo.join("file.txt"), b"content\n").expect("file");
    std::fs::create_dir(repo.join("dir")).expect("directory");
    std::os::unix::fs::symlink("file.txt", repo.join("link")).expect("link");
    let context = git_context();
    let expected_file: String = git_text(repo.as_path(), &["hash-object", "file.txt"]);
    assert_eq!(
        worktree_state(&context, repo.as_path(), b"file.txt").expect("file state"),
        WorktreeState::Content {
            object: expected_file,
            mode: String::from("100644")
        }
    );
    let target_blob: String = {
        // What: `real_git_within` owns the start, the input, the two pipes and the wait of one query of real Git,
        //       and ends that query at `FIXTURE_GIT_BOUND` instead of waiting on it for ever.
        // Why: a `hash-object --stdin` read by `wait_with_output` has no ceiling of its own,
        //       and Git that never answered held the whole suite (issue 6436).
        let arguments: Vec<std::ffi::OsString> = ["hash-object", "--stdin"]
            .iter()
            .map(|each| return std::ffi::OsString::from(each))
            .collect();
        let answer: QueryAnswer = real_git_within(
            std::path::Path::new("/usr/bin/git"),
            Some(repo.as_path()),
            &[],
            arguments.as_slice(),
            Some(b"file.txt"),
            FIXTURE_GIT_BOUND,
        );
        String::from_utf8(answer.output.stdout)
            .expect("text")
            .trim()
            .to_owned()
    };
    assert_eq!(
        worktree_state(&context, repo.as_path(), b"link").expect("link state"),
        WorktreeState::Content {
            object: target_blob,
            mode: String::from("120000")
        },
        "a link is hashed from its target text, never from the file it points at"
    );
    assert_eq!(
        worktree_state(&context, repo.as_path(), b"dir").expect("directory"),
        WorktreeState::Other
    );
    assert_eq!(
        worktree_state(&context, repo.as_path(), b"absent.txt").expect("absent"),
        WorktreeState::Missing
    );
    assert_eq!(
        worktree_state(&context, repo.as_path(), b"file.txt/below").expect("below a file"),
        WorktreeState::Missing
    );
    remove(parent.as_path());
}

/// A text-conversion rule applies to the hash,
/// as it does when Git stages the file.
#[test]
fn a_conversion_rule_applies_to_the_hash() {
    let parent: PathBuf = fixture("merge-changes-conversion");
    let repo: PathBuf = repository(parent.as_path(), "repo");
    std::fs::write(repo.join(".gitattributes"), b"*.txt text eol=crlf\n").expect("attributes");
    std::fs::write(repo.join("crlf.txt"), b"one\r\ntwo\r\n").expect("file");
    git(repo.as_path(), &["add", "--", ".gitattributes", "crlf.txt"]);
    let staged: String = git_text(
        repo.as_path(),
        &["ls-files", "--format=%(objectname)", "--", "crlf.txt"],
    );
    assert_eq!(
        worktree_state(&git_context(), repo.as_path(), b"crlf.txt").expect("state"),
        WorktreeState::Content {
            object: staged,
            mode: String::from("100644")
        }
    );
    remove(parent.as_path());
}

/// What:
///  An executable file's state carries the mode Git records for it,
///  so a judgement can tell it from the same bytes without the bit.
/// Why:
///  The state carried the object alone,
/// so a file whose bytes were the branch's and whose executable bit was a person's was read as untouched and replaced.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// chmod('run.sh', 0o755); expect(await worktreeState('run.sh')).toEqual({ kind: 'content', oid: hash('run.sh'), mode: '100755' });
/// ```
#[cfg(unix)]
#[test]
fn an_executable_file_is_read_with_the_mode_git_records() {
    use std::os::unix::fs::PermissionsExt;
    let parent: PathBuf = fixture("merge-changes-executable");
    let repo: PathBuf = repository(parent.as_path(), "repo");
    std::fs::write(repo.join("run.sh"), b"#!/bin/sh\n").expect("file");
    std::fs::set_permissions(repo.join("run.sh"), std::fs::Permissions::from_mode(0o755))
        .expect("the executable bit");
    let state: WorktreeState =
        worktree_state(&git_context(), repo.as_path(), b"run.sh").expect("state");
    let mode: String = match state {
        WorktreeState::Content {
            mode,
            ..
        } => mode,
        other => panic!("an executable file is content, not {other:?}"),
    };
    assert_eq!(mode, "100755");
    remove(parent.as_path());
}

/// What:
///  A repository that ignores file modes says so,
///  and one whose key is unset is read as Git's default.
/// Why:
///  A mode difference must not stop a merge where the filesystem cannot keep the bit,
/// and the strict answer is the one for a repository that says nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(theRepositoryRecordsFileModes(repo)).toBe(true); gitConfig('core.filemode', 'false'); expect(theRepositoryRecordsFileModes(repo)).toBe(false);
/// ```
#[test]
fn a_repository_that_ignores_file_modes_is_read_that_way() {
    let parent: PathBuf = fixture("merge-changes-filemode");
    let repo: PathBuf = repository(parent.as_path(), "repo");
    let context = git_context();
    assert!(
        the_repository_records_file_modes(&context, repo.as_path()),
        "an unset key is Git's default, which records the bit"
    );
    git(repo.as_path(), &["config", "core.filemode", "false"]);
    assert!(
        !the_repository_records_file_modes(&context, repo.as_path()),
        "the repository says it ignores the bit"
    );
    remove(parent.as_path());
}

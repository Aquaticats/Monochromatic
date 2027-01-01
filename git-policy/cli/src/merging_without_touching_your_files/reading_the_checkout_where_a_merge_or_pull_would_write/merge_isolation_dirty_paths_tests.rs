//! Controls for the paths a merge that writes them would discard:
//! the status and ignored-path questions are asked for the merge's own paths,
//! and every shape of work at those paths is still found.

use super::*;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_repository_makers::repository;
use crate::the_real_git_and_the_stand_ins_a_control_starts::recording_git::{
    recording_context,
    recorded_starts,
};
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove;
use std::path::{
    Path,
    PathBuf,
};

/// The arguments after `--` of one recorded start,
/// with the wrapper's top-literal prefix removed.
fn paths_after_dash_dash(start: &str) -> Vec<String> {
    let words: Vec<&str> = start.split_whitespace().collect();
    let Some(at) = words.iter().position(|word| return *word == "--") else {
        return Vec::new();
    };
    let mut paths: Vec<String> = Vec::new();
    for word in &words[at + 1..] {
        paths.push(
            word.strip_prefix(":(top,literal)")
                .unwrap_or(word)
                .to_owned(),
        );
    }
    paths.sort();
    return paths;
}

/// What:
///  The recorded starts that asked `status` or `ls-files --others --ignored`.
/// Why:
///   Both are the full-walk questions this change narrows,
/// so a control reads what path list each was given.
fn status_and_ignored_starts(log: &Path) -> (Vec<String>, Vec<String>) {
    let mut status: Vec<String> = Vec::new();
    let mut ignored: Vec<String> = Vec::new();
    for start in recorded_starts(log) {
        let words: Vec<&str> = start.split_whitespace().collect();
        if words.contains(&"status") && words.contains(&"--porcelain=v1") {
            status.push(start);
            continue;
        }
        if words.contains(&"ls-files") && words.contains(&"--ignored") {
            ignored.push(start);
        }
    }
    return (status, ignored);
}

/// What:
///  Check that every status and ignored query named exactly `expected`,
/// and that `expected` is non-empty.
/// Why:
///   A query that drops a path or asks for the whole worktree passes a behavior check that only reads the answer.
fn assert_asked_only_for(
    log: &Path,
    expected: &[&str],
) {
    let mut expected_paths: Vec<String> = expected
        .iter()
        .map(|path| return (*path).to_owned())
        .collect();
    expected_paths.sort();
    let (status, ignored): (Vec<String>, Vec<String>) = status_and_ignored_starts(log);
    assert!(!status.is_empty(), "a status query was recorded");
    for start in &status {
        assert!(
            start
                .split_whitespace()
                .any(|word| return word == "--literal-pathspecs"),
            "the status query names literal pathspecs: {start}"
        );
        assert_eq!(
            paths_after_dash_dash(start),
            expected_paths,
            "the status query named only the merge's paths: {start}"
        );
    }
    for start in &ignored {
        assert_eq!(
            paths_after_dash_dash(start),
            expected_paths,
            "the ignored query named only the merge's paths: {start}"
        );
    }
}

/// A repository with one commit holding the named files.
fn repository_with(
    name: &str,
    files: &[&str],
) -> (PathBuf, PathBuf) {
    let parent: PathBuf = fixture(name);
    let repo: PathBuf = repository(parent.as_path(), "repo");
    for file in files {
        std::fs::write(repo.join(file), format!("{file} base\n")).expect("base file");
    }
    let mut arguments: Vec<&str> = vec!["add", "--"];
    arguments.extend_from_slice(files);
    git(repo.as_path(), arguments.as_slice());
    git(repo.as_path(), &["commit", "--quiet", "--message=base"]);
    return (parent, repo);
}

/// The session over a recording Git stand-in,
/// and the log it writes.
fn recording_session(
    parent: &Path,
    repo: &Path,
) -> (Session, PathBuf) {
    let (mut context, log): (crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext, PathBuf) =
        recording_context(parent);
    context.global_prefix = vec![std::ffi::OsString::from("-C"), repo.as_os_str().to_owned()];
    return (
        Session {
            context,
        },
        log,
    );
}

/// What:
///  The answer of `dirty_paths` for a test,
///  or a panic naming the read that failed.
/// Why:
///  `Bail` does not implement `Debug`,
///  so a test matches on the result instead of calling `expect`.
fn dirty_read(
    session: &Session,
    root: &Path,
    touched: &[Vec<u8>],
) -> Vec<Vec<u8>> {
    return match dirty_paths(session, root, touched, &[]) {
        Ok(found) => found,
        Err(_) => panic!("the read answers"),
    };
}

/// What:
///  A staged edit at a merge path is found,
/// an edit outside the merge's paths is not,
/// and Git was asked only for the merge's path.
/// Why:
///   Staged work lives in the index,
/// so a lookup of worktree content alone would miss it.
#[test]
fn a_staged_edit_at_a_merge_path_is_found_and_an_edit_elsewhere_is_not() {
    let (parent, repo): (PathBuf, PathBuf) =
        repository_with("merge-paths-staged", &["staged.txt", "outside.txt"]);
    std::fs::write(repo.join("staged.txt"), b"staged edit\n").expect("staged edit");
    git(repo.as_path(), &["add", "--", "staged.txt"]);
    std::fs::write(repo.join("outside.txt"), b"outside edit\n").expect("outside edit");
    let (session, log): (Session, PathBuf) = recording_session(parent.as_path(), repo.as_path());
    let touched: Vec<Vec<u8>> = vec![b"staged.txt".to_vec()];
    let dirty: Vec<Vec<u8>> = dirty_read(&session, repo.as_path(), touched.as_slice());
    assert!(
        dirty.contains(&b"staged.txt".to_vec()),
        "the staged edit is found: {dirty:?}"
    );
    assert!(
        !dirty.contains(&b"outside.txt".to_vec()),
        "the edit outside the merge's paths is not asked for: {dirty:?}"
    );
    assert_asked_only_for(log.as_path(), &["staged.txt"]);
    remove(parent.as_path());
}

/// What:
///  A staged rename whose source or destination is a merge path is found,
/// and Git was asked only for that merge path.
/// Why:
///   A rename's two names are one status entry,
/// and asking for one name must still answer the name the merge writes.
#[test]
fn a_staged_rename_at_a_merge_path_is_found_by_either_name() {
    let (parent, repo): (PathBuf, PathBuf) =
        repository_with("merge-paths-rename", &["old.txt", "outside.txt"]);
    git(repo.as_path(), &["mv", "old.txt", "new.txt"]);
    let (session, log): (Session, PathBuf) = recording_session(parent.as_path(), repo.as_path());
    let source: Vec<Vec<u8>> = vec![b"old.txt".to_vec()];
    let dirty_source: Vec<Vec<u8>> = dirty_read(&session, repo.as_path(), source.as_slice());
    assert!(
        dirty_source.contains(&b"old.txt".to_vec()),
        "the rename's source is found: {dirty_source:?}"
    );
    let destination: Vec<Vec<u8>> = vec![b"new.txt".to_vec()];
    let dirty_destination: Vec<Vec<u8>> =
        dirty_read(&session, repo.as_path(), destination.as_slice());
    assert!(
        dirty_destination.contains(&b"new.txt".to_vec()),
        "the rename's destination is found: {dirty_destination:?}"
    );
    let (status, _ignored): (Vec<String>, Vec<String>) = status_and_ignored_starts(log.as_path());
    assert_eq!(
        status.len(),
        2,
        "one status reading for each name: {status:?}"
    );
    let mut asked: Vec<Vec<String>> = status
        .iter()
        .map(|start| return paths_after_dash_dash(start))
        .collect();
    asked.sort();
    assert_eq!(
        asked,
        vec![vec![String::from("new.txt")], vec![String::from("old.txt")]],
        "each reading named only its one path: {status:?}"
    );
    a_check_literal_spec(status.as_slice());
    remove(parent.as_path());
}

/// Whether every recorded status start names literal pathspecs.
fn a_check_literal_spec(status: &[String]) {
    for start in status {
        assert!(
            start
                .split_whitespace()
                .any(|word| return word == "--literal-pathspecs"),
            "the status query names literal pathspecs: {start}"
        );
    }
}

/// What:
///  A case-only staged rename at a merge path is found,
/// and asked for by its exact bytes.
/// Why:
///   The two names differ only in letter case,
/// and a lookup must keep the path's case as the merge names it.
#[test]
fn a_case_only_staged_rename_at_a_merge_path_is_found() {
    let (parent, repo): (PathBuf, PathBuf) =
        repository_with("merge-paths-case", &["readme.txt", "outside.txt"]);
    git(repo.as_path(), &["mv", "readme.txt", "README.txt"]);
    let (session, log): (Session, PathBuf) = recording_session(parent.as_path(), repo.as_path());
    let touched: Vec<Vec<u8>> = vec![b"readme.txt".to_vec()];
    let dirty: Vec<Vec<u8>> = dirty_read(&session, repo.as_path(), touched.as_slice());
    assert!(
        dirty.contains(&b"readme.txt".to_vec()),
        "the case-only rename's source is found: {dirty:?}"
    );
    assert_asked_only_for(log.as_path(), &["readme.txt"]);
    remove(parent.as_path());
}

/// What:
///  An untracked file and an ignored file under new parent folders are found,
/// and Git was asked only for those paths.
/// Why:
///   The parent folder is new to the repository,
/// so a lookup that skipped the new folder would lose the person's file.
#[test]
fn a_file_under_a_new_parent_folder_is_found_untracked_and_ignored() {
    let (parent, repo): (PathBuf, PathBuf) =
        repository_with("merge-paths-new-parent", &[".gitignore"]);
    std::fs::write(repo.join(".gitignore"), b"ignored-dir/\n").expect("ignore rule");
    git(repo.as_path(), &["add", "--", ".gitignore"]);
    git(
        repo.as_path(),
        &["commit", "--quiet", "--message=ignore rule"],
    );
    std::fs::create_dir_all(repo.join("fresh")).expect("fresh folder");
    std::fs::write(repo.join("fresh/untracked.txt"), b"person untracked\n").expect("untracked");
    std::fs::create_dir_all(repo.join("ignored-dir")).expect("ignored folder");
    std::fs::write(repo.join("ignored-dir/file.txt"), b"person ignored\n").expect("ignored");
    let (session, log): (Session, PathBuf) = recording_session(parent.as_path(), repo.as_path());
    let touched: Vec<Vec<u8>> = vec![
        b"fresh/untracked.txt".to_vec(),
        b"ignored-dir/file.txt".to_vec(),
    ];
    let dirty: Vec<Vec<u8>> = dirty_read(&session, repo.as_path(), touched.as_slice());
    assert!(
        dirty.contains(&b"fresh/untracked.txt".to_vec()),
        "the untracked file under a new parent folder is found: {dirty:?}"
    );
    assert!(
        dirty.contains(&b"ignored-dir/file.txt".to_vec()),
        "the ignored file under a new parent folder is found: {dirty:?}"
    );
    assert_asked_only_for(
        log.as_path(),
        &["fresh/untracked.txt", "ignored-dir/file.txt"],
    );
    let (_status, ignored): (Vec<String>, Vec<String>) = status_and_ignored_starts(log.as_path());
    assert_eq!(
        ignored.len(),
        1,
        "the ignored question was asked: {ignored:?}"
    );
    remove(parent.as_path());
}

/// What:
///  A directory standing at a merge path has its entries found,
/// and Git was asked only for that merge path.
/// Why:
///   A folder the merge replaces with a file holds files below the path the diff names,
/// and a lookup that keeps only exact touched paths would miss them.
#[test]
fn a_directory_at_a_merge_path_has_its_entries_found() {
    let (parent, repo): (PathBuf, PathBuf) =
        repository_with("merge-paths-directory", &["base.txt"]);
    std::fs::create_dir_all(repo.join("added.txt/nested")).expect("folder");
    std::fs::write(repo.join("added.txt/nested/file.txt"), b"person file\n").expect("person file");
    let (session, log): (Session, PathBuf) = recording_session(parent.as_path(), repo.as_path());
    let touched: Vec<Vec<u8>> = vec![b"added.txt".to_vec()];
    let dirty: Vec<Vec<u8>> = dirty_read(&session, repo.as_path(), touched.as_slice());
    assert!(
        dirty.contains(&b"added.txt/nested/file.txt".to_vec()),
        "the person's file below the directory is found: {dirty:?}"
    );
    assert_asked_only_for(log.as_path(), &["added.txt"]);
    remove(parent.as_path());
}

/// What:
///  An untracked file standing where the merge needs a parent folder is found,
/// and that parent path is asked for with the path below it.
/// Why:
///   The merge adds `newdir/child.txt` while the person has a file at `newdir`,
/// and the diff names only `newdir/child.txt`.
#[test]
fn a_file_where_the_merge_needs_a_parent_folder_is_found() {
    let (parent, repo): (PathBuf, PathBuf) =
        repository_with("merge-paths-parent-file", &["base.txt"]);
    std::fs::write(repo.join("newdir"), b"person file\n").expect("person file");
    let (session, log): (Session, PathBuf) = recording_session(parent.as_path(), repo.as_path());
    let touched: Vec<Vec<u8>> = vec![b"newdir/child.txt".to_vec()];
    let dirty: Vec<Vec<u8>> = dirty_read(&session, repo.as_path(), touched.as_slice());
    assert!(
        dirty.contains(&b"newdir".to_vec()),
        "the file standing at the parent path is found: {dirty:?}"
    );
    assert_asked_only_for(log.as_path(), &["newdir", "newdir/child.txt"]);
    remove(parent.as_path());
}

/// What:
///  An ignored file standing where the merge needs a parent folder is found,
/// and that parent path is asked for with the path below it.
/// Why:
///   `git status` never lists an ignored file,
/// and the merge would replace it when it creates the directory.
#[test]
fn an_ignored_file_where_the_merge_needs_a_parent_folder_is_found() {
    let (parent, repo): (PathBuf, PathBuf) =
        repository_with("merge-paths-parent-ignored", &["base.txt"]);
    std::fs::write(repo.join(".gitignore"), b"newdir\n").expect("ignore rule");
    git(repo.as_path(), &["add", "--", ".gitignore"]);
    git(
        repo.as_path(),
        &["commit", "--quiet", "--message=ignore rule"],
    );
    std::fs::write(repo.join("newdir"), b"person ignored\n").expect("person ignored file");
    let (session, log): (Session, PathBuf) = recording_session(parent.as_path(), repo.as_path());
    let touched: Vec<Vec<u8>> = vec![b"newdir/child.txt".to_vec()];
    let dirty: Vec<Vec<u8>> = dirty_read(&session, repo.as_path(), touched.as_slice());
    assert!(
        dirty.contains(&b"newdir".to_vec()),
        "the ignored file standing at the parent path is found: {dirty:?}"
    );
    assert_asked_only_for(log.as_path(), &["newdir", "newdir/child.txt"]);
    remove(parent.as_path());
}

/// What:
///  A dirty submodule at a merge path is found,
/// and Git was asked only for that merge path.
/// Why:
///   A submodule's worktree change is reported at its own path,
/// and a lookup that ignored submodule entries would lose the person's edit.
#[test]
fn a_dirty_submodule_at_a_merge_path_is_found() {
    let parent: PathBuf = fixture("merge-paths-submodule");
    let library: PathBuf = repository(parent.as_path(), "library");
    std::fs::write(library.join("s.txt"), b"library\n").expect("library file");
    git(library.as_path(), &["add", "--", "s.txt"]);
    git(
        library.as_path(),
        &["commit", "--quiet", "--message=library"],
    );
    let repo: PathBuf = repository(parent.as_path(), "repo");
    std::fs::write(repo.join("base.txt"), b"base\n").expect("base file");
    git(repo.as_path(), &["add", "--", "base.txt"]);
    git(repo.as_path(), &["commit", "--quiet", "--message=base"]);
    git(
        repo.as_path(),
        &[
            "-c",
            "protocol.file.allow=always",
            "submodule",
            "add",
            "--quiet",
            library.to_str().expect("text path"),
            "sub",
        ],
    );
    git(
        repo.as_path(),
        &["commit", "--quiet", "--message=submodule"],
    );
    std::fs::write(repo.join("sub/s.txt"), b"person edit\n").expect("submodule edit");
    let (session, log): (Session, PathBuf) = recording_session(parent.as_path(), repo.as_path());
    let touched: Vec<Vec<u8>> = vec![b"sub".to_vec()];
    let dirty: Vec<Vec<u8>> = dirty_read(&session, repo.as_path(), touched.as_slice());
    assert!(
        dirty.contains(&b"sub".to_vec()),
        "the dirty submodule is found: {dirty:?}"
    );
    assert_asked_only_for(log.as_path(), &["sub"]);
    remove(parent.as_path());
}

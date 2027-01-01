//! Controls for the invocation capture:
//!  the layout,
//! the symbolic `HEAD`,
//! the conclusion,
//! the ref backend and the base.

use super::*;
use crate::a_hidden_copy_of_git_data_for_preparing_commits::the_hidden_second_git_folder::capture_invocation_head_and_conclusion::resolve_conclusion_kind;
use crate::a_hidden_copy_of_git_data_for_preparing_commits::the_hidden_second_git_folder::capture_invocation_head_and_conclusion::resolve_symbolic_head;
use crate::a_hidden_copy_of_git_data_for_preparing_commits::the_hidden_second_git_folder::capture_invocation_layout_report::LAYOUT_ANSWERS;
use crate::a_hidden_copy_of_git_data_for_preparing_commits::the_hidden_second_git_folder::capture_invocation_ref_storage_and_base::resolve_ref_format_with;
use crate::running_the_real_git_program::running_a_git_command_reading_its_answers_and_naming_git_processes::git_report_answers::{
    answers_of,
    required_answer,
};
/// The count of answers the one layout query prints,
///  read by the control that hands the report reader its own answers.
/// Where the landing a run serves writes the step it is inside.
use crate::waits_logs_names_and_checksums_used_everywhere::recording_the_write_the_program_is_stuck_in::current_step_record::CurrentStepRecord;
use crate::reading_what_git_saved_on_disk::reading_branches_tags_and_markers::ref_file_answers::tests::{
    Probe,
    probe,
};
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::{
    remove,
};
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::fixture_root_taking_any_name_of_unit_tests::in_a_fixture_root_taking_any_name;
#[cfg(unix)]
use crate::the_real_git_and_the_stand_ins_a_control_starts::recording_git::{
    recorded_starts,
    recording_context,
};
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_repository_makers::repository;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::{
    git_text,
};
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::{
    git_context,
};

/// The conclusion kind of the repository at `repo`,
/// with the layout Git reports for it.
fn conclusion_of(
    repo: &Path,
    amend: bool,
) -> Result<Conclusion, GitFailure> {
    let found: Probe = probe(repo);
    let ref_files: RefFilesLayout<'_> = RefFilesLayout {
        git_dir: found.git_dir.as_path(),
        common_dir: found.common_dir.as_path(),
        ref_format: found.ref_format,
        object_format: found.object_format.as_str(),
    };
    return resolve_conclusion_kind(&git_context(), repo, amend, &ref_files);
}

/// Git's empty tree under SHA-1,
/// the object format of every fixture.
const SHA1_EMPTY_TREE: &str = "4b825dc642cb6eb9a060e54bf8d69288fbee4904";

/// A branch repository reports its branch as the target,
/// a conclusion of none,
/// and its layout.
#[test]
fn branch_layout_names_the_branch_and_the_store() {
    let root: PathBuf = fixture("capture-invocation-branch");
    let repo: PathBuf = repository(root.as_path(), "repo");
    let layout: InvocationLayout =
        capture_invocation_layout(&git_context(), repo.as_path(), false).expect("layout");
    assert_eq!(
        layout.symbolic_head,
        SymbolicHead::Branch(crate::waits_logs_names_and_checksums_used_everywhere::what_a_commondir_file_says_and_a_ref_name_as_git_printed_it::ref_name::RefName::from_text(
            "refs/heads/main"
        ))
    );
    assert_eq!(layout.target_ref, RefName::from_text("refs/heads/main"));
    assert_eq!(layout.conclusion, Conclusion::None);
    assert_eq!(layout.ref_format, RefFormat::Files);
    assert_eq!(layout.object_format, "sha1");
    assert_eq!(layout.empty_tree_oid, SHA1_EMPTY_TREE);
    assert_eq!(
        layout.repository_root,
        std::fs::canonicalize(&repo).expect("fixture")
    );
    assert_eq!(layout.git_dir, repo.join(".git"));
    assert_eq!(layout.common_dir, repo.join(".git"));
    assert_eq!(layout.real_index_path, repo.join(".git").join("index"));
    assert_eq!(layout.object_directory, repo.join(".git").join("objects"));
    assert_eq!(
        layout.registry_root,
        repo.join(".git").join("cli-git-transactions")
    );
    assert!(!layout.invoked_at.is_empty());
    remove(root.as_path());
}

/// The empty tree of a SHA-1 or SHA-256 repository is known without hashing:
///  no `hash-object` start happens and the recorded name is what Git hashes.
#[test]
#[cfg(unix)]
fn the_empty_tree_of_a_known_format_starts_no_hash_object() {
    for format in ["sha1", "sha256"] {
        let root: PathBuf = fixture(format!("capture-invocation-no-hash-{format}").as_str());
        let repo: PathBuf = root.join("repo");
        std::fs::create_dir(&repo).expect("fixture");
        git(
            repo.as_path(),
            &[
                "init",
                "--quiet",
                format!("--object-format={format}").as_str(),
            ],
        );
        let (context, log): (GitContext, PathBuf) = recording_context(root.as_path());
        let layout: InvocationLayout =
            capture_invocation_layout(&context, repo.as_path(), false).expect("layout");
        let starts: Vec<String> = recorded_starts(log.as_path());
        assert!(
            !starts.is_empty(),
            "the recorder must see the layout's other starts"
        );
        for start in &starts {
            assert!(
                !start.starts_with("hash-object"),
                "unexpected start: {start}"
            );
        }
        let oracle: String = git_text(repo.as_path(), &["hash-object", "-t", "tree", "--stdin"]);
        assert_eq!(layout.empty_tree_oid, oracle);
        remove(root.as_path());
    }
}

/// The symbolic `HEAD` of a plain branch or a detached `HEAD` is read from the file:
///  no `symbolic-ref` start happens,
/// and the answer equals Git's.
#[test]
#[cfg(unix)]
fn a_plain_head_starts_no_symbolic_ref() {
    let root: PathBuf = fixture("capture-invocation-no-symbolic-ref");
    let repo: PathBuf = repository(root.as_path(), "repo");
    let (context, log): (GitContext, PathBuf) = recording_context(root.as_path());
    let branch: InvocationLayout =
        capture_invocation_layout(&context, repo.as_path(), false).expect("layout");
    assert_eq!(
        branch.symbolic_head,
        SymbolicHead::Branch(crate::waits_logs_names_and_checksums_used_everywhere::what_a_commondir_file_says_and_a_ref_name_as_git_printed_it::ref_name::RefName::from_text(
            "refs/heads/main"
        ))
    );
    git(repo.as_path(), &["checkout", "--quiet", "--detach"]);
    let detached: InvocationLayout =
        capture_invocation_layout(&context, repo.as_path(), false).expect("layout");
    assert_eq!(detached.symbolic_head, SymbolicHead::Detached);
    let starts: Vec<String> = recorded_starts(log.as_path());
    assert!(
        !starts.is_empty(),
        "the recorder must see the layout's other starts"
    );
    for start in &starts {
        assert!(
            !start.starts_with("symbolic-ref"),
            "unexpected start: {start}"
        );
    }
    remove(root.as_path());
}

/// A `HEAD` the file reader declines is answered by Git with the same semantics as before:
///  a symbolic branch resolves to the end of its chain,
/// and a reftable repository names its real branch.
#[test]
#[cfg(unix)]
fn a_declined_head_falls_back_to_git() {
    let root: PathBuf = fixture("capture-invocation-head-fallback");
    let repo: PathBuf = repository(root.as_path(), "repo");
    git(
        repo.as_path(),
        &["symbolic-ref", "refs/heads/alias", "refs/heads/main"],
    );
    git(
        repo.as_path(),
        &["symbolic-ref", "HEAD", "refs/heads/alias"],
    );
    let (context, log): (GitContext, PathBuf) = recording_context(root.as_path());
    let layout: InvocationLayout =
        capture_invocation_layout(&context, repo.as_path(), false).expect("layout");
    assert_eq!(
        layout.symbolic_head,
        SymbolicHead::Branch(crate::waits_logs_names_and_checksums_used_everywhere::what_a_commondir_file_says_and_a_ref_name_as_git_printed_it::ref_name::RefName::from_text(
            "refs/heads/main"
        ))
    );
    assert_eq!(
        recorded_starts(log.as_path())
            .iter()
            .filter(|start| {
                return start.starts_with("symbolic-ref");
            })
            .count(),
        1
    );

    let reftable_repo: PathBuf = root.join("reftable");
    std::fs::create_dir(&reftable_repo).expect("fixture");
    git(
        reftable_repo.as_path(),
        &[
            "init",
            "--quiet",
            "--initial-branch=trunk",
            "--ref-format=reftable",
        ],
    );
    let reftable: InvocationLayout =
        capture_invocation_layout(&git_context(), reftable_repo.as_path(), false).expect("layout");
    assert_eq!(reftable.ref_format, RefFormat::Reftable);
    assert_eq!(
        reftable.symbolic_head,
        SymbolicHead::Branch(crate::waits_logs_names_and_checksums_used_everywhere::what_a_commondir_file_says_and_a_ref_name_as_git_printed_it::ref_name::RefName::from_text(
            "refs/heads/trunk"
        ))
    );
    remove(root.as_path());
}

/// The landing's compare-and-swap protection:
/// a `HEAD` rewritten after the capture is seen by the next call,
///  because the call reads the file again.
#[test]
fn a_head_rewritten_after_the_capture_is_seen_by_the_next_call() {
    let root: PathBuf = fixture("capture-invocation-head-rewrite");
    let repo: PathBuf = repository(root.as_path(), "repo");
    let head: String = git_text(repo.as_path(), &["rev-parse", "HEAD"]);
    git(
        repo.as_path(),
        &["update-ref", "refs/heads/other", head.as_str()],
    );
    let context = git_context();
    let layout: InvocationLayout =
        capture_invocation_layout(&context, repo.as_path(), false).expect("layout");
    let ref_files: RefFilesLayout<'_> = RefFilesLayout {
        git_dir: layout.git_dir.as_path(),
        common_dir: layout.common_dir.as_path(),
        ref_format: layout.ref_format,
        object_format: layout.object_format.as_str(),
    };
    assert_eq!(
        resolve_symbolic_head(&context, repo.as_path(), &ref_files),
        Ok(layout.symbolic_head.clone())
    );
    std::fs::write(layout.git_dir.join("HEAD"), "ref: refs/heads/other\n").expect("fixture");
    assert_eq!(
        resolve_symbolic_head(&context, repo.as_path(), &ref_files),
        Ok(SymbolicHead::Branch(
            crate::waits_logs_names_and_checksums_used_everywhere::what_a_commondir_file_says_and_a_ref_name_as_git_printed_it::ref_name::RefName::from_text("refs/heads/other")
        ))
    );
    remove(root.as_path());
}

/// A detached `HEAD` makes `HEAD` itself the ref the landing advances.
#[test]
fn detached_head_targets_head_itself() {
    let root: PathBuf = fixture("capture-invocation-detached");
    let repo: PathBuf = repository(root.as_path(), "repo");
    git(repo.as_path(), &["checkout", "--quiet", "--detach"]);
    let layout: InvocationLayout =
        capture_invocation_layout(&git_context(), repo.as_path(), false).expect("layout");
    assert_eq!(layout.symbolic_head, SymbolicHead::Detached);
    assert_eq!(layout.target_ref, RefName::from_text("HEAD"));
    remove(root.as_path());
}

/// Amend wins over any conclusion marker,
/// and each marker decides its own kind.
#[test]
fn conclusion_markers_decide_the_kind() {
    let root: PathBuf = fixture("capture-invocation-conclusion");
    let repo: PathBuf = repository(root.as_path(), "repo");
    let head: String = git_text(repo.as_path(), &["rev-parse", "HEAD"]);
    assert_eq!(conclusion_of(repo.as_path(), true), Ok(Conclusion::Amend));
    std::fs::write(repo.join(".git").join("MERGE_HEAD"), format!("{head}\n")).expect("fixture");
    assert_eq!(conclusion_of(repo.as_path(), false), Ok(Conclusion::Merge));
    std::fs::remove_file(repo.join(".git").join("MERGE_HEAD")).expect("fixture");
    std::fs::write(
        repo.join(".git").join("CHERRY_PICK_HEAD"),
        format!("{head}\n"),
    )
    .expect("fixture");
    assert_eq!(
        conclusion_of(repo.as_path(), false),
        Ok(Conclusion::CherryPick)
    );
    std::fs::remove_file(repo.join(".git").join("CHERRY_PICK_HEAD")).expect("fixture");
    std::fs::write(repo.join(".git").join("REVERT_HEAD"), format!("{head}\n")).expect("fixture");
    assert_eq!(conclusion_of(repo.as_path(), false), Ok(Conclusion::Revert));
    remove(root.as_path());
}

/// An unresolved marker file is not a conclusion:
/// only a resolving pseudoref counts.
#[test]
fn garbage_marker_is_not_a_conclusion() {
    let root: PathBuf = fixture("capture-invocation-garbage-marker");
    let repo: PathBuf = repository(root.as_path(), "repo");
    std::fs::write(repo.join(".git").join("MERGE_HEAD"), "not-an-object\n").expect("fixture");
    assert_eq!(conclusion_of(repo.as_path(), false), Ok(Conclusion::None));
    remove(root.as_path());
}

/// A marker that names an object the repository lacks is still a conclusion in progress.
///  `rev-parse --verify` accepts it and the transaction then fails on the missing object;
///  a batched `cat-file --batch-check` read reports such a marker as missing,
///  which would silently turn a merge into a plain commit that drops the merge parent.
///  This pins why the three markers are probed with `rev-parse --verify` and not read in one call.
#[test]
fn a_marker_naming_a_missing_object_is_still_a_conclusion() {
    let root: PathBuf = fixture("capture-invocation-dangling-marker");
    let repo: PathBuf = repository(root.as_path(), "repo");
    std::fs::write(
        repo.join(".git").join("MERGE_HEAD"),
        format!("{}\n", "a".repeat(40)),
    )
    .expect("fixture");
    assert_eq!(conclusion_of(repo.as_path(), false), Ok(Conclusion::Merge));
    remove(root.as_path());
}

/// The base is the target's commit now,
/// and an unborn target starts from the empty tree.
#[test]
fn base_follows_the_target_and_unborn_uses_the_empty_tree() {
    let root: PathBuf = fixture("capture-invocation-base");
    let repo: PathBuf = repository(root.as_path(), "repo");
    let context = git_context();
    let layout: InvocationLayout =
        capture_invocation_layout(&context, repo.as_path(), false).expect("layout");
    let capture: InvocationCapture =
        capture_invocation_base(&context, repo.as_path(), layout).expect("capture");
    let head: String = git_text(repo.as_path(), &["rev-parse", "HEAD"]);
    assert_eq!(capture.base, Base::Commit(head.clone()));
    assert_eq!(base_revision(&capture), head);

    let unborn_root: PathBuf = fixture("capture-invocation-unborn");
    git(
        unborn_root.as_path(),
        &["init", "--quiet", "--initial-branch=main"],
    );
    let unborn_layout: InvocationLayout =
        capture_invocation_layout(&context, unborn_root.as_path(), false).expect("layout");
    let unborn: InvocationCapture =
        capture_invocation_base(&context, unborn_root.as_path(), unborn_layout).expect("capture");
    assert_eq!(unborn.base, Base::Unborn);
    assert_eq!(base_revision(&unborn), SHA1_EMPTY_TREE);
    remove(unborn_root.as_path());
    remove(root.as_path());
}

/// A linked worktree reports its own Git directory apart from the common directory.
#[test]
fn linked_worktree_separates_git_dir_from_common_dir() {
    let root: PathBuf = fixture("capture-invocation-linked");
    let repo: PathBuf = repository(root.as_path(), "repo");
    let linked: PathBuf = root.join("linked");
    git(
        repo.as_path(),
        &[
            "worktree",
            "add",
            "--quiet",
            "-b",
            "feature",
            linked.to_str().expect("fixture"),
        ],
    );
    let layout: InvocationLayout =
        capture_invocation_layout(&git_context(), linked.as_path(), false).expect("layout");
    assert_eq!(layout.common_dir, repo.join(".git"));
    assert_eq!(
        layout.git_dir,
        repo.join(".git").join("worktrees").join("linked")
    );
    assert_eq!(
        layout.repository_root,
        std::fs::canonicalize(&linked).expect("fixture")
    );
    assert_ne!(layout.git_dir, layout.common_dir);
    remove(root.as_path());
}

/// A directory outside any repository stops the transaction before any mutation.
#[test]
fn outside_a_repository_the_layout_fails() {
    let root: PathBuf = fixture("capture-invocation-outside");
    let error: GitFailure =
        capture_invocation_layout(&git_context(), root.as_path(), false).expect_err("no repo");
    assert!(error.0.contains("rev-parse"), "{}", error.0);
    remove(root.as_path());
}

/// The incomplete-layout guard refuses an empty answer,
/// and a name that ends in a line feed keeps the one that belongs to it.
#[test]
fn an_empty_layout_answer_is_incomplete() {
    let incomplete: Result<&[u8], GitFailure> = Err(GitFailure(String::from(
        "Git returned incomplete repository layout.",
    )));
    assert_eq!(required_answer(b""), incomplete);
    assert_eq!(required_answer(b"\n"), incomplete);
    assert_eq!(required_answer(b"/repo\n"), Ok(b"/repo".as_slice()));
    assert_eq!(
        required_answer(b"/repo\n\n"),
        Ok(b"/repo\n".as_slice()),
        "a name ending in a line feed keeps it"
    );
}

/// What:
///  A report whose pathname holds a line feed has more answers than the layout has pathnames,
///  so none of them is taken for another.
/// Why:
///   The one report is split at every line feed it holds,
///  and only a report with exactly one answer per pathname can be read by place.
#[test]
fn a_report_with_more_answers_than_pathnames_is_not_read_by_place() {
    // One pathname holding a line feed gives the six pathnames and the format one answer too many.
    let answers: [&[u8]; LAYOUT_ANSWERS + 1] = [
        b"/r".as_slice(),
        b"/r/a".as_slice(),
        b"b/.git".as_slice(),
        b"/r/a".as_slice(),
        b"b/.git".as_slice(),
        b"/r/a".as_slice(),
        b"b/.git/index".as_slice(),
        b"sha1".as_slice(),
    ];
    let mut stdout: Vec<u8> = Vec::new();
    for answer in answers {
        stdout.extend_from_slice(answer);
        stdout.push(b'\n');
    }
    assert_eq!(
        answers_of(stdout.as_slice()).len(),
        LAYOUT_ANSWERS + 1,
        "the line feed inside the name added an answer"
    );
}

/// A stand-in Git that logs each start and fails,
/// so a read that starts Git shows in the log.
fn logging_stand_in(root: &Path) -> (GitContext, PathBuf) {
    let log: PathBuf = root.join("starts.log");
    let path: PathBuf = root.join("stand-in");
    let content: String = format!(
        "#!/bin/sh\nprintf '%s\\n' \"$*\" >> '{}'\nexit 99\n",
        log.display()
    );
    monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::fixture_executable::executable(
        path.as_path(),
        content.as_bytes(),
    );
    return (
        GitContext {
            real_git: path,
            overlay: Vec::new(),
            global_prefix: Vec::new(),
            common_dir: None,
            step_record: CurrentStepRecord::nothing(),
        },
        log,
    );
}

/// A snapshot parsed from `(scope, record)` pairs,
/// read with or without global options.
fn listing_snapshot(
    records: &[(&str, &str)],
    without_global_options: bool,
) -> ConfigSnapshot {
    let mut bytes: Vec<u8> = Vec::new();
    for (scope, record) in records {
        bytes.extend_from_slice(scope.as_bytes());
        bytes.push(0);
        bytes.extend_from_slice(record.as_bytes());
        bytes.push(0);
    }
    return ConfigSnapshot::parse(bytes.as_slice(), without_global_options)
        .expect("a well-formed listing");
}

/// A snapshot without the ref storage key proves `files` with no Git start;
/// every other snapshot asks Git.
#[test]
fn the_ref_format_comes_from_a_snapshot_that_proves_files_and_from_git_otherwise() {
    let root: PathBuf = fixture("capture-invocation-ref-format-snapshot");
    let (context, log) = logging_stand_in(root.as_path());
    let proving: ConfigSnapshot = listing_snapshot(&[("local", "core.bare\nfalse")], true);
    assert_eq!(
        resolve_ref_format_with(&context, root.as_path(), Some(&proving)),
        Ok(RefFormat::Files)
    );
    assert!(!log.exists(), "a proving snapshot started Git");
    let naming: ConfigSnapshot =
        listing_snapshot(&[("local", "extensions.refstorage\nreftable")], true);
    let optioned: ConfigSnapshot = listing_snapshot(&[("local", "core.bare\nfalse")], false);
    for snapshot in [Some(&naming), Some(&optioned), None] {
        let _ = resolve_ref_format_with(&context, root.as_path(), snapshot);
    }
    assert_eq!(
        std::fs::read_to_string(log.as_path()).expect("log"),
        "rev-parse --show-ref-format\n".repeat(3)
    );
    remove(root.as_path());
}

/// Real Git:
/// the layout's ref format equals `rev-parse --show-ref-format` for files and reftable repositories.
#[test]
fn the_layout_ref_format_matches_rev_parse_for_files_and_reftable() {
    let root: PathBuf = fixture("capture-invocation-ref-format-real");
    let files: PathBuf = repository(root.as_path(), "files");
    let reftable: PathBuf = root.join("reftable");
    std::fs::create_dir(&reftable).expect("directory");
    git(
        reftable.as_path(),
        &["init", "--quiet", "--ref-format=reftable"],
    );
    git(
        reftable.as_path(),
        &["commit", "--quiet", "--allow-empty", "--message=initial"],
    );
    let context: GitContext = git_context();
    let for_files: InvocationLayout =
        capture_invocation_layout(&context, files.as_path(), false).expect("layout");
    assert_eq!(for_files.ref_format, RefFormat::Files);
    assert!(for_files.config_snapshot.is_some());
    let for_reftable: InvocationLayout =
        capture_invocation_layout(&context, reftable.as_path(), false).expect("layout");
    assert_eq!(for_reftable.ref_format, RefFormat::Reftable);
    remove(root.as_path());
}

/// A reftable store whose configuration moves its tables to a payload path is still read as reftable.
/// Why:
///  Git 2.98 prints `reftable://<payload>` from `rev-parse --show-ref-format`,
///  where Git 2.56 printed only `reftable`,
///  and a caller that compared the whole answer named the store as files.
#[test]
fn a_moved_reftable_store_named_with_a_payload_is_read_as_reftable() {
    let root: PathBuf = fixture("capture-invocation-ref-format-moved");
    let repo: PathBuf = root.join("repo");
    std::fs::create_dir(&repo).expect("directory");
    git(
        repo.as_path(),
        &[
            "init",
            "--quiet",
            "--ref-format=reftable",
            "--initial-branch=main",
        ],
    );
    git(
        repo.as_path(),
        &["commit", "--quiet", "--allow-empty", "--message=initial"],
    );
    let store: PathBuf = root.join("store");
    std::fs::create_dir(&store).expect("store");
    std::fs::rename(repo.join(".git/reftable"), store.join("reftable")).expect("move tables");
    git(
        repo.as_path(),
        &[
            "config",
            "--local",
            "extensions.refstorage",
            format!("reftable://{}", store.display()).as_str(),
        ],
    );
    let layout: InvocationLayout =
        capture_invocation_layout(&git_context(), repo.as_path(), false).expect("layout");
    assert_eq!(layout.ref_format, RefFormat::Reftable);
    remove(root.as_path());
}

/// What:
///  Create a repository whose directory name is `name`'s bytes,
///  with one empty commit on `main`.
/// Why:
///   A name that is not UTF-8,
///  or one that holds a line feed,
///  has no spelling a fixture name can carry,
///  and `repository` takes text.
fn repository_named(
    root: &Path,
    name: &[u8],
) -> PathBuf {
    use std::os::unix::ffi::OsStringExt;
    let repo: PathBuf = root.join(std::ffi::OsString::from_vec(name.to_vec()));
    std::fs::create_dir(repo.as_path()).expect("repository directory");
    git(
        repo.as_path(),
        &["init", "--quiet", "--initial-branch=main"],
    );
    git(
        repo.as_path(),
        &["commit", "--quiet", "--allow-empty", "--message=initial"],
    );
    return repo;
}

/// What:
///  Require every path of `layout` to be the one inside `repo`.
/// Why:
///   The layout is where the commit reads and writes its index,
///  its objects and its scratch directory,
///  so a path that is not the repository's own is a write somewhere else.
fn require_layout_inside(
    repo: &Path,
    layout: &InvocationLayout,
) {
    let git_dir: PathBuf = repo.join(".git");
    assert_eq!(
        layout.repository_root,
        std::fs::canonicalize(repo).expect("fixture"),
        "the worktree root"
    );
    assert_eq!(layout.git_dir, git_dir, "the Git directory");
    assert_eq!(layout.common_dir, git_dir, "the common directory");
    assert_eq!(
        layout.real_index_path,
        git_dir.join("index"),
        "the real index"
    );
    assert_eq!(
        layout.object_directory,
        git_dir.join("objects"),
        "the object directory"
    );
    assert_eq!(
        layout.registry_root,
        git_dir.join("cli-git-transactions"),
        "the transaction registry"
    );
    assert_eq!(layout.object_format, "sha1");
}

/// What:
///  A repository whose directory name is not UTF-8 is captured where it is.
/// Why:
///  The layout keeps the bytes Git prints (`path_bytes.rs`).
///  The in-process report spelled its paths as text and so declined,
///  and the report Git printed was decoded as UTF-8 before it was read,
///  so a commit in such a repository failed with "Git returned non-UTF-8 output."
///  instead of landing.
#[test]
fn a_repository_whose_name_is_not_utf8_is_captured() {
    if !in_a_fixture_root_taking_any_name(
        "a_hidden_copy_of_git_data_for_preparing_commits::the_hidden_second_git_folder::capture_invocation::tests::a_repository_whose_name_is_not_utf8_is_captured",
    ) {
        return;
    }
    let root: PathBuf = fixture("capture-invocation-not-utf8");
    // 0xEF opens a three-byte sequence and is no name on its own, so this is not UTF-8 text.
    let repo: PathBuf = repository_named(root.as_path(), b"rep\xefo");
    let layout: InvocationLayout = capture_invocation_layout(&git_context(), repo.as_path(), false)
        .expect("the layout of a repository whose name is not UTF-8");
    require_layout_inside(repo.as_path(), &layout);
    remove(root.as_path());
}

/// What:
///  A repository whose directory name holds a line feed is captured where it is.
/// Why:
///  A pathname may hold the line feed that separates two answers of one report,
///  and one report split at every line feed read the rest of such a name as the next path:
///  the Git directory,
///  the common directory,
///  the index,
///  the object directory and the registry all named directories that do not exist.
#[test]
fn a_repository_whose_name_holds_a_line_feed_is_captured() {
    let root: PathBuf = fixture("capture-invocation-line-feed");
    let repo: PathBuf = repository_named(root.as_path(), b"a\nb");
    let layout: InvocationLayout = capture_invocation_layout(&git_context(), repo.as_path(), false)
        .expect("the layout of a repository whose name holds a line feed");
    require_layout_inside(repo.as_path(), &layout);
    remove(root.as_path());
}

/// What:
///  The report Git prints is read as bytes,
///  so a pathname that is not UTF-8 reaches the layout unchanged.
/// Why:
///  The in-process reader declines some layouts,
///  and the report it leaves to Git is bytes too;
///  decoding it as UTF-8 refused a repository Git works in.
#[test]
fn the_report_git_prints_is_read_as_bytes() {
    if !in_a_fixture_root_taking_any_name(
        "a_hidden_copy_of_git_data_for_preparing_commits::the_hidden_second_git_folder::capture_invocation::tests::the_report_git_prints_is_read_as_bytes",
    ) {
        return;
    }
    let root: PathBuf = fixture("capture-invocation-not-utf8-from-git");
    let repo: PathBuf = repository_named(root.as_path(), b"na\xefve");
    let mut context: GitContext = git_context();
    context
        .overlay
        .extend(crate::reading_what_git_saved_on_disk::finding_the_git_folders::the_switch_that_turns_the_answers_off::switch_off());
    let layout: InvocationLayout = capture_invocation_layout(&context, repo.as_path(), false)
        .expect("the report Git printed for a repository whose name is not UTF-8");
    require_layout_inside(repo.as_path(), &layout);
    remove(root.as_path());
}

/// What:
///  A pathname that holds a line feed is asked for on its own,
///  so the report Git prints is still split into the paths it names.
/// Why:
///  The answers of one report are separated by line feeds,
///  and a pathname may hold one;
///  a report with more answers than the layout has pathnames cannot be split back into them,
///  so each one is asked for alone then.
#[test]
fn a_pathname_holding_a_line_feed_is_asked_for_on_its_own() {
    let root: PathBuf = fixture("capture-invocation-line-feed-from-git");
    let repo: PathBuf = repository_named(root.as_path(), b"a\nb");
    let mut context: GitContext = git_context();
    context
        .overlay
        .extend(crate::reading_what_git_saved_on_disk::finding_the_git_folders::the_switch_that_turns_the_answers_off::switch_off());
    let layout: InvocationLayout = capture_invocation_layout(&context, repo.as_path(), false)
        .expect("the report Git printed for a repository whose name holds a line feed");
    require_layout_inside(repo.as_path(), &layout);
    remove(root.as_path());
}

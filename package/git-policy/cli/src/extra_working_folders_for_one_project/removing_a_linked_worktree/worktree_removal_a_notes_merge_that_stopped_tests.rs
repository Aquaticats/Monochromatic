//! What:
//!  Controls of the records a `git notes merge` that stopped leaves in a worktree's own Git directory,
//!  and of what a removal makes of them,
//!  in a repository whose references are files and in one that keeps them in reftable tables.
//! Why:
//!  A worktree in that state is clean,
//!  so nothing else of the proof refuses while the record that names the merged notes commit goes with it:
//!  the arm that keeps the worktree and the arm that still lets an ordinary removal go are both here,
//!  and the merge is real Git's own in both stores.
//!  The records stand as two files in the worktree's own Git directory of a files repository and as no file at all
//!  where the ref store keeps them in reftable tables,
//!  so the reading asks Git there and the controls say how many starts that costs.
//!  The sentence those records are kept by has its controls beside the words it is written from
//!  (`worktree_removal_the_sentence_a_person_reads_tests.rs`).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const said = gitWorkItWouldDestroy(context, common, worktree, admin); expect(said).toContain('NOTES_MERGE_PARTIAL');
//! ```

use super::notes_merge_names;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::{
    git,
    git_output,
};
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_repository_makers::repository;
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::git_context;
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext;
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_git_work_it_would_destroy::git_work_it_would_destroy;
use std::path::{
    Path,
    PathBuf,
};
use std::process::Output;

/// What:
///  A repository and one linked worktree of it,
///  in the arrangement every control here works on.
/// Why:
///  The reading asks the worktree's own Git directory and the repository it belongs to,
///  and the removal asks the registration Git made,
///  so a control needs all of them in one place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Fixture = { main: string; common: string; worktree: string };
/// ```
struct Fixture {
    /// The main checkout.
    main: PathBuf,
    /// The common Git directory.
    common: PathBuf,
    /// The linked worktree.
    worktree: PathBuf,
}

/// What:
///  A repository with one commit and one linked worktree on a branch of its own,
///  whose references are files.
/// Why:
///  A notes merge runs in the worktree,
///  so the records it leaves stand in that worktree's own Git directory,
///  which is where the reading looks first.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const fixture = aRepositoryWithAWorktree('notes-merge-kept');
/// ```
fn a_repository_with_a_worktree(name: &str) -> Fixture {
    let root: PathBuf = fixture(name);
    let main: PathBuf = repository(root.as_path(), "main");
    return a_worktree_of(root.as_path(), main);
}

/// What:
///  The same arrangement in a repository that keeps its references in reftable tables.
/// Why:
///  That store keeps `NOTES_MERGE_PARTIAL` and `NOTES_MERGE_REF` as no file at all,
///  so the worktree's own Git directory alone cannot answer for them there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const fixture = aReftableRepositoryWithAWorktree('notes-merge-reftable-kept');
/// ```
fn a_reftable_repository_with_a_worktree(name: &str) -> Fixture {
    let root: PathBuf = fixture(name);
    let main: PathBuf = root.join("main");
    std::fs::create_dir(main.as_path()).expect("the main checkout's folder");
    git(
        main.as_path(),
        &[
            "init",
            "--quiet",
            "--initial-branch=main",
            "--ref-format=reftable",
        ],
    );
    git(
        main.as_path(),
        &["commit", "--quiet", "--allow-empty", "--message=initial"],
    );
    return a_worktree_of(root.as_path(), main);
}

/// What:
///  A linked worktree added to `main` under `root`,
///  with the two paths a control reads resolved.
/// Why:
///  Both makers above need the same add and the same canonical paths,
///  and only the repository they start differ.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const { common, worktree } = aWorktreeOf(root, main);
/// ```
fn a_worktree_of(
    root: &Path,
    main: PathBuf,
) -> Fixture {
    let worktree: PathBuf = root.join("topic");
    git(
        main.as_path(),
        &[
            "worktree",
            "add",
            "--quiet",
            "-b",
            "feature",
            worktree.to_str().expect("a UTF-8 fixture path"),
        ],
    );
    let common: PathBuf =
        std::fs::canonicalize(main.join(".git")).expect("the common Git directory");
    return Fixture {
        main,
        common,
        worktree: std::fs::canonicalize(worktree.as_path()).expect("the worktree's real path"),
    };
}

/// The registration Git made for the one worktree of the fixture.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const admin = join(fixture.common, 'worktrees', 'topic');
/// ```
fn the_registration(fixture: &Fixture) -> PathBuf {
    return fixture.common.join("worktrees").join("topic");
}

/// What:
///  A `git notes merge` that stops on conflicting notes,
///  made by real Git in the fixture's worktree,
///  and the name Git gives the merged notes commit it kept.
/// Why:
///  The state is Git's own and the record's content is what Git wrote there,
///  so nothing about the reading rests on a stand-in for it.
///  The name is asked of Git rather than of the record's file,
///  because a reftable store keeps no such file and Git answers in both stores.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const partial = aNotesMergeThatStopped(fixture);
/// ```
fn a_notes_merge_that_stopped(fixture: &Fixture) -> String {
    git(
        fixture.main.as_path(),
        &[
            "notes",
            "--ref=refs/notes/other",
            "add",
            "--message=the other note",
            "HEAD",
        ],
    );
    git(
        fixture.main.as_path(),
        &["notes", "add", "--message=the main note", "HEAD"],
    );
    let stopped: Output = git_output(
        fixture.worktree.as_path(),
        &["notes", "merge", "refs/notes/other"],
    );
    assert!(
        !stopped.status.success(),
        "the two notes of one commit conflict, so the merge stops: {}",
        String::from_utf8_lossy(stopped.stderr.as_slice())
    );
    let named: Output = git_output(
        fixture.worktree.as_path(),
        &["rev-parse", "--verify", "NOTES_MERGE_PARTIAL"],
    );
    assert!(
        named.status.success(),
        "Git names the merged notes commit it kept: {}",
        String::from_utf8_lossy(named.stderr.as_slice())
    );
    return String::from_utf8_lossy(named.stdout.as_slice())
        .trim()
        .to_owned();
}

/// What:
///  The proof's answer for one fixture,
///  asked through the question every route asks.
/// Why:
///  A removal keeps the worktree when this answers a sentence,
///  and lets it go when it answers nothing,
///  so each arm below asserts on the answer the routes read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const said: string | undefined = theProofsAnswer(fixture);
/// ```
fn the_proofs_answer(fixture: &Fixture) -> Option<String> {
    return git_work_it_would_destroy(
        &git_context(),
        fixture.common.as_path(),
        fixture.worktree.as_path(),
        the_registration(fixture).as_path(),
        false,
    );
}

/// What:
///  A worktree a `git notes merge` stopped in is kept,
///  the reason names the record and the two commands that end the merge,
///  and the commit the record holds is still there.
/// Why:
///  The worktree is clean while the merge stands,
///  so the proof of cleanliness does not refuse,
///  and a removal that asks nothing deletes the only name of that commit.
#[test]
fn a_worktree_a_stopped_notes_merge_stands_in_is_kept() {
    let fixture: Fixture = a_repository_with_a_worktree("notes-merge-kept");
    let partial: String = a_notes_merge_that_stopped(&fixture);
    let record: PathBuf = the_registration(&fixture).join("NOTES_MERGE_PARTIAL");
    assert!(
        record.is_file(),
        "a files repository keeps the partial record as a file of the worktree's own Git directory"
    );
    assert_eq!(
        std::fs::read_to_string(record.as_path())
            .expect("the record of the merge that stopped")
            .trim(),
        partial
    );
    let clean: Output = git_output(fixture.worktree.as_path(), &["status", "--porcelain"]);
    assert!(
        clean.stdout.is_empty(),
        "a worktree a notes merge stopped in is clean, which is why nothing else refuses: {}",
        String::from_utf8_lossy(clean.stdout.as_slice())
    );
    let reason: String =
        the_proofs_answer(&fixture).expect("a stopped notes merge keeps the worktree");
    assert!(reason.contains("NOTES_MERGE_PARTIAL"), "{reason}");
    assert!(reason.contains(&partial[..12]), "{reason}");
    assert!(reason.contains("git notes merge --commit"), "{reason}");
    assert!(reason.contains("git notes merge --abort"), "{reason}");
    assert!(
        reason.contains(fixture.worktree.to_str().expect("a UTF-8 fixture path")),
        "{reason}"
    );
    assert!(
        fixture.worktree.is_dir(),
        "the worktree the merge stands in is still there"
    );
    let still_there: Output = git_output(
        fixture.main.as_path(),
        &["cat-file", "-e", partial.as_str()],
    );
    assert!(
        still_there.status.success(),
        "the commit the record names is still here: {}",
        String::from_utf8_lossy(still_there.stderr.as_slice())
    );
}

/// What:
///  The same state in a repository that keeps its references in reftable tables keeps the worktree too,
///  and the reason names the record even though no file holds it.
/// Why:
///  Measured with Git 2.56.1:
///  such a worktree's own Git directory holds `NOTES_MERGE_WORKTREE` and no `NOTES_MERGE_PARTIAL`,
///  while `git rev-parse --verify NOTES_MERGE_PARTIAL` answers the merged commit there.
///  A reading that looked only at files would let this worktree go and one collection would take that commit.
#[test]
fn a_worktree_a_stopped_notes_merge_stands_in_is_kept_in_a_reftable_repository() {
    let fixture: Fixture = a_reftable_repository_with_a_worktree("notes-merge-reftable-kept");
    let partial: String = a_notes_merge_that_stopped(&fixture);
    let admin: PathBuf = the_registration(&fixture);
    assert!(
        !admin.join("NOTES_MERGE_PARTIAL").exists(),
        "a reftable repository keeps the partial record as no file of the worktree's own Git directory"
    );
    assert!(
        admin.join("NOTES_MERGE_WORKTREE").is_dir(),
        "the conflicted notes stand in the worktree's own Git directory"
    );
    assert_eq!(
        std::fs::read_to_string(admin.join("HEAD").as_path())
            .expect("the worktree's own HEAD record")
            .trim_end(),
        "ref: refs/heads/.invalid",
        "the sign of a linked worktree of a reftable repository"
    );
    let reason: String =
        the_proofs_answer(&fixture).expect("a stopped notes merge keeps the worktree");
    assert!(reason.contains("NOTES_MERGE_PARTIAL"), "{reason}");
    assert!(reason.contains(&partial[..12]), "{reason}");
    assert!(reason.contains("git notes merge --commit"), "{reason}");
    let still_there: Output = git_output(
        fixture.main.as_path(),
        &["cat-file", "-e", partial.as_str()],
    );
    assert!(
        still_there.status.success(),
        "the commit Git names for the record is still here: {}",
        String::from_utf8_lossy(still_there.stderr.as_slice())
    );
}

/// What:
///  A worktree whose own Git directory holds no notes merge record still lets the removal go.
/// Why:
///  The ordinary case must cost no more than it did:
///  a finished worktree whose commits a branch holds is removed,
///  and a proof that kept every clean worktree would be a proof that never lets anything go.
#[test]
fn a_worktree_with_no_notes_merge_record_still_lets_the_removal_go() {
    let fixture: Fixture = a_repository_with_a_worktree("notes-merge-absent");
    assert!(
        !the_registration(&fixture)
            .join("NOTES_MERGE_PARTIAL")
            .exists(),
        "the fixture's Git wrote no notes merge record"
    );
    let said: Option<String> = the_proofs_answer(&fixture);
    assert!(
        said.is_none(),
        "nothing stands in the way of this removal: {said:?}"
    );
    git(
        fixture.main.as_path(),
        &[
            "worktree",
            "remove",
            fixture.worktree.to_str().expect("a UTF-8 fixture path"),
        ],
    );
    assert!(
        !fixture.worktree.exists(),
        "Git's own removal took the worktree"
    );
}

/// What:
///  A worktree of a files repository with no notes merge record costs this reading no Git start.
/// Why:
///  The records are files there,
///  and a proof that started Git for every worktree it asked about would be a cost the
///  ordinary case pays for a state it is not in.
#[test]
fn a_worktree_with_no_notes_merge_in_a_files_repository_costs_no_git_start() {
    let fixture: Fixture = a_repository_with_a_worktree("notes-merge-files-no-git");
    let mut context: GitContext = git_context();
    // A program that is nowhere: a Git start from this reading would fail on it.
    context.real_git = the_registration(&fixture).join("no-git-program-at-this-path");
    let held: Vec<(String, String)> = notes_merge_names(
        &context,
        fixture.worktree.as_path(),
        the_registration(&fixture).as_path(),
    )
    .expect("two records that are files are read without a Git start");
    assert!(held.is_empty(), "{held:?}");
}

/// What:
///  A worktree of a reftable repository with no notes merge record asks Git once,
///  and answers nothing when that Git names no such record.
/// Why:
///  Measured with Git 2.56.1:
///  no file tells "no notes merge" there,
///  so the one start is the cost of the state,
///  and a Git that cannot be asked keeps the worktree rather than reading as clear.
#[test]
fn a_worktree_with_no_notes_merge_in_a_reftable_repository_asks_git_once() {
    let fixture: Fixture = a_reftable_repository_with_a_worktree("notes-merge-reftable-absent");
    let admin: PathBuf = the_registration(&fixture);
    assert!(
        !admin.join("NOTES_MERGE_PARTIAL").exists(),
        "the fixture's Git wrote no notes merge record"
    );
    let mut nowhere: GitContext = git_context();
    nowhere.real_git = admin.join("no-git-program-at-this-path");
    let refused: String = notes_merge_names(&nowhere, fixture.worktree.as_path(), admin.as_path())
        .expect_err("a Git that is nowhere cannot name the record this store keeps elsewhere");
    assert!(refused.contains("NOTES_MERGE_PARTIAL"), "{refused}");
    let held: Vec<(String, String)> =
        notes_merge_names(&git_context(), fixture.worktree.as_path(), admin.as_path())
            .expect("the record this repository does not hold is no answer of Git's");
    assert!(held.is_empty(), "{held:?}");
}

/// What:
///  The partial record is read as the object name it holds,
///  and the reference record's notes reference is no object name.
/// Why:
///  This is the shape both records have when a merge stops,
///  and reading the reference's text as a name would keep a worktree for something that is no object.
#[test]
fn the_partial_record_is_read_as_the_object_name_it_holds() {
    let root: PathBuf = fixture("notes-merge-records");
    let admin: PathBuf = root.join("worktrees").join("topic");
    std::fs::create_dir_all(admin.as_path()).expect("a worktree's own Git directory");
    let object: String = String::from("0f1af2e0f2956d2a1b0c9d8e7f6a5b4c3d2e1f00");
    std::fs::write(
        admin.join("NOTES_MERGE_PARTIAL").as_path(),
        format!("{object}\n"),
    )
    .expect("the record of the merged notes commit");
    std::fs::write(
        admin.join("NOTES_MERGE_REF").as_path(),
        b"ref: refs/notes/commits\n",
    )
    .expect("the record of the notes reference");
    let held: Vec<(String, String)> =
        notes_merge_names(&git_context(), admin.as_path(), admin.as_path())
            .expect("two plain records are read");
    assert_eq!(held.len(), 1, "{held:?}");
    assert_eq!(held[0].0, object);
    assert!(held[0].1.contains("NOTES_MERGE_PARTIAL"), "{}", held[0].1);
}

/// What:
///  A notes merge record that cannot be read keeps the worktree,
///  and the reason names the record.
/// Why:
///  A record of that name may hold the only surviving name of a commit,
///  so a read that refuses is the reason nothing is removed rather than an answer of "no record".
#[test]
fn a_notes_merge_record_that_cannot_be_read_keeps_the_worktree_and_names_the_record() {
    let root: PathBuf = fixture("notes-merge-unreadable");
    let admin: PathBuf = root.join("worktrees").join("topic");
    std::fs::create_dir_all(admin.join("NOTES_MERGE_PARTIAL").as_path())
        .expect("a directory where the record belongs");
    let refused: String = notes_merge_names(&git_context(), admin.as_path(), admin.as_path())
        .expect_err("a record that is no plain file is no answer");
    assert!(refused.contains("NOTES_MERGE_PARTIAL"), "{refused}");
    assert!(refused.contains("cannot be read"), "{refused}");
}

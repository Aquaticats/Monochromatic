//! What:
//!  Controls of the records a `git notes merge` that stopped leaves in a worktree's own Git directory,
//!  and of what a removal makes of them.
//! Why:
//!  A worktree in that state is clean,
//!  so nothing else of the proof refuses while the record that names the merged notes commit goes with it:
//!  the arm that keeps the worktree and the arm that still lets an ordinary removal go are both here,
//!  and the merge is real Git's own.
//!  The sentence those records are kept by has its controls beside the words it is written from
//!  (`worktree_removal_the_sentence_a_person_reads_tests.rs`).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const said = gitWorkItWouldDestroy(context, common, worktree, admin); expect(said).toContain('NOTES_MERGE_PARTIAL');
//! ```

use super::notes_merge_names;
use crate::test_support::{
    fixture,
    git,
    git_context,
    git_output,
    repository,
};
use crate::transaction_git::GitContext;
use crate::worktree_removal_git_work_it_would_destroy::git_work_it_would_destroy;
use std::path::PathBuf;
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
/// type Fixture = { root: string; main: string; common: string; worktree: string };
/// ```
struct Fixture {
    /// The fixture directory that holds the checkout and the worktree.
    main: PathBuf,
    /// The common Git directory.
    common: PathBuf,
    /// The linked worktree.
    worktree: PathBuf,
}

/// What:
///  A repository with one commit and one linked worktree on a branch of its own.
/// Why:
///  A notes merge runs in the worktree,
///  so the records it leaves stand in that worktree's own Git directory,
///  which is where the reading looks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const fixture = aRepositoryWithAWorktree('notes-merge-kept');
/// ```
fn a_repository_with_a_worktree(name: &str) -> Fixture {
    let root: PathBuf = fixture(name);
    let main: PathBuf = repository(root.as_path(), "main");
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
///  and the name of the merged notes commit it kept.
/// Why:
///  The state is Git's own and the record's content is what Git wrote there,
///  so nothing about the reading rests on a stand-in for it.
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
    return std::fs::read_to_string(
        the_registration(fixture)
            .join("NOTES_MERGE_PARTIAL")
            .as_path(),
    )
    .expect("the record of the merge that stopped")
    .trim()
    .to_owned();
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
    let clean: Output = git_output(fixture.worktree.as_path(), &["status", "--porcelain"]);
    assert!(
        clean.stdout.is_empty(),
        "a worktree a notes merge stopped in is clean, which is why nothing else refuses: {}",
        String::from_utf8_lossy(clean.stdout.as_slice())
    );
    let context: GitContext = git_context();
    let said: Option<String> = git_work_it_would_destroy(
        &context,
        fixture.common.as_path(),
        fixture.worktree.as_path(),
        the_registration(&fixture).as_path(),
    );
    let reason: String = said.expect("a commit a stopped notes merge holds keeps the worktree");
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
    let context: GitContext = git_context();
    let said: Option<String> = git_work_it_would_destroy(
        &context,
        fixture.common.as_path(),
        fixture.worktree.as_path(),
        the_registration(&fixture).as_path(),
    );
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
        b"refs/notes/commits\n",
    )
    .expect("the record of the notes reference");
    let held: Vec<(String, String)> =
        notes_merge_names(admin.as_path()).expect("two plain records are read");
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
    let refused: String = notes_merge_names(admin.as_path())
        .expect_err("a record that is no plain file is no answer");
    assert!(refused.contains("NOTES_MERGE_PARTIAL"), "{refused}");
    assert!(refused.contains("cannot be read"), "{refused}");
}

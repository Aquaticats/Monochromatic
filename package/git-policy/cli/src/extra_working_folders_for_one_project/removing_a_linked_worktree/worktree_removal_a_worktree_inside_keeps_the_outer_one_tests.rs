//! Controls for the question whether another worktree this repository registers stands inside the one a removal names.
//! Why:
//!  The reading is one question and two answers,
//!  and each answer keeps the outer worktree:
//!  a registration that names a worktree inside it,
//!  and a registration that cannot be read at all.
//!  A worktree with nothing inside it must still be removed as before,
//!  so the third control is the arm that must not change.

use super::a_worktree_inside_keeps_the_outer_one;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::{
    age,
    remove,
};
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_repository_makers::repository;
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_an_untold_registration_a_pointer_below_names::an_untold_worktree_below_a_tree_not_yet_walked;
use std::path::PathBuf;

/// What:
///  One fixture:
///  the folder that holds everything,
///  the common Git directory of the repository,
///  and the linked worktree a removal would take.
/// Why:
///  The question reads the repository's registrations and compares the worktree each one names with the worktree the
///  removal takes,
///  so both paths have to be in one place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Fixture = { root: string; common: string; worktree: string };
/// ```
struct Fixture {
    /// The fixture folder that holds the checkout and the worktree.
    root: PathBuf,
    /// The common Git directory,
    /// which owns the registrations.
    common: PathBuf,
    /// The linked worktree a removal would take.
    worktree: PathBuf,
}

/// What:
///  A repository holding one tracked file,
///  one linked worktree on a branch of its own,
///  and the common Git directory the question reads the registrations from.
/// Why:
///  Every control here asks about a worktree that could hold another one inside it,
///  so the worktree exists before anything is added inside it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const fixture = aRepositoryWithAWorktree('a-worktree-inside');
/// ```
fn a_repository_with_a_worktree(name: &str) -> Fixture {
    let root: PathBuf = fixture(name);
    let main: PathBuf = repository(root.as_path(), "main");
    let tracked: PathBuf = main.join("tracked.txt");
    std::fs::write(tracked.as_path(), b"tracked\n").expect("a tracked file");
    // What:     the file's times put two minutes into the past, because an index entry whose file is as new as the
    //           index proves nothing by its stat fields and Git hashes it again.
    // Why:      a control that adds a branch here needs the checkout to be the one Git reads, not one it re-examines.
    age(tracked.as_path());
    git(main.as_path(), &["add", "--", "tracked.txt"]);
    git(
        main.as_path(),
        &["commit", "--quiet", "--message=a tracked file"],
    );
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
    // What:     the worktree's real path, which is the path Git's own registration records.
    // Why:      the question compares canonical paths, and a fixture root that a symbolic link leads to would
    //           otherwise be compared with the path it is reached by.
    let real: PathBuf =
        std::fs::canonicalize(worktree.as_path()).expect("the worktree's real path");
    return Fixture {
        root,
        common,
        worktree: real,
    };
}

/// What:
///  A worktree this repository registers inside `fixture`'s worktree,
///  on no branch,
///  under the ignored name this repository's own agents use.
/// Why:
///  A detached worktree is the shape a round of this repository's agents adds,
///  and it is the shape the outer removal takes with it
///  (issue 6428's finding 3).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const inside = addAWorktreeOnNoBranch(fixture); // the nested worktree's real path
/// ```
fn a_worktree_inside(
    fixture: &Fixture,
    name: &str,
) -> PathBuf {
    let inside: PathBuf = fixture.worktree.join(".claude/worktrees").join(name);
    git(
        fixture.worktree.as_path(),
        &[
            "worktree",
            "add",
            "--quiet",
            "--detach",
            inside.to_str().expect("a UTF-8 fixture path"),
        ],
    );
    return std::fs::canonicalize(inside.as_path()).expect("the nested worktree's real path");
}

/// What:
///  A worktree this repository registers inside the one the removal names keeps that removal from going on,
///  and the sentence names the worktree it would take.
/// Why:
///  The nested worktree's tracked edit and its own Git directory go with the outer one,
///  and neither is named anywhere afterwards.
#[test]
fn a_worktree_registered_inside_keeps_the_outer_one() {
    let fixture: Fixture = a_repository_with_a_worktree("a-worktree-inside-registered");
    let inside: PathBuf = a_worktree_inside(&fixture, "nested");
    let said: String =
        a_worktree_inside_keeps_the_outer_one(fixture.common.as_path(), fixture.worktree.as_path())
            .expect("a worktree registered inside the one being removed keeps it");
    assert!(
        said.contains(inside.display().to_string().as_str()),
        "the sentence names the worktree inside: {said}"
    );
    assert!(
        said.contains("whose HEAD is on no branch"),
        "the sentence says the worktree inside has no branch: {said}"
    );
    remove(fixture.root.as_path());
}

/// What:
///  A registration whose record cannot be read is not this reading's to answer for:
///  the worktree that is to go is asked,
///  and the `.git` file of the worktree inside it keeps it.
/// Why:
///  One leftover would otherwise keep every worktree of the repository (issue 7294),
///  and a worktree that really is inside must still stay (issue 6428).
#[test]
fn a_registration_that_cannot_be_read_keeps_only_the_worktree_it_is_inside() {
    let fixture: Fixture = a_repository_with_a_worktree("a-worktree-inside-unreadable");
    let inside: PathBuf = a_worktree_inside(&fixture, "nested");
    let admin: PathBuf = fixture.common.join("worktrees/nested");
    std::fs::write(admin.join("gitdir").as_path(), b"\xff\xfe not text\n")
        .expect("a record no program can read");
    assert_eq!(
        a_worktree_inside_keeps_the_outer_one(fixture.common.as_path(), fixture.worktree.as_path()),
        None,
        "the registrations alone say nothing about it"
    );
    let said: String = an_untold_worktree_below_a_tree_not_yet_walked(
        fixture.common.as_path(),
        fixture.worktree.as_path(),
    )
    .expect("the worktree inside keeps the outer one");
    assert!(
        said.contains(inside.display().to_string().as_str()),
        "the sentence names the folder inside: {said}"
    );
    remove(fixture.root.as_path());
}

/// What:
///  A worktree with no registration inside it is no reason to keep it.
/// Why:
///  This is the answer every removal of an ordinary worktree gets,
///  and an answer that changed it would keep every worktree this program was asked to remove.
#[test]
fn a_worktree_with_no_registration_inside_is_no_reason() {
    let fixture: Fixture = a_repository_with_a_worktree("a-worktree-inside-none");
    assert_eq!(
        a_worktree_inside_keeps_the_outer_one(fixture.common.as_path(), fixture.worktree.as_path(),),
        None,
        "a worktree nothing is registered inside is no reason to keep it"
    );
    remove(fixture.root.as_path());
}

/// What:
///  The same question over a repository whose reference store is reftable.
/// Why:
///  A reftable repository keeps no file for a reference in a linked worktree's own Git directory,
///  so the one record this question reads must be checked in that store:
///  the registration's `gitdir` record is what names the worktree,
///  and the reading answers the same there
///  (measured with Git 2.56.1 on the round's rented machine,
///  `keep/reftable-a-nested-worktree-and-the-records-that-name-it.log`).
#[test]
fn a_worktree_registered_inside_keeps_the_outer_one_in_a_reftable_repository() {
    let root: PathBuf = fixture("a-worktree-inside-reftable");
    let main: PathBuf = root.join("main");
    std::fs::create_dir(main.as_path()).expect("the checkout's folder");
    git(
        main.as_path(),
        &[
            "init",
            "--quiet",
            "--initial-branch=main",
            "--ref-format=reftable",
        ],
    );
    let tracked: PathBuf = main.join("tracked.txt");
    std::fs::write(tracked.as_path(), b"tracked\n").expect("a tracked file");
    age(tracked.as_path());
    git(main.as_path(), &["add", "--", "tracked.txt"]);
    git(
        main.as_path(),
        &["commit", "--quiet", "--message=a tracked file"],
    );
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
    let real: PathBuf =
        std::fs::canonicalize(worktree.as_path()).expect("the worktree's real path");
    let inside: PathBuf = real.join(".claude/worktrees/nested");
    git(
        real.as_path(),
        &[
            "worktree",
            "add",
            "--quiet",
            "--detach",
            inside.to_str().expect("a UTF-8 fixture path"),
        ],
    );
    let nested: PathBuf = std::fs::canonicalize(inside.as_path()).expect("the nested real path");
    // What:     the registration's own record of where its worktree is, read as text.
    // Why:      the question reads exactly this record, so a store that kept it elsewhere would answer with nothing
    //           inside and this control would pass on a reading that never saw the nested worktree.
    let record: PathBuf = common.join("worktrees/nested/gitdir");
    let recorded: String = String::from_utf8(std::fs::read(record.as_path()).expect("the record"))
        .expect("a record of paths");
    assert!(
        recorded
            .trim_end()
            .starts_with(nested.display().to_string().as_str()),
        "the registration names the nested worktree in a reftable repository: {recorded}"
    );
    let said: String = a_worktree_inside_keeps_the_outer_one(common.as_path(), real.as_path())
        .expect("a worktree registered inside the one being removed keeps it");
    assert!(
        said.contains(nested.display().to_string().as_str()),
        "the sentence names the worktree inside: {said}"
    );
    assert!(
        said.contains("another worktree this repository registers is inside it"),
        "the sentence says a registered worktree stands inside: {said}"
    );
    remove(root.as_path());
}

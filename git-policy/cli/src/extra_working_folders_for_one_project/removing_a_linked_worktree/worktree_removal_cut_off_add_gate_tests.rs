//! What:
//!  Controls that a file or a recorded operation appearing after the caller's last look keeps the cut-off worktree,
//!  and is seen again in the moment the destroy is decided.
//! Why:
//!  The proof of cleanliness and the caller's own last look both take time,
//!  and a file written into the folder or a merge record written into its registration in that window
//!  would otherwise go with the worktree.
//!  The controls make that change inside the last look itself,
//!  which is the moment the package rule names,
//!  and assert the folder and the new entry still stand.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! class WriteInTheLastLook implements LastLook { ask() { writeFileSync(...); return ok; } }
//! expect(removeWith(LinuxOperations, request).kind).toBe('refused');
//! ```

use super::the_worktree_is_an_add_cut_off_before_its_index;
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_operations::LinuxOperations;
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_outcome::RemoveOutcome;
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_request_and_last_look::{
    LastLook,
    RemoveRequest,
};
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_when_every_condition_holds::remove_with;
use crate::running_the_real_git_program::the_repository_locations_and_worktree_command_plans_of_one_command::worktree_command_facts::RemovePlan;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_repository_makers::repository;
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::git_context;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove;
use std::ffi::OsString;
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  A repository with one committed file and a cut-off add's worktree.
/// Why:
///  The state is the exact cut-off shape a removal serves,
///  and the last look writes one more entry into it to prove the destroy-moment ask keeps it.
struct CutOffAdd {
    /// The fixture folder the control removes when it ends.
    fixture: PathBuf,
    /// The repository common Git directory.
    common: PathBuf,
    /// The worktree's own Git directory.
    admin: PathBuf,
    /// The worktree folder holding only its `.git` file.
    worktree: PathBuf,
}

/// What:
///  Build the cut-off fixture of one control.
/// Why:
///  Git wrote one committed file in the branch and added the worktree without checking it out,
///  which is issue 7002's shape.
fn a_cut_off_add(name: &str) -> CutOffAdd {
    let fixture: PathBuf = fixture(name);
    let repo: PathBuf = repository(fixture.as_path(), "repo");
    std::fs::write(repo.join("tracked.txt"), b"tracked\n").expect("a tracked file");
    git(repo.as_path(), &["add", "--", "tracked.txt"]);
    git(
        repo.as_path(),
        &[
            "commit",
            "--quiet",
            "--message=tracked",
            "--",
            "tracked.txt",
        ],
    );
    git(
        repo.as_path(),
        &[
            "worktree",
            "add",
            "--quiet",
            "--no-checkout",
            "-b",
            "side",
            "../slot",
        ],
    );
    let worktree: PathBuf =
        std::fs::canonicalize(fixture.join("slot")).expect("the worktree's canonical path");
    let common: PathBuf = std::fs::canonicalize(repo.join(".git"))
        .expect("the common Git directory's canonical path");
    let admin: PathBuf = common.join("worktrees").join("slot");
    return CutOffAdd {
        fixture,
        common,
        admin,
        worktree,
    };
}

/// What:
///  A last look that writes one entry before the destroy is decided.
/// Why:
///  The caller's last look runs immediately before the destroy-moment questions,
///  so what it writes is the state those questions must see.
struct WriteInTheLastLook<'a> {
    /// The path to write.
    path: &'a Path,
    /// The bytes to write there.
    bytes: &'a [u8],
}

impl LastLook for WriteInTheLastLook<'_> {
    fn ask(&self) -> Result<(), String> {
        if let Some(parent) = self.path.parent() {
            std::fs::create_dir_all(parent).map_err(|error| return error.to_string())?;
        }
        return std::fs::write(self.path, self.bytes).map_err(|error| return error.to_string());
    }
}

/// What:
///  Run the removal of the fixture's worktree with one last look.
/// Why:
///  Every control here asks the same removal through the real Linux operations and the real repository.
fn remove_with_last_look(
    made: &CutOffAdd,
    look: &dyn LastLook,
) -> RemoveOutcome {
    let plan: RemovePlan = RemovePlan {
        target: made.worktree.clone(),
        operand: OsString::from("../slot"),
        force: false,
    };
    return remove_with(
        &LinuxOperations,
        &RemoveRequest {
            context: &git_context(),
            plan: &plan,
            common_dir: made.common.as_path(),
            last_look: Some(look),
            remote_fetch_is_no_reason: false,
        },
    );
}

/// What:
///  A file written into the folder after the last look keeps the worktree and is named by the refusal.
/// Why:
///  The second ask of the hidden-edit question reads the folder again in the moment the destroy is decided,
///  so a file that appeared in that window is not deleted with the folder.
#[test]
fn a_file_that_appears_after_the_last_look_keeps_the_cut_off_worktree() {
    let made: CutOffAdd = a_cut_off_add("cut-off-second-look-file");
    assert_eq!(
        the_worktree_is_an_add_cut_off_before_its_index(
            &git_context(),
            made.worktree.as_path(),
            made.admin.as_path(),
            made.common.as_path(),
        ),
        Ok(true),
        "the fixture starts in the cut-off shape"
    );
    let appearing: PathBuf = made.worktree.join("appearing.txt");
    let look: WriteInTheLastLook<'_> = WriteInTheLastLook {
        path: appearing.as_path(),
        bytes: b"written in the last look\n",
    };
    let outcome: RemoveOutcome = remove_with_last_look(&made, &look);
    let RemoveOutcome::Refused(reason) = outcome else {
        panic!("a file in the folder must keep the worktree, got {outcome:?}");
    };
    assert!(
        reason.contains("appearing.txt"),
        "the refusal names the file that appeared: {reason}"
    );
    assert!(
        made.worktree.join(".git").is_file(),
        "the worktree folder is kept"
    );
    assert!(appearing.is_file(), "the file that appeared is kept");
    assert!(made.admin.exists(), "the registration is kept");
    remove(made.fixture.as_path());
}

/// What:
///  An indexless worktree with checked-out files is a cut-off add only while those files match `HEAD`,
///  and a modified or untracked file keeps it and is named.
/// Why:
///  An add cut off before its index was published holds the checked-out files;
///  the gate must serve that shape and still refuse uncommitted work.
#[test]
fn a_checked_out_cut_off_add_is_served_only_while_its_files_match_head() {
    let made: CutOffAdd = a_cut_off_add("cut-off-files-match-head");
    std::fs::write(made.worktree.join("tracked.txt").as_path(), b"tracked\n")
        .expect("the committed file is checked out");
    assert_eq!(
        the_worktree_is_an_add_cut_off_before_its_index(
            &git_context(),
            made.worktree.as_path(),
            made.admin.as_path(),
            made.common.as_path(),
        ),
        Ok(true),
        "an indexless worktree whose files match HEAD is a cut-off add"
    );
    std::fs::write(made.worktree.join("tracked.txt").as_path(), b"changed\n")
        .expect("the tracked file is changed");
    let modified: String = the_worktree_is_an_add_cut_off_before_its_index(
        &git_context(),
        made.worktree.as_path(),
        made.admin.as_path(),
        made.common.as_path(),
    )
    .expect_err("a modified tracked file keeps the worktree");
    assert!(modified.contains("tracked.txt"), "{modified}");
    std::fs::write(made.worktree.join("tracked.txt").as_path(), b"tracked\n")
        .expect("the committed file is put back");
    std::fs::write(made.worktree.join("notes.txt").as_path(), b"a note\n")
        .expect("an untracked file is written");
    let untracked: String = the_worktree_is_an_add_cut_off_before_its_index(
        &git_context(),
        made.worktree.as_path(),
        made.admin.as_path(),
        made.common.as_path(),
    )
    .expect_err("an untracked file keeps the worktree");
    assert!(untracked.contains("notes.txt"), "{untracked}");
    remove(made.fixture.as_path());
}

/// What:
///  An indexless worktree whose files equal a later commit on `main`,
///  including a file tracked despite an ignore rule and an ignored extra file beside them,
///  is served and removed,
///  and one whose files match no commit the repository reaches from a branch is kept and named.
/// Why:
///  A clone taken at a later commit on a branch leaves the registration's `HEAD` at an earlier commit
///  (issue 7002 met one whose files matched a later commit on `main`),
///  so the removal accepts those files only when a commit a branch reaches holds their tree.
#[test]
fn a_checked_out_cut_off_add_whose_files_match_a_later_commit_on_main_is_removed() {
    let fixture_path: PathBuf = fixture("cut-off-files-match-later-commit");
    let repo: PathBuf = repository(fixture_path.as_path(), "repo");
    let rules: &[u8] = b"tracked-ignored.log\nignored-extra.txt\n";
    std::fs::write(repo.join(".gitignore").as_path(), rules).expect("the ignore rules write");
    std::fs::write(repo.join("tracked.txt").as_path(), b"first\n")
        .expect("the tracked file writes");
    std::fs::write(repo.join("tracked-ignored.log").as_path(), b"log one\n")
        .expect("the ignored tracked file writes");
    git(repo.as_path(), &["add", "--", ".gitignore", "tracked.txt"]);
    git(
        repo.as_path(),
        &["add", "--force", "--", "tracked-ignored.log"],
    );
    git(repo.as_path(), &["commit", "--quiet", "--message=first"]);
    git(
        repo.as_path(),
        &[
            "worktree",
            "add",
            "--quiet",
            "--no-checkout",
            "-b",
            "side",
            "../slot",
        ],
    );
    let slot: PathBuf = fixture_path.join("slot");
    let common: PathBuf =
        std::fs::canonicalize(repo.join(".git")).expect("the common Git directory");
    let admin: PathBuf = common.join("worktrees").join("slot");
    assert!(
        !admin.join("index").exists(),
        "the cut-off add wrote no index"
    );
    std::fs::write(repo.join("tracked.txt").as_path(), b"later\n")
        .expect("the tracked file changes");
    std::fs::write(repo.join("tracked-ignored.log").as_path(), b"log two\n")
        .expect("the ignored tracked file changes");
    std::fs::write(repo.join("later.txt").as_path(), b"later file\n")
        .expect("a second file is added");
    git(repo.as_path(), &["add", "--", "tracked.txt", "later.txt"]);
    git(
        repo.as_path(),
        &["add", "--force", "--", "tracked-ignored.log"],
    );
    git(repo.as_path(), &["commit", "--quiet", "--message=later"]);
    for (name, bytes) in [
        (".gitignore", rules),
        ("tracked.txt", b"later\n".as_slice()),
        ("tracked-ignored.log", b"log two\n".as_slice()),
        ("later.txt", b"later file\n".as_slice()),
        ("ignored-extra.txt", b"ignored\n".as_slice()),
    ] {
        std::fs::write(slot.join(name).as_path(), bytes)
            .expect("the later commit's file is written");
    }
    assert_eq!(
        the_worktree_is_an_add_cut_off_before_its_index(
            &git_context(),
            slot.as_path(),
            admin.as_path(),
            common.as_path(),
        ),
        Ok(true),
        "an indexless worktree whose files match a later commit on main is a cut-off add"
    );
    let plan: RemovePlan = RemovePlan {
        target: slot.clone(),
        operand: OsString::from("../slot"),
        force: false,
    };
    let outcome: RemoveOutcome = remove_with(
        &LinuxOperations,
        &RemoveRequest {
            context: &git_context(),
            plan: &plan,
            common_dir: common.as_path(),
            last_look: None,
            remote_fetch_is_no_reason: false,
        },
    );
    assert_eq!(
        outcome,
        RemoveOutcome::RemovedFileByFile,
        "the cut-off folder and its registration are removed"
    );
    assert!(!slot.exists(), "the worktree folder is gone");
    assert!(!admin.exists(), "its registration is gone");
    git(
        repo.as_path(),
        &["rev-parse", "--verify", "refs/heads/side"],
    );
    remove(fixture_path.as_path());
}

/// What:
///  An indexless worktree whose `.git` is a whole repository copied from the main checkout,
///  as a clone taken before its pointer was exchanged leaves it,
///  is removed when its files match a later commit on `main`.
/// Why:
///  The real worktree of issue 7002 held a copied `.git` directory,
///  and the proof names the registration and worktree explicitly,
///  so the copied directory must not change its answer.
#[test]
fn a_checked_out_cut_off_add_whose_git_folder_is_a_copy_is_removed() {
    let fixture_path: PathBuf = fixture("cut-off-files-match-copied-git-folder");
    let repo: PathBuf = repository(fixture_path.as_path(), "repo");
    std::fs::write(repo.join("tracked.txt").as_path(), b"first\n")
        .expect("the tracked file writes");
    git(repo.as_path(), &["add", "--", "tracked.txt"]);
    git(repo.as_path(), &["commit", "--quiet", "--message=first"]);
    git(
        repo.as_path(),
        &[
            "worktree",
            "add",
            "--quiet",
            "--no-checkout",
            "-b",
            "side",
            "../slot",
        ],
    );
    let slot: PathBuf = fixture_path.join("slot");
    let common: PathBuf =
        std::fs::canonicalize(repo.join(".git")).expect("the common Git directory");
    let admin: PathBuf = common.join("worktrees").join("slot");
    std::fs::remove_file(slot.join(".git").as_path())
        .expect("the pointer is taken out before the exchange");
    monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::fixture_repository_copy::copy_a_fixture_repository(
        common.as_path(),
        slot.join(".git").as_path(),
        None,
    );
    std::fs::write(repo.join("tracked.txt").as_path(), b"later\n")
        .expect("the tracked file changes");
    git(repo.as_path(), &["add", "--", "tracked.txt"]);
    git(repo.as_path(), &["commit", "--quiet", "--message=later"]);
    std::fs::write(slot.join("tracked.txt").as_path(), b"later\n")
        .expect("the later commit's file is written");
    assert!(
        !admin.join("index").exists(),
        "the cut-off registration holds no index"
    );
    assert_eq!(
        the_worktree_is_an_add_cut_off_before_its_index(
            &git_context(),
            slot.as_path(),
            admin.as_path(),
            common.as_path(),
        ),
        Ok(true),
        "a copied .git folder does not keep a matching worktree from removal"
    );
    let plan: RemovePlan = RemovePlan {
        target: slot.clone(),
        operand: OsString::from("../slot"),
        force: false,
    };
    let outcome: RemoveOutcome = remove_with(
        &LinuxOperations,
        &RemoveRequest {
            context: &git_context(),
            plan: &plan,
            common_dir: common.as_path(),
            last_look: None,
            remote_fetch_is_no_reason: false,
        },
    );
    assert_eq!(
        outcome,
        RemoveOutcome::RemovedFileByFile,
        "the cut-off folder and its registration are removed"
    );
    assert!(!slot.exists(), "the worktree folder is gone");
    assert!(!admin.exists(), "its registration is gone");
    remove(fixture_path.as_path());
}

/// What:
///  An indexless worktree whose files match no commit a branch reaches is refused,
///  the refusal names the changed file,
///  and the folder and its registration stay.
/// Why:
///  The wider rule accepts only files the repository already holds in a commit a branch reaches,
///  so a person's edit that no commit holds is never deleted.
#[test]
fn a_checked_out_cut_off_add_whose_files_match_no_commit_is_refused() {
    let made: CutOffAdd = a_cut_off_add("cut-off-files-match-no-commit");
    std::fs::write(
        made.worktree.join("tracked.txt").as_path(),
        b"uncommitted\n",
    )
    .expect("the tracked file is edited");
    let reason: String = the_worktree_is_an_add_cut_off_before_its_index(
        &git_context(),
        made.worktree.as_path(),
        made.admin.as_path(),
        made.common.as_path(),
    )
    .expect_err("files matching no commit keep the worktree");
    assert!(
        reason.contains("tracked.txt"),
        "the refusal names the changed file: {reason}"
    );
    let plan: RemovePlan = RemovePlan {
        target: made.worktree.clone(),
        operand: OsString::from("../slot"),
        force: false,
    };
    let outcome: RemoveOutcome = remove_with(
        &LinuxOperations,
        &RemoveRequest {
            context: &git_context(),
            plan: &plan,
            common_dir: made.common.as_path(),
            last_look: None,
            remote_fetch_is_no_reason: false,
        },
    );
    let RemoveOutcome::Refused(said) = outcome else {
        panic!("files matching no commit must keep the worktree, got {outcome:?}");
    };
    assert!(said.contains("tracked.txt"), "{said}");
    assert!(
        made.worktree.join("tracked.txt").is_file(),
        "the edited file is kept"
    );
    assert!(made.admin.exists(), "the registration is kept");
    remove(made.fixture.as_path());
}

/// What:
///  A merge record written into the registration after the last look keeps the worktree and is named by the refusal.
/// Why:
///  The cut-off gate reads the registration's markers again in the moment the destroy is decided,
///  so an operation recorded in that window keeps the folder and its marker.
#[test]
fn a_merge_record_that_appears_after_the_last_look_keeps_the_cut_off_worktree() {
    let made: CutOffAdd = a_cut_off_add("cut-off-second-look-merge-marker");
    let marker: PathBuf = made.admin.join("MERGE_HEAD");
    let look: WriteInTheLastLook<'_> = WriteInTheLastLook {
        path: marker.as_path(),
        bytes: b"0000000000000000000000000000000000000000\n",
    };
    let outcome: RemoveOutcome = remove_with_last_look(&made, &look);
    let RemoveOutcome::Refused(reason) = outcome else {
        panic!("a merge record must keep the worktree, got {outcome:?}");
    };
    assert!(
        reason.contains("MERGE_HEAD"),
        "the refusal names the merge record: {reason}"
    );
    assert!(
        made.worktree.join(".git").is_file(),
        "the worktree folder is kept"
    );
    assert!(marker.is_file(), "the merge record is kept");
    assert!(made.admin.exists(), "the registration is kept");
    remove(made.fixture.as_path());
}

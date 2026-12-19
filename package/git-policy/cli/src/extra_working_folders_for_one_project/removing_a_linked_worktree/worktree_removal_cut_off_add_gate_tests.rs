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
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture;
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git;
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture_repository_makers::repository;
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

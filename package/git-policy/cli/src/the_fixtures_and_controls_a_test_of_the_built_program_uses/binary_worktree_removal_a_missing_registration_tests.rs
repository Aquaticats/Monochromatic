//! What:
//!  What a typed `git worktree remove` does with a folder whose `.git` file names an entry of this repository's
//!  `.git/worktrees` that does not exist,
//!  as an interrupted `git worktree add` can leave after its registration went:
//!  the forced command the interrupted-add notice prints removes the folder and the next command is silent,
//!  an unforced removal leaves the folder and names that command,
//!  and a folder without a `.git` file or whose `.git` names another repository stays refused as Git refuses it.
//! Why:
//!  On 2026-12-31 a killed `git worktree add` left such a folder and the notice advised
//!  `git worktree remove --force -- <path>`,
//!  which answered `fatal: '<path>' is not a working tree`,
//!  exited 128,
//!  and left the notice on every later command.
//!  The command the program itself printed therefore has to remove that folder.

use crate::support::wrapped;
use crate::support_fixture_directories::{
    fixture,
    remove,
};
use crate::support_fixture_service::Fixture;
use crate::support_observation::Observed;
use crate::support_observation_waiting_for_the_after_commit_work::settle_service_work;
use crate::support_running_a_command_and_reading_the_answer::{
    git,
    repository,
    run_wrapped,
    stderr_of,
};
use git_policy_cli::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_journal::ensure_journal_root;
use git_policy_cli::extra_working_folders_for_one_project::planning_a_worktree_add_and_what_git_made::worktree_add_binding_record::planned_record;
use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::quoting_bytes_for_a_shell_command::operand_after_the_end_of_options;
use std::ffi::OsStr;
use std::path::{
    Path,
    PathBuf,
};

/// The identifier the control gives the add's destination record.
/// Why:
///  the record is read by its `.add` suffix,
///  and any identifier works because no stage claim of its own stands beside it.
const RECORD_IDENTIFIER: &str = "missing-registration";

/// The suffix `worktree_copy_stage_claim.rs` writes an add's destination record under.
/// Why:
///  the binary test target cannot read the crate-private `DESTINATION_SUFFIX`,
///  so the record this control plants has to name it here.
const DESTINATION_RECORD_SUFFIX: &str = ".add";

/// What:
///  A repository and the folder an interrupted `git worktree add` left:
///  a folder with files and a `.git` file naming this repository's missing `worktrees/slot` entry,
///  with the wrapper's own planned-add record beside it.
/// Why:
///  the shape is the incident's and every control starts from it.
fn interrupted_add_state(name: &str) -> (Fixture, PathBuf, PathBuf) {
    let fixture: Fixture = fixture(name);
    let repo: PathBuf = repository(&fixture, OsStr::new("repo"));
    let common: PathBuf = std::fs::canonicalize(repo.join(".git")).expect("canonical common");
    let slot: PathBuf = std::fs::canonicalize(fixture.root.as_path())
        .expect("canonical fixture root")
        .join("slot");
    std::fs::create_dir_all(slot.join("folder")).expect("the folder the add wrote");
    std::fs::write(slot.join("folder/file.txt"), b"partial\n").expect("a file the add wrote");
    let missing_registration: PathBuf = common.join("worktrees/slot");
    assert!(
        !missing_registration.exists(),
        "the registration the pointer names is missing"
    );
    std::fs::write(
        slot.join(".git"),
        format!("gitdir: {}\n", missing_registration.display()).as_bytes(),
    )
    .expect("the pointer the add wrote");
    let root: PathBuf = ensure_journal_root(common.as_path()).expect("the records folder");
    let record: PathBuf = root.join(format!("{RECORD_IDENTIFIER}{DESTINATION_RECORD_SUFFIX}"));
    std::fs::write(record, planned_record(slot.as_path()).as_bytes()).expect("the add's record");
    return (fixture, repo, slot);
}

/// The forced removal command the interrupted-add notice prints for `slot`.
fn printed_removal_command(slot: &Path) -> String {
    return format!(
        "git worktree remove --force {}",
        operand_after_the_end_of_options(slot.as_os_str().as_encoded_bytes())
    );
}

/// What:
///  The command the interrupted-add notice prints removes the folder with status 0,
///  and the next command prints no notice.
/// Why:
///  This is the one result the task asks for,
///  and the red it closes is Git's `fatal: '<path>' is not a working tree` on the notice's own advice.
#[test]
fn the_command_the_interrupted_add_notice_prints_removes_the_folder() {
    let (fixture, repo, slot) = interrupted_add_state("missing-registration-notice");
    git(
        &fixture,
        repo.as_path(),
        &["worktree", "add", "--quiet", "--detach", "../observer"],
    );
    let observer: PathBuf = fixture.root.join("observer");
    let listing: Observed = run_wrapped(&fixture, observer.as_path(), &["status"]);
    let notice: String = stderr_of(&listing);
    assert_eq!(listing.code, Some(0), "the command runs: {notice}");
    assert!(
        notice.contains("nothing proves it is the add's"),
        "a command in a linked worktree prints the interrupted-add notice: {notice}"
    );
    let command: String = printed_removal_command(slot.as_path());
    assert!(
        notice.contains(command.as_str()),
        "the notice prints the removal command {command:?}: {notice}"
    );
    let words: Vec<&str> = command.split_whitespace().skip(1).collect();
    let removed: Observed = crate::support_observation::observe(
        wrapped(&fixture)
            .current_dir(repo.as_path())
            .args(words.as_slice()),
        b"",
    );
    let said: String = stderr_of(&removed);
    assert_eq!(removed.code, Some(0), "the printed command runs: {said}");
    assert!(!slot.exists(), "the folder is gone: {said}");
    let after: Observed = run_wrapped(&fixture, observer.as_path(), &["status"]);
    assert_eq!(after.code, Some(0), "{}", stderr_of(&after));
    assert_eq!(stderr_of(&after), "", "the next command is silent");
    settle_service_work(repo.as_path());
    remove(&fixture);
}

/// What:
///  An unforced removal leaves the folder,
///  exits nonzero,
///  and names the forced command that goes on.
/// Why:
///  A folder whose registration is gone may hold somebody's files,
///  so only a person's `--force` removes it.
#[test]
fn an_unforced_removal_leaves_the_folder_and_names_how_to_go_on() {
    let (fixture, repo, slot) = interrupted_add_state("missing-registration-unforced");
    let operand: &str = slot.to_str().expect("a UTF-8 fixture path");
    let removed: Observed = run_wrapped(
        &fixture,
        repo.as_path(),
        &["worktree", "remove", "--", operand],
    );
    let said: String = stderr_of(&removed);
    assert_eq!(
        removed.code,
        Some(1),
        "the unforced removal refuses: {said}"
    );
    assert!(
        slot.join("folder/file.txt").is_file(),
        "the folder and its files stay: {said}"
    );
    let command: String = printed_removal_command(slot.as_path());
    assert!(
        said.contains(command.as_str()),
        "the refusal names the command that removes it, {command:?}: {said}"
    );
    remove(&fixture);
}

/// What:
///  A folder without a `.git` file stays refused by Git with status 128,
///  and nothing in it is removed.
/// Why:
///  only the pointer naming a missing registration of this repository makes the folder the interrupted add's shape.
#[test]
fn a_folder_without_a_git_file_is_refused_as_git_refuses_it() {
    let fixture: Fixture = fixture("missing-registration-no-pointer");
    let repo: PathBuf = repository(&fixture, OsStr::new("repo"));
    let slot: PathBuf = std::fs::canonicalize(fixture.root.as_path())
        .expect("canonical fixture root")
        .join("slot");
    std::fs::create_dir_all(slot.as_path()).expect("the folder");
    std::fs::write(slot.join("someone.txt"), b"somebody's file\n").expect("a file of the folder");
    let operand: &str = slot.to_str().expect("a UTF-8 fixture path");
    let removed: Observed = run_wrapped(
        &fixture,
        repo.as_path(),
        &["worktree", "remove", "--force", "--", operand],
    );
    let said: String = stderr_of(&removed);
    assert_eq!(removed.code, Some(128), "Git refuses the folder: {said}");
    assert!(
        said.contains("is not a working tree"),
        "Git's own refusal is the answer: {said}"
    );
    assert!(
        slot.join("someone.txt").is_file(),
        "nothing in the folder was removed: {said}"
    );
    remove(&fixture);
}

/// What:
///  A folder whose `.git` file names an entry of another repository stays refused by Git with status 128,
///  and nothing in it is removed.
/// Why:
///  the shape counts only when the pointer names THIS repository's missing entry.
#[test]
fn a_git_file_naming_another_repository_is_refused_as_git_refuses_it() {
    let fixture: Fixture = fixture("missing-registration-other-repository");
    let repo: PathBuf = repository(&fixture, OsStr::new("repo"));
    let other: PathBuf = repository(&fixture, OsStr::new("other"));
    let other_common: PathBuf =
        std::fs::canonicalize(other.join(".git")).expect("canonical other common");
    let slot: PathBuf = std::fs::canonicalize(fixture.root.as_path())
        .expect("canonical fixture root")
        .join("slot");
    std::fs::create_dir_all(slot.as_path()).expect("the folder");
    std::fs::write(slot.join("someone.txt"), b"somebody's file\n").expect("a file of the folder");
    let other_missing: PathBuf = other_common.join("worktrees/slot");
    assert!(
        !other_missing.exists(),
        "the other repository's entry is missing"
    );
    std::fs::write(
        slot.join(".git"),
        format!("gitdir: {}\n", other_missing.display()).as_bytes(),
    )
    .expect("the pointer naming the other repository");
    let operand: &str = slot.to_str().expect("a UTF-8 fixture path");
    let removed: Observed = run_wrapped(
        &fixture,
        repo.as_path(),
        &["worktree", "remove", "--force", "--", operand],
    );
    let said: String = stderr_of(&removed);
    assert_eq!(removed.code, Some(128), "Git refuses the folder: {said}");
    assert!(
        said.contains("is not a working tree"),
        "Git's own refusal is the answer: {said}"
    );
    assert!(
        slot.join("someone.txt").is_file(),
        "nothing in the folder was removed: {said}"
    );
    remove(&fixture);
}

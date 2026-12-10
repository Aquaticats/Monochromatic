//! What:
//! The copy an interrupted `git worktree add` owes,
//! stopped at its ceiling between its journal and its first entry,
//! and killed at each state-changing call the stop makes.
//! Why:
//! The stop removes the copy's journal and its stage,
//! and a stage costs as long as the tree it holds:
//! a kill anywhere inside that removal,
//! or a removal that fails,
//! must still leave a record that names the worktree.
//! A copy that installed nothing and left no record cannot be told from a whole one,
//! so every later command would say the worktree is fine,
//! and the recovery's own summary would call it a copy it recovered.
//! Every arm here therefore asks two things of the next command in that worktree:
//! it either holds the ignored entry its source ignores,
//! or some line names it as unfilled and no line calls a copy into it recovered.
//! The stop is reached through the control switch that answers the bound has passed at the check before the installation,
//! because the release reaches that check only when six minutes pass between the last entry it staged and the journal it wrote.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! for (const call of OWED_COPY_KILL_CALLS) for (const position of positions(count(call))) { const killed = runUnderStrace({ inject: `${call}:signal=SIGKILL:when=${position}` }); expect(nextCommandInTheWorktree(killed).namesIt).toBe(true); }
//! ```

use super::*;
use crate::support_running_a_command_and_reading_the_answer::{
    git,
    repository,
};
/// What:
/// The switch this flow arms,
/// and the step it names,
/// spelled again here from the release's own values so the control fails if either moves.
/// Why:
/// A control that read them through a private path could not be written at all,
/// and one that read them through a published one would publish a switch's names to every caller of the library.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BOUND_HAS_PASSED_VARIABLE = 'CLI_GIT_TEST_ONLY_COPY_CEILING_AT'; const BEFORE_THE_INSTALLATION = 'before-the-installation';
/// ```
const BOUND_HAS_PASSED_VARIABLE: &str = "CLI_GIT_TEST_ONLY_COPY_CEILING_AT";

/// What:
/// The step the switch names,
/// spelled again for the reason above.
/// Why:
/// The copy asks for exactly this word,
/// and a control that armed another would reach the wrong stop.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BEFORE_THE_INSTALLATION = 'before-the-installation';
/// ```
const BEFORE_THE_INSTALLATION: &str = "before-the-installation";

/// The calls the stop's window is killed at:
/// the record's own write and rename,
/// the journal's,
/// and every call the stage's removal makes.
/// Why each is listed:
/// a record is published by a write and a rename,
/// a stage is removed file by file and directory by directory,
/// and the journal goes by one `unlink`;
/// the other calls the wrapper makes are here because the same run makes them,
/// and a control that names a call its flow never makes fails rather than passing as coverage it has not.
const OWED_COPY_KILL_CALLS: &[&str] = &[
    "write",
    "pwrite64",
    "fsync",
    "rename",
    "unlink",
    "rmdir",
    "mkdir",
    "chmod",
    "ftruncate",
    "openat",
    "openat2",
    "clone3",
];

/// A repository with one ignored directory,
/// a worktree of it that holds nothing of that directory,
/// and the claim an add killed just after its checkout left for it.
/// The returned path is the worktree,
/// because the copy is made by a command that runs in it.
fn owed_copy_setup(fixture: &Fixture) -> PathBuf {
    let repo: PathBuf = repository(fixture, std::ffi::OsStr::new("repo"));
    std::fs::write(repo.join(".gitignore"), b"cache/\n").expect("gitignore");
    std::fs::create_dir(repo.join("cache")).expect("cache directory");
    std::fs::write(repo.join("cache/data"), b"payload").expect("cache data");
    git(fixture, repo.as_path(), &["add", "--", ".gitignore"]);
    git(
        fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=ignored state"],
    );
    git(
        fixture,
        repo.as_path(),
        &["worktree", "add", "--quiet", "-b", "topic", "../one"],
    );
    let destination: PathBuf =
        std::fs::canonicalize(fixture.root.join("one")).expect("canonical worktree");
    let source: PathBuf = std::fs::canonicalize(repo.as_path()).expect("canonical source");
    let owed: git_policy_cli::extra_working_folders_for_one_project::planning_a_worktree_add_and_what_git_made::worktree_add_binding_record::OwedCopy =
        git_policy_cli::extra_working_folders_for_one_project::planning_a_worktree_add_and_what_git_made::worktree_add_binding_record::OwedCopy {
            source,
            selection:
                git_policy_cli::extra_working_folders_for_one_project::planning_a_worktree_add_and_what_git_made::worktree_add_binding_record::OwedSelection::MainCheckout,
        };
    let claim =
        git_policy_cli::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_stage_claim::claim_stage_for_add_as_owing(
            repo.join(".git").as_path(),
            destination.as_path(),
            &super::super::support::dead_copy_owner(),
            Some(&owed),
        )
        .expect("the claim an interrupted add leaves");
    // The add's process died here, so neither record is released nor dropped cleanly.
    std::mem::forget(claim);
    return destination;
}

/// The owed copy stopped at its ceiling,
/// with the switch a control asks the check before the installation with.
fn owed_copy_flow() -> Flow {
    return Flow {
        name: "owed copy",
        setup: owed_copy_setup,
        arguments: &["status"],
        killed_at: OWED_COPY_KILL_CALLS,
        decided_by_the_file_system: &[],
        recovered: owed_copy_recovered,
        environment: &[(BOUND_HAS_PASSED_VARIABLE, BEFORE_THE_INSTALLATION)],
    };
}

/// Every call the owed copy's controls kill at is one its command makes.
#[test]
fn the_owed_copy_kill_list_names_only_calls_its_command_makes() {
    require_the_kill_list_is_made(&owed_copy_flow());
}

/// What the next command in a worktree says,
/// and whether that worktree holds the one ignored entry its source ignores.
fn the_worktree_after_the_kill(
    fixture: &Fixture,
    worktree: &Path,
) -> Result<(bool, String), String> {
    let observed: crate::support_observation::Observed =
        run_unsettled(fixture, worktree, &["status"]);
    if observed.code != Some(0) {
        return Err(format!(
            "the next command in the worktree must succeed, exit {:?}: {}",
            observed.code,
            String::from_utf8_lossy(observed.stderr.as_slice())
        ));
    }
    return Ok((
        worktree.join("cache/data").exists(),
        String::from_utf8_lossy(observed.stderr.as_slice()).into_owned(),
    ));
}

/// The words a command uses to name a worktree as one whose ignored state is missing,
/// copied from the sentence the release writes for it,
/// `monochromatic-git-policy-cli: <worktree> holds less than <source> ignores`
/// in `unfilled_notice` (`worktree_copy_unfilled_record_notices.rs`).
/// Why:
/// A control that read the whole sentence could not tell which of its two forms it met,
/// and this fragment is the one every form of that line holds whatever ended the copy.
const NAMES_THE_WORKTREE_UNFILLED: &str = "holds less than";

/// The words the recovery's own summary uses,
/// copied from the line `report_recovered` prints (`worktree_copy_recovery.rs`),
/// `monochromatic-git-policy-cli: recovered ignored-state copies for <count> worktree <noun>.`,
/// because a command that says it recovered a copy into a worktree which holds none of its ignored state
/// tells the person the opposite of what stands on disk.
const SAYS_IT_RECOVERED_A_COPY: &str = "recovered ignored-state copies";

/// A worktree whose copy the ceiling stopped,
/// killed at one call of the stop,
/// either holds its ignored entry after the next command in it or is named as unfilled,
/// and no command calls it a copy the recovery finished.
/// What the second command adds:
/// the first command may finish the copy,
/// so what the record says after it finished is what every later command says.
/// Why:
/// A kill between the record's write and the journal's removal leaves a record that says files are missing
/// beside a journal that still installs the whole stage.
/// The command that installs that stage ends the record only if the record is named after the journal it read,
/// so a control that stopped at "the worktree holds its entry" accepted a record that outlived the copy it describes.
fn owed_copy_recovered(
    fixture: &Fixture,
    worktree: &Path,
    killed: &Output,
) -> Result<(), String> {
    let (holds, told): (bool, String) = the_worktree_after_the_kill(fixture, worktree)?;
    let (holds_after, told_after): (bool, String) = the_worktree_after_the_kill(fixture, worktree)?;
    if holds != holds_after {
        return Err(format!(
            "the two commands after the kill disagree about whether the worktree holds its ignored entry ({holds} then {holds_after}): the first said {told:?} and the second said {told_after:?} (the killed run ended {:?})",
            killed.status
        ));
    }
    if holds {
        // What: the worktree holds its ignored entry, so nothing may name it as one that holds less.
        // Why: a line that says files are missing beside the very files it names is the state a person is misled by.
        for (which, said) in [("the first", &told), ("the second", &told_after)] {
            if said.contains(NAMES_THE_WORKTREE_UNFILLED) {
                return Err(format!(
                    "the worktree holds its ignored entry, and {which} command after the kill still named it as one whose files are missing: {said:?} (the killed run ended {:?})",
                    killed.status
                ));
            }
        }
        return Ok(());
    }
    for (which, said) in [("the first", &told), ("the second", &told_after)] {
        if said.contains(SAYS_IT_RECOVERED_A_COPY) {
            return Err(format!(
                "{which} command called a worktree that holds none of its ignored state a recovered copy: {said:?} (the killed run ended {:?})",
                killed.status
            ));
        }
        if !said.contains(NAMES_THE_WORKTREE_UNFILLED) {
            return Err(format!(
                "{which} command named no line for the worktree the copy left unfilled, so nothing says its files are missing: {said:?} (the killed run ended {:?})",
                killed.status
            ));
        }
    }
    return Ok(());
}

/// The owed copy stopped at its ceiling,
/// killed at each `write` the wrapper makes in it.
#[test]
fn an_owed_copy_stopped_at_its_ceiling_killed_at_each_write_still_names_its_worktree() {
    sweep_wrapper_kill(&owed_copy_flow(), "write");
}

/// The same,
/// killed at each `pwrite64`.
#[test]
fn an_owed_copy_stopped_at_its_ceiling_killed_at_each_pwrite64_still_names_its_worktree() {
    sweep_wrapper_kill(&owed_copy_flow(), "pwrite64");
}

/// The same,
/// killed at each `fsync`.
#[test]
fn an_owed_copy_stopped_at_its_ceiling_killed_at_each_fsync_still_names_its_worktree() {
    sweep_wrapper_kill(&owed_copy_flow(), "fsync");
}

/// The same,
/// killed at each `rename`,
/// which is how both the record and the journal are published.
#[test]
fn an_owed_copy_stopped_at_its_ceiling_killed_at_each_rename_still_names_its_worktree() {
    sweep_wrapper_kill(&owed_copy_flow(), "rename");
}

/// The same,
/// killed at each `unlink`,
/// which removes the staged files and then the journal.
#[test]
fn an_owed_copy_stopped_at_its_ceiling_killed_at_each_unlink_still_names_its_worktree() {
    sweep_wrapper_kill(&owed_copy_flow(), "unlink");
}

/// The same,
/// killed at each `rmdir`.
#[test]
fn an_owed_copy_stopped_at_its_ceiling_killed_at_each_rmdir_still_names_its_worktree() {
    sweep_wrapper_kill(&owed_copy_flow(), "rmdir");
}

/// The same,
/// killed at each `mkdir`.
#[test]
fn an_owed_copy_stopped_at_its_ceiling_killed_at_each_mkdir_still_names_its_worktree() {
    sweep_wrapper_kill(&owed_copy_flow(), "mkdir");
}

/// The same,
/// killed at each `chmod`,
/// which the stage's removal asks of every directory before it removes one.
#[test]
fn an_owed_copy_stopped_at_its_ceiling_killed_at_each_chmod_still_names_its_worktree() {
    sweep_wrapper_kill(&owed_copy_flow(), "chmod");
}

/// The same,
/// killed at each `ftruncate`.
#[test]
fn an_owed_copy_stopped_at_its_ceiling_killed_at_each_ftruncate_still_names_its_worktree() {
    sweep_wrapper_kill(&owed_copy_flow(), "ftruncate");
}

/// The same,
/// killed at each `openat`.
#[test]
fn an_owed_copy_stopped_at_its_ceiling_killed_at_each_openat_still_names_its_worktree() {
    sweep_wrapper_kill(&owed_copy_flow(), "openat");
}

/// The same,
/// killed at each `openat2`.
#[test]
fn an_owed_copy_stopped_at_its_ceiling_killed_at_each_openat2_still_names_its_worktree() {
    sweep_wrapper_kill(&owed_copy_flow(), "openat2");
}

/// The same,
/// killed at each `clone3`,
/// which starts the real Git a command in a worktree asks what is registered.
#[test]
fn an_owed_copy_stopped_at_its_ceiling_killed_at_each_clone3_still_names_its_worktree() {
    sweep_wrapper_kill(&owed_copy_flow(), "clone3");
}

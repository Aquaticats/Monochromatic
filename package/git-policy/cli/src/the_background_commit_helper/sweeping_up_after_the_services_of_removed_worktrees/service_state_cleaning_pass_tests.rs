//! Controls of the pass that removes what is left of worktrees that are gone,
//! and of the removal that takes only what was judged.
//! Every control makes a state folder of its own,
//! so none reads or changes the account's.

use super::*;
use crate::the_background_commit_helper::sweeping_up_after_the_services_of_removed_worktrees::service_state_cleaning_questions::{
    Expected,
    Owner,
    is_still_unused,
};
use crate::the_background_commit_helper::landing_commits::service_journal::{
    BatchClaim,
    claim_batch,
};
use crate::the_background_commit_helper::landing_commits::service_land::land_batch;
use crate::the_background_commit_helper::landing_commits::service_land_context::LandContext;
use crate::the_background_commit_helper::landing_commits::service_land_outcomes::Outcome;
use crate::waiting_your_turn_to_change_git_files::the_state_a_landing_carries_with_its_task::landing_state_carried_by_its_task::in_a_landing;
use crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits::LANDING_LOCK_CEILING;
use crate::waits_logs_names_and_checksums_used_everywhere::the_checked_message_values_and_the_commands_a_failure_gives::service_protocol_messages_and_name_checks::{
    ALLOWED_MODES,
    Change,
    CommitRequest,
};
use crate::waits_logs_names_and_checksums_used_everywhere::what_a_commondir_file_says_and_a_ref_name_as_git_printed_it::ref_name::RefName;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_repository_makers::repository;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::{
    git_text,
};
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::{
    git_context,
};
use crate::pushing_after_a_commit_and_pushing_by_hand::finding_which_worktree_each_commit_service_instance_belongs_to::service_unit_folders_and_the_worktree_of_an_instance::is_where_drives_are_mounted;
use crate::the_background_commit_helper::sweeping_up_after_the_services_of_removed_worktrees::service_journal_removal_of_what_was_judged::{
    listed_in,
    remove_what_was_listed,
};
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::push_retry_store_plan_record::StoredPlan;
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::retry_plans_on_disk::save;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_kinds_and_their_names::WorkKind;
use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::WorkItem;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_state_directories_and_claim_names::PLAN_DIRECTORY;
use crate::the_background_commit_helper::landing_commits::service_journal_records_read_from_the_journal::DONE_RETAINED;
use crate::the_programs_a_machine_start_runs_and_the_dataset_it_reads::naming_the_commit_service_of_each_worktree_from_its_git_folder::the_name_a_worktrees_service_instance_answers_to::instance_of;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::reaching_the_service_of_a_worktree::service_instance_fixture_test_support::{
    Machine,
    age_a_journal,
    machine,
    write_a_claim_watch_note,
};
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove;
use std::path::{
    Path,
    PathBuf,
};
use std::time::{
    Duration,
    SystemTime,
};

/// Limits that let every control run pass after pass without waiting.
fn every_time(folders_per_pass: usize) -> PassLimits {
    return PassLimits {
        folders_per_pass,
        between_passes: Duration::ZERO,
        between_rounds: Duration::ZERO,
        quiet_before_a_folder_without_proof_goes: Duration::from_secs(60),
    };
}

/// One pass over every folder of the machine.
fn a_pass(machine: &Machine) -> Pass {
    return cleaning_pass(
        &machine.folders(),
        None,
        &every_time(1000),
        SystemTime::now(),
    );
}

/// The folder of a worktree that was removed,
/// aged past every client,
/// with a claim watch note that maps it to its worktree.
fn folder_of_a_removed_worktree(
    machine: &Machine,
    name: &str,
) -> (String, PathBuf) {
    let git_dir: PathBuf = machine.linked(name, false);
    let instance: String = instance_of(git_dir.as_path());
    let journal: PathBuf = machine.aged_settled_journal_of(instance.as_str());
    write_a_claim_watch_note(journal.as_path(), git_dir.as_path());
    age_a_journal(journal.as_path());
    return (instance, journal);
}

#[test]
fn the_folder_of_a_removed_worktree_that_owes_nothing_goes() {
    let machine: Machine = machine("cleaning-gone");
    let (instance, journal) = folder_of_a_removed_worktree(&machine, "gone");
    std::fs::create_dir_all(journal.join("7.cleanup/shadow")).expect("a conclusion copy");
    std::fs::write(journal.join("7.cleanup/shadow/MERGE_HEAD"), b"0\n").expect("its state");
    std::fs::write(journal.join("rules-repository"), b"/nowhere\n").expect("remembered");
    age_a_journal(journal.as_path());
    let pass: Pass = a_pass(&machine);
    assert_eq!(pass.removed, vec![instance], "{pass:?}");
    assert!(!journal.exists(), "nothing is owed, so the folder goes");
    remove(machine.root.as_path());
}

#[test]
fn a_folder_that_still_owes_something_stays_and_says_why_once() {
    for owed in [
        "9.intent",
        "9.start",
        "busy/request.decision",
        "push-retries/another-file",
        "unknown-file",
    ] {
        let machine: Machine = machine("cleaning-owed");
        let (instance, journal) = folder_of_a_removed_worktree(&machine, "gone");
        let entry: PathBuf = journal.join(owed);
        std::fs::create_dir_all(entry.parent().expect("a parent")).expect("its folder");
        std::fs::write(entry.as_path(), b"owed").expect("the owed record");
        age_a_journal(journal.as_path());
        let first: Pass = a_pass(&machine);
        assert!(entry.exists(), "{owed} is owed, so it stays");
        assert_eq!(first.said.len(), 1, "{owed}: {first:?}");
        assert!(first.said[0].contains(instance.as_str()), "{first:?}");
        let second: Pass = a_pass(&machine);
        assert!(
            second.said.is_empty(),
            "{owed} was said already: {second:?}"
        );
        assert!(entry.exists());
        remove(machine.root.as_path());
    }
}

#[test]
fn the_folder_goes_once_what_it_owed_is_settled() {
    let machine: Machine = machine("cleaning-settled");
    let (instance, journal) = folder_of_a_removed_worktree(&machine, "gone");
    std::fs::write(journal.join("9.intent"), b"owed").expect("the owed record");
    let _kept: Pass = a_pass(&machine);
    std::fs::remove_file(journal.join("9.intent")).expect("the batch is settled");
    age_a_journal(journal.as_path());
    let pass: Pass = a_pass(&machine);
    assert_eq!(pass.removed, vec![instance], "{pass:?}");
    assert!(
        !journal.exists(),
        "the note of the reason goes with the folder"
    );
    remove(machine.root.as_path());
}

/// A push of `main` that waits for its fourth try in the repository at `repository`.
fn a_plan_of(repository: &Path) -> StoredPlan {
    let item: WorkItem = WorkItem {
        kind: WorkKind::Push,
        repository: repository.to_path_buf(),
        git_dir: repository.join(".git"),
        branch_ref: String::from("refs/heads/main"),
        oid: String::from("0123456789abcdef0123456789abcdef01234567"),
        parent: String::from("fedcba9876543210fedcba9876543210fedcba98"),
        created: String::from("2026-11-10T17:50:25.196Z"),
        tries: 3,
        transport: false,
    };
    return StoredPlan {
        git_dir: repository.join(".git"),
        item,
        attempt: 4,
    };
}

#[test]
fn a_push_of_a_repository_that_is_gone_is_ended_first_and_the_folder_goes() {
    let machine: Machine = machine("cleaning-plan-ended");
    let (instance, journal) = folder_of_a_removed_worktree(&machine, "gone");
    let deleted: PathBuf = machine.root.join("deleted-repository");
    std::fs::write(machine.root.join("another-entry"), b"").expect("an entry beside it");
    save(
        journal.join(PLAN_DIRECTORY).as_path(),
        &a_plan_of(deleted.as_path()),
    )
    .expect("the plan is kept");
    age_a_journal(journal.as_path());
    let first: Pass = a_pass(&machine);
    // A folder the first pass left, because the plan's removal had just changed it, goes with the second.
    if journal.exists() {
        age_a_journal(journal.as_path());
    }
    let second: Pass = a_pass(&machine);
    assert!(!journal.exists(), "{first:?} {second:?}");
    assert!(
        first.removed.contains(&instance) || second.removed.contains(&instance),
        "{first:?} {second:?}"
    );
    remove(machine.root.as_path());
}

#[test]
fn a_standing_worktree_keeps_its_folder_and_loses_only_records_nobody_can_ask_about() {
    let machine: Machine = machine("cleaning-standing");
    let git_dir: PathBuf = machine.linked("standing", true);
    let instance: String = instance_of(git_dir.as_path());
    let journal: PathBuf = machine.journal_of(instance.as_str());
    write_a_claim_watch_note(journal.as_path(), git_dir.as_path());
    for seq in 1..=DONE_RETAINED + 3 {
        std::fs::write(journal.join(format!("{seq}.done")), b"seq=1\n").expect("a finished batch");
    }
    age_a_journal(journal.as_path());
    let recent: PathBuf = journal.join("0.done");
    std::fs::write(recent.as_path(), b"seq=0\n").expect("a batch a client may still ask about");
    let pass: Pass = a_pass(&machine);
    assert!(pass.removed.is_empty(), "{pass:?}");
    assert!(recent.exists(), "a client may still read it");
    assert!(
        !journal.join("1.done").exists(),
        "old and beyond the newest kept"
    );
    assert!(!journal.join("2.done").exists());
    assert!(journal.join("5.done").exists(), "within the newest kept");
    remove(machine.root.as_path());
}

/// A day,
/// which is what the shipped limit asks of a folder that goes without proof.
const A_DAY: Duration = Duration::from_secs(24 * 60 * 60);

/// Limits of the shipped quiet day,
/// with no spacing of passes.
fn a_quiet_day() -> PassLimits {
    return PassLimits {
        quiet_before_a_folder_without_proof_goes: A_DAY,
        ..every_time(1000)
    };
}

/// Sets the time of every entry of a folder,
/// at every depth,
/// and of the folder,
/// to `age` ago.
fn written_this_long_ago(
    journal: &Path,
    age: Duration,
) {
    let when: SystemTime = SystemTime::now() - age;
    let mut paths: Vec<PathBuf> = listed_in(journal).expect("the folder");
    paths.push(journal.to_path_buf());
    for path in paths {
        std::fs::File::open(path.as_path())
            .expect("a fixture path")
            .set_modified(when)
            .expect("a fixture time");
    }
}

/// The folder of a repository on a drive that is not mounted:
/// the mount point is there and empty,
/// so nothing proves the Git directory deleted.
fn folder_of_a_repository_out_of_reach(
    machine: &Machine,
    git_dir_below_the_drive: &str,
) -> (PathBuf, PathBuf) {
    let drive: PathBuf = machine.root.join("drive");
    std::fs::create_dir_all(drive.as_path()).expect("the mount point");
    let git_dir: PathBuf = drive.join(git_dir_below_the_drive);
    let journal: PathBuf = machine.settled_journal_of(instance_of(git_dir.as_path()).as_str());
    write_a_claim_watch_note(journal.as_path(), git_dir.as_path());
    return (journal, git_dir);
}

#[test]
fn a_folder_missing_without_proof_goes_once_nothing_in_it_was_written_for_a_day() {
    for below in [".git", "repository/.git"] {
        let machine: Machine = machine("cleaning-unproven");
        let (journal, git_dir) = folder_of_a_repository_out_of_reach(&machine, below);
        written_this_long_ago(journal.as_path(), A_DAY - Duration::from_secs(60));
        let young: Pass =
            cleaning_pass(&machine.folders(), None, &a_quiet_day(), SystemTime::now());
        assert!(journal.join("1.done").exists(), "{below}: {young:?}");
        assert!(
            young.said.is_empty(),
            "a young folder is said nothing about: {young:?}"
        );
        // One entry deep inside written since keeps the whole folder.
        written_this_long_ago(journal.as_path(), A_DAY + Duration::from_secs(60));
        std::fs::File::open(journal.join("claim-watch/0123456789abcdef-0.watch"))
            .expect("the note")
            .set_modified(SystemTime::now())
            .expect("a fixture time");
        let written: Pass =
            cleaning_pass(&machine.folders(), None, &a_quiet_day(), SystemTime::now());
        assert!(journal.exists(), "{below}: {written:?}");
        written_this_long_ago(journal.as_path(), A_DAY + Duration::from_secs(60));
        let old: Pass = cleaning_pass(&machine.folders(), None, &a_quiet_day(), SystemTime::now());
        assert!(!journal.exists(), "{}: {old:?}", git_dir.display());
        assert!(old.said.is_empty(), "{old:?}");
        remove(machine.root.as_path());
    }
}

#[test]
fn a_folder_missing_without_proof_keeps_what_its_return_would_need_and_says_why_once() {
    for owed in [
        "7.cleanup/shadow/MERGE_HEAD",
        "9.intent",
        "9.start",
        "9.indexed",
        "9.scratch",
        "9.claim",
        "9.tmp",
        "busy/request.decision",
        "push-retries/a-plan",
        "unknown-file",
    ] {
        let machine: Machine = machine("cleaning-unproven-owed");
        let (journal, _git_dir) = folder_of_a_repository_out_of_reach(&machine, "repository/.git");
        let entry: PathBuf = journal.join(owed);
        std::fs::create_dir_all(entry.parent().expect("a parent")).expect("its folder");
        if owed == "push-retries/a-plan" {
            // A plan of a repository that is proven gone, which the folder of a proven one would end.
            std::fs::write(machine.root.join("another-entry"), b"").expect("an entry beside it");
            let deleted: PathBuf = machine.root.join("deleted-repository");
            save(
                journal.join(PLAN_DIRECTORY).as_path(),
                &a_plan_of(deleted.as_path()),
            )
            .expect("the plan");
        } else {
            std::fs::write(entry.as_path(), b"owed").expect("the owed record");
        }
        written_this_long_ago(journal.as_path(), A_DAY * 2);
        let first: Pass =
            cleaning_pass(&machine.folders(), None, &a_quiet_day(), SystemTime::now());
        assert!(
            journal.join("1.done").exists(),
            "{owed} keeps the folder: {first:?}"
        );
        assert_eq!(first.said.len(), 1, "{owed}: {first:?}");
        if owed == "push-retries/a-plan" {
            assert!(
                std::fs::read_dir(journal.join(PLAN_DIRECTORY))
                    .expect("the plans")
                    .next()
                    .is_some(),
                "the plan is not ended"
            );
        } else {
            assert!(entry.exists(), "{owed}");
        }
        written_this_long_ago(journal.as_path(), A_DAY * 2);
        let second: Pass =
            cleaning_pass(&machine.folders(), None, &a_quiet_day(), SystemTime::now());
        assert!(
            second.said.is_empty(),
            "{owed} was said already: {second:?}"
        );
        remove(machine.root.as_path());
    }
}

#[test]
fn just_before_the_removal_the_git_directory_is_asked_for_again_and_the_service_too() {
    let machine: Machine = machine("cleaning-asks-again");
    let git_dir: PathBuf = machine.root.join("drive/repository/.git");
    let instance: String = instance_of(git_dir.as_path());
    let owner: Owner<'_> = Owner {
        runtime_dir: machine.runtime.as_path(),
        instance: instance.as_str(),
        expected: Expected::Missing(git_dir.as_path()),
    };
    assert!(is_still_unused(&owner), "nothing came back");
    {
        let _listening = machine.listening_on(instance.as_str());
        assert!(!is_still_unused(&owner), "a service answers");
    }
    std::fs::create_dir_all(git_dir.as_path()).expect("the drive is back");
    let other: PathBuf = machine.root.join("drive/repository/.git");
    let returned: Owner<'_> = Owner {
        runtime_dir: machine.runtime.as_path(),
        instance: "0000000000000000000000000000000d",
        expected: Expected::Missing(other.as_path()),
    };
    assert!(
        !is_still_unused(&returned),
        "the Git directory is there again"
    );
    remove(machine.root.as_path());
}

#[test]
fn a_drive_that_comes_back_after_its_folder_went_takes_a_commit() {
    let machine: Machine = machine("cleaning-drive-back");
    let drive: PathBuf = machine.root.join("drive");
    let away: PathBuf = machine.root.join("unplugged");
    std::fs::create_dir_all(drive.as_path()).expect("the mount point");
    let repo: PathBuf =
        std::fs::canonicalize(repository(drive.as_path(), "repo")).expect("the repository");
    let instance: String = instance_of(repo.join(".git").as_path());
    let journal: PathBuf = machine.settled_journal_of(instance.as_str());
    write_a_claim_watch_note(journal.as_path(), repo.join(".git").as_path());
    written_this_long_ago(journal.as_path(), A_DAY * 2);
    // The drive goes, and its mount point stays, empty.
    std::fs::rename(drive.as_path(), away.as_path()).expect("the drive goes");
    std::fs::create_dir(drive.as_path()).expect("the empty mount point");
    let pass: Pass = cleaning_pass(&machine.folders(), None, &a_quiet_day(), SystemTime::now());
    assert!(!journal.exists(), "{pass:?}");
    std::fs::remove_dir(drive.as_path()).expect("the empty mount point");
    std::fs::rename(away.as_path(), drive.as_path()).expect("the drive comes back");

    let base: String = git_text(repo.as_path(), &["rev-parse", "HEAD"]);
    std::fs::write(repo.join("after.txt"), "after the drive came back").expect("a file");
    let blob: String = git_text(repo.as_path(), &["hash-object", "-w", "--", "after.txt"]);
    let request: CommitRequest = CommitRequest {
        id: String::from("after-the-drive"),
        repository: repo.clone(),
        common_dir: repo.join(".git"),
        git_dir: repo.join(".git"),
        reference: RefName::from_text("refs/heads/main"),
        base: base.clone(),
        changes: vec![Change {
            path: PathBuf::from("after.txt"),
            mode: ALLOWED_MODES[0],
            blob: Some(blob),
        }],
        message: String::from("after the drive came back\n"),
        author: None,
        committer: String::from("T <t@example.invalid> 1793535889 +0000"),
        amend: false,
        tree: None,
        commit: None,
        cleanup: None,
        index: repo.join(".git/index"),
        scratch: repo.join(".git/monochromatic-git-policy-cli-scratch/monochromatic-git-policy-cli-service-after-0"),
        shadow: None,
        captured: 0,
        holder: String::new(),
        programs: None,
        staging: None,
        named_paths: Vec::new(),
    };
    let context: LandContext = LandContext {
        git: git_context(),
        journal: journal.clone(),
        on_objects_written: None,
        lock_ceiling: LANDING_LOCK_CEILING,
    };
    // The number is claimed first, as the service's loop claims it, and then the batch of that number lands.
    let claim: BatchClaim =
        claim_batch(journal.as_path(), 1).expect("a claim in the folder that went");
    let outcomes = in_a_landing(|| {
        return land_batch(&context, claim.seq(), std::slice::from_ref(&request));
    })
    .expect("the commit lands");
    let head: String = git_text(repo.as_path(), &["rev-parse", "HEAD"]);
    assert_ne!(head, base, "{outcomes:?}");
    assert!(
        matches!(&outcomes[0], Outcome::Landed { commit } if *commit == head),
        "{outcomes:?}"
    );
    assert!(
        journal.join("1.done").exists(),
        "the folder is made again and keeps the batch"
    );
    remove(machine.root.as_path());
}

#[test]
fn the_folders_drives_are_mounted_in_prove_nothing_gone() {
    for parent in [
        "/",
        "/mnt",
        "/media",
        "/media/someone",
        "/run/media",
        "/run/media/someone",
        "/run",
    ] {
        assert!(is_where_drives_are_mounted(Path::new(parent)), "{parent}");
    }
    for other in ["/home/someone", "/media/someone/disk/work", "/mnt/disk"] {
        assert!(!is_where_drives_are_mounted(Path::new(other)), "{other}");
    }
}

#[test]
fn a_folder_whose_service_answers_is_left() {
    let machine: Machine = machine("cleaning-served");
    let (instance, journal) = folder_of_a_removed_worktree(&machine, "gone");
    let _listening = machine.listening_on(instance.as_str());
    let pass: Pass = a_pass(&machine);
    assert!(pass.removed.is_empty(), "{pass:?}");
    assert!(
        journal.join("1.done").exists(),
        "a service of it may still write"
    );
    remove(machine.root.as_path());
}

#[test]
fn the_folder_of_the_service_that_cleans_is_left() {
    let machine: Machine = machine("cleaning-own");
    let (instance, journal) = folder_of_a_removed_worktree(&machine, "gone");
    let pass: Pass = cleaning_pass(
        &machine.folders(),
        Some(instance.as_str()),
        &every_time(1000),
        SystemTime::now(),
    );
    assert!(pass.removed.is_empty(), "{pass:?}");
    assert!(journal.exists());
    remove(machine.root.as_path());
}

#[test]
fn each_pass_takes_a_bounded_number_and_the_next_goes_on_where_it_ended() {
    let machine: Machine = machine("cleaning-bounded");
    let mut journals: Vec<PathBuf> = Vec::new();
    for name in ["a", "b", "c", "d", "e"] {
        journals.push(folder_of_a_removed_worktree(&machine, name).1);
    }
    let limits: PassLimits = PassLimits {
        between_rounds: Duration::from_secs(3600),
        ..every_time(2)
    };
    let now: SystemTime = SystemTime::now();
    let mut removed: Vec<usize> = Vec::new();
    for _pass in 0..3 {
        removed.push(
            cleaning_pass(&machine.folders(), None, &limits, now)
                .removed
                .len(),
        );
    }
    assert_eq!(removed, vec![2, 2, 1]);
    let after_the_round: Pass = cleaning_pass(&machine.folders(), None, &limits, now);
    assert!(
        !after_the_round.was_due,
        "the round ended: {after_the_round:?}"
    );
    let next_round: Pass = cleaning_pass(
        &machine.folders(),
        None,
        &limits,
        now + Duration::from_secs(3601),
    );
    assert!(next_round.was_due, "{next_round:?}");
    remove(machine.root.as_path());
}

#[test]
fn no_pass_follows_another_before_the_interval() {
    let machine: Machine = machine("cleaning-interval");
    let _first = folder_of_a_removed_worktree(&machine, "a");
    let _second = folder_of_a_removed_worktree(&machine, "b");
    let limits: PassLimits = PassLimits {
        between_passes: Duration::from_secs(60),
        ..every_time(1)
    };
    let now: SystemTime = SystemTime::now();
    assert!(cleaning_pass(&machine.folders(), None, &limits, now).was_due);
    let soon: Pass = cleaning_pass(
        &machine.folders(),
        None,
        &limits,
        now + Duration::from_secs(59),
    );
    assert!(!soon.was_due, "{soon:?}");
    let later: Pass = cleaning_pass(
        &machine.folders(),
        None,
        &limits,
        now + Duration::from_secs(60),
    );
    assert!(later.was_due, "{later:?}");
    remove(machine.root.as_path());
}

#[test]
fn an_unmatched_folder_goes_only_when_it_is_old_and_holds_nothing() {
    let machine: Machine = machine("cleaning-unmatched");
    let empty: PathBuf = machine.journal_of("0000000000000000000000000000000a");
    std::fs::create_dir_all(empty.join("busy")).expect("an empty folder a service made");
    age_a_journal(empty.as_path());
    let fresh: PathBuf = machine.journal_of("0000000000000000000000000000000b");
    let holding: PathBuf = machine.journal_of("0000000000000000000000000000000c");
    std::fs::write(holding.join("1.intent"), b"owed").expect("a record");
    age_a_journal(holding.as_path());
    let first: Pass = a_pass(&machine);
    assert!(!empty.exists(), "{first:?}");
    assert!(fresh.exists(), "a service may have just made it");
    assert!(holding.join("1.intent").exists());
    assert_eq!(first.said.len(), 1, "{first:?}");
    assert!(a_pass(&machine).said.is_empty());
    remove(machine.root.as_path());
}

#[test]
fn what_a_service_writes_while_the_folder_goes_stays_and_so_does_the_folder() {
    let machine: Machine = machine("cleaning-arriving-write");
    let (_instance, journal) = folder_of_a_removed_worktree(&machine, "gone");
    let listed = listed_in(journal.as_path()).expect("the folder");
    std::fs::write(journal.join("99.intent"), b"new").expect("a service that arrived writes");
    let gone: bool = remove_what_was_listed(journal.as_path(), &listed, &(), |()| return true)
        .expect("a folder that gained a record is no failure");
    assert!(!gone);
    assert!(journal.join("99.intent").exists());
    remove(machine.root.as_path());
}

#[test]
fn a_folder_taken_as_its_worktree_returns_is_made_again() {
    let machine: Machine = machine("cleaning-returns");
    let (_instance, journal) = folder_of_a_removed_worktree(&machine, "gone");
    let listed = listed_in(journal.as_path()).expect("the folder");
    let asked: std::cell::Cell<u32> = std::cell::Cell::new(0);
    // Unused when the folder is taken, in use right after it.
    let gone: bool = remove_what_was_listed(journal.as_path(), &listed, &asked, |count| {
        count.set(count.get() + 1);
        return count.get() == 1;
    })
    .expect("the removal");
    assert!(!gone);
    assert!(
        journal.is_dir(),
        "the service that arrived finds its folder"
    );
    remove(machine.root.as_path());
}

#[test]
fn a_folder_another_pass_already_took_is_said_nothing_about() {
    let machine: Machine = machine("cleaning-taken-by-another");
    let git_dir: PathBuf = machine.linked("gone", false);
    let instance: String = instance_of(git_dir.as_path());
    let journal: PathBuf = machine.journal_of(instance.as_str());
    write_a_claim_watch_note(journal.as_path(), git_dir.as_path());
    let mut pass: Pass = Pass::default();
    say_once(
        journal.join("gone-already").as_path(),
        instance.as_str(),
        "it could not be listed",
        &mut pass,
    );
    assert!(pass.said.is_empty(), "{pass:?}");
    remove(machine.root.as_path());
}

/// What:
///  A cleaning place that cannot be written says the same failure once,
///  and says it again only when the failure changes.
/// Why:
///   A service's cleaning pass runs every minute,
///  so an unchanged failure wrote one line per service and minute in the journal.
#[test]
fn a_cleaning_place_that_cannot_be_written_is_said_once_and_again_when_the_failure_changes() {
    let root: PathBuf = monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture("cleaning-place-failure");
    let runtime: PathBuf = root.join("runtime");
    std::fs::create_dir_all(runtime.as_path()).expect("runtime directory");
    let state: PathBuf = root.join("state");
    let folders: UnitFolders<'_> = UnitFolders {
        runtime_dir: runtime.as_path(),
        state_dir: Some(state.as_path()),
    };
    let limits: PassLimits = every_time(1000);
    let same = crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_log_entry::capture::entries_of(|| {
        for _ in 0..3 {
            let _pass: Pass = cleaning_pass(&folders, None, &limits, SystemTime::now());
        }
    });
    assert_eq!(
        same.len(),
        1,
        "the same write failure is said once over three passes: {:?}",
        same.iter()
            .map(|entry| return entry.message.as_str())
            .collect::<Vec<_>>()
    );
    let wrapper_state: PathBuf = state.join(SERVICE_UNIT.current);
    std::fs::create_dir_all(wrapper_state.as_path()).expect("the wrapper state folder");
    std::fs::create_dir(wrapper_state.join(PLACE_FILE).as_path())
        .expect("a folder where the place file goes");
    let changed = crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_log_entry::capture::entries_of(|| {
        for _ in 0..3 {
            let _pass: Pass = cleaning_pass(&folders, None, &limits, SystemTime::now());
        }
    });
    assert_eq!(
        changed.len(),
        1,
        "the changed write failure is said once over three passes: {:?}",
        changed
            .iter()
            .map(|entry| return entry.message.as_str())
            .collect::<Vec<_>>()
    );
    assert_ne!(same[0].message, changed[0].message);
    remove(root.as_path());
}

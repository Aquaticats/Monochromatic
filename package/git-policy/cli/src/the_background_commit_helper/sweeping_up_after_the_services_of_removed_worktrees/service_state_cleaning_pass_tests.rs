//! Controls of the pass that removes what is left of worktrees that are gone,
//! and of the removal that takes only what was judged.
//! Every control makes a state folder of its own,
//! so none reads or changes the account's.

use super::*;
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
        unmapped_untouched_for: Duration::from_secs(60),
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

#[test]
fn a_push_of_a_repository_that_is_gone_is_ended_first_and_the_folder_goes() {
    let machine: Machine = machine("cleaning-plan-ended");
    let (instance, journal) = folder_of_a_removed_worktree(&machine, "gone");
    let deleted: PathBuf = machine.root.join("deleted-repository");
    std::fs::write(machine.root.join("another-entry"), b"").expect("an entry beside it");
    let item: WorkItem = WorkItem {
        kind: WorkKind::Push,
        repository: deleted.clone(),
        git_dir: deleted.join(".git"),
        branch_ref: String::from("refs/heads/main"),
        oid: String::from("0123456789abcdef0123456789abcdef01234567"),
        parent: String::from("fedcba9876543210fedcba9876543210fedcba98"),
        created: String::from("2026-11-10T17:50:25.196Z"),
        tries: 3,
        transport: false,
    };
    let plan: StoredPlan = StoredPlan {
        git_dir: deleted.join(".git"),
        item,
        attempt: 4,
    };
    save(journal.join(PLAN_DIRECTORY).as_path(), &plan).expect("the plan is kept");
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

#[test]
fn a_repository_on_a_drive_that_is_not_mounted_keeps_its_folder() {
    let machine: Machine = machine("cleaning-unmounted");
    // The mount point is there and empty, which is how it looks while its drive is not mounted.
    let drive: PathBuf = machine.root.join("drive");
    std::fs::create_dir_all(drive.as_path()).expect("the mount point");
    for git_dir in [drive.join(".git"), drive.join("repository/.git")] {
        let instance: String = instance_of(git_dir.as_path());
        let journal: PathBuf = machine.aged_settled_journal_of(instance.as_str());
        write_a_claim_watch_note(journal.as_path(), git_dir.as_path());
        age_a_journal(journal.as_path());
        let pass: Pass = a_pass(&machine);
        assert!(pass.removed.is_empty(), "{}: {pass:?}", git_dir.display());
        assert!(journal.join("1.done").exists(), "{}", git_dir.display());
        assert_eq!(pass.said.len(), 1, "the log says why it stays: {pass:?}");
        let again: Pass = a_pass(&machine);
        assert!(again.said.is_empty(), "and says it once: {again:?}");
    }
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

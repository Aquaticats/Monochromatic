//! Controls of what the records of a stage say about the process that made it.

use super::*;
use monochromatic_starting_and_watching_programs::which_programs_are_running_and_since_when::holder_identity_parts_and_the_readers_own_facts::{
    BOOT_SEPARATOR,
    current_boot_id,
};
use crate::waits_logs_names_and_checksums_used_everywhere::who_owns_a_transaction_folder::process_numbers_in_other_containers::current_pid_namespace;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove;
use crate::waits_logs_names_and_checksums_used_everywhere::the_failure_and_the_item_names_of_ignored_file_copies::the_copy_owner_of_a_process_that_was_killed::dead_copy_owner;
use crate::waits_logs_names_and_checksums_used_everywhere::the_failure_and_the_item_names_of_ignored_file_copies::worktree_copy_owner::current_copy_owner;
use crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_stage_claim::claim_stage_for_add_as;
use crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_stage_claim_held_by_a_command::StageClaim;
use crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_stage_maker_record::maker_record_beside_claim;
use std::path::{
    Path,
    PathBuf,
};
use std::time::{
    Duration,
    Instant,
};

/// A common directory and a destination parent beside it,
/// as an add into `worktrees/topic` would use.
fn scene(name: &str) -> (PathBuf, PathBuf, PathBuf) {
    let root: PathBuf = fixture(name);
    let common: PathBuf = root.join("common");
    let worktrees: PathBuf = root.join("worktrees");
    std::fs::create_dir_all(common.as_path()).expect("common");
    std::fs::create_dir_all(worktrees.as_path()).expect("worktrees");
    return (root, common, worktrees.join("topic"));
}

/// The claim of one add,
/// with the record of its maker as the release writes it.
fn claim_with_its_maker(name: &str) -> (PathBuf, PathBuf) {
    let (root, common, destination) = scene(name);
    let claim: StageClaim =
        claim_stage_for_add_as(common.as_path(), destination.as_path(), &dead_copy_owner())
            .expect("claim");
    let path: PathBuf = claim.path.clone();
    // The add's own work is done by nobody in this control, so the claim outlives the call.
    std::mem::forget(claim);
    return (root, path);
}

/// The three files a claim leaves when the control that made it did not release it.
fn tidy(claim: &Path) {
    std::fs::remove_file(claim).expect("claim removed");
    std::fs::remove_file(claim.with_extension("add")).expect("record removed");
    std::fs::remove_file(maker_record_beside_claim(claim)).expect("maker removed");
}

/// The identity the record beside a claim holds.
fn identity_of(claim: &Path) -> String {
    let text: String = std::fs::read_to_string(maker_record_beside_claim(claim)).expect("record");
    return text
        .lines()
        .find_map(|line| return line.strip_prefix("identity="))
        .expect("the identity line")
        .to_string();
}

/// The record beside a claim,
/// written again with one part of its identity replaced.
fn record_the_identity(
    claim: &Path,
    identity: &str,
) {
    let text: String = std::fs::read_to_string(maker_record_beside_claim(claim)).expect("record");
    let written: String = text
        .lines()
        .map(|line| {
            return match line.strip_prefix("identity=") {
                Some(_) => format!("identity={identity}"),
                None => line.to_string(),
            };
        })
        .collect::<Vec<String>>()
        .join("\n");
    std::fs::write(
        maker_record_beside_claim(claim),
        format!("{written}\n").as_bytes(),
    )
    .expect("written again");
}

/// The identity of the process this control runs in,
/// which the release writes for a live owner,
/// with the boot or the namespace replaced.
fn identity_with(
    boot: &str,
    scope: &str,
) -> String {
    let birth: String = monochromatic_starting_and_watching_programs::which_programs_are_running_and_since_when::telling_one_process_from_a_reused_number::current_birth_identity().expect("birth");
    return format!("{birth}{BOOT_SEPARATOR}{boot}{BOOT_SEPARATOR}{scope}");
}

/// A maker this release recorded and that still runs is running.
#[test]
fn the_process_a_record_names_and_that_runs_is_running() {
    let (root, common, destination) = scene("maker-standing-runs");
    let owner: crate::waits_logs_names_and_checksums_used_everywhere::the_failure_and_the_item_names_of_ignored_file_copies::worktree_copy_owner::CopyOwner =
        current_copy_owner().expect("owner");
    let claim: StageClaim =
        claim_stage_for_add_as(common.as_path(), destination.as_path(), &owner).expect("claim");
    let standing: MakerStanding = maker_standing(claim.path.as_path()).expect("judged");
    assert_eq!(
        standing,
        MakerStanding::Running {
            pid: owner.pid
        }
    );
    claim.release().expect("released");
    remove(root.as_path());
}

/// A maker whose process was killed and reaped is gone.
#[test]
fn the_process_a_record_names_and_that_was_killed_is_gone() {
    let (root, claim) = claim_with_its_maker("maker-standing-gone");
    let standing: MakerStanding = maker_standing(claim.as_path()).expect("judged");
    match standing {
        MakerStanding::Gone {
            pid,
            why,
            ..
        } => {
            assert!(pid > 0, "the record names a process");
            assert!(
                why.contains("no process of this boot carries its number"),
                "{why}"
            );
        }
        other => panic!("a killed process is gone: {other:?}"),
    }
    std::fs::remove_file(claim.as_path()).expect("claim removed");
    std::fs::remove_file(claim.with_extension("add")).expect("record removed");
    std::fs::remove_file(maker_record_beside_claim(claim.as_path())).expect("maker removed");
    remove(root.as_path());
}

/// What:
///  The identity this host writes for a process,
///  with its start tick replaced by one the kernel did not print for it.
/// Why:
///   A record whose number a live process carries and whose start that process does not is the state a reused number
///  leaves,
///  and the words a person reads must say which of the two facts a removal rests on (the alpha.56 read's L5).
///  The tick is derived from this process's own so the control states no number of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const identity = aStartTickThisProcessDoesNotHave(); // 'linux:<its own tick + 1>'
/// ```
fn a_start_tick_this_process_does_not_have() -> String {
    let birth: String = monochromatic_starting_and_watching_programs::which_programs_are_running_and_since_when::telling_one_process_from_a_reused_number::current_birth_identity().expect("birth");
    let tick: &str = birth
        .strip_prefix(monochromatic_starting_and_watching_programs::which_programs_are_running_and_since_when::telling_one_process_from_a_reused_number::LINUX_IDENTITY_PREFIX)
        .expect("a Linux starting tick");
    let next: u64 = tick.parse::<u64>().expect("a number") + 1;
    return format!(
        "{}{next}",
        monochromatic_starting_and_watching_programs::which_programs_are_running_and_since_when::telling_one_process_from_a_reused_number::LINUX_IDENTITY_PREFIX
    );
}

/// A maker whose number another live process carries is gone,
/// and the words say the number is carried rather than that nothing carries it.
///
/// What holds it:
///  the rule answers `Gone` for a number another process carries with another start,
///  and the sentence says which of its two shapes the proof is.
#[test]
fn a_maker_whose_number_another_process_carries_is_gone_and_the_words_say_that() {
    let (root, common, destination) = scene("maker-standing-number-reused");
    // The number is this control's own, which a live process carries, and the start is one the kernel did not print for
    // it, which is the record a number the kernel handed out again leaves.
    let owner: CopyOwner = CopyOwner {
        pid: i64::from(std::process::id()),
        birth_identity: a_start_tick_this_process_does_not_have(),
        pid_namespace: current_pid_namespace(),
    };
    let claim: StageClaim =
        claim_stage_for_add_as(common.as_path(), destination.as_path(), &owner).expect("claim");
    let standing: MakerStanding = maker_standing(claim.path.as_path()).expect("judged");
    claim.release().expect("released");
    match standing {
        MakerStanding::Gone {
            pid,
            why,
            ..
        } => {
            assert_eq!(pid, owner.pid, "the record names this process's number");
            assert!(
                why.contains("another process of this boot carries its number"),
                "the words say a live process carries the number: {why}"
            );
            assert!(
                !why.contains("no process of this boot carries its number"),
                "no line says nothing carries a number a live process carries: {why}"
            );
        }
        other => panic!("a maker whose number another process carries is gone: {other:?}"),
    }
    remove(root.as_path());
}

/// A record of another boot on this machine names a process no boot runs any more,
/// and the machine part is what makes that a proof rather than a guess about another machine.
#[test]
fn a_record_of_another_boot_of_this_machine_is_gone() {
    monochromatic_starting_and_watching_programs::which_programs_are_running_and_since_when::holder_identity_parts_machine_id_test_support::inject(
        THIS_MACHINE,
    );
    let (root, common, destination) = scene("maker-standing-other-boot");
    let owner: crate::waits_logs_names_and_checksums_used_everywhere::the_failure_and_the_item_names_of_ignored_file_copies::worktree_copy_owner::CopyOwner =
        current_copy_owner().expect("owner");
    let claim: StageClaim =
        claim_stage_for_add_as(common.as_path(), destination.as_path(), &owner).expect("claim");
    // A boot identifier is 32 lowercase hexadecimal digits with no dashes, as the kernel prints it without them; this one
    // is no boot of this machine, which is the state a record of an earlier boot is in.
    let identity: String = format!(
        "{}{BOOT_SEPARATOR}{THIS_MACHINE}",
        identity_with(ANOTHER_BOOT, this_scope().as_str())
    );
    record_the_identity(claim.path.as_path(), identity.as_str());
    let standing: MakerStanding = maker_standing(claim.path.as_path()).expect("judged");
    match standing {
        MakerStanding::Gone {
            why,
            ..
        } => assert!(why.contains("has ended"), "{why}"),
        other => panic!("another boot's process is gone: {other:?}"),
    }
    claim.release().expect("released");
    remove(root.as_path());
}

/// A record of another boot that names no machine is kept,
/// because nothing says whether that boot is this machine's.
#[test]
fn a_record_of_another_boot_that_names_no_machine_is_not_judged() {
    monochromatic_starting_and_watching_programs::which_programs_are_running_and_since_when::holder_identity_parts_machine_id_test_support::inject(
        THIS_MACHINE,
    );
    let (root, claim) = claim_whose_record_names(
        "maker-standing-other-boot-no-machine",
        identity_with(ANOTHER_BOOT, this_scope().as_str()).as_str(),
    );
    let standing: MakerStanding =
        maker_standing_in(claim.as_path(), &this_readers_view()).expect("judged");
    match standing {
        MakerStanding::Unjudged {
            reason,
            ..
        } => assert!(
            reason.contains("another boot and no machine"),
            "the reason names the boot it cannot place: {reason}"
        ),
        other => panic!("a boot nobody can place is not judged: {other:?}"),
    }
    tidy(claim.as_path());
    remove(root.as_path());
}

/// A record of another PID namespace cannot be compared with this one,
/// and a process number there means nothing here.
#[test]
fn a_record_of_another_namespace_is_not_judged() {
    let (root, common, destination) = scene("maker-standing-other-namespace");
    let owner: crate::waits_logs_names_and_checksums_used_everywhere::the_failure_and_the_item_names_of_ignored_file_copies::worktree_copy_owner::CopyOwner =
        current_copy_owner().expect("owner");
    let claim: StageClaim =
        claim_stage_for_add_as(common.as_path(), destination.as_path(), &owner).expect("claim");
    let boot: String = String::from(current_boot_id());
    record_the_identity(
        claim.path.as_path(),
        identity_with(boot.as_str(), "4026533999").as_str(),
    );
    let standing: MakerStanding = maker_standing(claim.path.as_path()).expect("judged");
    match standing {
        MakerStanding::Unjudged {
            reason,
            ..
        } => assert!(
            reason.contains("PID namespace 4026533999") && reason.contains("means nothing here"),
            "{reason}"
        ),
        other => panic!("another namespace is not judged: {other:?}"),
    }
    claim.release().expect("released");
    remove(root.as_path());
}

/// A record a kill cut short names no process this release reads,
/// and nothing proves its maker gone.
#[test]
fn a_record_cut_short_by_a_kill_is_not_judged() {
    let (root, claim) = claim_with_its_maker("maker-standing-cut-short");
    let identity: String = identity_of(claim.as_path());
    std::fs::write(
        maker_record_beside_claim(claim.as_path()),
        format!("pid=1\nidentity={identity}\n").as_bytes(),
    )
    .expect("a record whose container line a kill cut off");
    let standing: MakerStanding = maker_standing(claim.as_path()).expect("judged");
    match standing {
        MakerStanding::Unjudged {
            reason,
            ..
        } => assert!(
            reason.contains("does not read as this release writes it"),
            "{reason}"
        ),
        other => panic!("a cut-off record is not judged: {other:?}"),
    }
    tidy(claim.as_path());
    remove(root.as_path());
}

/// A record another release wrote names the process,
/// its start and its PID namespace,
/// and its number and start decide,
/// which is the state the fourteen stages of 2026-11-26 and 2026-11-27 are in.
#[test]
fn a_record_another_release_wrote_is_decided_by_the_number_and_the_start() {
    let (root, claim) = claim_with_its_maker("maker-standing-earlier-release");
    std::fs::remove_file(maker_record_beside_claim(claim.as_path()))
        .expect("a release that wrote no such record");
    let standing: MakerStanding = maker_standing(claim.as_path()).expect("judged");
    assert!(
        matches!(standing, MakerStanding::Gone { .. }),
        "a token whose process is gone is a gone maker: {standing:?}"
    );
    std::fs::remove_file(claim.as_path()).expect("claim removed");
    std::fs::remove_file(claim.with_extension("add")).expect("record removed");
    remove(root.as_path());
}

/// A claim an earlier release wrote names a process of this boot with no boot part,
/// so its number and its start decide,
/// and a process that runs is a maker that keeps the stage even though the number could have been a dead add's.
#[test]
fn an_earlier_releases_claim_naming_a_live_process_is_running() {
    let (root, common, destination) = scene("maker-standing-earlier-release-live");
    let owner: crate::waits_logs_names_and_checksums_used_everywhere::the_failure_and_the_item_names_of_ignored_file_copies::worktree_copy_owner::CopyOwner =
        current_copy_owner().expect("owner");
    let claim: StageClaim =
        claim_stage_for_add_as(common.as_path(), destination.as_path(), &owner).expect("claim");
    // An earlier release wrote no record beside the claim, so the claim's own token is all a reader has.
    std::fs::remove_file(maker_record_beside_claim(claim.path.as_path()))
        .expect("a release that wrote no such record");
    let standing: MakerStanding = maker_standing(claim.path.as_path()).expect("judged");
    assert_eq!(
        standing,
        MakerStanding::Running {
            pid: owner.pid
        },
        "a number and a start this boot still carries are a process that runs"
    );
    claim.release().expect("released");
    remove(root.as_path());
}

/// A claim that names no process at all decides nothing,
/// and the folder it names stays for the person.
#[test]
fn a_claim_that_names_no_process_is_not_judged() {
    let (root, claim) = claim_with_its_maker("maker-standing-no-owner");
    let container: PathBuf = std::fs::read_to_string(claim.as_path())
        .expect("claim text")
        .lines()
        .next()
        .map(PathBuf::from)
        .expect("the container line");
    crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_stage_claim::rewrite_claim(
        claim.as_path(),
        container.as_path(),
    )
    .expect("written again");
    std::fs::remove_file(maker_record_beside_claim(claim.as_path()))
        .expect("a release that wrote no such record");
    let standing: MakerStanding = maker_standing(claim.as_path()).expect("judged");
    match standing {
        MakerStanding::Unjudged {
            pid,
            reason,
        } => {
            assert_eq!(pid, None);
            assert!(
                reason.contains("names no process this release reads"),
                "{reason}"
            );
        }
        other => panic!("a claim naming no process is not judged: {other:?}"),
    }
    std::fs::remove_file(claim.as_path()).expect("claim removed");
    std::fs::remove_file(claim.with_extension("add")).expect("record removed");
    remove(root.as_path());
}

/// A record that names a folder other than the one its claim names proves nothing about this one.
#[test]
fn a_record_of_another_folder_is_not_judged() {
    let (root, claim) = claim_with_its_maker("maker-standing-another-folder");
    let elsewhere: String = crate::waits_logs_names_and_checksums_used_everywhere::the_fields_of_a_record_with_a_path_as_hexadecimal_bytes::path_bytes_in_records::hex_of_path(Path::new(
        "/somewhere/.cli-git-worktree-copy-01234567-89ab-cdef-0123-456789abcdef",
    ));
    let text: String =
        std::fs::read_to_string(maker_record_beside_claim(claim.as_path())).expect("record");
    let replacement: String = text
        .lines()
        .map(|line| {
            return match line.strip_prefix("stage=") {
                Some(_) => format!("stage={elsewhere}"),
                None => line.to_string(),
            };
        })
        .collect::<Vec<String>>()
        .join("\n");
    std::fs::write(
        maker_record_beside_claim(claim.as_path()),
        format!("{replacement}\n").as_bytes(),
    )
    .expect("written again");
    let standing: MakerStanding = maker_standing(claim.as_path()).expect("judged");
    match standing {
        MakerStanding::Unjudged {
            reason,
            ..
        } => assert!(reason.contains("names another folder"), "{reason}"),
        other => panic!("a record of another folder is not judged: {other:?}"),
    }
    tidy(claim.as_path());
    remove(root.as_path());
}

/// The record this release writes holds the identity,
/// and it stands beside the claim rather than inside it.
#[test]
fn the_record_of_its_maker_names_the_process_its_start_its_boot_its_namespace_and_its_machine() {
    let (root, common, destination) = scene("maker-standing-record-shape");
    let claim: StageClaim = claim_stage_for_add_as(
        common.as_path(),
        destination.as_path(),
        &current_copy_owner().expect("owner"),
    )
    .expect("claim");
    let identity: String = identity_of(claim.path.as_path());
    let parts: Vec<&str> = identity.split(BOOT_SEPARATOR).collect();
    assert!(
        monochromatic_starting_and_watching_programs::which_programs_are_running_and_since_when::telling_one_process_from_a_reused_number::is_birth_identity(parts[0]),
        "the first part is the start: {identity}"
    );
    // A host that cannot name its machine writes the start, the boot and the namespace and no more, so the machine is asked
    // only of a host this build can read one from. The gate's container is such a host: this control failed there on
    // 2026-11-29 while it asked for four parts whatever the host named.
    let machine: Option<&str> =
        monochromatic_starting_and_watching_programs::which_programs_are_running_and_since_when::holder_identity_parts_and_the_readers_own_facts::non_empty(
            monochromatic_starting_and_watching_programs::which_programs_are_running_and_since_when::holder_identity_parts_and_the_readers_own_facts::current_machine_id(),
        );
    let scope: String = this_scope();
    let after_the_start: Vec<&str> = [Some(current_boot_id()), Some(scope.as_str()), machine]
        .into_iter()
        .flatten()
        .collect();
    assert_eq!(
        parts.get(1..),
        Some(after_the_start.as_slice()),
        "after its start the identity holds the boot, the number inside the PID namespace the claim names, and the machine \
         when this host names one: {identity}"
    );
    assert!(
        !std::fs::read_to_string(claim.path.as_path())
            .expect("claim text")
            .contains("identity="),
        "the claim's own lines stay the ones the installed release reads"
    );
    let claim_path: PathBuf = claim.path.clone();
    claim.release().expect("released");
    assert!(
        !maker_record_beside_claim(claim_path.as_path()).exists(),
        "the record goes with the claim it names"
    );
    remove(root.as_path());
}

/// A read of the record answers at once for a folder that is not there,
/// which is what every sweep of a finished stage asks.
#[test]
fn reading_a_record_that_is_gone_costs_no_wait() {
    let (root, claim) = claim_with_its_maker("maker-standing-absent");
    let absent: PathBuf = claim.with_file_name("absent-record");
    let started: Instant = Instant::now();
    let record: MakerRecord = maker_record_beside(absent.as_path());
    assert_eq!(record, MakerRecord::Absent);
    assert!(
        started.elapsed() < Duration::from_secs(1),
        "an absent record is answered at once"
    );
    remove(root.as_path());
}

/// The one machine ID a control states as another machine's,
/// which is 32 lowercase hexadecimal digits and not all zero.
const ANOTHER_MACHINE: &str = "fedcba9876543210fedcba9876543210";

/// The machine ID a control gives its own thread,
/// so that no control here depends on the host having one.
const THIS_MACHINE: &str = "0123456789abcdef0123456789abcdef";

/// A boot ID of the shape the kernel writes,
/// which is no boot of this host.
const ANOTHER_BOOT: &str = "1a2b3c4d5e6f708192a3b4c5d6e7f801";

/// The namespace of this process in the spelling an identity carries it,
/// which is the number inside the link's `pid:[...]`.
fn this_scope() -> String {
    return monochromatic_starting_and_watching_programs::which_programs_are_running_and_since_when::holder_identity_parts_and_the_readers_own_facts::scope_of_link(
        current_pid_namespace().expect("a namespace").as_str(),
    )
    .expect("the link names a number");
}

/// What this process can say about its own numbering,
/// which each control here starts from and one part of it changes.
fn this_readers_view() -> ReaderView<'static> {
    return current_reader_view();
}

/// A maker this release recorded,
/// whose record is then written again with `identity` in place of its own:
/// the shape of a record of another machine,
/// another boot or another kind of text.
fn claim_whose_record_names(
    name: &str,
    identity: &str,
) -> (PathBuf, PathBuf) {
    let (root, common, destination) = scene(name);
    let owner: crate::waits_logs_names_and_checksums_used_everywhere::the_failure_and_the_item_names_of_ignored_file_copies::worktree_copy_owner::CopyOwner =
        current_copy_owner().expect("owner");
    let claim: StageClaim =
        claim_stage_for_add_as(common.as_path(), destination.as_path(), &owner).expect("claim");
    record_the_identity(claim.path.as_path(), identity);
    let path: PathBuf = claim.path.clone();
    // The stage stands under a claim a control keeps, so the record beside it is the control's to judge.
    std::mem::forget(claim);
    return (root, path);
}

/// A record of another machine is never judged here,
/// because no boot of this host says anything about a process there.
#[test]
fn a_record_of_another_machine_is_not_judged() {
    monochromatic_starting_and_watching_programs::which_programs_are_running_and_since_when::holder_identity_parts_machine_id_test_support::inject(
        THIS_MACHINE,
    );
    let identity: String = format!(
        "{}{BOOT_SEPARATOR}{ANOTHER_MACHINE}",
        identity_with(this_boot_for_a_control().as_str(), this_scope().as_str())
    );
    let (root, claim) = claim_whose_record_names("maker-standing-other-machine", identity.as_str());
    let standing: MakerStanding =
        maker_standing_in(claim.as_path(), &this_readers_view()).expect("judged");
    match standing {
        MakerStanding::Unjudged {
            reason,
            ..
        } => assert!(
            reason.contains("it names another machine"),
            "the reason names the machine: {reason}"
        ),
        other => panic!("another machine's process is not judged: {other:?}"),
    }
    tidy(claim.as_path());
    remove(root.as_path());
}

/// This host's boot identifier,
/// which is what a record of this boot carries.
fn this_boot_for_a_control() -> String {
    return String::from(
        monochromatic_starting_and_watching_programs::which_programs_are_running_and_since_when::holder_identity_parts_and_the_readers_own_facts::current_boot_id(),
    );
}

/// A boot part that is not the kind of text a boot ID is cannot be compared with this boot,
/// so the stage is kept rather than held to name an ended boot.
#[test]
fn a_record_whose_boot_is_not_the_kind_of_text_a_boot_is_not_judged() {
    let identity: String = identity_with(
        "5b86b6ae-d7c9-4d0f-8a1b-2c3d4e5f6071",
        this_scope().as_str(),
    );
    let (root, claim) = claim_whose_record_names("maker-standing-boot-shape", identity.as_str());
    let standing: MakerStanding =
        maker_standing_in(claim.as_path(), &this_readers_view()).expect("judged");
    match standing {
        MakerStanding::Unjudged {
            reason,
            ..
        } => assert!(
            reason.contains("not the kind of text a boot identifier is"),
            "the reason names the boot's shape: {reason}"
        ),
        other => panic!("a boot of another shape is not judged: {other:?}"),
    }
    tidy(claim.as_path());
    remove(root.as_path());
}

/// A namespace part that is not the kind of text a namespace is cannot be compared with this one.
#[test]
fn a_record_whose_namespace_is_not_the_kind_of_text_a_namespace_is_not_judged() {
    let identity: String = identity_with(this_boot_for_a_control().as_str(), "pid:[999999]");
    let (root, claim) = claim_whose_record_names("maker-standing-scope-shape", identity.as_str());
    let standing: MakerStanding =
        maker_standing_in(claim.as_path(), &this_readers_view()).expect("judged");
    match standing {
        MakerStanding::Unjudged {
            reason,
            ..
        } => assert!(
            reason.contains("not the kind of text a namespace is"),
            "the reason names the namespace's shape: {reason}"
        ),
        other => panic!("a namespace of another shape is not judged: {other:?}"),
    }
    tidy(claim.as_path());
    remove(root.as_path());
}

/// A claim whose own token names no PID namespace is not read as this command's namespace,
/// because a process number without a namespace names no process table at all.
///
/// The shape is a release that could read its own process number and not its namespace,
/// and every release since 2026-11-03 writes the third field of a token even when it is empty.
#[test]
fn a_claim_that_names_no_namespace_is_not_judged() {
    let (root, common, destination) = scene("maker-standing-no-scope");
    let dead: crate::waits_logs_names_and_checksums_used_everywhere::the_failure_and_the_item_names_of_ignored_file_copies::worktree_copy_owner::CopyOwner = dead_copy_owner();
    let owner: crate::waits_logs_names_and_checksums_used_everywhere::the_failure_and_the_item_names_of_ignored_file_copies::worktree_copy_owner::CopyOwner =
        crate::waits_logs_names_and_checksums_used_everywhere::the_failure_and_the_item_names_of_ignored_file_copies::worktree_copy_owner::CopyOwner {
            pid: dead.pid,
            birth_identity: dead.birth_identity,
            pid_namespace: None,
        };
    let claim: StageClaim =
        claim_stage_for_add_as(common.as_path(), destination.as_path(), &owner).expect("claim");
    // A writer that cannot name its namespace writes no record, so the claim's own token is all there is.
    assert!(
        !maker_record_beside_claim(claim.path.as_path()).exists(),
        "no record names a process whose namespace could not be read"
    );
    let standing: MakerStanding = maker_standing(claim.path.as_path()).expect("judged");
    match standing {
        MakerStanding::Unjudged {
            reason,
            ..
        } => assert!(
            reason.contains("names a PID namespace"),
            "the reason names the missing namespace: {reason}"
        ),
        other => panic!("a claim naming no namespace is not judged: {other:?}"),
    }
    std::fs::remove_file(claim.path.as_path()).expect("claim removed");
    std::fs::remove_file(claim.path.with_extension("add")).expect("record removed");
    remove(root.as_path());
}

/// A `/proc` that does not number this command as the operating system does numbers the maker just as badly,
/// so nothing is proved about the maker here.
#[test]
fn a_reader_whose_proc_does_not_agree_with_it_is_not_judged() {
    let owner: crate::waits_logs_names_and_checksums_used_everywhere::the_failure_and_the_item_names_of_ignored_file_copies::worktree_copy_owner::CopyOwner =
        current_copy_owner().expect("owner");
    let (root, common, destination) = scene("maker-standing-procfs-disagrees");
    let claim: StageClaim =
        claim_stage_for_add_as(common.as_path(), destination.as_path(), &owner).expect("claim");
    let view: ReaderView<'static> = ReaderView {
        procfs_agrees: false,
        ..this_readers_view()
    };
    let standing: MakerStanding = maker_standing_in(claim.path.as_path(), &view).expect("judged");
    match standing {
        MakerStanding::Unjudged {
            reason,
            ..
        } => assert!(
            reason.contains("does not number it as the operating system does"),
            "the reason names this command's own /proc: {reason}"
        ),
        other => panic!("a reader whose /proc disagrees is not judged: {other:?}"),
    }
    claim.release().expect("released");
    remove(root.as_path());
}

/// A boot this command cannot read is no proof of another boot,
/// so the stage is kept rather than removed as an ended boot's.
#[test]
fn a_boot_this_command_cannot_read_is_not_judged() {
    // A boot of the shape the kernel writes, which is no boot of this host: the record is a real record of a machine whose
    // boot this command cannot compare with its own.
    let identity: String = identity_with("1a2b3c4d5e6f708192a3b4c5d6e7f801", this_scope().as_str());
    let (root, claim) = claim_whose_record_names("maker-standing-boot-unread", identity.as_str());
    let view: ReaderView<'static> = ReaderView {
        boot: "",
        ..this_readers_view()
    };
    let standing: MakerStanding = maker_standing_in(claim.as_path(), &view).expect("judged");
    match standing {
        MakerStanding::Unjudged {
            reason,
            ..
        } => assert!(
            reason.contains("a boot this command cannot read"),
            "the reason names the boot it cannot read: {reason}"
        ),
        other => panic!("a boot this command cannot read is not judged: {other:?}"),
    }
    tidy(claim.as_path());
    remove(root.as_path());
}

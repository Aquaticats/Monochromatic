//! Controls for the machine ID in a marker:
//! a lock or claim whose maker is on another machine is never read as gone,
//! and a
//!  reboot of the same machine still ends every process in it.

use super::claim_tests::{
    claim_at,
    gone_marker,
    index_in,
    names_in,
};
use super::*;
use crate::waits_logs_names_and_checksums_used_everywhere::the_proof_that_says_which_process_holds_a_lock::service_index_identity::own_identity;
use crate::waits_logs_names_and_checksums_used_everywhere::the_proof_that_says_which_process_holds_a_lock::service_index_identity::{
    HolderState,
    ReaderView,
    holder_state,
    holder_state_in,
    identity_in_view_on,
};
use crate::waits_logs_names_and_checksums_used_everywhere::the_proof_that_says_which_process_holds_a_lock::service_index_marker::LOCK_MARKER;
use crate::waits_logs_names_and_checksums_used_everywhere::the_proof_that_says_which_process_holds_a_lock::service_index_marker::parse_marker;
use crate::waiting_your_turn_to_change_git_files::holding_the_index_lock_for_the_commit_service::putting_the_marked_file_in_place_as_the_lock::SYSTEM;
use crate::waiting_your_turn_to_change_git_files::holding_the_index_lock_for_the_commit_service::removing_a_stale_index_lock::Reclaimed;
use crate::waiting_your_turn_to_change_git_files::holding_the_index_lock_for_the_commit_service::removing_a_stale_index_lock::foreign_words;
use crate::waiting_your_turn_to_change_git_files::holding_the_index_lock_for_the_commit_service::removing_a_stale_index_lock::reclaim;
use crate::waiting_your_turn_to_change_git_files::holding_the_index_lock_for_the_commit_service::the_names_of_the_index_lock::Announce;
use monochromatic_starting_and_watching_programs::which_programs_are_running_and_since_when::holder_identity_parts_and_the_readers_own_facts::current_machine_id;
use monochromatic_starting_and_watching_programs::which_programs_are_running_and_since_when::telling_one_process_from_a_reused_number::ProcessIdentityError;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove;

/// A machine ID that is no host's here.
const MACHINE_A: &str = "0123456789abcdef0123456789abcdef";
const MACHINE_B: &str = "fedcba9876543210fedcba9876543210";
const BOOT_A: &str = "00112233445566778899aabbccddeeff";
const BOOT_B: &str = "ffeeddccbbaa99887766554433221100";
const SCOPE: &str = "4026532000";

/// Gives this thread's reader the machine ID `machine` (none for a host with no valid one),
/// whatever the host has.
fn on_machine(machine: Option<&'static str>) {
    monochromatic_starting_and_watching_programs::which_programs_are_running_and_since_when::holder_identity_parts_machine_id_test_support::inject(
        machine.unwrap_or(""),
    );
}

/// A marker of this release for a gone process,
/// with the identity `birth` (the text after the process number).
fn v2_lock_text(birth: &str) -> String {
    let gone: String = gone_marker(5);
    let line: &str = gone.trim_end();
    let without_birth: &str = line.strip_suffix("gone").expect("a gone birth");
    return format!("{without_birth}{birth}\n");
}

fn view(
    boot: &'static str,
    machine: Option<&'static str>,
) -> ReaderView<'static> {
    return ReaderView {
        boot,
        scope: Some(SCOPE),
        machine,
        procfs_agrees: true,
    };
}

fn holder_on(
    boot: &str,
    machine: Option<&str>,
) -> (i64, String) {
    let tail: String = machine.map_or_else(String::new, |id| {
        return format!("#{id}");
    });
    return (100, format!("linux:777#{boot}#{SCOPE}{tail}"));
}

/// Gone as `ask` says the process does not exist.
fn nothing_runs(_: i64) -> Result<Option<String>, ProcessIdentityError> {
    return Ok(None);
}

/// Allowed:
/// a boot that ended on the same machine ends every process in it.
#[test]
fn the_same_machine_in_another_boot_is_gone() {
    let holder = holder_on(BOOT_A, Some(MACHINE_A));
    assert_eq!(
        holder_state_in(Some(&holder), &view(BOOT_B, Some(MACHINE_A)), &nothing_runs),
        HolderState::Gone
    );
}

/// Refused:
/// a boot ID that differs says nothing about a maker on another machine,
/// which may run there;
/// and a reader that has no
///  machine ID cannot tell its own machine from the maker's.
#[test]
fn another_machine_is_unknown_and_never_gone() {
    let holder = holder_on(BOOT_A, Some(MACHINE_A));
    let asked = std::cell::Cell::new(0_usize);
    let counting = |_: i64| -> Result<Option<String>, ProcessIdentityError> {
        asked.set(asked.get() + 1);
        return Ok(None);
    };
    assert_eq!(
        holder_state_in(Some(&holder), &view(BOOT_B, Some(MACHINE_B)), &counting),
        HolderState::Unknown,
        "another boot of another machine"
    );
    assert_eq!(
        holder_state_in(Some(&holder), &view(BOOT_A, Some(MACHINE_B)), &counting),
        HolderState::Unknown,
        "the same boot ID of another machine"
    );
    assert_eq!(
        holder_state_in(Some(&holder), &view(BOOT_B, None), &counting),
        HolderState::Unknown,
        "a reader with no machine ID"
    );
    assert_eq!(
        asked.get(),
        0,
        "no process is asked about on a machine it does not belong to"
    );
}

/// Refused:
/// a machine ID in a marker that is not 32 lowercase hexadecimal digits,
/// or is all zero,
/// compares with nothing.
#[test]
fn a_recorded_machine_id_that_is_not_valid_is_unknown() {
    let malformed: [&str; 4] = [
        "0123456789ABCDEF0123456789ABCDEF",
        "00000000000000000000000000000000",
        "0123",
        "uninitialized",
    ];
    for recorded in malformed {
        let holder = holder_on(BOOT_A, Some(recorded));
        assert_eq!(
            holder_state_in(Some(&holder), &view(BOOT_B, Some(recorded)), &nothing_runs),
            HolderState::Unknown,
            "{recorded}"
        );
    }
}

/// A boot ID as the kernel prints it,
/// with the dashes a stored identity never carries.
const A_BOOT_WITH_THE_KERNEL_DASHES: &str = "e044d6c2-e7f5-41bd-aff8-9ac57532f7ff";

/// Refused:
/// a text whose parts are not the kinds a writer of this release leaves is never read as a boot that ended.
/// A writer that cannot read the boot ID of its host leaves that part out,
/// so the number of its PID namespace stands where the boot belongs,
/// and a boot as the kernel prints it carries the dashes a stored identity never has.
/// Read as a boot that ended,
/// either text proves every process of it gone,
/// and a lock of a writer that runs is removed.
#[test]
fn a_text_whose_parts_are_not_the_kinds_a_writer_leaves_is_never_gone() {
    let asked = std::cell::Cell::new(0_usize);
    let counting = |_: i64| -> Result<Option<String>, ProcessIdentityError> {
        asked.set(asked.get() + 1);
        return Ok(None);
    };
    let texts: [(&str, String); 3] = [
        (
            "a boot the writer could not read is left out, so its PID namespace stands in the boot's place",
            format!("linux:777#{SCOPE}"),
        ),
        (
            "a boot with the dashes the kernel prints",
            format!("linux:777#{A_BOOT_WITH_THE_KERNEL_DASHES}#{SCOPE}"),
        ),
        (
            "a machine part with nothing in it",
            format!("linux:777#{BOOT_A}#{SCOPE}#"),
        ),
    ];
    for (what, text) in texts {
        // A reader with no machine ID is a container's, and one with MACHINE_A is this host's; neither may call it gone.
        for machine in [None, Some(MACHINE_A)] {
            // `text.clone()` copies the text into the holder the reader is given, which owns the identity it explains.
            let holder: (i64, String) = (100, text.clone());
            assert_eq!(
                holder_state_in(Some(&holder), &view(BOOT_B, machine), &counting),
                HolderState::Unknown,
                "{what}: {holder:?}"
            );
        }
    }
    assert_eq!(
        asked.get(),
        0,
        "no process is asked about on a text whose parts cannot be read like for like"
    );
}

/// A marker of this release naming the process number `pid_field` and the identity `identity`,
/// in whatever spelling the control gives them.
/// Why:
///   A control that respells one field must keep every other byte a writer would write,
///  or it tests a text no command leaves.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// markerNaming('0' + pid, identity) // `cli-git-service v2 0 0<pid> <identity>\n`
/// ```
fn marker_naming(
    pid_field: &str,
    identity: &str,
) -> String {
    return format!(
        "{LOCK_MARKER}{}0 {pid_field} {identity}\n",
        crate::waits_logs_names_and_checksums_used_everywhere::the_proof_that_says_which_process_holds_a_lock::service_index_marker::MARKER_VERSION
    );
}

/// The birth `linux:8423337` with a leading zero on its start tick,
/// which is the same tick written the way a program that pads numbers writes it.
/// Why:
///   A start tick is a number,
/// and one number has one value however many zeros lead it.
fn birth_with_a_leading_zero(birth: &str) -> String {
    let Some((prefix, tick)) = birth.split_once(':') else {
        panic!("the birth {birth} is no start tick this control can pad");
    };
    assert!(
        !tick.starts_with('0'),
        "the birth {birth} already leads its tick with a zero"
    );
    return format!("{prefix}:0{tick}");
}

/// What:
///  The identity text cut where its parts begin:
///  the birth,
///  the boot,
///  the PID namespace,
///  and the rest,
///  which is the machine part with its separator or nothing.
/// Why:
///   A control that respells one part must leave every other byte as the writer wrote it,
///  and the machine is the part a host may not name at all.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const [birth, boot, scope, ...rest] = identity.split('#'); const tail = rest.length === 0 ? '' : '#' + rest.join('#');
/// ```
fn split_birth_parts(identity: &str) -> (&str, &str, &str, &str) {
    let mut parts = identity.split('#');
    let (Some(birth), Some(boot), Some(scope)) = (parts.next(), parts.next(), parts.next()) else {
        panic!("the identity {identity} names no boot and PID namespace to respell");
    };
    let head: String = format!("{birth}#{boot}#{scope}");
    let tail: &str = identity
        .strip_prefix(head.as_str())
        .expect("the identity holds its own three parts");
    return (birth, boot, scope, tail);
}

/// Refused:
/// a live holder whose marker spells one part of its identity another way is never judged gone,
/// and its lock stays.
/// Why:
///   Five spellings a person or another program can produce without changing the value:
///  hexadecimal letters in the boot in capitals,
///  a leading zero on the start tick of the birth,
///  a space before the birth,
///  a leading zero on the process number,
///  and a leading zero on the PID namespace.
///  Two spellings of one boot or one start tick are no proof of another,
///  and a padded number is the same number,
///  so a reader that cannot compare them like for like answers unknown or running,
///  never gone.
///  Read as another boot or another process,
/// the lock of a Git that runs is removed.
#[test]
fn a_live_holders_identity_spelled_another_way_is_never_gone() {
    let identity: String = own_identity().expect("this process has an identity");
    let (birth, boot, scope, tail) = split_birth_parts(identity.as_str());
    let uppercase_boot: String = boot.to_uppercase();
    assert_ne!(
        uppercase_boot, boot,
        "this host's boot ID {boot} has no letter whose case can change"
    );
    let padded_tick: String = birth_with_a_leading_zero(birth);
    let pid: i64 = i64::from(std::process::id());
    let pid_field: String = pid.to_string();
    let padded_pid: String = format!("0{pid_field}");
    let padded_scope: String = format!("0{scope}");
    let respelled_boot: String = format!("{birth}#{uppercase_boot}#{scope}{tail}");
    let respelled_tick: String = format!("{padded_tick}#{boot}#{scope}{tail}");
    let respelled_scope: String = format!("{birth}#{boot}#{padded_scope}{tail}");
    // A double space after the process number leaves the space in the birth field, which is how a person or a program
    //  that padded the fields writes the same birth.
    let respelled_space: String = format!(" {identity}");
    let arms: [(&str, &str, &str, &str, HolderState); 5] = [
        (
            "the boot in capitals",
            "uppercase-boot",
            pid_field.as_str(),
            respelled_boot.as_str(),
            HolderState::Unknown,
        ),
        (
            "a leading zero on the start tick",
            "padded-tick",
            pid_field.as_str(),
            respelled_tick.as_str(),
            HolderState::Unknown,
        ),
        (
            "a leading zero on the process number",
            "padded-pid",
            padded_pid.as_str(),
            identity.as_str(),
            HolderState::Running,
        ),
        (
            "a leading zero on the PID namespace",
            "padded-scope",
            pid_field.as_str(),
            respelled_scope.as_str(),
            HolderState::Unknown,
        ),
        (
            "a space before the birth",
            "space-before-birth",
            pid_field.as_str(),
            respelled_space.as_str(),
            HolderState::Unknown,
        ),
    ];
    // Every arm is asked and every wrong answer is kept, so one run of the control names each spelling that was read
    //  as another process instead of the first one that was.
    let mut wrong: Vec<String> = Vec::new();
    for (what, fixture_name, number, respelled, expected) in arms {
        let (root, _index, lock) = index_in(fixture_name);
        let text: String = marker_naming(number, respelled);
        std::fs::write(&lock, text.as_bytes())
            .expect("the marker of a live holder, one part respelled");
        let marked =
            crate::waits_logs_names_and_checksums_used_everywhere::the_proof_that_says_which_process_holds_a_lock::service_index_identity::marker_of(lock.as_path()).expect("a marker");
        let state: HolderState = holder_state(marked.holder.as_ref());
        if state != expected {
            wrong.push(format!("{what}: the reader answered {state:?} for {respelled}, and {expected:?} is what a live holder's respelling gets"));
        }
        let outcome: Reclaimed = reclaim(&SYSTEM, &lock);
        if outcome != Reclaimed::Kept || !lock.exists() {
            wrong.push(format!(
                "{what}: the lock of a live holder was {outcome:?}, and it exists afterwards: {}",
                lock.exists()
            ));
        }
        remove(root.as_path());
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// A marker that names no machine keeps its reading for a reader that has none either:
/// another boot is gone.
#[test]
fn a_marker_without_a_machine_id_keeps_the_reading_for_a_reader_without_one() {
    let holder = holder_on(BOOT_A, None);
    assert_eq!(
        holder_state_in(Some(&holder), &view(BOOT_B, None), &nothing_runs),
        HolderState::Gone
    );
}

/// The identity a process writes ends in the machine ID when the host has one,
/// and is as before when it has none.
#[test]
fn the_identity_names_the_machine_when_there_is_one() {
    let own: u32 = std::process::id();
    let record: String = format!("{own} (cli) S 1 2 3");
    let with = identity_in_view_on(record.as_bytes(), own, BOOT_A, Some(SCOPE), Some(MACHINE_A))
        .expect("an identity");
    assert!(
        with.ends_with(&format!("#{BOOT_A}#{SCOPE}#{MACHINE_A}")),
        "{with}"
    );
    let without = identity_in_view_on(record.as_bytes(), own, BOOT_A, Some(SCOPE), None)
        .expect("an identity");
    assert!(
        without.ends_with(&format!("#{BOOT_A}#{SCOPE}")),
        "{without}"
    );
}

/// This process writes the machine ID of its host (given by the control),
/// and writes none where the host has none.
#[test]
fn this_process_writes_its_hosts_machine_id() {
    on_machine(Some(MACHINE_A));
    let identity: String = own_identity().expect("an identity");
    assert!(identity.ends_with(&format!("#{MACHINE_A}")), "{identity}");
    on_machine(None);
    let bare: String = own_identity().expect("an identity");
    assert!(
        !bare.contains(MACHINE_A) && bare.split('#').count() == 3,
        "{bare}"
    );
}

/// The real host:
/// the machine ID this host has is the one the process writes.
/// Skipped,
/// loudly,
/// where the host has none.
#[test]
fn this_process_writes_the_real_hosts_machine_id() {
    let machine: &str = current_machine_id();
    if machine.is_empty() {
        eprintln!(
            "SKIPPED: this host has no valid machine ID, so the real-host control cannot run; the injected-view controls cover the rule"
        );
        return;
    }
    let identity: String = own_identity().expect("an identity");
    assert!(identity.ends_with(&format!("#{machine}")), "{identity}");
}

/// A lock text for a gone process of the machine `machine` in the boot `boot`.
fn lock_text_on(
    machine: &str,
    boot: &str,
) -> String {
    let scope: &str =
        crate::waits_logs_names_and_checksums_used_everywhere::the_proof_that_says_which_process_holds_a_lock::service_index_identity::current_pid_scope().expect("a PID namespace");
    return v2_lock_text(&format!("gone#{boot}#{scope}#{machine}"));
}

/// Refused:
/// a stale-looking lock of a service on another machine is not removed,
/// because its maker may run there;
/// the answer
///  carries the lock and its marker so the person is told how to remove it.
#[test]
fn a_lock_of_another_machine_is_left_and_named() {
    on_machine(Some(MACHINE_A));
    let (root, _index, lock) = index_in("machine-lock");
    let text: String = lock_text_on(
        MACHINE_B,
        monochromatic_starting_and_watching_programs::which_programs_are_running_and_since_when::holder_identity_parts_and_the_readers_own_facts::current_boot_id(),
    );
    std::fs::write(&lock, &text).expect("a lock of another machine");
    let outcome: Reclaimed = reclaim(&SYSTEM, &lock);
    match outcome {
        Reclaimed::Foreign {
            file,
            marked,
        } => {
            assert_eq!(file, lock);
            assert_eq!(marked.seq, 5);
        }
        other => panic!("expected the lock to be left as another machine's: {other:?}"),
    }
    assert_eq!(
        std::fs::read_to_string(&lock).expect("the lock stands"),
        text
    );
    assert_eq!(
        names_in(&root),
        vec![String::from("index"), String::from("index.lock")],
        "no claim was placed"
    );
    remove(root.as_path());
}

/// Allowed:
/// the lock of a service on this machine in a boot that has ended is removed (a reboot ends every process).
#[test]
fn a_lock_of_this_machine_in_an_earlier_boot_is_removed() {
    on_machine(Some(MACHINE_A));
    let (root, _index, lock) = index_in("machine-same-lock");
    std::fs::write(&lock, lock_text_on(MACHINE_A, BOOT_B)).expect("a lock of an earlier boot");
    assert_eq!(reclaim(&SYSTEM, &lock), Reclaimed::Removed);
    assert!(!lock.exists());
    remove(root.as_path());
}

/// Allowed:
/// a host that has no machine ID reads a marker that names none as before:
/// another boot is gone.
#[test]
fn a_reader_with_no_machine_id_keeps_the_earlier_reading_of_a_marker_with_none() {
    on_machine(None);
    let (root, _index, lock) = index_in("machine-none-lock");
    let scope: &str =
        crate::waits_logs_names_and_checksums_used_everywhere::the_proof_that_says_which_process_holds_a_lock::service_index_identity::current_pid_scope().expect("a PID namespace");
    std::fs::write(&lock, v2_lock_text(&format!("gone#{BOOT_B}#{scope}")))
        .expect("a lock of an earlier boot");
    assert_eq!(reclaim(&SYSTEM, &lock), Reclaimed::Removed);
    remove(root.as_path());
}

/// Refused:
/// a reader that has a machine ID cannot tell a marker that names none (an earlier release's,
/// or a writer with no
///  machine ID) of another boot from a live service on another machine,
/// so it leaves the lock and names it.
#[test]
fn a_marker_with_no_machine_id_of_another_boot_is_left_by_a_reader_that_has_one() {
    on_machine(Some(MACHINE_A));
    let holder = holder_on(BOOT_A, None);
    assert_eq!(
        holder_state_in(Some(&holder), &view(BOOT_B, Some(MACHINE_A)), &nothing_runs),
        HolderState::Unknown
    );
    assert_eq!(
        holder_state_in(Some(&holder), &view(BOOT_A, Some(MACHINE_A)), &nothing_runs),
        HolderState::Gone,
        "the same boot is judged by the process"
    );
    let (root, _index, lock) = index_in("machine-legacy-boot");
    let scope: &str =
        crate::waits_logs_names_and_checksums_used_everywhere::the_proof_that_says_which_process_holds_a_lock::service_index_identity::current_pid_scope().expect("a PID namespace");
    std::fs::write(&lock, v2_lock_text(&format!("gone#{BOOT_B}#{scope}")))
        .expect("a lock of another boot");
    assert!(matches!(reclaim(&SYSTEM, &lock), Reclaimed::Foreign { .. }));
    assert!(lock.exists());
    remove(root.as_path());
}

/// Refused:
/// a marker that names no process says nothing about whether anything runs,
/// so it is never gone.
#[test]
fn a_marker_that_names_no_process_is_never_gone() {
    for machine in [Some(MACHINE_A), None] {
        assert_eq!(
            holder_state_in(None, &view(BOOT_A, machine), &nothing_runs),
            HolderState::Unknown
        );
    }
    on_machine(Some(MACHINE_A));
    let (root, _index, lock) = index_in("machine-holderless");
    std::fs::write(&lock, format!("{LOCK_MARKER}5\n")).expect("a holderless lock");
    assert!(matches!(reclaim(&SYSTEM, &lock), Reclaimed::Foreign { .. }));
    assert!(lock.exists());
    remove(root.as_path());
}

/// Refused:
/// a claim whose maker is on another machine is not passed over;
/// the reclaimer leaves the stale lock and the claim and
///  names the claim.
#[test]
fn a_claim_of_another_machine_is_left_and_named() {
    on_machine(Some(MACHINE_A));
    let (root, _index, lock) = index_in("machine-claim");
    let claim: PathBuf = claim_at(&lock, 0);
    let text: String = lock_text_on(
        MACHINE_B,
        monochromatic_starting_and_watching_programs::which_programs_are_running_and_since_when::holder_identity_parts_and_the_readers_own_facts::current_boot_id(),
    );
    std::fs::write(&claim, &text).expect("a claim of another machine");
    let outcome: Reclaimed = reclaim(&SYSTEM, &lock);
    match outcome {
        Reclaimed::Foreign {
            file,
            ..
        } => assert_eq!(file, claim),
        other => panic!("expected the claim to be left as another machine's: {other:?}"),
    }
    assert!(lock.exists(), "the stale lock stays");
    assert_eq!(
        std::fs::read_to_string(&claim).expect("the claim stands"),
        text
    );
    remove(root.as_path());
}

/// The words for a file of another machine name the file,
/// the batch and the process,
/// say that the maker is not proven gone,
/// and
///  give the removal.
#[test]
fn the_words_for_a_file_of_another_machine_give_the_removal() {
    let marked = parse_marker("cli-git-service v2 7 4242 linux:1#a#b#c\n").expect("a marker");
    let words: String = foreign_words(Path::new("/repo/.git/index.lock"), &marked);
    for needed in [
        "/repo/.git/index.lock",
        "batch 7",
        "process 4242",
        "another machine",
        "rm -- /repo/.git/index.lock",
    ] {
        assert!(words.contains(needed), "missing {needed}: {words}");
    }
}

/// A landing that meets a lock of another machine waits to its ceiling,
/// withdraws,
/// leaves the lock,
/// and tells the person.
#[test]
fn a_landing_names_the_lock_of_another_machine() {
    on_machine(Some(MACHINE_A));
    let (root, index, lock) = index_in("machine-landing");
    std::fs::write(
        &lock,
        lock_text_on(
            MACHINE_B,
            monochromatic_starting_and_watching_programs::which_programs_are_running_and_since_when::holder_identity_parts_and_the_readers_own_facts::current_boot_id(),
        ),
    )
    .expect("a lock of another machine");
    let ceiling: std::time::Duration = crate::waiting_your_turn_to_change_git_files::holding_the_index_lock_for_the_commit_service::watching_the_lock_folder::POLL_PAUSE * 4;
    let said = std::cell::RefCell::new(Vec::<String>::new());
    let began: std::time::Instant = std::time::Instant::now();
    let failure = acquire_within(&SYSTEM, &index, 9, ceiling, &|announce| {
        if let Announce::Waiting(line) = announce {
            said.borrow_mut().push(line);
        }
    })
    .expect_err("the lock is not taken");
    assert_eq!(failure.code, FailureCode::IndexInUse);
    assert!(
        began.elapsed() >= ceiling,
        "the wait ended before its ceiling, as for a dead owner"
    );
    assert!(lock.exists());
    let lines: String = said.borrow().join("\n");
    // The removal is printed through the crate's one quoter, which leaves a path that needs no quotes bare.
    let removal: String = format!(
        "rm -- {}",
        crate::waits_logs_names_and_checksums_used_everywhere::the_record_limits_and_printed_words_of_a_judged_lock::stale_ref_lock_message::shell_quote(&lock)
    );
    assert!(
        lines.contains("another machine") && lines.contains(&removal),
        "{lines}"
    );
    remove(root.as_path());
}

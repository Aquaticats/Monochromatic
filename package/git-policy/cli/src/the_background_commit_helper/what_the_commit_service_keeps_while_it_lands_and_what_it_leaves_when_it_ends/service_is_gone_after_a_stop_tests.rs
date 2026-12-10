//! Controls of whether a commit service is gone,
//! read from its note,
//! its address and the claim a takeover leaves.
//! No service manager is asked,
//! and none is recorded here.

use super::*;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_socket_paths_and_unit_names_of_one_service_instance::service_instance::socket_path;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::reaching_the_service_of_a_worktree::service_instance_fixture_test_support::{
    Machine,
    machine,
};
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove;

/// An instance name the controls ask about.
const INSTANCE: &str = "0000000000000000000000000000000a";

/// The note this instance's service leaves beside its address.
fn note_of(machine: &Machine) -> PathBuf {
    return crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::finding_starting_and_ending_the_commit_service_and_removing_the_scratch_tree_after_its_landing::service_server_pid_note_of_an_instance::path(
        machine.runtime.join(SOCKET_DIRECTORY).as_path(),
        INSTANCE,
    );
}

/// What:
///  Writes the note a service of this test's own process writes,
///  so the note names a living process.
/// Why:
///   A note names a process number and its birth identity,
/// and this process is the only one a control can name without starting a service.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// write(notePath(dir, instance), thisProcessId()) // the note of a service that is this process
/// ```
fn write_the_note_of_this_process(machine: &Machine) {
    let pid: i32 = i32::try_from(std::process::id()).expect("a process number");
    crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::finding_starting_and_ending_the_commit_service_and_removing_the_scratch_tree_after_its_landing::service_server_pid_note_of_an_instance::write(note_of(machine).as_path(), pid)
        .expect("the note of this process");
}

/// What:
///  A stale note,
///  as a service killed at any instruction leaves one.
/// Why:
///   The note names a process number whose birth identity is another,
/// so no process it names is there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// writeFileSync(notePath, '1 linux:000000\n');
/// ```
fn write_a_stale_note(machine: &Machine) {
    std::fs::write(note_of(machine).as_path(), "1 linux:000000\n")
        .expect("a killed service's note");
}

/// What:
///  An instance with no record at all is gone:
///  no note names a process,
///  no address answers,
///  and no claim stands.
/// Why:
///   This is what a sweep of a worktree whose service never started finds,
/// and it must be `true` there or every such journal would stay for ever.
#[test]
fn an_instance_with_no_record_is_gone() {
    let machine: Machine = machine("gone-no-record");
    assert!(!note_of(&machine).exists(), "the premise: no note stands");
    assert!(
        service_is_gone(machine.runtime.as_path(), INSTANCE),
        "nothing names this instance, so its service is gone"
    );
    remove(machine.root.as_path());
}

/// What:
///  A note that names no living process is gone.
/// Why:
///   A stale note is what a killed service leaves,
/// and a note that is not there at all names nothing either;
/// the address and the claim are read with them and answer nothing here.
#[test]
fn a_note_that_names_no_living_process_is_gone() {
    let machine: Machine = machine("gone-stale-note");
    assert!(
        service_is_gone(machine.runtime.as_path(), INSTANCE),
        "no note at all is no service"
    );
    write_a_stale_note(&machine);
    assert!(
        service_is_gone(machine.runtime.as_path(), INSTANCE),
        "a note of another birth names no service"
    );
    remove(machine.root.as_path());
}

/// What:
///  A note that names a living process is a service that is there,
///  and the answer is bounded by `SERVICE_GONE_AFTER_A_STOP`.
/// Why:
///   The second half replaces the manager's own answer:
/// a note that names a live process is the proof a service is there,
/// and a service that never ends must not hold the command.
#[test]
fn a_note_that_names_a_living_process_is_not_gone_and_the_wait_is_bounded() {
    let machine: Machine = machine("gone-live-note");
    write_the_note_of_this_process(&machine);
    // The instant the question started, so the wait it took is measured.
    let began: Instant = Instant::now();
    assert!(
        !service_is_gone(machine.runtime.as_path(), INSTANCE),
        "the process the note names is this one"
    );
    // The wait the question took.
    let waited: Duration = began.elapsed();
    assert!(
        waited >= SERVICE_GONE_AFTER_A_STOP,
        "the wait ended before its bound ({waited:?})"
    );
    assert!(
        waited < SERVICE_GONE_AFTER_A_STOP + SERVICE_GONE_POLL * 20,
        "the wait outlasted its bound by more than a poll each ({waited:?})"
    );
    remove(machine.root.as_path());
}

/// What:
///  An address that answers is a service that is there,
///  even when the note beside it names no living process.
/// Why:
///   A service writes its note after it binds,
/// so a service that has bound and not yet written its note is a live writer with no note,
/// and reading that absence as an end let a sweep remove a live journal
/// (the review of `567ae37198`,
///  finding 1).
#[test]
fn an_address_that_answers_is_a_service_that_is_there() {
    let machine: Machine = machine("gone-live-address");
    write_a_stale_note(&machine);
    // The address of a service that answers, held by this control.
    let _listening: std::os::unix::net::UnixListener = machine.listening_on(INSTANCE);
    assert!(
        matches!(machine.address_of(INSTANCE), Bind::Path(_)),
        "the premise: this machine's runtime directory is short enough for a path address"
    );
    assert_eq!(
        address_state(&machine.address_of(INSTANCE)),
        AddressState::Serves,
        "the kernel answers for the address a listener holds"
    );
    // The instant the question started, so the wait it took is measured.
    let began: Instant = Instant::now();
    assert!(
        !service_is_gone(machine.runtime.as_path(), INSTANCE),
        "a bound address is a service that is there, note or no note"
    );
    // The wait the question took.
    let waited: Duration = began.elapsed();
    assert!(
        waited >= SERVICE_GONE_AFTER_A_STOP,
        "the address was asked until the bound ({waited:?})"
    );
    remove(machine.root.as_path());
}

/// What:
///  An address this command cannot read is not an end:
///  the sweep keeps the journal and the files that name the instance.
/// Why:
///   Reading "nothing answers" out of an error that only says "this command could not look"
/// would remove a journal on a fact that says nothing about the writer
/// (the review of `567ae37198`,
///  finding 1,
///  the other half).
#[test]
fn an_address_this_command_cannot_read_is_not_gone() {
    let machine: Machine = machine("gone-cannot-read");
    // The address the service is asked at, which this control holds open.
    let address: Bind = machine.address_of(INSTANCE);
    let Bind::Path(socket) = address.clone() else {
        panic!("the premise: this machine's runtime directory is short enough for a path address")
    };
    let _listening: std::os::unix::net::UnixListener = machine.listening_on(INSTANCE);
    // What: The socket file's permissions as they are, changed to the mode a connection cannot read through.
    // Why:  the kernel answers a refusal about permission and not one about a holder, which is the third answer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const mode = statSync(socket).mode; chmodSync(socket, 0o000);
    // ```
    let mut mode: std::fs::Permissions = std::fs::metadata(socket.as_path())
        .expect("the socket file")
        .permissions();
    std::os::unix::fs::PermissionsExt::set_mode(&mut mode, 0o000);
    std::fs::set_permissions(socket.as_path(), mode).expect("a socket this command may not open");
    assert_eq!(
        address_state(&address),
        AddressState::CannotTell,
        "the kernel's answer says neither that it is held nor that it is free"
    );
    assert!(
        !service_is_gone(machine.runtime.as_path(), INSTANCE),
        "an answer this command cannot read keeps the journal"
    );
    // What: The mode given back, so the fixture's own removal can take the socket file.
    // Why:  a folder this account may not write is a fixture the test's own cleanup cannot remove.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // chmodSync(socket, 0o600);
    // ```
    let mut readable: std::fs::Permissions = std::fs::metadata(socket.as_path())
        .expect("the socket file")
        .permissions();
    std::os::unix::fs::PermissionsExt::set_mode(&mut readable, 0o600);
    std::fs::set_permissions(socket.as_path(), readable)
        .expect("the socket file is readable again");
    remove(machine.root.as_path());
}

/// What:
///  A claim file nobody holds is a leftover and the instance is gone,
///  and a claim another process holds is a service arriving.
/// Why:
///   A takeover removes a dead socket file and binds its own,
/// and an address between the two answers nothing while a service is arriving:
/// the claim is the record of that moment,
/// and a claim file a command killed inside it leaves holds no claim
/// (`service_address_takeover_claim.rs`).
#[test]
fn a_leftover_claim_is_a_gone_instance_and_a_held_one_is_not() {
    let machine: Machine = machine("gone-claim");
    // The socket file's path, which the claim file's own name is built from.
    let socket: PathBuf = socket_path(machine.runtime.as_path(), INSTANCE);
    // The claim file of that address.
    let claim_file: PathBuf =
        crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::finding_starting_and_ending_the_commit_service_and_removing_the_scratch_tree_after_its_landing::service_address_takeover_claim::path(socket.as_path());
    std::fs::write(claim_file.as_path(), b"").expect("the claim a killed command left");
    assert!(
        service_is_gone(machine.runtime.as_path(), INSTANCE),
        "a claim nobody holds is a leftover, and nothing answers at the address"
    );
    assert!(
        !claim_file.exists(),
        "and the question removed the leftover's file as it took and gave back the claim"
    );
    // What: A claim this control takes and keeps, as a process taking the address over holds one.
    // Why:  the question must read it as a service arriving and keep the journal.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const taken = claim(socket); if (taken.kind !== 'held') throw new Error('nothing held this claim');
    // ```
    let taken = match crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::finding_starting_and_ending_the_commit_service_and_removing_the_scratch_tree_after_its_landing::service_address_takeover_claim::claim(socket.as_path())
        .expect("the claim is made")
    {
        crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::finding_starting_and_ending_the_commit_service_and_removing_the_scratch_tree_after_its_landing::service_address_takeover_claim::Claim::Held(held) => held,
        crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::finding_starting_and_ending_the_commit_service_and_removing_the_scratch_tree_after_its_landing::service_address_takeover_claim::Claim::AnotherProcessTakesOver => {
            panic!("nothing held this claim")
        }
    };
    assert!(
        !service_is_gone(machine.runtime.as_path(), INSTANCE),
        "a claim another process holds is a service arriving"
    );
    drop(taken);
    remove(machine.root.as_path());
}

//! Controls for the files a gone instance's service left:
//! the note and the socket file go with the claim file a takeover left,
//! and a service that is there keeps everything.

use super::*;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_socket_paths_and_unit_names_of_one_service_instance::service_instance::socket_path;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::reaching_the_service_of_a_worktree::service_instance_fixture_test_support::{
    Machine,
    machine,
};
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove;
use std::path::PathBuf;

/// An instance name the controls remove the files of.
const INSTANCE: &str = "0000000000000000000000000000000a";

/// Another instance name,
/// whose files stand in the same folder and must stay.
const ANOTHER_INSTANCE: &str = "0000000000000000000000000000000b";

/// The note that names the process of an instance's service.
fn pid_note_of(
    machine: &Machine,
    instance: &str,
) -> PathBuf {
    return crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::finding_starting_and_ending_the_commit_service_and_removing_the_scratch_tree_after_its_landing::service_server_pid_note_of_an_instance::path(
        machine
            .runtime
            .join(crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_socket_paths_and_unit_names_of_one_service_instance::service_instance::SOCKET_DIRECTORY)
            .as_path(),
        instance,
    );
}

/// The claim file of an instance's address.
fn claim_of(
    machine: &Machine,
    instance: &str,
) -> PathBuf {
    return crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::finding_starting_and_ending_the_commit_service_and_removing_the_scratch_tree_after_its_landing::service_address_takeover_claim::path(
        socket_path(machine.runtime.as_path(), instance).as_path(),
    );
}

/// What:
///  Writes the file a killed takeover leaves:
///  a claim file with no claim held on it.
/// Why:
///  The claim is the kernel's lock,
///  not the file,
/// and a command killed inside a takeover leaves the file and no lock.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// writeFileSync(claimPath(socketPath(dir, instance)), '');
/// ```
fn write_a_leftover_claim(
    machine: &Machine,
    instance: &str,
) {
    std::fs::write(claim_of(machine, instance).as_path(), b"")
        .expect("a killed taker's claim file");
}

/// What:
///  The files a gone worktree's instance left go together,
///  and the claim file goes with them.
/// Why:
///  A claim file is a file the wrapper wrote in a runtime directory it served,
/// and the worktree that made the takeover possible is gone
/// (the review of `55f236a0a8`,
///  finding 3).
#[test]
fn a_gone_worktrees_instance_loses_its_claim_file_with_its_other_files() {
    let machine: Machine = machine("claim-gone");
    // The socket file a killed service left, and the claim file its takeover made.
    machine.a_killed_services_socket_of(INSTANCE);
    write_a_leftover_claim(&machine, INSTANCE);
    forget_stopped_instance(machine.runtime.as_path(), INSTANCE);
    assert!(
        !socket_path(machine.runtime.as_path(), INSTANCE).exists(),
        "the address goes"
    );
    assert!(
        !claim_of(&machine, INSTANCE).exists(),
        "and the claim file with it: {}",
        claim_of(&machine, INSTANCE).display()
    );
    remove(machine.root.as_path());
}

/// What:
///  A gone instance's log and every generation the cap made go with it,
///  while another instance's log in the same folder stays.
/// Why:
///  Nothing removed the log of an ended service,
///  so a log that grew in the runtime folder stayed there;
///  the log is the instance's own and a file of another instance must not go.
#[test]
fn a_gone_instances_log_and_its_generations_go_with_its_other_files() {
    let machine: Machine = machine("log-gone");
    machine.a_killed_services_socket_of(INSTANCE);
    let folder: PathBuf = socket_path(machine.runtime.as_path(), INSTANCE)
        .parent()
        .expect("the socket folder")
        .to_path_buf();
    let log: PathBuf =
        crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::finding_starting_and_ending_the_commit_service_and_removing_the_scratch_tree_after_its_landing::service_server_log_file_of_an_instance::path(
            folder.as_path(),
            INSTANCE,
        );
    let generation: PathBuf = PathBuf::from(format!("{}.1", log.display()));
    let private: PathBuf = PathBuf::from(format!("{}.moving-1-1", log.display()));
    let other_log: PathBuf =
        crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::finding_starting_and_ending_the_commit_service_and_removing_the_scratch_tree_after_its_landing::service_server_log_file_of_an_instance::path(
            folder.as_path(),
            ANOTHER_INSTANCE,
        );
    std::fs::write(log.as_path(), b"the log of the ended service\n").expect("a log");
    std::fs::write(generation.as_path(), b"an older generation\n").expect("a generation");
    std::fs::write(private.as_path(), b"a left private name\n").expect("a private name");
    std::fs::write(other_log.as_path(), b"another instance's log\n").expect("another log");
    forget_stopped_instance(machine.runtime.as_path(), INSTANCE);
    assert!(!log.exists(), "the log of the gone instance goes");
    assert!(!generation.exists(), "and its generation");
    assert!(
        !private.exists(),
        "and a private name a killed rotation left"
    );
    assert!(
        other_log.exists(),
        "another instance's log in the same folder stays"
    );
    remove(machine.root.as_path());
}

/// What:
///  A live address keeps its claim file,
///  because a takeover of it may still be in flight.
/// Why:
///  The socket file goes only when nothing answers;
/// the claim file of an instance whose service still runs is the one a taking-over process holds,
/// and removing it would let two claims be made on one address.
#[test]
fn a_live_address_keeps_its_claim_file() {
    let machine: Machine = machine("claim-live");
    // The address of a service that is there, held by this control.
    let _listening: std::os::unix::net::UnixListener = machine.listening_on(INSTANCE);
    write_a_leftover_claim(&machine, INSTANCE);
    forget_stopped_instance(machine.runtime.as_path(), INSTANCE);
    assert!(
        claim_of(&machine, INSTANCE).exists(),
        "a live address keeps its claim file"
    );
    assert!(
        socket_path(machine.runtime.as_path(), INSTANCE).exists(),
        "and its socket file"
    );
    remove(machine.root.as_path());
}

/// What:
///  The files of an instance whose service is there are kept,
///  and removed only when it is not.
/// Why:
///  These unlinks took whatever the path named,
/// so a live service's address and note went with a survey that judged them stale:
/// the service was left listening where no path names it,
/// and a second service was started for the same worktree
/// (the review of `b896c60d97`,
///  finding 4).
#[test]
fn the_files_of_an_instance_whose_service_is_there_are_kept() {
    let machine: Machine = machine("forget-live");
    // The note of the worktree, and the address of a service that is there.
    let note: PathBuf = note_path(machine.runtime.as_path(), INSTANCE);
    std::fs::create_dir_all(note.parent().expect("the note's folder")).expect("the notes folder");
    std::fs::write(note.as_path(), b"gitdirHex=2f7265706f2f2e676974")
        .expect("the note of the worktree");
    let listening: std::os::unix::net::UnixListener = machine.listening_on(INSTANCE);
    forget_stopped_instance(machine.runtime.as_path(), INSTANCE);
    assert!(
        socket_path(machine.runtime.as_path(), INSTANCE).exists(),
        "the live service's address is kept"
    );
    assert!(note.exists(), "and so is its note");
    // With nothing there, the same call removes them.
    drop(listening);
    std::fs::remove_file(socket_path(machine.runtime.as_path(), INSTANCE))
        .expect("the service ended");
    forget_stopped_instance(machine.runtime.as_path(), INSTANCE);
    assert!(
        !socket_path(machine.runtime.as_path(), INSTANCE).exists(),
        "an instance nothing serves loses its address"
    );
    assert!(!note.exists(), "and its note");
    remove(machine.root.as_path());
}

/// What:
///  A removal acts on the files of the instance it judged,
///  and takes no note that names a living process,
///  nor anything of another instance in the same folder.
/// Why:
///  Every instance's files live in one folder under the runtime directory,
/// so a removal that took the folder's contents would take a live worktree's service with it;
/// and a note that names a living process is the one record of a service that is there,
/// whatever its address answers at that instant.
#[test]
fn a_service_removes_only_the_note_that_names_it() {
    let machine: Machine = machine("forget-one-instance");
    // The instance this removal judged: its socket file and a note that names no living process.
    machine.a_killed_services_socket_of(INSTANCE);
    let note: PathBuf = pid_note_of(&machine, INSTANCE);
    std::fs::write(note.as_path(), "1 linux:000000\n").expect("a killed service's note");
    // Another instance in the same folder, whose note names a living process.
    machine.a_killed_services_socket_of(ANOTHER_INSTANCE);
    let other_note: PathBuf = pid_note_of(&machine, ANOTHER_INSTANCE);
    let pid: i32 = i32::try_from(std::process::id()).expect("a process number");
    crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::finding_starting_and_ending_the_commit_service_and_removing_the_scratch_tree_after_its_landing::service_server_pid_note_of_an_instance::write(other_note.as_path(), pid)
        .expect("the note of a service that is this process");
    forget_stopped_instance(machine.runtime.as_path(), INSTANCE);
    assert!(
        !note.exists(),
        "the note of the instance this call judged goes"
    );
    assert!(
        !socket_path(machine.runtime.as_path(), INSTANCE).exists(),
        "and its socket file"
    );
    assert!(
        other_note.exists(),
        "a note that names a living process stays, whatever the address beside it answers"
    );
    assert!(
        socket_path(machine.runtime.as_path(), ANOTHER_INSTANCE).exists(),
        "and another instance's socket file stays with it"
    );
    remove(machine.root.as_path());
}

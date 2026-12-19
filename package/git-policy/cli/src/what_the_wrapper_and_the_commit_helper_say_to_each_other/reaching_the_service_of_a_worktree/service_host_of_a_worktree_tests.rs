//! Controls of the paths one command derives for a worktree's service.

use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::control_home;
use super::*;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_socket_paths_and_unit_names_of_one_service_instance::service_instance::socket_path;

/// A host of this control's own,
/// naming no folder and no program that exists.
/// Why:
///  Every path here is derived from the fields,
/// so none of the controls below reads a folder of the machine that runs the suite.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const host = { runtimeDir: '/run/user/1000', stateDir: '~/.local/state', serviceBinary: '/bin/git', git: '/usr/bin/git', instance: '3f9a', gitDir: '/repo/.git' };
/// ```
fn a_host() -> ServiceHost {
    return ServiceHost {
        runtime_dir: PathBuf::from("/run/user/1000"),
        state_dir: PathBuf::from(control_home("a", ".local/state")),
        service_binary: PathBuf::from("/bin/git"),
        git: PathBuf::from("/usr/bin/git"),
        instance: String::from("3f9a"),
        git_dir: PathBuf::from("/repo/.git"),
        named_runtime_dir: Some(PathBuf::from("/run/user/1000")),
        bus_address: None,
    };
}

/// What:
///  The address sits in the socket folder and the journal in the state folder,
///  which is where the unit's `StateDirectory=` used to put it.
/// Why:
///  An upgrade keeps every record it had,
///  and the server a command starts is handed the same program and instance the route names.
#[test]
fn the_paths_are_the_ones_the_unit_used_to_name() {
    let host: ServiceHost = a_host();
    assert_eq!(
        crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::finding_starting_and_ending_the_commit_service_and_removing_the_scratch_tree_after_its_landing::service_server_socket_binding::address_text(&host.server().address),
        format!("/run/user/1000/{SOCKET_DIRECTORY}/3f9a.sock")
    );
    assert_eq!(
        host.socket_directory(),
        PathBuf::from(format!("/run/user/1000/{SOCKET_DIRECTORY}"))
    );
    assert_eq!(
        host.journal(),
        PathBuf::from(format!(
            "{}/.local/state/{}/service/3f9a",
            control_home("a", ""),
            SERVICE_UNIT.current
        ))
    );
    let server: crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::finding_starting_and_ending_the_commit_service_and_removing_the_scratch_tree_after_its_landing::service_server_start_what_a_start_needs::ServerToStart =
        host.server();
    assert_eq!(server.instance, "3f9a");
    assert_eq!(server.program, PathBuf::from("/bin/git"));
    assert_eq!(
        server.directory,
        host.socket_directory(),
        "the instance's files sit beside its address"
    );
    assert_eq!(server.journal, host.journal());
    assert_eq!(server.git_dir, PathBuf::from("/repo/.git"));
}

/// What:
///  The state folder is the environment's,
///  and a home without one names `.local/state`.
/// Why:
///  A journal that moved would lose the batches of every earlier release,
///  and a session that names no state folder still has a home to keep it under.
#[test]
fn the_state_folder_comes_from_the_environment() {
    assert_eq!(
        state_dir_of(Some(Path::new("/s")), Some(Path::new("/h"))),
        Some(PathBuf::from("/s"))
    );
    assert_eq!(
        state_dir_of(None, Some(Path::new("/h"))),
        Some(PathBuf::from("/h/.local/state"))
    );
    assert_eq!(
        state_dir_of(Some(Path::new("")), Some(Path::new("/h"))),
        Some(PathBuf::from("/h/.local/state")),
        "an empty value names nothing"
    );
    assert_eq!(state_dir_of(None, None), None);
}

/// What:
///  A named runtime folder is used as it is,
///  and an account that names none gets a folder of its own under its home.
/// Why:
///   A container and a service's own child set no `XDG_RUNTIME_DIR`,
///  and a commit must land there as it does on a machine with a login session.
#[test]
fn a_command_with_no_runtime_directory_gets_one_under_its_home() {
    assert_eq!(
        runtime_directory(
            Some(Path::new("/run/user/1000")),
            Some(Path::new(control_home("a", "")))
        ),
        Some(PathBuf::from("/run/user/1000"))
    );
    assert_eq!(
        runtime_directory(None, Some(Path::new(control_home("a", "")))),
        Some(PathBuf::from(format!(
            "{}/{FALLBACK_FOLDER}",
            control_home("a", "")
        )))
    );
    assert_eq!(
        runtime_directory(Some(Path::new("")), Some(Path::new(control_home("a", "")))),
        Some(PathBuf::from(format!(
            "{}/{FALLBACK_FOLDER}",
            control_home("a", "")
        ))),
        "an empty value names nothing"
    );
    // Neither a named folder nor a home: nowhere of its own, said plainly rather than guessed.
    assert_eq!(
        runtime_directory(None, None),
        None,
        "an account with nowhere of its own names no folder"
    );
}

/// What:
///  The socket of the fallback fits one socket address,
///  which is what lets a commit land in a container.
/// Why:
///   The kernel refuses a path name past `SOCKET_ADDRESS_BYTES`,
///  and no wrapper setting raises it,
///  so the folder the stand-in names must be short enough for the longest instance name this program writes.
#[test]
fn the_fallback_folder_leaves_room_for_a_socket_name() {
    // A stand-in home as short as a common one; this control is about socket name length, not files.
    let folder: PathBuf =
        runtime_directory(None, Some(Path::new("/srv/a"))).expect("a folder");
    let instance: String = "0123456789abcdef0123456789abcdef".to_string();
    assert_eq!(
        instance.len(),
        crate::the_programs_a_machine_start_runs_and_the_dataset_it_reads::naming_the_commit_service_of_each_worktree_from_its_git_folder::the_name_a_worktrees_service_instance_answers_to::INSTANCE_LENGTH,
        "the instance is the one this program writes"
    );
    let socket: PathBuf = socket_path(folder.as_path(), instance.as_str());
    assert!(
        socket.as_os_str().len() < crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_socket_paths_and_unit_names_of_one_service_instance::service_instance::SOCKET_ADDRESS_BYTES,
        "{}",
        socket.display()
    );
}

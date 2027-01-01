//! Controls of the runtime folder read from the address a service listens at.

use super::*;

/// A socket in the socket folder names the folder above that one,
/// whatever this session's own runtime folder is.
#[test]
fn a_socket_in_the_socket_folder_names_the_folder_above_it() {
    let runtime: PathBuf = PathBuf::from("/fixture/runtime");
    let socket: PathBuf = runtime.join(SOCKET_DIRECTORY).join("instance.socket");
    assert_eq!(
        runtime_folder_of_a_service_address(&Bind::Path(socket)),
        Some(runtime)
    );
}

/// An address that names no socket folder leaves the answer to the session.
#[test]
fn an_address_outside_the_socket_folder_leaves_the_answer_to_the_session() {
    let session: Option<PathBuf> = runtime_directory_of_this_session();
    for address in [
        Bind::Path(PathBuf::from("/fixture/elsewhere/instance.socket")),
        Bind::Path(PathBuf::from("instance.socket")),
        Bind::Abstract(String::from("fixture-name")),
        Bind::Inherited,
    ] {
        assert_eq!(
            runtime_folder_of_a_service_address(&address),
            session,
            "{address:?}"
        );
    }
}

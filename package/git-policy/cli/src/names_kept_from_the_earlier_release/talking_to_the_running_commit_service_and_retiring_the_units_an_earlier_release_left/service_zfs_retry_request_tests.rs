//! A retry must finish sending before the listener even accepts the connection.
//! A service that never welcomes the client or does not exist leaves the command free to continue.

use super::{
    Bind,
    ClientMessage,
    encode_client,
    send_to,
};
use std::io::Read;
use std::os::linux::net::SocketAddrExt;
use std::os::unix::net::{
    SocketAddr,
    UnixListener,
};
use std::path::PathBuf;

#[test]
fn no_accept_greeting_or_answer_is_needed_and_an_absent_service_is_harmless() {
    let name = format!("git-retry-silent-listener-{}", std::process::id());
    let address =
        SocketAddr::from_abstract_name(name.as_bytes()).expect("a short private socket name");
    let binding = Bind::Abstract(name);
    let git_dir = PathBuf::from("/private worktree/.git");
    let attempt = String::from("123.1");
    let claim = String::from("one quoted \"claim\"\n");
    assert!(!send_to(&binding, &git_dir, attempt.clone(), claim.clone()));
    let listener = UnixListener::bind_addr(&address).expect("open the worktree's own socket");
    assert!(send_to(&binding, &git_dir, attempt.clone(), claim.clone()));
    listener
        .set_nonblocking(true)
        .expect("the connection must be waiting already");
    let (mut accepted, _) = listener.accept().expect("the retry is in the queue");
    let mut actual = String::new();
    accepted
        .read_to_string(&mut actual)
        .expect("read through the closed end");
    let message = ClientMessage::RetryZfs {
        git_dir,
        attempt,
        claim,
    };
    assert_eq!(actual, format!("{}\n", encode_client(&message)));
    assert_eq!(actual.lines().count(), 1);
}

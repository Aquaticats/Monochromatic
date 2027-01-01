//! What:
//!  Controls of the facts a killed-service failure prints:
//! the service log,
//! the journal,
//! the index lock,
//! and the process that holds the abstract socket.
//! Why:
//!  A failure of a killed-service control must carry the service's own words and the holder of its address,
//!  so the next red round names its cause without a second run.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const facts = failureFacts(root, repo, name); expect(facts).toContain('holds_abstract_socket=true')
//! ```

use super::*;
use std::os::linux::net::SocketAddrExt;
use std::os::unix::net::{
    SocketAddr,
    UnixListener,
};

/// What:
///  A failure's facts name the process that holds the abstract socket.
/// Why:
///  The seventh column of `/proc/net/unix` is the inode and the last is the name;
/// reading the last column as an inode found no holder.
#[test]
fn a_process_holding_the_name_is_named_in_failure_facts() {
    let name: String = format!(
        "cli-git-service-log-holder-{}-{}",
        std::process::id(),
        line!()
    );
    let socket: SocketAddr =
        SocketAddr::from_abstract_name(name.as_bytes()).expect("an abstract name");
    let _held: UnixListener = UnixListener::bind_addr(&socket).expect("the name is held");
    let fixture: crate::support_fixture_service::Fixture =
        crate::support_fixture_directories::fixture("service-log-holder");
    let facts: String = failure_facts(
        fixture.root.as_path(),
        fixture.root.join("repo").as_path(),
        name.as_str(),
    );
    let own: String = format!("pid {}:", std::process::id());
    assert!(
        facts.contains(own.as_str()) && facts.contains("holds_abstract_socket=true"),
        "the holder is named in the facts:\n{facts}"
    );
}

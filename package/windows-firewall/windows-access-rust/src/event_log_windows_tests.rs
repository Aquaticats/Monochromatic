//! Controls for reading and watching Security log event 5157 on a real Windows machine.

/// Everything in the file under test,
/// its private names included.
use super::*;

/// `set_refused_connections_recorded` switches on the 5157 failure audit the test needs.
use crate::audit_windows::set_refused_connections_recorded;
/// `firewall_rule_from_windows_rule` turns the exact rule into a firewall rule.
use crate::firewall_rule::firewall_rule_from_windows_rule;
/// `add_firewall_rule`,
/// `apply_firewall_changes` and `firewall_rules` add and clean up the block rule.
use crate::firewall_windows::{
    add_firewall_rule,
    apply_firewall_changes,
    firewall_rules,
};
/// `plain_path_text` fixes any verbatim prefix from the process image path.
use crate::path_text::plain_path_text;
/// `ConnectionProtocol` names the transport of the refused connection.
use crate::refused_connection::ConnectionProtocol;
/// `TcpStream` makes the outbound connection a block rule is meant to refuse.
use std::net::{
    SocketAddr,
    TcpStream,
};
/// `Duration` and `Instant` bound the wait for the refusal event.
use std::time::{
    Duration,
    Instant,
};
/// `wfwc_rule_core` holds the exact rule value that blocks this test executable.
use wfwc_rule_core::{
    Action,
    Direction,
    Networks,
    Protocol,
    WindowsPath,
    WindowsRule,
};

/// `WATCH_DEADLINE` is how long the test waits for its refusal event to reach the log.
const WATCH_DEADLINE: Duration = Duration::from_secs(20);
/// `WATCH_SLICE` is how long each wait for new events lasts.
const WATCH_SLICE: Duration = Duration::from_millis(500);
/// `RECENT_WINDOW` looks back far enough to include the refusal just made.
const RECENT_WINDOW: Duration = Duration::from_secs(3600);
/// `RECENT_LIMIT` bounds how many recent entries the test reads.
const RECENT_LIMIT: usize = 200;
/// `CONNECT_TIMEOUT` bounds the refused connection attempt.
const CONNECT_TIMEOUT: Duration = Duration::from_millis(500);
/// `REFUSED_REMOTE_PORT` is the TCP port the test connects to and expects in the event.
const REFUSED_REMOTE_PORT: u16 = 81;
/// `REFUSED_REMOTE_ADDRESS` is the documentation address the test tries to reach.
const REFUSED_REMOTE_ADDRESS: [u8; 4] = [192, 0, 2, 1];

/// The system tests serialise their audit and firewall changes through this lock.
fn system_lock() -> std::sync::MutexGuard<'static, ()> {
    return crate::SYSTEM_TEST_LOCK
        .lock()
        .unwrap_or_else(|poisoned| return poisoned.into_inner());
}

/// Restores the original audit setting when the test ends or panics.
struct AuditRestore {
    /// Whether refusals were recorded before the test changed the policy.
    original: bool,
}

impl Drop for AuditRestore {
    fn drop(&mut self) {
        // Drop cannot return an error; the restore result is held and ignored.
        let _result = set_refused_connections_recorded(self.original);
    }
}

/// Blocks outbound TCP from this executable and deletes that rule on drop.
struct RuleCleanup {
    /// The block rule the test added.
    rule: crate::firewall_rule::FirewallRule,
}

impl Drop for RuleCleanup {
    fn drop(&mut self) {
        // Rules are matched by their unique name as Windows reads them,
        // so a normalized property value cannot stop the guard from removing them.
        let Ok(present) = firewall_rules() else {
            return;
        };
        let remaining: Vec<crate::firewall_rule::FirewallRule> = present
            .into_iter()
            .filter(|candidate| return candidate.name == self.rule.name)
            .collect();
        if !remaining.is_empty() {
            let _removed = apply_firewall_changes(&[], &remaining);
        }
    }
}

/// A refused outbound connection is read from recent events and from a started watch.
#[test]
fn refused_connection_is_read_recently_and_from_a_watch() {
    let _guard = system_lock();
    let original = crate::audit_windows::refused_connections_recorded()
        .expect("reading the original audit flag");
    let _audit = AuditRestore {
        original,
    };
    set_refused_connections_recorded(true).expect("switching refusal recording on");
    let executable = std::env::current_exe().expect("this test's executable path");
    let executable_text = plain_path_text(&executable.to_string_lossy());
    let name = format!("wfwc-build4-refusal-{}", crate::com::next_counter());
    let wanted: WindowsRule = WindowsRule {
        name: name.clone(),
        direction: Direction::Outgoing,
        program: Some(WindowsPath::new(&executable_text)),
        action: Action::Block,
        protocol: Protocol::Tcp,
        local_port: None,
        remote_port: Some(REFUSED_REMOTE_PORT),
        address: None,
        networks: Networks::ALL,
    };
    let rule = firewall_rule_from_windows_rule(&wanted, "");
    add_firewall_rule(&rule).expect("adding the block rule");
    let _cleanup = RuleCleanup {
        rule,
    };
    let watch = RefusedConnectionWatch::start().expect("starting the refusal watch");
    let remote = SocketAddr::from((REFUSED_REMOTE_ADDRESS, REFUSED_REMOTE_PORT));
    let _attempt = TcpStream::connect_timeout(&remote, CONNECT_TIMEOUT);
    let deadline = Instant::now() + WATCH_DEADLINE;
    let mut matched = Vec::new();
    while Instant::now() < deadline && matched.is_empty() {
        let batch = watch
            .next_refused_connections(WATCH_SLICE)
            .expect("reading new refused connections");
        for connection in batch {
            if connection.program.eq_ignore_ascii_case(&executable_text) {
                matched.push(connection);
            }
        }
    }
    let found = matched
        .first()
        .expect("the watch reported the refused connection");
    assert_eq!(found.direction, Direction::Outgoing);
    assert_eq!(found.protocol, ConnectionProtocol::Tcp);
    assert_eq!(found.remote_port, REFUSED_REMOTE_PORT);
    assert_eq!(found.remote_address, "192.0.2.1");
    assert!(found.local_port > 0);
    assert!(!found.time.is_empty());
    let recent = recent_refused_connections(RECENT_WINDOW, RECENT_LIMIT)
        .expect("reading recent refused connections");
    assert!(
        recent.iter().any(|connection| {
            return connection.program.eq_ignore_ascii_case(&executable_text)
                && connection.remote_port == REFUSED_REMOTE_PORT;
        }),
        "refusal missing from recent events"
    );
}

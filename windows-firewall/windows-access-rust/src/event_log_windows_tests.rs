//! Controls for reading and watching Security log event 5157 on a real Windows machine.

/// What:
///     `use super::*;` pulls every name of `event_log_windows.rs` into this test module,
///     including `RefusedConnectionWatch` and `recent_refused_connections`,
///     and any private helper.
/// Why:
///     The test below reads and watches the real Security log through those two names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as eventLogWindows from './event_log_windows.ts';
/// ```
use super::*;

/// What:
///     `crate::audit_windows::set_refused_connections_recorded` switches the Filtering Platform
///     connection failure audit on or off.
/// Why:
///     Security event 5157 is logged only while that audit is on,
///     so the test switches it on and restores the original value afterwards.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { setRefusedConnectionsRecorded } from './audit_windows.ts';
/// ```
use crate::audit_windows::set_refused_connections_recorded;
/// What:
///     `crate::firewall_rule::firewall_rule_from_windows_rule` turns one exact `WindowsRule`
///     into the plain firewall rule Windows stores.
/// Why:
///     The test builds an exact block rule and hands its plain form to `add_firewall_rule`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { firewallRuleFromWindowsRule } from './firewall_rule.ts';
/// ```
use crate::firewall_rule::firewall_rule_from_windows_rule;
/// What:
///     The firewall functions `add_firewall_rule`,
///     `apply_firewall_changes` and `firewall_rules` add a rule,
///     remove rules in a batch and read every rule.
/// Why:
///     The test adds its block rule,
///     lists the rules to find it again for cleanup and removes it through one batch call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { addFirewallRule, applyFirewallChanges, firewallRules } from './firewall_windows.ts';
/// ```
use crate::firewall_windows::{
    add_firewall_rule,
    apply_firewall_changes,
    firewall_rules,
};
/// What:
///     `crate::path_text::plain_path_text` strips any `\\?\` verbatim prefix from a Windows path.
/// Why:
///     Event 5157 names the program by its plain path,
///     while the test process path may carry the verbatim prefix.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { plainPathText } from './path_text.ts';
/// ```
use crate::path_text::plain_path_text;
/// What:
///     `crate::refused_connection::ConnectionProtocol` names the transport of a refused connection.
/// Why:
///     The test checks that its refused TCP attempt is reported as `ConnectionProtocol::Tcp`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ConnectionProtocol } from './refused_connection.ts';
/// ```
use crate::refused_connection::ConnectionProtocol;
/// What:
///     `std::net::{ SocketAddr, TcpStream }` are the standard library's socket address and TCP client:
///     `SocketAddr` is a port plus address,
///     and `TcpStream` makes one outbound TCP connection.
/// Why:
///     The test opens a TCP connection the block rule must refuse;
///     the standard library's `TcpListener` is not used because the probe is the client side.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import net from 'node:net';
/// ```
use std::net::{
    SocketAddr,
    TcpStream,
};
/// What:
///     `std::time::{ Duration, Instant }` are the standard library's time span and clock reading:
///     `Duration` is a length of time (its sibling `SystemTime` is a wall-clock instant),
///     and `Instant` is a monotonic clock point for measuring a wait.
/// Why:
///     The test bounds its wait for the refusal event with a deadline and reads each short slice.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `Date.now()` and millisecond numbers.
/// ```
use std::time::{
    Duration,
    Instant,
};
/// What:
///     `wfwc_rule_core` holds the exact rule values the test fills in:
///     `Action`,
///     `Direction`,
///     `Networks` and `Protocol` are the rule enums,
///     `WindowsPath` is the exact program path
///     and `WindowsRule` is the rule itself.
/// Why:
///     The block rule is written once as an exact rule and then translated to its Windows form.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Action, Direction, Networks, Protocol, WindowsPath, WindowsRule } from 'wfwc-rule-core';
/// ```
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
        // `self.original` copies the stored `bool` out of the guard.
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
        // What:     `let Ok(present) = firewall_rules() else { return; }` runs the read;
        //           the `let ... else` block returns early when the read failed (`Err`),
        //           otherwise `present` holds the rule list.
        // Why:      A destructor cannot report a failure, so a failed read leaves the rule for the next run.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let present;
        // try { present = firewallRules(); } catch { return; }
        // ```
        let Ok(present) = firewall_rules() else {
            return;
        };
        // What:     `.into_iter()` takes ownership of the rule list;
        //           `.filter(|candidate| return candidate.name == self.rule.name)` keeps the rules with this name;
        //           `.collect()` gathers them into the `Vec<FirewallRule>` the annotation names.
        // Why:      Only the rule this test added is removed, never another rule of the same name from elsewhere.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const remaining = present.filter((candidate) => candidate.name === this.rule.name);
        // ```
        let remaining: Vec<crate::firewall_rule::FirewallRule> = present
            .into_iter()
            .filter(|candidate| return candidate.name == self.rule.name)
            .collect();
        if !remaining.is_empty() {
            // `&[]` passes an empty add list, and `&remaining` lends the rules to remove.
            let _removed = apply_firewall_changes(&[], &remaining);
        }
    }
}

/// A refused outbound connection is read from recent events and from a started watch.
#[test]
fn refused_connection_is_read_recently_and_from_a_watch() {
    // `let _guard = system_lock()` holds the shared test lock until this function ends;
    // the leading `_` marks the guard as unused but still bound.
    let _guard = system_lock();
    // `.expect("...")` unwraps the `Result`, panicking with the message on failure.
    let original = crate::audit_windows::refused_connections_recorded()
        .expect("reading the original audit flag");
    // `AuditRestore { original }` moves the original value into the guard that restores it on drop.
    let _audit = AuditRestore {
        original,
    };
    set_refused_connections_recorded(true).expect("switching refusal recording on");
    let executable = std::env::current_exe().expect("this test's executable path");
    // `.to_string_lossy()` renders the path as text with any non-Unicode replaced;
    // `&...` lends that temporary text to `plain_path_text`, which returns an owned `String`.
    let executable_text = plain_path_text(&executable.to_string_lossy());
    // `format!("...{}", ...)` builds the unique rule name from the process-wide counter.
    let name = format!("wfwc-build4-refusal-{}", crate::com::next_counter());
    // `name.clone()` keeps `name` usable after the rule takes its own copy;
    // `Some(...)` wraps the program path and the one remote port.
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
    // `&wanted` lends the exact rule to the translator;
    // the empty text becomes the rule's description.
    let rule = firewall_rule_from_windows_rule(&wanted, "");
    add_firewall_rule(&rule).expect("adding the block rule");
    // `RuleCleanup { rule }` moves the plain rule into the guard that removes it on drop.
    let _cleanup = RuleCleanup {
        rule,
    };
    let watch = RefusedConnectionWatch::start().expect("starting the refusal watch");
    // `SocketAddr::from((array, port))` builds the destination address from the four octets and port.
    let remote = SocketAddr::from((REFUSED_REMOTE_ADDRESS, REFUSED_REMOTE_PORT));
    // `&remote` lends the address to the connection attempt, which the block rule refuses;
    // `let _attempt = ...` ignores the connection result because any outcome is acceptable.
    let _attempt = TcpStream::connect_timeout(&remote, CONNECT_TIMEOUT);
    // `Instant::now() + WATCH_DEADLINE` adds the wait span to the current clock point.
    let deadline = Instant::now() + WATCH_DEADLINE;
    // `Vec::new()` starts the list of matched connections empty.
    let mut matched = Vec::new();
    while Instant::now() < deadline && matched.is_empty() {
        // `.next_refused_connections(WATCH_SLICE)` waits one slice for new events
        // and returns a list of them; `.expect("...")` unwraps it.
        let batch = watch
            .next_refused_connections(WATCH_SLICE)
            .expect("reading new refused connections");
        for connection in batch {
            // `.eq_ignore_ascii_case(&executable_text)` compares the program paths without letter case;
            // `&executable_text` lends the text for the comparison.
            if connection.program.eq_ignore_ascii_case(&executable_text) {
                matched.push(connection);
            }
        }
    }
    // `.first()` borrows the first match as an `Option`;
    // `.expect("...")` unwraps it into a reference.
    let found = matched
        .first()
        .expect("the watch reported the refused connection");
    assert_eq!(found.direction, Direction::Outgoing);
    assert_eq!(found.protocol, ConnectionProtocol::Tcp);
    assert_eq!(found.remote_port, REFUSED_REMOTE_PORT);
    assert_eq!(found.remote_address, "192.0.2.1");
    assert!(found.local_port > 0);
    // `.is_empty()` checks the event time text was filled in.
    assert!(!found.time.is_empty());
    let recent = recent_refused_connections(RECENT_WINDOW, RECENT_LIMIT)
        .expect("reading recent refused connections");
    // `.iter().any(|connection| { ... })` walks the recent list;
    // the closure checks one connection's program and remote port.
    assert!(
        recent.iter().any(|connection| {
            return connection.program.eq_ignore_ascii_case(&executable_text)
                && connection.remote_port == REFUSED_REMOTE_PORT;
        }),
        "refusal missing from recent events"
    );
}

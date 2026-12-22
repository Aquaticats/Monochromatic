//! Controls for refused connection counting,
//! hiding and the undecided queue.

/// Everything in the file under test,
/// its private names included.
use super::*;
/// What:
///     `wfwc_rule_core::{ Action, Expiry, PortProtocol, Rule, Target }` build stored answers in the tests.
/// Why:
///     The tests check which answers hide refusals and which answers end.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Action, Expiry, PortProtocol, Rule, Target } from 'wfwc_rule_core';
/// ```
use crate::data::ServiceData;
use wfwc_rule_core::{
    Action,
    Expiry,
    PortProtocol,
    Rule,
    Target,
};

/// Builds one refused outgoing connection.
fn refused_outgoing(
    program: &str,
    port: u16,
    time: &str,
) -> RefusedConnection {
    return RefusedConnection {
        time: time.to_string(),
        program: program.to_string(),
        direction: wfwc_rule_core::Direction::Outgoing,
        local_port: 50000,
        remote_port: port,
        protocol: ConnectionProtocol::Tcp,
        remote_address: "203.0.113.5".to_string(),
    };
}

/// Builds one refused incoming connection on a local port.
fn refused_incoming(
    program: &str,
    local_port: u16,
) -> RefusedConnection {
    return RefusedConnection {
        time: "2026-12-22T10:00:00Z".to_string(),
        program: program.to_string(),
        direction: wfwc_rule_core::Direction::Incoming,
        local_port,
        remote_port: 50000,
        protocol: ConnectionProtocol::Udp,
        remote_address: "192.168.1.9".to_string(),
    };
}

/// A hammering program is one stopped entry with a growing count and one queued question.
#[test]
fn hammering_program_is_one_entry_and_one_question() {
    let mut core: ServiceCore = ServiceCore::new(ServiceData::new());
    for _ in 0..5 {
        let outcome: RefusalOutcome = core.record_refusal(
            &refused_outgoing(r"C:\Apps\ace.exe", 443, "2026-12-22T10:00:00Z"),
            "2026-12-22",
            100,
            1,
        );
        assert_ne!(outcome, RefusalOutcome::Explained);
    }
    assert_eq!(core.data.stopped.entries.len(), 1);
    assert_eq!(core.data.stopped.entries[0].refused_count, 5);
    assert_eq!(core.undecided.len(), 1);
    assert_eq!(
        core.record_refusal(
            &refused_outgoing(r"C:\Apps\ace.exe", 443, "2026-12-22T10:00:01Z"),
            "2026-12-22",
            101,
            1,
        ),
        RefusalOutcome::Known
    );
}

/// The same program on another port is a separate stopped entry.
#[test]
fn different_port_makes_a_separate_entry() {
    let mut core: ServiceCore = ServiceCore::new(ServiceData::new());
    core.record_refusal(
        &refused_outgoing(r"C:\Apps\ace.exe", 80, "2026-12-22T10:00:00Z"),
        "2026-12-22",
        100,
        1,
    );
    core.record_refusal(
        &refused_outgoing(r"C:\Apps\ace.exe", 443, "2026-12-22T10:00:00Z"),
        "2026-12-22",
        100,
        1,
    );
    assert_eq!(core.data.stopped.entries.len(), 2);
}

/// An outgoing refusal covered by a stored program answer is hidden.
#[test]
fn stored_program_answer_hides_refusal() {
    let mut data: ServiceData = ServiceData::new();
    data.rules.push(Rule::new(
        "a1",
        Action::Block,
        Target::Program {
            path: wfwc_rule_core::WindowsPath::new(r"C:\Apps\ace.exe"),
            signer: None,
            limit: None,
        },
        Expiry::Forever,
    ));
    let mut core: ServiceCore = ServiceCore::new(data);
    let outcome: RefusalOutcome = core.record_refusal(
        &refused_outgoing(r"C:\Apps\ace.exe", 443, "2026-12-22T10:00:00Z"),
        "2026-12-22",
        100,
        1,
    );
    assert_eq!(outcome, RefusalOutcome::Explained);
    assert!(core.data.stopped.entries.is_empty());
    assert!(core.undecided.is_empty());
}

/// An incoming refusal on a port answer with the same protocol is hidden,
/// while another protocol is not.
#[test]
fn port_answer_hides_matching_protocol_only() {
    let mut data: ServiceData = ServiceData::new();
    data.rules.push(Rule::new(
        "p1",
        Action::Allow,
        Target::Port {
            port: 25565,
            protocol: PortProtocol::Udp,
        },
        Expiry::Forever,
    ));
    let mut core: ServiceCore = ServiceCore::new(data);
    assert_eq!(
        core.record_refusal(
            &refused_incoming(r"C:\Apps\server.exe", 25565),
            "2026-12-22",
            100,
            1,
        ),
        RefusalOutcome::Explained
    );
    let tcp: RefusedConnection = RefusedConnection {
        protocol: ConnectionProtocol::Tcp,
        ..refused_incoming(r"C:\Apps\server.exe", 25565)
    };
    assert_eq!(
        core.record_refusal(&tcp, "2026-12-22", 100, 1),
        RefusalOutcome::Queued
    );
}

/// Adding an answer removes its stopped entry and queued question.
#[test]
fn adding_answer_prunes_listed_refusal() {
    let mut core: ServiceCore = ServiceCore::new(ServiceData::new());
    core.record_refusal(
        &refused_outgoing(r"C:\Apps\ace.exe", 443, "2026-12-22T10:00:00Z"),
        "2026-12-22",
        100,
        1,
    );
    core.data.rules.push(Rule::new(
        "a1",
        Action::Block,
        Target::Program {
            path: wfwc_rule_core::WindowsPath::new(r"C:\Apps\ace.exe"),
            signer: None,
            limit: None,
        },
        Expiry::Forever,
    ));
    core.prune_explained(100, 1);
    assert!(core.data.stopped.entries.is_empty());
    assert!(core.undecided.is_empty());
    assert!(core.take_undecided().is_none());
}

/// A new date clears the stopped list and keeps only the new day's rows.
#[test]
fn date_change_clears_stopped_list() {
    let mut core: ServiceCore = ServiceCore::new(ServiceData::new());
    core.record_refusal(
        &refused_outgoing(r"C:\Apps\ace.exe", 443, "2026-12-22T10:00:00Z"),
        "2026-12-22",
        100,
        1,
    );
    core.record_refusal(
        &refused_outgoing(r"C:\Apps\ace.exe", 443, "2026-12-23T00:01:00Z"),
        "2026-12-23",
        200,
        1,
    );
    assert_eq!(core.data.stopped.day, "2026-12-23");
    assert_eq!(core.data.stopped.entries.len(), 1);
    assert_eq!(core.data.stopped.entries[0].refused_count, 1);
}

/// Taking an undecided event removes it from the queue.
#[test]
fn take_undecided_returns_and_removes() {
    let mut core: ServiceCore = ServiceCore::new(ServiceData::new());
    core.record_refusal(
        &refused_outgoing(r"C:\Apps\ace.exe", 443, "2026-12-22T10:00:00Z"),
        "2026-12-22",
        100,
        1,
    );
    let event: UndecidedEvent = core.take_undecided().expect("one event was queued");
    assert_eq!(event.port, 443);
    assert!(core.take_undecided().is_none());
}

/// Ended answers are removed while lasting ones stay.
#[test]
fn ended_answers_are_removed() {
    let mut data: ServiceData = ServiceData::new();
    data.rules.push(Rule::new(
        "at",
        Action::Allow,
        Target::Port {
            port: 80,
            protocol: PortProtocol::Tcp,
        },
        Expiry::At {
            unix_seconds: 100,
        },
    ));
    data.rules.push(Rule::new(
        "boot",
        Action::Allow,
        Target::Port {
            port: 81,
            protocol: PortProtocol::Tcp,
        },
        Expiry::UntilRestart {
            boot_id: 1,
        },
    ));
    data.rules.push(Rule::new(
        "forever",
        Action::Allow,
        Target::Port {
            port: 82,
            protocol: PortProtocol::Tcp,
        },
        Expiry::Forever,
    ));
    let mut core: ServiceCore = ServiceCore::new(data);
    assert!(remove_ended_rules(&mut core, 100, 2));
    assert_eq!(core.data.rules.len(), 1);
    assert_eq!(core.data.rules[0].id, "forever");
}

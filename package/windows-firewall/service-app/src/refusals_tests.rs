//! Controls for refused connection counting,
//! hiding and the undecided queue.

/// What:
///     `super::*` brings the refusal helpers and `ServiceCore` methods of `refusals.rs`
///     into this test file,
///     private names included.
/// Why:
///     The controls record refusals on the core and check the stopped list,
///     explained refusals and open question they produce.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as refusals from './refusals.ts';
/// ```
use super::*;
/// What:
///     `ServiceData` is the stored service state record with the stopped list and undecided queue.
/// Why:
///     The controls start a `ServiceData` with answers and record refusals on a core built from it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ServiceData } from './data.ts';
/// ```
use crate::data::ServiceData;
/// What:
///     `Action` is allow or block,
///     `Expiry` when an answer ends,
///     `Limit` an answer's port or
///     address restriction,
///     `PortProtocol` a port's protocol,
///     `Rule` one stored answer
///     and `Target` what an answer covers.
/// Why:
///     The controls build answers with a `Limit` on a port or address
///     to check which answers hide refusals and which answers end.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Action, Expiry, Limit, PortProtocol, Rule, Target } from 'wfwc_rule_core';
/// ```
use wfwc_rule_core::{
    Action,
    Expiry,
    Limit,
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
        local_address: "10.0.2.15".to_string(),
        filter_origin: None,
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
        local_address: "10.0.2.15".to_string(),
        filter_origin: None,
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
    assert!(core.open_question.is_some());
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
    assert!(core.open_question.is_none());
}

/// An incoming refusal on a port answer with the same protocol is hidden,
/// while another protocol is not.
#[test]
fn port_answer_hides_matching_protocol_only() {
    let mut data: ServiceData = ServiceData::new();
    data.rules.push(Rule::new(
        "p1",
        Action::Block,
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
        RefusalOutcome::Known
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
    assert!(core.open_question.is_none());
    assert!(core.close_question().is_none());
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

/// Closing the open question clears it and lets the next one arise.
#[test]
fn close_question_clears_open_question() {
    let mut core: ServiceCore = ServiceCore::new(ServiceData::new());
    core.record_refusal(
        &refused_outgoing(r"C:\Apps\ace.exe", 443, "2026-12-22T10:00:00Z"),
        "2026-12-22",
        100,
        1,
    );
    let event: UndecidedEvent = core.close_question().expect("one event was open");
    assert_eq!(event.port, 443);
    assert!(core.close_question().is_none());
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

/// An older log entry does not overwrite the newest time and address of a stopped row.
#[test]
fn older_refusal_does_not_overwrite_newer_time() {
    let mut core: ServiceCore = ServiceCore::new(ServiceData::new());
    core.record_refusal(
        &refused_outgoing(r"C:\Apps\ace.exe", 443, "2026-12-22T10:00:30Z"),
        "2026-12-22",
        100,
        1,
    );
    let mut older: RefusedConnection =
        refused_outgoing(r"C:\Apps\ace.exe", 443, "2026-12-22T10:00:00Z");
    older.remote_address = "198.51.100.1".to_string();
    core.record_refusal(&older, "2026-12-22", 100, 1);
    let row = &core.data.stopped.entries[0];
    assert_eq!(row.last_time, "2026-12-22T10:00:30Z");
    assert_eq!(row.remote_address, "203.0.113.5");
    assert_eq!(row.refused_count, 2);
}

/// An ALLOW answer does not explain a refusal;
/// only one of our BLOCK answers does.
#[test]
fn allowed_program_does_not_hide_refusal() {
    let mut data: ServiceData = ServiceData::new();
    data.rules.push(Rule::new(
        "a1",
        Action::Allow,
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
    assert_ne!(outcome, RefusalOutcome::Explained);
    assert_eq!(core.data.stopped.entries.len(), 1);
}

/// A block limited to another port does not explain a refusal on this port.
#[test]
fn block_on_other_port_does_not_hide_refusal() {
    /// What:
    ///     `Limit` is an answer's port or address restriction,
    ///     and `PortLimit` is the protocol
    ///     and port range one port limit covers.
    /// Why:
    ///     This control builds a block limited to another port to prove it does not hide
    ///     a refusal on this port.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// import { Limit, PortLimit } from 'wfwc_rule_core';
    /// ```
    use wfwc_rule_core::{
        Limit,
        PortLimit,
    };
    let mut data: ServiceData = ServiceData::new();
    data.rules.push(Rule::new(
        "a1",
        Action::Block,
        Target::Program {
            path: wfwc_rule_core::WindowsPath::new(r"C:\Apps\ace.exe"),
            signer: None,
            limit: Some(Limit::Port {
                port: PortLimit {
                    port: 443,
                    protocol: PortProtocol::Tcp,
                },
            }),
        },
        Expiry::Forever,
    ));
    let mut core: ServiceCore = ServiceCore::new(data);
    assert_ne!(
        core.record_refusal(
            &refused_outgoing(r"C:\Apps\ace.exe", 80, "2026-12-22T10:00:00Z"),
            "2026-12-22",
            100,
            1,
        ),
        RefusalOutcome::Explained
    );
    assert_eq!(
        core.record_refusal(
            &refused_outgoing(r"C:\Apps\ace.exe", 443, "2026-12-22T10:00:01Z"),
            "2026-12-22",
            101,
            1,
        ),
        RefusalOutcome::Explained
    );
}

/// Many incoming ports knocked by one visitor are one entry with a number of ports.
#[test]
fn many_incoming_ports_of_one_program_are_one_entry() {
    let mut core: ServiceCore = ServiceCore::new(ServiceData::new());
    for port in 1..=3000u16 {
        let mut connection = refused_incoming(r"C:\Apps\server.exe", port);
        connection.protocol = ConnectionProtocol::Tcp;
        core.record_refusal(&connection, "2026-12-22", 100, 1);
    }
    assert_eq!(core.data.stopped.entries.len(), 1);
    assert_eq!(core.data.stopped.entries[0].ports.len(), 16);
    assert!(core.data.stopped.entries[0].ports_truncated);
}

/// The stopped list stops adding entries at its limit and reports how many were left out.
#[test]
fn stopped_list_limit_reports_left_out() {
    let mut core: ServiceCore = ServiceCore::new(ServiceData::new());
    let limit: usize = crate::refusals::MAX_STOPPED_ENTRIES;
    for index in 0..(limit + 25) {
        let port: u16 = 10000u16.saturating_add(index as u16);
        core.record_refusal(
            &refused_outgoing(r"C:\Apps\many.exe", port, "2026-12-22T10:00:00Z"),
            "2026-12-22",
            100,
            1,
        );
    }
    assert_eq!(core.data.stopped.entries.len(), limit);
    let view: wfwc_service_messages::StoppedView = core.stopped_view(100, 1);
    assert_eq!(view.left_out_count, 25);
}

/// svchost.exe is never asked about in a pop-up question.
#[test]
fn svchost_is_not_asked() {
    let mut core: ServiceCore = ServiceCore::new(ServiceData::new());
    let outcome: RefusalOutcome = core.record_refusal(
        &refused_outgoing(
            r"C:\Windows\System32\svchost.exe",
            443,
            "2026-12-22T10:00:00Z",
        ),
        "2026-12-22",
        100,
        1,
    );
    assert_ne!(outcome, RefusalOutcome::Queued);
    assert!(core.open_question.is_none());
}

/// While one question is open,
/// another program is not asked.
#[test]
fn one_open_question_at_a_time() {
    let mut core: ServiceCore = ServiceCore::new(ServiceData::new());
    assert_eq!(
        core.record_refusal(
            &refused_outgoing(r"C:\Apps\ace.exe", 443, "2026-12-22T10:00:00Z"),
            "2026-12-22",
            100,
            1,
        ),
        RefusalOutcome::Queued
    );
    let second: RefusalOutcome = core.record_refusal(
        &refused_outgoing(r"C:\Apps\beta.exe", 80, "2026-12-22T10:00:01Z"),
        "2026-12-22",
        101,
        1,
    );
    assert_eq!(second, RefusalOutcome::Known);
    assert!(core.open_question.is_some());
}

/// Two ports in turn stay two distinct ports,
/// not one count growing twice.
#[test]
fn two_ports_in_turn_keep_both_distinct_ports() {
    let mut core: ServiceCore = ServiceCore::new(ServiceData::new());
    for port in [80u16, 443u16, 80u16, 443u16] {
        let mut connection = refused_incoming(r"C:\Apps\server.exe", port);
        connection.protocol = ConnectionProtocol::Tcp;
        core.record_refusal(&connection, "2026-12-22", 100, 1);
    }
    let row = &core.data.stopped.entries[0];
    assert_eq!(row.ports.len(), 2);
    assert!(!row.ports_truncated);
}

/// An allowed program answer that is refused anyway is listed but opens no question.
#[test]
fn allowed_answer_refusal_is_listed_without_question() {
    let mut data: ServiceData = ServiceData::new();
    data.rules.push(Rule::new(
        "a1",
        Action::Allow,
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
    assert_ne!(outcome, RefusalOutcome::Explained);
    assert_eq!(core.data.stopped.entries.len(), 1);
    assert!(core.open_question.is_none());
}

/// A visitor refusal never opens a question.
#[test]
fn incoming_refusal_opens_no_question() {
    let mut core: ServiceCore = ServiceCore::new(ServiceData::new());
    let outcome: RefusalOutcome = core.record_refusal(
        &refused_incoming(r"C:\Apps\server.exe", 25565),
        "2026-12-22",
        100,
        1,
    );
    assert_ne!(outcome, RefusalOutcome::Queued);
    assert!(core.open_question.is_none());
}

/// An unlimited block of a program explains a refused visitor to that program.
#[test]
fn incoming_refusal_to_unlimited_blocked_program_is_explained() {
    let mut data: ServiceData = ServiceData::new();
    data.rules.push(Rule::new(
        "a1",
        Action::Block,
        Target::Program {
            path: wfwc_rule_core::WindowsPath::new(r"C:\Apps\server.exe"),
            signer: None,
            limit: None,
        },
        Expiry::Forever,
    ));
    let mut core: ServiceCore = ServiceCore::new(data);
    let outcome: RefusalOutcome = core.record_refusal(
        &refused_incoming(r"C:\Apps\server.exe", 25565),
        "2026-12-22",
        100,
        1,
    );
    assert_eq!(outcome, RefusalOutcome::Explained);
    assert!(core.data.stopped.entries.is_empty());
    assert!(core.open_question.is_none());
}

/// A limited block does not explain a refused visitor because it only stops outgoing traffic.
#[test]
fn incoming_refusal_to_limited_blocked_program_is_not_explained() {
    let mut data: ServiceData = ServiceData::new();
    data.rules.push(Rule::new(
        "a1",
        Action::Block,
        Target::Program {
            path: wfwc_rule_core::WindowsPath::new(r"C:\Apps\server.exe"),
            signer: None,
            limit: Some(Limit::Address {
                address: "203.0.113.5".to_string(),
            }),
        },
        Expiry::Forever,
    ));
    let mut core: ServiceCore = ServiceCore::new(data);
    let outcome: RefusalOutcome = core.record_refusal(
        &refused_incoming(r"C:\Apps\server.exe", 25565),
        "2026-12-22",
        100,
        1,
    );
    assert_ne!(outcome, RefusalOutcome::Explained);
}

/// Builds one parsed block rule for the refusal-list controls.
fn registry_block_rule(
    unique_name: &str,
    data: &str,
    managed: bool,
) -> wfwc_windows_access::BlockingRule {
    return wfwc_windows_access::firewall_registry_rule::blocking_rule_from_registry_data(
        unique_name,
        data,
        managed,
    );
}

/// Builds one outgoing refusal of `ace.exe` to port 80 with an optional event origin.
fn refused_with_origin(origin: Option<&str>) -> RefusedConnection {
    let mut connection: RefusedConnection =
        refused_outgoing(r"C:\Apps\ace.exe", 80, "2026-12-22T10:00:00Z");
    connection.filter_origin = origin.map(|text| return text.to_string());
    return connection;
}

/// A Windows rule that blocks the connection opens no question and is stored on the row.
#[test]
fn windows_rule_blocks_without_question_in_both_outbound_settings() {
    let data: &str =
        r"v2.33|Action=Block|Active=TRUE|Dir=Out|App=C:\Apps\ace.exe|Name=trial-win-block|";
    let rule = registry_block_rule("trial-win-block", data, false);
    for outbound_allows in [false, true] {
        let mut core: ServiceCore = ServiceCore::new(ServiceData::new());
        core.refusal.rules = std::sync::Arc::new(vec![rule.clone()]);
        core.refusal.context.outbound_allows_without_rule = outbound_allows;
        let outcome: RefusalOutcome = core.record_refusal(
            &refused_with_origin(Some("trial-win-block")),
            "2026-12-22",
            100,
            1,
        );
        assert_eq!(outcome, RefusalOutcome::Known);
        assert!(core.question().is_none());
        assert_eq!(core.data.stopped.entries.len(), 1);
        assert_eq!(
            core.data.stopped.entries[0].blocked_by_rule,
            Some(wfwc_service_messages::StoppingRule {
                name: "trial-win-block".to_string(),
                managed: false,
            })
        );
    }
}

/// A rule limited to another port does not keep the question away.
#[test]
fn rule_limited_to_another_port_keeps_the_question() {
    let data: &str = r"v2.33|Action=Block|Active=TRUE|Dir=Out|App=C:\Apps\ace.exe|Protocol=6|RPort=443|Name=only-443|";
    let rule = registry_block_rule("only-443", data, false);
    let mut core: ServiceCore = ServiceCore::new(ServiceData::new());
    core.refusal.rules = std::sync::Arc::new(vec![rule]);
    let outcome: RefusalOutcome =
        core.record_refusal(&refused_with_origin(Some("only-443")), "2026-12-22", 100, 1);
    assert_eq!(outcome, RefusalOutcome::Queued);
    assert!(core.question().is_some());
    assert_eq!(core.data.stopped.entries[0].blocked_by_rule, None);
}

/// A policy rule names its rule and marks the row as policy-owned.
#[test]
fn policy_rule_blocks_without_question_and_marks_the_row_managed() {
    let data: &str =
        r"v2.33|Action=Block|Active=TRUE|Dir=Out|App=C:\Apps\ace.exe|Name=Policy block|";
    let mut core: ServiceCore = ServiceCore::new(ServiceData::new());
    core.refusal.rules =
        std::sync::Arc::new(vec![registry_block_rule("policy-block-gpo", data, true)]);
    let outcome: RefusalOutcome = core.record_refusal(
        &refused_with_origin(Some("policy-block-gpo")),
        "2026-12-22",
        100,
        1,
    );
    assert_eq!(outcome, RefusalOutcome::Known);
    assert!(core.question().is_none());
    assert_eq!(
        core.data.stopped.entries[0].blocked_by_rule,
        Some(wfwc_service_messages::StoppingRule {
            name: "Policy block".to_string(),
            managed: true,
        })
    );
}

/// A log refusal gets the blocking rule name too without opening a question.
#[test]
fn log_refusal_keeps_the_rule_name_without_a_question() {
    let data: &str =
        r"v2.33|Action=Block|Active=TRUE|Dir=Out|App=C:\Apps\ace.exe|Name=trial-win-block|";
    let rule = registry_block_rule("trial-win-block", data, false);
    let mut core: ServiceCore = ServiceCore::new(ServiceData::new());
    core.refusal.rules = std::sync::Arc::new(vec![rule]);
    let outcome: RefusalOutcome =
        core.record_log_refusal(&refused_with_origin(None), "2026-12-22", 100, 1);
    assert_eq!(outcome, RefusalOutcome::Known);
    assert!(core.question().is_none());
    assert_eq!(
        core.data.stopped.entries[0].blocked_by_rule,
        Some(wfwc_service_messages::StoppingRule {
            name: "trial-win-block".to_string(),
            managed: false,
        })
    );
}

/// System,
/// the core of Windows,
/// is listed when refused but never asked about in a pop-up.
#[test]
fn system_is_listed_but_not_asked() {
    let mut core: ServiceCore = ServiceCore::new(ServiceData::new());
    let outcome: RefusalOutcome = core.record_refusal(
        &refused_outgoing("System", 445, "2026-12-22T10:00:00Z"),
        "2026-12-22",
        100,
        1,
    );
    assert_ne!(outcome, RefusalOutcome::Queued);
    assert!(core.open_question.is_none());
    assert_eq!(core.data.stopped.entries.len(), 1);
    assert_eq!(core.data.stopped.entries[0].program.as_str(), "System");
}

/// A ping that reaches this PC has no port,
/// so nothing in `wfwc` could let it in and it is not listed.
/// One that a program sends is listed,
/// because allowing the program lets it out.
#[test]
fn a_ping_from_outside_is_not_listed() {
    let mut core: ServiceCore = ServiceCore::new(ServiceData::new());
    let mut ping: RefusedConnection = refused_incoming("System", 0);
    ping.protocol = ConnectionProtocol::Other(1);
    let outcome: RefusalOutcome = core.record_refusal(&ping, "2026-12-22", 100, 1);
    assert_eq!(outcome, RefusalOutcome::Explained);
    assert!(core.data.stopped.entries.is_empty());

    let mut sent: RefusedConnection = refused_outgoing("System", 0, "2026-12-22T10:00:00Z");
    sent.protocol = ConnectionProtocol::Other(1);
    core.record_refusal(&sent, "2026-12-22", 100, 1);
    assert_eq!(core.data.stopped.entries.len(), 1);

    // One that an earlier build has stored leaves the list when it is read.
    core.data
        .stopped
        .entries
        .push(super::stopped_entry_from_connection(&ping));
    core.prune_explained(101, 1);
    assert_eq!(core.data.stopped.entries.len(), 1);
}

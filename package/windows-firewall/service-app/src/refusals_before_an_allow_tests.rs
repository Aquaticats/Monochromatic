//! Controls for refusals that happened before the person allowed what was refused.

/// Everything in the file under test,
/// its private names included.
use super::*;
/// What:
///     `ServiceData` is the stored state a test starts from.
/// Why:
///     Each test begins with an empty list and no decisions.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ServiceData } from './data.ts';
/// ```
use crate::data::ServiceData;
/// What:
///     `Expiry`,
///     `PortProtocol` and `WindowsPath` are the parts a decision is made of.
/// Why:
///     The tests need decisions about a program,
///     a folder and visitors on a port.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Expiry, PortProtocol, WindowsPath } from 'wfwc_rule_core';
/// ```
use wfwc_rule_core::{
    Expiry,
    PortProtocol,
    WindowsPath,
};
/// What:
///     `ConnectionProtocol` and `RefusedConnection` are a refusal as Windows reports it.
/// Why:
///     The tests put refusals in the way the service gets them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ConnectionProtocol, RefusedConnection } from 'wfwc_windows_access';
/// ```
use wfwc_windows_access::{
    ConnectionProtocol,
    RefusedConnection,
};

/// The program all refusals here are about.
const PROGRAM: &str = r"C:\Apps\ace.exe";
/// The day all refusals here belong to.
const DAY: &str = "2026-12-23";
/// The moment a decision is made.
const DECIDED_AT: i64 = 1_000;
/// The number of this start of the PC.
const BOOT: u32 = 7;

/// Builds a refused way out on a port,
/// or a refused visitor on a local port.
fn refused(
    direction: Direction,
    port: u16,
) -> RefusedConnection {
    return RefusedConnection {
        time: "2026-12-23T10:00:00Z".to_string(),
        program: PROGRAM.to_string(),
        direction,
        local_port: port,
        remote_port: port,
        protocol: ConnectionProtocol::Tcp,
        remote_address: "203.0.113.5".to_string(),
        local_address: "10.0.2.15".to_string(),
        filter_origin: None,
    };
}

/// Builds a lasting decision about a target.
fn decision(
    action: Action,
    target: Target,
) -> Rule {
    return Rule::new("answer", action, target, Expiry::Forever);
}

/// The target "this program",
/// by its path.
fn program_target(path: &str) -> Target {
    return Target::Program {
        path: WindowsPath::new(path),
        signer: None,
        limit: None,
    };
}

/// Stores a decision as a change by the person at `DECIDED_AT`.
fn decide(
    core: &mut ServiceCore,
    rule: &Rule,
) {
    core.data.rules.push(rule.clone());
    core.set_undo_rules(
        Some(rule.clone()),
        Vec::new(),
        crate::data::UndoEarlier::NobodyDecided,
        DECIDED_AT,
    );
    let _outcome = core.plan_answer_change(Some(rule), &[], DECIDED_AT, BOOT);
}

/// Allowing the program,
/// or its folder,
/// takes its earlier refusals off the list.
#[test]
fn allowing_takes_earlier_refusals_off_the_list() {
    let folder: Target = Target::Folder {
        path: WindowsPath::new(r"C:\Apps"),
    };
    for target in [program_target(PROGRAM), folder] {
        let mut core: ServiceCore = ServiceCore::new(ServiceData::new());
        core.record_refusal(
            &refused(Direction::Outgoing, 80),
            DAY,
            DECIDED_AT - 100,
            BOOT,
        );
        core.record_refusal(
            &refused(Direction::Outgoing, 443),
            DAY,
            DECIDED_AT - 90,
            BOOT,
        );
        assert_eq!(core.data.stopped.entries.len(), 2);
        decide(&mut core, &decision(Action::Allow, target));
        assert!(core.data.stopped.entries.is_empty());
    }
}

/// Allowing another program leaves the list as it is.
#[test]
fn allowing_another_program_leaves_the_refusal() {
    let mut core: ServiceCore = ServiceCore::new(ServiceData::new());
    core.record_refusal(
        &refused(Direction::Outgoing, 80),
        DAY,
        DECIDED_AT - 100,
        BOOT,
    );
    decide(
        &mut core,
        &decision(Action::Allow, program_target(r"C:\Apps\other.exe")),
    );
    assert_eq!(core.data.stopped.entries.len(), 1);
}

/// A refusal Windows reports just after the allow is one from before it.
/// One that comes later is listed,
/// because then something else stops the program.
#[test]
fn a_late_report_is_left_out_and_a_new_refusal_is_listed() {
    let mut core: ServiceCore = ServiceCore::new(ServiceData::new());
    decide(&mut core, &decision(Action::Allow, program_target(PROGRAM)));
    let late: crate::refusals::RefusalOutcome = core.record_refusal(
        &refused(Direction::Outgoing, 80),
        DAY,
        DECIDED_AT + LATE_REFUSAL_SECONDS,
        BOOT,
    );
    assert_eq!(late, crate::refusals::RefusalOutcome::Explained);
    assert!(core.data.stopped.entries.is_empty());
    core.record_refusal(
        &refused(Direction::Outgoing, 80),
        DAY,
        DECIDED_AT + LATE_REFUSAL_SECONDS + 1,
        BOOT,
    );
    assert_eq!(core.data.stopped.entries.len(), 1);
}

/// Reading the log of the day again does not bring an allowed program back,
/// and still lists one nobody decided on.
#[test]
fn reading_the_log_again_leaves_out_what_is_allowed() {
    let mut core: ServiceCore = ServiceCore::new(ServiceData::new());
    core.data
        .rules
        .push(decision(Action::Allow, program_target(PROGRAM)));
    core.record_log_refusal(&refused(Direction::Outgoing, 80), DAY, DECIDED_AT, BOOT);
    assert!(core.data.stopped.entries.is_empty());
    core.data.rules.clear();
    core.record_log_refusal(&refused(Direction::Outgoing, 80), DAY, DECIDED_AT, BOOT);
    assert_eq!(core.data.stopped.entries.len(), 1);
}

/// Opening one port keeps the other ports visitors were refused on,
/// and the line goes with its last port.
#[test]
fn opening_a_port_takes_only_that_port_off_the_line() {
    let mut core: ServiceCore = ServiceCore::new(ServiceData::new());
    core.record_refusal(
        &refused(Direction::Incoming, 25565),
        DAY,
        DECIDED_AT - 100,
        BOOT,
    );
    core.record_refusal(
        &refused(Direction::Incoming, 8080),
        DAY,
        DECIDED_AT - 90,
        BOOT,
    );
    for (opened, left) in [(25565, vec![8080]), (8080, Vec::new())] {
        let open: Rule = decision(
            Action::Allow,
            Target::Port {
                port: opened,
                protocol: PortProtocol::Tcp,
            },
        );
        decide(&mut core, &open);
        let ports: Vec<u16> = core
            .data
            .stopped
            .entries
            .iter()
            .flat_map(|entry| return entry.ports.clone())
            .collect();
        assert_eq!(ports, left, "after opening {opened}");
    }
    assert!(core.data.stopped.entries.is_empty());
}

/// Allowing a program says nothing about visitors to it.
#[test]
fn allowing_a_program_leaves_refused_visitors_listed() {
    let mut core: ServiceCore = ServiceCore::new(ServiceData::new());
    core.record_refusal(
        &refused(Direction::Incoming, 25565),
        DAY,
        DECIDED_AT - 100,
        BOOT,
    );
    decide(&mut core, &decision(Action::Allow, program_target(PROGRAM)));
    assert_eq!(core.data.stopped.entries.len(), 1);
}

/// A prepared log row is checked again against an allow made while the worker ran.
#[test]
fn prepared_log_entry_rechecks_current_allow() {
    let mut main_core: ServiceCore = ServiceCore::new(ServiceData::new());
    let mut worker_core: ServiceCore = main_core.clone();
    let allow: Rule = decision(Action::Allow, program_target(PROGRAM));
    decide(&mut main_core, &allow);
    let entry = worker_core
        .classify_log_refusal(&refused(Direction::Outgoing, 80), DAY, DECIDED_AT, BOOT)
        .expect("worker prepares a row");
    assert!(!main_core.accept_log_entry(DAY, entry, DECIDED_AT, BOOT));
    assert!(main_core.data.stopped.entries.is_empty());
}

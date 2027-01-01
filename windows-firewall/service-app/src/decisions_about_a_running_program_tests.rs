//! Controls for decisions about programs behind links.

/// What:
///     `super::decisions_about_running_program` is the function under test.
/// Why:
///     The first test asks it directly,
///     and the others through a refusal that Windows reported.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { decisionsAboutRunningProgram } from './decisions_about_a_running_program.ts';
/// ```
use super::decisions_about_running_program;
/// What:
///     `crate::core::ServiceCore` and `crate::data::ServiceData` are the state of the service
///     and the part of it that is saved.
/// Why:
///     Each test begins with one decision and one known program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ServiceCore } from './core.ts';
/// import { ServiceData } from './data.ts';
/// ```
use crate::core::ServiceCore;
use crate::data::ServiceData;
/// What:
///     `crate::refusals::RefusalOutcome` says what became of a refusal Windows reported.
/// Why:
///     `Explained` means that a decision accounts for it,
///     so it is neither listed nor asked about.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { RefusalOutcome } from './refusals.ts';
/// ```
use crate::refusals::RefusalOutcome;
/// What:
///     `wfwc_rule_core` has the parts of a decision and of a known program.
/// Why:
///     The tests build a decision about the folder with the link
///     and a program whose real place is elsewhere.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Action, Direction, Expiry, PresentFile, Rule, Signature, Target, WindowsPath } from 'wfwc_rule_core';
/// ```
use wfwc_rule_core::{
    Action,
    Direction,
    Expiry,
    PresentFile,
    Rule,
    Signature,
    Target,
    WindowsPath,
};
/// What:
///     `wfwc_windows_access::{ ConnectionProtocol, RefusedConnection }` are one refusal as Windows reports it.
/// Why:
///     Windows names the program by its real path there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ConnectionProtocol, RefusedConnection } from 'wfwc_windows_access';
/// ```
use wfwc_windows_access::{
    ConnectionProtocol,
    RefusedConnection,
};

/// Where the link leads.
const REAL_PATH: &str = r"C:\Store\1.2.3\node.exe";
/// The same program through the link.
const PATH_THROUGH_LINK: &str = r"C:\Tools\node\node.exe";

/// The state after a person decided on `target`,
/// with the program found through the link.
fn core_with(
    target: Target,
    action: Action,
) -> ServiceCore {
    let mut data: ServiceData = ServiceData::new();
    data.rules
        .push(Rule::new("answer-1", action, target, Expiry::Forever));
    data.present.push(PresentFile {
        path: WindowsPath::new(PATH_THROUGH_LINK),
        real_path: WindowsPath::new(REAL_PATH),
        signer: Signature::Unchecked,
    });
    return ServiceCore::new(data);
}

/// The folder with the link in it.
fn tools_folder() -> Target {
    return Target::Folder {
        path: WindowsPath::new(r"C:\Tools"),
    };
}

/// A refusal of the program on its way out,
/// as Windows reports it.
fn refused_real_program() -> RefusedConnection {
    return RefusedConnection {
        time: "2026-12-23T10:00:00Z".to_string(),
        program: REAL_PATH.to_string(),
        direction: Direction::Outgoing,
        local_port: 50000,
        remote_port: 443,
        protocol: ConnectionProtocol::Tcp,
        remote_address: "203.0.113.5".to_string(),
        local_address: "10.0.2.15".to_string(),
        filter_origin: None,
    };
}

/// Decisions about the folder,
/// about the path through the link and about the real path are all found,
/// each once.
#[test]
fn a_program_behind_a_link_has_the_decisions_about_every_place_it_has() {
    let targets: [Target; 3] = [
        tools_folder(),
        Target::Program {
            path: WindowsPath::new(PATH_THROUGH_LINK),
            signer: None,
            limit: None,
        },
        Target::Program {
            path: WindowsPath::new(REAL_PATH),
            signer: None,
            limit: None,
        },
    ];
    for target in targets {
        let core: ServiceCore = core_with(target.clone(), Action::Block);
        let found = decisions_about_running_program(
            &core,
            core.data.rules.as_slice(),
            &WindowsPath::new(REAL_PATH),
            100,
            1,
        );
        assert_eq!(found.len(), 1, "{target:?}");
    }
}

/// A program that a decision about its link blocks is not listed as undecided,
/// and nobody is asked about it.
#[test]
fn a_blocked_program_behind_a_link_is_explained() {
    let mut core: ServiceCore = core_with(tools_folder(), Action::Block);
    let outcome: RefusalOutcome =
        core.record_refusal(&refused_real_program(), "2026-12-23", 100, 1);
    assert_eq!(outcome, RefusalOutcome::Explained);
    assert!(core.data.stopped.entries.is_empty());
    assert!(core.question().is_none());
}

/// A program elsewhere with no link to it from the folder is still asked about.
#[test]
fn another_program_is_not_explained_by_the_link() {
    let mut core: ServiceCore = core_with(tools_folder(), Action::Block);
    let mut other: RefusedConnection = refused_real_program();
    other.program = r"C:\Store\1.2.3\npm.exe".to_string();
    let outcome: RefusalOutcome = core.record_refusal(&other, "2026-12-23", 100, 1);
    assert_eq!(outcome, RefusalOutcome::Queued);
}

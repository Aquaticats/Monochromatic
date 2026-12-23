//! Controls for turning service reply rows into the program a screen names.

/// What:
///     `use super::*` imports every name of `waiting_program.rs`,
///     including the private ones.
/// Why:
///     The tests build reply rows and call `waiting_program_from_views` directly,
///     so they need the mapper and its private helpers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as waitingProgram from './waiting_program.ts';
/// ```
use super::*;
/// What:
///     `wfwc_rule_core::screen::WaitingProgram` is the expected value kind.
/// Why:
///     The tests compare the mapper's result with the screen's own waiting-program variants.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { WaitingProgram } from 'wfwc-rule-core';
/// ```
use wfwc_rule_core::screen::WaitingProgram;

/// Builds one service reply row for these tests.
fn view(
    port: u16,
    program: Option<&str>,
    services: Vec<String>,
) -> WaitingProgramView {
    return WaitingProgramView {
        port,
        program: program.map(|text: &str| return WindowsPath::new(text)),
        services,
    };
}

/// Empty rows mean nothing waits.
#[test]
fn no_rows_means_nothing_waits() {
    let mut describe = |_path: &WindowsPath| return ProgramDescription::default();
    let waiting: WaitingProgram = waiting_program_from_views(&[], &mut describe);
    assert_eq!(waiting, WaitingProgram::Nothing);
}

/// A row without a path means a program waits whose name Windows does not tell.
#[test]
fn unnamed_row_means_unnamed_waiting_program() {
    let rows: Vec<WaitingProgramView> = vec![view(18080, None, Vec::new())];
    let mut describe = |_path: &WindowsPath| return ProgramDescription::default();
    let waiting: WaitingProgram = waiting_program_from_views(rows.as_slice(), &mut describe);
    assert_eq!(waiting, WaitingProgram::Unnamed);
}

/// A named svchost row keeps its path and service names and carries the shared-host flag.
#[test]
fn named_svchost_row_keeps_services_and_shared_host_flag() {
    let path: &str = r"C:\Windows\System32\svchost.exe";
    let services: Vec<String> = vec![
        "RPC Endpoint Mapper".to_string(),
        "Remote Procedure Call (RPC)".to_string(),
    ];
    let rows: Vec<WaitingProgramView> = vec![view(135, Some(path), services.clone())];
    let mut describe = |_path: &WindowsPath| {
        return ProgramDescription {
            product_name: Some("Windows host".to_string()),
            signer: Some("Microsoft".to_string()),
        };
    };
    let waiting: WaitingProgram = waiting_program_from_views(rows.as_slice(), &mut describe);
    // `match` reads the named variant and inspects its program fields.
    match waiting {
        WaitingProgram::Named {
            program,
            services: found,
        } => {
            assert_eq!(program.path, WindowsPath::new(path));
            assert_eq!(program.product_name, Some("Windows host".to_string()));
            assert_eq!(program.signer, Some("Microsoft".to_string()));
            assert_eq!(program.source, ProgramSource::Running);
            assert!(program.runs_many_services);
            assert_eq!(found, services);
        }
        other => panic!("expected a named program, got {other:?}"),
    }
}

/// An ordinary program is not marked as a shared host,
/// and a named row is chosen even when an unnamed row comes first.
#[test]
fn ordinary_program_is_not_shared_host_and_named_row_wins() {
    let rows: Vec<WaitingProgramView> = vec![
        view(18080, None, Vec::new()),
        view(18080, Some(r"C:\Games\server.exe"), Vec::new()),
    ];
    let mut describe = |_path: &WindowsPath| return ProgramDescription::default();
    let waiting: WaitingProgram = waiting_program_from_views(rows.as_slice(), &mut describe);
    // `match` reads the named variant for the ordinary program.
    match waiting {
        WaitingProgram::Named {
            program,
            ..
        } => {
            assert_eq!(program.path, WindowsPath::new(r"C:\Games\server.exe"));
            assert!(!program.runs_many_services);
        }
        other => panic!("expected a named program, got {other:?}"),
    }
}

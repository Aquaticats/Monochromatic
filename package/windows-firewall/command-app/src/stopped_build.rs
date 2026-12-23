//! What:
//!     Building the stopped list screen value from the service's refused rows.
//! Why:
//!     The service counts one row per program,
//!     direction and port,
//!     while `wfwc` lists each stopped program once,
//!     most often first,
//!     with its last refusal time.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function buildStoppedList(view: StoppedView, describe: (path: WindowsPath) => ProgramDescription, now: number): StoppedList
//! ```

/// What:
///     `crate::environment::{ Environment, ProgramDescription }` are the machine boundary and one
///     program's product name and signer.
/// Why:
///     Each stopped row shows the product name and signer of its program file,
///     read through the environment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Environment, ProgramDescription } from './environment.ts';
/// ```
use crate::environment::{
    Environment,
    ProgramDescription,
};
/// What:
///     `crate::iso_time::parse_iso8601_to_unix_seconds` reads event time text.
/// Why:
///     The last refusal time is spoken as `2 minutes ago`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { parseIso8601ToUnixSeconds } from './iso_time.ts';
/// ```
use crate::iso_time::parse_iso8601_to_unix_seconds;
/// What:
///     `wfwc_rule_core::screen::{ StatusNotices, StoppedEntry, StoppedList }` are the screen values.
/// Why:
///     The stopped list is passed straight to the screen builder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { StatusNotices, StoppedEntry, StoppedList } from 'wfwc_rule_core';
/// ```
use wfwc_rule_core::screen::{
    StatusNotices,
    StoppedEntry,
    StoppedList,
};
/// What:
///     `wfwc_rule_core::{ ProgramMatch, ProgramSource, RefusedProgram, WindowsPath }`
///     are the program values and refused rows the screen and lookup take.
/// Why:
///     The stopped rows also become the last shown list a typed number picks from.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ProgramMatch, ProgramSource, RefusedProgram, WindowsPath } from 'wfwc_rule_core';
/// ```
use wfwc_rule_core::{
    ProgramMatch,
    ProgramSource,
    RefusedProgram,
    WindowsPath,
};
/// What:
///     `wfwc_service_messages::StoppedView` is today's refused rows and recording state.
/// Why:
///     The service reply is the input this builder groups.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { StoppedView } from 'wfwc_service_messages';
/// ```
use wfwc_service_messages::StoppedView;

/// What:
///     `StoppedRow` is one program being grouped while the stopped rows are summed.
///     Its sibling is `StoppedEntry`,
///     which is the final screen value with its last time built.
/// Why:
///     The grouping needs a mutable count and newest time per path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type StoppedRow = { path: WindowsPath; count: number; last_seconds?: number };
/// ```
struct StoppedRow {
    /// The program file path.
    path: WindowsPath,
    /// The summed refusal count.
    count: u32,
    /// The distinct ports this program's rows cover.
    ports: Vec<u16>,
    /// Whether more ports were covered than the list holds.
    ports_truncated: bool,
    /// The name of one rule that blocks this program.
    blocked_by_rule: Option<String>,
    /// The newest refusal time in Unix seconds,
    /// when known.
    last_seconds: Option<i64>,
}

/// What:
///     `is_shared_host` says whether a path is `svchost.exe`.
/// Why:
///     Allowing that one file allows every Windows service it hosts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isSharedHost(path: WindowsPath): boolean { return path.fileName()?.toLowerCase() === 'svchost.exe'; }
/// ```
pub(crate) fn is_shared_host(path: &WindowsPath) -> bool {
    // `file_name()` gives the last path part or nothing.
    let name: Option<&str> = path.file_name();
    // `match` checks the path part when present.
    match name {
        Some(text) => return text.eq_ignore_ascii_case("svchost.exe"),
        None => return false,
    }
}

/// What:
///     `add_refused_row` adds one service row to the grouped list,
///     summing counts and keeping the newest time.
/// Why:
///     A program refused on several ports still shows as one stopped line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function addRefusedRow(rows: StoppedRow[], viewEntry: StoppedEntry): void
/// ```
fn add_refused_row(
    rows: &mut Vec<StoppedRow>,
    index_by_path: &mut std::collections::HashMap<String, usize>,
    path: &WindowsPath,
    count: u32,
    ports: &[u16],
    ports_truncated: bool,
    blocked_by_rule: Option<String>,
    last_time: &str,
) {
    let parsed: Option<i64> = parse_iso8601_to_unix_seconds(last_time);
    let key: String = path.as_str().to_lowercase();
    if let Some(index) = index_by_path.get(key.as_str()).copied() {
        let row: &mut StoppedRow = &mut rows[index];
        row.count = row.count.saturating_add(count);
        for port in ports {
            if !row.ports.contains(port) && row.ports.len() < 16 {
                row.ports.push(*port);
            }
        }
        row.ports_truncated = row.ports_truncated || ports_truncated;
        if row.blocked_by_rule.is_none() {
            row.blocked_by_rule = blocked_by_rule;
        }
        if let (Some(new_time), Some(old_time)) = (parsed, row.last_seconds)
            && new_time > old_time
        {
            row.last_seconds = Some(new_time);
        } else if row.last_seconds.is_none() {
            row.last_seconds = parsed;
        }
        return;
    }
    index_by_path.insert(key, rows.len());
    rows.push(StoppedRow {
        path: path.clone(),
        count,
        ports: ports.to_vec(),
        ports_truncated,
        blocked_by_rule,
        last_seconds: parsed,
    });
}

/// What:
///     `sort_stopped_rows` orders grouped rows most-refused first,
///     then by path text.
/// Why:
///     The stopped list is shown most often first and typed numbers use that order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function sortStoppedRows(rows: StoppedRow[]): void
/// ```
fn sort_stopped_rows(rows: &mut [StoppedRow]) {
    rows.sort_by(compare_stopped_rows);
}

/// What:
///     `compare_stopped_rows` orders two grouped rows most-refused first,
///     then by path text.
/// Why:
///     `sort_by` takes one named comparison function.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function compareStoppedRows(left: StoppedRow, right: StoppedRow): number
/// ```
fn compare_stopped_rows(
    left: &StoppedRow,
    right: &StoppedRow,
) -> std::cmp::Ordering {
    let left_key: (std::cmp::Reverse<u32>, String) = (
        std::cmp::Reverse(left.count),
        left.path.as_str().to_lowercase(),
    );
    let right_key: (std::cmp::Reverse<u32>, String) = (
        std::cmp::Reverse(right.count),
        right.path.as_str().to_lowercase(),
    );
    return left_key.cmp(&right_key);
}

/// What:
///     `build_stopped_list` groups the service rows by program,
///     fills product names and signers,
///     and sorts most-refused first.
/// Why:
///     Plain `wfwc` shows this list and remembers its order for typed numbers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function buildStoppedList(view: StoppedView, env: Environment, now: number): [StoppedList, RefusedProgram[]]
/// ```
pub fn build_stopped_list(
    view: &StoppedView,
    env: &mut dyn Environment,
    _now_unix_seconds: i64,
) -> (StoppedList, Vec<RefusedProgram>) {
    // `Vec::new()` starts the grouped rows empty.
    let report: crate::environment::FirewallReport = env.firewall_report().unwrap_or_default();
    let other_rules: Vec<wfwc_service_messages::OtherRule> =
        env.all_other_rules().unwrap_or_default();
    let mut rules_by_program: std::collections::HashMap<String, String> =
        std::collections::HashMap::new();
    let mut rules_by_port: std::collections::HashMap<String, String> =
        std::collections::HashMap::new();
    for rule in &other_rules {
        if rule.action != wfwc_rule_core::Action::Block || !rule.enabled {
            continue;
        }
        let program_key: String = rule.application_name.trim().to_lowercase();
        if !program_key.is_empty() && !rules_by_program.contains_key(program_key.as_str()) {
            rules_by_program.insert(program_key, rule.name.clone());
        }
        for port in rule.local_ports.split(',') {
            let key: String = port.trim().to_string();
            if !key.is_empty() && !rules_by_port.contains_key(key.as_str()) {
                rules_by_port.insert(key, rule.name.clone());
            }
        }
    }
    let mut rows: Vec<StoppedRow> = Vec::new();
    let mut index_by_path: std::collections::HashMap<String, usize> =
        std::collections::HashMap::new();
    for entry in &view.entries {
        // `disk_case_path` spells the refused program path as Windows writes it on disk.
        let disk_text: String = crate::path_case::disk_case_path(entry.program.as_str());
        let disk_path: WindowsPath = WindowsPath::new(disk_text.as_str());
        let program_key: String = disk_text.to_lowercase();
        let port_key: String = entry.port.to_string();
        // `or` finds the rule blocking this program or, failing that, its port.
        let block_rule: Option<String> = rules_by_program
            .get(program_key.as_str())
            .or(rules_by_port.get(port_key.as_str()))
            .cloned();
        let (ports, ports_truncated): (&[u16], bool) =
            if entry.direction == wfwc_rule_core::Direction::Incoming {
                (entry.ports.as_slice(), entry.ports_truncated)
            } else {
                (&[], false)
            };
        add_refused_row(
            &mut rows,
            &mut index_by_path,
            &disk_path,
            entry.refused_count,
            ports,
            ports_truncated,
            block_rule,
            entry.last_time.as_str(),
        );
    }
    sort_stopped_rows(&mut rows);
    // `Vec::new()` starts the screen rows empty.
    let mut screen_entries: Vec<StoppedEntry> = Vec::new();
    // `Vec::new()` starts the last-shown rows empty.
    let mut refused: Vec<RefusedProgram> = Vec::new();
    for row in rows {
        let description: ProgramDescription = env.describe_program(&row.path);
        let blocked_by_rule: Option<String> = row.blocked_by_rule.clone();
        let program: ProgramMatch = ProgramMatch {
            path: row.path.clone(),
            product_name: description.product_name.clone(),
            signer: description.signer.clone(),
            source: ProgramSource::Refused,
            refused_count: row.count,
            runs_many_services: is_shared_host(&row.path),
        };
        screen_entries.push(StoppedEntry {
            program,
            last_refused_at_unix_seconds: row.last_seconds,
            ports: row.ports.clone(),
            ports_truncated: row.ports_truncated,
            blocked_by_rule,
        });
        refused.push(RefusedProgram {
            path: row.path,
            product_name: description.product_name,
            signer: description.signer,
            refused_count: row.count,
        });
    }
    let notices: StatusNotices = StatusNotices {
        service_running: true,
        refusals_recorded: view.recording,
    };
    // `StoppedList { ... }` wraps the rows and notices for the screen builder.
    let list: StoppedList = StoppedList {
        entries: screen_entries,
        notices,
        left_out_count: view.left_out_count,
        outbound_allows_by_default: report.outbound_allows_without_rule,
    };
    return (list, refused);
}

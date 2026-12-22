//! What:
//! `wfwc ports`,
//! `history` and `logs` show what `netstat` and Event Viewer would show.
//! Why:
//! these read-only commands answer what is listening,
//! what changed and what the service did.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // ports(); history(limit); logs(limit);
//! ```

/// What:
/// imports `Cell` and `Color` from `comfy-table`;
/// a cell is one table value and color tints it.
/// Why:
/// the ports table colours each network's reachability cell.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Cell, Color } from 'comfy-table';
/// ```
use comfy_table::{
    Cell,
    Color,
};
/// What:
/// imports `Result`,
/// the crate's success-or-error return type.
/// Why:
/// reading rules,
/// listeners,
/// networks and log files can fail.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // failures throw.
/// ```
use wfwc_core::Result;
/// What:
/// imports `FirewallBackend`,
/// the firewall trait implemented by the real and fake backends.
/// Why:
/// the ports command judges rules through the trait.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { FirewallBackend } from './backend';
/// ```
use wfwc_core::backend::FirewallBackend;
/// What:
/// imports the `listeners` module that enumerates listening sockets.
/// Why:
/// `ports` and `why` need the local programs waiting on ports.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as listeners from './listeners';
/// ```
use wfwc_core::listeners;
/// What:
/// imports `Action` and `Direction`,
/// the allow-or-block and incoming-or-outgoing enums.
/// Why:
/// the ports table labels verdicts with those variants.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Action, Direction } from './model';
/// ```
use wfwc_core::model::{
    Action,
    Direction,
};
/// What:
/// imports `Traffic` and `judge` from the reachability module;
/// `judge` applies rules and policy to one traffic question.
/// Why:
/// ports asks whether each listener is reachable from each connected network.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Traffic, judge } from './reach';
/// ```
use wfwc_core::reach::{
    Traffic,
    judge,
};

/// What:
/// imports `LimitArgs`,
/// the parsed count option shared by `history` and `logs`.
/// Why:
/// both commands print only the newest requested number of entries.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { LimitArgs } from './args';
/// ```
use crate::args::LimitArgs;
/// What:
/// imports the output helpers `self`,
/// `file_name`,
/// `local_time` and `protocol_word`.
/// Why:
/// printed tables use the shared JSON printer,
/// filename,
/// local time and protocol word helpers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { json, fileName, localTime, protocolWord } from './output';
/// ```
use crate::output::{
    self,
    file_name,
    local_time,
    protocol_word,
};
/// What:
/// imports `NetworkReach` and `Port`,
/// the JSON records for one port row and its per-network reachability.
/// Why:
/// `ports --json` builds its output from these report types.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { NetworkReach, Port } from './reports';
/// ```
use crate::reports::{
    NetworkReach,
    Port,
};

/// What:
/// `FIRST_EPHEMERAL_PORT: u16` is the first port number Windows hands out for short-lived sockets.
/// Why:
/// UDP sockets above it waiting for replies are not services anyone connects to.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FIRST_EPHEMERAL_PORT = 49152;
/// ```
const FIRST_EPHEMERAL_PORT: u16 = 49152;

/// What:
/// `fn ports` lists every listening port reachable from other computers and whether the firewall lets them in.
/// Why:
/// a person can see open services and their firewall reachability without `netstat`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function ports(firewall: FirewallBackend, json: boolean): void;
/// ```
pub fn ports(
    firewall: &dyn FirewallBackend,
    json: bool,
) -> Result<()> {
    // `firewall.list_rules()?` and `firewall.policy()?` read rules and per-profile policies; `network::connected()?` reads connected networks.
    let rules = firewall.list_rules()?;
    let policies = firewall.policy()?;
    let networks = wfwc_core::network::connected()?;
    // What: `listeners::all().into_iter().filter(...).filter(...).collect()` consumes the listener list, drops local-only sockets and ephemeral UDP sockets, then collects the rest.
    // Why: only sockets other computers can reach matter in this listing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const listening = allListeners().filter(l => !l.thisComputerOnly).filter(l => l.protocol !== PROTOCOL_UDP || l.port < FIRST_EPHEMERAL_PORT);
    // ```
    let listening: Vec<_> = listeners::all()
        .into_iter()
        .filter(|l| return !l.this_computer_only)
        // Short-lived UDP sockets waiting for replies are not services anyone connects to.
        .filter(|l| {
            return l.protocol != wfwc_core::model::PROTOCOL_UDP || l.port < FIRST_EPHEMERAL_PORT;
        })
        .collect();
    // `let mut rows = Vec::new();` creates an empty growable vector for the port rows.
    let mut rows = Vec::new();
    // `for listener in &listening` borrows each listener to build its traffic question and verdicts.
    for listener in &listening {
        // `Traffic { ... }` builds the reachability question; `.clone()` copies owned strings from the listener.
        let traffic = Traffic {
            direction: Direction::In,
            program: Some(listener.program.clone()),
            port: Some(listener.port),
            protocol: listener.protocol,
            services: listener.services.clone(),
        };
        // `.iter().filter_map(...).collect()` turns each connected network into an optional `(name, verdict)` pair and drops the missing cases.
        let verdicts: Vec<_> = networks
            .iter()
            .filter_map(|network| {
                let policy = policies
                    .iter()
                    .find(|p| return p.profile == network.profile)?;
                return Some((network.name.clone(), judge(&rules, policy, &traffic)));
            })
            .collect();
        rows.push((listener, verdicts));
    }
    if json {
        // `.iter().map(...).collect()` converts each row into a `Port` report; `.iter().map(...).collect()` converts verdicts into `NetworkReach` records.
        let view: Vec<_> = rows
            .iter()
            .map(|(l, verdicts)| {
                let reach: Vec<_> = verdicts
                    .iter()
                    .map(|(n, v)| {
                        return NetworkReach {
                            network: n.clone(),
                            action: v.action,
                            limited: v.limited,
                        };
                    })
                    .collect();
                return Port {
                    port: l.port,
                    protocol: protocol_word(l.protocol),
                    program: l.program.clone(),
                    networks: reach,
                };
            })
            .collect();
        return output::json(&view);
    }
    // `vec!["PORT", "PROGRAM"]` starts the header; `.extend(...map(|n| return n.name.as_str()))` appends each borrowed network name.
    let mut header = vec!["PORT", "PROGRAM"];
    header.extend(networks.iter().map(|n| return n.name.as_str()));
    // `output::table(&header)` borrows the header slice and creates the shared table layout.
    let mut table = output::table(&header);
    // `for (listener, verdicts) in rows` consumes each row; `Cell::new(format!(...))` builds the port and protocol cell.
    for (listener, verdicts) in rows {
        let mut row = vec![
            Cell::new(format!(
                "{} {}",
                protocol_word(listener.protocol),
                listener.port
            )),
            Cell::new(file_name(&listener.program)),
        ];
        // `for (_, verdict) in verdicts` moves each verdict; the match chooses a coloured cell for open, limited or closed.
        for (_, verdict) in verdicts {
            row.push(match (verdict.action, verdict.limited) {
                (Action::Allow, false) => Cell::new("open").fg(Color::Green),
                (Action::Allow, true) => Cell::new("some addresses").fg(Color::Yellow),
                (Action::Block, _) => Cell::new("closed").fg(Color::Red),
            });
        }
        table.add_row(row);
    }
    outln!("{table}");
    output::hint("details for one: wfwc why <port>");
    return Ok(());
}

/// What:
/// `fn history` prints recent firewall changes made by any program.
/// Why:
/// Event Viewer is hard to read and this shows just the change entries Windows records.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function history(args: LimitArgs, json: boolean): void;
/// ```
pub fn history(
    args: &LimitArgs,
    json: bool,
) -> Result<()> {
    // `wfwc_core::history::changes(args.limit)?` reads up to the requested number of entries.
    let entries = wfwc_core::history::changes(args.limit)?;
    if json {
        // `&entries` borrows the vector for the JSON serializer.
        return output::json(&entries);
    }
    if entries.is_empty() {
        outln!("no changes are recorded");
        return Ok(());
    }
    // `output::table(&["WHEN", "WHAT", "RULE", "BY"])` creates a table with four column headings.
    let mut table = output::table(&["WHEN", "WHAT", "RULE", "BY"]);
    // `for entry in &entries` borrows each entry; `file_name(&entry.by)` shortens the caller path for the last column.
    for entry in &entries {
        table.add_row(vec![
            Cell::new(local_time(&entry.time)),
            Cell::new(&entry.what),
            Cell::new(&entry.rule),
            Cell::new(file_name(&entry.by)),
        ]);
    }
    outln!("{table}");
    return Ok(());
}

/// What:
/// `fn logs` prints the newest lines the background service wrote.
/// Why:
/// the service records its work in daily files and this shows the tail without opening them by hand.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function logs(args: LimitArgs, json: boolean): void;
/// ```
pub fn logs(
    args: &LimitArgs,
    json: bool,
) -> Result<()> {
    // `let folder = ...log_dir();` gets the directory holding daily log files.
    let folder = wfwc_core::config_store::log_dir();
    // What: `match std::fs::read_dir(&folder)` borrows the directory and maps each entry to its path; `Ok(entries) => ...` handles a readable directory, `Err(error) if ...` treats a missing directory as empty, and `Err(error) => ...` returns other errors.
    // Why: a fresh install may not have written a log directory yet.
    //
    // In TypeScript you'd write (pseudocode):
    // ```ts
    // let files = fs.readdirSync(folder).map(e => e.path()).filter(isFile); // NotFound => []
    // ```
    let mut files: Vec<_> = match std::fs::read_dir(&folder) {
        Ok(entries) => entries
            .filter_map(|entry| return entry.ok().map(|found| return found.path()))
            .filter(|p| return p.is_file())
            .collect(),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Vec::new(),
        Err(error) => return Err(error.into()),
    };
    // Daily files carry the date in their names, so name order is time order.
    files.sort();
    // `let mut lines: Vec<String> = Vec::new();` creates an empty owned line buffer.
    let mut lines: Vec<String> = Vec::new();
    // `.iter().rev()` walks the newest file first; `read_to_string(file)?` reads it and `?` returns on an I/O error.
    for file in files.iter().rev() {
        let text = std::fs::read_to_string(file)?;
        // `.lines().map(str::to_string).collect()` copies each file line into an owned string; `newer.append(&mut lines)` puts older lines after the newer file's lines.
        let mut newer: Vec<String> = text.lines().map(str::to_string).collect();
        newer.append(&mut lines);
        lines = newer;
        if lines.len() >= args.limit {
            break;
        }
    }
    // `lines.len().saturating_sub(args.limit)` avoids underflow when fewer lines exist; slicing gives the newest tail as a borrowed slice.
    let shown = &lines[lines.len().saturating_sub(args.limit)..];
    if json {
        return output::json(&shown);
    }
    if shown.is_empty() {
        outln!("the background service has not written anything yet");
    }
    // `for line in shown` borrows each line string and prints it unchanged.
    for line in shown {
        outln!("{line}");
    }
    return Ok(());
}

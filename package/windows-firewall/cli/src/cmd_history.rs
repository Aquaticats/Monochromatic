//! `wfwc ports`,
//! `history` and `logs`:
//! what `netstat` and Event Viewer would show.

use comfy_table::{
    Cell,
    Color,
};
use wfwc_core::Result;
use wfwc_core::backend::FirewallBackend;
use wfwc_core::listeners;
use wfwc_core::model::{
    Action,
    Direction,
};
use wfwc_core::reach::{
    Traffic,
    judge,
};

use crate::args::LimitArgs;
use crate::output::{
    self,
    file_name,
    local_time,
    protocol_word,
};
use crate::reports::{
    NetworkReach,
    Port,
};

/// First of the port numbers Windows hands out for short-lived sockets.
const FIRST_EPHEMERAL_PORT: u16 = 49152;

/// Every port a program waits on from other computers,
/// and whether the firewall lets them in.
pub fn ports(
    firewall: &dyn FirewallBackend,
    json: bool,
) -> Result<()> {
    let rules = firewall.list_rules()?;
    let policies = firewall.policy()?;
    let networks = wfwc_core::network::connected()?;
    let listening: Vec<_> = listeners::all()
        .into_iter()
        .filter(|l| return !l.this_computer_only)
        // Short-lived UDP sockets waiting for replies are not services anyone connects to.
        .filter(|l| {
            return l.protocol != wfwc_core::model::PROTOCOL_UDP || l.port < FIRST_EPHEMERAL_PORT;
        })
        .collect();
    let mut rows = Vec::new();
    for listener in &listening {
        let traffic = Traffic {
            direction: Direction::In,
            program: Some(listener.program.clone()),
            port: Some(listener.port),
            protocol: listener.protocol,
            services: listener.services.clone(),
        };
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
    let mut header = vec!["PORT", "PROGRAM"];
    header.extend(networks.iter().map(|n| return n.name.as_str()));
    let mut table = output::table(&header);
    for (listener, verdicts) in rows {
        let mut row = vec![
            Cell::new(format!(
                "{} {}",
                protocol_word(listener.protocol),
                listener.port
            )),
            Cell::new(file_name(&listener.program)),
        ];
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

/// Recent changes to the firewall,
/// by any program.
pub fn history(
    args: &LimitArgs,
    json: bool,
) -> Result<()> {
    let entries = wfwc_core::history::changes(args.limit)?;
    if json {
        return output::json(&entries);
    }
    if entries.is_empty() {
        outln!("no changes are recorded");
        return Ok(());
    }
    let mut table = output::table(&["WHEN", "WHAT", "RULE", "BY"]);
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

/// The newest lines the background service wrote.
pub fn logs(
    args: &LimitArgs,
    json: bool,
) -> Result<()> {
    let folder = wfwc_core::config_store::log_dir();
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
    let mut lines: Vec<String> = Vec::new();
    for file in files.iter().rev() {
        let text = std::fs::read_to_string(file)?;
        let mut newer: Vec<String> = text.lines().map(str::to_string).collect();
        newer.append(&mut lines);
        lines = newer;
        if lines.len() >= args.limit {
            break;
        }
    }
    let shown = &lines[lines.len().saturating_sub(args.limit)..];
    if json {
        return output::json(&shown);
    }
    if shown.is_empty() {
        outln!("the background service has not written anything yet");
    }
    for line in shown {
        outln!("{line}");
    }
    return Ok(());
}

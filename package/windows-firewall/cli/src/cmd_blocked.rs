//! `wfwc blocked`:
//! what the firewall refused,
//! and allowing it.

use std::time::Duration;

use comfy_table::Cell;
use wfwc_core::Result;
use wfwc_core::backend::FirewallBackend;
use wfwc_core::blocked::{
    self,
    Blocked,
};
use wfwc_core::compose::build_manual;
use wfwc_core::error::WfwcError;
use wfwc_core::model::{
    Action,
    Direction,
    Profiles,
    RuleDetail,
};

use crate::args::{
    ApplyArgs,
    BlockedArgs,
    BlockedCommand,
};
use crate::output::{
    self,
    GOOD,
    WARN,
    direction_word,
    file_name,
    local_time,
    paint,
    protocol_word,
};
use crate::target::Target;

/// Most events read from the security log for one listing.
const EVENT_LIMIT: usize = 4000;
/// Entries printed.
/// `allow` numbers refer to this list.
const ENTRIES_SHOWN: usize = 30;
/// Seconds in a minute,
/// hour and day.
const UNITS: [(char, u64); 3] = [('m', 60), ('h', 60 * 60), ('d', 24 * 60 * 60)];

/// Read a length of time such as `30m`,
/// `6h` or `2d`.
fn parse_since(text: &str) -> Result<Duration> {
    let unit = text.chars().next_back();
    let seconds = UNITS
        .iter()
        .find(|(letter, _)| return Some(*letter) == unit)
        .and_then(|(_, seconds)| {
            let count: u64 = text[..text.len() - 1].parse().ok()?;
            return count.checked_mul(*seconds);
        });
    return seconds.map(Duration::from_secs).ok_or_else(|| {
        return WfwcError::Invalid(format!(
            "{text:?} is not a length of time such as 30m, 6h or 2d"
        ));
    });
}

/// The list,
/// newest first.
fn listing(args: &BlockedArgs) -> Result<Vec<Blocked>> {
    let mut list = blocked::recent(parse_since(&args.since)?, EVENT_LIMIT)?;
    if let Some(needle) = &args.filter {
        let lowered = needle.to_lowercase();
        list.retain(|b| {
            return b.program.to_lowercase().contains(&lowered)
                || b.remote_address.contains(&lowered)
                || b.port == lowered;
        });
    }
    list.truncate(ENTRIES_SHOWN);
    return Ok(list);
}

/// Dispatch the `blocked` subcommands.
pub fn run(
    firewall: &dyn FirewallBackend,
    args: &BlockedArgs,
    json: bool,
) -> Result<()> {
    match &args.action {
        None => return show(args, json),
        Some(BlockedCommand::Allow {
            number,
            apply,
        }) => return allow(firewall, args, *number, apply),
        Some(BlockedCommand::On) => {
            wfwc_core::audit::set_records_blocked(true)?;
            outln!(
                "{} refused connections are now recorded",
                paint(GOOD, "done:")
            );
        }
        Some(BlockedCommand::Off) => {
            wfwc_core::audit::set_records_blocked(false)?;
            outln!(
                "{} refused connections are no longer recorded",
                paint(GOOD, "done:")
            );
        }
    }
    return Ok(());
}

/// Print the refused connections.
fn show(
    args: &BlockedArgs,
    json: bool,
) -> Result<()> {
    let list = listing(args)?;
    if json {
        return output::json(&list);
    }
    let recording = wfwc_core::audit::records_blocked()?;
    if !recording {
        outln!(
            "{} Windows is not recording refused connections",
            paint(WARN, "note:")
        );
        output::hint("start with: wfwc blocked on");
    }
    if list.is_empty() {
        outln!("nothing was refused in the last {}", args.since);
        return Ok(());
    }
    let mut table = output::table(&["#", "WHEN", "WAY", "PROGRAM", "PORT", "OTHER SIDE", "TIMES"]);
    for (index, entry) in list.iter().enumerate() {
        table.add_row(vec![
            Cell::new(index + 1),
            Cell::new(local_time(&entry.last)),
            Cell::new(direction_word(entry.direction)),
            Cell::new(file_name(&entry.program)),
            Cell::new(format!("{} {}", protocol_word(entry.protocol), entry.port)),
            Cell::new(&entry.remote_address),
            Cell::new(entry.times),
        ]);
    }
    outln!("{table}");
    output::hint("allow one with: wfwc blocked allow <#>");
    return Ok(());
}

/// Create the allow rule that entry `number` was missing.
fn allow(
    firewall: &dyn FirewallBackend,
    args: &BlockedArgs,
    number: usize,
    apply: &ApplyArgs,
) -> Result<()> {
    let list = listing(args)?;
    let Some(entry) = number.checked_sub(1).and_then(|i| return list.get(i)) else {
        return Err(WfwcError::Invalid(format!(
            "there is no entry {number} in the last {}; run `wfwc blocked` to see the numbers",
            args.since
        )));
    };
    let program = std::path::Path::new(&entry.program)
        .is_file()
        .then(|| return entry.program.clone());
    // An incoming rule opens one port; an outgoing one names the program, or the port when Windows itself was calling.
    let mut detail = RuleDetail {
        protocol: entry.protocol,
        ..RuleDetail::default()
    };
    match entry.direction {
        Direction::In => detail.local_ports = entry.port.clone(),
        Direction::Out if program.is_none() => detail.remote_ports = entry.port.clone(),
        Direction::Out => detail.protocol = wfwc_core::model::PROTOCOL_ANY,
    }
    let what = program
        .as_deref()
        .map(wfwc_core::scan_path::program_stem)
        .unwrap_or_else(|| return format!("port {}", entry.port));
    let profiles = match entry.direction {
        Direction::In => Profiles(Profiles::PRIVATE.0 | Profiles::DOMAIN.0),
        Direction::Out => Profiles::ALL,
    };
    let subject = program
        .clone()
        .unwrap_or_else(|| return format!("{} port {}", protocol_word(entry.protocol), entry.port));
    outln!(
        "allow {subject} {} on {} networks",
        match entry.direction {
            Direction::In => format!(
                "to accept connections on {} {}",
                protocol_word(entry.protocol),
                entry.port
            ),
            Direction::Out => "to connect out".to_string(),
        },
        profiles.label()
    );
    if apply.dry_run || (!apply.yes && !crate::confirm::ask("Create this rule?")?) {
        outln!("nothing was changed");
        return Ok(());
    }
    let rule = build_manual(
        &what,
        program,
        entry.direction,
        Action::Allow,
        profiles,
        detail,
    )?;
    let target = match &rule.program {
        Some(path) => Target::Program(path.clone()),
        None => Target::Port {
            port: entry.port.parse().unwrap_or_default(),
            protocol: entry.protocol,
        },
    };
    crate::confirm::change(
        firewall,
        format!("blocked allow {subject}"),
        Vec::new(),
        vec![rule.clone()],
    )?;
    outln!("{} rule created", paint(GOOD, "done:"));
    crate::cmd_allow::warn_about_blocks(firewall, &target, std::slice::from_ref(&rule))?;
    output::hint("take it back with: wfwc undo");
    return Ok(());
}

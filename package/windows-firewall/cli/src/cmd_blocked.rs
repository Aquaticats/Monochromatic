//! What:
//! `wfwc blocked` shows connections the firewall refused and allows one.
//! Why:
//! the security log records refusals,
//! and this command turns them into a short numbered list and a rule for one entry.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function run(firewall: FirewallBackend, args: BlockedArgs, json: boolean): void;
//! ```

/// What:
/// imports `Duration`,
/// an owned time span used for the `--since` window.
/// Why:
/// `parse_since` returns how far back to read the security log.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // milliseconds replace Duration.
/// ```
use std::time::Duration;

/// What:
/// imports `Cell` from `comfy-table`,
/// one printable table cell.
/// Why:
/// the blocked table builds each row from cells.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Cell } from 'comfy-table';
/// ```
use comfy_table::Cell;
/// What:
/// imports `Result`,
/// the crate's success-or-error return type.
/// Why:
/// listing events,
/// turning them on or off and creating a rule can fail.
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
/// allowing a blocked entry creates a rule through the trait.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { FirewallBackend } from './backend';
/// ```
use wfwc_core::backend::FirewallBackend;
/// What:
/// imports `self` and `Blocked` from the blocked-events module;
/// `Blocked` is one refused-connection record.
/// Why:
/// listing reads recent blocked records through that module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { recent, type Blocked } from './blocked';
/// ```
use wfwc_core::blocked::{
    self,
    Blocked,
};
/// What:
/// imports `build_manual`,
/// the helper that validates and builds a manual rule.
/// Why:
/// allowing an entry builds a rule from its program or port.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { buildManual } from './compose';
/// ```
use wfwc_core::compose::build_manual;
/// What:
/// imports `WfwcError`,
/// the crate's error enum whose `Invalid` variant carries user-facing text.
/// Why:
/// an out-of-range entry number or bad time text is rejected with that variant.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { WfwcError } from './error';
/// ```
use wfwc_core::error::WfwcError;
/// What:
/// imports `Action`,
/// `Direction`,
/// `Profiles` and `RuleDetail` from the core model.
/// Why:
/// allowing an entry fills rule action,
/// direction,
/// profiles and detail fields.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Action, Direction, Profiles, RuleDetail } from './model';
/// ```
use wfwc_core::model::{
    Action,
    Direction,
    Profiles,
    RuleDetail,
};

/// What:
/// imports `ApplyArgs`,
/// `BlockedArgs` and `BlockedCommand` from the parsed CLI module.
/// Why:
/// `run` matches the blocked subcommand and `allow` reads the shared dry-run and yes flags.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ApplyArgs, BlockedArgs, BlockedCommand } from './args';
/// ```
use crate::args::{
    ApplyArgs,
    BlockedArgs,
    BlockedCommand,
};
/// What:
/// imports the output helpers `self`,
/// `GOOD`,
/// `WARN`,
/// `direction_word`,
/// `file_name`,
/// `local_time`,
/// `paint` and `protocol_word`.
/// Why:
/// the table and messages use shared styling,
/// time,
/// filename,
/// direction and protocol formatting.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { json, GOOD, WARN, directionWord, fileName, localTime, paint, protocolWord } from './output';
/// ```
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
/// What:
/// imports `Target`,
/// the parsed port,
/// program or folder enum.
/// Why:
/// allowing an entry checks for block conflicts against the created rule's target.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Target } from './target';
/// ```
use crate::target::Target;

/// What:
/// `EVENT_LIMIT: usize` is the most events read from the security log for one listing.
/// Why:
/// reading the whole log could be slow on a busy machine.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const EVENT_LIMIT = 4000;
/// ```
const EVENT_LIMIT: usize = 4000;
/// What:
/// `ENTRIES_SHOWN: usize` is the number of entries printed;
/// `allow` numbers refer to this list.
/// Why:
/// a person can only act on a manageable numbered list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ENTRIES_SHOWN = 30;
/// ```
const ENTRIES_SHOWN: usize = 30;
/// What:
/// `UNITS: [(char, u64); 3]` maps minute,
/// hour and day suffixes to seconds;
/// `u64` is a 64-bit unsigned integer whose siblings are `u32` and `u128`.
/// Why:
/// `parse_since` multiplies a typed count by the matching unit in seconds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const UNITS = [['m', 60], ['h', 3600], ['d', 86400]];
/// ```
const UNITS: [(char, u64); 3] = [('m', 60), ('h', 60 * 60), ('d', 24 * 60 * 60)];

/// What:
/// `fn parse_since` reads a length of time such as `30m`,
/// `6h` or `2d`.
/// Why:
/// the listing takes a human duration instead of a timestamp.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parseSince(text: string): Duration;
/// ```
fn parse_since(text: &str) -> Result<Duration> {
    // `text.chars().next_back()` takes the last character as the optional unit suffix.
    let unit = text.chars().next_back();
    // What: `.iter().find(...).and_then(...)` finds the matching unit entry and parses the count; `checked_mul` returns `None` on overflow and `ok()?` turns a parse failure into `None`.
    // Why: invalid text or an overflowing count becomes one clear validation error below.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const seconds = UNITS.find(([letter]) => letter === unit)?.seconds * Number(text.slice(0, -1));
    // ```
    let seconds = UNITS
        .iter()
        .find(|(letter, _)| return Some(*letter) == unit)
        .and_then(|(_, seconds)| {
            let count: u64 = text[..text.len() - 1].parse().ok()?;
            return count.checked_mul(*seconds);
        });
    // What: `seconds.map(Duration::from_secs).ok_or_else(|| { return WfwcError::Invalid(format!(...)); })` converts the optional seconds into a `Duration` or builds an error; `return` inside the closure makes the closure body explicit.
    // Why: the caller receives either a duration or the accepted forms.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (seconds === undefined) throw new Error(`${JSON.stringify(text)} is not a length of time such as 30m, 6h or 2d`);
    // return seconds;
    // ```
    return seconds.map(Duration::from_secs).ok_or_else(|| {
        return WfwcError::Invalid(format!(
            "{text:?} is not a length of time such as 30m, 6h or 2d"
        ));
    });
}

/// What:
/// `fn listing` returns the refused-connection entries newest first,
/// filtered and truncated for display.
/// Why:
/// both showing and allowing by number must use exactly the same numbered list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function listing(args: BlockedArgs): Blocked[];
/// ```
fn listing(args: &BlockedArgs) -> Result<Vec<Blocked>> {
    // `blocked::recent(parse_since(&args.since)?, EVENT_LIMIT)?` borrows the time text, converts it and reads recent events.
    let mut list = blocked::recent(parse_since(&args.since)?, EVENT_LIMIT)?;
    // `if let Some(needle) = &args.filter` borrows the optional filter text.
    if let Some(needle) = &args.filter {
        // `.to_lowercase()` copies the filter in lowercase for case-insensitive matching.
        let lowered = needle.to_lowercase();
        // `.retain(|b| { ... })` keeps entries whose program, address or port text contains the lowered needle.
        list.retain(|b| {
            return b.program.to_lowercase().contains(&lowered)
                || b.remote_address.contains(&lowered)
                || b.port == lowered;
        });
    }
    // `.truncate(ENTRIES_SHOWN)` keeps only the newest listed entries; `Ok(list)` wraps the owned vector as success.
    list.truncate(ENTRIES_SHOWN);
    return Ok(list);
}

/// What:
/// `fn run` dispatches the `blocked` subcommands show,
/// allow,
/// on and off.
/// Why:
/// the CLI enters one handler for every blocked operation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function run(firewall: FirewallBackend, args: BlockedArgs, json: boolean): void;
/// ```
pub fn run(
    firewall: &dyn FirewallBackend,
    args: &BlockedArgs,
    json: bool,
) -> Result<()> {
    // `match &args.action` borrows the optional subcommand; `None` shows the list and `Some(BlockedCommand::Allow { number, apply })` destructures the entry number and options.
    match &args.action {
        None => return show(args, json),
        Some(BlockedCommand::Allow {
            code,
            apply,
        }) => return allow(firewall, args, code, apply),
        Some(BlockedCommand::On) => {
            // `set_records_blocked(true)?` turns on Windows audit recording for refused connections.
            wfwc_core::audit::set_records_blocked(true)?;
            outln!(
                "{} refused connections are now recorded",
                paint(GOOD, "done:")
            );
        }
        Some(BlockedCommand::Off) => {
            // `set_records_blocked(false)?` turns recording off and reports success.
            wfwc_core::audit::set_records_blocked(false)?;
            outln!(
                "{} refused connections are no longer recorded",
                paint(GOOD, "done:")
            );
        }
    }
    return Ok(());
}

/// What:
/// `fn show` prints the refused connections as a numbered table or JSON list.
/// Why:
/// entry numbers in this list are what `blocked allow N` accepts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function show(args: BlockedArgs, json: boolean): void;
/// ```
fn show(
    args: &BlockedArgs,
    json: bool,
) -> Result<()> {
    // `listing(args)?` builds the filtered, truncated entry list.
    let list = listing(args)?;
    if json {
        return output::json(&list);
    }
    // `audit::records_blocked()?` reads whether Windows is recording refusals.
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
    // `output::table(&[...])` creates the shared table layout with seven headings.
    let mut table = output::table(&[
        "CODE",
        "WHEN",
        "WAY",
        "PROGRAM",
        "PORT",
        "OTHER SIDE",
        "TIMES",
    ]);
    // `.iter().enumerate()` borrows each entry with its zero-based index; `index + 1` is the printed entry number.
    for entry in &list {
        table.add_row(vec![
            Cell::new(blocked::code(entry)),
            Cell::new(local_time(&entry.last)),
            Cell::new(direction_word(entry.direction)),
            Cell::new(file_name(&entry.program)),
            Cell::new(format!("{} {}", protocol_word(entry.protocol), entry.port)),
            Cell::new(if entry.addresses > 1 {
                format!("{} addresses", entry.addresses)
            } else {
                entry.remote_address.clone()
            }),
            Cell::new(entry.times),
        ]);
    }
    outln!("{table}");
    output::hint("allow one with: wfwc blocked allow <code>");
    return Ok(());
}

/// What:
/// `fn allow` creates the allow rule that entry `number` was missing.
/// Why:
/// the list gives numbers so a person can allow exactly what one refused connection tried.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function allow(firewall: FirewallBackend, args: BlockedArgs, number: number, apply: ApplyArgs): void;
/// ```
fn allow(
    firewall: &dyn FirewallBackend,
    args: &BlockedArgs,
    code: &str,
    apply: &ApplyArgs,
) -> Result<()> {
    // `listing(args)?` gets the same numbered list shown by `blocked`.
    let list = listing(args)?;
    // What: `number.checked_sub(1).and_then(|i| return list.get(i))` converts the one-based number to a zero-based index without underflow and borrows the entry; `let Some(entry) = ... else { ... }` returns a validation error when absent.
    // Why: an out-of-range number must explain the available list instead of panicking.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const entry = list[number - 1]; if (!entry) throw new Error(`there is no entry ${number} ...`);
    // ```
    let Some(entry) = list
        .iter()
        .find(|e| return blocked::code(e).eq_ignore_ascii_case(code))
    else {
        return Err(WfwcError::Invalid(format!(
            "there is no entry {code} in the last {}; run `wfwc blocked` to see the codes",
            args.since
        )));
    };
    // What: `std::path::Path::new(&entry.program).is_file().then(|| return entry.program.clone())` checks whether the program path still exists and clones it into `Some` when it does.
    // Why: a removed program cannot be named in a program rule, so the rule falls back to the port.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const program = fs.existsSync(entry.program) ? entry.program : null;
    // ```
    let program = std::path::Path::new(&entry.program)
        .is_file()
        .then(|| return entry.program.clone());
    // An incoming rule opens one port; an outgoing one names the program, or the port when Windows itself was calling.
    // `RuleDetail { protocol: entry.protocol, ..RuleDetail::default() }` fills the protocol and defaults the other fields.
    let mut detail = RuleDetail {
        protocol: entry.protocol,
        ..RuleDetail::default()
    };
    // `match entry.direction` chooses local port for incoming, remote port for an outgoing system call, or any protocol for an outgoing program rule.
    match entry.direction {
        Direction::In => detail.local_ports = entry.port.clone(),
        Direction::Out if program.is_none() => detail.remote_ports = entry.port.clone(),
        Direction::Out => detail.protocol = wfwc_core::model::PROTOCOL_ANY,
    }
    // What: `program.as_deref().map(program_stem).unwrap_or_else(|| return format!(...))` maps an optional owned program to a borrowed stem or generates a port label; `return` inside the closure is explicit.
    // Why: the rule needs a readable default name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const what = program ? programStem(program) : `port ${entry.port}`;
    // ```
    let what = program
        .as_deref()
        .map(wfwc_core::scan_path::program_stem)
        .unwrap_or_else(|| return format!("port {}", entry.port));
    // `match entry.direction` chooses private and domain profiles for incoming, all profiles for outgoing.
    let profiles = match entry.direction {
        Direction::In => Profiles(Profiles::PRIVATE.0 | Profiles::DOMAIN.0),
        Direction::Out => Profiles::ALL,
    };
    // What: `program.clone().unwrap_or_else(|| return format!(...))` copies the optional program text or builds a protocol-and-port subject; `protocol_word` and `entry.port` fill the text.
    // Why: the human summary and journal label need one subject phrase.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const subject = program ?? `${protocolWord(entry.protocol)} port ${entry.port}`;
    // ```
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
    // `if apply.dry_run || (!apply.yes && !crate::confirm::ask("Create this rule?")?)` stops for a preview or a declined prompt.
    if apply.dry_run || (!apply.yes && !crate::confirm::ask("Create this rule?")?) {
        outln!("nothing was changed");
        return Ok(());
    }
    // `build_manual(&what, program, entry.direction, Action::Allow, profiles, detail)?` builds the allow rule and returns early on validation failure.
    let rule = build_manual(
        &what,
        program,
        entry.direction,
        Action::Allow,
        profiles,
        detail,
    )?;
    // `match &rule.program` borrows the built rule's optional program to build a conflict-warning target.
    let target = match &rule.program {
        Some(path) => Target::Program(path.clone()),
        None => Target::Port {
            port: entry.port.parse().unwrap_or_default(),
            protocol: entry.protocol,
        },
    };
    // `crate::confirm::change(...)` creates the rule through the firewall and records it; `vec![rule.clone()]` passes a one-element owned copy.
    crate::confirm::change(
        firewall,
        format!("blocked allow {subject}"),
        Vec::new(),
        vec![rule.clone()],
    )?;
    outln!("{} rule created", paint(GOOD, "done:"));
    // `std::slice::from_ref(&rule)` borrows the one rule as a slice without cloning; `warn_about_blocks` reports any block rule that still wins.
    crate::cmd_allow::warn_about_blocks(firewall, &target, std::slice::from_ref(&rule))?;
    output::hint("take it back with: wfwc undo");
    return Ok(());
}

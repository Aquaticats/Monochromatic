//! What:
//! `wfwc allow` and `wfwc block` create rules for a port,
//! program or folder target.
//! Why:
//! both commands share target parsing,
//! rule planning,
//! preview reporting and block-conflict warnings.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function run(firewall: FirewallBackend, args: TargetArgs, action: Action, json: boolean): void;
//! ```

/// What:
/// imports `Result`,
/// the crate's success-or-error return type.
/// Why:
/// target parsing,
/// planning and firewall writes can fail.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // failures throw.
/// ```
use wfwc_core::Result;
/// What:
/// imports `FirewallBackend` and `NewRule`;
/// the first is the firewall trait and the second is a rule ready to add.
/// Why:
/// these commands list existing rules for conflict warnings and create new rules through the trait.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { FirewallBackend, NewRule } from './backend';
/// ```
use wfwc_core::backend::{
    FirewallBackend,
    NewRule,
};
/// What:
/// imports `build_manual`,
/// the helper that validates and builds a manual rule from fields.
/// Why:
/// every planned rule is built through the same validation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { buildManual } from './compose';
/// ```
use wfwc_core::compose::build_manual;
/// What:
/// imports `Action`,
/// `Direction`,
/// `Profiles` and `RuleDetail` from the core model.
/// Why:
/// planning fills a rule detail and chooses direction and profile defaults.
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
/// imports `TargetArgs` and `profiles_or` from the parsed arguments module.
/// Why:
/// `run` reads target options from `TargetArgs` and resolves profile lists through `profiles_or`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { TargetArgs } from './args';
/// import { profilesOr } from './args';
/// ```
use crate::args::{
    TargetArgs,
    profiles_or,
};
/// What:
/// imports the output helpers `self`,
/// `GOOD`,
/// `WARN`,
/// `direction_word` and `paint`.
/// Why:
/// previews and results use the shared JSON printer,
/// colours and direction words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { json, GOOD, WARN, directionWord, paint } from './output';
/// ```
use crate::output::{
    self,
    GOOD,
    WARN,
    direction_word,
    paint,
};
/// What:
/// imports `Created`,
/// the JSON record for one created or previewed rule.
/// Why:
/// `report --json` builds its output from that record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Created } from './reports';
/// ```
use crate::reports::Created;
/// What:
/// imports `Target`,
/// the parsed port,
/// program or folder enum.
/// Why:
/// `run` parses the target text once before planning or delegating to folder rules.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Target } from './target';
/// ```
use crate::target::Target;

/// What:
/// `LAN_WORD: &str` is the address word people type for only my own network.
/// Why:
/// `addresses` recognizes `lan` and maps it to Windows' local subnet name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LAN_WORD = 'lan';
/// ```
const LAN_WORD: &str = "lan";
/// What:
/// `LOCAL_SUBNET: &str` is the firewall's name for the local network.
/// Why:
/// Windows rules use `LocalSubnet` in their remote-address field.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LOCAL_SUBNET = 'LocalSubnet';
/// ```
const LOCAL_SUBNET: &str = "LocalSubnet";

/// What:
/// `fn addresses` turns the `--from` value into the firewall's address list.
/// Why:
/// people type `lan` or `any`,
/// while Windows expects `LocalSubnet` or an empty wildcard list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function addresses(from: string | null): string;
/// ```
pub fn addresses(from: Option<&str>) -> String {
    // `match from` handles the absent option, the recognized words and any explicit address text; `.to_string()` copies each result into an owned string.
    return match from {
        None => String::new(),
        Some(text) if text.eq_ignore_ascii_case("any") => String::new(),
        Some(text) if text.eq_ignore_ascii_case(LAN_WORD) => LOCAL_SUBNET.to_string(),
        Some(text) => text.to_string(),
    };
}

/// What:
/// `fn run` creates the rules that allow or block the target.
/// Why:
/// it is the shared handler for both `allow` and `block`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function run(firewall: FirewallBackend, args: TargetArgs, action: Action, json: boolean): void;
/// ```
pub fn run(
    firewall: &dyn FirewallBackend,
    args: &TargetArgs,
    action: Action,
    json: bool,
) -> Result<()> {
    // `Target::parse(&args.target)?` borrows the typed target text and returns the parsed target or an error.
    let target = Target::parse(&args.target)?;
    // `if let Target::Folder(folder) = &target` extracts the folder path by reference and delegates to folder-rule creation.
    if let Target::Folder(folder) = &target {
        return crate::cmd_folders::add(firewall, folder, args, action, json);
    }
    // `plan(&target, args, action)?` borrows the target and options and returns the rules to create.
    let rules = plan(&target, args, action)?;
    // `match action` picks the past-tense verb stored in the journal label.
    let verb = match action {
        Action::Allow => "allow",
        Action::Block => "block",
    };
    if args.apply.dry_run {
        // `report(&rules, args, false, json)` borrows the planned rules and options and prints a preview.
        return report(&rules, args, false, json);
    }
    // `crate::confirm::change(...)` creates the rules through the firewall and records them for undo; `rules.clone()` passes owned copies while keeping the original list.
    crate::confirm::change(
        firewall,
        format!("{verb} {}", args.target),
        Vec::new(),
        rules.clone(),
    )?;
    report(&rules, args, true, json)?;
    if !json && action == Action::Allow {
        // `warn_about_blocks(firewall, &target, &rules)?` checks existing rules for a block that still wins.
        warn_about_blocks(firewall, &target, &rules)?;
    }
    return Ok(());
}

/// What:
/// `fn plan` returns the rules to create for a target.
/// Why:
/// a port is about others reaching this computer and defaults to incoming,
/// while a program defaults to both directions,
/// and an incoming allow leaves public networks out unless asked for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function plan(target: Target, args: TargetArgs, action: Action): NewRule[];
/// ```
fn plan(
    target: &Target,
    args: &TargetArgs,
    action: Action,
) -> Result<Vec<NewRule>> {
    // What: `let directions: &[Direction] = if ... { &[...] } else ...;` chooses a borrowed slice of one or two directions from the flags and target kind.
    // Why: port rules default to incoming, program rules default to both directions.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const directions = args.inbound ? [In] : args.outbound ? [Out] : target.kind === 'Port' ? [In] : [In, Out];
    // ```
    let directions: &[Direction] = if args.inbound {
        &[Direction::In]
    } else if args.outbound {
        &[Direction::Out]
    } else if matches!(target, Target::Port { .. }) {
        &[Direction::In]
    } else {
        &[Direction::In, Direction::Out]
    };
    // `let mut rules = Vec::new();` collects one rule per direction.
    let mut rules = Vec::new();
    // `for direction in directions` borrows each direction from the slice; `*direction` copies the enum value.
    for direction in directions {
        // `if action == Action::Allow && *direction == Direction::In` selects the default profiles: private and domain for incoming allow, all for the rest.
        let fallback = if action == Action::Allow && *direction == Direction::In {
            Profiles(Profiles::PRIVATE.0 | Profiles::DOMAIN.0)
        } else {
            Profiles::ALL
        };
        // What: `RuleDetail { remote_addresses: ..., ..RuleDetail::default() }` builds a detail record with addresses filled and default values for other fields; `addresses(args.from.as_deref())` borrows the optional `--from` text.
        // Why: each planned rule starts from the same empty detail and differs only in the fields set below.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const detail = { ...defaultRuleDetail(), remoteAddresses: addresses(args.from ?? null) };
        // ```
        let mut detail = RuleDetail {
            remote_addresses: addresses(args.from.as_deref()),
            ..RuleDetail::default()
        };
        // `let (program, what) = match target { ... };` extracts an optional program path and a label from the target variant.
        let (program, what) = match target {
            Target::Port {
                port,
                protocol,
            } => {
                detail.protocol = *protocol;
                // `match direction` sets local or remote ports depending on which side initiated the traffic.
                match direction {
                    Direction::In => detail.local_ports = port.to_string(),
                    Direction::Out => detail.remote_ports = port.to_string(),
                }
                // `(None, format!("port {port}"))` returns no program and a generated label for a port target.
                (None, format!("port {port}"))
            }
            Target::Program(path) | Target::Folder(path) => {
                // `(Some(path.clone()), program_stem(path))` clones the path into the optional program field and derives the default label from the file stem.
                (Some(path.clone()), wfwc_core::scan_path::program_stem(path))
            }
        };
        // `args.name.clone().unwrap_or(what)` copies an explicit name or uses the generated label.
        let label = args.name.clone().unwrap_or(what);
        // `rules.push(build_manual(...)?);` builds and validates the rule and appends it to the result; borrowed arguments stay owned elsewhere.
        rules.push(build_manual(
            &label,
            program,
            *direction,
            action,
            profiles_or(&args.profile, fallback),
            detail,
        )?);
    }
    return Ok(rules);
}

/// What:
/// `fn report` prints the rules that were,
/// or would be,
/// created.
/// Why:
/// previews and completed creations share the same JSON and human-readable output.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function report(rules: NewRule[], args: TargetArgs, done: boolean, json: boolean): void;
/// ```
fn report(
    rules: &[NewRule],
    args: &TargetArgs,
    done: bool,
    json: bool,
) -> Result<()> {
    if json {
        // What: `.iter().map(|r| { return Created { ... }; }).collect()` builds one JSON record per rule; `.clone()` copies each owned field from the borrowed rule.
        // Why: the JSON record owns its strings while the planned rules stay borrowed for the rest of the call.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const view = rules.map(r => ({ name: r.name, direction: directionWord(r.direction), action: r.action, profiles: r.profiles.label(), program: r.program, applied: done }));
        // ```
        let view: Vec<_> = rules
            .iter()
            .map(|r| {
                return Created {
                    name: r.name.clone(),
                    direction: direction_word(r.direction),
                    action: r.action,
                    profiles: r.profiles.label(),
                    program: r.program.clone(),
                    applied: done,
                };
            })
            .collect();
        return output::json(&view);
    }
    // `for rule in rules` borrows each rule; the matches choose side, address and action words for one output line.
    for rule in rules {
        let side = match rule.direction {
            Direction::In => "coming in",
            Direction::Out => "going out",
        };
        let from = if rule.detail.remote_addresses.is_empty() {
            "any address"
        } else {
            rule.detail.remote_addresses.as_str()
        };
        // `if done { paint(GOOD, "done:") } else { paint(WARN, "would add:") }` picks the lead words and colour.
        let lead = if done {
            paint(GOOD, "done:")
        } else {
            paint(WARN, "would add:")
        };
        outln!(
            "{lead} {} {} {side}, {from}, on {} networks",
            match rule.action {
                Action::Allow => "allow",
                Action::Block => "block",
            },
            args.target,
            if rule.profiles == Profiles::ALL {
                "all".to_string()
            } else {
                rule.profiles.label()
            },
        );
    }
    if done {
        output::hint("take it back with: wfwc undo");
    }
    return Ok(());
}

/// What:
/// `fn warn_about_blocks` warns when an existing block rule still wins over an added allow.
/// Why:
/// an allow does nothing while a block rule matches the same traffic,
/// so the person should be told.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function warnAboutBlocks(firewall: FirewallBackend, target: Target, added: NewRule[]): void;
/// ```
pub(crate) fn warn_about_blocks(
    firewall: &dyn FirewallBackend,
    target: &Target,
    added: &[NewRule],
) -> Result<()> {
    // `firewall.list_rules()?` reads existing rules so blockers can be found.
    let existing = firewall.list_rules()?;
    // `match target` extracts a program path only for program targets; port and folder targets compare by port and protocol.
    let program = match target {
        Target::Program(path) => Some(path.as_str()),
        Target::Port {
            ..
        }
        | Target::Folder(_) => None,
    };
    // `for new in added` borrows each newly added rule.
    for new in added {
        // What: `.iter().filter(|r| { ... })` borrows each existing rule and keeps enabled block rules in the same direction that match the same program or port; the closure returns `bool` from `match program`.
        // Why: only a block rule that matches the same traffic can override this allow.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const blockers = existing.filter(r => r.enabled && r.action === Block && r.direction === new.direction && matchesTraffic(r, new));
        // ```
        let blockers = existing.iter().filter(|r| {
            if !r.enabled || r.action != Action::Block || r.direction != new.direction {
                return false;
            }
            return match program {
                Some(path) => r
                    .program
                    .as_deref()
                    .is_some_and(|p| return p.eq_ignore_ascii_case(path)),
                None => {
                    r.program.is_none()
                        && r.detail.protocol == new.detail.protocol
                        && !new.detail.local_ports.is_empty()
                        && r.detail.local_ports == new.detail.local_ports
                }
            };
        });
        // `for rule in blockers` prints each matching blocker with its direction and readable name; `short_id(rule)` gives the command id.
        for rule in blockers {
            outln!(
                "{} a block rule still wins over this for {} connections: {}",
                paint(WARN, "warning:"),
                direction_word(rule.direction),
                wfwc_core::system_text::readable_name(&rule.name),
            );
            output::hint(&format!(
                "  switch it off with: wfwc disable {}",
                wfwc_core::rule_lookup::short_id(rule)
            ));
        }
    }
    return Ok(());
}

//! `wfwc allow` and `wfwc block`.

use wfwc_core::Result;
use wfwc_core::backend::{
    FirewallBackend,
    NewRule,
};
use wfwc_core::compose::build_manual;
use wfwc_core::model::{
    Action,
    Direction,
    Profiles,
    RuleDetail,
};

use crate::args::{
    TargetArgs,
    profiles_or,
};
use crate::output::{
    self,
    GOOD,
    WARN,
    direction_word,
    paint,
};
use crate::reports::Created;
use crate::target::Target;

/// The address word people type for "only my own network".
const LAN_WORD: &str = "lan";
/// The firewall's name for the local network.
const LOCAL_SUBNET: &str = "LocalSubnet";

/// Turn the `--from` value into the firewall's address list.
pub fn addresses(from: Option<&str>) -> String {
    return match from {
        None => String::new(),
        Some(text) if text.eq_ignore_ascii_case("any") => String::new(),
        Some(text) if text.eq_ignore_ascii_case(LAN_WORD) => LOCAL_SUBNET.to_string(),
        Some(text) => text.to_string(),
    };
}

/// Create the rules that allow or block the target.
pub fn run(
    firewall: &dyn FirewallBackend,
    args: &TargetArgs,
    action: Action,
    json: bool,
) -> Result<()> {
    let target = Target::parse(&args.target)?;
    if let Target::Folder(folder) = &target {
        return crate::cmd_folders::add(firewall, folder, args, action, json);
    }
    let rules = plan(&target, args, action)?;
    let verb = match action {
        Action::Allow => "allow",
        Action::Block => "block",
    };
    if args.apply.dry_run {
        return report(&rules, args, false, json);
    }
    crate::confirm::change(
        firewall,
        format!("{verb} {}", args.target),
        Vec::new(),
        rules.clone(),
    )?;
    report(&rules, args, true, json)?;
    if !json && action == Action::Allow {
        warn_about_blocks(firewall, &target, &rules)?;
    }
    return Ok(());
}

/// The rules to create.
///
/// A port is about others reaching this computer,
/// so it defaults to incoming.
/// A program defaults to both directions.
/// An incoming allow leaves public networks out unless they are asked for.
fn plan(
    target: &Target,
    args: &TargetArgs,
    action: Action,
) -> Result<Vec<NewRule>> {
    let directions: &[Direction] = if args.inbound {
        &[Direction::In]
    } else if args.outbound {
        &[Direction::Out]
    } else if matches!(target, Target::Port { .. }) {
        &[Direction::In]
    } else {
        &[Direction::In, Direction::Out]
    };
    let mut rules = Vec::new();
    for direction in directions {
        let fallback = if action == Action::Allow && *direction == Direction::In {
            Profiles(Profiles::PRIVATE.0 | Profiles::DOMAIN.0)
        } else {
            Profiles::ALL
        };
        let mut detail = RuleDetail {
            remote_addresses: addresses(args.from.as_deref()),
            ..RuleDetail::default()
        };
        let (program, what) = match target {
            Target::Port {
                port,
                protocol,
            } => {
                detail.protocol = *protocol;
                match direction {
                    Direction::In => detail.local_ports = port.to_string(),
                    Direction::Out => detail.remote_ports = port.to_string(),
                }
                (None, format!("port {port}"))
            }
            Target::Program(path) | Target::Folder(path) => {
                (Some(path.clone()), wfwc_core::scan_path::program_stem(path))
            }
        };
        let label = args.name.clone().unwrap_or(what);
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

/// Say what was,
/// or would be,
/// created.
fn report(
    rules: &[NewRule],
    args: &TargetArgs,
    done: bool,
    json: bool,
) -> Result<()> {
    if json {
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

/// An allow does nothing while a block rule matches the same traffic,
/// so say so.
pub(crate) fn warn_about_blocks(
    firewall: &dyn FirewallBackend,
    target: &Target,
    added: &[NewRule],
) -> Result<()> {
    let existing = firewall.list_rules()?;
    let program = match target {
        Target::Program(path) => Some(path.as_str()),
        Target::Port {
            ..
        }
        | Target::Folder(_) => None,
    };
    for new in added {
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

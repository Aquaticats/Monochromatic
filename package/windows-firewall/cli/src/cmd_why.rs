//! `wfwc why`:
//! can this port or program be reached,
//! and what decides it.

use wfwc_core::Result;
use wfwc_core::backend::{
    FirewallBackend,
    ProfilePolicy,
};
use wfwc_core::listeners::{
    self,
    Listener,
};
use wfwc_core::model::{
    Action,
    Direction,
    PROTOCOL_ANY,
    Profiles,
    Rule,
};
use wfwc_core::reach::{
    Traffic,
    Verdict,
    judge,
};
use wfwc_core::rule_lookup::short_id;
use wfwc_core::system_text::readable_name;

use crate::args::WhyArgs;
use crate::output::{
    self,
    BAD,
    DIM,
    GOOD,
    TITLE,
    WARN,
    paint,
    protocol_word,
};
use crate::reports::Reach;
use crate::target::Target;

/// Most deciding rules printed per network type.
const RULES_SHOWN: usize = 5;

/// The traffic questions to answer:
/// one for a port,
/// one per port a program listens on.
fn questions(
    target: &Target,
    direction: Direction,
    listening: &[Listener],
) -> Vec<Traffic> {
    return match target {
        Target::Port {
            port,
            protocol,
        } => {
            let holder = match direction {
                Direction::In => listening
                    .iter()
                    .find(|l| return l.port == *port && l.protocol == *protocol),
                Direction::Out => None,
            };
            vec![Traffic {
                direction,
                program: holder.map(|l| return l.program.clone()),
                port: Some(*port),
                protocol: *protocol,
                services: holder
                    .map(|l| return l.services.clone())
                    .unwrap_or_default(),
            }]
        }
        Target::Program(path) | Target::Folder(path) => {
            let mut found: Vec<Traffic> = listening
                .iter()
                .filter(|l| {
                    return direction == Direction::In && l.program.eq_ignore_ascii_case(path);
                })
                .filter(|l| return !l.this_computer_only)
                .map(|l| {
                    return Traffic {
                        direction,
                        program: Some(path.clone()),
                        port: Some(l.port),
                        protocol: l.protocol,
                        services: l.services.clone(),
                    };
                })
                .collect();
            found.dedup();
            if found.is_empty() {
                found.push(Traffic {
                    direction,
                    program: Some(path.clone()),
                    port: None,
                    protocol: PROTOCOL_ANY,
                    services: Vec::new(),
                });
            }
            found
        }
    };
}

/// Answer the question for every network type,
/// marking the ones in use.
pub fn run(
    firewall: &dyn FirewallBackend,
    args: &WhyArgs,
    json: bool,
) -> Result<()> {
    let target = Target::parse(&args.target)?;
    let direction = if args.outbound {
        Direction::Out
    } else {
        Direction::In
    };
    let listening = listeners::all();
    let rules = firewall.list_rules()?;
    let policies = firewall.policy()?;
    let networks = wfwc_core::network::connected()?;
    let in_use: Vec<Profiles> = networks.iter().map(|n| return n.profile).collect();

    let mut answers = Vec::new();
    for traffic in questions(&target, direction, &listening) {
        for policy in &policies {
            answers.push((traffic.clone(), *policy, judge(&rules, policy, &traffic)));
        }
    }
    if json {
        let view: Vec<_> = answers
            .iter()
            .map(|(traffic, policy, verdict)| {
                return Reach {
                    port: traffic.port,
                    program: traffic.program.clone(),
                    profile: policy.profile.label(),
                    in_use: in_use.contains(&policy.profile),
                    action: verdict.action,
                    rules: verdict.because.iter().map(short_id).collect(),
                };
            })
            .collect();
        return output::json(&view);
    }

    print_listening(&target, direction, &listening);
    let mut last: Option<Traffic> = None;
    for (traffic, policy, verdict) in &answers {
        if last.as_ref() != Some(traffic) {
            heading(traffic);
            last = Some(traffic.clone());
        }
        if in_use.contains(&policy.profile) {
            let names: Vec<&str> = networks
                .iter()
                .filter(|n| return n.profile == policy.profile)
                .map(|n| return n.name.as_str())
                .collect();
            print_verdict(policy, verdict, &names.join(", "), direction);
        }
    }
    suggest(&args.target, direction, &answers, &in_use);
    return Ok(());
}

/// Say whether anything is waiting on the port,
/// which matters before any rule does.
fn print_listening(
    target: &Target,
    direction: Direction,
    listening: &[Listener],
) {
    if direction != Direction::In {
        return;
    }
    let Target::Port {
        port,
        protocol,
    } = target
    else {
        return;
    };
    let holders: Vec<&Listener> = listening
        .iter()
        .filter(|l| return l.port == *port && l.protocol == *protocol)
        .collect();
    if holders.is_empty() {
        outln!(
            "{} no program is waiting on {} {port}, so nothing would answer even if the firewall allows it",
            paint(WARN, "note:"),
            protocol_word(*protocol)
        );
        return;
    }
    let local_only = holders.iter().all(|l| return l.this_computer_only);
    for holder in holders {
        outln!(
            "{} {port} is held by {}",
            protocol_word(*protocol),
            holder.program
        );
    }
    if local_only {
        outln!(
            "{} it only accepts connections from this computer; no firewall rule changes that",
            paint(WARN, "note:")
        );
    }
}

/// Title line of one question.
fn heading(traffic: &Traffic) {
    let port = traffic
        .port
        .map(|p| return format!("{} {p}", protocol_word(traffic.protocol)))
        .unwrap_or_else(|| return "any port".to_string());
    let side = match traffic.direction {
        Direction::In => "coming in",
        Direction::Out => "going out",
    };
    outln!();
    outln!("{}", paint(TITLE, &format!("{port}, {side}")));
}

/// The answer on one network in use.
fn print_verdict(
    policy: &ProfilePolicy,
    verdict: &Verdict,
    network: &str,
    direction: Direction,
) {
    let word = match (verdict.action, verdict.limited) {
        (Action::Allow, false) => paint(GOOD, "allowed"),
        (Action::Allow, true) => paint(WARN, "allowed only from some addresses"),
        (Action::Block, _) => paint(BAD, "blocked"),
    };
    outln!("  on {network} ({}): {word}", policy.profile.label());
    if !policy.enabled {
        outln!("    the firewall is off for this network type");
    } else if verdict.because.is_empty() {
        let side = match direction {
            Direction::In => "incoming",
            Direction::Out => "outgoing",
        };
        outln!("    no rule covers it, and the default for {side} connections applies");
    }
    for rule in verdict.because.iter().take(RULES_SHOWN) {
        outln!("    {}", describe(rule));
    }
    if verdict.because.len() > RULES_SHOWN {
        outln!(
            "    {}",
            paint(
                DIM,
                &format!("and {} more rules", verdict.because.len() - RULES_SHOWN)
            )
        );
    }
}

/// One deciding rule on one line.
fn describe(rule: &Rule) -> String {
    let from = &rule.detail.remote_addresses;
    let scope = if from.is_empty() || from == "*" {
        String::new()
    } else {
        format!(", only {from}")
    };
    return format!(
        "rule {} \"{}\"{scope}",
        short_id(rule),
        readable_name(&rule.name)
    );
}

/// The command that would change the answer on a network in use.
fn suggest(
    target: &str,
    direction: Direction,
    answers: &[(Traffic, ProfilePolicy, Verdict)],
    in_use: &[Profiles],
) {
    let blocked = answers.iter().find(|(_, policy, verdict)| {
        return in_use.contains(&policy.profile) && verdict.action == Action::Block;
    });
    let Some((_, policy, verdict)) = blocked else {
        return;
    };
    outln!();
    if let Some(rule) = verdict.because.first() {
        output::hint(&format!("to lift it: wfwc disable {}", short_id(rule)));
        return;
    }
    let side = if direction == Direction::Out {
        " --out"
    } else {
        ""
    };
    let profile = policy.profile.label();
    output::hint(&format!(
        "to allow it: wfwc allow \"{target}\"{side} --profile {profile}"
    ));
}

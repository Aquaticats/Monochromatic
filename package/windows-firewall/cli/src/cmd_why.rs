//! What:
//! `wfwc why` answers whether a port or program can be reached and what decides it.
//! Why:
//! a person debugging a blocked connection needs the deciding rules and the command that lifts them.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function run(firewall: FirewallBackend, args: WhyArgs, json: boolean): void;
//! ```

/// What:
/// imports `Result`,
/// the crate's success-or-error return type.
/// Why:
/// target parsing,
/// firewall listing and policy reads can fail.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // failures throw.
/// ```
use wfwc_core::Result;
/// What:
/// imports `FirewallBackend` and `ProfilePolicy`;
/// the first is the firewall trait and the second holds one profile's firewall settings.
/// Why:
/// `run` reads rules and policies through the trait and prints policies in its verdicts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { FirewallBackend, ProfilePolicy } from './backend';
/// ```
use wfwc_core::backend::{
    FirewallBackend,
    ProfilePolicy,
};
/// What:
/// imports `self` and `Listener` from the listeners module;
/// `Listener` is one listening socket record.
/// Why:
/// `why` checks whether a program holds a port and answers per listening socket.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { all, type Listener } from './listeners';
/// ```
use wfwc_core::listeners::{
    self,
    Listener,
};
/// What:
/// imports `Action`,
/// `Direction`,
/// `PROTOCOL_ANY`,
/// `Profiles` and `Rule` from the core model.
/// Why:
/// questions carry direction and protocol and verdicts read rule actions and profiles.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Action, Direction, Profiles, Rule } from './model';
/// import { PROTOCOL_ANY } from './model';
/// ```
use wfwc_core::model::{
    Action,
    Direction,
    PROTOCOL_ANY,
    Profiles,
    Rule,
};
/// What:
/// imports `Traffic`,
/// `Verdict` and `judge` from the reachability module;
/// `judge` applies rules and policy to traffic.
/// Why:
/// `why` builds traffic questions,
/// judges them and prints the verdicts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Traffic, judge, type Verdict } from './reach';
/// ```
use wfwc_core::reach::{
    Traffic,
    Verdict,
    judge,
};
/// What:
/// imports `short_id`,
/// the helper that extracts a rule's short id.
/// Why:
/// verdicts and hints show deciding rule ids and disable commands.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { shortId } from './rule_lookup';
/// ```
use wfwc_core::rule_lookup::short_id;
/// What:
/// imports `readable_name`,
/// the helper that resolves Windows resource references in a name.
/// Why:
/// printed deciding rules use readable names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readableName } from './system_text';
/// ```
use wfwc_core::system_text::readable_name;

/// What:
/// imports `WhyArgs`,
/// the parsed target and direction options for `why`.
/// Why:
/// `run` reads the target text and outbound flag from it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { WhyArgs } from './args';
/// ```
use crate::args::WhyArgs;
/// What:
/// imports the output helpers `self`,
/// `BAD`,
/// `DIM`,
/// `GOOD`,
/// `TITLE`,
/// `WARN`,
/// `paint` and `protocol_word`.
/// Why:
/// verdicts use shared colours,
/// titles,
/// hints,
/// JSON and protocol words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { json, BAD, DIM, GOOD, TITLE, WARN, paint, protocolWord } from './output';
/// ```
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
/// What:
/// imports `Reach`,
/// the JSON record for one reachability answer.
/// Why:
/// `why --json` builds its output from that record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Reach } from './reports';
/// ```
use crate::reports::Reach;
/// What:
/// imports `Target`,
/// the parsed port,
/// program or folder enum.
/// Why:
/// `run` parses the typed target before building traffic questions.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Target } from './target';
/// ```
use crate::target::Target;

/// What:
/// `RULES_SHOWN: usize` is the most deciding rules printed per network type.
/// Why:
/// a verdict with many matching rules should stay readable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RULES_SHOWN = 5;
/// ```
const RULES_SHOWN: usize = 5;

/// What:
/// `fn questions` builds the traffic questions to answer:
/// one for a port,
/// or one per listening port for a program.
/// Why:
/// `why` answers for specific traffic rather than one abstract target.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function questions(target: Target, direction: Direction, listening: Listener[]): Traffic[];
/// ```
fn questions(
    target: &Target,
    direction: Direction,
    listening: &[Listener],
) -> Vec<Traffic> {
    // `match target` builds a vector of traffic questions for the port, program or folder variant.
    return match target {
        Target::Port {
            port,
            protocol,
        } => {
            // `match direction` finds the listening holder only for incoming traffic; outgoing port questions have no holder.
            let holder = match direction {
                Direction::In => listening
                    .iter()
                    .find(|l| return l.port == *port && l.protocol == *protocol),
                Direction::Out => None,
            };
            // `vec![Traffic { ... }]` builds the single question; `holder.map(...)` clones the holder's program or services when a holder exists.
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
            // What: `.iter().filter(...).filter(...).map(...).collect()` keeps listeners matching the incoming program path and reachable from outside, and maps them to traffic questions.
            // Why: a program can listen on several ports and each needs its own question.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // let found = listening.filter(l => direction === In && l.program.toLowerCase() === path.toLowerCase() && !l.thisComputerOnly).map(l => ({ ... }));
            // ```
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
                // `found.push(Traffic { ... })` adds one program-level question with no port when nothing listens.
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

/// What:
/// `fn run` answers the question for every network type and marks the ones in use.
/// Why:
/// it is the handler for `wfwc why`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function run(firewall: FirewallBackend, args: WhyArgs, json: boolean): void;
/// ```
pub fn run(
    firewall: &dyn FirewallBackend,
    args: &WhyArgs,
    json: bool,
) -> Result<()> {
    // `Target::parse(&args.target)?` parses the typed target; `if args.outbound { Out } else { In }` chooses the direction.
    let target = Target::parse(&args.target)?;
    let direction = if args.outbound {
        Direction::Out
    } else {
        Direction::In
    };
    // `listeners::all()`, `firewall.list_rules()?`, `firewall.policy()?` and `network::connected()?` gather the inputs.
    let listening = listeners::all();
    let rules = firewall.list_rules()?;
    let policies = firewall.policy()?;
    let networks = wfwc_core::network::connected()?;
    // `.iter().map(|n| return n.profile).collect()` borrows each connected network and collects its profile.
    let in_use: Vec<Profiles> = networks.iter().map(|n| return n.profile).collect();

    // `let mut answers = Vec::new();` collects one verdict per traffic question and policy pair.
    let mut answers = Vec::new();
    // `for traffic in questions(&target, direction, &listening)` owns each question; the inner loop borrows each policy and calls `judge`.
    for traffic in questions(&target, direction, &listening) {
        for policy in &policies {
            // `traffic.clone()` copies the traffic and `*policy` copies the policy into the tuple, `judge` borrows rules and both values.
            answers.push((traffic.clone(), *policy, judge(&rules, policy, &traffic)));
        }
    }
    if json {
        // `.iter().map(|(traffic, policy, verdict)| { ... }).collect()` converts each answer tuple into a `Reach` record; `in_use.contains` checks whether the profile is connected.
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
    // `let mut last: Option<Traffic> = None;` remembers the previous question so its heading prints once.
    let mut last: Option<Traffic> = None;
    // `for (traffic, policy, verdict) in &answers` borrows each tuple; when the traffic changes it prints a new heading and updates `last`.
    for (traffic, policy, verdict) in &answers {
        if last.as_ref() != Some(traffic) {
            heading(traffic);
            last = Some(traffic.clone());
        }
        if in_use.contains(&policy.profile) {
            // `.iter().filter(|n| return n.profile == policy.profile).map(|n| return n.name.as_str()).collect()` gathers connected network names for this profile.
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

/// What:
/// `fn print_listening` says whether anything is waiting on the port,
/// which matters before any rule does.
/// Why:
/// an allowed port with no listener would not answer anyway.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function printListening(target: Target, direction: Direction, listening: Listener[]): void;
/// ```
fn print_listening(
    target: &Target,
    direction: Direction,
    listening: &[Listener],
) {
    if direction != Direction::In {
        return;
    }
    // `let Target::Port { port, protocol } = target else { return; };` extracts the port and protocol or returns for program and folder targets.
    let Target::Port {
        port,
        protocol,
    } = target
    else {
        return;
    };
    // `.iter().filter(|l| return l.port == *port && l.protocol == *protocol).collect()` borrows every listener matching the port and protocol.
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
    // `.iter().all(|l| return l.this_computer_only)` checks whether every holder is local-only.
    let local_only = holders.iter().all(|l| return l.this_computer_only);
    // `for holder in holders` borrows each holder reference and prints its program.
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

/// What:
/// `fn heading` prints the title line of one question.
/// Why:
/// answers for several ports need a heading naming the port and direction.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function heading(traffic: Traffic): void;
/// ```
fn heading(traffic: &Traffic) {
    // `.port.map(|p| return format!(...)).unwrap_or_else(|| return "any port".to_string())` formats the port or falls back to the any-port word.
    let port = traffic
        .port
        .map(|p| return format!("{} {p}", protocol_word(traffic.protocol)))
        .unwrap_or_else(|| return "any port".to_string());
    // `match traffic.direction` chooses the side words for the title.
    let side = match traffic.direction {
        Direction::In => "coming in",
        Direction::Out => "going out",
    };
    outln!();
    outln!("{}", paint(TITLE, &format!("{port}, {side}")));
}

/// What:
/// `fn print_verdict` prints the answer on one network in use.
/// Why:
/// each network type can have a different action and deciding rules.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function printVerdict(policy: ProfilePolicy, verdict: Verdict, network: string, direction: Direction): void;
/// ```
fn print_verdict(
    policy: &ProfilePolicy,
    verdict: &Verdict,
    network: &str,
    direction: Direction,
) {
    // `match (verdict.action, verdict.limited)` chooses the coloured allowed, limited-allowed or blocked words.
    let word = match (verdict.action, verdict.limited) {
        (Action::Allow, false) => paint(GOOD, "allowed"),
        (Action::Allow, true) => paint(WARN, "allowed only from some addresses"),
        (Action::Block, _) => paint(BAD, "blocked"),
    };
    outln!("  on {network} ({}): {word}", policy.profile.label());
    if !policy.enabled {
        outln!("    the firewall is off for this network type");
    } else if verdict.because.is_empty() {
        // `match direction` chooses the incoming or outgoing word for the default-rule explanation.
        let side = match direction {
            Direction::In => "incoming",
            Direction::Out => "outgoing",
        };
        outln!("    no rule covers it, and the default for {side} connections applies");
    }
    // `.iter().take(RULES_SHOWN)` borrows at most five deciding rules and prints `describe(rule)` for each.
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

/// What:
/// `fn describe` formats one deciding rule on one line.
/// Why:
/// a verdict line names the rule id,
/// readable name and optional address restriction.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function describe(rule: Rule): string;
/// ```
fn describe(rule: &Rule) -> String {
    // `let from = &rule.detail.remote_addresses;` borrows the rule's remote-address text.
    let from = &rule.detail.remote_addresses;
    // `if from.is_empty() || from == "*" { String::new() } else { format!(", only {from}") }` adds a restriction note only for concrete addresses.
    let scope = if from.is_empty() || from == "*" {
        String::new()
    } else {
        format!(", only {from}")
    };
    // `format!("rule {} \"{}\"{scope}", short_id(rule), readable_name(&rule.name))` builds the owned line.
    return format!(
        "rule {} \"{}\"{scope}",
        short_id(rule),
        readable_name(&rule.name)
    );
}

/// What:
/// `fn suggest` prints the command that would change the answer on a network in use.
/// Why:
/// a blocked verdict should point directly at disabling a blocker or allowing the target.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function suggest(target: string, direction: Direction, answers: [Traffic, ProfilePolicy, Verdict][], inUse: Profiles[]): void;
/// ```
fn suggest(
    target: &str,
    direction: Direction,
    answers: &[(Traffic, ProfilePolicy, Verdict)],
    in_use: &[Profiles],
) {
    // What: `.iter().find(|(_, policy, verdict)| { ... })` looks for the first answer on a connected profile whose action is block.
    // Why: only a blocked connected network needs a command suggestion.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const blocked = answers.find(([, policy, verdict]) => inUse.includes(policy.profile) && verdict.action === Block);
    // ```
    let blocked = answers.iter().find(|(_, policy, verdict)| {
        return in_use.contains(&policy.profile) && verdict.action == Action::Block;
    });
    // `let Some((_, policy, verdict)) = blocked else { return; };` extracts the answer tuple or stops for an allowed target.
    let Some((_, policy, verdict)) = blocked else {
        return;
    };
    outln!();
    // `.first()` borrows the first deciding rule; if there is one, the hint says to disable it by short id.
    if let Some(rule) = verdict.because.first() {
        output::hint(&format!("to lift it: wfwc disable {}", short_id(rule)));
        return;
    }
    // `if direction == Direction::Out { " --out" } else { "" }` builds the optional direction flag for the allow hint.
    let side = if direction == Direction::Out {
        " --out"
    } else {
        ""
    };
    // `policy.profile.label()` borrows the profile label for the allow command hint.
    let profile = policy.profile.label();
    output::hint(&format!(
        "to allow it: wfwc allow \"{target}\"{side} --profile {profile}"
    ));
}

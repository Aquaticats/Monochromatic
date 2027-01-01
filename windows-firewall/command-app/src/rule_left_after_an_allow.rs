//! What:
//!     Finding out whether a rule of Windows or of another program is still in the way
//!     of a program that was just allowed.
//! Why:
//!     Windows lets a block win over an allow.
//!     A rule for one port or address stays when its program is allowed,
//!     and "Done."
//!     alone would hide that it still blocks something.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export type RuleLeft = { ruleName: string; program: ProgramMatch; blocksEverything: boolean }
//! export function ruleLeftAfterAnAllow(env: Environment, changed: Rule | undefined): RuleLeft | undefined
//! ```

/// What:
///     `crate::environment::Environment` is everything a command asks of the PC.
/// Why:
///     The rules are read again after the change,
///     because only then it shows what is left.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Environment } from './environment.ts';
/// ```
use crate::environment::Environment;
/// What:
///     `crate::other_rules::{ remaining_blocking_rule_for, whole_program_blocking_rules }` find
///     any block about a program,
///     and those that keep it off the internet as a whole.
/// Why:
///     The two get different sentences.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { remainingBlockingRuleFor, wholeProgramBlockingRules } from './other_rules.ts';
/// ```
use crate::other_rules::{
    remaining_blocking_rule_for,
    whole_program_blocking_rules,
};
/// What:
///     `wfwc_rule_core::{ Action, ProgramMatch, ProgramSource, Rule, Target, WindowsPath, is_shared_service_host }`
///     are a decision with its parts,
///     and a program as the screens name it.
/// Why:
///     The decision holds only a path and a signer,
///     and a screen takes a whole program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Action, ProgramMatch, ProgramSource, Rule, Target, WindowsPath, isSharedServiceHost } from 'wfwc_rule_core';
/// ```
use wfwc_rule_core::{
    Action,
    ProgramMatch,
    ProgramSource,
    Rule,
    Target,
    WindowsPath,
    is_shared_service_host,
};
/// What:
///     `wfwc_service_messages::OtherRule` is a rule of Windows or another program.
/// Why:
///     The list to search holds these.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { OtherRule } from 'wfwc_service_messages';
/// ```
use wfwc_service_messages::OtherRule;

/// What:
///     `RuleLeft` is one rule that still blocks a program after it was allowed.
/// Why:
///     A person is told its name,
///     and whether the program gets out at all.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RuleLeft = { ruleName: string; program: ProgramMatch; blocksEverything: boolean };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct RuleLeft {
    /// The name Windows shows for the rule.
    pub(crate) rule_name: String,
    /// The program that was allowed.
    pub(crate) program: ProgramMatch,
    /// `true` when the program stays off the internet as a whole,
    /// `false` when only some of its connections are blocked.
    pub(crate) blocks_everything: bool,
}

/// What:
///     `rule_left_after_an_allow` looks for such a rule,
///     first for one that blocks everything.
///     It returns `None` when `changed` allows no program or nothing is in the way.
/// Why:
///     With both kinds left the program does not get out,
///     so the harmless one must not be named in its place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function ruleLeftAfterAnAllow(env: Environment, changed: Rule | undefined): RuleLeft | undefined
/// ```
pub(crate) fn rule_left_after_an_allow(
    env: &mut dyn Environment,
    changed: Option<&Rule>,
) -> Option<RuleLeft> {
    // `?` returns `None` from this function when there is no changed decision.
    let rule: &Rule = changed?;
    if rule.action != Action::Allow {
        return None;
    }
    let program: ProgramMatch = match &rule.target {
        Target::Program {
            path,
            signer,
            ..
        } => ProgramMatch {
            path: path.clone(),
            product_name: None,
            signer: signer.clone(),
            source: ProgramSource::GivenPath,
            refused_count: 0,
            runs_many_services: is_shared_service_host(path),
        },
        _ => return None,
    };
    // `.ok()?` leaves with `None` when the rules cannot be read:
    // the change itself worked,
    // and nothing is known that would have to be said.
    let rules: Vec<OtherRule> = env.all_other_rules().ok()?;
    let real_path: WindowsPath = env.program_real_path(&program.path);
    let whole: Vec<OtherRule> =
        whole_program_blocking_rules(rules.as_slice(), &program.path, &real_path);
    if let Some(blocking) = whole.first() {
        return Some(RuleLeft {
            rule_name: blocking.name.clone(),
            program,
            blocks_everything: true,
        });
    }
    let some: OtherRule = remaining_blocking_rule_for(rules.as_slice(), &program.path, &real_path)?;
    return Some(RuleLeft {
        rule_name: some.name,
        program,
        blocks_everything: false,
    });
}

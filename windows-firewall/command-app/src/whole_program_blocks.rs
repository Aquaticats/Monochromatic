//! What:
//!     Splitting the whole-program blocking rules of one allow into policy names and rules to delete.
//! Why:
//!     A rule read error leaves the allow working as before,
//!     while policy rules stop it and other blocking rules are deleted with undo.

/// What:
///     `crate::environment::Environment` reads other rules from the machine.
/// Why:
///     Only the host knows every rule of Windows and other programs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Environment } from './environment.ts';
/// ```
use crate::environment::Environment;
/// What:
///     `crate::other_rules::whole_program_blocking_rules` finds rules that keep one program off as a whole.
/// Why:
///     The allow question names every such rule and deletes the non-policy ones.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { wholeProgramBlockingRules } from './other_rules.ts';
/// ```
use crate::other_rules::whole_program_blocking_rules;
/// What:
///     `wfwc_rule_core::Action` says whether a change allows or blocks.
/// Why:
///     Only an allow deletes whole-program blocking rules.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Action } from 'wfwc_rule_core';
/// ```
use wfwc_rule_core::Action;
/// What:
///     `wfwc_rule_core::ProgramMatch` is one program file found by lookup.
/// Why:
///     Blocking rules are matched against the program's path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ProgramMatch } from 'wfwc_rule_core';
/// ```
use wfwc_rule_core::ProgramMatch;
/// What:
///     `wfwc_service_messages::OtherRule` is one rule made by Windows or another program.
/// Why:
///     The split keeps whole blocking rules for the confirmation and the combined change.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { OtherRule } from 'wfwc_service_messages';
/// ```
use wfwc_service_messages::OtherRule;

/// What:
///     `whole_program_blocks_for_allow` splits the whole-program blocking rules of one allow
///     into policy rule names that refuse it and other rules it deletes.
/// Why:
///     Policy rules cannot be changed here,
///     and other whole-program blocking rules go with the allow as one change.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function wholeProgramBlocksForAllow(env: Environment, action: Action,
///   program: ProgramMatch): [string[], OtherRule[]]
/// ```
pub(crate) fn whole_program_blocks_for_allow(
    env: &mut dyn Environment,
    action: Action,
    program: &ProgramMatch,
) -> (Vec<String>, Vec<OtherRule>) {
    // What: `whole_blocking` lists every whole-program blocking rule the allow question must name.
    // Why: Only an allow looks at blocking rules,
    // and Windows stores them under the program's real path.
    let mut whole_blocking: Vec<OtherRule> = Vec::new();
    if action == Action::Allow {
        let real_path: wfwc_rule_core::WindowsPath = env.program_real_path(&program.path);
        if let Ok(rules) = env.all_other_rules() {
            whole_blocking =
                whole_program_blocking_rules(rules.as_slice(), &program.path, &real_path);
        }
    }
    // `Vec::new()` starts the owned lists of policy names and removable rules.
    let mut managed_names: Vec<String> = Vec::new();
    let mut removable: Vec<OtherRule> = Vec::new();
    for rule in whole_blocking {
        if rule.managed {
            managed_names.push(rule.name.clone());
        } else {
            removable.push(rule);
        }
    }
    return (managed_names, removable);
}

//! What:
//! Evaluates compiled condition trees against text and a command's environment view.
//! Why:
//! Named rules test their own `when` against the text being looked at now.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function evaluateCondition(condition: Condition, text: string): boolean;
//! ```

/// What:
/// All rules,
/// ready to run,
/// with the files they came from.
/// Why:
/// A condition can ask about another rule,
/// which is found in here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CompiledProgram } from '../preparing_rules/rules_ready_to_run.ts';
/// ```
use crate::preparing_rules::rules_ready_to_run::CompiledProgram;

/// What:
/// A condition that is ready to test.
/// Why:
/// This is what gets decided,
/// and it can hold further conditions.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Condition } from '../preparing_rules/rules_ready_to_run.ts';
/// ```
use crate::preparing_rules::rules_ready_to_run::Condition;

/// What:
/// The variables one command would see.
/// Why:
/// A condition on a variable asks what the command would see,
/// which can differ from what is exported.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CommandEnvironment } from './variables_a_command_sees.ts';
/// ```
use crate::applying_rules_to_a_line::variables_a_command_sees::CommandEnvironment;

/// Evaluates one condition against the text and environment view a rule sees.
/// Why:
/// Rule references test another rule's `when` against the same text now.
pub(crate) fn evaluate_condition(
    condition: &Condition,
    program: &CompiledProgram,
    text: &str,
    environment: &CommandEnvironment,
    depth: usize,
) -> bool {
    if depth > program.rules.len() + 2 {
        return false;
    }
    return match condition {
        Condition::Pattern {
            regex,
            ..
        } => regex.is_match(text),
        Condition::Rule {
            target,
            ..
        } => evaluate_named_rule(*target, program, text, environment, depth + 1),
        Condition::Env {
            name,
            pattern,
            ..
        } => match environment.lookup(name) {
            None => false,
            Some(value) => match pattern {
                Some(regex) => regex.is_match(&value),
                None => true,
            },
        },
        Condition::All(items) => items
            .iter()
            .all(|item| return evaluate_condition(item, program, text, environment, depth)),
        Condition::Any(items) => items
            .iter()
            .any(|item| return evaluate_condition(item, program, text, environment, depth)),
        Condition::Not(inner) => !evaluate_condition(inner, program, text, environment, depth),
    };
}

/// What:
/// Tests a named rule's `when` against the current text.
/// Why:
/// Naming a rule tests its condition whether or not that rule acted;
/// a rewrite with no `when` tests its pattern.
fn evaluate_named_rule(
    target: usize,
    program: &CompiledProgram,
    text: &str,
    environment: &CommandEnvironment,
    depth: usize,
) -> bool {
    let Some(rule) = program.rules.get(target) else {
        return false;
    };
    if !rule.enabled {
        return false;
    }
    return match &rule.when {
        Some(condition) => evaluate_condition(condition, program, text, environment, depth),
        None => match &rule.rewrite {
            Some(rewrite) => rewrite.replace.is_match(text),
            None => true,
        },
    };
}

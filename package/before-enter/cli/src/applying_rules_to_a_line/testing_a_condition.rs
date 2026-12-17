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
/// One rule that is ready to run.
/// Why:
/// When a condition asks about another rule,
/// that rule tells what it would act on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CompiledRule } from '../preparing_rules/rules_ready_to_run.ts';
/// ```
use crate::preparing_rules::rules_ready_to_run::CompiledRule;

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

/// What:
/// Decides whether a condition is true for one text and the variables of its command.
/// Why:
/// Rules that ask about each other in a circle are off,
/// so this always comes to an end.
pub(crate) fn evaluate_condition(
    condition: &Condition,
    program: &CompiledProgram,
    text: &str,
    environment: &CommandEnvironment,
) -> bool {
    // What:
    // `match` picks the case for the kind of condition and lends what is inside it.
    // `all` and `any` ask the small function about one entry after another and stop as soon as they know.
    // Why:
    // Conditions hold further conditions,
    // so the function calls itself for those.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if ('all' in condition) return condition.all.every((item) => evaluateCondition(item, program, text, env));
    // ```
    return match condition {
        Condition::Pattern(regex) => regex.is_match(text),
        Condition::Rule(position) => would_act(*position, program, text, environment),
        Condition::Env {
            name,
            pattern,
        } => match (environment.lookup(name), pattern) {
            (None, _) => false,
            (Some(_), None) => true,
            (Some(value), Some(regex)) => regex.is_match(&value),
        },
        Condition::All(items) => items
            .iter()
            .all(|item| return evaluate_condition(item, program, text, environment)),
        Condition::Any(items) => items
            .iter()
            .any(|item| return evaluate_condition(item, program, text, environment)),
        Condition::Not(inner) => !evaluate_condition(inner, program, text, environment),
    };
}

/// What:
/// Whether another rule would act on this text.
/// Why:
/// Only its condition is asked,
/// on the text as it is now;
/// whether that rule already had its turn plays no part.
fn would_act(
    position: usize,
    program: &CompiledProgram,
    text: &str,
    environment: &CommandEnvironment,
) -> bool {
    let rule: &CompiledRule = &program.rules[position];
    // What:
    // `match` on a pair looks at both values at once,
    // and `_` fits anything.
    // Why:
    // A rule without a condition acts wherever its rewrite finds something.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (rule.when !== undefined) return evaluateCondition(rule.when, program, text, env);
    // return rule.rewrite?.replace.test(text) ?? true;
    // ```
    return match (&rule.when, &rule.rewrite) {
        (Some(condition), _) => evaluate_condition(condition, program, text, environment),
        (None, Some(rewrite)) => rewrite.replace.is_match(text),
        (None, None) => true,
    };
}

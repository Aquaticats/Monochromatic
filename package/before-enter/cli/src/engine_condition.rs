//! What:
//! Evaluates compiled condition trees against text and a command's environment view.
//! Why:
//! Named rules test their own `when` against the text being looked at now.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function evaluateCondition(condition: Condition, text: string): boolean;
//! ```

/// Imports a dependency this module uses.
use crate::environment::CommandEnvironment;
/// Imports a dependency this module uses.
use crate::rule_compile::CompiledProgram;
/// Imports a dependency this module uses.
use crate::rule_compile::Condition;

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

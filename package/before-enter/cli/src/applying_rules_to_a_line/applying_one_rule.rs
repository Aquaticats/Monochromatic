//! What:
//! Gives one rule its turn at a line.
//! Why:
//! A rule looks at all its commands first and then writes all its changes together,
//! so no change moves the text another one was found in.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function evaluateRule(rule: CompiledRule, program: CompiledProgram, line: string, context: EvalContext): Outcome;
//! ```

/// What:
/// Where one command stands in a line.
/// Why:
/// A rule for commands looks at each of these in turn.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CommandOccurrence } from '../reading_shell_text/commands_in_a_line.ts';
/// ```
use crate::reading_shell_text::commands_in_a_line::CommandOccurrence;

/// What:
/// Whether a rule looks at each command or at the whole line.
/// Why:
/// Decides whether the rule gets one text for each command or one for the whole line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { On } from '../reading_rule_files/rules_as_written.ts';
/// ```
use crate::reading_rule_files::rules_as_written::On;

/// What:
/// One variable to set or take away,
/// with its final value.
/// Why:
/// `explain` words setting a variable and taking one away differently.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CompiledEnvOp } from '../preparing_rules/rules_ready_to_run.ts';
/// ```
use crate::preparing_rules::rules_ready_to_run::CompiledEnvOp;

/// What:
/// All rules,
/// ready to run,
/// with the files they came from.
/// Why:
/// It is passed on,
/// for conditions that ask about other rules.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CompiledProgram } from '../preparing_rules/rules_ready_to_run.ts';
/// ```
use crate::preparing_rules::rules_ready_to_run::CompiledProgram;

/// What:
/// A rewrite with its pattern compiled.
/// Why:
/// It has the pattern to look for and the text to put in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CompiledRewrite } from '../preparing_rules/rules_ready_to_run.ts';
/// ```
use crate::preparing_rules::rules_ready_to_run::CompiledRewrite;

/// What:
/// One rule that is ready to run.
/// Why:
/// This is the rule whose turn it is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CompiledRule } from '../preparing_rules/rules_ready_to_run.ts';
/// ```
use crate::preparing_rules::rules_ready_to_run::CompiledRule;

/// What:
/// A function that finds where variables are written in front of a command.
/// Why:
/// Behind `sudo` the place is after its options,
/// so it is not simply where the command starts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { envInsertionOffset } from './variables_a_command_sees.ts';
/// ```
use crate::applying_rules_to_a_line::variables_a_command_sees::env_insertion_offset;

/// What:
/// The variables of a rule without those the person wrote in front of the command.
/// Why:
/// A variable that the person typed stays as it was typed,
/// so it is left out before anything is written.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { variablesToWrite } from './variables_a_command_sees.ts';
/// ```
use crate::applying_rules_to_a_line::variables_a_command_sees::variables_to_write;

/// What:
/// What made a change:
/// a rewrite,
/// variables,
/// or several rules in a row.
/// Why:
/// Parallel rules are compared later,
/// and then it matters that this change came from a pattern.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ChangeOrigin } from './what_a_rule_looks_at_and_changes.ts';
/// ```
use crate::applying_rules_to_a_line::what_a_rule_looks_at_and_changes::ChangeOrigin;

/// What:
/// What stays the same while one line is checked.
/// Why:
/// It says which shell it is and which part of the line may still change.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { EvalContext } from './what_a_rule_looks_at_and_changes.ts';
/// ```
use crate::applying_rules_to_a_line::what_a_rule_looks_at_and_changes::EvalContext;

/// What:
/// A line together with the texts in it that rules look at.
/// Why:
/// The commands were already found for all rules together,
/// so each one only walks through the list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { LineToCheck } from './what_a_rule_looks_at_and_changes.ts';
/// ```
use crate::applying_rules_to_a_line::what_a_rule_looks_at_and_changes::LineToCheck;

/// What:
/// What one rule or group did.
/// Why:
/// This is the result,
/// in the shape that groups add up.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Outcome } from './what_a_rule_looks_at_and_changes.ts';
/// ```
use crate::applying_rules_to_a_line::what_a_rule_looks_at_and_changes::Outcome;

/// What:
/// A rule that changed a line,
/// with what the person may have to be told about it.
/// Why:
/// A rule that changes text signs its change with one of these.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { RuleBehindAChange } from './what_a_rule_looks_at_and_changes.ts';
/// ```
use crate::applying_rules_to_a_line::what_a_rule_looks_at_and_changes::RuleBehindAChange;

/// What:
/// What one rule did,
/// for `explain`.
/// Why:
/// Every rule that matched makes one,
/// also when it changed nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { RuleReport } from './what_a_rule_looks_at_and_changes.ts';
/// ```
use crate::applying_rules_to_a_line::what_a_rule_looks_at_and_changes::RuleReport;

/// What:
/// One piece of text to replace.
/// Why:
/// Changes are collected first and written together,
/// so none moves the place of another.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { TextEdit } from './what_a_rule_looks_at_and_changes.ts';
/// ```
use crate::applying_rules_to_a_line::what_a_rule_looks_at_and_changes::TextEdit;

/// What:
/// One text that a rule looks at.
/// Why:
/// Commands and whole lines go through the same steps as one of these.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Unit } from './what_a_rule_looks_at_and_changes.ts';
/// ```
use crate::applying_rules_to_a_line::what_a_rule_looks_at_and_changes::Unit;

/// What:
/// Something to tell the person,
/// printed or as a notification.
/// Why:
/// A rule that warns,
/// holds or notifies makes one of these.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Warning } from './what_a_rule_looks_at_and_changes.ts';
/// ```
use crate::applying_rules_to_a_line::what_a_rule_looks_at_and_changes::Warning;

/// What:
/// A function that writes changes into a line.
/// Why:
/// All changes of the rule are written together,
/// so none moves the place of another.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { writeChanges } from './writing_changes_into_a_line.ts';
/// ```
use crate::applying_rules_to_a_line::writing_changes_into_a_line::write_changes;

/// What:
/// The changes in the order of the line,
/// each piece of text once.
/// Why:
/// Text inside a nested command is found twice,
/// and the group has to learn about one change.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { changesThatCount } from './writing_changes_into_a_line.ts';
/// ```
use crate::applying_rules_to_a_line::writing_changes_into_a_line::changes_that_count;

/// What:
/// The change that writes variables at a place.
/// Why:
/// The variables of a rule become a change of the line like any rewrite.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { changeThatWrites } from './writing_changes_into_a_line.ts';
/// ```
use crate::applying_rules_to_a_line::writing_changes_into_a_line::change_that_writes;

/// What:
/// A function that tests a condition on a text.
/// Why:
/// Decides for each text whether the rule acts on it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { evaluateCondition } from './testing_a_condition.ts';
/// ```
use crate::applying_rules_to_a_line::testing_a_condition::evaluate_condition;

/// What:
/// Gives one rule its turn at a line.
/// Why:
/// The rule sees the line as it was for all of its commands,
/// and what it changes is written at the end.
pub(crate) fn evaluate_rule(
    rule: &CompiledRule,
    program: &CompiledProgram,
    line: &LineToCheck,
    context: &EvalContext,
) -> Outcome {
    // Both lists were made once for all rules.
    let texts: &[Unit] = match rule.on {
        On::Command => &line.commands,
        On::Line => &line.whole,
    };
    // A rule can match and still do nothing,
    // when its rewrite finds no text; `explain` tells the cases apart.
    let mut matched: bool = false;
    let mut acted: bool = false;
    let mut changes: Vec<TextEdit> = Vec::new();
    for unit in texts {
        // What:
        // `is_none_or` is true when there is no value,
        // or when the small function says yes to it.
        // Why:
        // A rule without a condition looks at every text.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const applies = rule.when === undefined || evaluateCondition(rule.when, program, unit.text, unit.env);
        // ```
        let applies: bool = rule
            .when
            .as_ref()
            .is_none_or(|when| return evaluate_condition(when, program, &unit.text, &unit.env));
        if !applies {
            continue;
        }
        matched = true;
        if let Some(found) = changes_to(rule, unit, &line.text, context) {
            acted = true;
            changes.extend(found);
        }
    }
    let mut outcome: Outcome = Outcome::empty(&line.text);
    outcome.edits = changes_that_count(&line.text, &changes);
    outcome.line = write_changes(&line.text, &outcome.edits);
    if matched {
        outcome
            .reports
            .push(build_report(rule, acted, &outcome.line));
    }
    if !outcome.edits.is_empty() {
        outcome.changed_by.push(signature_of(rule));
    }
    if acted {
        outcome.hold = rule.hold;
        outcome.warnings.extend(warning_of(rule));
    }
    return outcome;
}

/// What:
/// Lists what a rule changes in one text,
/// or gives `None` when it does not act on it.
/// Why:
/// An empty list is something else than `None`:
/// a rule that only warns acts without changing anything.
fn changes_to(
    rule: &CompiledRule,
    unit: &Unit,
    line: &str,
    context: &EvalContext,
) -> Option<Vec<TextEdit>> {
    let does_something: bool = rule.warn.is_some()
        || rule.rewrite.is_some()
        || !rule.env.is_empty()
        || rule.hold
        || rule.notify;
    if !does_something {
        return None;
    }
    let mut changes: Vec<TextEdit> = Vec::new();
    if let Some(rewrite) = &rule.rewrite {
        // What:
        // `filter_map` keeps what the small function gives back and drops every `None`.
        // Why:
        // Some of the text can belong to a line that the shell already has.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // changes.push(...rewritesIn(rewrite, unit).flatMap((change) => inTheNewPart(change, line, context) ?? []));
        // ```
        changes.extend(
            rewrites_in(rewrite, unit)
                .into_iter()
                .filter_map(|change| return in_the_new_part(change, line, context)),
        );
        // A rule that rewrites acts where it finds something to rewrite,
        // and otherwise its warning would speak of a change that is not there.
        if changes.is_empty() {
            return None;
        }
    }
    // What:
    // `and_then` goes on with the value when there is one.
    // Adding an `Option` to a list adds its value or nothing.
    // Why:
    // Variables in front of a command whose start is already taken cannot be written any more.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const variables = variablesFor(rule, unit, line, context);
    // if (variables !== undefined) changes.push(...);
    // ```
    changes.extend(
        variables_for(rule, unit, line, context)
            .and_then(|change| return in_the_new_part(change, line, context)),
    );
    return Some(changes);
}

/// What:
/// Finds every place in a text where the pattern of a rewrite fits,
/// with the text to put there.
/// Why:
/// The places are counted in the whole line,
/// because that is where they are written.
fn rewrites_in(
    rewrite: &CompiledRewrite,
    unit: &Unit,
) -> Vec<TextEdit> {
    let mut found: Vec<TextEdit> = Vec::new();
    for captures in rewrite.replace.captures_iter(&unit.text) {
        // Group zero spans the whole match, even when a capture inside it was skipped.
        if let Some(whole) = captures.get(0) {
            found.push(TextEdit {
                start: unit.start + whole.start(),
                end: unit.start + whole.end(),
                replacement: rewrite.template.expand(&captures),
                origin: ChangeOrigin::Rewrite,
            });
        }
    }
    return found;
}

/// What:
/// The change that writes the variables of a rule in front of a command.
/// Why:
/// `None` covers every reason for writing none:
/// the text is a whole line,
/// the command takes no variables,
/// or the person typed all of them.
fn variables_for(
    rule: &CompiledRule,
    unit: &Unit,
    line: &str,
    context: &EvalContext,
) -> Option<TextEdit> {
    let variables: Vec<CompiledEnvOp> = variables_to_write(&rule.env, &unit.env);
    if variables.is_empty() {
        return None;
    }
    // What:
    // Each `?` ends the function with `None` when there is nothing.
    // Why:
    // Without a command there is no place for a variable.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (unit.occurrence === undefined) return undefined;
    // ```
    let occurrence: &CommandOccurrence = unit.occurrence.as_ref()?;
    let place: usize = env_insertion_offset(context.shell, line, occurrence)?;
    return Some(change_that_writes(context.shell, place, variables));
}

/// What:
/// Cuts a change down to the part of the line that may still change,
/// or gives `None` when that is not possible.
/// Why:
/// The shell already took the earlier lines of an unfinished command.
/// A pattern can match the line end in front of the new line,
/// and the change still works when it leaves that piece as it was.
fn in_the_new_part(
    change: TextEdit,
    line: &str,
    context: &EvalContext,
) -> Option<TextEdit> {
    let floor: usize = context.edit_floor.unwrap_or(0);
    if change.start >= floor {
        return Some(change);
    }
    if change.end < floor {
        return None;
    }
    // What:
    // `strip_prefix` gives the rest of a text that starts with the other one,
    // and `None` when it does not.
    // Why:
    // The piece that is already taken has to come out the same.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const taken = line.slice(change.start, floor);
    // if (!change.replacement.startsWith(taken)) return undefined;
    // const replacement = change.replacement.slice(taken.length);
    // ```
    let replacement: String = change
        .replacement
        .strip_prefix(&line[change.start..floor])?
        .to_string();
    return Some(TextEdit {
        start: floor,
        end: change.end,
        replacement,
        origin: change.origin,
    });
}

/// What:
/// What a rule signs its change with.
/// Why:
/// Whoever shows the changed line knows the rule only by this.
fn signature_of(rule: &CompiledRule) -> RuleBehindAChange {
    return RuleBehindAChange {
        name: rule.name.clone(),
        has_warning: rule.warn.is_some(),
        // `map` words the text when there is one and leaves `None` alone.
        afterwards: rule
            .afterwards
            .as_ref()
            .map(|text| return said_by(&rule.name, text)),
    };
}

/// What:
/// A text from a rule file with the name of its rule in front.
/// Why:
/// The person has to find the rule that speaks.
fn said_by(
    name: &str,
    text: &str,
) -> String {
    return format!("before-enter: rule \"{name}\": {text}");
}

/// What:
/// Words what a rule tells the person when it acts,
/// or gives `None` when it stays silent.
/// Why:
/// A line that is held without a word looks like a broken shell,
/// so a rule that only holds says that it did.
fn warning_of(rule: &CompiledRule) -> Option<Warning> {
    let name: &str = &rule.name;
    // What:
    // `match` on a pair looks at both values at once.
    // Why:
    // What the person wrote comes first,
    // and the fixed sentence only stands in for it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const text = rule.warn !== undefined ? `...` : rule.hold ? `...` : undefined;
    // ```
    let text: Option<String> = match (&rule.warn, rule.hold) {
        (Some(warn), _) => Some(said_by(name, warn)),
        (None, true) => Some(format!("before-enter: rule \"{name}\" held the line")),
        (None, false) => None,
    };
    if rule.notify {
        // A notification without text would be an empty box on the screen.
        let body: String = text
            .clone()
            .unwrap_or_else(|| return format!("before-enter: rule \"{name}\" acted"));
        return Some(Warning {
            text,
            notify: Some((format!("before-enter: {name}"), body)),
        });
    }
    // Nothing to print and nothing to show is no warning.
    text.as_ref()?;
    return Some(Warning {
        text,
        notify: None,
    });
}

/// What:
/// Writes down for `explain` what a rule did.
/// Why:
/// A rule that matched and did nothing is listed as well,
/// because that is what a person looks for when a rule seems dead.
fn build_report(
    rule: &CompiledRule,
    acted: bool,
    line_after: &str,
) -> RuleReport {
    let mut actions: Vec<String> = Vec::new();
    if let Some(warn) = &rule.warn {
        actions.push(format!("warn: {warn}"));
    }
    if let Some(rewrite) = &rule.rewrite {
        actions.push(format!(
            "rewrite: replace \"{}\" with \"{}\"",
            rewrite.replace_text, rewrite.with_template
        ));
    }
    for operation in &rule.env {
        actions.push(match operation {
            CompiledEnvOp::Set {
                name,
                value,
            } => format!("env set {name}={value}"),
            CompiledEnvOp::Remove {
                name,
            } => format!("env remove {name}"),
        });
    }
    if rule.hold {
        actions.push(String::from("hold"));
    }
    if let Some(afterwards) = &rule.afterwards {
        actions.push(format!("afterwards: {afterwards}"));
    }
    if rule.notify {
        actions.push(String::from("notify"));
    }
    if !acted {
        // A rule without `when` looks at every line,
        // so "matched" would be wrong for one whose `replace` is not in this line.
        actions = vec![String::from(if rule.rewrite.is_some() {
            "none, its \"replace\" is not in this line"
        } else {
            "none, there is nothing to change in this line"
        })];
    }
    return RuleReport {
        name: rule.name.clone(),
        on: rule.on,
        patterns: rule.report_patterns.clone(),
        actions,
        line_after: line_after.to_string(),
        held: rule.hold && acted,
    };
}

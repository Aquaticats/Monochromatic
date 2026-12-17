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
/// A function that finds every command in a line.
/// Why:
/// The line is split again for every rule,
/// because the rule before may have changed it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { commandOccurrences } from '../reading_shell_text/commands_in_a_line.ts';
/// ```
use crate::reading_shell_text::commands_in_a_line::command_occurrences;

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
/// A function that fills what a match caught into the text of a rewrite.
/// Why:
/// What is put in depends on what this one match caught.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { expandTemplate } from '../preparing_rules/filling_matched_text_into_a_rewrite.ts';
/// ```
use crate::preparing_rules::filling_matched_text_into_a_rewrite::expand_template;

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
/// The variables one command would see.
/// Why:
/// It also tells whether `BEFORE_ENTER=off` stands in front of a command,
/// which skips it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CommandEnvironment } from './variables_a_command_sees.ts';
/// ```
use crate::applying_rules_to_a_line::variables_a_command_sees::CommandEnvironment;

/// What:
/// A function that writes variable changes as shell text.
/// Why:
/// It leaves out variables the person typed,
/// because what was typed wins.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { buildEnvPrefix } from './variables_a_command_sees.ts';
/// ```
use crate::applying_rules_to_a_line::variables_a_command_sees::build_env_prefix;

/// What:
/// A function that works out those variables for a command.
/// Why:
/// Each command is looked at with its own variables,
/// before any condition is tested.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { commandEnvironment } from './variables_a_command_sees.ts';
/// ```
use crate::applying_rules_to_a_line::variables_a_command_sees::command_environment;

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
    line: &str,
    context: &EvalContext,
) -> Outcome {
    // A rule can match and still do nothing,
    // when its rewrite finds no text; `explain` tells the cases apart.
    let mut matched: bool = false;
    let mut acted: bool = false;
    let mut changes: Vec<TextEdit> = Vec::new();
    for unit in build_units(rule, line, context) {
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
        if let Some(found) = changes_to(rule, &unit, line, context) {
            acted = true;
            changes.extend(found);
        }
    }
    let mut outcome: Outcome = Outcome::empty(&write_changes(line, &changes));
    if matched {
        outcome
            .reports
            .push(build_report(rule, acted, &outcome.line));
    }
    if outcome.line != line {
        outcome.changed_names.push(rule.name.clone());
    }
    if acted {
        outcome.hold = rule.hold;
        outcome.warnings.extend(warning_of(rule));
    }
    return outcome;
}

/// What:
/// Lists the texts a rule looks at,
/// leaving out commands with `BEFORE_ENTER=off` in front.
/// Why:
/// Commands and whole lines go through the same steps from here on.
fn build_units(
    rule: &CompiledRule,
    line: &str,
    context: &EvalContext,
) -> Vec<Unit> {
    let mut units: Vec<Unit> = Vec::new();
    for occurrence in command_occurrences(context.shell, line) {
        // What:
        // `is_some_and` is true when there is a value and the small function says yes to it.
        // Why:
        // The shell already took the earlier lines of an unfinished command,
        // and they were checked when they were typed.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (context.editFloor !== undefined && occurrence.rawEnd <= context.editFloor) continue;
        // ```
        if rule.on == On::Command
            && context
                .edit_floor
                .is_some_and(|floor| return occurrence.raw_end <= floor)
        {
            continue;
        }
        let env: CommandEnvironment = command_environment(context.shell, line, &occurrence);
        if env.lookup("BEFORE_ENTER").as_deref() == Some("off") {
            // A rule for the whole line cannot leave out a part of it,
            // so one such command keeps it away from all of them.
            if rule.on == On::Line {
                return Vec::new();
            }
            continue;
        }
        units.push(Unit {
            start: occurrence.start,
            text: line[occurrence.start..occurrence.end].to_string(),
            env,
            occurrence: Some(occurrence),
        });
    }
    if rule.on == On::Line {
        // What:
        // `CommandEnvironment::default()` is one without any variable written in the line.
        // Why:
        // Variables in front of one command say nothing about the whole line,
        // so conditions see the exported ones.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return [{ start: 0, text: line, env: emptyEnvironment }];
        // ```
        return vec![Unit {
            start: 0,
            text: line.to_string(),
            env: CommandEnvironment::default(),
            occurrence: None,
        }];
    }
    return units;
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
        changes.extend(rewrites_in(rewrite, unit));
        changes.retain(|change| return may_change(change, context));
        // A rule that rewrites acts where it finds something to rewrite,
        // and otherwise its warning would speak of a change that is not there.
        if changes.is_empty() {
            return None;
        }
    }
    if let Some(variables) = variables_for(rule, unit, line, context)
        && may_change(&variables, context)
    {
        changes.push(variables);
    }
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
        // What:
        // `if let ... && let ...` goes on only when both are there.
        // Group `0` is everything the pattern matched.
        // Why:
        // The groups were checked when the rule was made ready,
        // so this leaves nothing out;
        // Rust still asks what to do if it did.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const replacement = expandTemplate(rewrite.withTemplate, rewrite.replace, captures);
        // ```
        if let Some(whole) = captures.get(0)
            && let Ok(replacement) =
                expand_template(&rewrite.with_template, &rewrite.replace, &captures)
        {
            found.push(TextEdit {
                start: unit.start + whole.start(),
                end: unit.start + whole.end(),
                replacement,
            });
        }
    }
    return found;
}

/// What:
/// The change that writes the variables of a rule in front of a command.
/// Why:
/// `None` covers every reason for writing none:
/// the rule has no variables,
/// the text is a whole line,
/// or the person typed all of them.
fn variables_for(
    rule: &CompiledRule,
    unit: &Unit,
    line: &str,
    context: &EvalContext,
) -> Option<TextEdit> {
    // What:
    // Each `?` ends the function with `None` when there is nothing.
    // Why:
    // Without one of these there is nothing to write or no place for it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (unit.occurrence === undefined) return undefined;
    // ```
    let occurrence: &CommandOccurrence = unit.occurrence.as_ref()?;
    let prefix: String = build_env_prefix(context.shell, &rule.env, &unit.env)?;
    let place: usize = env_insertion_offset(context.shell, line, occurrence)?;
    return Some(TextEdit {
        start: place,
        end: place,
        replacement: prefix,
    });
}

/// What:
/// Whether a change lies in the part of the line that may still change.
/// Why:
/// The shell already took the earlier lines of an unfinished command.
fn may_change(
    change: &TextEdit,
    context: &EvalContext,
) -> bool {
    return context
        .edit_floor
        .is_none_or(|floor| return change.start >= floor);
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
        (Some(warn), _) => Some(format!("before-enter: rule \"{name}\": {warn}")),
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
    if rule.notify {
        actions.push(String::from("notify"));
    }
    if !acted {
        actions = vec![String::from("matched, no change")];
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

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
/// Evolves one rule over every command or over the whole line.
/// Why:
/// The rule takes one turn:
/// all its matches are computed against the same line and applied together.
pub(crate) fn evaluate_rule(
    rule: &CompiledRule,
    program: &CompiledProgram,
    line: &str,
    context: &EvalContext,
) -> Outcome {
    let occurrences: Vec<CommandOccurrence> = command_occurrences(context.shell, line);
    let units: Vec<Unit> = build_units(rule, line, context, &occurrences);
    let has_action: bool = rule.warn.is_some()
        || rule.rewrite.is_some()
        || !rule.env.is_empty()
        || rule.hold
        || rule.notify;
    let mut edits: Vec<TextEdit> = Vec::new();
    let mut rewrite_applied_count: usize = 0;
    let mut matched_any: bool = false;
    let mut acted_any: bool = false;
    for unit in units {
        let condition_met: bool = match &rule.when {
            Some(condition) => evaluate_condition(condition, program, &unit.text, &unit.env, 0),
            None => true,
        };
        if !condition_met {
            continue;
        }
        matched_any = true;
        let mut unit_rewrite: Vec<TextEdit> = Vec::new();
        if let Some(rewrite) = &rule.rewrite {
            for captures in rewrite.replace.captures_iter(&unit.text) {
                let Some(matched) = captures.get(0) else {
                    continue;
                };
                let replacement: String =
                    match expand_template(&rewrite.with_template, &rewrite.replace, &captures) {
                        Ok(text) => text,
                        Err(_) => continue,
                    };
                let edit: TextEdit = TextEdit {
                    start: unit.start + matched.start(),
                    end: unit.start + matched.end(),
                    replacement,
                };
                if allowed_by_floor(&edit, context.edit_floor) {
                    unit_rewrite.push(edit);
                }
            }
            if unit_rewrite.is_empty() {
                continue;
            }
        }
        if !has_action {
            continue;
        }
        let mut unit_env: Vec<TextEdit> = Vec::new();
        if !rule.env.is_empty()
            && let Some(occurrence) = &unit.occurrence
            && let Some(prefix) = build_env_prefix(context.shell, &rule.env, &unit.env)
            && let Some(insert_at) = env_insertion_offset(context.shell, line, occurrence)
        {
            let insertion: TextEdit = TextEdit {
                start: insert_at,
                end: insert_at,
                replacement: prefix,
            };
            if allowed_by_floor(&insertion, context.edit_floor) {
                unit_env.push(insertion);
            }
        }
        acted_any = true;
        rewrite_applied_count += unit_rewrite.len();
        edits.extend(unit_rewrite);
        edits.extend(unit_env);
    }
    let new_line: String = if edits.is_empty() {
        line.to_string()
    } else {
        apply_edits(line, &edits)
    };
    let changed: bool = new_line != line;
    let mut outcome: Outcome = Outcome::empty(&new_line);
    if acted_any {
        let mut warning_text: Option<String> = None;
        if let Some(warn) = &rule.warn {
            warning_text = Some(format!("before-enter: rule \"{}\": {warn}", rule.name));
        }
        if rule.warn.is_none() && rule.hold {
            warning_text = Some(format!(
                "before-enter: rule \"{}\" held the line",
                rule.name
            ));
        }
        let notify_body: Option<String> = if rule.notify {
            Some(warning_text.clone().unwrap_or_else(|| {
                return format!("before-enter: rule \"{}\" acted", rule.name);
            }))
        } else {
            None
        };
        if warning_text.is_some() || notify_body.is_some() {
            outcome.warnings.push(Warning {
                text: warning_text,
                notify: notify_body
                    .map(|body| return (format!("before-enter: {}", rule.name), body)),
            });
        }
        if rule.hold {
            outcome.hold = true;
        }
    }
    if acted_any || matched_any {
        outcome.reports.push(build_report(
            rule,
            acted_any,
            rewrite_applied_count,
            &new_line,
        ));
    }
    if changed {
        outcome.changed_names.push(rule.name.clone());
    }
    return outcome;
}

/// What:
/// Builds the command or line units one rule looks at,
/// honouring skip variables and unfinished lines.
/// Why:
/// `BEFORE_ENTER=off` skips that command and every line rule;
/// an unfinished bash line only looks at commands reaching into it.
fn build_units(
    rule: &CompiledRule,
    line: &str,
    context: &EvalContext,
    occurrences: &[CommandOccurrence],
) -> Vec<Unit> {
    if rule.on == On::Line {
        for occurrence in occurrences {
            let environment: CommandEnvironment =
                command_environment(context.shell, line, occurrence);
            if environment.lookup("BEFORE_ENTER").as_deref() == Some("off") {
                return Vec::new();
            }
        }
        return vec![Unit {
            start: 0,
            text: line.to_string(),
            env: CommandEnvironment::default(),
            occurrence: None,
        }];
    }
    let mut units: Vec<Unit> = Vec::new();
    for occurrence in occurrences {
        if let Some(floor) = context.edit_floor
            && occurrence.raw_end <= floor
        {
            continue;
        }
        let environment: CommandEnvironment = command_environment(context.shell, line, occurrence);
        if environment.lookup("BEFORE_ENTER").as_deref() == Some("off") {
            continue;
        }
        let start: usize = occurrence.start.min(line.len());
        let end: usize = occurrence.end.min(line.len());
        if start > end {
            continue;
        }
        units.push(Unit {
            start,
            text: line[start..end].to_string(),
            env: environment,
            occurrence: Some(occurrence.clone()),
        });
    }
    return units;
}

/// What:
/// Builds the explain report for one rule.
/// Why:
/// The report lists the joined patterns and what the rule did.
fn build_report(
    rule: &CompiledRule,
    acted: bool,
    rewrite_applied_count: usize,
    line_after: &str,
) -> RuleReport {
    let mut actions: Vec<String> = Vec::new();
    if acted {
        if let Some(warn) = &rule.warn {
            actions.push(format!("warn: {warn}"));
        }
        if let Some(rewrite) = &rule.rewrite
            && rewrite_applied_count > 0
        {
            actions.push(format!(
                "rewrite: replace \"{}\" with \"{}\"",
                rewrite.replace_text, rewrite.with_template
            ));
        }
        for operation in &rule.env {
            match operation {
                CompiledEnvOp::Set {
                    name,
                    value,
                } => actions.push(format!("env set {name}={value}")),
                CompiledEnvOp::Remove {
                    name,
                } => actions.push(format!("env remove {name}")),
            }
        }
        if rule.hold {
            actions.push(String::from("hold"));
        }
        if rule.notify {
            actions.push(String::from("notify"));
        }
    } else {
        actions.push(String::from("matched, no change"));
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

/// What:
/// Whether a text edit lies inside the part of the line a check may change.
/// Why:
/// An unfinished bash or zsh line can change only its new line.
fn allowed_by_floor(
    edit: &TextEdit,
    floor: Option<usize>,
) -> bool {
    return match floor {
        None => true,
        Some(limit) => edit.start >= limit && edit.end >= limit,
    };
}

/// What:
/// Applies one rule's collected edits to its starting line.
/// Why:
/// Sorting by position and skipping duplicate or overlapping matches keeps nested commands changed once.
fn apply_edits(
    line: &str,
    edits: &[TextEdit],
) -> String {
    let mut sorted: Vec<&TextEdit> = edits.iter().collect();
    sorted.sort_by_key(|edit| return (edit.start, edit.end));
    let mut out: String = String::with_capacity(line.len());
    let mut cursor: usize = 0;
    let mut previous: Option<(usize, usize, &str)> = None;
    for edit in sorted {
        if let Some((last_start, last_end, last_text)) = previous
            && last_start == edit.start
            && last_end == edit.end
            && last_text == edit.replacement
        {
            continue;
        }
        previous = Some((edit.start, edit.end, edit.replacement.as_str()));
        if edit.start < cursor || edit.start > edit.end || edit.end > line.len() {
            continue;
        }
        if edit.start > cursor {
            out.push_str(&line[cursor..edit.start]);
        }
        out.push_str(&edit.replacement);
        cursor = edit.end;
    }
    out.push_str(&line[cursor..]);
    return out;
}

//! What:
//! Evaluates one rule against every command or the whole line,
//! and evaluates conditions.
//! Why:
//! The rule takes one turn over all its units and applies its edits together.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function evaluateRule(rule: CompiledRule, line: string): Outcome;
//! ```

/// Imports a dependency this module uses.
use crate::engine::EvalContext;
/// Imports a dependency this module uses.
use crate::engine::Outcome;
/// Imports a dependency this module uses.
use crate::engine::RuleReport;
/// Imports a dependency this module uses.
use crate::engine::TextEdit;
/// Imports a dependency this module uses.
use crate::engine::Unit;
/// Imports a dependency this module uses.
use crate::engine::Warning;
/// Imports a dependency this module uses.
use crate::engine_condition::evaluate_condition;
/// Imports a dependency this module uses.
use crate::environment::CommandEnvironment;
/// Imports a dependency this module uses.
use crate::environment::build_env_prefix;
/// Imports a dependency this module uses.
use crate::environment::command_environment;
/// Imports a dependency this module uses.
use crate::environment::env_insertion_offset;
/// Imports a dependency this module uses.
use crate::rule_ast::On;
/// Imports a dependency this module uses.
use crate::rule_compile::CompiledEnvOp;
/// Imports a dependency this module uses.
use crate::rule_compile::CompiledProgram;
/// Imports a dependency this module uses.
use crate::rule_compile::CompiledRule;
/// Imports a dependency this module uses.
use crate::shell_grammar::CommandOccurrence;
/// Imports a dependency this module uses.
use crate::shell_grammar::command_occurrences;
/// Imports a dependency this module uses.
use crate::template::expand_template;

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

//! What:
//! Applies compiled rules to one typed line,
//! in sequence or in parallel,
//! and reports what happened.
//! Why:
//! A rule takes one turn per submitted line and sees the text the previous rule left in a sequence;
//! a parallel group gives every member the same base line and merges their changes.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function evaluate(program: CompiledProgram, line: string, shell: Shell, floor?: number): EvalResult;
//! ```

use crate::environment::CommandEnvironment;
use crate::environment::build_env_prefix;
use crate::environment::command_environment;
use crate::environment::env_insertion_offset;
use crate::rule_ast::On;
use crate::rule_compile::CompiledEnvOp;
use crate::rule_compile::CompiledGroup;
use crate::rule_compile::CompiledMember;
use crate::rule_compile::CompiledProgram;
use crate::rule_compile::CompiledRule;
use crate::rule_compile::Condition;
use crate::shell::Shell;
use crate::shell_grammar::CommandOccurrence;
use crate::shell_grammar::command_occurrences;
use crate::template::expand_template;

/// What:
/// One message to print or send as a system notification.
/// Why:
/// A rule with `notify` asks for the same warning to appear even when a full-screen program hides the print.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Warning {
    pub text: Option<String>,
    pub notify: Option<(String, String)>,
}

/// What:
/// What one matched rule did,
/// for `explain`.
/// Why:
/// Explain prints which rules matched,
/// their joined patterns and each action.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RuleReport {
    pub name: String,
    pub on: On,
    pub patterns: Vec<String>,
    pub actions: Vec<String>,
    pub line_after: String,
    pub held: bool,
}

/// What:
/// The result of applying all rules to one line.
/// Why:
/// The hook uses the line and the hold flag;
/// warnings and reports feed stderr and `explain`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct EvalResult {
    pub line: String,
    pub hold: bool,
    pub warnings: Vec<Warning>,
    pub reports: Vec<RuleReport>,
}

/// What:
/// The shell and editable range for one evaluation.
/// Why:
/// An unfinished bash or zsh line can only change its new line.
#[derive(Clone, Copy)]
struct EvalContext {
    shell: Shell,
    edit_floor: Option<usize>,
}

/// What:
/// One text range replacement.
/// Why:
/// Rewrites and environment prefixes are collected before the line is rebuilt once.
#[derive(Clone, Debug, Eq, PartialEq)]
struct TextEdit {
    start: usize,
    end: usize,
    replacement: String,
}

/// What:
/// One text unit a rule looks at:
/// a command or the whole line.
/// Why:
/// Every unit has its own text and environment view.
struct Unit {
    start: usize,
    text: String,
    env: CommandEnvironment,
    occurrence: Option<CommandOccurrence>,
}

/// What:
/// The working result of a group or a rule.
/// Why:
/// Parallel merging uses the final line and the names of rules that changed text.
#[derive(Clone, Debug, Eq, PartialEq)]
struct Outcome {
    line: String,
    hold: bool,
    warnings: Vec<Warning>,
    reports: Vec<RuleReport>,
    changed_names: Vec<String>,
}

impl Outcome {
    fn empty(line: &str) -> Outcome {
        return Outcome {
            line: line.to_string(),
            hold: false,
            warnings: Vec::new(),
            reports: Vec::new(),
            changed_names: Vec::new(),
        };
    }
}

/// What:
/// One member's changed range in a parallel group,
/// in base-line bytes.
/// Why:
/// Overlapping ranges from different members are the clash the design holds the line for.
#[derive(Clone, Debug)]
struct MemberChange {
    member_index: usize,
    start: usize,
    end: usize,
    replacement: String,
    authors: Vec<String>,
}

/// What:
/// Evaluates the whole program against one line.
/// Why:
/// The one entry point used by `check` and `explain`.
pub fn evaluate(
    program: &CompiledProgram,
    line: &str,
    shell: Shell,
    edit_floor: Option<usize>,
) -> EvalResult {
    if std::env::var("BEFORE_ENTER").ok().as_deref() == Some("off") {
        return EvalResult {
            line: line.to_string(),
            hold: false,
            warnings: Vec::new(),
            reports: Vec::new(),
        };
    }
    let context: EvalContext = EvalContext {
        shell,
        edit_floor,
    };
    let outcome: Outcome = evaluate_group(&program.root, program, line, &context);
    return EvalResult {
        line: outcome.line,
        hold: outcome.hold,
        warnings: outcome.warnings,
        reports: outcome.reports,
    };
}

/// What:
/// Evaluates one sequence or parallel group against its starting line.
/// Why:
/// A sequence passes each member's result to the next;
/// a parallel group merges independent results.
fn evaluate_group(
    group: &CompiledGroup,
    program: &CompiledProgram,
    base: &str,
    context: &EvalContext,
) -> Outcome {
    if !group.parallel {
        let mut total: Outcome = Outcome::empty(base);
        for member in &group.members {
            let result: Outcome = evaluate_member(member, program, &total.line, context);
            total.line = result.line;
            total.hold = total.hold || result.hold;
            total.warnings.extend(result.warnings);
            total.reports.extend(result.reports);
            total.changed_names.extend(result.changed_names);
        }
        return total;
    }
    let mut member_outcomes: Vec<Outcome> = Vec::with_capacity(group.members.len());
    for member in &group.members {
        member_outcomes.push(evaluate_member(member, program, base, context));
    }
    let mut merged: Outcome = Outcome::empty(base);
    let mut changes: Vec<MemberChange> = Vec::new();
    for (member_index, result) in member_outcomes.into_iter().enumerate() {
        merged.hold = merged.hold || result.hold;
        merged.warnings.extend(result.warnings);
        let authors_from_reports: Vec<String> = result
            .reports
            .iter()
            .map(|report| return report.name.clone())
            .collect();
        merged.reports.extend(result.reports);
        if result.line != base {
            let authors: Vec<String> = if result.changed_names.is_empty() {
                authors_from_reports
            } else {
                result.changed_names
            };
            changes.push(diff_change(member_index, base, &result.line, authors));
        }
    }
    let conflicts: Vec<(usize, usize)> = find_conflicts(&changes);
    if conflicts.is_empty() {
        merged.changed_names = changes
            .iter()
            .flat_map(|change| return change.authors.clone())
            .collect();
        merged.line = apply_changes(base, &changes);
        return merged;
    }
    merged.hold = true;
    for (left, right) in conflicts {
        let left_names: String = changes[left].authors.join("\", \"");
        let right_names: String = changes[right].authors.join("\", \"");
        let names: Vec<String> = if left_names.is_empty() && right_names.is_empty() {
            Vec::new()
        } else {
            vec![left_names, right_names]
        };
        let message: String = if names.len() == 2 {
            format!(
                "before-enter: rules \"{}\" and \"{}\" changed the same text; the line is held",
                names[0], names[1]
            )
        } else {
            String::from("before-enter: two parallel rules changed the same text; the line is held")
        };
        merged.warnings.push(Warning {
            text: Some(message),
            notify: None,
        });
    }
    merged.line = base.to_string();
    return merged;
}

/// What:
/// Evaluates one group member.
/// Why:
/// A rule index or a nested group is handled in one place.
fn evaluate_member(
    member: &CompiledMember,
    program: &CompiledProgram,
    line: &str,
    context: &EvalContext,
) -> Outcome {
    return match member {
        CompiledMember::Rule(index) => {
            let rule: &CompiledRule = &program.rules[*index];
            if !rule.enabled {
                return Outcome::empty(line);
            }
            evaluate_rule(rule, program, line, context)
        }
        CompiledMember::Group(group) => evaluate_group(group, program, line, context),
    };
}

/// What:
/// Evolves one rule over every command or over the whole line.
/// Why:
/// The rule takes one turn:
/// all its matches are computed against the same line and applied together.
fn evaluate_rule(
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
            warning_text = Some(format!("before-enter: rule \"{}\" held the line", rule.name));
        }
        let notify_body: Option<String> = if rule.notify {
            Some(
                warning_text
                    .clone()
                    .unwrap_or_else(|| return format!("before-enter: rule \"{}\" acted", rule.name)),
            )
        } else {
            None
        };
        if warning_text.is_some() || notify_body.is_some() {
            outcome.warnings.push(Warning {
                text: warning_text,
                notify: notify_body.map(|body| return (format!("before-enter: {}", rule.name), body)),
            });
        }
        if rule.hold {
            outcome.hold = true;
        }
    }
    if acted_any || matched_any {
        outcome.reports.push(build_report(rule, acted_any, rewrite_applied_count, &new_line));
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
            let environment: CommandEnvironment = command_environment(context.shell, line, occurrence);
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
/// Evaluates one condition against the text and environment view a rule sees.
/// Why:
/// Rule references test another rule's `when` against the same text now.
fn evaluate_condition(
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
        Condition::Not(inner) => {
            !evaluate_condition(inner, program, text, environment, depth)
        }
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

/// What:
/// Whether a text edit lies inside the part of the line a check may change.
/// Why:
/// An unfinished bash or zsh line can change only its new line.
fn allowed_by_floor(edit: &TextEdit, floor: Option<usize>) -> bool {
    return match floor {
        None => true,
        Some(limit) => edit.start >= limit && edit.end >= limit,
    };
}

/// What:
/// Applies one rule's collected edits to its starting line.
/// Why:
/// Sorting by position and skipping duplicate or overlapping matches keeps nested commands changed once.
fn apply_edits(line: &str, edits: &[TextEdit]) -> String {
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

/// What:
/// Describes how one member's result differs from the parallel base line.
/// Why:
/// The common prefix and suffix leave the changed range that clashes are checked for.
fn diff_change(
    member_index: usize,
    base: &str,
    result: &str,
    authors: Vec<String>,
) -> MemberChange {
    let base_chars: Vec<char> = base.chars().collect();
    let result_chars: Vec<char> = result.chars().collect();
    let shortest: usize = base_chars.len().min(result_chars.len());
    let mut prefix_chars: usize = 0;
    while prefix_chars < shortest && base_chars[prefix_chars] == result_chars[prefix_chars] {
        prefix_chars += 1;
    }
    let mut suffix_chars: usize = 0;
    while suffix_chars < shortest.saturating_sub(prefix_chars)
        && base_chars[base_chars.len() - 1 - suffix_chars]
            == result_chars[result_chars.len() - 1 - suffix_chars]
    {
        suffix_chars += 1;
    }
    let prefix_bytes: usize = base_chars[..prefix_chars]
        .iter()
        .map(|character| return character.len_utf8())
        .sum();
    let base_suffix_bytes: usize = base_chars[base_chars.len() - suffix_chars..]
        .iter()
        .map(|character| return character.len_utf8())
        .sum();
    let result_suffix_bytes: usize = result_chars[result_chars.len() - suffix_chars..]
        .iter()
        .map(|character| return character.len_utf8())
        .sum();
    let start: usize = prefix_bytes;
    let end: usize = base.len() - base_suffix_bytes;
    let replacement: String = result[prefix_bytes..result.len() - result_suffix_bytes].to_string();
    return MemberChange {
        member_index,
        start,
        end,
        replacement,
        authors,
    };
}

/// What:
/// Finds every pair of changes from different members whose text ranges touch.
/// Why:
/// The design warns naming both,
/// holds the line and leaves the result undefined.
fn find_conflicts(changes: &[MemberChange]) -> Vec<(usize, usize)> {
    let mut conflicts: Vec<(usize, usize)> = Vec::new();
    for left in 0..changes.len() {
        for right in (left + 1)..changes.len() {
            if changes[left].member_index == changes[right].member_index {
                continue;
            }
            if changes[left].start == changes[right].start
                && changes[left].end == changes[right].end
                && changes[left].replacement == changes[right].replacement
            {
                continue;
            }
            if ranges_overlap(
                changes[left].start,
                changes[left].end,
                changes[right].start,
                changes[right].end,
            ) {
                conflicts.push((left, right));
            }
        }
    }
    return conflicts;
}

/// What:
/// Whether two changed ranges overlap.
/// Why:
/// An insertion at the same point or inside a replacement is an overlap too.
fn ranges_overlap(left_start: usize, left_end: usize, right_start: usize, right_end: usize) -> bool {
    if left_start == left_end && right_start == right_end {
        return left_start == right_start;
    }
    if left_start == left_end {
        return right_start <= left_start && left_start <= right_end;
    }
    if right_start == right_end {
        return left_start <= right_start && right_start <= left_end;
    }
    return left_start < right_end && right_start < left_end;
}

/// What:
/// Applies non-overlapping parallel changes to the base line.
/// Why:
/// The changes were checked not to overlap,
/// so one ascending pass rebuilds the merged line.
fn apply_changes(base: &str, changes: &[MemberChange]) -> String {
    let mut sorted: Vec<&MemberChange> = changes.iter().collect();
    sorted.sort_by_key(|change| return (change.start, change.end));
    let mut out: String = String::with_capacity(base.len());
    let mut cursor: usize = 0;
    let mut previous: Option<(usize, usize, &str)> = None;
    for change in sorted {
        if let Some((last_start, last_end, last_text)) = previous
            && last_start == change.start
            && last_end == change.end
            && last_text == change.replacement
        {
            continue;
        }
        previous = Some((change.start, change.end, change.replacement.as_str()));
        if change.start < cursor || change.start > change.end || change.end > base.len() {
            continue;
        }
        if change.start > cursor {
            out.push_str(&base[cursor..change.start]);
        }
        out.push_str(&change.replacement);
        cursor = change.end;
    }
    out.push_str(&base[cursor..]);
    return out;
}

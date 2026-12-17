//! What:
//! Goes through all rules and groups and gives back the final line.
//! Why:
//! In a sequence each rule sees what the one before it left,
//! and in a parallel group all start from the same line.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function evaluate(program: CompiledProgram, line: string, shell: Shell, editFloor?: number): EvalResult;
//! ```

/// What:
/// Which shell a line belongs to:
/// bash,
/// zsh or fish.
/// Why:
/// The caller knows which shell it is,
/// and every rule needs it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Shell } from '../reading_shell_text/shell_names.ts';
/// ```
use crate::reading_shell_text::shell_names::Shell;

/// What:
/// All rules,
/// ready to run,
/// with the files they came from.
/// Why:
/// Groups hold only positions,
/// and the rules are in here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CompiledProgram } from '../preparing_rules/rules_ready_to_run.ts';
/// ```
use crate::preparing_rules::rules_ready_to_run::CompiledProgram;

/// What:
/// A group that is ready to run.
/// Why:
/// It says whether its members follow each other or all start from the same line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CompiledGroup } from '../preparing_rules/rules_ready_to_run.ts';
/// ```
use crate::preparing_rules::rules_ready_to_run::CompiledGroup;

/// What:
/// One entry of such a group:
/// a rule or another group.
/// Why:
/// A member is a rule or another group,
/// and a group is gone through the same way again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CompiledMember } from '../preparing_rules/rules_ready_to_run.ts';
/// ```
use crate::preparing_rules::rules_ready_to_run::CompiledMember;

/// What:
/// One rule that is ready to run.
/// Why:
/// It knows whether the rule is on,
/// and a rule that is off is passed over.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CompiledRule } from '../preparing_rules/rules_ready_to_run.ts';
/// ```
use crate::preparing_rules::rules_ready_to_run::CompiledRule;

/// What:
/// Something to tell the person,
/// printed or as a notification.
/// Why:
/// Parallel rules that change the same text get a warning that none of them wrote.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Warning } from './what_a_rule_looks_at_and_changes.ts';
/// ```
use crate::applying_rules_to_a_line::what_a_rule_looks_at_and_changes::Warning;

/// What:
/// What came out of applying all rules to a line.
/// Why:
/// This is what the caller gets,
/// without what only groups need.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { EvalResult } from './what_a_rule_looks_at_and_changes.ts';
/// ```
use crate::applying_rules_to_a_line::what_a_rule_looks_at_and_changes::EvalResult;

/// What:
/// What stays the same while one line is checked.
/// Why:
/// It is made once here and lent to every rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { EvalContext } from './what_a_rule_looks_at_and_changes.ts';
/// ```
use crate::applying_rules_to_a_line::what_a_rule_looks_at_and_changes::EvalContext;

/// What:
/// What one rule or group did.
/// Why:
/// Every rule and group gives one back,
/// and they are added up here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Outcome } from './what_a_rule_looks_at_and_changes.ts';
/// ```
use crate::applying_rules_to_a_line::what_a_rule_looks_at_and_changes::Outcome;

/// What:
/// What one member of a parallel group changed.
/// Why:
/// What parallel members changed is compared before any of it is kept.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { MemberChange } from './what_a_rule_looks_at_and_changes.ts';
/// ```
use crate::applying_rules_to_a_line::what_a_rule_looks_at_and_changes::MemberChange;

/// What:
/// A function that gives one rule its turn.
/// Why:
/// Does the work when a member is a rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { evaluateRule } from './applying_one_rule.ts';
/// ```
use crate::applying_rules_to_a_line::applying_one_rule::evaluate_rule;

/// What:
/// A function that finds what differs between two lines.
/// Why:
/// A member gives back a whole line,
/// and what it changed has to be found by comparing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { diffChange } from './merging_parallel_changes.ts';
/// ```
use crate::applying_rules_to_a_line::merging_parallel_changes::diff_change;

/// What:
/// A function that finds changes that touch the same text.
/// Why:
/// Decides whether the changes of parallel members can all be kept.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { findConflicts } from './merging_parallel_changes.ts';
/// ```
use crate::applying_rules_to_a_line::merging_parallel_changes::find_conflicts;

/// What:
/// A function that writes several changes into one line.
/// Why:
/// Writes them into one line when no two of them clash.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { applyChanges } from './merging_parallel_changes.ts';
/// ```
use crate::applying_rules_to_a_line::merging_parallel_changes::apply_changes;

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

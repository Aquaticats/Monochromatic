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
/// A line together with the texts in it that rules look at.
/// Why:
/// All rules that see the same line share one of these,
/// and a new one is made only after a change.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { LineToCheck } from './what_a_rule_looks_at_and_changes.ts';
/// ```
use crate::applying_rules_to_a_line::what_a_rule_looks_at_and_changes::LineToCheck;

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
/// A function that writes changes into a line.
/// Why:
/// Writes them into one line when none of them clash.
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
/// Members of a group may make the same change,
/// which is written once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { changesThatCount } from './writing_changes_into_a_line.ts';
/// ```
use crate::applying_rules_to_a_line::writing_changes_into_a_line::changes_that_count;

/// What:
/// Finds the texts in a line that rules look at.
/// Why:
/// The commands are found here once and not by every rule again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { takeApart } from './taking_a_line_apart.ts';
/// ```
use crate::applying_rules_to_a_line::taking_a_line_apart::take_apart;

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
/// The one change that leads from a line to what several rules made of it.
/// Why:
/// A sequence can stand inside a parallel group,
/// which compares what its members changed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { changeFromTo } from './merging_parallel_changes.ts';
/// ```
use crate::applying_rules_to_a_line::merging_parallel_changes::change_from_to;

/// What:
/// Puts the changes of all members of a parallel group into one list.
/// Why:
/// Without a clash the changes of all members are made at once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mergeChanges } from './merging_parallel_changes.ts';
/// ```
use crate::applying_rules_to_a_line::merging_parallel_changes::merge_changes;

/// What:
/// Applies all rules to one line.
/// `edit_floor` is where the part starts that may still change,
/// or `None` when all of it may.
/// Why:
/// `check` and `explain` both come in here,
/// so they cannot disagree.
pub fn evaluate(
    program: &CompiledProgram,
    line: &str,
    shell: Shell,
    edit_floor: Option<usize>,
) -> EvalResult {
    let context: EvalContext = EvalContext {
        shell,
        edit_floor,
    };
    let outcome: Outcome = evaluate_group(
        &program.root,
        program,
        &take_apart(line, &context),
        &context,
    );
    return EvalResult {
        line: outcome.line,
        hold: outcome.hold,
        warnings: outcome.warnings,
        reports: outcome.reports,
    };
}

/// What:
/// Runs the members of a group in the way the group asks for.
/// Why:
/// Both ways give back the same shape,
/// so a group can stand wherever a rule can.
fn evaluate_group(
    group: &CompiledGroup,
    program: &CompiledProgram,
    line: &LineToCheck,
    context: &EvalContext,
) -> Outcome {
    if group.parallel {
        return evaluate_in_parallel(group, program, line, context);
    }
    let mut total: Outcome = Outcome::empty(&line.text);
    // Nothing is in here until a member changes the line.
    let mut changed: Option<LineToCheck> = None;
    for member in &group.members {
        // What:
        // `as_ref` lends what is inside the `Option`,
        // and `unwrap_or` takes the other line when there is nothing.
        // Why:
        // Each member sees the line as the ones before it have left it,
        // and that is what makes it a sequence.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const current = changed ?? line;
        // ```
        let current: &LineToCheck = changed.as_ref().unwrap_or(line);
        let outcome: Outcome = evaluate_member(member, program, current, context);
        if !outcome.edits.is_empty() {
            // The places of the first change are counted in the line the group started with.
            // Those of a later one are not,
            // so from then on only the whole difference can be told.
            total.edits = if total.edits.is_empty() {
                outcome.edits
            } else {
                vec![change_from_to(&line.text, &outcome.line)]
            };
            changed = Some(take_apart(&outcome.line, context));
        }
        total.line = outcome.line;
        total.hold = total.hold || outcome.hold;
        total.warnings.extend(outcome.warnings);
        total.reports.extend(outcome.reports);
        total.changed_names.extend(outcome.changed_names);
    }
    return total;
}

/// What:
/// Lets every member start from the same line and puts their changes together.
/// Why:
/// None of them can depend on what another one did,
/// so their order means nothing.
fn evaluate_in_parallel(
    group: &CompiledGroup,
    program: &CompiledProgram,
    line: &LineToCheck,
    context: &EvalContext,
) -> Outcome {
    let mut total: Outcome = Outcome::empty(&line.text);
    let mut changes: Vec<MemberChange> = Vec::new();
    for member in &group.members {
        let outcome: Outcome = evaluate_member(member, program, line, context);
        total.hold = total.hold || outcome.hold;
        total.warnings.extend(outcome.warnings);
        total.reports.extend(outcome.reports);
        if !outcome.edits.is_empty() {
            changes.push(MemberChange {
                edits: outcome.edits,
                authors: outcome.changed_names,
            });
        }
    }
    let conflicts: Vec<(usize, usize)> = find_conflicts(&changes);
    for (left, right) in &conflicts {
        total.warnings.push(Warning {
            text: Some(format!(
                "before-enter: rules \"{}\" and \"{}\" changed the same text in different ways; \
                 their group changes nothing and the line is held",
                changes[*left].authors.join("\", \""),
                changes[*right].authors.join("\", \"")
            )),
            notify: None,
        });
    }
    // The person decides what should have happened,
    // so the line stays as it was and waits for a second Enter.
    if !conflicts.is_empty() {
        total.hold = true;
        return total;
    }
    total.edits = changes_that_count(&line.text, &merge_changes(context.shell, &changes));
    total.line = write_changes(&line.text, &total.edits);
    for change in changes {
        total.changed_names.extend(change.authors);
    }
    return total;
}

/// What:
/// Runs one member of a group.
/// Why:
/// Rules that are off were left out when the groups were made ready,
/// so every rule that is met here may run.
fn evaluate_member(
    member: &CompiledMember,
    program: &CompiledProgram,
    line: &LineToCheck,
    context: &EvalContext,
) -> Outcome {
    // What:
    // `match` picks the case for the kind of member;
    // `*position` is the number behind the loan.
    // Why:
    // A group only knows the positions of its rules.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return 'rule' in member ? evaluateRule(rules[member.rule], ...) : evaluateGroup(member.group, ...);
    // ```
    return match member {
        CompiledMember::Rule(position) => {
            evaluate_rule(&program.rules[*position], program, line, context)
        }
        CompiledMember::Group(group) => evaluate_group(group, program, line, context),
    };
}

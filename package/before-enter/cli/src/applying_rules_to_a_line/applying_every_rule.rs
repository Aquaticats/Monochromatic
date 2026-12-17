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
/// One piece of text to replace.
/// Why:
/// The changes of parallel members are written into the line like those of one rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { TextEdit } from './what_a_rule_looks_at_and_changes.ts';
/// ```
use crate::applying_rules_to_a_line::what_a_rule_looks_at_and_changes::TextEdit;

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
/// A function that finds what differs between one line and another.
/// Why:
/// A member gives back a whole line,
/// and what it changed has to be found by comparing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { findChange } from './merging_parallel_changes.ts';
/// ```
use crate::applying_rules_to_a_line::merging_parallel_changes::find_change;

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
    let outcome: Outcome = evaluate_group(&program.root, program, line, &context);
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
    line: &str,
    context: &EvalContext,
) -> Outcome {
    if group.parallel {
        return evaluate_in_parallel(group, program, line, context);
    }
    let mut total: Outcome = Outcome::empty(line);
    for member in &group.members {
        // What:
        // `&total.line` lends the line as the members so far have left it.
        // Why:
        // That is what makes it a sequence.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const outcome = evaluateMember(member, program, total.line, context);
        // ```
        let outcome: Outcome = evaluate_member(member, program, &total.line, context);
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
    line: &str,
    context: &EvalContext,
) -> Outcome {
    let mut total: Outcome = Outcome::empty(line);
    let mut changes: Vec<MemberChange> = Vec::new();
    for member in &group.members {
        let outcome: Outcome = evaluate_member(member, program, line, context);
        total.hold = total.hold || outcome.hold;
        total.warnings.extend(outcome.warnings);
        total.reports.extend(outcome.reports);
        if outcome.line != line {
            changes.push(find_change(line, &outcome.line, outcome.changed_names));
        }
    }
    let conflicts: Vec<(usize, usize)> = find_conflicts(&changes);
    for (left, right) in &conflicts {
        total.warnings.push(Warning {
            text: Some(format!(
                "before-enter: rules \"{}\" and \"{}\" changed the same text; the line is held",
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
    for change in &changes {
        total.changed_names.extend(change.authors.clone());
    }
    let edits: Vec<TextEdit> = changes
        .into_iter()
        .map(|change| return change.edit)
        .collect();
    total.line = write_changes(line, &edits);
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
    line: &str,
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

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
/// zsh,
/// fish or pwsh.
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
/// One line that a person can choose to run,
/// with the rules behind it.
/// Why:
/// Every line that the rules lead to is handed to the caller,
/// who asks the person which one to run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Offer } from './what_a_rule_looks_at_and_changes.ts';
/// ```
use crate::applying_rules_to_a_line::what_a_rule_looks_at_and_changes::Offer;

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
/// A rule that changed a line,
/// with what the person may have to be told about it.
/// Why:
/// The warning about a clash names the rules on both sides.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { RuleBehindAChange } from './what_a_rule_looks_at_and_changes.ts';
/// ```
use crate::applying_rules_to_a_line::what_a_rule_looks_at_and_changes::RuleBehindAChange;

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
/// A function that says whether a line could be read with certainty.
/// Why:
/// A PowerShell line the reader could not follow must run as typed,
/// with no hold and no rewrite.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { lineIsReadSafely } from '../reading_shell_text/commands_in_a_line.ts';
/// ```
use crate::reading_shell_text::commands_in_a_line::line_is_read_safely;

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
/// Every way to make as many changes as fit together.
/// Why:
/// When rules clash,
/// each way to put changes together becomes a line of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { setsThatFit } from './merging_parallel_changes.ts';
/// ```
use crate::applying_rules_to_a_line::merging_parallel_changes::sets_that_fit;

/// What:
/// Finds the texts that a command hands to another shell.
/// Why:
/// The commands in them run like typed ones.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { shellTextsInside } from '../reading_shell_text/shell_text_inside_a_command.ts';
/// ```
use crate::reading_shell_text::shell_text_inside_a_command::shell_texts_inside;

/// What:
/// Puts quotes around a text.
/// Why:
/// A changed text goes back into the line as one word.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { quoteValue } from '../reading_shell_text/writing_a_quoted_word.ts';
/// ```
use crate::reading_shell_text::writing_a_quoted_word::quote_value;

/// What:
/// Applies all rules to one line,
/// and before that to each text in it that another shell will run.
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
    // When the line cannot be read with certainty,
    // no rule acts on it and the person keeps what they typed.
    if !line_is_read_safely(shell, line) {
        return EvalResult {
            offers: Vec::new(),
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
    let mut result: EvalResult = EvalResult {
        offers: Vec::new(),
        line: line.to_string(),
        hold: false,
        warnings: Vec::new(),
        reports: Vec::new(),
    };
    let mut rules_inside: Vec<RuleBehindAChange> = Vec::new();
    // The last one comes first,
    // so the places of the others stay right when one gets longer.
    for inside in shell_texts_inside(shell, line).into_iter().rev() {
        let floor: usize = edit_floor.unwrap_or(0);
        // The shell has run this one already.
        if inside.end <= floor {
            continue;
        }
        // This ends soon:
        // each level quotes the quotes of the one inside it,
        // so the text at least halves from level to level.
        let checked: EvalResult = evaluate(program, &inside.text, inside.shell, None);
        result.hold = result.hold || checked.hold;
        add_new(&mut result.warnings, checked.warnings);
        add_new(&mut result.reports, checked.reports);
        // Rules that clash in there lead to several lines,
        // and then the person decides about the line as it was typed.
        if inside.is_literal
            && inside.start >= floor
            && let [only] = checked.offers.as_slice()
        {
            result.line.replace_range(
                inside.start..inside.end,
                &quote_value(shell, &only.line),
            );
            rules_inside.extend(only.rules.clone());
        }
    }
    let branches: Vec<Outcome> = evaluate_group(
        &program.root,
        program,
        &take_apart(&result.line, &context),
        &context,
    );
    for branch in branches {
        result.hold = result.hold || branch.hold;
        add_new(&mut result.warnings, branch.warnings);
        add_new(&mut result.reports, branch.reports);
        // Two ways can lead to the same line,
        // and one way can lead back to the typed one.
        let is_new: bool = branch.line != line
            && result
                .offers
                .iter()
                .all(|offer| return offer.line != branch.line);
        if is_new {
            let mut rules: Vec<RuleBehindAChange> = rules_inside.clone();
            rules.extend(branch.changed_by);
            result.offers.push(Offer {
                line: branch.line,
                rules,
            });
        }
    }
    // Without a clash there is one line at most,
    // and that is the one to run.
    if let Some(first) = result.offers.first() {
        result.line = first.line.clone();
    }
    return result;
}

/// What:
/// Adds the entries that are not in the list yet.
/// `T: PartialEq` is any type whose values can be compared.
/// Why:
/// Branches share what happened before they parted,
/// and a person should read it once.
fn add_new<T: PartialEq>(
    list: &mut Vec<T>,
    entries: Vec<T>,
) {
    for entry in entries {
        if !list.contains(&entry) {
            list.push(entry);
        }
    }
}

/// What:
/// Runs the members of a group in the way the group asks for.
/// It gives every line that the group can lead to,
/// which is one unless parallel rules clash.
/// Why:
/// Both ways give back the same shape,
/// so a group can stand wherever a rule can.
fn evaluate_group(
    group: &CompiledGroup,
    program: &CompiledProgram,
    line: &LineToCheck,
    context: &EvalContext,
) -> Vec<Outcome> {
    if group.parallel {
        return evaluate_in_parallel(group, program, line, context);
    }
    // What:
    // Each entry is what happened so far on one way through the members,
    // with the line taken apart again once it was changed.
    // Why:
    // After a clash the members that follow see several lines,
    // and each of them goes its own way from there.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let branches: [Outcome, LineToCheck | undefined][] = [[emptyOutcome(line.text), undefined]];
    // ```
    let mut branches: Vec<(Outcome, Option<LineToCheck>)> =
        vec![(Outcome::empty(&line.text), None)];
    for member in &group.members {
        let mut grown: Vec<(Outcome, Option<LineToCheck>)> = Vec::new();
        for (so_far, changed) in branches {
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
            for outcome in evaluate_member(member, program, current, context) {
                let next: Option<LineToCheck> = if outcome.edits.is_empty() {
                    changed.clone()
                } else {
                    Some(take_apart(&outcome.line, context))
                };
                grown.push((one_after_the_other(&line.text, &so_far, outcome), next));
            }
        }
        branches = grown;
    }
    return branches
        .into_iter()
        .map(|(outcome, _)| return outcome)
        .collect();
}

/// What:
/// Puts together what happened so far and what the next member did.
/// `start` is the line the whole group began with.
/// Why:
/// Whoever asked the group wants one outcome and not a list of steps.
fn one_after_the_other(
    start: &str,
    so_far: &Outcome,
    next: Outcome,
) -> Outcome {
    let mut total: Outcome = so_far.clone();
    // The places of the first change are counted in the line the group started with.
    // Those of a later one are not,
    // so from then on only the whole difference can be told.
    total.edits = if next.edits.is_empty() {
        total.edits
    } else if total.edits.is_empty() {
        next.edits
    } else {
        vec![change_from_to(start, &next.line)]
    };
    total.line = next.line;
    total.hold = total.hold || next.hold;
    total.warnings.extend(next.warnings);
    total.reports.extend(next.reports);
    total.changed_by.extend(next.changed_by);
    return total;
}

/// What:
/// Lets every member start from the same line and puts their changes together.
/// When members clash and all of them hold,
/// it gives a line for each way to put changes together without a clash.
/// Why:
/// None of them can depend on what another one did,
/// so their order means nothing.
/// A rule that holds wants the person to decide,
/// and then the person can decide between two of them as well.
fn evaluate_in_parallel(
    group: &CompiledGroup,
    program: &CompiledProgram,
    line: &LineToCheck,
    context: &EvalContext,
) -> Vec<Outcome> {
    let mut total: Outcome = Outcome::empty(&line.text);
    let mut changes: Vec<MemberChange> = Vec::new();
    // `enumerate` counts the members while it hands them out.
    for (member, entry) in group.members.iter().enumerate() {
        for outcome in evaluate_member(entry, program, line, context) {
            total.hold = total.hold || outcome.hold;
            add_new(&mut total.warnings, outcome.warnings);
            add_new(&mut total.reports, outcome.reports);
            if !outcome.edits.is_empty() {
                changes.push(MemberChange {
                    edits: outcome.edits,
                    authors: outcome.changed_by,
                    member,
                    holds: outcome.hold,
                });
            }
        }
    }
    let conflicts: Vec<(usize, usize)> = find_conflicts(&changes);
    let everyone_holds: bool = conflicts
        .iter()
        .all(|(left, right)| return changes[*left].holds && changes[*right].holds);
    if !everyone_holds {
        for (left, right) in conflicts {
            total
                .warnings
                .push(clash_warning(&changes[left], &changes[right]));
        }
        // Nobody can say what should have happened,
        // so the line stays as it was and the person is asked about it.
        total.hold = true;
        return vec![total];
    }
    let mut branches: Vec<Outcome> = Vec::new();
    for set in sets_that_fit(&changes) {
        let chosen: Vec<&MemberChange> = set.iter().map(|place| return &changes[*place]).collect();
        let mut branch: Outcome = total.clone();
        branch.edits = changes_that_count(&line.text, &merge_changes(context.shell, &chosen));
        branch.line = write_changes(&line.text, &branch.edits);
        for change in chosen {
            branch.changed_by.extend(change.authors.clone());
        }
        branches.push(branch);
    }
    return branches;
}

/// What:
/// Words the warning about two members that clash without both of them holding.
/// Why:
/// It is a mistake in the rules,
/// and the person has to know which rules and what would help.
fn clash_warning(
    left: &MemberChange,
    right: &MemberChange,
) -> Warning {
    return Warning {
        text: Some(format!(
            "before-enter: rules \"{}\" and \"{}\" changed the same text in different ways, \
             so their group changes nothing; with \"hold\": true in each of them you could choose",
            quoted_names(&left.authors),
            quoted_names(&right.authors)
        )),
        notify: None,
    };
}

/// What:
/// The names of rules in one text,
/// with the quotes that belong between them.
/// Why:
/// The sentence around it has the first and the last quote.
fn quoted_names(rules: &[RuleBehindAChange]) -> String {
    // What:
    // `as_str` lends the name and `collect` makes a list of the loans.
    // Why:
    // `join` needs a list of texts.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return rules.map((rule) => rule.name).join('", "');
    // ```
    let names: Vec<&str> = rules.iter().map(|rule| return rule.name.as_str()).collect();
    return names.join("\", \"");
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
) -> Vec<Outcome> {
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
            vec![evaluate_rule(
                &program.rules[*position],
                program,
                line,
                context,
            )]
        }
        CompiledMember::Group(group) => evaluate_group(group, program, line, context),
    };
}

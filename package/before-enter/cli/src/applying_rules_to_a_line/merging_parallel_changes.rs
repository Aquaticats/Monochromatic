//! What:
//! Compares what parallel rules changed and puts it together.
//! Why:
//! All of them started from the same line,
//! so their changes can be written at once unless two of them want the same text to be different things.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function changeFromTo(base: string, changed: string): TextEdit;
//! function findConflicts(changes: MemberChange[]): [number, number][];
//! function setsThatFit(changes: MemberChange[]): number[][];
//! function mergeChanges(shell: Shell, changes: MemberChange[]): TextEdit[];
//! ```

/// Import the sorted lookup table.
/// What:
/// `BTreeMap` finds a value by its key like `HashMap` does,
/// and it also keeps the keys sorted.
/// Its sibling `HashMap` is faster with many entries and hands them out in no order at all.
/// Why:
/// Variables of several rules are collected by their place in the line,
/// and they are written in the order of these places.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import; only the sorting is missing:
/// const variablesAt = new Map<number, VariableChange[]>();
/// ```
use std::collections::BTreeMap;

/// What:
/// Which shell a line belongs to:
/// bash,
/// zsh or fish.
/// Why:
/// Variables of several rules become one text,
/// quoted in the way of this shell.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Shell } from './shell_names.ts';
/// ```
use crate::reading_shell_text::shell_names::Shell;

/// What:
/// One variable to set or take away,
/// with its final value.
/// Why:
/// Whether two rules disagree about a variable shows in these and not in the text made from them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CompiledEnvOp } from './rules_ready_to_run.ts';
/// ```
use crate::preparing_rules::rules_ready_to_run::CompiledEnvOp;

/// What:
/// The name of the variable that an operation sets or removes.
/// Why:
/// Two rules can only disagree about a variable of the same name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { variableName } from './variables_a_command_sees.ts';
/// ```
use crate::applying_rules_to_a_line::variables_a_command_sees::variable_name;

/// What:
/// What made a change:
/// a rewrite,
/// variables,
/// or several rules in a row.
/// Why:
/// Variables in front of a command and a change of the command itself touch without getting into each other's way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ChangeOrigin } from './what_a_rule_looks_at_and_changes.ts';
/// ```
use crate::applying_rules_to_a_line::what_a_rule_looks_at_and_changes::ChangeOrigin;

/// What:
/// What one member of a parallel group changed.
/// Why:
/// Members are compared only by these,
/// so it does not matter whether a rule or a whole group made the change.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { MemberChange } from './what_a_rule_looks_at_and_changes.ts';
/// ```
use crate::applying_rules_to_a_line::what_a_rule_looks_at_and_changes::MemberChange;

/// What:
/// One piece of text to replace.
/// Why:
/// A clash is two of these that want the same text to be different things.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { TextEdit } from './what_a_rule_looks_at_and_changes.ts';
/// ```
use crate::applying_rules_to_a_line::what_a_rule_looks_at_and_changes::TextEdit;

/// What:
/// The change that writes variables at a place.
/// Why:
/// The variables that several rules write in front of one command become a single change.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { changeThatWrites } from './writing_changes_into_a_line.ts';
/// ```
use crate::applying_rules_to_a_line::writing_changes_into_a_line::change_that_writes;

/// What:
/// The one change that leads from a line to what several rules made of it.
/// Why:
/// Each of these rules counted its places in the line that the one before it left,
/// so only the first and the last difference can be named in the line all of them started from.
pub(crate) fn change_from_to(
    base: &str,
    changed: &str,
) -> TextEdit {
    let start: usize = same_bytes(base.chars(), changed.chars());
    // What:
    // `rev` goes through the characters from the end.
    // `&base[start..]` leaves out what was already counted as the same.
    // Why:
    // In `aa` turned into `a` the same letter would otherwise count at both ends.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const same = sameLength([...base.slice(start)].reverse(), [...changed.slice(start)].reverse());
    // ```
    let same_at_end: usize =
        same_bytes(base[start..].chars().rev(), changed[start..].chars().rev());
    return TextEdit {
        start,
        end: base.len() - same_at_end,
        replacement: changed[start..changed.len() - same_at_end].to_string(),
        origin: ChangeOrigin::SeveralRules,
    };
}

/// What:
/// Counts the bytes of the characters that are the same from the first one on.
/// `impl Iterator<Item = char>` is anything that hands out characters one after another.
/// Why:
/// Whole characters are compared,
/// because a position inside one would end the program when the line is cut there.
fn same_bytes(
    left: impl Iterator<Item = char>,
    right: impl Iterator<Item = char>,
) -> usize {
    // What:
    // `zip` walks through both at once,
    // `take_while` stops at the first pair that differs,
    // and `sum` adds up what `map` gives.
    // Why:
    // The first difference is where the change begins.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let length = 0;
    // while (left[length] !== undefined && left[length] === right[length]) length += 1;
    // ```
    return left
        .zip(right)
        .take_while(|(one, other)| return one == other)
        .map(|(one, _)| return one.len_utf8())
        .sum();
}

/// What:
/// Finds every pair of members that want the same text to be different things.
/// Why:
/// The warning names the rules on either side,
/// so it is not enough to know that there is a clash.
pub(crate) fn find_conflicts(changes: &[MemberChange]) -> Vec<(usize, usize)> {
    let mut conflicts: Vec<(usize, usize)> = Vec::new();
    for left in 0..changes.len() {
        // Starting behind `left` looks at each pair once.
        for right in (left + 1)..changes.len() {
            // Two results of the same member are a choice and no clash.
            if changes[left].member != changes[right].member
                && clash_anywhere(&changes[left], &changes[right])
            {
                conflicts.push((left, right));
            }
        }
    }
    return conflicts;
}

/// What:
/// Whether two members want some text to be different things.
/// Why:
/// One text in dispute is enough,
/// because a rule does all of its work or none.
fn clash_anywhere(
    left: &MemberChange,
    right: &MemberChange,
) -> bool {
    // What:
    // `any` is true when the small function says yes to at least one entry.
    // Why:
    // Every change of one member is compared with every change of the other.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return left.edits.some((one) => right.edits.some((other) => clash(one, other)));
    // ```
    return left
        .edits
        .iter()
        .any(|one| return right.edits.iter().any(|other| return clash(one, other)));
}

/// What:
/// Finds every way to make as many of the changes as fit together,
/// as lists of their places.
/// Without a clash that is one list with all of them.
/// Why:
/// When two rules clash the person chooses between them,
/// and a third rule that gets on with both belongs to either choice.
pub(crate) fn sets_that_fit(changes: &[MemberChange]) -> Vec<Vec<usize>> {
    let mut sets: Vec<Vec<usize>> = vec![Vec::new()];
    for candidate in 0..changes.len() {
        // What:
        // A small function that is kept under a name,
        // because it is needed twice.
        // Why:
        // Two results of the same member cannot be made together either.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const fits = (other: number): boolean => ...;
        // ```
        let fits = |other: &usize| -> bool {
            return changes[*other].member != changes[candidate].member
                && !clash_anywhere(&changes[*other], &changes[candidate]);
        };
        let mut grown: Vec<Vec<usize>> = Vec::new();
        for set in sets {
            // What:
            // `copied` turns the lent numbers into numbers,
            // and `chain` goes on with the new one behind them.
            // Why:
            // This is the old set without everything the new change clashes with.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const withCandidate = [...set.filter(fits), candidate];
            // ```
            let with_candidate: Vec<usize> = set
                .iter()
                .filter(|other| return fits(other))
                .copied()
                .chain([candidate])
                .collect();
            // When something had to go,
            // the old set stays a choice of its own.
            if with_candidate.len() <= set.len() {
                grown.push(set);
            }
            grown.push(with_candidate);
        }
        sets = without_smaller_ones(grown);
    }
    return sets;
}

/// What:
/// Leaves out every set whose entries all stand in another one too.
/// Why:
/// Such a set would offer a line in which a rule is missing for no reason.
fn without_smaller_ones(sets: Vec<Vec<usize>>) -> Vec<Vec<usize>> {
    let mut kept: Vec<Vec<usize>> = Vec::new();
    for (place, set) in sets.iter().enumerate() {
        let is_covered: bool = sets.iter().enumerate().any(|(other_place, other)| {
            let is_inside: bool = set.iter().all(|entry| return other.contains(entry));
            // Of two equal sets the first one stays.
            return other_place != place
                && is_inside
                && (other.len() > set.len() || other_place < place);
        });
        if !is_covered {
            kept.push(set.clone());
        }
    }
    return kept;
}

/// What:
/// Whether two changes cannot both be made.
/// Why:
/// Places alone do not tell:
/// two rules can write variables at the very same place,
/// and the command behind them can change as well.
fn clash(
    one: &TextEdit,
    other: &TextEdit,
) -> bool {
    // The same change made twice is no disagreement.
    if one.start == other.start && one.end == other.end && one.replacement == other.replacement {
        return false;
    }
    // What:
    // `match` on a pair looks at both values at once,
    // and `_` fits everything that is left.
    // Why:
    // Variables have a place of their own in front of a command,
    // so they clash only with other values for the same names
    // or with a rewrite that replaces the text around that place.
    // What several rules made together is not known exactly,
    // so there touching is enough.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if ('variables' in one && 'variables' in other) return one.start === other.start && disagree(one, other);
    // if ('variables' in one && other.origin === 'rewrite') return isInside(one.start, other);
    // if (one.origin === 'rewrite' && 'variables' in other) return isInside(other.start, one);
    // return touch(one, other);
    // ```
    return match (&one.origin, &other.origin) {
        (ChangeOrigin::Variables(left), ChangeOrigin::Variables(right)) => {
            one.start == other.start && disagree(left, right)
        }
        (ChangeOrigin::Variables(_), ChangeOrigin::Rewrite) => is_inside(one.start, other),
        (ChangeOrigin::Rewrite, ChangeOrigin::Variables(_)) => is_inside(other.start, one),
        _ => touch(one, other),
    };
}

/// What:
/// Whether two lists of variables want different things for the same name.
/// Why:
/// A command can only see one value.
fn disagree(
    left: &[CompiledEnvOp],
    right: &[CompiledEnvOp],
) -> bool {
    return left.iter().any(|one| {
        return right
            .iter()
            .any(|other| return variable_name(one) == variable_name(other) && one != other);
    });
}

/// What:
/// Whether a place lies within the text that a change replaces.
/// Why:
/// Its first byte does not count,
/// because what is put in there comes before the new text.
/// When the change only puts text in at that same place,
/// nobody can say which of the two should come first.
fn is_inside(
    place: usize,
    change: &TextEdit,
) -> bool {
    if change.start == change.end {
        return change.start == place;
    }
    return change.start < place && place < change.end;
}

/// What:
/// Whether two changes are about the same text.
/// Why:
/// A change that only puts text in covers no bytes,
/// and then it already counts when it stands at the edge of the other one:
/// nobody can say which of the texts should come first.
fn touch(
    one: &TextEdit,
    other: &TextEdit,
) -> bool {
    if one.start == one.end || other.start == other.end {
        return one.start <= other.end && other.start <= one.end;
    }
    return one.start < other.end && other.start < one.end;
}

/// What:
/// Puts the changes of all members into one list.
/// Why:
/// Variables that several members write in front of the same command are written together,
/// because only one text can stand at one place.
pub(crate) fn merge_changes(
    shell: Shell,
    changes: &[&MemberChange],
) -> Vec<TextEdit> {
    let mut merged: Vec<TextEdit> = Vec::new();
    let mut variables_at: BTreeMap<usize, Vec<CompiledEnvOp>> = BTreeMap::new();
    for change in changes.iter().flat_map(|member| return member.edits.iter()) {
        // What:
        // `let ... else` takes the list out when the change writes variables,
        // and runs the block when it does not.
        // `continue` goes on with the next change.
        // Why:
        // Every other change stays as it is.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!('variables' in change.origin)) { merged.push(change); continue; }
        // ```
        let ChangeOrigin::Variables(variables) = &change.origin else {
            merged.push(change.clone());
            continue;
        };
        // What:
        // `entry(...).or_default()` finds the list for this place and starts an empty one when there is none.
        // Why:
        // The first member that writes here cannot know that another one will.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const here = variablesAt.get(change.start) ?? [];
        // variablesAt.set(change.start, here);
        // ```
        let here: &mut Vec<CompiledEnvOp> = variables_at.entry(change.start).or_default();
        for variable in variables {
            if !here.contains(variable) {
                here.push(variable.clone());
            }
        }
    }
    for (place, variables) in variables_at {
        merged.push(change_that_writes(shell, place, variables));
    }
    return merged;
}

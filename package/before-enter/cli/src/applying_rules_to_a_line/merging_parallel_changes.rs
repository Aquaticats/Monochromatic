//! What:
//! Finds what parallel rules changed and whether they clash.
//! Why:
//! Each of them gives back a whole line,
//! and only what differs can be put together.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function findChange(base: string, changed: string, authors: string[]): MemberChange;
//! function findConflicts(changes: MemberChange[]): [number, number][];
//! ```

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
/// What a member changed is one piece of text to replace,
/// like the change of a single rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { TextEdit } from './what_a_rule_looks_at_and_changes.ts';
/// ```
use crate::applying_rules_to_a_line::what_a_rule_looks_at_and_changes::TextEdit;

/// What:
/// Finds the piece that differs between the line all members started from and what one of them made of it.
/// Why:
/// Everything that is the same at the start and at the end was not touched by the member.
pub(crate) fn find_change(
    base: &str,
    changed: &str,
    authors: Vec<String>,
) -> MemberChange {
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
    return MemberChange {
        edit: TextEdit {
            start,
            end: base.len() - same_at_end,
            replacement: changed[start..changed.len() - same_at_end].to_string(),
        },
        authors,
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
/// Finds every pair of changes that touch the same text and do not agree.
/// Why:
/// The warning names the rules on either side,
/// so it is not enough to know that there is a clash.
pub(crate) fn find_conflicts(changes: &[MemberChange]) -> Vec<(usize, usize)> {
    let mut conflicts: Vec<(usize, usize)> = Vec::new();
    for left in 0..changes.len() {
        // Starting behind `left` looks at each pair once.
        for right in (left + 1)..changes.len() {
            let (one, other): (&TextEdit, &TextEdit) = (&changes[left].edit, &changes[right].edit);
            // The same change made twice is no disagreement.
            if one != other && touch(one, other) {
                conflicts.push((left, right));
            }
        }
    }
    return conflicts;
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

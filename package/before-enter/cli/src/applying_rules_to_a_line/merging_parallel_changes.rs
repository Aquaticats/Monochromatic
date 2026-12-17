//! What:
//! Compares and merges the results of members of a parallel group.
//! Why:
//! Disjoint changes merge;
//! different changes to overlapping text warn,
//! hold the line and leave the result undefined.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function diffChange(base: string, result: string): MemberChange;
//! function findConflicts(changes: MemberChange[]): [number, number][];
//! ```

/// What:
/// What one member of a parallel group changed.
/// Why:
/// Members are compared only by these,
/// so it does not matter which rule or group made the change.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { MemberChange } from './what_a_rule_looks_at_and_changes.ts';
/// ```
use crate::applying_rules_to_a_line::what_a_rule_looks_at_and_changes::MemberChange;

/// What:
/// Describes how one member's result differs from the parallel base line.
/// Why:
/// The common prefix and suffix leave the changed range that clashes are checked for.
pub(crate) fn diff_change(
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
pub(crate) fn find_conflicts(changes: &[MemberChange]) -> Vec<(usize, usize)> {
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
fn ranges_overlap(
    left_start: usize,
    left_end: usize,
    right_start: usize,
    right_end: usize,
) -> bool {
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
pub(crate) fn apply_changes(
    base: &str,
    changes: &[MemberChange],
) -> String {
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

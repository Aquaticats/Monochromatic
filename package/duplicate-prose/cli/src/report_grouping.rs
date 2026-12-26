//! What:
//!     Joins scored pairs into groups under the half-of-the-group rule,
//!     hashes each group's paths and texts into its identifier,
//!     measures how far its files lie apart and orders the groups.
//! Why:
//!     Chained pairs can relate hundreds of passages that have little to do with each other,
//!     so a passage joins a group only when its pairs with at least half of the passages already in it are reported ones,
//!     and far-apart copies should come first when two groups score nearly the same.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // reportGrouping.ts
//! // buildGroups(passages, pairs): ReportGroup[]
//! ```

/// Import the maps and sets that hold adjacency,
/// groups and membership tests.
/// What:
///     `HashMap` keys values with no order,
///     and `HashSet` keeps unique values;
///     their siblings `BTreeMap` and `BTreeSet` keep sorted order.
/// Why:
///     Pair adjacency and group membership are looked up by passage index while grouping.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: new Map() and new Set().
/// ```
use std::collections::{
    HashMap,
    HashSet,
};

/// Import the group identity helpers.
/// What:
///     `group_identifier` hashes a group's paths and texts,
///     and `group_folder_distance` measures how far apart its files lie;
///     their siblings are the report settings.
/// Why:
///     Grouping reads these identity facts when it turns build groups into report groups.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { groupFolderDistance, groupIdentifier } from './reportGroupIdentity.ts';
/// ```
use crate::report_group_identity::{
    group_folder_distance,
    group_identifier,
};
/// Import the folder-distance bonus.
/// What:
///     `FOLDER_DISTANCE_BONUS` is the small score added per folder step;
///     its siblings are the threshold and identifier width.
/// Why:
///     Group ordering reads this named setting rather than a repeated literal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FOLDER_DISTANCE_BONUS } from './reportSettings.ts';
/// ```
use crate::report_settings::FOLDER_DISTANCE_BONUS;
/// Import the shared records.
/// What:
///     `ReportPassage` is the passage record,
///     `ScoredPair` is the edge record and `ReportGroup` is the group record;
///     their siblings are the scan result and current passages.
/// Why:
///     Grouping reads scored pairs and passages and returns the ordered report groups.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ReportGroup, ReportPassage, ScoredPair } from './reportModel.ts';
/// ```
use crate::report_model::{
    ReportGroup,
    ReportPassage,
    ScoredPair,
};

/// What:
///     One group while passages are being added and merged.
/// Why:
///     The member list keeps output order while the set answers half-of-the-group checks quickly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type GroupBuild = { members: number[]; memberSet: Set<number> };
/// ```
struct GroupBuild {
    /// Passage indexes of the group in the order they joined.
    members: Vec<usize>,
    /// The same passage indexes for fast membership checks.
    member_set: HashSet<usize>,
}

/// What:
///     Groups the scored pairs under the half-of-the-group rule and orders the groups for the report.
/// Why:
///     Every passage joins only when it pairs with at least half of the current group,
///     which stops a chain from becoming one unrelated group.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function buildGroups(passages: ReportPassage[], pairs: ScoredPair[]): ReportGroup[]
/// ```
pub(crate) fn build_groups(
    passages: &[ReportPassage],
    pairs: &[ScoredPair],
) -> Vec<ReportGroup> {
    // `HashMap::new()` holds each passage's reported partners for half-of-the-group checks.
    let mut adjacency: HashMap<usize, Vec<usize>> = HashMap::new();
    for pair in pairs.iter() {
        adjacency.entry(pair.first).or_default().push(pair.second);
        adjacency.entry(pair.second).or_default().push(pair.first);
    }
    // `Vec::new()` holds the pairs before sorting them from strongest to weakest.
    let mut sorted_pairs: Vec<&ScoredPair> = pairs.iter().collect();
    sorted_pairs.sort_unstable_by(|left, right| {
        return right
            .score
            .total_cmp(&left.score)
            .then_with(|| return left.first.cmp(&right.first))
            .then_with(|| return left.second.cmp(&right.second));
    });
    // `Vec::new()` holds group slots while merges can empty a slot.
    let mut groups: Vec<Option<GroupBuild>> = Vec::new();
    // `HashMap::new()` maps each grouped passage to its group slot.
    let mut group_of: HashMap<usize, usize> = HashMap::new();
    for pair in sorted_pairs {
        let first_group: Option<usize> = group_of.get(&pair.first).copied();
        let second_group: Option<usize> = group_of.get(&pair.second).copied();
        match (first_group, second_group) {
            (None, None) => {
                start_group(pair.first, pair.second, &mut groups, &mut group_of);
            }
            (Some(group_id), None) => {
                try_add_member(
                    pair.second,
                    group_id,
                    &adjacency,
                    &mut groups,
                    &mut group_of,
                );
            }
            (None, Some(group_id)) => {
                try_add_member(
                    pair.first,
                    group_id,
                    &adjacency,
                    &mut groups,
                    &mut group_of,
                );
            }
            (Some(first_id), Some(second_id)) if first_id != second_id => {
                merge_groups(
                    first_id,
                    second_id,
                    &adjacency,
                    &mut groups,
                    &mut group_of,
                );
            }
            _ => {}
        }
    }
    // `HashMap::new()` keeps each final group's highest pair score.
    let mut max_scores: HashMap<usize, f64> = HashMap::new();
    for pair in pairs.iter() {
        let first_group: Option<usize> = group_of.get(&pair.first).copied();
        let second_group: Option<usize> = group_of.get(&pair.second).copied();
        let (Some(first_id), Some(second_id)) = (first_group, second_group) else {
            continue;
        };
        if first_id != second_id {
            continue;
        }
        if !groups_has_slot(&groups, first_id) {
            continue;
        }
        let current: f64 = match max_scores.get(&first_id) {
            Some(score) => *score,
            None => pair.score,
        };
        if pair.score > current {
            max_scores.insert(first_id, pair.score);
        } else {
            max_scores.insert(first_id, current);
        }
    }
    // `Vec::new()` collects one report group per non-empty group slot.
    let mut report_groups: Vec<ReportGroup> = Vec::new();
    for (group_id, maybe_group) in groups.into_iter().enumerate() {
        let Some(group) = maybe_group else {
            continue;
        };
        if group.members.len() < 2 {
            continue;
        }
        let score: f64 = match max_scores.get(&group_id) {
            Some(value) => *value,
            None => continue,
        };
        let mut members: Vec<usize> = group.members;
        members.sort_by(|left, right| {
            let left_passage: &ReportPassage = &passages[*left];
            let right_passage: &ReportPassage = &passages[*right];
            return left_passage
                .path
                .cmp(&right_passage.path)
                .then_with(|| return left_passage.start_line.cmp(&right_passage.start_line))
                .then_with(|| return left_passage.text.cmp(&right_passage.text));
        });
        let folder_distance: usize = group_folder_distance(passages, members.as_slice());
        let id: String = group_identifier(passages, members.as_slice());
        report_groups.push(ReportGroup {
            id,
            score,
            folder_distance,
            passages: members,
        });
    }
    report_groups.sort_by(|left, right| {
        let left_rank: f64 = left.score
            + (left.folder_distance as f64) * FOLDER_DISTANCE_BONUS;
        let right_rank: f64 = right.score
            + (right.folder_distance as f64) * FOLDER_DISTANCE_BONUS;
        return right_rank
            .total_cmp(&left_rank)
            .then_with(|| return left.id.cmp(&right.id));
    });
    return report_groups;
}

/// What:
///     Says whether one group slot still holds a live group.
/// Why:
///     A fully merged donor slot is emptied and must not count its pairs as its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function groupsHasSlot(groups: (GroupBuild | undefined)[], id: number): boolean {
///   return groups[id] !== undefined;
/// }
/// ```
fn groups_has_slot(
    groups: &[Option<GroupBuild>],
    group_id: usize,
) -> bool {
    return matches!(groups.get(group_id), Some(Some(_group)));
}

/// What:
///     Starts a new two-passage group from the first strongest pair of two ungrouped passages.
/// Why:
///     Every group begins with a pair that is reported above the threshold.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function startGroup(first: number, second: number, groups, groupOf): void {
///   groups.push({ members: [first, second], memberSet: new Set([first, second]) });
///   groupOf.set(first, groups.length - 1); groupOf.set(second, groups.length - 1);
/// }
/// ```
fn start_group(
    first: usize,
    second: usize,
    groups: &mut Vec<Option<GroupBuild>>,
    group_of: &mut HashMap<usize, usize>,
) {
    let group_id: usize = groups.len();
    // `HashSet::new()` holds both starting passages for future half checks.
    let mut member_set: HashSet<usize> = HashSet::new();
    member_set.insert(first);
    member_set.insert(second);
    groups.push(Some(GroupBuild {
        members: vec![first, second],
        member_set,
    }));
    group_of.insert(first, group_id);
    group_of.insert(second, group_id);
}

/// What:
///     Counts whether a passage has reported pairs with at least half of the passages in a group.
/// Why:
///     The half-of-the-group rule prevents long chains from joining passages that share only one neighbour.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function hasHalfPairs(member: number, groupId: number, adjacency, groups): boolean {
///   const group = groups[groupId]; if (!group) return false;
///   let count = 0;
///   for (const neighbor of adjacency.get(member) ?? []) if (group.memberSet.has(neighbor)) count++;
///   return count * 2 >= group.memberSet.size;
/// }
/// ```
fn has_half_pairs(
    member: usize,
    group_id: usize,
    adjacency: &HashMap<usize, Vec<usize>>,
    groups: &[Option<GroupBuild>],
) -> bool {
    let Some(Some(group)) = groups.get(group_id) else {
        return false;
    };
    let Some(neighbors) = adjacency.get(&member) else {
        return false;
    };
    // `usize` counts the passage's reported partners already in this group.
    let mut count: usize = 0;
    for neighbor in neighbors.iter() {
        if group.member_set.contains(neighbor) {
            count += 1;
        }
    }
    return count * 2 >= group.member_set.len();
}

/// What:
///     Adds one passage to a group when the half-of-the-group rule allows it.
/// Why:
///     A rejected passage can still join another group later through its other pairs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function tryAddMember(member, groupId, adjacency, groups, groupOf): void {
///   if (!hasHalfPairs(member, groupId, adjacency, groups)) return;
///   const group = groups[groupId]!; group.members.push(member); group.memberSet.add(member);
///   groupOf.set(member, groupId);
/// }
/// ```
fn try_add_member(
    member: usize,
    group_id: usize,
    adjacency: &HashMap<usize, Vec<usize>>,
    groups: &mut [Option<GroupBuild>],
    group_of: &mut HashMap<usize, usize>,
) {
    if !has_half_pairs(member, group_id, adjacency, groups) {
        return;
    }
    add_member(member, group_id, groups, group_of);
}

/// What:
///     Adds a passage known to qualify into a group and records its group.
/// Why:
///     Both normal addition and group merging need the same three updates.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function addMember(member, groupId, groups, groupOf): void {
///   const group = groups[groupId]!; group.members.push(member); group.memberSet.add(member);
///   groupOf.set(member, groupId);
/// }
/// ```
fn add_member(
    member: usize,
    group_id: usize,
    groups: &mut [Option<GroupBuild>],
    group_of: &mut HashMap<usize, usize>,
) {
    let Some(Some(group)) = groups.get_mut(group_id) else {
        return;
    };
    group.members.push(member);
    group.member_set.insert(member);
    group_of.insert(member, group_id);
}

/// What:
///     Merges two groups one donor passage at a time under the half-of-the-group rule.
/// Why:
///     A dense clique can start two groups before a cross-pair arrives,
///     and each donor passage must qualify against the growing recipient group.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function mergeGroups(firstId, secondId, adjacency, groups, groupOf): void {
///   // choose larger recipient, then move qualifying donor members in index order
/// }
/// ```
fn merge_groups(
    first_id: usize,
    second_id: usize,
    adjacency: &HashMap<usize, Vec<usize>>,
    groups: &mut [Option<GroupBuild>],
    group_of: &mut HashMap<usize, usize>,
) {
    let first_size: usize = group_size(groups, first_id);
    let second_size: usize = group_size(groups, second_id);
    let (recipient, donor): (usize, usize) = if first_size > second_size
        || (first_size == second_size && first_id < second_id)
    {
        (first_id, second_id)
    } else {
        (second_id, first_id)
    };
    // `Vec::new()` collects donor members before moving any of them.
    let mut donor_members: Vec<usize> = match groups.get(donor) {
        Some(Some(group)) => group.members.clone(),
        _ => Vec::new(),
    };
    donor_members.sort_unstable();
    for member in donor_members {
        if has_half_pairs(member, recipient, adjacency, groups) {
            add_member(member, recipient, groups, group_of);
        }
    }
    // `retain` keeps donor members that failed the half rule.
    let donor_empty: bool = match groups.get_mut(donor) {
        Some(Some(group)) => {
            group
                .members
                .retain(|member| return group_of.get(member) == Some(&donor));
            group.member_set = group.members.iter().copied().collect();
            group.members.is_empty()
        }
        _ => true,
    };
    if donor_empty {
        groups[donor] = None;
    }
}

/// What:
///     Returns the number of passages in one live group slot.
/// Why:
///     Merging keeps the larger group as recipient so fewer passages can fail the half rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function groupSize(groups, id): number { return groups[id]?.members.length ?? 0; }
/// ```
fn group_size(
    groups: &[Option<GroupBuild>],
    group_id: usize,
) -> usize {
    return match groups.get(group_id) {
        Some(Some(group)) => group.members.len(),
        _ => 0,
    };
}

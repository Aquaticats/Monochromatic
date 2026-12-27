//! What:
//!     Joins scored pairs into groups under the half-of-the-group rule,
//!     hashes each group's paths and texts into its identifier,
//!     measures how far its files lie apart and orders the groups.
//! Why:
//!     Chained pairs can relate hundreds of places that have little to do with each other,
//!     so a place joins a group only when its pairs with at least half of the places already in it are reported ones.
//!     A pair whose places do not come into one group this way gets a group of its own,
//!     so no reported pair is lost,
//!     and far-apart copies should come first when two groups score nearly the same.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // reportGrouping.ts
//! // buildGroups(places, pairs): ReportGroup[]
//! ```

/// Import the maps and sets that hold adjacency,
/// groups and membership tests.
/// What:
///     `HashMap` keys values with no order,
///     and `HashSet` keeps unique values;
///     their siblings `BTreeMap` and `BTreeSet` keep sorted order.
/// Why:
///     Pair adjacency and group membership are looked up by place index while grouping.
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
/// Import the shared records.
/// What:
///     `ReportPlace` is the place record,
///     `ScoredPair` is the edge record and `ReportGroup` is the group record;
///     their siblings are the scan result and current places.
/// Why:
///     Grouping reads scored pairs and places and returns the ordered report groups.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ReportGroup, ReportPlace, ScoredPair } from './reportModel.ts';
/// ```
use crate::report_model::{
    ReportGroup,
    ReportPlace,
    ScoredPair,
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

/// What:
///     Groups the scored pairs and orders the groups for the report.
/// Why:
///     Each round joins what belongs together and leaves the pairs whose places went into different groups.
///     Those pairs go into the next round,
///     so in the end each pair stands in a group,
///     and a place may stand in several.
///     A round always places its strongest pair,
///     so the rounds come to an end.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function buildGroups(places: ReportPlace[], pairs: ScoredPair[]): ReportGroup[]
/// ```
pub(crate) fn build_groups(
    places: &[ReportPlace],
    pairs: &[ScoredPair],
) -> Vec<ReportGroup> {
    let mut report_groups: Vec<ReportGroup> = Vec::new();
    // `to_vec` copies the borrowed pairs, because the rounds use the list up.
    let mut waiting: Vec<ScoredPair> = pairs.to_vec();
    waiting.sort_unstable_by(|left, right| {
        return right
            .score
            .total_cmp(&left.score)
            .then_with(|| return left.first.cmp(&right.first))
            .then_with(|| return left.second.cmp(&right.second));
    });
    while !waiting.is_empty() {
        let group_of: HashMap<usize, usize> = join_pairs(waiting.as_slice());
        let mut scores: HashMap<usize, f64> = HashMap::new();
        let mut left_over: Vec<ScoredPair> = Vec::new();
        for pair in waiting {
            let group: Option<&usize> = group_of.get(&pair.first);
            match group {
                Some(number) if group_of.get(&pair.second) == group => {
                    // The pairs come strongest first, so the first one of a group has its highest score.
                    scores.entry(*number).or_insert(pair.score);
                }
                _ => left_over.push(pair),
            }
        }
        let mut members_of: HashMap<usize, Vec<usize>> = HashMap::new();
        for (place, number) in group_of {
            members_of.entry(number).or_default().push(place);
        }
        for (number, members) in members_of {
            if let Some(score) = scores.get(&number) {
                report_groups.push(report_group(places, members, *score));
            }
        }
        waiting = left_over;
    }
    report_groups.sort_by(|left, right| {
        return rank(right)
            .total_cmp(&rank(left))
            .then_with(|| return left.id.cmp(&right.id));
    });
    return report_groups;
}

/// What:
///     The number the report orders groups by:
///     the score and a small bonus for files that lie far apart.
/// Why:
///     Nobody sees two copies in distant folders side by side,
///     so between nearly equal scores those come first.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function rank(group: ReportGroup): number
/// ```
fn rank(group: &ReportGroup) -> f64 {
    return group.score + (group.folder_distance as f64) * FOLDER_DISTANCE_BONUS;
}

/// What:
///     Turns the places of one group into the form the report prints.
/// Why:
///     The identifier must not depend on the order in which the places joined,
///     so they are sorted by path and line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function reportGroup(places: ReportPlace[], members: number[], score: number): ReportGroup
/// ```
fn report_group(
    places: &[ReportPlace],
    mut members: Vec<usize>,
    score: f64,
) -> ReportGroup {
    members.sort_by(|left, right| {
        let left_place: &ReportPlace = &places[*left];
        let right_place: &ReportPlace = &places[*right];
        return left_place
            .path
            .cmp(&right_place.path)
            .then_with(|| return left_place.start_line.cmp(&right_place.start_line))
            .then_with(|| return left.cmp(right));
    });
    return ReportGroup {
        id: group_identifier(places, members.as_slice()),
        score,
        folder_distance: group_folder_distance(places, members.as_slice()),
        places: members,
    };
}

/// What:
///     Goes through the pairs once,
///     strongest first,
///     and answers the number of the group each place came into.
/// Why:
///     A group only grows:
///     a place joins it,
///     or a smaller group joins it whole.
///     So two places that came together stay together,
///     and every group holds at least the pair it began with.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function joinPairs(pairs: ScoredPair[]): Map<number, number>
/// ```
fn join_pairs(pairs: &[ScoredPair]) -> HashMap<usize, usize> {
    let mut partners: HashMap<usize, Vec<usize>> = HashMap::new();
    for pair in pairs.iter() {
        partners.entry(pair.first).or_default().push(pair.second);
        partners.entry(pair.second).or_default().push(pair.first);
    }
    let mut groups: Vec<HashSet<usize>> = Vec::new();
    let mut group_of: HashMap<usize, usize> = HashMap::new();
    for pair in pairs.iter() {
        // `copied` takes the number out of the borrowed answer, so the map can change afterwards.
        let first_group: Option<usize> = group_of.get(&pair.first).copied();
        let second_group: Option<usize> = group_of.get(&pair.second).copied();
        match (first_group, second_group) {
            (None, None) => {
                group_of.insert(pair.first, groups.len());
                group_of.insert(pair.second, groups.len());
                groups.push(HashSet::from([pair.first, pair.second]));
            }
            (Some(number), None) => {
                if goes_with(pair.second, &groups[number], &partners) {
                    groups[number].insert(pair.second);
                    group_of.insert(pair.second, number);
                }
            }
            (None, Some(number)) => {
                if goes_with(pair.first, &groups[number], &partners) {
                    groups[number].insert(pair.first);
                    group_of.insert(pair.first, number);
                }
            }
            (Some(first_number), Some(second_number)) => {
                if first_number == second_number {
                    continue;
                }
                let (larger, smaller): (usize, usize) =
                    if groups[first_number].len() >= groups[second_number].len() {
                        (first_number, second_number)
                    } else {
                        (second_number, first_number)
                    };
                let all_go: bool = groups[smaller]
                    .iter()
                    .all(|place| return goes_with(*place, &groups[larger], &partners));
                if all_go {
                    // `take` moves the smaller group out and leaves an empty one in its place.
                    let moved: HashSet<usize> = std::mem::take(&mut groups[smaller]);
                    for place in moved {
                        groups[larger].insert(place);
                        group_of.insert(place, larger);
                    }
                }
            }
        }
    }
    return group_of;
}

/// What:
///     Says whether a place has reported pairs with at least half of a group.
/// Why:
///     One pair is enough to say that two places agree,
///     but in a long chain the ends have nothing to do with each other.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function goesWith(place: number, group: Set<number>, partners: Map<number, number[]>): boolean
/// ```
fn goes_with(
    place: usize,
    group: &HashSet<usize>,
    partners: &HashMap<usize, Vec<usize>>,
) -> bool {
    let Some(known) = partners.get(&place) else {
        return false;
    };
    let in_group: usize = known
        .iter()
        .filter(|partner| return group.contains(*partner))
        .count();
    return in_group * 2 >= group.len();
}

//! What:
//!     Turns candidate pairs into shown check pairs:
//!     keeps pairs whose averaged `rerank-2.5` score reaches the check cut-off or whose texts are equal,
//!     orders the touched place first,
//!     and hides dismissed pairs and pairs inside a dismissed report group.
//! Why:
//!     The check output shows only the deciding score,
//!     and dismissals live in the same file as the report's.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // checkPairs.ts
//! export type ShownPair = { id: string; score: number; touched: number; other: number };
//! export function placesOfIndex(index: PlaceIndex): ReportPlace[]
//! export function shownPairs(index, pairs, touched, current, dismissals, databaseFile): ShownPair[]
//! ```

/// Import the named check showing cut-off.
/// What:
///     `CHECK_SHOW_THRESHOLD` is 0.62 from the accepted plan;
///     its sibling `CHECK_SECOND_MODEL_THRESHOLD` is the first model's cut-off.
/// Why:
///     A pair is shown only when its averaged second-model score reaches this setting.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CHECK_SHOW_THRESHOLD } from './check_settings.ts';
/// ```
use crate::check_settings::CHECK_SHOW_THRESHOLD;
/// Import the group identifier builder.
/// What:
///     `group_identifier` hashes a group's paths and texts into the report's identifier;
///     its sibling `group_folder_distance` measures file distance.
/// Why:
///     A pair's identifier is made by the same rule as a report group holding those two places.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { groupIdentifier } from './reportGroupIdentity.ts';
/// ```
use crate::report_group_identity::group_identifier;
/// Import the group builder.
/// What:
///     `build_groups` joins report scored pairs into groups and orders them;
///     its sibling `stored_pairs` finds the report's pairs.
/// Why:
///     A dismissed report group hides a check pair whose two places both stand in that group.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { buildGroups } from './reportGrouping.ts';
/// ```
use crate::report_grouping::build_groups;
/// Import the shared report records.
/// What:
///     `ReportPlace` holds one place and `CurrentPlaces` holds the current scan;
///     their siblings are the score and group records.
/// Why:
///     The pair identifier and dismissed group lookup use the report's own records.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ReportPlace } from './reportModel.ts';
/// import type { CurrentPlaces } from './reportPlaces.ts';
/// ```
use crate::report_model::ReportPlace;
/// Import the current place scan record.
/// What:
///     `CurrentPlaces` holds the places as they are now;
///     its sibling is `ReportPlace`.
/// Why:
///     The dismissed group lookup uses the same current place list the report reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { CurrentPlaces } from './reportPlaces.ts';
/// ```
use crate::report_places::CurrentPlaces;
/// Import the stored report pairs and report cut-off.
/// What:
///     `stored_pairs` reads report groups from stored scores and `REPORT_THRESHOLD` is 0.72;
///     their siblings are the report formatter and path filter.
/// Why:
///     Dismissed report groups must be found from the same stored scores the report uses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { storedPairs } from './reportScores.ts';
/// import { REPORT_THRESHOLD } from './reportSettings.ts';
/// ```
use crate::report_scores::stored_pairs;
/// Import the report score cut-off.
/// What:
///     `REPORT_THRESHOLD` is 0.72 from the accepted plan;
///     its siblings are the check thresholds.
/// Why:
///     Dismissed report groups are those the report itself would show at this cut-off.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { REPORT_THRESHOLD } from './reportSettings.ts';
/// ```
use crate::report_settings::REPORT_THRESHOLD;
/// Import the reranker model names and instruction.
/// What:
///     `RERANK_INSTRUCTION_ONCE` is the instruction in front of the stored score that decides;
///     their sibling `RERANK_LITE_MODEL` is the first model.
/// Why:
///     The shown score is the averaged stored `rerank-2.5` score with the plan's instruction.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { RERANK_INSTRUCTED_MODEL, RERANK_INSTRUCTION_ONCE } from './rerank_api.ts';
/// ```
use crate::rerank_api::{
    RERANK_INSTRUCTED_MODEL,
    RERANK_INSTRUCTION_ONCE,
};
/// Import the candidate pair,
/// place index and equal-text score types.
/// What:
///     `CandidatePair` names two place indexes,
///     `PlaceIndex` holds their hashes and paths;
///     their sibling is `IDENTICAL_TEXT_SCORE`.
///     their siblings are the place positions.
/// Why:
///     The removal reads hashes from the index and gives equal texts their score of 1 without a request.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { CandidatePair, PlaceIndex } from './scoringIndex.ts';
/// import { IDENTICAL_TEXT_SCORE } from './scoringSettings.ts';
/// ```
use crate::scoring_index::{
    CandidatePair,
    PlaceIndex,
};
/// Import the equal-text score.
/// What:
///     `IDENTICAL_TEXT_SCORE` is 1;
///     its sibling is the second-model threshold.
/// Why:
///     Equal texts show with score 1 and need no request.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { IDENTICAL_TEXT_SCORE } from './scoringSettings.ts';
/// ```
use crate::scoring_settings::IDENTICAL_TEXT_SCORE;
/// Import the SQLite store.
/// What:
///     `VectorStore::open_existing_read_only` opens the shared database without changing it;
///     its sibling `ScoreLookup` reads one directional stored score.
/// Why:
///     The check reads the scores its run stored to decide which pairs to show.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { VectorStore } from './vectorStore.ts';
/// ```
use crate::vector_store::VectorStore;
/// Import the set type.
/// What:
///     `HashSet` looks up membership with no order;
///     its siblings are `BTreeSet`,
///     which keeps sorted order,
///     and `Vec`,
///     which keeps duplicates.
/// Why:
///     Dismissed identifiers and dismissed group members are membership questions.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: new Set<string>().
/// ```
use std::collections::HashSet;
/// Import the borrowed path type for the database file.
/// What:
///     `Path` borrows a file-system path;
///     its sibling `PathBuf` owns one.
/// Why:
///     The removal reads the database file the caller already resolved.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: string paths.
/// ```
use std::path::Path;

/// What:
///     One pair the check shows,
///     with its identifier,
///     score and two place indexes.
/// Why:
///     The formatter needs to print the touched place first and the other one second.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ShownPair = { id: string; score: number; touched: number; other: number };
/// ```
pub(crate) struct ShownPair {
    /// Twelve lowercase hexadecimal digits made like a report group identifier.
    pub(crate) id: String,
    /// The averaged `rerank-2.5` score or the equal-text score of 1.
    pub(crate) score: f64,
    /// Index into the current place list of the touched place.
    pub(crate) touched: usize,
    /// Index into the current place list of the other place.
    pub(crate) other: usize,
}

/// What:
///     Builds report places from the one place index a check works on.
/// Why:
///     Pair identifiers and dismissed report groups use the report's place record and unchanged indices.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function placesOfIndex(index: PlaceIndex): ReportPlace[] {
///   return index.positions.map((position) => ({ path: index.paths[position.pathId], ... }));
/// }
/// ```
pub(crate) fn places_of_index(index: &PlaceIndex) -> Vec<ReportPlace> {
    // `Vec::with_capacity` reserves one report place per listed place in the same order.
    let mut places: Vec<ReportPlace> = Vec::with_capacity(index.positions.len());
    for position in index.positions.iter() {
        places.push(ReportPlace {
            // `.clone()` copies the path, because the index keeps its own list.
            path: index.paths[position.path_id].clone(),
            start_line: position.start_line,
            // `.clone()` copies the text, because the index keeps its own for requests.
            text: position.text.clone(),
            text_sha256: position.text_sha256,
        });
    }
    return places;
}

/// What:
///     Finds the check pairs worth showing and removes dismissed ones.
/// Why:
///     Only pairs with a touched place can reach the list,
///     equal texts show without a score,
///     and either a dismissed pair identifier or a dismissed report group holding both places hides it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function shownPairs(index, pairs, touched, current, dismissals, databaseFile): ShownPair[]
/// ```
pub(crate) fn shown_pairs(
    index: &PlaceIndex,
    pairs: &[CandidatePair],
    touched: &[usize],
    current: &CurrentPlaces,
    dismissals: &[String],
    database_file: &Path,
) -> Result<Vec<ShownPair>, String> {
    // `vec![false; ...]` marks every touched place position for quick lookup.
    let mut touched_flags: Vec<bool> = vec![false; index.positions.len()];
    for place_index in touched.iter() {
        touched_flags[*place_index] = true;
    }
    // `open_existing_read_only` reads the scores the run stored without writing.
    let store: Option<VectorStore> = VectorStore::open_existing_read_only(database_file, "check")?;
    // `prepare_score_lookup` compiles the directional score query once; version 1 files have none.
    let mut lookup = match store.as_ref() {
        Some(open) => open.prepare_score_lookup()?,
        None => None,
    };
    // `HashSet::new()` holds the dismissed identifiers in file order' lookup form.
    let mut dismissed_ids: HashSet<&str> = HashSet::new();
    for identifier in dismissals.iter() {
        dismissed_ids.insert(identifier.as_str());
    }
    // `Vec::new()` holds the member sets of report groups whose identifiers are dismissed.
    let mut dismissed_group_members: Vec<HashSet<usize>> = Vec::new();
    if !dismissals.is_empty() {
        let report_found = stored_pairs(current, REPORT_THRESHOLD)?;
        let groups = build_groups(current.places.as_slice(), report_found.pairs.as_slice());
        for group in groups {
            if dismissed_ids.contains(group.id.as_str()) {
                // `collect` turns the group's place list into a membership set.
                let members: HashSet<usize> = group.places.into_iter().collect();
                dismissed_group_members.push(members);
            }
        }
    }
    // `Vec::new()` collects the pairs that survive the score and dismissal rules.
    let mut shown: Vec<ShownPair> = Vec::new();
    for pair in pairs.iter() {
        let first_hash: [u8; 32] = index.positions[pair.first].text_sha256;
        let second_hash: [u8; 32] = index.positions[pair.second].text_sha256;
        // This expression gives equal texts score 1 and otherwise requires the stored second-model average.
        let score: f64 = if first_hash == second_hash {
            IDENTICAL_TEXT_SCORE
        } else {
            let Some(active_lookup) = lookup.as_mut() else {
                continue;
            };
            let forward: Option<f64> = active_lookup.score(
                RERANK_INSTRUCTED_MODEL,
                RERANK_INSTRUCTION_ONCE,
                &first_hash,
                &second_hash,
            )?;
            let backward: Option<f64> = active_lookup.score(
                RERANK_INSTRUCTED_MODEL,
                RERANK_INSTRUCTION_ONCE,
                &second_hash,
                &first_hash,
            )?;
            let (Some(first_score), Some(second_score)) = (forward, backward) else {
                continue;
            };
            let average: f64 = (first_score + second_score) / 2.0;
            if average < CHECK_SHOW_THRESHOLD {
                continue;
            }
            average
        };
        let touched_flag: bool = touched_flags[pair.first];
        let other_flag: bool = touched_flags[pair.second];
        // A pair with no touched place must never be shown, though the chosen search prevents it.
        if !touched_flag && !other_flag {
            continue;
        }
        let (touched_index, other_index): (usize, usize) = if touched_flag {
            (pair.first, pair.second)
        } else {
            (pair.second, pair.first)
        };
        let identifier: String =
            group_identifier(current.places.as_slice(), &[touched_index, other_index]);
        if dismissed_ids.contains(identifier.as_str()) {
            continue;
        }
        // This flag records whether a dismissed report group holds both places.
        let mut hidden_by_group: bool = false;
        for members in dismissed_group_members.iter() {
            if members.contains(&touched_index) && members.contains(&other_index) {
                hidden_by_group = true;
                break;
            }
        }
        if hidden_by_group {
            continue;
        }
        shown.push(ShownPair {
            id: identifier,
            score,
            touched: touched_index,
            other: other_index,
        });
    }
    shown.sort_by(|left, right| {
        return right
            .score
            .total_cmp(&left.score)
            .then_with(|| return left.id.cmp(&right.id));
    });
    return Ok(shown);
}

//! What:
//!     Turns candidate pairs into shown check pairs:
//!     reads each pair's stored scores through the place evaluator,
//!     keeps every pair from the shared rule cut-off up or with equal texts,
//!     orders the touched place first,
//!     and hides dismissed pairs and pairs inside a dismissed report group.
//! Why:
//!     The check output shows the shared rule's people-facing score,
//!     the statement each place repeats most clearly,
//!     and the same dismissals the report reads.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // checkPairs.ts
//! export type ShownPair = { id: string; score: number; touched: number; other: number; touchedStatement: string; otherStatement: string; touchedStatementLine: number; otherStatementLine: number };
//! export function placesOfIndex(index: PlaceIndex): ReportPlace[]
//! export function shownPairs(index, pairs, touched, current, dismissals, databaseFile): ShownPair[]
//! ```

/// Import the pair evaluator and its records.
/// What:
///     `evaluate_place_pair` reads stored scores into a result,
///     `PlacePairAnswer` separates missing,
///     ruled-out,
///     equal and scored pairs,
///     and `PlacePairEvaluation` carries the best statement of each place;
///     their sibling `StatementHit` is one statement with its score.
/// Why:
///     Check and report ask the same stored-score question and show the same rule result.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { evaluatePlacePair, type PlacePairAnswer, type PlacePairEvaluation, type StatementHit } from './placeResult.ts';
/// ```
use crate::place_result::{
    PlacePairAnswer,
    PlacePairEvaluation,
    StatementHit,
    evaluate_place_pair,
};
/// Import the shared rule cut-off.
/// What:
///     `PLACE_RULE_SHOW_CUTOFF` holds the result cut-off and the people score it stands for;
///     its siblings are the step 3 and step 4 cut-offs.
/// Why:
///     Check shows every pair whose rule result reaches this one shared setting.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PLACE_RULE_SHOW_CUTOFF } from './placeRule.ts';
/// ```
use crate::place_rule::PLACE_RULE_SHOW_CUTOFF;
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
/// Import the stored report pairs.
/// What:
///     `stored_pairs` reads report groups from stored scores;
///     its sibling is the report formatter.
/// Why:
///     Dismissed report groups must be found from the same stored scores the report uses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { storedPairs } from './reportScores.ts';
/// ```
use crate::report_scores::stored_pairs;
/// Import the report score cut-off.
/// What:
///     `REPORT_THRESHOLD` is 0.72 from the accepted plan;
///     its siblings are the shared place rule cut-offs.
/// Why:
///     Dismissed report groups are those the report itself would show at this cut-off.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { REPORT_THRESHOLD } from './reportSettings.ts';
/// ```
use crate::report_settings::REPORT_THRESHOLD;
/// Import the prepared directional score lookup.
/// What:
///     `ScoreLookup::score` answers one stored directional score or `None`;
///     its sibling `VectorStore` owns the connection the lookup borrows.
/// Why:
///     Every candidate pair is evaluated through one prepared lookup.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ScoreLookup } from './rerank_store.ts';
/// ```
use crate::rerank_store::ScoreLookup;
/// Import the place index records.
/// What:
///     `PlaceIndex` holds the listed places,
///     paths and text hashes,
///     and `CandidatePair` holds two place indexes;
///     their sibling `PlacePosition` holds one place's facts.
/// Why:
///     The filter reads each pair's place texts and hashes from the one index.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { CandidatePair, PlaceIndex } from './scoring_index.ts';
/// ```
use crate::scoring_index::{
    CandidatePair,
    PlaceIndex,
};
/// Import the source-line lookup shared with the report's place formatter.
/// What:
///     `statement_line` finds the first line of the paragraph holding a statement;
///     its sibling `innermost_heading` names the place's innermost heading.
/// Why:
///     Check and report point at the same paragraph line for a shown statement.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { statementLine } from './shownPlace.ts';
/// ```
use crate::shown_place::statement_line;
/// Import the SQLite store.
/// What:
///     `VectorStore::open_existing_read_only` opens the shared database without changing it;
///     its sibling `prepare_score_lookup` reads one directional stored score.
/// Why:
///     The check reads the scores its run stored to decide which pairs to show.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { VectorStore } from './vector_store.ts';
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
///     The filter reads the database file the caller already resolved.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: string paths.
/// ```
use std::path::Path;

/// What:
///     One pair the check shows,
///     with its identifier,
///     score,
///     two place indexes and each place's most repeated statement.
/// Why:
///     The formatter prints the touched place first,
///     points at each statement's paragraph line and quotes that statement.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ShownPair = {
///   id: string;
///   score: number;
///   touched: number;
///   other: number;
///   touchedStatement: string;
///   otherStatement: string;
///   touchedStatementLine: number;
///   otherStatementLine: number;
/// };
/// ```
pub(crate) struct ShownPair {
    /// Twelve lowercase hexadecimal digits made like a report group identifier.
    pub(crate) id: String,
    /// The shared rule's people-facing score,
    /// or 1 for equal text.
    pub(crate) score: f64,
    /// Index into the current place list of the touched place.
    pub(crate) touched: usize,
    /// Index into the current place list of the other place.
    pub(crate) other: usize,
    /// The statement of the touched place that the other place repeats most clearly.
    pub(crate) touched_statement: String,
    /// The statement of the other place that the touched place repeats most clearly.
    pub(crate) other_statement: String,
    /// Source line of the paragraph holding the touched place's shown statement.
    pub(crate) touched_statement_line: usize,
    /// Source line of the paragraph holding the other place's shown statement.
    pub(crate) other_statement_line: usize,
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
///     Returns the text of a place's best statement against the other place.
/// Why:
///     Equal texts have no statement score,
///     and the formatter can quote one string without matching answer variants again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function shownStatement(hit: StatementHit | undefined, fallback: string): string {
///   return hit ? hit.text : fallback;
/// }
/// ```
fn shown_statement(
    hit: Option<&StatementHit>,
    fallback: &str,
) -> String {
    let Some(found) = hit else {
        // An equal-text pair has no statement score, so the place's own text stands in.
        return fallback.to_string();
    };
    // `.clone()` copies the chosen statement's text into the shown pair.
    return found.text.clone();
}

/// What:
///     Finds the check pairs worth showing and removes dismissed ones.
/// Why:
///     Only pairs with a touched place can reach the list,
///     equal texts show without a score,
///     ruled-out pairs are never shown,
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
    let mut lookup: Option<ScoreLookup<'_>> = match store.as_ref() {
        Some(open) => open.prepare_score_lookup()?,
        None => None,
    };
    // `HashSet::new()` holds the dismissed identifiers in file order's lookup form.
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
    // `Vec::new()` collects the pairs that survive the rule and dismissal rules.
    let mut shown: Vec<ShownPair> = Vec::new();
    for pair in pairs.iter() {
        let first_place = &index.positions[pair.first];
        let second_place = &index.positions[pair.second];
        let answer: PlacePairAnswer = evaluate_place_pair(
            first_place.text.as_str(),
            second_place.text.as_str(),
            lookup.as_mut(),
        )?;
        // `people_score` answers `None` for missing and ruled-out pairs and the score otherwise.
        let people_score: Option<f64> = answer.people_score();
        let Some(score) = people_score else {
            continue;
        };
        // A scored pair is shown only when its rule result reaches the shared cut-off.
        if let PlacePairAnswer::Scored(evaluation) = &answer
            && evaluation.result < PLACE_RULE_SHOW_CUTOFF.result
        {
            continue;
        }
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
        let touched_place = &index.positions[touched_index];
        let other_place = &index.positions[other_index];
        // The evaluation's first and second statements belong to pair.first and pair.second,
        // so they are swapped when the touched place is pair.second.
        let (touched_statement, other_statement): (String, String) = match &answer {
            PlacePairAnswer::Scored(PlacePairEvaluation {
                first_statement,
                second_statement,
                ..
            }) => {
                if pair.first == touched_index {
                    (
                        shown_statement(first_statement.as_ref(), touched_place.text.as_str()),
                        shown_statement(second_statement.as_ref(), other_place.text.as_str()),
                    )
                } else {
                    (
                        shown_statement(second_statement.as_ref(), touched_place.text.as_str()),
                        shown_statement(first_statement.as_ref(), other_place.text.as_str()),
                    )
                }
            }
            _ => (touched_place.text.clone(), other_place.text.clone()),
        };
        let touched_line: usize = statement_line(
            touched_place.text.as_str(),
            touched_place.paragraph_first_lines.as_slice(),
            touched_place.start_line,
            touched_statement.as_str(),
        );
        let other_line: usize = statement_line(
            other_place.text.as_str(),
            other_place.paragraph_first_lines.as_slice(),
            other_place.start_line,
            other_statement.as_str(),
        );
        shown.push(ShownPair {
            id: identifier,
            score,
            touched: touched_index,
            other: other_index,
            touched_statement,
            other_statement,
            touched_statement_line: touched_line,
            other_statement_line: other_line,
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

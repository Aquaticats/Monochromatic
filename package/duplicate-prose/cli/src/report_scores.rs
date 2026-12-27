//! What:
//!     Finds the pairs of current places that say the same thing through the three scoring steps,
//!     and counts what `score` has not compared yet.
//! Why:
//!     Every score is stored by the hashes of its two texts,
//!     so the report needs no search of its own,
//!     and the three-step rule decides which pairs count.
//!     Other sessions edit documents all the time,
//!     so there is nearly always a place without a score:
//!     the report says how many there are and shows the rest.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // reportScores.ts
//! // storedPairs(current: CurrentPlaces, from: number): StoredPairs
//! ```

/// Import the named check showing cut-off.
/// What:
///     `CHECK_SHOW_THRESHOLD` is the averaged `rerank-2.5` score from which `check` shows a pair;
///     its sibling `CHECK_SECOND_MODEL_THRESHOLD` is the first model's threshold.
/// Why:
///     A dismissal for a pair only `check` shows must not be named stale by the report.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CHECK_SHOW_THRESHOLD } from './checkSettings.ts';
/// ```
use crate::check_settings::CHECK_SHOW_THRESHOLD;
/// Import the pair evaluator and its answer variants.
/// What:
///     `evaluate_place_pair` applies steps 3 to 6 to one pair of place texts and returns its best statements;
///     `PlacePairAnswer` tells missing,
///     ruled out,
///     equal and scored pairs apart.
/// Why:
///     The report uses the same three-step rule as the score and check commands.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { evaluatePlacePair, type PlacePairAnswer } from './placeResult.ts';
/// ```
use crate::place_result::{
    PlacePairAnswer,
    StatementHit,
    evaluate_place_pair,
};
/// Import the one-pass score loader.
/// What:
///     `load_stored_place_scores` reads all three score-step tables in one pass into memory;
///     its sibling `StoredPlaceScores` answers directional lookups from those tables.
/// Why:
///     The report evaluates every candidate pair from the same loaded score maps.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { loadStoredPlaceScores } from './placeScores.ts';
/// ```
use crate::place_scores::load_stored_place_scores;
/// Import the group identifier builder.
/// What:
///     `group_identifier` hashes two places' paths and texts into the same identifier the report prints.
/// Why:
///     A pair identifier printed by `check` uses the report's group identifier rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { groupIdentifier } from './reportGroupIdentity.ts';
/// ```
use crate::report_group_identity::group_identifier;
/// Import the shared records.
/// What:
///     `ScoredPair` is two places with their score;
///     its sibling `ReportPlace` is one place.
/// Why:
///     Grouping takes the pairs in this form.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ScoredPair } from './report_model.ts';
/// ```
use crate::report_model::ScoredPair;
/// Import the scan's result.
/// What:
///     `CurrentPlaces` holds the places as they are now and the pairs of files that are never compared.
/// Why:
///     A stored score counts only for texts that still stand in two comparable files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { CurrentPlaces } from './report_places.ts';
/// ```
use crate::report_places::CurrentPlaces;
/// Import the equal-text score.
/// What:
///     `IDENTICAL_TEXT_SCORE` is 1;
///     its sibling is the rule's people-facing score.
/// Why:
///     Equal texts in two files count without asking Voyage.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { IDENTICAL_TEXT_SCORE } from './scoringSettings.ts';
/// ```
use crate::scoring_settings::IDENTICAL_TEXT_SCORE;
/// Import the SQLite store and the path of its file.
/// What:
///     `database_path` finds the main checkout's database,
///     and `VectorStore` opens it for reading only.
/// Why:
///     The report changes nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { databasePath, VectorStore } from './vectorStore.ts';
/// ```
use crate::vector_store::{
    VectorStore,
    database_path,
};
/// Import the ordered set and the maps and sets used by the report.
/// What:
///     `HashMap` finds a value by its key with no order,
///     `HashSet` answers membership,
///     and `BTreeSet` keeps unique keys sorted;
///     their siblings `BTreeMap` and `Vec` hold ordered values or duplicates.
/// Why:
///     Scores name texts by their hash,
///     candidate pairs are evaluated once in deterministic order,
///     and each place's best statements are kept by place index.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: new Set(), new Map() and a sorted array of keys.
/// ```
use std::collections::{
    BTreeSet,
    HashMap,
    HashSet,
};

/// What:
///     The pairs to report,
///     each place's shown statement hits and how much is not compared yet.
/// Why:
///     A reader must know that something is missing,
///     and a part is more use than nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type StoredPairs = {
///   pairs: ScoredPair[];
///   placesNotScored: number;
///   pairsNotScored: number;
///   checkPairIds: Set<string>;
///   statementHits: Map<number, [number, StatementHit][]>;
/// };
/// ```
pub(crate) struct StoredPairs {
    /// Every pair of places in two files whose score reaches the cut-off.
    pub(crate) pairs: Vec<ScoredPair>,
    /// The places whose text has no stored step 3 query answer yet.
    pub(crate) places_not_scored: usize,
    /// The pairs of texts whose answers of any of the three steps are missing.
    pub(crate) pairs_not_scored: usize,
    /// The identifiers of pairs `check` would show,
    /// even below the report cut-off.
    pub(crate) check_pair_ids: HashSet<String>,
    /// For each place index of a shown pair,
    /// one entry per partner holding the statement of this place that the partner repeats most clearly.
    pub(crate) statement_hits: HashMap<usize, Vec<(usize, StatementHit)>>,
}

/// What:
///     Where the current texts stand,
///     and which files are never compared.
/// Why:
///     One question,
///     "in which places may these two texts be compared",
///     is asked for every stored score.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Places = { current: CurrentPlaces; byText: Map<string, number[]>; forbidden: Set<string> };
/// ```
struct Places<'current> {
    /// The places,
    /// borrowed from the caller for as long as this value lives.
    current: &'current CurrentPlaces,
    /// The places that hold each text.
    by_text: HashMap<[u8; 32], Vec<usize>>,
    /// The pairs of files that are never compared,
    /// each in alphabetical order.
    forbidden: HashSet<(&'current str, &'current str)>,
}

/// What:
///     Builds the places and answers which pairs of them may be compared.
/// Why:
///     Equal texts and scored texts follow the same rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Places { static of(current: CurrentPlaces): Places; pairsOf(first: Uint8Array, second: Uint8Array): [number, number][] }
/// ```
impl<'current> Places<'current> {
    /// Sorts the places by their text and the forbidden pairs by name.
    fn of(current: &'current CurrentPlaces) -> Places<'current> {
        let mut by_text: HashMap<[u8; 32], Vec<usize>> = HashMap::new();
        for (index, place) in current.places.iter().enumerate() {
            // `or_default` makes an empty list the first time a text appears.
            by_text.entry(place.text_sha256).or_default().push(index);
        }
        let mut forbidden: HashSet<(&str, &str)> = HashSet::new();
        for pair in current.never_compared_pairs.iter() {
            forbidden.insert(in_order(pair[0].as_str(), pair[1].as_str()));
        }
        return Places {
            current,
            by_text,
            forbidden,
        };
    }

    /// Lists every two places with these texts that stand in different files which may be compared,
    /// each pair once and the earlier place first.
    fn pairs_of(
        &self,
        first_text: &[u8; 32],
        second_text: &[u8; 32],
    ) -> Vec<(usize, usize)> {
        let mut pairs: Vec<(usize, usize)> = Vec::new();
        // A text that nobody has any more gives no pair.
        let (Some(firsts), Some(seconds)) =
            (self.by_text.get(first_text), self.by_text.get(second_text))
        else {
            return pairs;
        };
        for first in firsts.iter() {
            for second in seconds.iter() {
                // With equal texts both lists are the same, so each pair would come twice.
                if first_text == second_text && first >= second {
                    continue;
                }
                let first_path: &str = self.current.places[*first].path.as_str();
                let second_path: &str = self.current.places[*second].path.as_str();
                if first_path == second_path
                    || self.forbidden.contains(&in_order(first_path, second_path))
                {
                    continue;
                }
                pairs.push((*first.min(second), *first.max(second)));
            }
        }
        return pairs;
    }
}

/// What:
///     Puts two paths into alphabetical order.
/// Why:
///     A pair of files must be found whichever of them is named first.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function inOrder(first: string, second: string): [string, string]
/// ```
fn in_order<'text>(
    first: &'text str,
    second: &'text str,
) -> (&'text str, &'text str) {
    if first <= second {
        return (first, second);
    }
    return (second, first);
}

/// What:
///     Puts two text hashes into ascending order.
/// Why:
///     One stored pair has two rows,
///     and candidate pairs must be evaluated once whichever direction was stored first.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function orderedHashes(first: Uint8Array, second: Uint8Array): [Uint8Array, Uint8Array]
/// ```
fn ordered_hashes(
    first: [u8; 32],
    second: [u8; 32],
) -> ([u8; 32], [u8; 32]) {
    if first <= second {
        return (first, second);
    }
    return (second, first);
}

/// What:
///     Adds one statement hit to a place's partner list.
/// Why:
///     A place can stand in several shown pairs and the report needs each partner's chosen statement.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function addStatementHit(hits: Map<number, [number, StatementHit][]>, place: number, partner: number, hit: StatementHit): void {
///   const list = hits.get(place) ?? []; list.push([partner, hit]); hits.set(place, list);
/// }
/// ```
fn add_statement_hit(
    hits: &mut HashMap<usize, Vec<(usize, StatementHit)>>,
    place: usize,
    partner: usize,
    hit: StatementHit,
) {
    // `entry(...).or_default()` makes the place's partner list on first use.
    hits.entry(place).or_default().push((partner, hit));
}

/// What:
///     Reads the stored scores and keeps the pairs of current places from `from` up,
///     together with every two places of equal text.
/// Why:
///     This is all the report knows about its places,
///     it reads each stored score table in one pass,
///     and it costs neither a request nor a search.
///
/// # Errors
///
/// Returns a message naming the database when it cannot be read or a stored pair cannot be evaluated.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function storedPairs(current: CurrentPlaces, from: number): StoredPairs
/// ```
pub(crate) fn stored_pairs(
    current: &CurrentPlaces,
    from: f64,
) -> Result<StoredPairs, String> {
    let places: Places<'_> = Places::of(current);
    // `Vec::new()` collects the pairs whose score reaches the cut-off.
    let mut pairs: Vec<ScoredPair> = Vec::new();
    // `HashMap::new()` keeps each place's best statement against each shown partner.
    let mut statement_hits: HashMap<usize, Vec<(usize, StatementHit)>> = HashMap::new();
    // `HashSet::new()` keeps the pair identifiers that belong to a pair `check` would show.
    let mut check_pair_ids: HashSet<String> = HashSet::new();
    for text in places.by_text.keys() {
        for (first, second) in places.pairs_of(text, text) {
            check_pair_ids.insert(group_identifier(
                current.places.as_slice(),
                &[first, second],
            ));
            pairs.push(ScoredPair {
                first,
                second,
                score: IDENTICAL_TEXT_SCORE,
            });
        }
    }
    let database_file = database_path()?;
    let store: Option<VectorStore> =
        VectorStore::open_existing_read_only(database_file.as_path(), "report")?;
    let mut scores = load_stored_place_scores(store.as_ref())?;
    // `HashSet::new()` records the query hashes that have a stored step 3 answer.
    let mut compared: HashSet<[u8; 32]> = HashSet::new();
    // `BTreeSet::new()` holds unique unordered text pairs that have any stored step 3 row.
    let mut candidate_pairs: BTreeSet<([u8; 32], [u8; 32])> = BTreeSet::new();
    for (query_sha256, document_sha256) in scores.lite_once.keys() {
        compared.insert(*query_sha256);
        if query_sha256 == document_sha256 {
            // Equal texts count as equal and need no evaluated pair.
            continue;
        }
        if places.by_text.contains_key(query_sha256) && places.by_text.contains_key(document_sha256)
        {
            candidate_pairs.insert(ordered_hashes(*query_sha256, *document_sha256));
        }
    }
    // `usize` counts the text pairs whose answers of any of the three steps are missing.
    let mut pairs_not_scored: usize = 0;
    for (first_hash, second_hash) in candidate_pairs {
        let current_pairs: Vec<(usize, usize)> = places.pairs_of(&first_hash, &second_hash);
        if current_pairs.is_empty() {
            continue;
        }
        let Some(first_places) = places.by_text.get(&first_hash) else {
            continue;
        };
        let Some(second_places) = places.by_text.get(&second_hash) else {
            continue;
        };
        let Some(first_text_place) = first_places.first() else {
            continue;
        };
        let Some(second_text_place) = second_places.first() else {
            continue;
        };
        let first_text: &str = current.places[*first_text_place].text.as_str();
        let second_text: &str = current.places[*second_text_place].text.as_str();
        let source: &mut dyn crate::place_result::ScoreSource = &mut scores;
        let answer: PlacePairAnswer = evaluate_place_pair(first_text, second_text, Some(source))?;
        match answer {
            PlacePairAnswer::Missing => {
                pairs_not_scored += 1;
            }
            PlacePairAnswer::RuledOut | PlacePairAnswer::EqualText => {}
            PlacePairAnswer::Scored(evaluation) => {
                if evaluation.score < from {
                    continue;
                }
                for (first, second) in current_pairs {
                    pairs.push(ScoredPair {
                        first,
                        second,
                        score: evaluation.score,
                    });
                    let hit_first_place: usize = if current.places[first].text_sha256 == first_hash
                    {
                        first
                    } else {
                        second
                    };
                    let hit_second_place: usize = if hit_first_place == first {
                        second
                    } else {
                        first
                    };
                    if let Some(hit) = evaluation.first_statement.as_ref() {
                        add_statement_hit(
                            &mut statement_hits,
                            hit_first_place,
                            hit_second_place,
                            hit.clone(),
                        );
                    }
                    if let Some(hit) = evaluation.second_statement.as_ref() {
                        add_statement_hit(
                            &mut statement_hits,
                            hit_second_place,
                            hit_first_place,
                            hit.clone(),
                        );
                    }
                }
            }
        }
    }
    for ((first_hash, second_hash), forward_score) in scores.instructed_once.iter() {
        if first_hash >= second_hash {
            continue;
        }
        let Some(backward_score) = scores.instructed_once.get(&(*second_hash, *first_hash)) else {
            continue;
        };
        let average: f64 = (forward_score + backward_score) / 2.0;
        if average < CHECK_SHOW_THRESHOLD {
            continue;
        }
        for (first, second) in places.pairs_of(first_hash, second_hash) {
            check_pair_ids.insert(group_identifier(
                current.places.as_slice(),
                &[first, second],
            ));
        }
    }
    // `usize` counts places whose text has no stored step 3 query answer.
    let mut places_not_scored: usize = 0;
    for place in current.places.iter() {
        if !compared.contains(&place.text_sha256) {
            places_not_scored += 1;
        }
    }
    // `Ok` wraps the pairs, statement hits and missing counts as the report's stored pair answer.
    return Ok(StoredPairs {
        pairs,
        places_not_scored,
        pairs_not_scored,
        check_pair_ids,
        statement_hits,
    });
}

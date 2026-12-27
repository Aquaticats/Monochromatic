//! What:
//!     Finds the pairs of current places that say the same thing in the stored scores,
//!     and counts what `score` has not compared yet.
//! Why:
//!     Every score is stored by the hashes of its two texts,
//!     so the report needs no search of its own and answers in seconds.
//!     Other sessions edit documents all the time,
//!     so there is nearly always a place without a score:
//!     the report says how many there are and shows the rest.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // reportScores.ts
//! // storedPairs(current: CurrentPlaces, from: number): StoredPairs
//! ```

/// Import the named score settings.
/// What:
///     `SECOND_MODEL_THRESHOLD` is the first model's score from which the second model reads a pair,
///     `IDENTICAL_TEXT_SCORE` is the score of equal texts,
///     and `CHECK_SHOW_THRESHOLD` is the score a pair needs for `check` to show it.
/// Why:
///     A pair over the first number without a score of the second model is still waiting for it,
///     and a dismissal for a pair only `check` shows must not be called stale.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CHECK_SHOW_THRESHOLD } from './check_settings.ts';
/// import { IDENTICAL_TEXT_SCORE, SECOND_MODEL_THRESHOLD } from './scoring_settings.ts';
/// ```
use crate::check_settings::CHECK_SHOW_THRESHOLD;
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
///     A stored score counts only for texts that still stand in two files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { CurrentPlaces } from './report_places.ts';
/// ```
use crate::report_places::CurrentPlaces;
/// Import the names under which the scores are stored.
/// What:
///     `RERANK_LITE_MODEL` and `RERANK_INSTRUCTED_MODEL` name the two models,
///     and `RERANK_INSTRUCTION_ONCE` is the text in front of the stored query.
/// Why:
///     The second model's score decides,
///     and the first model's scores show what was compared.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { RERANK_INSTRUCTED_MODEL, RERANK_INSTRUCTION_ONCE, RERANK_LITE_MODEL } from './rerank_api.ts';
/// ```
use crate::rerank_api::{
    RERANK_INSTRUCTED_MODEL,
    RERANK_INSTRUCTION_ONCE,
    RERANK_LITE_MODEL,
};
/// Import the score settings shared with the score command.
/// What:
///     `IDENTICAL_TEXT_SCORE` is the equal-text score of 1,
///     and `SECOND_MODEL_THRESHOLD` is the first model's threshold for the second model;
///     their siblings are the report and check thresholds.
/// Why:
///     The report counts and labels stored pairs by these named settings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { IDENTICAL_TEXT_SCORE, SECOND_MODEL_THRESHOLD } from './scoring_settings.ts';
/// ```
use crate::scoring_settings::{
    IDENTICAL_TEXT_SCORE,
    SECOND_MODEL_THRESHOLD,
};
/// Import the SQLite store and the path of its file.
/// What:
///     `database_path` finds the main checkout's database,
///     and `VectorStore` opens it for reading only.
/// Why:
///     The report changes nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { databasePath, VectorStore } from './vector_store.ts';
/// ```
use crate::vector_store::{
    VectorStore,
    database_path,
};
/// Import the map from a text to its places and the sets for quick questions.
/// What:
///     `HashMap` finds a value by its key and `HashSet` answers whether it holds a value;
///     their siblings `BTreeMap` and `BTreeSet` keep an order too.
/// Why:
///     Scores name texts by their hash,
///     and the report prints the places where those texts stand.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: new Map<string, number[]>() and new Set<string>().
/// ```
use std::collections::{
    HashMap,
    HashSet,
};

/// What:
///     The pairs to report and how much is not compared yet.
/// Why:
///     A reader must know that something is missing,
///     and a part is more use than nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type StoredPairs = { pairs: ScoredPair[]; placesNotScored: number; pairsNotScored: number };
/// ```
pub(crate) struct StoredPairs {
    /// Every pair of places in two files whose score reaches the cut-off.
    pub(crate) pairs: Vec<ScoredPair>,
    /// The places whose text `score` has not compared with anything.
    pub(crate) places_not_scored: usize,
    /// The pairs of texts that still wait for the second model.
    pub(crate) pairs_not_scored: usize,
    /// The identifiers of pairs `check` would show,
    /// even below the report cut-off.
    pub(crate) check_pair_ids: HashSet<String>,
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
///     Reads the stored scores and keeps the pairs of current places from `from` up,
///     together with every two places of equal text.
/// Why:
///     This is all the report knows about its places,
///     and it costs neither a request nor a search.
///
/// # Errors
///
/// Returns a message naming the database when it cannot be read.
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
    let mut pairs: Vec<ScoredPair> = Vec::new();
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
    let Some(open) = store else {
        // Without a database only equal texts are known, and every place waits for its first score.
        return Ok(StoredPairs {
            pairs,
            places_not_scored: current.places.len(),
            pairs_not_scored: 0,
            check_pair_ids,
        });
    };
    // The set remembers which texts the second model read, for the count of those it did not.
    let mut read_by_second: HashSet<([u8; 32], [u8; 32])> = HashSet::new();
    open.visit_average_scores(
        RERANK_INSTRUCTED_MODEL,
        RERANK_INSTRUCTION_ONCE,
        |first_text, second_text, average| {
            read_by_second.insert((first_text, second_text));
            let current_pairs: Vec<(usize, usize)> = places.pairs_of(&first_text, &second_text);
            if average >= CHECK_SHOW_THRESHOLD {
                for (first, second) in current_pairs.iter() {
                    check_pair_ids.insert(group_identifier(
                        current.places.as_slice(),
                        &[*first, *second],
                    ));
                }
            }
            if average < from {
                return;
            }
            for (first, second) in current_pairs {
                pairs.push(ScoredPair {
                    first,
                    second,
                    score: average,
                });
            }
        },
    )?;
    let mut pairs_not_scored: usize = 0;
    open.visit_average_scores(
        RERANK_LITE_MODEL,
        RERANK_INSTRUCTION_ONCE,
        |first_text, second_text, average| {
            if average >= SECOND_MODEL_THRESHOLD
                && !read_by_second.contains(&(first_text, second_text))
                && !places.pairs_of(&first_text, &second_text).is_empty()
            {
                pairs_not_scored += 1;
            }
        },
    )?;
    let compared: HashSet<[u8; 32]> =
        open.queries_of(RERANK_LITE_MODEL, RERANK_INSTRUCTION_ONCE)?;
    let mut places_not_scored: usize = 0;
    for place in current.places.iter() {
        if !compared.contains(&place.text_sha256) {
            places_not_scored += 1;
        }
    }
    return Ok(StoredPairs {
        pairs,
        places_not_scored,
        pairs_not_scored,
        check_pair_ids,
    });
}

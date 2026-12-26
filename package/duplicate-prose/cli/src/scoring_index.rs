//! What:
//!     Lists the passages once,
//!     finds the texts among them that have no vector,
//!     and builds the passage index the score command searches:
//!     one position per listed passage with its file id,
//!     start line,
//!     text hash and token estimate,
//!     the quantized vectors as bytes,
//!     and the candidate pairs from the nearest neighbour search.
//! Why:
//!     One list for embedding and comparing keeps a run whole while other sessions edit the files,
//!     and vectors held as bytes keep the peak memory low.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // scoringIndex.ts
//! export function listPassages(): ListedPassages
//! export function textsWithoutVector(listed: ListedPassages, databaseFile: string, command: string): MissingText[]
//! export function buildPassageIndex(listed: ListedPassages, command: string): PassageIndex
//! export function computeCandidatePairs(index: PassageIndex, threads: number): CandidatePair[]
//! ```

/// Import the hashing helper and the form a text takes before it is embedded.
/// What:
///     `hash_of_text` computes the 32-byte SHA-256 of a passage text,
///     and `MissingText` is a text that has no vector yet.
/// Why:
///     Each passage position and each stored score key use this same hash,
///     and the texts without a vector go to the embedding requests in that form.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { hashOfText, type MissingText } from './embeddings.ts';
/// ```
use crate::embeddings::{
    MissingText,
    hash_of_text,
};
/// Import the vector collection that quantizes and holds signed bytes.
/// What:
///     `monochromatic_nearest_vectors::Vectors` owns vectors of one width and searches them;
///     its sibling `Neighbour` is one answer entry with index and similarity.
/// Why:
///     The score command rebuilds the vector block from SQLite and runs the shared neighbour search.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Vectors } from '@monochromatic-dev/nearest-vectors-core';
/// ```
use monochromatic_nearest_vectors::Vectors;
/// Import the maps that key positions by path and by text hash.
/// What:
///     `HashMap` keeps unique keys with no order;
///     its siblings `BTreeMap` keeps sorted order and `Vec` keeps duplicates.
/// Why:
///     Path and hash lookups need constant-time lookup with no ordering requirement.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: new Map<string, number>().
/// ```
use std::collections::{
    HashMap,
    HashSet,
};
/// Import the path types for the database file.
/// What:
///     `Path` borrows a file-system path and `PathBuf` owns one;
///     their siblings are `&str` and `String`.
/// Why:
///     The search for texts without a vector borrows the path its caller built,
///     and the index builds its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: string paths.
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// Import the listing scan and its environment.
/// What:
///     `scan_passages` visits every listed passage and returns the root and checked never-compared pairs;
///     `Passage` carries the text and line numbers.
/// Why:
///     The score command must scan the same passages as `passages` and `embed`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { scanPassages, type Passage } from './listing.ts';
/// ```
use crate::listing::scan_passages;
/// Import the named neighbour count and the passage extractor.
/// What:
///     `NEAREST_NEIGHBOURS_PER_PASSAGE` is the plan's five,
///     and `Passage` with `passages_of_markdown` re-extracts a file's text on demand.
/// Why:
///     The search and the on-demand text read must use the same passage rules as the listing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { passagesOfMarkdown, type Passage } from './passages.ts';
/// ```
use crate::passages::Passage;
/// Import the settings selection of constants.
/// What:
///     `NEAREST_NEIGHBOURS_PER_PASSAGE` is the number of neighbours each passage takes.
/// Why:
///     The candidate pairs come from this named plan setting.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { NEAREST_NEIGHBOURS_PER_PASSAGE } from './scoring_settings.ts';
/// ```
use crate::scoring_settings::NEAREST_NEIGHBOURS_PER_PASSAGE;
/// Import the SQLite store and its path helper.
/// What:
///     `database_path` finds `.duplicate-prose.local.dir/index.sqlite`,
///     and `VectorStore` streams stored vectors and opens score lookups.
/// Why:
///     The index needs every stored `voyage-4-large` vector by text hash.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { databasePath, VectorStore } from './vector_store.ts';
/// ```
use crate::vector_store::{
    VectorStore,
    database_path,
};
/// Import the embedding model name and vector width.
/// What:
///     `VOYAGE_MODEL` names the model whose vectors are read,
///     and `VOYAGE_VECTOR_WIDTH` is the width every vector must have.
/// Why:
///     A wrong width or missing hash must stop the score command with a clear message.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { VOYAGE_MODEL, VOYAGE_VECTOR_WIDTH } from './voyage_api.ts';
/// ```
use crate::voyage_api::{
    VOYAGE_MODEL,
    VOYAGE_VECTOR_WIDTH,
};

/// What:
///     One listed passage with its text and the facts the search and the scoring need.
/// Why:
///     A run asks about the texts it listed at its start.
///     Other sessions edit files while it runs,
///     so reading a text again later could find another one or none.
///     All texts of the repository together are a fraction of the vectors' size.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PassagePosition = { pathId: number; startLine: number; text: string; textSha256: Uint8Array; estimatedTokens: number };
/// ```
pub(crate) struct PassagePosition {
    /// Index into `PassageIndex.paths` of the passage's file.
    pub path_id: usize,
    /// Inclusive 1-based first source line of the passage.
    pub start_line: usize,
    /// The passage as it was listed,
    /// which is what Voyage is asked about.
    pub text: String,
    /// The 32-byte SHA-256 of the passage text,
    /// which keys its vector and every rerank score.
    pub text_sha256: [u8; 32],
    /// The estimate of the passage's Voyage tokens used to size rerank requests.
    pub estimated_tokens: usize,
}

/// What:
///     Every listed passage with its vector block and the facts needed to compare it.
/// Why:
///     One structure gives the neighbour search its vectors and gives request workers the passage facts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PassageIndex = { neverComparedPairs: [string,string][]; paths: string[]; positions: PassagePosition[]; vectors: Vectors; vectorToPassage: number[] };
/// ```
pub(crate) struct PassageIndex {
    /// The checked never-compared file pairs from the settings file.
    pub never_compared_pairs: Vec<[String; 2]>,
    /// Repository-relative Markdown paths indexed by path id.
    pub paths: Vec<String>,
    /// One entry per listed passage in listing order.
    pub positions: Vec<PassagePosition>,
    /// All passage vectors held as signed bytes,
    /// one row per passage.
    pub vectors: Vectors,
    /// The passage index for each vector row.
    pub vector_to_passage: Vec<usize>,
}

/// What:
///     One unordered candidate pair of passages worth comparing.
/// Why:
///     Both directions are deduplicated into one pair whose passage indexes are ordered,
///     so each pair is counted and scored once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CandidatePair = { first: number; second: number };
/// ```
#[derive(Clone, Copy, Eq, Ord, PartialEq, PartialOrd)]
pub(crate) struct CandidatePair {
    /// The lower passage index of the pair.
    pub first: usize,
    /// The higher passage index of the pair.
    pub second: usize,
}

/// What:
///     Every passage of the repository as one scan found it,
///     without vectors.
/// Why:
///     Embedding and comparing must look at the same list.
///     Each scan can find other texts,
///     because other sessions edit the files at any time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ListedPassages = { neverComparedPairs: [string,string][]; paths: string[]; positions: PassagePosition[] };
/// ```
pub(crate) struct ListedPassages {
    /// The checked never-compared file pairs from the settings file.
    pub never_compared_pairs: Vec<[String; 2]>,
    /// Repository-relative Markdown paths indexed by path id.
    pub paths: Vec<String>,
    /// One entry per listed passage in listing order.
    pub positions: Vec<PassagePosition>,
}

/// What:
///     Scans the repository once and keeps every passage with its text.
/// Why:
///     This is the only look a `score` run takes at the files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function listPassages(): ListedPassages
/// ```
pub(crate) fn list_passages() -> Result<ListedPassages, String> {
    // `Vec::new()` collects path ids as they first appear in the scan.
    let mut paths: Vec<String> = Vec::new();
    // `HashMap::new()` maps an owned path to its id in `paths`.
    let mut path_ids: HashMap<String, usize> = HashMap::new();
    // `Vec::new()` collects one position per listed passage.
    let mut positions: Vec<PassagePosition> = Vec::new();
    // The scan returns the root and checked never-compared pairs.
    let environment = scan_passages(|path: &str, passage: &Passage| -> Result<(), String> {
        // `entry(path.to_string())` looks up the path and inserts its id when absent.
        let path_id: usize = match path_ids.get(path) {
            Some(existing) => *existing,
            None => {
                let new_id: usize = paths.len();
                paths.push(path.to_string());
                path_ids.insert(path.to_string(), new_id);
                new_id
            }
        };
        let text_hash: [u8; 32] = hash_of_text(passage.text.as_str());
        positions.push(PassagePosition {
            path_id,
            start_line: passage.start_line,
            // `.clone()` makes a copy of the text for the index, because the scan keeps the passage only for this call.
            text: passage.text.clone(),
            text_sha256: text_hash,
            estimated_tokens: crate::voyage_api::estimated_tokens_for_text(passage.text.as_str()),
        });
        return Ok(());
    })?;
    return Ok(ListedPassages {
        never_compared_pairs: environment.never_compared_pairs,
        paths,
        positions,
    });
}

/// What:
///     Collects each listed text that has no stored vector,
///     once however many files hold it.
/// Why:
///     These are the texts to embed before the search.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function textsWithoutVector(listed: ListedPassages, databaseFile: string, command: string): MissingText[]
/// ```
pub(crate) fn texts_without_vector(
    listed: &ListedPassages,
    database_file: &Path,
    command: &'static str,
) -> Result<Vec<MissingText>, String> {
    // The set starts with the stored texts and then takes each missing one, so a second copy is passed over.
    let mut known: HashSet<[u8; 32]> =
        match VectorStore::open_existing_read_only(database_file, command)? {
            Some(store) => store.stored_hashes(VOYAGE_MODEL)?,
            None => HashSet::new(),
        };
    let mut missing: Vec<MissingText> = Vec::new();
    for position in listed.positions.iter() {
        // `insert` answers false for a text the set already holds.
        if known.insert(position.text_sha256) {
            missing.push(MissingText {
                hash: position.text_sha256,
                // `.clone()` copies the text, because the list keeps its own for the scoring requests.
                text: position.text.clone(),
                estimated_tokens: position.estimated_tokens,
            });
        }
    }
    return Ok(missing);
}

/// What:
///     Takes the passages whose text has no vector out of the list.
/// Why:
///     An estimate stores nothing,
///     so it can only count pairs of texts that have a vector already.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function leaveOut(listed: ListedPassages, missing: MissingText[]): ListedPassages
/// ```
pub(crate) fn leave_out(
    listed: ListedPassages,
    missing: &[MissingText],
) -> ListedPassages {
    // `collect` turns the hashes into a set, which answers at once whether a text is missing.
    let missing_hashes: HashSet<[u8; 32]> = missing.iter().map(|text| return text.hash).collect();
    let mut positions: Vec<PassagePosition> = Vec::with_capacity(listed.positions.len());
    for position in listed.positions {
        if !missing_hashes.contains(&position.text_sha256) {
            positions.push(position);
        }
    }
    return ListedPassages {
        never_compared_pairs: listed.never_compared_pairs,
        paths: listed.paths,
        positions,
    };
}

/// What:
///     Loads the stored vectors of the listed passages as bytes and checks none is missing.
/// Why:
///     A passage without a vector cannot be compared.
///     The command stores the missing ones first,
///     so a gap here means that somebody replaced the database during the run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function buildPassageIndex(listed: ListedPassages, command: string): PassageIndex
/// ```
pub(crate) fn build_passage_index(
    listed: ListedPassages,
    command: &'static str,
) -> Result<PassageIndex, String> {
    // This takes the list apart into its three fields, each under its own name.
    let ListedPassages {
        never_compared_pairs,
        paths,
        positions,
    } = listed;
    // `HashMap::new()` counts how many passages share each text hash.
    let mut hash_counts: HashMap<[u8; 32], usize> = HashMap::new();
    for position in positions.iter() {
        *hash_counts.entry(position.text_sha256).or_insert(0) += 1;
    }
    if positions.is_empty() {
        // `Vectors::new` makes an empty collection of the model width so the search answers no queries.
        let vectors: Vectors = Vectors::with_capacity(VOYAGE_VECTOR_WIDTH, 0)
            .map_err(|error| return format!("cannot build the vector collection: {error}; report this defect, then run duplicate-prose {command} again"))?;
        return Ok(PassageIndex {
            never_compared_pairs,
            paths,
            positions,
            vectors,
            vector_to_passage: Vec::new(),
        });
    }
    let database_file: PathBuf = database_path()?;
    // `open_existing_read_only` opens the version 1 or 2 file without changing it.
    let store: Option<VectorStore> =
        VectorStore::open_existing_read_only(database_file.as_path(), command)?;
    let Some(existing_store) = store else {
        return Err(format!(
            "{}: no passage has a stored {VOYAGE_MODEL} vector; run duplicate-prose {command} again, which stores them",
            database_file.display()
        ));
    };
    // `HashSet::new()` holds the hashes that appear more than once so their bytes can be reloaded.
    let mut duplicate_hashes: HashSet<[u8; 32]> = HashSet::new();
    for (hash, count) in hash_counts.iter() {
        if *count > 1 {
            duplicate_hashes.insert(*hash);
        }
    }
    // `with_capacity` reserves one vector row per passage at the model width.
    let mut vectors: Vectors = Vectors::with_capacity(VOYAGE_VECTOR_WIDTH, positions.len())
        .map_err(|error| return format!("cannot build the vector collection: {error}; report this defect, then run duplicate-prose {command} again"))?;
    // `HashMap::new()` maps each needed hash to the first vector row holding its bytes.
    let mut first_vector_index: HashMap<[u8; 32], usize> = HashMap::new();
    // `HashMap::new()` keeps one copy of a duplicated text's bytes to add its extra rows later.
    let mut duplicate_bytes: HashMap<[u8; 32], Vec<i8>> = HashMap::new();
    existing_store.visit_stored_vectors(VOYAGE_MODEL, |hash: [u8; 32], vector_bytes: &[u8]| -> Result<(), String> {
        if !hash_counts.contains_key(&hash) || first_vector_index.contains_key(&hash) {
            return Ok(());
        }
        // `map` converts SQLite's unsigned blob bytes back into the signed bytes `add_bytes` expects.
        let signed: Vec<i8> = vector_bytes.iter().map(|value| return *value as i8).collect();
        let vector_index: usize = vectors.add_bytes(signed.as_slice()).map_err(|error| {
            return format!(
                "{}: a stored vector is unusable: {error}; move the database aside, then run duplicate-prose {command} again, which stores the vectors again",
                database_file.display()
            );
        })?;
        first_vector_index.insert(hash, vector_index);
        if duplicate_hashes.contains(&hash) {
            duplicate_bytes.insert(hash, signed);
        }
        return Ok(());
    })?;
    // `Vec::new()` fills one vector row assignment per passage in listing order.
    let mut passage_vector_rows: Vec<usize> = Vec::with_capacity(positions.len());
    // `HashSet::new()` remembers which hashes already took their first vector row.
    let mut seen_first: HashSet<[u8; 32]> = HashSet::new();
    for (passage_index, position) in positions.iter().enumerate() {
        if seen_first.insert(position.text_sha256) {
            let Some(row) = first_vector_index.get(&position.text_sha256) else {
                return Err(format!(
                    "{}: passage at line {} has no stored {VOYAGE_MODEL} vector; run duplicate-prose {command} again, which stores it",
                    paths[position.path_id], position.start_line
                ));
            };
            passage_vector_rows.push(*row);
            continue;
        }
        let Some(bytes) = duplicate_bytes.get(&position.text_sha256) else {
            return Err(format!(
                "{}: passage at line {} has no stored {VOYAGE_MODEL} vector; run duplicate-prose {command} again, which stores it",
                paths[position.path_id], position.start_line
            ));
        };
        let row: usize = vectors.add_bytes(bytes.as_slice()).map_err(|error| {
            return format!(
                "{}: a stored vector is unusable: {error}; move the database aside, then run duplicate-prose {command} again, which stores the vectors again",
                database_file.display()
            );
        })?;
        passage_vector_rows.push(row);
        let _ = passage_index;
    }
    // `drop` frees the hash lookup structures now that every passage has a row.
    drop(first_vector_index);
    drop(duplicate_bytes);
    drop(hash_counts);
    drop(seen_first);
    // `vec![usize::MAX; vectors.len()]` makes one slot per vector row for its passage.
    let mut vector_to_passage: Vec<usize> = vec![usize::MAX; vectors.len()];
    for (passage_index, row) in passage_vector_rows.into_iter().enumerate() {
        vector_to_passage[row] = passage_index;
    }
    return Ok(PassageIndex {
        never_compared_pairs,
        paths,
        positions,
        vectors,
        vector_to_passage,
    });
}

/// What:
///     Runs the nearest neighbour search and returns each unordered candidate pair once.
/// Why:
///     Same-file passages and configured never-compared pairs are left out by the search rule,
///     while equal-text passages in different files remain candidates to get their score of 1.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function computeCandidatePairs(index: PassageIndex, threads: number): CandidatePair[]
/// ```
pub(crate) fn compute_candidate_pairs(
    index: &PassageIndex,
    threads: usize,
) -> Result<Vec<CandidatePair>, String> {
    // `HashMap::new()` maps each path name to its id so settings pairs can be resolved.
    let mut path_ids: HashMap<&str, usize> = HashMap::new();
    for (path_id, path) in index.paths.iter().enumerate() {
        path_ids.insert(path.as_str(), path_id);
    }
    // `HashSet::new()` holds the unordered path-id pairs that must never be compared.
    let mut forbidden: HashSet<(usize, usize)> = HashSet::new();
    for pair in index.never_compared_pairs.iter() {
        let Some(first_id) = path_ids.get(pair[0].as_str()) else {
            continue;
        };
        let Some(second_id) = path_ids.get(pair[1].as_str()) else {
            continue;
        };
        let ordered: (usize, usize) = if first_id < second_id {
            (*first_id, *second_id)
        } else {
            (*second_id, *first_id)
        };
        forbidden.insert(ordered);
    }
    let positions = &index.positions;
    let vector_to_passage = &index.vector_to_passage;
    // The rule closure borrows the path facts and forbidden set and runs on the search's worker threads.
    let rule = |query_vector: usize, candidate_vector: usize| -> bool {
        let query_passage: usize = vector_to_passage[query_vector];
        let candidate_passage: usize = vector_to_passage[candidate_vector];
        let query_path: usize = positions[query_passage].path_id;
        let candidate_path: usize = positions[candidate_passage].path_id;
        if query_path == candidate_path {
            return false;
        }
        let ordered: (usize, usize) = if query_path < candidate_path {
            (query_path, candidate_path)
        } else {
            (candidate_path, query_path)
        };
        return !forbidden.contains(&ordered);
    };
    let answers = index
        .vectors
        .nearest_all(NEAREST_NEIGHBOURS_PER_PASSAGE, rule, threads)
        .map_err(|error| {
            return format!(
                "nearest neighbour search failed: {error}; check the --threads value and the stored vectors, then run duplicate-prose score again"
            );
        })?;
    // `Vec::new()` collects every directed answer pair before sorting removes duplicates.
    let mut pairs: Vec<CandidatePair> = Vec::new();
    for (query_vector, neighbours) in answers.iter().enumerate() {
        let query_passage: usize = vector_to_passage[query_vector];
        for neighbour in neighbours {
            let candidate_passage: usize = vector_to_passage[neighbour.index];
            let (first, second): (usize, usize) = if query_passage < candidate_passage {
                (query_passage, candidate_passage)
            } else {
                (candidate_passage, query_passage)
            };
            pairs.push(CandidatePair {
                first,
                second,
            });
        }
    }
    pairs.sort_unstable();
    pairs.dedup();
    return Ok(pairs);
}

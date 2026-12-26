//! What:
//!     Builds the passage index the score command searches:
//!     one position per listed passage with its file id,
//!     start line,
//!     text hash and token estimate,
//!     the quantized vectors as bytes,
//!     and the candidate pairs from the nearest neighbour search.
//! Why:
//!     Holding only vectors and small passage facts keeps peak memory near the vectors' own size,
//!     while texts are read only for the pairs a request asks.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // scoringIndex.ts
//! export function buildPassageIndex(command: string): PassageIndex
//! export function computeCandidatePairs(index: PassageIndex, threads: number): CandidatePair[]
//! export function loadPassageTexts(root, index, passageIndices): string[]
//! ```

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
/// Import the hashing helper.
/// What:
///     `hash_of_text` computes the 32-byte SHA-256 of a passage text;
///     its sibling `hash_and_estimate` is test-only.
/// Why:
///     Each passage position and each stored score key use this same hash.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { hashOfText } from './embeddings.ts';
/// ```
use crate::embeddings::hash_of_text;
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
/// Import the file reader for passage texts fetched on demand.
/// What:
///     `std::fs::read_to_string` reads one UTF-8 file at a time;
///     its sibling `read` returns bytes.
/// Why:
///     A request needs only the texts of its query and documents,
/// which are read when that request starts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readFileSync } from 'node:fs';
/// ```
use std::fs;
/// Import the path types for the repository root and joined file paths.
/// What:
///     `Path` borrows a file-system path and `PathBuf` owns one;
///     their siblings are `&str` and `String`.
/// Why:
///     The index keeps the root path and joins each stored relative path under it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: string paths.
/// ```
use std::path::{
    Path,
    PathBuf,
};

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
use crate::passages::{
    Passage,
    passages_of_markdown,
};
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
///     One listed passage's small facts without its text.
/// Why:
///     The search and scoring need the file id,
///     line number,
///     text hash and token estimate,
///     but not the whole text in memory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PassagePosition = { pathId: number; startLine: number; textSha256: Uint8Array; estimatedTokens: number };
/// ```
pub(crate) struct PassagePosition {
    /// Index into `PassageIndex.paths` of the passage's file.
    pub path_id: usize,
    /// Inclusive 1-based first source line of the passage.
    pub start_line: usize,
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
/// type PassageIndex = { repositoryRoot: string; neverComparedPairs: [string,string][]; paths: string[]; positions: PassagePosition[]; vectors: Vectors; vectorToPassage: number[] };
/// ```
pub(crate) struct PassageIndex {
    /// The checkout root used to read passage texts on demand.
    pub repository_root: PathBuf,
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
///     Scans listed passages,
///     loads their stored vectors as bytes and checks none is missing.
/// Why:
///     A passage without a vector cannot be compared,
///     and the command must stop with advice to run `duplicate-prose embed` before paying for any score.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function buildPassageIndex(command: string): PassageIndex
/// ```
pub(crate) fn build_passage_index(command: &'static str) -> Result<PassageIndex, String> {
    // `Vec::new()` collects path ids as they first appear in the scan.
    let mut paths: Vec<String> = Vec::new();
    // `HashMap::new()` maps an owned path to its id in `paths`.
    let mut path_ids: HashMap<String, usize> = HashMap::new();
    // `Vec::new()` collects one position per listed passage.
    let mut positions: Vec<PassagePosition> = Vec::new();
    // `HashMap::new()` counts how many passages share each text hash.
    let mut hash_counts: HashMap<[u8; 32], usize> = HashMap::new();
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
        *hash_counts.entry(text_hash).or_insert(0) += 1;
        positions.push(PassagePosition {
            path_id,
            start_line: passage.start_line,
            text_sha256: text_hash,
            estimated_tokens: crate::voyage_api::estimated_tokens_for_text(passage.text.as_str()),
        });
        return Ok(());
    })?;
    // `drop` releases the path-id map once positions hold numeric ids.
    drop(path_ids);
    if positions.is_empty() {
        // `Vectors::new` makes an empty collection of the model width so the search answers no queries.
        let vectors: Vectors = Vectors::with_capacity(VOYAGE_VECTOR_WIDTH, 0)
            .map_err(|error| return format!("cannot build the vector collection: {error}; report this defect, then run duplicate-prose {command} again"))?;
        return Ok(PassageIndex {
            repository_root: environment.repository_root,
            never_compared_pairs: environment.never_compared_pairs,
            paths,
            positions,
            vectors,
            vector_to_passage: Vec::new(),
        });
    }
    let database_file: PathBuf = database_path()?;
    // `open_existing_read_only` opens the version 1 or 2 file without changing it.
    let store: Option<VectorStore> = VectorStore::open_existing_read_only(database_file.as_path(), command)?;
    let Some(store) = store else {
        return Err(format!(
            "{}: no passage has a stored {VOYAGE_MODEL} vector; run duplicate-prose embed to store the vectors, then run duplicate-prose score again",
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
    store.visit_stored_vectors(VOYAGE_MODEL, |hash: [u8; 32], vector_bytes: &[u8]| -> Result<(), String> {
        if !hash_counts.contains_key(&hash) || first_vector_index.contains_key(&hash) {
            return Ok(());
        }
        // `map` converts SQLite's unsigned blob bytes back into the signed bytes `add_bytes` expects.
        let signed: Vec<i8> = vector_bytes.iter().map(|value| return *value as i8).collect();
        let vector_index: usize = vectors.add_bytes(signed.as_slice()).map_err(|error| {
            return format!(
                "{}: a stored vector is unusable: {error}; run duplicate-prose embed to store the vectors again, then run duplicate-prose score again",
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
                    "{}: passage at line {} has no stored {VOYAGE_MODEL} vector; run duplicate-prose embed to store it, then run duplicate-prose score again",
                    paths[position.path_id], position.start_line
                ));
            };
            passage_vector_rows.push(*row);
            continue;
        }
        let Some(bytes) = duplicate_bytes.get(&position.text_sha256) else {
            return Err(format!(
                "{}: passage at line {} has no stored {VOYAGE_MODEL} vector; run duplicate-prose embed to store it, then run duplicate-prose score again",
                paths[position.path_id], position.start_line
            ));
        };
        let row: usize = vectors.add_bytes(bytes.as_slice()).map_err(|error| {
            return format!(
                "{}: a stored vector is unusable: {error}; run duplicate-prose embed to store the vectors again, then run duplicate-prose score again",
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
        repository_root: environment.repository_root,
        never_compared_pairs: environment.never_compared_pairs,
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

/// What:
///     Reads the current texts of the requested passages from their files.
/// Why:
///     A worker holds texts only for the request it is sending,
///     keeping peak memory near the vectors' own size,
///     and checks each text still hashes to the indexed value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function loadPassageTexts(root: string, index: PassageIndex, passageIndices: number[]): string[]
/// ```
pub(crate) fn load_passage_texts(
    root: &Path,
    index: &PassageIndex,
    passage_indices: &[usize],
) -> Result<Vec<String>, String> {
    // `HashMap::new()` groups the requested passage indexes by their path id so each file is read once.
    let mut by_path: HashMap<usize, Vec<usize>> = HashMap::new();
    for (position, passage_index) in passage_indices.iter().enumerate() {
        let _ = position;
        let path_id: usize = index.positions[*passage_index].path_id;
        by_path.entry(path_id).or_default().push(*passage_index);
    }
    // `Vec::new()` builds the result in the caller's requested order.
    let mut texts: Vec<String> = vec![String::new(); passage_indices.len()];
    // `HashMap::new()` maps each requested passage index to its slot in `texts`.
    let mut slots: HashMap<usize, usize> = HashMap::new();
    for (slot, passage_index) in passage_indices.iter().enumerate() {
        slots.insert(*passage_index, slot);
    }
    for (path_id, requested) in by_path {
        let path: &str = index.paths[path_id].as_str();
        let full_path: PathBuf = root.join(path);
        let source: String = fs::read_to_string(&full_path).map_err(|error| {
            return format!(
                "{path}: cannot read tracked Markdown file: {error}; check that the file is readable UTF-8 text, then run duplicate-prose score again"
            );
        })?;
        let passages: Vec<Passage> = passages_of_markdown(source.as_str());
        for passage_index in requested {
            let wanted = &index.positions[passage_index];
            let found: Option<&Passage> = passages.iter().find(|passage| {
                return passage.start_line == wanted.start_line
                    && hash_of_text(passage.text.as_str()) == wanted.text_sha256;
            });
            let Some(passage) = found else {
                return Err(format!(
                    "{path}: passage at line {} changed since the passages were listed; run duplicate-prose embed to store its vector, then run duplicate-prose score again",
                    wanted.start_line
                ));
            };
            let slot: usize = slots[&passage_index];
            texts[slot] = passage.text.clone();
        }
    }
    return Ok(texts);
}

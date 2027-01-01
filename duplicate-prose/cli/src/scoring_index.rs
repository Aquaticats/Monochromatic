//! What:
//!     Lists the places once,
//!     finds the texts among them that have no vector,
//!     and builds the place index the score command searches:
//!     one position per listed place with its file id,
//!     first paragraph line,
//!     heading titles,
//!     paragraph lines,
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
//! export function listPlaces(): ListedPlaces
//! export function textsWithoutVector(listed: ListedPlaces, databaseFile: string, command: string): MissingText[]
//! export function buildPlaceIndex(listed: ListedPlaces, command: string): PlaceIndex
//! export function computeCandidatePairs(index: PlaceIndex, threads: number): CandidatePair[]
//! ```

/// Import the hashing helper and the form a text takes before it is embedded.
/// What:
///     `hash_of_text` computes the 32-byte SHA-256 of a place text,
///     and `MissingText` is a text that has no vector yet.
/// Why:
///     Each place position and each stored score key use this same hash,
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

/// Import the listing scan.
/// What:
///     `scan_places` visits every listed place and returns the root and checked never-compared pairs.
/// Why:
///     The score command must scan the same places as `places` and `embed`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { scanPlaces } from './listing.ts';
/// ```
use crate::listing::scan_places;
/// Import the place record.
/// What:
///     `Place` carries the heading titles,
///     paragraph lines,
///     text and word count of one place.
/// Why:
///     The index keeps the facts the later comparison and report need.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Place } from './places.ts';
/// ```
use crate::places::Place;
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
///     One listed place with its text and the facts the search and the scoring need.
/// Why:
///     A run asks about the texts it listed at its start.
///     Other sessions edit files while it runs,
///     so reading a text again later could find another one or none.
///     All texts of the repository together are a fraction of the vectors' size.
///     Later report steps need the heading titles and the line of each paragraph.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PlacePosition = { pathId: number; startLine: number; titles: string; paragraphFirstLines: number[]; text: string; textSha256: Uint8Array; estimatedTokens: number };
/// ```
pub(crate) struct PlacePosition {
    /// Index into `PlaceIndex.paths` of the place's file.
    pub path_id: usize,
    /// Inclusive 1-based first source line of the place's first paragraph,
    /// where the place is shown.
    pub start_line: usize,
    /// Heading titles from the outermost heading down to this place's heading.
    pub titles: String,
    /// Inclusive 1-based first source line of each paragraph in the place.
    pub paragraph_first_lines: Vec<usize>,
    /// The place as it was listed,
    /// which is what Voyage is asked about.
    pub text: String,
    /// The 32-byte SHA-256 of the place text,
    /// which keys its vector and every rerank score.
    pub text_sha256: [u8; 32],
    /// The estimate of the place's Voyage tokens used to size rerank requests.
    pub estimated_tokens: usize,
}

/// What:
///     Every listed place with its vector block and the facts needed to compare it.
/// Why:
///     One structure gives the neighbour search its vectors and gives request workers the place facts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PlaceIndex = { neverComparedPairs: [string,string][]; paths: string[]; positions: PlacePosition[]; vectors: Vectors; vectorToPlace: number[] };
/// ```
pub(crate) struct PlaceIndex {
    /// The checked never-compared file pairs from the settings file.
    pub never_compared_pairs: Vec<[String; 2]>,
    /// Repository-relative Markdown paths indexed by path id.
    pub paths: Vec<String>,
    /// One entry per listed place in listing order.
    pub positions: Vec<PlacePosition>,
    /// All place vectors held as signed bytes,
    /// one row per place.
    pub vectors: Vectors,
    /// The place index for each vector row.
    pub vector_to_place: Vec<usize>,
}

/// What:
///     One unordered candidate pair of places worth comparing.
/// Why:
///     Both directions are deduplicated into one pair whose place indexes are ordered,
///     so each pair is counted and scored once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CandidatePair = { first: number; second: number };
/// ```
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(crate) struct CandidatePair {
    /// The lower place index of the pair.
    pub first: usize,
    /// The higher place index of the pair.
    pub second: usize,
}

/// What:
///     Every place of the repository as one scan found it,
///     without vectors.
/// Why:
///     Embedding and comparing must look at the same list.
///     Each scan can find other texts,
///     because other sessions edit the files at any time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ListedPlaces = { neverComparedPairs: [string,string][]; paths: string[]; positions: PlacePosition[] };
/// ```
pub(crate) struct ListedPlaces {
    /// The checked never-compared file pairs from the settings file.
    pub never_compared_pairs: Vec<[String; 2]>,
    /// Repository-relative Markdown paths indexed by path id.
    pub paths: Vec<String>,
    /// One entry per listed place in listing order.
    pub positions: Vec<PlacePosition>,
}

/// What:
///     Scans the repository once and keeps every place with its text.
/// Why:
///     This is the only look a `score` run takes at the files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function listPlaces(): ListedPlaces
/// ```
pub(crate) fn list_places() -> Result<ListedPlaces, String> {
    // `Vec::new()` collects path ids as they first appear in the scan.
    let mut paths: Vec<String> = Vec::new();
    // `HashMap::new()` maps an owned path to its id in `paths`.
    let mut path_ids: HashMap<String, usize> = HashMap::new();
    // `Vec::new()` collects one position per listed place.
    let mut positions: Vec<PlacePosition> = Vec::new();
    // The scan returns the root and checked never-compared pairs.
    let environment = scan_places(|path: &str, place: &Place| -> Result<(), String> {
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
        let text_hash: [u8; 32] = hash_of_text(place.text.as_str());
        // A finished place always holds at least one paragraph, so its first line is the line shown.
        let start_line: usize = place
            .paragraph_first_lines
            .first()
            .copied()
            .unwrap_or(place.heading_line);
        positions.push(PlacePosition {
            path_id,
            start_line,
            // `.clone()` copies the headings, because the scan keeps the place only for this call.
            titles: place.titles.clone(),
            // `.clone()` copies the paragraph line numbers into the index.
            paragraph_first_lines: place.paragraph_first_lines.clone(),
            // `.clone()` makes a copy of the text for the index, because the scan keeps the place only for this call.
            text: place.text.clone(),
            text_sha256: text_hash,
            estimated_tokens: crate::voyage_api::estimated_tokens_for_text(place.text.as_str()),
        });
        return Ok(());
    })?;
    return Ok(ListedPlaces {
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
/// function textsWithoutVector(listed: ListedPlaces, databaseFile: string, command: string): MissingText[]
/// ```
pub(crate) fn texts_without_vector(
    listed: &ListedPlaces,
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
///     Takes the places whose text has no vector out of the list.
/// Why:
///     An estimate stores nothing,
///     so it can only count pairs of texts that have a vector already.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function leaveOut(listed: ListedPlaces, missing: MissingText[]): ListedPlaces
/// ```
pub(crate) fn leave_out(
    listed: ListedPlaces,
    missing: &[MissingText],
) -> ListedPlaces {
    return leave_out_tracking(listed, missing).0;
}

/// What:
///     Takes the places whose text has no vector out of the list
///     and records where each kept place came from.
/// Why:
///     An estimate must map the touched place indexes of the full list onto the shorter list the search can compare.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function leaveOutTracking(listed: ListedPlaces, missing: MissingText[]): [ListedPlaces, number[]]
/// ```
pub(crate) fn leave_out_tracking(
    listed: ListedPlaces,
    missing: &[MissingText],
) -> (ListedPlaces, Vec<usize>) {
    // `collect` turns the hashes into a set, which answers at once whether a text is missing.
    let missing_hashes: HashSet<[u8; 32]> = missing.iter().map(|text| return text.hash).collect();
    // `Vec::with_capacity` reserves one slot per kept place in source order.
    let mut positions: Vec<PlacePosition> = Vec::with_capacity(listed.positions.len());
    // `vec![usize::MAX; ...]` marks every dropped place with the same sentinel index.
    let mut old_to_new: Vec<usize> = vec![usize::MAX; listed.positions.len()];
    for (old_index, position) in listed.positions.into_iter().enumerate() {
        if !missing_hashes.contains(&position.text_sha256) {
            // `positions.len()` is the index this kept place will take in the shorter list.
            let new_index: usize = positions.len();
            old_to_new[old_index] = new_index;
            positions.push(position);
        }
    }
    return (
        ListedPlaces {
            never_compared_pairs: listed.never_compared_pairs,
            paths: listed.paths,
            positions,
        },
        old_to_new,
    );
}

/// What:
///     Loads the stored vectors of the listed places as bytes and checks none is missing.
/// Why:
///     A place without a vector cannot be compared.
///     The command stores the missing ones first,
///     so a gap here means that somebody replaced the database during the run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function buildPlaceIndex(listed: ListedPlaces, command: string): PlaceIndex
/// ```
pub(crate) fn build_place_index(
    listed: ListedPlaces,
    command: &'static str,
) -> Result<PlaceIndex, String> {
    // This takes the list apart into its three fields, each under its own name.
    let ListedPlaces {
        never_compared_pairs,
        paths,
        positions,
    } = listed;
    // `HashMap::new()` counts how many places share each text hash.
    let mut hash_counts: HashMap<[u8; 32], usize> = HashMap::new();
    for position in positions.iter() {
        *hash_counts.entry(position.text_sha256).or_insert(0) += 1;
    }
    if positions.is_empty() {
        // `Vectors::new` makes an empty collection of the model width so the search answers no queries.
        let vectors: Vectors = Vectors::with_capacity(VOYAGE_VECTOR_WIDTH, 0)
            .map_err(|error| return format!("cannot build the vector collection: {error}; report this defect, then run duplicate-prose {command} again"))?;
        return Ok(PlaceIndex {
            never_compared_pairs,
            paths,
            positions,
            vectors,
            vector_to_place: Vec::new(),
        });
    }
    let database_file: PathBuf = database_path()?;
    // `open_existing_read_only` opens the version 1 or 2 file without changing it.
    let store: Option<VectorStore> =
        VectorStore::open_existing_read_only(database_file.as_path(), command)?;
    let Some(existing_store) = store else {
        return Err(format!(
            "{}: no place has a stored {VOYAGE_MODEL} vector; run duplicate-prose {command} again, which stores them",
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
    // `with_capacity` reserves one vector row per place at the model width.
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
    // `Vec::new()` fills one vector row assignment per place in listing order.
    let mut place_vector_rows: Vec<usize> = Vec::with_capacity(positions.len());
    // `HashSet::new()` remembers which hashes already took their first vector row.
    let mut seen_first: HashSet<[u8; 32]> = HashSet::new();
    for position in positions.iter() {
        if seen_first.insert(position.text_sha256) {
            let Some(row) = first_vector_index.get(&position.text_sha256) else {
                return Err(format!(
                    "{}: place at line {} under {:?} has no stored {VOYAGE_MODEL} vector; run duplicate-prose {command} again, which stores it",
                    paths[position.path_id], position.start_line, position.titles
                ));
            };
            place_vector_rows.push(*row);
            continue;
        }
        let Some(bytes) = duplicate_bytes.get(&position.text_sha256) else {
            return Err(format!(
                "{}: place at line {} under {:?} has no stored {VOYAGE_MODEL} vector; run duplicate-prose {command} again, which stores it",
                paths[position.path_id], position.start_line, position.titles
            ));
        };
        let row: usize = vectors.add_bytes(bytes.as_slice()).map_err(|error| {
            return format!(
                "{}: a stored vector is unusable: {error}; move the database aside, then run duplicate-prose {command} again, which stores the vectors again",
                database_file.display()
            );
        })?;
        place_vector_rows.push(row);
    }
    // `drop` frees the hash lookup structures now that every place has a row.
    drop(first_vector_index);
    drop(duplicate_bytes);
    drop(hash_counts);
    drop(seen_first);
    // `vec![usize::MAX; vectors.len()]` makes one slot per vector row for its place.
    let mut vector_to_place: Vec<usize> = vec![usize::MAX; vectors.len()];
    for (place_index, row) in place_vector_rows.into_iter().enumerate() {
        vector_to_place[row] = place_index;
    }
    return Ok(PlaceIndex {
        never_compared_pairs,
        paths,
        positions,
        vectors,
        vector_to_place,
    });
}

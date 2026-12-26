//! What:
//!     Scans the passages as they are now and checks every distinct text has a stored vector.
//! Why:
//!     The report covers the current passages and refuses to show a part as the whole
//!     when some passage has no vector yet.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // reportPassages.ts
//! // scanCurrentPassages(): { root: string; passages: ReportPassage[]; fileCount: number }
//! // requireVectors(passages): void
//! ```

/// Import the hash helper.
/// What:
///     `hash_of_text` computes the 32-byte SHA-256 of a passage text;
///     its sibling `hash_and_estimate` is test-only.
/// Why:
///     The report keys vectors and scores by the same hash the earlier steps stored.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { hashOfText } from './embeddings.ts';
/// ```
use crate::embeddings::hash_of_text;
/// Import the listing scan and passage record.
/// What:
///     `scan_passages` visits every listed passage and returns the root and checked never-compared pairs;
///     `Passage` carries text and line numbers.
/// Why:
///     The report must cover exactly the passages that `passages`,
///     `embed` and `score` see.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { scanPassages, type Passage } from './listing.ts';
/// ```
use crate::listing::scan_passages;
/// Import the checkout-root lookup.
/// What:
///     `repository_root` finds the checkout root from the folder the command runs in;
///     its sibling `tracked_paths` lists Git's tracked paths at that root.
/// Why:
///     The report reads its dismissal file and database path from the same checkout root the scan uses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { repositoryRoot } from './trackedFiles.ts';
/// ```
use crate::tracked_files::repository_root;
/// Import the shared passage record.
/// What:
///     `ReportPassage` holds one current passage's path,
///     line,
///     text and text hash;
///     its sibling `ScoredPair` holds a scored pair.
/// Why:
///     Later report steps read these fields and nothing else.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ReportPassage } from './report_model.ts';
/// ```
use crate::report_model::ReportPassage;
/// Import the SQLite store and its path helper.
/// What:
///     `database_path` finds `.duplicate-prose.local.dir/index.sqlite`,
///     and `VectorStore` opens it read-only.
/// Why:
///     The report never writes to the database and only reads the stored vector hashes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { VectorStore, databasePath } from './vector_store.ts';
/// ```
use crate::vector_store::{
    VectorStore,
    database_path,
};
/// Import the embedding model name.
/// What:
///     `VOYAGE_MODEL` names the model whose vectors the report needs;
///     its sibling `VOYAGE_VECTOR_WIDTH` is the width stored with them.
/// Why:
///     A passage without a vector of this model cannot have its neighbours searched.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { VOYAGE_MODEL } from './voyage_api.ts';
/// ```
use crate::voyage_api::VOYAGE_MODEL;
/// Import the set of stored vector hashes.
/// What:
///     `HashSet` keeps unique 32-byte hashes with no order;
///     its siblings `BTreeSet` keeps sorted order and `Vec` keeps duplicates.
/// Why:
///     Checking whether each passage has a stored vector needs fast membership only.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: new Set<string>().
/// ```
use std::collections::HashSet;
/// Import the owned path type for the checkout root.
/// What:
///     `PathBuf` owns a file system path;
///     its sibling `Path` borrows one.
/// Why:
///     The scan returns the root owned so later steps can read the dismissal file and errors can name it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: string paths.
/// ```
use std::path::PathBuf;

/// What:
///     Everything one report run needs from the passage scan.
/// Why:
///     Later steps need the passages,
///     the root for the dismissal file,
///     the distinct file count for the summary and the checked never-compared pairs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CurrentPassages = { root: string; neverComparedPairs: [string,string][]; passages: ReportPassage[]; fileCount: number };
/// ```
pub(crate) struct CurrentPassages {
    /// The checkout root the passages were read from.
    pub(crate) root: PathBuf,
    /// One entry per listed passage in listing order.
    pub(crate) passages: Vec<ReportPassage>,
}

/// What:
///     Scans every listed passage and keeps its path,
///     first line,
///     text and text hash.
/// Why:
///     The report prints current path and line,
///     hashes path and text into group identifiers and checks stored vectors by text hash.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function scanCurrentPassages(): CurrentPassages // throws with the scan's message
/// ```
pub(crate) fn scan_current_passages() -> Result<CurrentPassages, String> {
    // `Vec::new()` collects one report passage per listed passage in scanning order.
    let mut passages: Vec<ReportPassage> = Vec::new();
    // `repository_root` finds the checkout root for the dismissal file and database path.
    let root: PathBuf = repository_root()?;
    // The scan checks settings and hands each current passage to the visitor.
    scan_passages(|path: &str, passage: &crate::passages::Passage| -> Result<(), String> {
        passages.push(ReportPassage {
            path: path.to_string(),
            start_line: passage.start_line,
            text: passage.text.clone(),
            text_sha256: hash_of_text(passage.text.as_str()),
        });
        return Ok(());
    })?;
    return Ok(CurrentPassages {
        root,
        passages,
    });
}

/// What:
///     Refuses the run when any passage has no stored `voyage-4-large` vector.
/// Why:
///     The report covers every passage as it is now,
///     so it names how many passages lack a vector,
///     which ones and the command that stores them instead of reporting part.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function requireStoredVectors(passages: ReportPassage[]): void {
///   const missing = passages.filter((p) => !stored.has(p.textSha256));
///   if (missing.length > 0) throw new Error(`${missing.length} passages ... run duplicate-prose embed`);
/// }
/// ```
pub(crate) fn require_stored_vectors(passages: &[ReportPassage]) -> Result<(), String> {
    // `database_path` finds the one SQLite file every command shares.
    let database_file: PathBuf = database_path()?;
    // `open_existing_read_only` leaves the file untouched and answers `None` when it does not exist.
    let store: Option<VectorStore> =
        VectorStore::open_existing_read_only(database_file.as_path(), "report")?;
    // `HashSet::new()` holds the hashes that have a stored vector for the embedding model.
    let stored_hashes: HashSet<[u8; 32]> = match store.as_ref() {
        Some(open) => open.stored_hashes(VOYAGE_MODEL)?,
        None => HashSet::new(),
    };
    // `Vec::new()` collects each passage that lacks a vector in listing order.
    let mut missing: Vec<String> = Vec::new();
    for passage in passages.iter() {
        if stored_hashes.contains(&passage.text_sha256) {
            continue;
        }
        missing.push(format!("{}:{}", passage.path, passage.start_line));
    }
    if missing.is_empty() {
        return Ok(());
    }
    let count: usize = missing.len();
    let listed: Vec<String> = missing.iter().take(10).cloned().collect();
    let more: usize = count.saturating_sub(listed.len());
    let more_text: String = if more > 0 {
        format!(" and {more} more")
    } else {
        String::new()
    };
    let subject: String = if count == 1 {
        format!("1 passage has no stored {VOYAGE_MODEL} vector")
    } else {
        format!("{count} passages have no stored {VOYAGE_MODEL} vector")
    };
    return Err(format!(
        "{}: {subject} ({}{more_text}); run duplicate-prose embed to store the vectors, then run duplicate-prose report again",
        database_file.display(),
        listed.join(", ")
    ));
}

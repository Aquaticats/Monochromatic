//! What:
//!     Scans the passages as they are now.
//! Why:
//!     The report covers the current passages,
//!     and one scan gives every step of it the same list.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // reportPassages.ts
//! // scanCurrentPassages(): CurrentPassages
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
///     the root for the dismissal file
///     and the checked never-compared pairs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CurrentPassages = { root: string; neverComparedPairs: [string,string][]; passages: ReportPassage[] };
/// ```
pub(crate) struct CurrentPassages {
    /// The checkout root the passages were read from.
    pub(crate) root: PathBuf,
    /// The checked pairs of files that are never compared with each other.
    pub(crate) never_compared_pairs: Vec<[String; 2]>,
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
    let environment = scan_passages(
        |path: &str, passage: &crate::passages::Passage| -> Result<(), String> {
            passages.push(ReportPassage {
                path: path.to_string(),
                start_line: passage.start_line,
                text: passage.text.clone(),
                text_sha256: hash_of_text(passage.text.as_str()),
            });
            return Ok(());
        },
    )?;
    return Ok(CurrentPassages {
        root,
        never_compared_pairs: environment.never_compared_pairs,
        passages,
    });
}

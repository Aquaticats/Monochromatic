//! What:
//!     Scans the places as they are now.
//! Why:
//!     The report covers the current places,
//!     and one scan gives every step of it the same list.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // reportPlaces.ts
//! // scanCurrentPlaces(): CurrentPlaces
//! ```

/// Import the hash helper.
/// What:
///     `hash_of_text` computes the 32-byte SHA-256 of a place text;
///     its sibling `hash_and_estimate` is test-only.
/// Why:
///     The report keys vectors and scores by the same hash the earlier steps stored.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { hashOfText } from './embeddings.ts';
/// ```
use crate::embeddings::hash_of_text;
/// Import the listing scan and place record.
/// What:
///     `scan_places` visits every listed place and returns the root and checked never-compared pairs;
///     `Place` carries text and line numbers.
/// Why:
///     The report must cover exactly the places that `places`,
///     `embed` and `score` see.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { scanPlaces, type Place } from './listing.ts';
/// ```
use crate::listing::scan_places;
/// Import the shared report place record.
/// What:
///     `ReportPlace` holds one current place's path,
///     line,
///     text and text hash;
///     its sibling `ScoredPair` holds a scored pair.
/// Why:
///     Later report steps read these fields and nothing else.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ReportPlace } from './reportModel.ts';
/// ```
use crate::report_model::ReportPlace;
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
///     Everything one report run needs from the place scan.
/// Why:
///     Later steps need the places,
///     the root for the dismissal file
///     and the checked never-compared pairs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CurrentPlaces = { root: string; neverComparedPairs: [string,string][]; places: ReportPlace[] };
/// ```
pub(crate) struct CurrentPlaces {
    /// The checkout root the places were read from.
    pub(crate) root: PathBuf,
    /// The checked pairs of files that are never compared with each other.
    pub(crate) never_compared_pairs: Vec<[String; 2]>,
    /// One entry per listed place in listing order.
    pub(crate) places: Vec<ReportPlace>,
}

/// What:
///     Scans every listed place and keeps its path,
///     first line,
///     text and text hash.
/// Why:
///     The report prints current path and line,
///     hashes path and text into group identifiers and checks stored vectors by text hash.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function scanCurrentPlaces(): CurrentPlaces // throws with the scan's message
/// ```
pub(crate) fn scan_current_places() -> Result<CurrentPlaces, String> {
    // `Vec::new()` collects one report place per listed place in scanning order.
    let mut places: Vec<ReportPlace> = Vec::new();
    // `repository_root` finds the checkout root for the dismissal file and database path.
    let root: PathBuf = repository_root()?;
    // The scan checks settings and hands each current place to the visitor.
    let environment = scan_places(
        |path: &str, place: &crate::places::Place| -> Result<(), String> {
            places.push(ReportPlace {
                path: path.to_string(),
                start_line: place
                    .paragraph_first_lines
                    .first()
                    .copied()
                    .unwrap_or(place.heading_line),
                text: place.text.clone(),
                text_sha256: hash_of_text(place.text.as_str()),
            });
            return Ok(());
        },
    )?;
    return Ok(CurrentPlaces {
        root,
        never_compared_pairs: environment.never_compared_pairs,
        places,
    });
}

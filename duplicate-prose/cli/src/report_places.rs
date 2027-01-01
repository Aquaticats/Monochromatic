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
use crate::listing::{
    PlaceVisitor,
    scan_places_with,
};
/// Import the shared report place record and its display details.
/// What:
///     `ReportPlace` holds one current place's path,
///     line,
///     text and text hash,
///     and `PlaceDetail` holds its heading titles and paragraph lines;
///     their sibling `ScoredPair` holds a scored pair.
/// Why:
///     Later report steps read these fields and nothing else.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { PlaceDetail, ReportPlace } from './reportModel.ts';
/// ```
use crate::report_model::{
    PlaceDetail,
    ReportPlace,
};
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
///     The report scan plus the heading and paragraph details the text output needs.
/// Why:
///     The check command builds `CurrentPlaces` itself without display details,
///     so the report keeps its own extra details beside that shared record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ScannedPlaces = { current: CurrentPlaces; details: PlaceDetail[] };
/// ```
pub(crate) struct ScannedPlaces {
    /// The current places and checkout facts the score step reads.
    pub(crate) current: CurrentPlaces,
    /// One heading and paragraph detail entry for each place in the same order.
    pub(crate) details: Vec<PlaceDetail>,
}

/// What:
///     Collects one report place and display detail for each visited place.
/// Why:
///     The report keeps path,
///     first line,
///     text,
///     text hash,
///     heading titles and paragraph lines from the same scan.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class PlaceCollector { places: ReportPlace[] = []; details: PlaceDetail[] = []; }
/// ```
struct PlaceCollector {
    /// One report place per visited place in scanning order.
    places: Vec<ReportPlace>,
    /// One heading and paragraph detail per visited place in the same order.
    details: Vec<PlaceDetail>,
}

/// What:
///     Implements the scan visitor trait by collecting report places and their display details.
/// Why:
///     The report scan uses a named visitor instead of a closure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class PlaceCollector implements PlaceVisitor { visitPlace(path, place) { ... } }
/// ```
impl PlaceVisitor for PlaceCollector {
    /// What:
    ///     Adds one visited place's report record and heading and paragraph details.
    /// Why:
    ///     The score step and formatter later read both vectors in the same order.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// visitPlace(path: string, place: Place): void { ... }
    /// ```
    fn visit_place(
        &mut self,
        path: &str,
        place: &crate::places::Place,
    ) -> Result<(), String> {
        self.places.push(ReportPlace {
            path: path.to_string(),
            start_line: place
                .paragraph_first_lines
                .first()
                .copied()
                .unwrap_or(place.heading_line),
            text: place.text.clone(),
            text_sha256: hash_of_text(place.text.as_str()),
        });
        self.details.push(PlaceDetail {
            titles: place.titles.clone(),
            paragraph_first_lines: place.paragraph_first_lines.clone(),
        });
        return Ok(());
    }
}

/// What:
///     Scans every listed place and keeps its path,
///     first line,
///     text,
///     text hash,
///     heading titles and paragraph lines.
/// Why:
///     The report prints current path,
///     heading and paragraph line,
///     hashes path and text into group identifiers and checks stored vectors by text hash.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function scanCurrentPlaces(): ScannedPlaces // throws with the scan's message
/// ```
pub(crate) fn scan_current_places() -> Result<ScannedPlaces, String> {
    // `PlaceCollector` collects one report place and display detail per listed place in scanning order.
    let mut collector: PlaceCollector = PlaceCollector {
        places: Vec::new(),
        details: Vec::new(),
    };
    // `repository_root` finds the checkout root for the dismissal file and database path.
    let root: PathBuf = repository_root()?;
    // The scan checks settings and hands each current place to the collector.
    let environment = scan_places_with(&mut collector)?;
    // `Ok` wraps the current places and the display details as the successful scan answer.
    return Ok(ScannedPlaces {
        current: CurrentPlaces {
            root,
            never_compared_pairs: environment.never_compared_pairs,
            places: collector.places,
        },
        details: collector.details,
    });
}

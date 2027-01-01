//! What:
//!     Recognises a line of a listing `mvm list` printed.
//! Why:
//!     A kept listing names machines whether they are alive now or not,
//!     so its shape is refused without asking liveness.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // branch-scan-kept-listings.ts
//! ```

/// What:
///     The location and scanned-text types of branch additions.
/// Why:
///     Each kept-listing place is one scanned piece's location.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ScanLocation, ScannedText } from './branch-scan-additions.ts';
/// ```
use crate::additions::{
    ScanLocation,
    ScannedText,
};
/// What:
///     The older matcher kept as the second net.
/// Why:
///     The kept-listing rule asks it behind its printer-shape guard.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { isAListingLineAsMainReadsIt } from './branch-scan-kept-listings-on-main.ts';
/// ```
use crate::listing_line_on_main::refuses_the_rule_on_main;
/// What:
///     The printer's label,
///     state,
///     size and place readers.
/// Why:
///     The first net reads a line clause by clause with these.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { isASizeClauseAtStart, isAPlaceClauseAtStart, ... } from './branch-scan-kept-listings-line-shape.ts';
/// ```
use crate::listing_line_shape::{
    is_a_clause_the_line_ends_inside,
    is_a_place_clause_at_start,
    is_a_size_clause_at_start,
    label_length_at_start_of,
    state_length_at_start_of,
};

/// What:
///     Whether the printer's own shape refuses a line,
///     clause by clause.
/// Why:
///     A label,
///     a printer's state and then a size clause,
///     a place clause or a cut inside one is a listing's line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// refusesThePrintersShape('yd-01 active  (2 vCPUs, 8 GiB)'); // true
/// ```
fn refuses_the_printers_shape(line: &str) -> bool {
    let label_length = label_length_at_start_of(line);
    if label_length == 0 {
        return false;
    }
    let after_label = line[label_length..].trim_start();
    let state_length = state_length_at_start_of(after_label);
    if state_length == 0 {
        return false;
    }
    let after_state = after_label[state_length..].trim_start();
    return is_a_size_clause_at_start(after_state)
        || is_a_place_clause_at_start(after_state)
        || is_a_clause_the_line_ends_inside(after_state);
}

/// What:
///     Whether a line is one machine's line of a listing `mvm list` printed.
/// Why:
///     Both the printer's shape and the old matcher's second net refuse a kept listing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// isAListingLine('the log came from yd-01'); // false
/// ```
pub fn is_a_listing_line(line: &str) -> bool {
    return refuses_the_printers_shape(line) || refuses_the_rule_on_main(line);
}

/// What:
///     Whether one place is a place a kept listing stands at.
/// Why:
///     A finding reports the kept-listing class at that same place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// isAListingPlace({ place, places }); // true
/// ```
fn is_a_listing_place(
    place: &ScanLocation,
    places: &[ScanLocation],
) -> bool {
    for candidate in places {
        let matches_place = match (candidate, place) {
            (
                ScanLocation::CommitMessageLine {
                    commit: candidate_commit,
                    line: candidate_line,
                },
                ScanLocation::CommitMessageLine {
                    commit: place_commit,
                    line: place_line,
                },
            ) => candidate_commit == place_commit && candidate_line == place_line,
            (
                ScanLocation::AddedLine {
                    path: candidate_path,
                    line: candidate_line,
                },
                ScanLocation::AddedLine {
                    path: place_path,
                    line: place_line,
                },
            ) => candidate_path == place_path && candidate_line == place_line,
            (
                ScanLocation::NewFileName {
                    path: candidate_path,
                },
                ScanLocation::NewFileName {
                    path: place_path,
                },
            ) => candidate_path == place_path,
            _other_pair => false,
        };
        if matches_place {
            return true;
        }
    }
    return false;
}

/// What:
///     The places a branch's text holds a listing at.
/// Why:
///     Every added line that is a listing's line is told to the round by place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// keptListingsIn({ additions });
/// ```
pub fn kept_listings_in(additions: &[ScannedText]) -> Vec<ScanLocation> {
    let mut places: Vec<ScanLocation> = Vec::new();
    for addition in additions {
        if !is_a_listing_line(addition.text.as_str()) {
            continue;
        }
        places.push(addition.location.clone());
    }
    return places;
}

/// What:
///     Whether a place is one a kept listing stands at.
/// Why:
///     The finding builder appends the kept-listing class at that place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// isAListingPlace({ place, places });
/// ```
pub(crate) fn place_holds_a_kept_listing(
    place: &ScanLocation,
    places: &[ScanLocation],
) -> bool {
    return is_a_listing_place(place, places);
}

//! What:
//!     The kept-listing matcher this package carried before its printer shape,
//!     kept as the second net.
//! Why:
//!     A line that matcher refused passes only when it carries no printer size or place clause,
//!     so no line it refused slips through.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // branch-scan-kept-listings-on-main.ts
//! ```

/// What:
///     The printer shape constants and readers the second net reuses.
/// Why:
///     The older matcher and the printer shape spell the same clauses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CLAUSE_SEPARATOR, digitsEndAtStartOf, ... } from './branch-scan-kept-listings-line-shape.ts';
/// ```
use crate::listing_line_shape::{
    CLAUSE_SEPARATOR,
    LiteralRead,
    MEMORY_CLAUSE,
    PLACE_WORD,
    VCPUS_CLAUSE,
    digits_end_at_start_of,
    is_a_lower_letter,
    is_a_place_word_character,
    is_an_upper_letter,
    label_length_at_start_of,
    place_word_length_at_start_of,
    read_literal_of,
};
/// What:
///     The seventeen state words the older matcher knew.
/// Why:
///     Its state test reads a line the way that matcher did.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { THE_WORDS_THE_MATCHER_ON_MAIN_KNOWS } from './branch-scan-kept-listings-on-main.ts';
/// ```
use crate::listing_states::THE_WORDS_THE_MATCHER_ON_MAIN_KNOWS;

/// What:
///     Whether a line is one machine's line as the old matcher read it.
/// Why:
///     The second net keeps refusing whatever that matcher refused.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// isAListingLineAsMainReadsIt('yd-01 active (2 vCPUs, 8 GiB)'); // true
/// ```
pub(crate) fn is_a_listing_line_as_main_reads_it(line: &str) -> bool {
    let label_length = label_length_at_start_of(line);
    if label_length == 0 {
        return false;
    }
    let after_label = line[label_length..].trim_start();
    let state = after_label.split(' ').next().unwrap_or("");
    if !THE_WORDS_THE_MATCHER_ON_MAIN_KNOWS.contains(&state) {
        return false;
    }
    if after_label.contains(VCPUS_CLAUSE) {
        return true;
    }
    if after_label.contains(MEMORY_CLAUSE) {
        return true;
    }
    let place_clause = format!(" {PLACE_WORD} ");
    return after_label.contains(place_clause.as_str());
}

/// What:
///     Whether the printer's size clause begins at the text's first character.
/// Why:
///     A row shortened with dots still holds the clause's beginning.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// isASizeClauseBeginning('2 vCPUs, 8 G...'); // true
/// ```
fn is_a_size_clause_beginning(text: &str) -> bool {
    let number_end = digits_end_at_start_of(0, text);
    if number_end == 0 {
        return false;
    }
    return read_literal_of(number_end, VCPUS_CLAUSE, text) == LiteralRead::Matched
        || read_literal_of(number_end, MEMORY_CLAUSE, text) == LiteralRead::Matched;
}

/// What:
///     Whether the printer's size clause stands somewhere in a text.
/// Why:
///     The clause names the size a machine was given,
///     whatever stands before it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// holdsAPrinterSizeClause(' active  (2 vCPUs, 8 GiB)'); // true
/// ```
fn holds_a_printer_size_clause(text: &str) -> bool {
    let mut search_from: usize = 0;
    while let Some(relative) = text[search_from..].find('(') {
        let at = search_from + relative;
        if is_a_size_clause_beginning(&text[at + 1..]) {
            return true;
        }
        search_from = at + 1;
    }
    return false;
}

/// What:
///     Whether a text is the cut region name a terminal or log leaves.
/// Why:
///     A row ending right after `in ` or at a hyphen is a cut place clause.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// isACutPlaceName('EU-'); // true
/// ```
fn is_a_cut_place_name(text: &str) -> bool {
    if text.is_empty() {
        return true;
    }
    if !text.ends_with('-') {
        return false;
    }
    let bytes = text.as_bytes();
    let first = bytes[0];
    if !is_a_lower_letter(first) && !is_an_upper_letter(first) {
        return false;
    }
    for byte in bytes {
        if !is_a_place_word_character(*byte) {
            return false;
        }
    }
    return true;
}

/// What:
///     Whether a printer place clause stands at one offset of a text.
/// Why:
///     A region with a mark counts wherever it stands;
///     lowercase prose needs the printer's two spaces.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// aPlaceClauseAt({ at: 0, text: 'in BHS5 ' }); // true
/// ```
fn a_place_clause_at(
    at: usize,
    text: &str,
) -> bool {
    let marker = format!("{PLACE_WORD} ");
    if !text[at..].starts_with(marker.as_str()) {
        return false;
    }
    let name_start = at + PLACE_WORD.len() + 1;
    let name = &text[name_start..];
    if place_word_length_at_start_of(name) > 0 {
        return true;
    }
    if is_a_cut_place_name(name) {
        return true;
    }
    let bytes = text.as_bytes();
    if at < CLAUSE_SEPARATOR.len() {
        return false;
    }
    return &bytes[at - CLAUSE_SEPARATOR.len()..at] == CLAUSE_SEPARATOR.as_bytes();
}

/// What:
///     Whether a printer place clause stands anywhere in a text.
/// Why:
///     A place clause anywhere after the label still names a machine's place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// holdsAPrinterPlaceClause(' active  in BHS5'); // true
/// ```
fn holds_a_printer_place_clause(text: &str) -> bool {
    let marker = format!("{PLACE_WORD} ");
    let mut search_from: usize = 0;
    while let Some(relative) = text[search_from..].find(marker.as_str()) {
        let at = search_from + relative;
        if a_place_clause_at(at, text) {
            return true;
        }
        search_from = at + 1;
    }
    return false;
}

/// What:
///     Whether the second net refuses a line.
/// Why:
///     A line the old matcher refused is refused when it carries a printer size
///     or place clause anywhere after its label.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// refusesTheRuleOnMain('yd-01 active zz-02 no state (2 vCPUs, 8 GiB)'); // true
/// ```
pub(crate) fn refuses_the_rule_on_main(line: &str) -> bool {
    if !is_a_listing_line_as_main_reads_it(line) {
        return false;
    }
    let after_label = &line[label_length_at_start_of(line)..];
    return holds_a_printer_size_clause(after_label) || holds_a_printer_place_clause(after_label);
}

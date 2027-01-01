//! What:
//!     Reads the shape one line of a listing `mvm list` printed,
//!     clause by clause.
//! Why:
//!     A kept listing is refused by the printer's own label,
//!     state,
//!     size and place shapes,
//!     including the cuts a terminal or log leaves.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // branch-scan-kept-listings-line-shape.ts
//! ```

/// What:
///     Every state word the three printers write.
/// Why:
///     A listing line's state must be one of the printers' own words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { LISTING_STATES } from './listing-states.ts';
/// ```
use crate::listing_states::LISTING_STATES;

/// What:
///     How many letters a round's prefix is made of.
/// Why:
///     A round's label starts with two lowercase letters and a hyphen.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ROUND_PREFIX_LETTERS = 2;
/// ```
const ROUND_PREFIX_LETTERS: usize = 2;

/// What:
///     The clause `mvm list` prints after the virtual CPUs.
/// Why:
///     The size clause is matched by the printer's own spelling.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const VCPUS_CLAUSE = ' vCPUs';
/// ```
pub(crate) const VCPUS_CLAUSE: &str = " vCPUs";

/// What:
///     The clause `mvm list` prints after the memory.
/// Why:
///     The size clause is matched by the printer's own spelling.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MEMORY_CLAUSE = ' GiB';
/// ```
pub(crate) const MEMORY_CLAUSE: &str = " GiB";

/// What:
///     The word `mvm list` prints before the place.
/// Why:
///     A place clause starts with `in` and a region's name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PLACE_WORD = 'in';
/// ```
pub(crate) const PLACE_WORD: &str = "in";

/// What:
///     What `mvm list` puts between the virtual CPUs and the memory.
/// Why:
///     The size clause's two parts are separated by `, `.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SIZE_SEPARATOR = ', ';
/// ```
const SIZE_SEPARATOR: &str = ", ";

/// What:
///     What `mvm list` puts between a state and the clause after it.
/// Why:
///     The printer's two spaces separate clauses where prose writes one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CLAUSE_SEPARATOR = '  ';
/// ```
pub(crate) const CLAUSE_SEPARATOR: &str = "  ";

/// What:
///     Whether a byte is a lowercase ASCII letter.
/// Why:
///     Labels,
///     regions and labels' bodies use lowercase only where required.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// isALowerLetter('y'); // true
/// ```
pub(crate) fn is_a_lower_letter(byte: u8) -> bool {
    return byte.is_ascii_lowercase();
}

/// What:
///     Whether a byte is an uppercase ASCII letter.
/// Why:
///     A region's name may open with an uppercase letter.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// isAUpperLetter('B'); // true
/// ```
pub(crate) fn is_an_upper_letter(byte: u8) -> bool {
    return byte.is_ascii_uppercase();
}

/// What:
///     Whether a byte is an ASCII digit.
/// Why:
///     Labels,
///     numbers and region names may hold digits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// isADigit('8'); // true
/// ```
fn is_a_digit(byte: u8) -> bool {
    return byte.is_ascii_digit();
}

/// What:
///     Whether a byte separates two clauses of a line.
/// Why:
///     The printer writes a space,
///     and a line read from a file may carry a tab or carriage return.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// isAWhitespaceCharacter(' '); // true
/// ```
fn is_a_whitespace_character(byte: u8) -> bool {
    return matches!(byte, b' ' | b'\t' | b'\r');
}

/// What:
///     Whether a byte may stand in the rest of a round's label.
/// Why:
///     A label's body holds lowercase letters,
///     digits and hyphens.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// isALabelBody('1'); // true
/// ```
fn is_a_label_body(byte: u8) -> bool {
    return is_a_lower_letter(byte) || is_a_digit(byte) || byte == b'-';
}

/// What:
///     How many bytes of a line its round label takes,
///     or zero when none opens it.
/// Why:
///     A listing line opens with a label of two lowercase letters,
///     a hyphen and a body.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// labelLengthAtStartOf('yd-01 active (2 vCPUs, 8 GiB)'); // 5
/// ```
pub(crate) fn label_length_at_start_of(line: &str) -> usize {
    let bytes = line.as_bytes();
    for offset in 0..ROUND_PREFIX_LETTERS {
        if !bytes
            .get(offset)
            .is_some_and(|byte| return is_a_lower_letter(*byte))
        {
            return 0;
        }
    }
    if bytes.get(ROUND_PREFIX_LETTERS).copied() != Some(b'-') {
        return 0;
    }
    let mut index: usize = ROUND_PREFIX_LETTERS + 1;
    while index < bytes.len() && is_a_label_body(bytes[index]) {
        index += 1;
    }
    if index == ROUND_PREFIX_LETTERS + 1 {
        return 0;
    }
    return index;
}

/// What:
///     How many bytes of a body its printed state takes,
///     or zero when none opens it.
/// Why:
///     The state must match a whole printer state and end at a separation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// stateLengthAtStartOf('shut off (4 vCPUs, 8 GiB)'); // 8
/// ```
pub(crate) fn state_length_at_start_of(body: &str) -> usize {
    let mut longest: usize = 0;
    for state in LISTING_STATES {
        if !body.starts_with(state) {
            continue;
        }
        let after = body.as_bytes().get(state.len()).copied();
        let ends_at_a_separation = after.is_none() || after.is_some_and(is_a_whitespace_character);
        if ends_at_a_separation && state.len() > longest {
            longest = state.len();
        }
    }
    return longest;
}

/// What:
///     How many bytes of a number take from the text's first character.
/// Why:
///     The printer writes each number through `String`,
///     so a fraction is read too.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// numberLengthAtStartOf('16 GiB)'); // 2
/// ```
fn number_length_at_start_of(text: &str) -> usize {
    let bytes = text.as_bytes();
    let mut index: usize = 0;
    while bytes
        .get(index)
        .is_some_and(|byte| return is_a_digit(*byte))
    {
        index += 1;
    }
    if index == 0 {
        return 0;
    }
    if bytes.get(index).copied() != Some(b'.') {
        return index;
    }
    let mut after_point = index + 1;
    while bytes
        .get(after_point)
        .is_some_and(|byte| return is_a_digit(*byte))
    {
        after_point += 1;
    }
    if after_point == index + 1 {
        return index;
    }
    return after_point;
}

/// What:
///     Whether the printer's size clause opens a text.
/// Why:
///     A size outside the parentheses,
///     or a singular unit,
///     is prose and no listing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// isASizeClauseAtStart('(4 vCPUs, 8 GiB) and no more'); // true
/// ```
pub(crate) fn is_a_size_clause_at_start(text: &str) -> bool {
    if !text.starts_with('(') {
        return false;
    }
    let first_number_length = number_length_at_start_of(&text[1..]);
    if first_number_length == 0 {
        return false;
    }
    let units = &text[1 + first_number_length..];
    if units.starts_with(VCPUS_CLAUSE) {
        let after_vcpus = &units[VCPUS_CLAUSE.len()..];
        if after_vcpus.starts_with(')') {
            return true;
        }
        if !after_vcpus.starts_with(SIZE_SEPARATOR) {
            return false;
        }
        let memory = &after_vcpus[SIZE_SEPARATOR.len()..];
        let memory_number_length = number_length_at_start_of(memory);
        if memory_number_length == 0 {
            return false;
        }
        return memory[memory_number_length..].starts_with(&format!("{MEMORY_CLAUSE})"));
    }
    if !units.starts_with(MEMORY_CLAUSE) {
        return false;
    }
    return units[MEMORY_CLAUSE.len()..].starts_with(')');
}

/// What:
///     Whether a byte may stand in the name of a place.
/// Why:
///     A cloud backend writes a region's public name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// isAPlaceWordCharacter('5'); // true
/// ```
pub(crate) fn is_a_place_word_character(byte: u8) -> bool {
    return is_an_upper_letter(byte) || is_a_lower_letter(byte) || is_a_digit(byte) || byte == b'-';
}

/// What:
///     How many bytes of a place's name take from the text's first character.
/// Why:
///     A region's name holds a mark no plain lowercase word holds,
///     and ends in a letter or digit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// placeWordLengthAtStartOf('BHS5 and its machines'); // 4
/// ```
pub(crate) fn place_word_length_at_start_of(text: &str) -> usize {
    let bytes = text.as_bytes();
    let mut index: usize = 0;
    let mut holds_a_place_mark = false;
    while index < bytes.len() && is_a_place_word_character(bytes[index]) {
        if !is_a_lower_letter(bytes[index]) {
            holds_a_place_mark = true;
        }
        index += 1;
    }
    if index == 0 || !holds_a_place_mark {
        return 0;
    }
    let first = bytes[0];
    let starts_with_a_letter = is_a_lower_letter(first) || is_an_upper_letter(first);
    if !starts_with_a_letter {
        return 0;
    }
    if bytes[index - 1] == b'-' {
        return 0;
    }
    return index;
}

/// What:
///     How one literal of a clause reads at an offset of a line's text.
/// Why:
///     A cut ends inside the literal where a terminal or log truncated a row.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type LiteralRead = 'cut' | 'matched' | 'mismatched';
/// ```
#[derive(Clone, Copy, Eq, PartialEq)]
pub(crate) enum LiteralRead {
    /// The text ended inside the literal.
    Cut,
    /// Every character of the literal stands there.
    Matched,
    /// A character differs.
    Mismatched,
}

/// What:
///     How one literal reads at one offset of a line's text.
/// Why:
///     Size and place clauses both read their literals through this.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// readLiteralOf({ from: 1, literal: ' vCPUs', text: '(8 GiB)' });
/// ```
pub(crate) fn read_literal_of(
    from: usize,
    literal: &str,
    text: &str,
) -> LiteralRead {
    let text_bytes = text.as_bytes();
    let literal_bytes = literal.as_bytes();
    let mut index: usize = 0;
    while index < literal_bytes.len() {
        if from + index >= text_bytes.len() {
            return LiteralRead::Cut;
        }
        if text_bytes[from + index] != literal_bytes[index] {
            return LiteralRead::Mismatched;
        }
        index += 1;
    }
    return LiteralRead::Matched;
}

/// What:
///     Where the number a printer writes ends,
///     read from one offset.
/// Why:
///     A cut may end inside a number,
///     after some of its characters.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// digitsEndAtStartOf({ from: 1, text: '(16 GiB)' }); // 3
/// ```
pub(crate) fn digits_end_at_start_of(
    from: usize,
    text: &str,
) -> usize {
    let bytes = text.as_bytes();
    let mut index = from;
    while bytes
        .get(index)
        .is_some_and(|byte| return is_a_digit(*byte))
    {
        index += 1;
    }
    if index == from {
        return from;
    }
    if bytes.get(index).copied() != Some(b'.') {
        return index;
    }
    let mut after_point = index + 1;
    while bytes
        .get(after_point)
        .is_some_and(|byte| return is_a_digit(*byte))
    {
        after_point += 1;
    }
    return after_point;
}

/// What:
///     Whether a line's text is a cut of the printer's size clause.
/// Why:
///     A wrapped or truncated row ending inside its size clause is still a listing's line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// isAProperSizePrefix('(2 vCPUs, 8 GiB'); // true
/// ```
pub(crate) fn is_a_proper_size_prefix(text: &str) -> bool {
    if !text.starts_with('(') {
        return false;
    }
    let number_end = digits_end_at_start_of(1, text);
    if number_end == text.len() {
        return true;
    }
    if number_end == 1 {
        return false;
    }
    let vcpus = read_literal_of(number_end, VCPUS_CLAUSE, text);
    if vcpus == LiteralRead::Cut {
        return true;
    }
    if vcpus == LiteralRead::Matched {
        let after_vcpus = number_end + VCPUS_CLAUSE.len();
        if after_vcpus == text.len() {
            return true;
        }
        if text.as_bytes().get(after_vcpus).copied() == Some(b')') {
            return false;
        }
        let separator = read_literal_of(after_vcpus, SIZE_SEPARATOR, text);
        if separator == LiteralRead::Cut {
            return true;
        }
        if separator == LiteralRead::Mismatched {
            return false;
        }
        let memory_end = digits_end_at_start_of(after_vcpus + SIZE_SEPARATOR.len(), text);
        if memory_end == text.len() {
            return true;
        }
        let memory = read_literal_of(memory_end, MEMORY_CLAUSE, text);
        if memory == LiteralRead::Cut {
            return true;
        }
        if memory == LiteralRead::Mismatched {
            return false;
        }
        return memory_end + MEMORY_CLAUSE.len() == text.len();
    }
    let memory_only = read_literal_of(number_end, MEMORY_CLAUSE, text);
    if memory_only == LiteralRead::Cut {
        return true;
    }
    if memory_only == LiteralRead::Mismatched {
        return false;
    }
    return number_end + MEMORY_CLAUSE.len() == text.len();
}

/// What:
///     Whether a line's text is a cut of the printer's place clause.
/// Why:
///     A row ending right after `in ` or inside its region still names its machine.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// isAProperPlacePrefix('in EU-'); // true
/// ```
pub(crate) fn is_a_proper_place_prefix(text: &str) -> bool {
    if text.is_empty() {
        return false;
    }
    if text.len() < PLACE_WORD.len() + 1 {
        return format!("{PLACE_WORD} ").starts_with(text);
    }
    if !text.starts_with(&format!("{PLACE_WORD} ")) {
        return false;
    }
    let place = &text[PLACE_WORD.len() + 1..];
    if place.is_empty() {
        return true;
    }
    let first = place.as_bytes()[0];
    if !is_a_lower_letter(first) && !is_an_upper_letter(first) {
        return false;
    }
    for byte in place.bytes() {
        if !is_a_place_word_character(byte) {
            return false;
        }
    }
    return place_word_length_at_start_of(place) != place.len();
}

/// What:
///     Whether a line's text is a cut inside a size clause or a place clause.
/// Why:
///     A cut row is a listing's line,
///     and no other line is read by this rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// isAClauseTheLineEndsInside('(2 vCPUs, 8 GiB'); // true
/// ```
pub(crate) fn is_a_clause_the_line_ends_inside(text: &str) -> bool {
    return is_a_proper_size_prefix(text) || is_a_proper_place_prefix(text);
}

/// What:
///     Whether a line's text opens with the printer's place clause.
/// Why:
///     A sentence's `in the` is not a place clause,
///     while `in BHS5` is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// isAPlaceClauseAtStart('in BHS5.'); // true
/// ```
pub(crate) fn is_a_place_clause_at_start(text: &str) -> bool {
    if !text.starts_with(&format!("{PLACE_WORD} ")) {
        return false;
    }
    let place = &text[PLACE_WORD.len() + 1..];
    return place_word_length_at_start_of(place) != 0;
}

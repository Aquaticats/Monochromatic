//! What:
//!  The kinds of line break that decide whether `markdown/semantic-line-breaks-at-no-boundary` reports.
//! Why:
//!  The owner's answers of 2026-11-28 permit two kinds and leave every other kind reported
//!  (`doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md`,
//!  "Which kinds of line break may stay unreported"),
//!  and both permitted kinds are read from the first token of the line after the break,
//!  exactly as the survey that counted them classed each break
//!  (`doc/a-survey-of-line-breaks-at-no-semantic-boundary/`).
//!  The kinds read from the line before the break are a dash and a closing bracket or a quote,
//!  and a break that is of a reported kind and of a permitted kind at once is reported:
//!  that is the session's pick with the veto open,
//!  and its way not taken lets a permitted kind silence a reported one.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // permitted(nextLine) => boolean; endsInAReportedKind(previousLine) => boolean
//! ```

/// Import the one set of characters that closes a bracket or a quote,
///  which the line before the break decides a reported kind by.
use crate::markdown_break_points::closing;

/// What:
///  The 31 words whose line-opening break the owner permitted,
///  in the order the record lists them.
/// Why:
///  The list is fixed and not a grammar,
///  and this constant is the one place the crate and its records read it from:
///  the crate's `README.md` quotes these words in this order,
///  and `markdown_line_break_kinds_tests.rs` fails until the two agree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PERMITTED_WORDS = ['and', 'but', /* ... */ 'via'];
/// ```
pub(crate) const PERMITTED_WORDS: [&str; 31] = [
    "and", "but", "or", "nor", "yet", "so", "for", "because", "although", "though", "while",
    "when", "where", "which", "who", "whom", "whose", "that", "if", "unless", "until", "since",
    "as", "before", "after", "whether", "than", "then", "plus", "versus", "via",
];

/// What:
///  The dashes whose line-ending break is reported,
///  because `AGENTS.md` rule WR2 forbids every one of them in prose.
/// Why:
///  The set is the survey's `dash` class,
///  and a line ending in one of them is a reported kind whatever the next line opens.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DASHES = ['--', '\u2014', '\u2013'];
/// ```
const DASHES: [&str; 3] = ["--", "\u{2014}", "\u{2013}"];

/// What:
///  A line's prose,
///  after the quote markers its container writes and the spacing around it.
/// Why:
///  A quotation's `>` is syntax and not a word,
///  so the survey that counted these breaks classed a quoted line by the prose a reader sees,
///  which is how its `5,602` quoted next lines were counted.
///  This crate reads a line the same way,
///  although a continuation line inside a block quote never reaches a kind at all:
///  the shipped join's block guard refuses it first,
///  so nothing this function answers decides a finding for one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function prose(line: string): string; // "> > the words  " becomes "the words"
/// ```
pub(crate) fn prose(line: &str) -> &str {
    // The loop strips one `>` marker per pass, so a quotation nested any depth is read as prose.
    let mut rest: &str = line;
    loop {
        let stripped: &str = rest.trim_start();
        if !stripped.starts_with('>') {
            return stripped.trim_end();
        }
        rest = stripped[1..].strip_prefix(' ').unwrap_or(&stripped[1..]);
    }
}

/// What:
///  Whether the next line opens a parenthesis,
///  the first kind the owner permitted.
/// Why:
///  `(` is the whole test,
///  which is the test the survey's `37,033` parenthesis-class breaks answered.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function opensParenthesis(text: string): boolean { return text.startsWith('('); }
/// ```
fn opens_parenthesis(text: &str) -> bool {
    return text.starts_with('(');
}

/// The characters a line opens a span with,
///  which the survey classes `inline-span` before it compares the line's first word:
///  a code span,
///  an emphasis,
///  a strong emphasis,
///  a strikethrough,
///  a link or an image.
const SPAN_OPENERS: [char; 6] = ['`', '*', '_', '~', '[', '!'];

/// What:
///  Whether the next line opens a span,
///  the kind the owner did not permit and the class therefore reports.
/// Why:
///  The survey classes a line by the first of its kinds that matches,
///  and `inline-span` comes before the listed words,
///  so a line that opens a code span holding a listed word is a span and not a conjunction:
///  `` `and` something `` is a break the record reports,
///  and reading only the word would let a permitted kind silence a reported one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function opensSpan(text: string): boolean;
/// ```
fn opens_span(text: &str) -> bool {
    let Some(first): Option<char> = text.chars().next() else {
        return false;
    };
    return SPAN_OPENERS.contains(&first);
}

/// What:
///  Whether the next line opens one of the 31 permitted words,
///  the second kind the owner permitted.
/// Why:
///  The comparison is the survey's:
///  the first whitespace-separated token of the line's prose,
///  with every leading and trailing character that is neither alphanumeric nor `-` removed,
///  compared without regard to ASCII case,
///  and lowered only for a word outside ASCII,
///  so `And,` and `"which"` count while `android` and `and--` do not.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function opensPermittedWord(text: string): boolean;
/// ```
fn opens_permitted_word(text: &str) -> bool {
    let Some(first): Option<&str> = text.split_whitespace().next() else {
        return false;
    };
    // Punctuation a sentence puts before a word is not part of the word;
    //  a hyphen is kept, so a hyphenated compound stays its own token.
    let word: &str = first.trim_matches(not_word_punctuation);
    if word.is_ascii() {
        for permitted in PERMITTED_WORDS {
            if permitted.eq_ignore_ascii_case(word) {
                return true;
            }
        }
        return false;
    }
    // A word outside ASCII takes the lowering the survey compared with,
    //  which no listed word spells.
    return PERMITTED_WORDS.contains(&word.to_lowercase().as_str());
}

/// What:
///  Whether the line after a break opens a kind the owner permitted.
/// Why:
///  Both permitted kinds are read from the line after the break alone,
///  and this answer says nothing about the line before it:
///  a break of a permitted kind and of a reported kind at once is reported,
///  which the rule decides by asking `ends_in_a_reported_kind` first,
///  and the two kinds the line after the break can name are read in the survey's own order,
///  so a span wins over a listed word that stands inside it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function permitted(nextLine: string): boolean {
///   const text = prose(nextLine);
///   if (opensSpan(text)) return false;
///   return opensParenthesis(text) || opensPermittedWord(text);
/// }
/// ```
pub(crate) fn permitted(next_line: &str) -> bool {
    let text: &str = prose(next_line);
    // A line that opens a span is the reported kind whatever word stands inside the span.
    if opens_span(text) {
        return false;
    }
    return opens_parenthesis(text) || opens_permitted_word(text);
}

/// What:
///  Whether the line before a break ends in one of the reported kinds:
///  a dash,
///  or a closing bracket or a quote.
/// Why:
///  A break of one of these kinds and of a permitted kind at once is reported,
///  which is the session's pick with the veto open,
///  so the rule asks this before it lets a permitted kind keep the break out.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function endsInAReportedKind(previousLine: string): boolean;
/// ```
pub(crate) fn ends_in_a_reported_kind(previous_line: &str) -> bool {
    let text: &str = prose(previous_line);
    for dash in DASHES {
        if text.ends_with(dash) {
            return true;
        }
    }
    let Some(last): Option<char> = text.chars().next_back() else {
        return false;
    };
    return closing(last);
}

/// What:
///  Whether this character is punctuation a sentence puts before a word.
/// Why:
///  A hyphen stays part of a word,
///  while other punctuation is trimmed before the word is compared.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function notWordPunctuation(character: string): boolean {
///   return !/[\p{L}\p{N}]/u.test(character) && character !== "-";
/// }
/// ```
fn not_word_punctuation(character: char) -> bool {
    return !character.is_alphanumeric() && character != '-';
}

/// Kind-reading controls are test-only.
#[cfg(test)]
#[path = "markdown_line_break_kinds_tests.rs"]
mod tests;

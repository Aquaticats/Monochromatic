//! What:
//!  The kinds of line break `markdown/line-break-at-no-boundary` never reports.
//! Why:
//!  The owner's answers of 2026-11-28 permit two kinds and leave every other kind reported
//!  (`doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md`,
//!  "Which kinds of line break may stay unreported"),
//!  and both permitted kinds are read from the first token of the line after the break,
//!  exactly as the survey that counted them classed each break
//!  (`doc/a-survey-of-line-breaks-at-no-semantic-boundary/`).
//!  The kinds read from the line before the break,
//!  a dash and a closing bracket or quote,
//!  are reported and need no test here,
//!  because a permitted kind wins over them:
//!  the owner's two answers say such a break is never reported.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // isPermitted(nextLine) => boolean
//! ```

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
///  A line's prose,
///  after the quote markers its container writes and the spacing around it.
/// Why:
///  A quotation's `>` is syntax and not a word,
///  so a continuation line of a block quote is classed by the prose a reader sees,
///  which is how the survey classed its `5,602` quoted next lines.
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

/// What:
///  Whether the next line opens one of the 31 permitted words,
///  the second kind the owner permitted.
/// Why:
///  The comparison is the survey's:
///  the first whitespace-separated token of the line's prose,
///  with every leading and trailing character that is neither alphanumeric nor `-` removed,
///  compared after lowercasing,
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
    let word: &str = first
        .trim_matches(|character: char| return !character.is_alphanumeric() && character != '-');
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
///  Whether the rule reports nothing for a break before this line.
/// Why:
///  Both permitted kinds are read from the line after the break alone.
///  So a permitted kind wins over a reported kind of the same break,
///  which is a line before it that ends in a dash,
///  a closing bracket or a quote,
///  and neither kind is tested again here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function permitted(nextLine: string): boolean;
/// ```
pub(crate) fn permitted(next_line: &str) -> bool {
    let text: &str = prose(next_line);
    return opens_parenthesis(text) || opens_permitted_word(text);
}

/// Kind-reading controls are test-only.
#[cfg(test)]
#[path = "markdown_line_break_kinds_tests.rs"]
mod tests;

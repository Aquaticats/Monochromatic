//! What:
//!     Cuts the text of a place into its statements and counts each statement's words,
//!     gluing a sentence shorter than six words onto its neighbour.
//! Why:
//!     Step 5 of "The method for places" asks each statement of a place against the other place,
//! and a lone short fragment would ask about a fragment rather than a claim.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // statements.ts
//! // statementsOfPlace(text: string): Statement[]
//! ```

/// Import the sentence splitter that follows Unicode Standard Annex 29.
/// What:
///     `SentenceSegmenter` is the Unicode project's splitter that finds where one sentence ends and the next starts;
///     `SentenceBreakInvariantOptions` selects rules that need no content language.
///     Its sibling `WordSegmenter` finds words,
///     which this file does not need because a word here is any run of non-whitespace characters.
/// Why:
///     The worked examples were cut with JavaScript's `Intl.Segmenter`,
///     which also follows Annex 29,
///     and the crate already lists this library in the repository catalog.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const cutter = new Intl.Segmenter('en', { granularity: 'sentence' });
/// ```
use icu_segmenter::{
    SentenceSegmenter,
    options::SentenceBreakInvariantOptions,
};

/// What:
///     The fewest words a statement may hold on its own before the cut joins it to its neighbour.
///     `usize` is the pointer-sized unsigned integer for counts,
///     the sibling of `u32` and `u64`,
///     and it matches `split_whitespace().count()`.
/// Why:
///     Step 5 of "The method for places" and the worked examples glue a sentence under six words to the sentence beside it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SHORT_STATEMENT_WORDS = 6;
/// ```
const SHORT_STATEMENT_WORDS: usize = 6;

/// What:
///     One statement of a place with its word count.
/// Why:
///     Step 5 needs both the statement's text to send to the reranker and its word count to weigh the score,
///     and keeping them together means neither is computed twice.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Statement = { text: string; wordCount: number; paragraphIndex: number };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Statement {
    /// The statement's trimmed text with its glued sentences joined by single spaces.
    pub text: String,
    /// Number of non-whitespace words in `text`,
    /// the same count JavaScript gets by splitting on whitespace and dropping empty pieces.
    pub word_count: usize,
    /// Zero-based index of the paragraph line of the place text that holds this statement,
    /// so the report can print the line of the paragraph a shown statement stands in.
    pub paragraph_index: usize,
}

/// What:
///     Counts the words in a text by splitting on whitespace and dropping empty pieces.
///     `&str` lends the text for reading,
///     while `String` would own a separate copy.
/// Why:
///     The worked examples count words that way,
///     so punctuation stays part of a word and `rerank_api.rs` counts as one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function wordCount(text: string): number {
///   return text.split(/\s+/).filter(Boolean).length;
/// }
/// ```
fn word_count(text: &str) -> usize {
    // `split_whitespace` yields every non-whitespace word and drops empty pieces.
    return text.split_whitespace().count();
}

/// What:
///     Cuts one place's text into statements with their word counts.
/// Why:
///     Step 5 puts every statement of each place to the reranker,
///     and the place's lines are already paragraphs,
///     so each line is cut on its own and a short sentence joins its neighbour inside that line only.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function statementsOfPlace(text: string): Statement[] {
///   const started = new Intl.Segmenter('en', { granularity: 'sentence' });
///   const out: Statement[] = [];
///   for (const [paragraphIndex, paragraph] of text.split('\n').entries()) {
///     const own: Statement[] = [];
///     for (const { segment } of started.segment(paragraph)) {
///       const sentence = segment.trim();
///       if (!sentence) continue;
///       const count = wordCount(sentence);
///       const last = own[own.length - 1];
///       if (last && (count < SHORT_STATEMENT_WORDS || last.wordCount < SHORT_STATEMENT_WORDS)) {
///         last.text += ' ' + sentence;
///         last.wordCount += count;
///       } else {
///         own.push({ text: sentence, wordCount: count, paragraphIndex });
///       }
///     }
///     out.push(...own);
///   }
///   return out;
/// }
/// ```
pub fn statements_of_place(text: &str) -> Vec<Statement> {
    // `SentenceSegmenter::new` builds the splitter with compiled Unicode data and no content language.
    let segmenter = SentenceSegmenter::new(SentenceBreakInvariantOptions::default());
    // `Vec::new()` makes the empty list of finished statements from every paragraph.
    let mut statements: Vec<Statement> = Vec::new();
    // `lines()` yields each line without its line break, so every line is one paragraph.
    for (paragraph_index, paragraph) in text.lines().enumerate() {
        // `Vec::new()` makes the statements of this paragraph before they join the finished list.
        let mut own: Vec<Statement> = Vec::new();
        // `usize` tracks where the previous sentence ended in this paragraph.
        let mut start: usize = 0;
        // `.skip(1)` drops the boundary at byte 0, which is not the end of a sentence.
        for end in segmenter.segment_str(paragraph).skip(1) {
            // The byte range between two boundaries is one sentence;
            // `&paragraph[...]` borrows that slice without copying it.
            let raw: &str = &paragraph[start..end];
            start = end;
            // `.trim()` borrows the sentence's text without surrounding whitespace.
            let sentence: &str = raw.trim();
            if sentence.is_empty() {
                continue;
            }
            let count: usize = word_count(sentence);
            // `last_mut()` lends the most recent statement so the join can change it in place.
            let appended: bool = if let Some(last) = own.last_mut()
                && (count < SHORT_STATEMENT_WORDS || last.word_count < SHORT_STATEMENT_WORDS)
            {
                last.text.push(' ');
                last.text.push_str(sentence);
                // Joining with one space adds the two word counts.
                last.word_count += count;
                true
            } else {
                false
            };
            if !appended {
                // `.to_string()` makes an owned copy of the borrowed sentence for the finished statement.
                own.push(Statement {
                    text: sentence.to_string(),
                    word_count: count,
                    paragraph_index,
                });
            }
        }
        statements.extend(own);
    }
    return statements;
}

/// What:
///     The unit controls of cutting a place into statements.
/// Why:
///     They check the worked examples and the edge cases that would make a statement ask the wrong text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // statements.test.ts
/// ```
#[cfg(test)]
#[path = "statements_tests.rs"]
mod tests;

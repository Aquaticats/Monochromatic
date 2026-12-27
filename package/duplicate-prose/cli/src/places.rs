//! What:
//!     Turns one Markdown document into the places the duplicate-prose method compares:
//!     the paragraphs under one heading,
//!     cut into numbered places before a place grows past its word cutoff.
//! Why:
//!     Step 1 of the method for places compares a whole place rather than one paragraph,
//!     so the text,
//!     word count and paragraph lines of each place come from one extraction.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // placesOfMarkdown(source: string): Place[]
//! ```

/// Import the Markdown parser and event types that find headings and paragraphs.
/// What:
///     `satteri-pulldown-cmark` is the repository's Markdown parser fork;
///     `Event` is one parsed event,
///     `HeadingLevel` names heading levels 1 to 6,
///     `Parser` walks the event stream,
///     `Tag` marks a started block or inline element,
///     and `TagEnd` marks its end.
///     Its sibling is the arena API,
///     which keeps a tree instead of a stream.
/// Why:
///     Places must see the same Markdown blocks the passage extractor sees,
///     so a `#` inside a code fence is not a heading.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Event, HeadingLevel, Parser, Tag, TagEnd } from 'satteri-pulldown-cmark';
/// ```
use satteri_pulldown_cmark::{
    Event,
    HeadingLevel,
    Parser,
    Tag,
    TagEnd,
};

/// Import the shared passage extraction helpers and record.
/// What:
///     `MINIMUM_PASSAGE_WORDS` is the 40-word minimum a finished place keeps,
/// `Passage` carries a paragraph's lines and text,
/// `line_number_at` and `line_starts_of` turn byte offsets into line numbers,
/// `normalized_text` joins and collapses whitespace,
/// `parser_options` are the repository's Markdown flags,
/// and `passages_of_markdown_with_minimum_words` extracts paragraphs with a chosen minimum.
/// Why:
///     The place splitter uses the same parser flags and whitespace rules as passages,
///     and its paragraphs come from the shared sibling rather than a copied parser.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import {
///   MINIMUM_PASSAGE_WORDS,
///   type Passage,
///   lineNumberAt,
///   lineStartsOf,
///   normalizedText,
///   parserOptions,
///   passagesOfMarkdownWithMinimumWords,
/// } from './passages.ts';
/// ```
use crate::passages::{
    MINIMUM_PASSAGE_WORDS,
    Passage,
    line_number_at,
    line_starts_of,
    normalized_text,
    parser_options,
    passages_of_markdown_with_minimum_words,
};

/// What:
///     The smallest number of words a paragraph needs before it joins a place.
///     `usize` is the pointer-sized unsigned integer,
///     the sibling of `u32` and `u64`,
///     and it matches the word count type used by passages.
/// Why:
///     The judged samples were made with paragraphs of at least 12 words,
///     so the place splitter asks the passage extractor for that minimum.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MINIMUM_PLACE_PARAGRAPH_WORDS = 12;
/// ```
pub const MINIMUM_PLACE_PARAGRAPH_WORDS: usize = 12;

/// What:
///     The most words a place of several paragraphs holds.
///     `usize` matches the word counts of passages and places,
///     the sibling of `u32` and `u64`.
/// Why:
///     The rule of `place_rule.rs` was fitted on places cut before they passed 400 words,
///     so its results hold only for places cut the same way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PLACE_CUTOFF_WORDS = 400;
/// ```
pub const PLACE_CUTOFF_WORDS: usize = 400;

/// What:
///     The heading line of the place that holds text before the first heading.
///     `usize` matches the 1-based line numbers of passages,
///     the sibling of `u32` and `u64`.
/// Why:
///     Text above the first heading still belongs to a place,
///     and line 0 names a heading that stands above the file's text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TOP_HEADING_LINE = 0;
/// ```
pub const TOP_HEADING_LINE: usize = 0;

/// What:
///     The heading title of the place that holds text before the first heading.
///     `&str` is a borrowed text slice;
///     its sibling `String` owns a growable text.
/// Why:
///     A report can print the place heading even when the document has no heading before the text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TOP_HEADING_TITLES = '(top)';
/// ```
pub const TOP_HEADING_TITLES: &str = "(top)";

/// What:
///     One place:
///     the paragraphs under one heading,
///     optionally split into numbered places below that same heading.
/// Why:
///     The later comparison steps need the heading context,
///     the place text and word count,
///     and the first source line of each paragraph so a report can point at it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Place = {
///   headingLine: number;
///   titles: string;
///   number: number;
///   text: string;
///   wordCount: number;
///   paragraphFirstLines: number[];
/// };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Place {
    /// What:
    ///     The 1-based source line of the place's heading,
    ///     or `TOP_HEADING_LINE` for text before the first heading.
    /// Why:
    ///     A report points a reader at the heading that gives the place its context.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// headingLine: number;
    /// ```
    pub heading_line: usize,
    /// What:
    ///     The heading titles from the outermost heading down to this place's heading,
    ///     joined by ` > `,
    ///     or `TOP_HEADING_TITLES` above the first heading.
    ///     `String` owns the joined text;
    ///     its sibling `&str` borrows text that would not outlive the parser walk.
    /// Why:
    ///     A nested heading such as `## Inner` needs its parent titles so a report can say where the place stands.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// titles: string;
    /// ```
    pub titles: String,
    /// What:
    ///     The zero-based number of this place below its heading.
    ///     `usize` is the pointer-sized unsigned integer,
    ///     the sibling of `u32` and `u64`.
    /// Why:
    ///     A section cut into several places needs each place told apart by its position below the heading.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// number: number;
    /// ```
    pub number: usize,
    /// What:
    ///     The place's paragraphs joined by a line break in document order.
    ///     `String` owns the joined text;
    ///     its sibling `&str` borrows text from the source document.
    /// Why:
    ///     The embedding step and the report read one text for the whole place.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// text: string;
    /// ```
    pub text: String,
    /// What:
    ///     How many whitespace-separated words the place text holds.
    ///     `usize` matches the word count type of passages,
    ///     the sibling of `u32` and `u64`.
    /// Why:
    ///     The cutoff decision and the 40-word drop rule read this count without recounting the text each time.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// wordCount: number;
    /// ```
    pub word_count: usize,
    /// What:
    ///     The 1-based first source line of each paragraph that makes up the place.
    ///     `Vec<usize>` owns a growable list;
    ///     its siblings are `&[usize]`,
    ///     which borrows a list,
    ///     and `[usize; N]`,
    ///     a fixed-size list.
    /// Why:
    ///     A report can point at each paragraph of a place by line without searching the source again.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// paragraphFirstLines: number[];
    /// ```
    pub paragraph_first_lines: Vec<usize>,
}

/// What:
///     One heading found by the Markdown parser with its title path.
/// Why:
///     Paragraphs are grouped by the latest heading above their first line,
///     so headings and their nested title paths are collected before the grouping walk.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Heading = { line: number; titles: string };
/// ```
struct Heading {
    /// What:
    ///     The 1-based source line where the heading starts.
    /// Why:
    ///     A paragraph belongs to the latest heading whose line is at or before its own first line.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// line: number;
    /// ```
    line: usize,
    /// What:
    ///     The heading titles from the outermost heading down to this heading,
    ///     joined by ` > `.
    /// Why:
    ///     The parser stack gives every nested heading its full title path.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// titles: string;
    /// ```
    titles: String,
}

/// What:
///     One place that is still collecting its paragraphs.
/// Why:
///     The word count,
///     paragraph lines and text grow paragraph by paragraph until a heading ends or the cutoff splits the place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PlaceBuilder = {
///   headingLine: number;
///   titles: string;
///   number: number;
///   text: string;
///   wordCount: number;
///   paragraphFirstLines: number[];
/// };
/// ```
struct PlaceBuilder {
    /// What:
    ///     The heading line copied from the heading this place stands under.
    /// Why:
    ///     A finished place keeps its heading line even after the next heading begins.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// headingLine: number;
    /// ```
    heading_line: usize,
    /// What:
    ///     The heading title path copied from the heading this place stands under.
    /// Why:
    ///     Each cut place below the same heading keeps the same title path.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// titles: string;
    /// ```
    titles: String,
    /// What:
    ///     The zero-based number of this place below its heading.
    /// Why:
    ///     A cut below the same heading increments this number for the next place.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// number: number;
    /// ```
    number: usize,
    /// What:
    ///     The paragraphs added so far,
    ///     joined by line breaks.
    /// Why:
    ///     The finished place carries this text into embedding and reporting.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// text: string;
    /// ```
    text: String,
    /// What:
    ///     The running word count of the text added so far.
    /// Why:
    ///     Checking the cutoff before each paragraph must not recount the accumulated text.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// wordCount: number;
    /// ```
    word_count: usize,
    /// What:
    ///     The first source lines of the paragraphs added so far.
    /// Why:
    ///     The finished place reports each paragraph's line and uses the list length to know whether it has any paragraph.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// paragraphFirstLines: number[];
    /// ```
    paragraph_first_lines: Vec<usize>,
}

/// What:
///     Starts a place builder under one heading with the given place number.
///     `&Heading` borrows the heading for reading while the builder copies its fields.
/// Why:
///     Every heading and every cut place below it starts a fresh builder without sharing mutable state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function newPlaceBuilder(heading: Heading, number: number): PlaceBuilder
/// ```
impl PlaceBuilder {
    /// What:
    ///     Builds an empty place builder under a heading.
    /// Why:
    ///     The heading's line and titles are copied once and the text and paragraph list start empty.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// newPlaceBuilder(heading, number) {
    ///   return { headingLine: heading.line, titles: heading.titles, number, text: '', wordCount: 0, paragraphFirstLines: [] };
    /// }
    /// ```
    fn new(
        heading: &Heading,
        number: usize,
    ) -> PlaceBuilder {
        return PlaceBuilder {
            heading_line: heading.line,
            titles: heading.titles.clone(),
            number,
            text: String::new(),
            word_count: 0,
            paragraph_first_lines: Vec::new(),
        };
    }

    /// What:
    ///     Adds one paragraph to the place text and word count.
    ///     `&Passage` borrows the paragraph for reading.
    /// Why:
    ///     The place joins paragraphs by one line break and records the paragraph's first line.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// addParagraph(paragraph: Passage): void {
    ///   if (this.text.length > 0) this.text += '\n';
    ///   this.text += paragraph.text;
    ///   this.wordCount += paragraph.text.split(/\s+/).filter(Boolean).length;
    ///   this.paragraphFirstLines.push(paragraph.startLine);
    /// }
    /// ```
    fn add_paragraph(
        &mut self,
        paragraph: &Passage,
    ) {
        if !self.text.is_empty() {
            self.text.push('\n');
        }
        self.text.push_str(paragraph.text.as_str());
        self.word_count += paragraph.text.split_whitespace().count();
        self.paragraph_first_lines.push(paragraph.start_line);
    }

    /// What:
    ///     Says whether a paragraph of `added_words` words would take the place past `PLACE_CUTOFF_WORDS`.
    /// Why:
    ///     Such a paragraph starts a new place.
    ///     An empty place takes any paragraph,
    ///     so one long paragraph stays whole.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// wouldPassCutoff(addedWords: number): boolean {
    ///   return this.paragraphFirstLines.length > 0 && this.wordCount + addedWords > PLACE_CUTOFF_WORDS;
    /// }
    /// ```
    fn would_pass_cutoff(
        &self,
        added_words: usize,
    ) -> bool {
        return !self.paragraph_first_lines.is_empty()
            && self.word_count + added_words > PLACE_CUTOFF_WORDS;
    }

    /// What:
    ///     Turns the builder into a `Place` when it holds at least `MINIMUM_PASSAGE_WORDS` words.
    /// Why:
    ///     Places under 40 words are dropped,
    ///     and this is the one step that pushes a finished place onto the output list.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// finish(places: Place[]): void {
    ///   if (this.wordCount < MINIMUM_PASSAGE_WORDS) return;
    ///   places.push({ ...this });
    /// }
    /// ```
    fn finish(
        self,
        places: &mut Vec<Place>,
    ) {
        if self.word_count < MINIMUM_PASSAGE_WORDS {
            return;
        }
        places.push(Place {
            heading_line: self.heading_line,
            titles: self.titles,
            number: self.number,
            text: self.text,
            word_count: self.word_count,
            paragraph_first_lines: self.paragraph_first_lines,
        });
    }
}

/// What:
///     Collects every heading of a Markdown document with its line and nested title path.
/// Why:
///     Places group paragraphs by headings,
///     and the heading parser must be the same one that parses the paragraphs so fenced `#` lines are ignored.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function headingsOfMarkdown(source: string): Heading[] {
///   const starts = lineStartsOf(source);
///   const parser = new Parser(source, parserOptions());
///   const headings: Heading[] = [];
///   const titleStack: [HeadingLevel, string][] = [];
///   let open: { line: number; level: HeadingLevel; text: string } | undefined;
///   for (const [event, range] of parser.intoOffsetIter()) {
///     // start heading, collect text, end heading and join the title stack
///   }
///   return headings;
/// }
/// ```
fn headings_of_markdown(source: &str) -> Vec<Heading> {
    let starts: Vec<usize> = line_starts_of(source);
    let parser = Parser::new_ext(source, parser_options());
    let mut headings: Vec<Heading> = Vec::new();
    // `Vec::new()` starts the stack of open heading levels and their titles.
    let mut title_stack: Vec<(HeadingLevel, String)> = Vec::new();
    // `None` marks that no heading is open; `Some(...)` holds its line, level and collected text.
    let mut open_heading: Option<(usize, HeadingLevel, String)> = None;
    for (event, range) in parser.into_offset_iter() {
        match event {
            Event::Start(Tag::Heading {
                level,
                ..
            }) => {
                let line: usize = line_number_at(starts.as_slice(), range.start);
                // `Some(...)` wraps the heading being read as the present case of Option.
                open_heading = Some((line, level, String::new()));
            }
            Event::End(TagEnd::Heading(_)) => {
                // `let ... else` leaves the branch when the end event belongs to something other than the open heading.
                let Some((line, level, raw_title)) = open_heading.take() else {
                    continue;
                };
                let title: String = normalized_text(raw_title.as_str());
                while let Some(open) = title_stack.last() {
                    let open_level: HeadingLevel = open.0;
                    if open_level < level {
                        break;
                    }
                    title_stack.pop();
                }
                title_stack.push((level, title));
                let mut titles: Vec<&str> = Vec::new();
                for (_, open_title) in title_stack.iter() {
                    titles.push(open_title.as_str());
                }
                headings.push(Heading {
                    line,
                    titles: titles.join(" > "),
                });
            }
            Event::Text(text) => {
                if let Some((_, _, raw_title)) = open_heading.as_mut() {
                    raw_title.push_str(text.as_ref());
                }
            }
            Event::Code(code) => {
                if let Some((_, _, raw_title)) = open_heading.as_mut() {
                    raw_title.push_str(code.as_ref());
                }
            }
            Event::SoftBreak | Event::HardBreak | Event::InlineHtml(_) => {
                if let Some((_, _, raw_title)) = open_heading.as_mut() {
                    raw_title.push(' ');
                }
            }
            _ => {}
        }
    }
    return headings;
}

/// What:
///     Turns one Markdown document into its finished places in document order.
/// Why:
///     This is step 1 of the method for places:
///     paragraphs of at least 12 words are grouped below headings and cut near the 400-word cutoff.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function placesOfMarkdown(source: string): Place[] {
///   const paragraphs = passagesOfMarkdownWithMinimumWords(source, MINIMUM_PLACE_PARAGRAPH_WORDS);
///   const headings = headingsOfMarkdown(source);
///   // walk paragraphs, switching headings and cutting a place before a paragraph that would take it past 400 words
/// }
/// ```
pub fn places_of_markdown(source: &str) -> Vec<Place> {
    let paragraphs: Vec<Passage> =
        passages_of_markdown_with_minimum_words(source, MINIMUM_PLACE_PARAGRAPH_WORDS);
    let headings: Vec<Heading> = headings_of_markdown(source);
    let mut places: Vec<Place> = Vec::new();
    let mut heading_index: usize = 0;
    let mut current_heading = Heading {
        line: TOP_HEADING_LINE,
        // `.to_string()` allocates owned text from the borrowed constant because Heading owns its title.
        titles: TOP_HEADING_TITLES.to_string(),
    };
    let mut current: PlaceBuilder = PlaceBuilder::new(&current_heading, 0);
    for paragraph in paragraphs.iter() {
        while heading_index < headings.len() && headings[heading_index].line <= paragraph.start_line
        {
            current.finish(places.as_mut());
            let next_heading = &headings[heading_index];
            current_heading = Heading {
                line: next_heading.line,
                titles: next_heading.titles.clone(),
            };
            current = PlaceBuilder::new(&current_heading, 0);
            heading_index += 1;
        }
        if current.would_pass_cutoff(paragraph.text.split_whitespace().count()) {
            let next_number: usize = current.number + 1;
            current.finish(places.as_mut());
            current = PlaceBuilder::new(&current_heading, next_number);
        }
        current.add_paragraph(paragraph);
    }
    current.finish(places.as_mut());
    return places;
}

/// What:
///     The unit controls of place extraction.
/// Why:
///     They check headings,
///     cuts and word rules on exact Markdown text without building a fixture.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // places.test.ts
/// ```
#[cfg(test)]
#[path = "places_tests.rs"]
mod tests;

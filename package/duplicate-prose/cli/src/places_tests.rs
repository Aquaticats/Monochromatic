//! What:
//!     Unit controls for cutting one Markdown document into places.
//! Why:
//!     They name headings,
//!     paragraph minimums,
//!     word cuts and source edges without a fixture folder,
//!     so a wrong grouping or line number fails on the smallest input that shows it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // places.test.ts
//! ```

/// Import the place extractor,
/// record and named settings from the parent module.
/// What:
///     `super::*` brings `places_of_markdown`,
/// `Place`,
/// `MINIMUM_PLACE_PARAGRAPH_WORDS`,
/// `PLACE_CUTOFF_WORDS`,
/// `TOP_HEADING_LINE`,
/// `TOP_HEADING_TITLES` and `MINIMUM_PASSAGE_WORDS` into the test module.
/// Why:
///     These tests call the same extraction and derive every boundary from the named settings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as places from './places.ts';
/// ```
use super::*;

/// What:
///     Builds a fixed count of numbered words.
/// Why:
///     Tests give each paragraph exact word counts without repeating literals or guessing values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function wordsFrom(start: number, count: number): string {
///   return Array.from({ length: count }, (_, index) => `word${start + index}`).join(' ');
/// }
/// ```
fn words_from(
    start: usize,
    count: usize,
) -> String {
    // `start + index` numbers every word once across paragraphs.
    return (start..start + count)
        .map(|index| return format!("word{index}"))
        .collect::<Vec<String>>()
        .join(" ");
}

/// What:
///     Builds enough distinct words for one passage at the default passage minimum.
/// Why:
///     Tests that only care about headings use one paragraph that always passes the 40-word place floor.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function enoughWords(label: string): string {
///   return Array.from({ length: MINIMUM_PASSAGE_WORDS }, (_, index) => `${label}${index}`).join(' ');
/// }
/// ```
fn enough_words(label: &str) -> String {
    // `format!` gives each word a unique suffix so repeated paragraphs stay distinct.
    return (0..MINIMUM_PASSAGE_WORDS)
        .map(|index| return format!("{label}{index}"))
        .collect::<Vec<String>>()
        .join(" ");
}

/// What:
///     Checks that a heading with only short paragraphs makes no place.
/// Why:
///     Paragraphs under the 12-word place minimum never join a place,
///     even when many of them together would pass the 40-word place floor.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a heading with short paragraphs only makes no place', () => {
///   expect(placesOfMarkdown(source)).toEqual([]);
/// });
/// ```
#[test]
fn a_heading_with_short_paragraphs_only_makes_no_place() {
    let short: String = words_from(0, MINIMUM_PLACE_PARAGRAPH_WORDS - 1);
    let paragraph_count: usize = MINIMUM_PASSAGE_WORDS / (MINIMUM_PLACE_PARAGRAPH_WORDS - 1) + 1;
    // A string built piece by piece keeps the heading and enough short paragraphs to pass the place floor if accepted.
    let mut source: String = format!("# Short\n\n");
    for _ in 0..paragraph_count {
        source.push_str(short.as_str());
        source.push_str("\n\n");
    }
    assert!(places_of_markdown(source.as_str()).is_empty());
}

/// What:
///     Checks that text before the first heading becomes a place headed `(top)` at line 0.
/// Why:
///     The method names the place above the first heading and its line zero explicitly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('text before the first heading is a top place', () => { ... });
/// ```
#[test]
fn text_before_the_first_heading_is_a_top_place() {
    let top_text: String = words_from(0, MINIMUM_PASSAGE_WORDS);
    let later_text: String = words_from(MINIMUM_PASSAGE_WORDS, MINIMUM_PASSAGE_WORDS);
    // Lines 1, 3 and 5 hold the top paragraph, the heading and the later paragraph.
    let source: String = format!("{top_text}\n\n# Later\n\n{later_text}\n");
    let places: Vec<Place> = places_of_markdown(source.as_str());
    assert_eq!(places.len(), 2);
    assert_eq!(places[0].heading_line, TOP_HEADING_LINE);
    assert_eq!(places[0].titles, TOP_HEADING_TITLES);
    assert_eq!(places[0].number, 0);
    assert_eq!(places[0].text, top_text);
    assert_eq!(places[0].word_count, MINIMUM_PASSAGE_WORDS);
    assert_eq!(places[0].paragraph_first_lines, vec![1]);
    assert_eq!(places[1].heading_line, 3);
    assert_eq!(places[1].titles, "Later");
    assert_eq!(places[1].number, 0);
    assert_eq!(places[1].text, later_text);
    assert_eq!(places[1].word_count, MINIMUM_PASSAGE_WORDS);
    assert_eq!(places[1].paragraph_first_lines, vec![5]);
}

/// What:
///     Checks that nested headings keep their full title path.
/// Why:
///     A place under a deep heading needs the outer titles and drops siblings that a lower level replaced.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('nested headings keep their title paths', () => { ... });
/// ```
#[test]
fn nested_headings_keep_their_title_paths() {
    let text: String = enough_words("nested");
    // The headings at lines 1, 5, 9, 13 and 17 nest, deepen, return to a sibling and start a new top section.
    let source: String = format!(
        "# Outer\n\n{text}\n\n## Inner\n\n{text}\n\n### Deep\n\n{text}\n\n## Sibling\n\n{text}\n\n# Other\n\n{text}\n"
    );
    let places: Vec<Place> = places_of_markdown(source.as_str());
    assert_eq!(places.len(), 5);
    let mut titles: Vec<&str> = Vec::new();
    for place in places.iter() {
        titles.push(place.titles.as_str());
    }
    assert_eq!(
        titles,
        vec![
            "Outer",
            "Outer > Inner",
            "Outer > Inner > Deep",
            "Outer > Sibling",
            "Other",
        ]
    );
    let mut heading_lines: Vec<usize> = Vec::new();
    for place in places.iter() {
        heading_lines.push(place.heading_line);
    }
    assert_eq!(heading_lines, vec![1, 5, 9, 13, 17]);
}

/// What:
///     Checks that a `#` line inside a code fence is no heading.
/// Why:
///     Headings must come from the same Markdown parser as passages,
///     so command examples in fences cannot split a place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a hash inside a code fence is no heading', () => { ... });
/// ```
#[test]
fn a_hash_inside_a_code_fence_is_no_heading() {
    let before: String = words_from(0, MINIMUM_PASSAGE_WORDS);
    let code: String = words_from(100, MINIMUM_PASSAGE_WORDS);
    let after: String = words_from(200, MINIMUM_PASSAGE_WORDS);
    // Lines 1, 3 and 10 hold the heading, the first paragraph and the paragraph after the fence.
    let source: String = format!("# Real\n\n{before}\n\n```sh\n# Fake\n{code}\n```\n\n{after}\n");
    let places: Vec<Place> = places_of_markdown(source.as_str());
    assert_eq!(places.len(), 1);
    assert_eq!(places[0].heading_line, 1);
    assert_eq!(places[0].titles, "Real");
    assert_eq!(places[0].text, format!("{before}\n{after}"));
    assert_eq!(places[0].word_count, MINIMUM_PASSAGE_WORDS * 2);
    assert_eq!(places[0].paragraph_first_lines, vec![3, 10]);
}

/// What:
///     Checks that a place ends before a paragraph once the place has text past 400 words.
/// Why:
///     The cut must land between paragraphs,
///     number the next place from 0 upward,
///     and leave exactly 400 words in the current place when the next paragraph would cross the cutoff.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('the cut at 400 words makes numbered places below one heading', () => { ... });
/// ```
#[test]
fn the_cut_at_the_place_cutoff_makes_numbered_places_below_one_heading() {
    let paragraph_words: usize = PLACE_CUTOFF_WORDS / 4;
    let first_place_paragraphs: usize = PLACE_CUTOFF_WORDS / paragraph_words + 1;
    let second_place_paragraphs: usize = 2;
    let total_paragraphs: usize = first_place_paragraphs + second_place_paragraphs;
    let mut paragraphs: Vec<String> = Vec::new();
    for index in 0..total_paragraphs {
        paragraphs.push(words_from(index * paragraph_words, paragraph_words));
    }
    // The heading at line 1 is followed by blank lines between paragraphs starting at line 3.
    let mut source: String = String::from("# Cut\n\n");
    for paragraph in paragraphs.iter() {
        source.push_str(paragraph.as_str());
        source.push_str("\n\n");
    }
    let places: Vec<Place> = places_of_markdown(source.as_str());
    assert_eq!(places.len(), 2);
    let mut expected_first_lines: Vec<usize> = Vec::new();
    let mut line: usize = 3;
    for _ in 0..first_place_paragraphs {
        expected_first_lines.push(line);
        line += 2;
    }
    assert_eq!(places[0].heading_line, 1);
    assert_eq!(places[0].titles, "Cut");
    assert_eq!(places[0].number, 0);
    assert_eq!(
        places[0].text,
        paragraphs[0..first_place_paragraphs].join("\n")
    );
    assert_eq!(
        places[0].word_count,
        paragraph_words * first_place_paragraphs
    );
    assert_eq!(places[0].paragraph_first_lines, expected_first_lines);
    let mut second_first_lines: Vec<usize> = Vec::new();
    for _ in 0..second_place_paragraphs {
        second_first_lines.push(line);
        line += 2;
    }
    assert_eq!(places[1].heading_line, 1);
    assert_eq!(places[1].titles, "Cut");
    assert_eq!(places[1].number, 1);
    assert_eq!(
        places[1].text,
        paragraphs[first_place_paragraphs..].join("\n")
    );
    assert_eq!(
        places[1].word_count,
        paragraph_words * second_place_paragraphs
    );
    assert_eq!(places[1].paragraph_first_lines, second_first_lines);
}

/// What:
///     Checks that one paragraph longer than the cutoff stays whole in a single place.
/// Why:
///     The cut falls only before a paragraph,
///     so a single long paragraph must not be split or dropped.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('one paragraph over 400 words stays whole', () => { ... });
/// ```
#[test]
fn one_paragraph_over_the_cutoff_stays_whole() {
    let long_word_count: usize = PLACE_CUTOFF_WORDS + MINIMUM_PLACE_PARAGRAPH_WORDS;
    let long_text: String = words_from(0, long_word_count);
    // Line 1 is the heading and line 3 holds the whole long paragraph.
    let source: String = format!("# Long\n\n{long_text}\n");
    let places: Vec<Place> = places_of_markdown(source.as_str());
    assert_eq!(places.len(), 1);
    assert_eq!(places[0].titles, "Long");
    assert_eq!(places[0].text, long_text);
    assert_eq!(places[0].word_count, long_word_count);
    assert_eq!(places[0].paragraph_first_lines, vec![3]);
}

/// What:
///     Checks that a place of 39 words is dropped and a place of 40 words is kept.
/// Why:
///     The place floor is one named setting and both sides of it must be exact.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a place of 39 words is dropped and one of 40 is kept', () => { ... });
/// ```
#[test]
fn a_place_of_39_words_is_dropped_and_one_of_40_is_kept() {
    let half: usize = MINIMUM_PASSAGE_WORDS / 2;
    let under_second_words: usize = MINIMUM_PASSAGE_WORDS - 1 - half;
    let under_first: String = words_from(0, half);
    let under_second: String = words_from(half, under_second_words);
    let at_first: String = words_from(0, half);
    let at_second: String = words_from(half, half);
    // Lines 1, 3, 5, 7, 9 and 11 hold the two headings and their two paragraphs each.
    let source: String = format!(
        "# Under\n\n{under_first}\n\n{under_second}\n\n# At\n\n{at_first}\n\n{at_second}\n"
    );
    let places: Vec<Place> = places_of_markdown(source.as_str());
    assert_eq!(places.len(), 1);
    assert_eq!(places[0].heading_line, 7);
    assert_eq!(places[0].titles, "At");
    assert_eq!(places[0].number, 0);
    assert_eq!(places[0].text, format!("{at_first}\n{at_second}"));
    assert_eq!(places[0].word_count, MINIMUM_PASSAGE_WORDS);
    assert_eq!(places[0].paragraph_first_lines, vec![9, 11]);
}

/// What:
///     Checks both sides of the 12-word paragraph minimum.
/// Why:
///     A paragraph of 11 words is left out,
///     while a paragraph of 12 words joins the place and lets two paragraphs reach the 40-word floor.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('paragraphs under the place minimum are left out', () => { ... });
/// ```
#[test]
fn paragraphs_under_the_place_minimum_are_left_out() {
    let under_minimum: String = words_from(0, MINIMUM_PLACE_PARAGRAPH_WORDS - 1);
    let remainder_for_under: String = words_from(
        MINIMUM_PLACE_PARAGRAPH_WORDS - 1,
        MINIMUM_PASSAGE_WORDS - (MINIMUM_PLACE_PARAGRAPH_WORDS - 1),
    );
    let at_minimum: String = words_from(0, MINIMUM_PLACE_PARAGRAPH_WORDS);
    let remainder_for_at: String = words_from(
        MINIMUM_PLACE_PARAGRAPH_WORDS,
        MINIMUM_PASSAGE_WORDS - MINIMUM_PLACE_PARAGRAPH_WORDS,
    );
    // Lines 1, 3, 5, 7, 9 and 11 hold the two headings and their two paragraphs each.
    let source: String = format!(
        "# Eleven\n\n{under_minimum}\n\n{remainder_for_under}\n\n# Twelve\n\n{at_minimum}\n\n{remainder_for_at}\n"
    );
    let places: Vec<Place> = places_of_markdown(source.as_str());
    assert_eq!(places.len(), 1);
    assert_eq!(places[0].titles, "Twelve");
    assert_eq!(places[0].text, format!("{at_minimum}\n{remainder_for_at}"));
    assert_eq!(places[0].word_count, MINIMUM_PASSAGE_WORDS);
    assert_eq!(places[0].paragraph_first_lines, vec![9, 11]);
}

/// What:
///     Checks that CRLF line endings keep the heading line and paragraph lines.
/// Why:
///     Checkouts on other systems may keep CRLF endings and the parser reports byte ranges into that text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('CRLF line endings keep heading and paragraph lines', () => { ... });
/// ```
#[test]
fn crlf_line_endings_keep_heading_and_paragraph_lines() {
    let half: usize = MINIMUM_PASSAGE_WORDS / 2;
    let first: String = words_from(0, half);
    let second: String = words_from(half, MINIMUM_PASSAGE_WORDS - half);
    // Lines 1, 3 and 5 hold the heading and its two paragraphs.
    let source: String = format!("# Heading\r\n\r\n{first}\r\n\r\n{second}\r\n");
    let places: Vec<Place> = places_of_markdown(source.as_str());
    assert_eq!(places.len(), 1);
    assert_eq!(places[0].heading_line, 1);
    assert_eq!(places[0].titles, "Heading");
    assert_eq!(places[0].text, format!("{first}\n{second}"));
    assert_eq!(places[0].word_count, MINIMUM_PASSAGE_WORDS);
    assert_eq!(places[0].paragraph_first_lines, vec![3, 5]);
}

/// What:
///     Checks that letters of more than one byte keep their text and line numbers.
/// Why:
///     Byte offsets and character indices differ in non-ASCII text,
///     and line lookup must still land on the heading and paragraph lines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('multi-byte letters keep their text and line numbers', () => { ... });
/// ```
#[test]
fn multi_byte_letters_keep_their_text_and_line_numbers() {
    let mut words: Vec<String> = vec![
        "naïve".to_string(),
        "café".to_string(),
        "東京".to_string(),
        "اشتیاق".to_string(),
        "🙂".to_string(),
    ];
    while words.len() < MINIMUM_PASSAGE_WORDS {
        words.push(format!("filler{}", words.len()));
    }
    let paragraph: String = words.join(" ");
    // The multi-byte heading on line 1 is followed by the paragraph on line 3.
    let source: String = format!("# Café 東京\n\n{paragraph}\n");
    let places: Vec<Place> = places_of_markdown(source.as_str());
    assert_eq!(places.len(), 1);
    assert_eq!(places[0].heading_line, 1);
    assert_eq!(places[0].titles, "Café 東京");
    assert_eq!(places[0].text, paragraph);
    assert_eq!(places[0].word_count, MINIMUM_PASSAGE_WORDS);
    assert_eq!(places[0].paragraph_first_lines, vec![3]);
}

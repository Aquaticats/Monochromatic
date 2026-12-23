//! What:
//! How the prompt's configured lines are laid out into rows that fit the window.
//! Why:
//! The layout has to keep whole segments in order,
//! put the right-hand group at the right edge,
//! wrap an over-wide segment without cutting it,
//! never drop a segment for a reserved row count,
//! and never make a row wider than the window.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // tests/laying-out-the-lines.test.ts
//! ```

/// Import the ordered map of segment names to their texts and cut settings.
/// What:
/// `BTreeMap` is a sorted map from keys to values;
/// its unordered sibling is `HashMap`,
/// and the borrowed slice of pairs is `&[(K, V)]`.
/// Why:
/// The layout looks up each configured segment name in a map of these settings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const segments: Map<string, SegmentForLayout> = new Map();
/// ```
use std::collections::BTreeMap;

/// Import the width of whole texts.
/// What:
/// `UnicodeWidthStr` adds the column width of each character in a text.
/// Why:
/// The tests check every row against the window by its real column width.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import stringWidth from 'string-width';
/// ```
use unicode_width::UnicodeWidthStr;

/// Import the public layout entry point.
/// What:
/// `lay_out_lines` places configured lines into rows,
/// optionally cutting to reserved rows,
/// and reports the rows needed.
/// Why:
/// Every layout test starts from the same entry point.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { layOutLines } from '@monochromatic-dev/async-prompt/laying_out_the_lines/laying_out_the_prompt';
/// ```
use async_prompt::laying_out_the_lines::laying_out_the_prompt::lay_out_lines;

/// Import the mark a cut leaves behind.
/// What:
/// `ELLIPSIS` is the one-character text `…`.
/// Why:
/// The tests assert no row carries this cut mark.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ELLIPSIS } from '@monochromatic-dev/async-prompt/laying_out_the_lines/what_the_layout_takes_and_gives';
/// ```
use async_prompt::laying_out_the_lines::what_the_layout_takes_and_gives::ELLIPSIS;

/// Import the gap between two segments on one row.
/// What:
/// `SEGMENT_GAP` is the one-space text between two segments.
/// Why:
/// Expected rows and window widths use this constant as the gap.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SEGMENT_GAP } from '@monochromatic-dev/async-prompt/laying_out_the_lines/what_the_layout_takes_and_gives';
/// ```
use async_prompt::laying_out_the_lines::what_the_layout_takes_and_gives::SEGMENT_GAP;

/// Import the answer type a layout returns.
/// What:
/// `LaidOutLines` carries the returned rows and the count of rows the layout needed.
/// Why:
/// The tests read both the rows and the needed row count from it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { LaidOutLines } from '@monochromatic-dev/async-prompt/laying_out_the_lines/what_the_layout_takes_and_gives';
/// ```
use async_prompt::laying_out_the_lines::what_the_layout_takes_and_gives::LaidOutLines;

/// Import the configuration line type.
/// What:
/// `LineOfTheConfiguration` names each line's start and end segments.
/// Why:
/// Every layout test passes these lines to `lay_out_lines`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { LineOfTheConfiguration } from '@monochromatic-dev/async-prompt/laying_out_the_lines/what_the_layout_takes_and_gives';
/// ```
use async_prompt::laying_out_the_lines::what_the_layout_takes_and_gives::LineOfTheConfiguration;

/// Import the segment setting type.
/// What:
/// `SegmentForLayout` holds one segment's text.
/// Why:
/// Tests build the segment map from these values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SegmentForLayout } from '@monochromatic-dev/async-prompt/laying_out_the_lines/what_the_layout_takes_and_gives';
/// ```
use async_prompt::laying_out_the_lines::what_the_layout_takes_and_gives::SegmentForLayout;

/// Import the space normalizer.
/// What:
/// `text_with_spaces_collapsed_to_single` returns owned text with runs of spaces collapsed to one
/// and spaces removed from both ends.
/// Why:
/// The layout calls it on every segment text,
/// and a direct test checks style sequences stay whole.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { textWithSpacesCollapsedToSingle } from '@monochromatic-dev/async-prompt/laying_out_the_lines/visible_width_of_styled_text';
/// ```
use async_prompt::laying_out_the_lines::visible_width_of_styled_text::text_with_spaces_collapsed_to_single;

/// What:
/// Builds a segment setting with an owned copy of `text`.
/// Why:
/// Most tests need the same `Some(String::from(text))` shape of a segment with a value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function textSegment(text: string): SegmentForLayout {
///   return { text };
/// }
/// ```
fn text_segment(text: &str) -> SegmentForLayout {
    // What:
    // `Some(String::from(text))` builds the present variant of `Option` around
    // an owned `String` copied from the borrowed `&str` `text`.
    // Why:
    // `SegmentForLayout.text` is an `Option<String>`, so a valued segment needs `Some`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { text: String(text) };
    // ```
    return SegmentForLayout {
        text: Some(String::from(text)),
    };
}

/// What:
/// Builds a segment setting with no value.
/// Why:
/// The layout must skip a segment whose value is absent without taking a gap or a row.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function valuelessSegment(): SegmentForLayout {
///   return { text: undefined };
/// }
/// ```
fn valueless_segment() -> SegmentForLayout {
    // What:
    // `None` is the absent variant of `Option<String>`.
    // Why:
    // It stands for a segment with no value so the layout can leave it out.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { text: undefined };
    // ```
    return SegmentForLayout {
        text: None,
    };
}

/// What:
/// Builds a segment map from named segment settings.
/// Why:
/// Each test states only the segments it uses and their names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function segmentMap(entries: [string, SegmentForLayout][]): Map<string, SegmentForLayout> {
///   return new Map(entries);
/// }
/// ```
fn segment_map(entries: &[(&str, SegmentForLayout)]) -> BTreeMap<String, SegmentForLayout> {
    // What:
    // `BTreeMap::new()` starts an empty ordered map from segment names to settings.
    // Why:
    // The layout reads segment settings by the names a line lists.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const map: Map<string, SegmentForLayout> = new Map();
    // ```
    let mut map: BTreeMap<String, SegmentForLayout> = BTreeMap::new();
    // What:
    // The loop walks the borrowed name-and-setting entries.
    // Why:
    // Every entry becomes one map entry.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const [name, setting] of entries) map.set(name, setting);
    // ```
    for (name, setting) in entries {
        // What:
        // `String::from(*name)` copies the borrowed text behind the `&str` into an owned `String` key.
        // Why:
        // The map owns its keys and the caller only lends the name text.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const key: string = name;
        // ```
        let key: String = String::from(*name);
        // What:
        // `map.insert(key, setting.clone())` stores an owned key and a copy of the owned setting.
        // `.clone()` duplicates the setting so the test keeps its own entry value.
        // Why:
        // The layout reads the map by value and the test does not need the entry afterwards.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // map.set(key, { ...setting });
        // ```
        map.insert(key, setting.clone());
    }
    // What:
    // `return map;` hands the owned map back explicitly.
    // Why:
    // `lay_out_lines` takes this map by reference.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return map;
    // ```
    return map;
}

/// What:
/// Builds a configured line from borrowed start and end segment names.
/// Why:
/// Tests name segments in plain strings without repeating `String::from` everywhere.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function configLine(start: string[], end: string[]): LineOfTheConfiguration {
///   return { start: [...start], end: [...end] };
/// }
/// ```
fn config_line(
    start: &[&str],
    end: &[&str],
) -> LineOfTheConfiguration {
    // What:
    // `Vec::new()` starts the owned start-name list of this line.
    // Why:
    // A configuration line owns its lists of segment names.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const startNames: string[] = [];
    // ```
    let mut start_names: Vec<String> = Vec::new();
    // What:
    // The loop walks the borrowed start names.
    // Why:
    // Each name is copied into the owned list.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const name of start) startNames.push(name);
    // ```
    for name in start {
        // What:
        // `String::from(*name)` copies the borrowed name into an owned `String`.
        // Why:
        // The line type stores owned names.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // startNames.push(name);
        // ```
        start_names.push(String::from(*name));
    }
    // What:
    // `Vec::new()` starts the owned end-name list.
    // Why:
    // The line holds its end names in their configured order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const endNames: string[] = [];
    // ```
    let mut end_names: Vec<String> = Vec::new();
    // What:
    // The loop walks the borrowed end names.
    // Why:
    // Each end name is copied into that owned list.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const name of end) endNames.push(name);
    // ```
    for name in end {
        // What:
        // `String::from(*name)` copies the borrowed end name into an owned `String`.
        // Why:
        // The line type stores owned end names.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // endNames.push(name);
        // ```
        end_names.push(String::from(*name));
    }
    // What:
    // `return LineOfTheConfiguration { start: start_names, end: end_names };`
    // builds the owned line record and returns it explicitly.
    // Why:
    // The layout tests pass this recorded line to `lay_out_lines`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { start: startNames, end: endNames };
    // ```
    return LineOfTheConfiguration {
        start: start_names,
        end: end_names,
    };
}

/// What:
/// Splits a laid-out row into its non-empty pieces at `SEGMENT_GAP`.
/// Why:
/// The tests check that each segment's whole text stands in one row.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function piecesOf(row: string): string[] {
///   return row.split(SEGMENT_GAP).filter((piece) => piece !== '');
/// }
/// ```
fn pieces_of(row: &str) -> Vec<String> {
    // What:
    // `row.split(SEGMENT_GAP)` splits the borrowed row at every single space;
    // `.filter(|piece| !piece.is_empty())` drops the empty pieces that padding spaces make;
    // `.map(String::from)` copies each borrowed piece into an owned `String`;
    // `.collect()` builds the owned list from the iterator.
    // Why:
    // Comparing these pieces with the configured texts shows whether any segment was split.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return row.split(SEGMENT_GAP).filter((piece) => piece !== '').map(String);
    // ```
    return row
        .split(SEGMENT_GAP)
        .filter(|piece| return !piece.is_empty())
        .map(String::from)
        .collect();
}

/// What:
/// Runs a layout,
/// then checks every row fits the window and returns the answer.
/// Why:
/// Every test here shares the invariant that no row is wider than the window.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function laidOut(lines: LineOfTheConfiguration[], segments: Map<string, SegmentForLayout>, windowWidth: number, reservedRows?: number): LaidOutLines {
///   const answer = layOutLines(lines, segments, windowWidth, reservedRows);
///   for (const row of answer.rows) expect(stringWidth(row)).toBeLessThanOrEqual(windowWidth);
///   return answer;
/// }
/// ```
fn laid_out(
    lines: &[LineOfTheConfiguration],
    segments: &BTreeMap<String, SegmentForLayout>,
    window_width: usize,
    reserved_rows: Option<usize>,
) -> LaidOutLines {
    // What:
    // `lay_out_lines` returns the owned rows and needed row count for the given inputs.
    // Why:
    // Tests judge the answer this public entry point returns.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const answer: LaidOutLines = layOutLines(lines, segments, windowWidth, reservedRows);
    // ```
    let answer: LaidOutLines = lay_out_lines(lines, segments, window_width, reserved_rows);
    // What:
    // The loop walks each borrowed returned row.
    // Why:
    // No row may be wider than the window.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const row of answer.rows) expect(stringWidth(row)).toBeLessThanOrEqual(windowWidth);
    // ```
    for row in &answer.rows {
        // What:
        // `row.width() <= window_width` compares the row's columns with the given window width.
        // Why:
        // A wider row would be hidden or wrapped by the terminal.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // expect(stringWidth(row)).toBeLessThanOrEqual(windowWidth);
        // ```
        assert!(
            row.width() <= window_width,
            "row {row:?} is wider than window {window_width}"
        );
    }
    // What:
    // `return answer;` hands the checked answer back explicitly.
    // Why:
    // The test reads the rows and row count from it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return answer;
    // ```
    return answer;
}

/// What:
/// Checks that a right-aligned row ends at the window's right edge.
/// Why:
/// The end group must sit at the right edge of its row.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function assertRightEdge(row: string, windowWidth: number, lastPiece: string): void {
///   expect(row.endsWith(lastPiece)).toBe(true);
///   expect(stringWidth(row)).toBe(windowWidth);
/// }
/// ```
fn assert_right_edge(
    row: &str,
    window_width: usize,
    last_piece: &str,
) {
    // What:
    // `row.ends_with(last_piece)` asks whether the borrowed row ends with the end group's last text.
    // Why:
    // The right-hand group's last segment must sit at the row's right end.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(row.endsWith(lastPiece)).toBe(true);
    // ```
    assert!(
        row.ends_with(last_piece),
        "row {row:?} must end with {last_piece:?}"
    );
    // What:
    // `row.width() == window_width` checks that the row reaches the window's right edge.
    // Why:
    // Padding the end group to the right edge makes the row exactly as wide as the window.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(stringWidth(row)).toBe(windowWidth);
    // ```
    assert_eq!(
        row.width(),
        window_width,
        "row {row:?} must reach the right edge of window {window_width}"
    );
}

/// What:
/// A segment wider than the window wraps across rows at its edge without a cut mark.
/// Why:
/// The owner ruled that a narrow window never hides any segment text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a wide segment wraps across rows without cutting', () => { ... });
/// ```
#[test]
fn a_segment_wider_than_the_window_wraps_across_rows_without_cutting() {
    let text: &str = "abcdefghij";
    let window_width: usize = 4;
    let lines: [LineOfTheConfiguration; 1] = [config_line(&["wide"], &[])];
    let segments: BTreeMap<String, SegmentForLayout> =
        segment_map(&[("wide", text_segment(text))]);
    let answer: LaidOutLines = laid_out(&lines, &segments, window_width, None);
    assert_eq!(answer.rows, ["abcd", "efgh", "ij"]);
    assert_eq!(answer.needed_rows, answer.rows.len());
    assert!(!answer.rows.iter().any(|row| return row.contains(ELLIPSIS)));
    assert_eq!(answer.rows.concat(), text);
}

/// What:
/// An end segment wider than the window wraps across right-aligned rows without a cut mark.
/// Why:
/// The right-hand group also never hides text when a single segment is wider than the window.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a wide end segment wraps across right-aligned rows', () => { ... });
/// ```
#[test]
fn a_wide_end_segment_wraps_across_right_aligned_rows() {
    let text: &str = "abcdefghij";
    let window_width: usize = 4;
    let lines: [LineOfTheConfiguration; 1] = [config_line(&[], &["wide"])];
    let segments: BTreeMap<String, SegmentForLayout> =
        segment_map(&[("wide", text_segment(text))]);
    let answer: LaidOutLines = laid_out(&lines, &segments, window_width, None);
    assert_eq!(answer.rows, ["abcd", "efgh", "  ij"]);
    assert_eq!(answer.needed_rows, answer.rows.len());
    assert!(!answer.rows.iter().any(|row| return row.contains(ELLIPSIS)));
    let joined: String = answer
        .rows
        .iter()
        .map(|row| return row.trim_start_matches(' '))
        .collect();
    assert_eq!(joined, text);
}

/// What:
/// Wrapping never splits a wide character or takes half of one.
/// Why:
/// A Chinese character takes two columns,
/// and keeping it whole preserves the visible text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a wide character stays whole when wrapping', () => { ... });
/// ```
#[test]
fn a_wide_character_stays_whole_when_wrapping() {
    let lines: [LineOfTheConfiguration; 1] = [config_line(&["wide"], &[])];
    for (text, window_width, expected) in [
        ("你b", 2, vec!["你", "b"]),
        ("a你", 2, vec!["a", "你"]),
        ("ab你", 2, vec!["ab", "你"]),
        ("你", 1, vec!["你"]),
    ] {
        let segments: BTreeMap<String, SegmentForLayout> =
            segment_map(&[("wide", text_segment(text))]);
        let answer: LaidOutLines = lay_out_lines(&lines, &segments, window_width, None);
        assert_eq!(answer.rows, expected, "text {text:?} at width {window_width}");
        assert!(!answer.rows.iter().any(|row| return row.contains(ELLIPSIS)));
        assert_eq!(answer.rows.concat(), text);
    }
}

/// What:
/// A zero-width accent stays beside its base letter when wrapping.
/// Why:
/// Counting characters instead of columns could split a composed letter across rows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a zero-width accent stays beside its letter when wrapping', () => { ... });
/// ```
#[test]
fn a_zero_width_accent_stays_beside_its_letter_when_wrapping() {
    let accented: &str = "e\u{301}";
    let text: String = format!("{accented}f");
    let lines: [LineOfTheConfiguration; 1] = [config_line(&["accent"], &[])];
    let segments: BTreeMap<String, SegmentForLayout> = segment_map(&[(
        "accent",
        text_segment(text.as_str()),
    )]);
    let answer: LaidOutLines = laid_out(&lines, &segments, 1, None);
    assert_eq!(answer.rows.len(), 2);
    assert_eq!(answer.rows[0], accented);
    assert_eq!(answer.rows[1], "f");
    assert!(!answer.rows.iter().any(|row| return row.contains(ELLIPSIS)));
}

/// What:
/// A styled segment wraps with each row carrying its style and a closing reset.
/// Why:
/// Direct painting and shell redraws need each row to carry the same colour without leaking it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a styled segment wraps with each row styled and closed', () => { ... });
/// ```
#[test]
fn a_styled_segment_wraps_with_each_row_styled_and_closed() {
    use async_prompt::laying_out_the_lines::visible_width_of_styled_text::wrap_styled_text;
    let text: &str = "\u{1b}[31mabcd\u{1b}[0m";
    let rows: Vec<String> = wrap_styled_text(text, 2);
    assert_eq!(
        rows,
        [
            String::from("\u{1b}[31mab\u{1b}[0m"),
            String::from("\u{1b}[31mcd\u{1b}[0m"),
        ]
    );
    assert!(!rows.iter().any(|row| return row.contains(ELLIPSIS)));
}

/// What:
/// Two start segments share one row with one gap between them.
/// Why:
/// The gap is a column and whole segments sit in configuration order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('start segments share a row with a gap', () => { ... });
/// ```
#[test]
fn start_segments_share_a_row_with_a_gap() {
    let lines: [LineOfTheConfiguration; 1] = [config_line(&["a", "b"], &[])];
    let segments: BTreeMap<String, SegmentForLayout> = segment_map(&[
        ("a", text_segment("alpha")),
        ("b", text_segment("beta")),
    ]);
    let window_width: usize = "alpha".width() + SEGMENT_GAP.width() + "beta".width();
    let answer: LaidOutLines = laid_out(&lines, &segments, window_width, None);
    assert_eq!(answer.rows, [format!("alpha{SEGMENT_GAP}beta")]);
    assert_eq!(answer.needed_rows, answer.rows.len());
}

/// What:
/// Runs of spaces collapse to one space in each segment,
/// and a row starts and ends with no space.
/// Why:
/// Starship formats end with a trailing space and one symbol carries two,
/// so each segment keeps one space between neighbours and none at a row's edge.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('runs of spaces collapse to one and rows end with no trailing space', () => { ... });
/// ```
#[test]
fn runs_of_spaces_collapse_to_one_and_rows_end_with_no_trailing_space() {
    let lines: [LineOfTheConfiguration; 1] = [config_line(&["folder", "branch", "status"], &[])];
    let segments: BTreeMap<String, SegmentForLayout> = segment_map(&[
        ("folder", text_segment("~/Monochromatic  ")),
        ("branch", text_segment("  on   main  ")),
        ("status", text_segment("[$?]   ")),
    ]);
    let expected: String = String::from("~/Monochromatic on  main [$?]");
    let window_width: usize = expected.width() + SEGMENT_GAP.width();
    let answer: LaidOutLines = laid_out(&lines, &segments, window_width, None);
    assert_eq!(answer.rows, [expected]);
}

/// What:
/// An end segment's trailing space is removed so the group touches the window's right edge.
/// Why:
/// The clock's format ends with a space,
/// and a row at the right edge must not stop one column short.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('an end segment with a trailing space touches the right edge', () => { ... });
/// ```
#[test]
fn an_end_segment_with_a_trailing_space_touches_the_right_edge() {
    let lines: [LineOfTheConfiguration; 1] = [config_line(&["folder"], &["clock"])];
    let segments: BTreeMap<String, SegmentForLayout> = segment_map(&[
        ("folder", text_segment("work ")),
        ("clock", text_segment("14:57:05 ")),
    ]);
    let expected: String = format!("work{SEGMENT_GAP}14:57:05");
    let window_width: usize = expected.width();
    let answer: LaidOutLines = laid_out(&lines, &segments, window_width, None);
    assert_eq!(answer.rows.len(), 1);
    let row: &str = answer.rows[0].as_str();
    assert_eq!(row, expected);
    assert_right_edge(row, window_width, "14:57:05");
}

/// What:
/// The last row ends with the one space after the character segment,
/// while every other row still ends with no trailing space.
/// Why:
/// Starship's character format ends with a space before typed text,
/// and the clock still touches the right edge.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('the character row keeps the space before typed text', () => { ... });
/// ```
#[test]
fn the_character_row_keeps_the_space_before_typed_text() {
    // `lines` places the clock at the right edge of the first row and the prompt character last on the second.
    let lines: [LineOfTheConfiguration; 2] = [
        config_line(&["folder"], &["clock"]),
        config_line(&["shell", "character"], &[]),
    ];
    // `segments` gives every segment its Starship trailing space so normalization is exercised.
    let segments: BTreeMap<String, SegmentForLayout> = segment_map(&[
        ("folder", text_segment("work ")),
        ("clock", text_segment("15:24:42 ")),
        ("shell", text_segment("ba ")),
        ("character", text_segment("❯ ")),
    ]);
    // What:
    // `window_width` is one column wider than the first row's content and clock, so the clock sits at the edge.
    // `usize` matches `visible_width` (siblings: `u32`, `u64`).
    // Why:
    // The width proves the clock touches the right edge while the character row keeps its trailing space.
    let window_width: usize = "work".width()
        + SEGMENT_GAP.width()
        + "15:24:42".width()
        + SEGMENT_GAP.width();
    // `answer` lays out both configured lines without a cut limit.
    let answer: LaidOutLines = laid_out(&lines, &segments, window_width, None);
    assert_eq!(answer.rows.len(), 2, "two configured lines make two rows");
    // `clock_row` is the first row, which ends with the clock.
    let clock_row: &str = answer.rows[0].as_str();
    assert_right_edge(clock_row, window_width, "15:24:42");
    assert!(
        !clock_row.ends_with(' '),
        "the clock row must end with no trailing space: {clock_row:?}"
    );
    // What:
    // `expected_character_row` is the one-space gap between shell and character plus the trailing character space.
    // `String` is owned text (sibling: `&str`, borrowed).
    // Why:
    // The prompt row must leave exactly one space before typed text.
    let expected_character_row: String = format!("ba{SEGMENT_GAP}❯{SEGMENT_GAP}");
    assert_eq!(
        answer.rows[1], expected_character_row,
        "the character row must end with one space after the prompt character"
    );
}

/// What:
/// Collapsing spaces keeps every SGR style sequence around the characters that stay.
/// Why:
/// Styled segment text carries escape bytes between spaces and content,
/// and a normalized row must keep its styling whole.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('collapsing spaces keeps style sequences whole', () => { ... });
/// ```
#[test]
fn collapsing_spaces_keeps_style_sequences_whole() {
    let styled: &str = "\u{1b}[1;34m☁️  b*(x25)m\u{1b}[0m ";
    assert_eq!(
        text_with_spaces_collapsed_to_single(styled),
        "\u{1b}[1;34m☁️ b*(x25)m\u{1b}[0m"
    );
    let trailing_space_in_style: &str = "via \u{1b}[1;31m🥟 v1.5.0 \u{1b}[0m";
    assert_eq!(
        text_with_spaces_collapsed_to_single(trailing_space_in_style),
        "via \u{1b}[1;31m🥟 v1.5.0\u{1b}[0m"
    );
}

/// What:
/// A start segment that does not fit the current row begins a new row whole.
/// Why:
/// The terminal hides text past its edge,
/// so whole segments flow onto further rows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a start segment that does not fit starts a new row', () => { ... });
/// ```
#[test]
fn a_start_segment_that_does_not_fit_starts_a_new_row() {
    let lines: [LineOfTheConfiguration; 1] = [config_line(&["a", "b"], &[])];
    let segments: BTreeMap<String, SegmentForLayout> = segment_map(&[
        ("a", text_segment("aaaa")),
        ("b", text_segment("bbbb")),
    ]);
    let window_width: usize = "aaaa".width() + "bbbb".width();
    let answer: LaidOutLines = laid_out(&lines, &segments, window_width, None);
    assert_eq!(answer.rows, ["aaaa", "bbbb"]);
    assert_eq!(answer.needed_rows, answer.rows.len());
}

/// What:
/// End segments sit at the right edge of the last start row,
/// in order,
/// with a gap from the start.
/// Why:
/// The right-hand group belongs at the right edge and stays whole.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('end segments sit at the right edge of the last start row', () => { ... });
/// ```
#[test]
fn end_segments_sit_at_the_right_edge_of_the_last_start_row() {
    let lines: [LineOfTheConfiguration; 1] = [config_line(&["left"], &["first", "last"])];
    let segments: BTreeMap<String, SegmentForLayout> = segment_map(&[
        ("left", text_segment("left")),
        ("first", text_segment("12")),
        ("last", text_segment("34")),
    ]);
    let end_width: usize = "12".width() + SEGMENT_GAP.width() + "34".width();
    let window_width: usize =
        "left".width() + SEGMENT_GAP.width() + end_width + SEGMENT_GAP.width();
    let answer: LaidOutLines = laid_out(&lines, &segments, window_width, None);
    assert_eq!(answer.rows.len(), 1);
    let row: &str = answer.rows[0].as_str();
    assert!(row.starts_with("left"), "{row:?}");
    assert_right_edge(row, window_width, "34");
    assert_eq!(
        pieces_of(row),
        [String::from("left"), String::from("12"), String::from("34")]
    );
}

/// What:
/// An end group that does not fit the last start row gets right-aligned rows of its own.
/// Why:
/// Whole end segments flow onto further rows rather than splitting or widening a row.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('an end group that cannot join the last row gets its own right-aligned row', () => { ... });
/// ```
#[test]
fn an_end_group_that_cannot_join_the_last_row_gets_its_own_right_aligned_row() {
    let lines: [LineOfTheConfiguration; 1] = [config_line(&["full"], &["clock"])];
    let segments: BTreeMap<String, SegmentForLayout> = segment_map(&[
        ("full", text_segment("filled")),
        ("clock", text_segment("12:34")),
    ]);
    let window_width: usize = "filled".width();
    let answer: LaidOutLines = laid_out(&lines, &segments, window_width, None);
    let expected_rows: usize = lines[0].start.len() + lines[0].end.len();
    assert_eq!(answer.rows.len(), expected_rows);
    assert_eq!(answer.rows[0], "filled");
    let end_row: &str = answer.rows[1].as_str();
    assert_right_edge(end_row, window_width, "12:34");
    assert_eq!(pieces_of(end_row), [String::from("12:34")]);
}

/// What:
/// An end group wider than the window flows whole end segments onto right-aligned rows.
/// Why:
/// Every row fits the window while the end group keeps its order at the right edge.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('an end group wider than the window flows onto right-aligned rows', () => { ... });
/// ```
#[test]
fn an_end_group_wider_than_the_window_flows_onto_right_aligned_rows() {
    let lines: [LineOfTheConfiguration; 1] = [config_line(&[], &["one", "two", "three"])];
    let segments: BTreeMap<String, SegmentForLayout> = segment_map(&[
        ("one", text_segment("aa")),
        ("two", text_segment("bb")),
        ("three", text_segment("cc")),
    ]);
    let window_width: usize = "aa".width() + SEGMENT_GAP.width() + "bb".width();
    let answer: LaidOutLines = laid_out(&lines, &segments, window_width, None);
    let per_row: usize =
        (window_width + SEGMENT_GAP.width()) / ("aa".width() + SEGMENT_GAP.width());
    let expected_rows: usize = (lines[0].end.len() + per_row - 1) / per_row;
    assert_eq!(answer.rows.len(), expected_rows);
    let first: &str = answer.rows[0].as_str();
    let last: &str = answer.rows[1].as_str();
    assert_right_edge(first, window_width, "bb");
    assert_right_edge(last, window_width, "cc");
    assert_eq!(pieces_of(first), [String::from("aa"), String::from("bb")]);
    assert_eq!(pieces_of(last), [String::from("cc")]);
}

/// What:
/// A segment with no value,
/// an empty value or a zero-width value takes no room and no gap.
/// Why:
/// A slow segment that has not answered must leave the other segments as they were.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a segment with no value takes no room', () => { ... });
/// ```
#[test]
fn a_segment_with_no_value_takes_no_room() {
    let lines: [LineOfTheConfiguration; 1] = [config_line(
        &["a", "missing", "none", "empty", "accent", "b"],
        &[],
    )];
    let segments: BTreeMap<String, SegmentForLayout> = segment_map(&[
        ("a", text_segment("aa")),
        ("none", valueless_segment()),
        ("empty", text_segment("")),
        ("accent", text_segment("\u{301}")),
        ("b", text_segment("bb")),
    ]);
    let window_width: usize = "aa".width() + SEGMENT_GAP.width() + "bb".width();
    let answer: LaidOutLines = laid_out(&lines, &segments, window_width, None);
    assert_eq!(answer.rows, [format!("aa{SEGMENT_GAP}bb")]);
    let empty_lines: [LineOfTheConfiguration; 1] = [config_line(&["none"], &["missing"])];
    let empty_answer: LaidOutLines = laid_out(&empty_lines, &segments, window_width, None);
    assert!(empty_answer.rows.is_empty());
    assert_eq!(empty_answer.needed_rows, empty_answer.rows.len());
}

/// What:
/// A window with no columns returns no rows and needs no rows.
/// Why:
/// No row may be wider than a zero-column window.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a window with no columns returns no rows', () => { ... });
/// ```
#[test]
fn a_window_with_no_columns_returns_no_rows() {
    let lines: [LineOfTheConfiguration; 1] = [config_line(&["a"], &["b"])];
    let segments: BTreeMap<String, SegmentForLayout> = segment_map(&[
        ("a", text_segment("aa")),
        ("b", text_segment("bb")),
    ]);
    let answer: LaidOutLines = laid_out(&lines, &segments, 0, None);
    assert!(answer.rows.is_empty());
    assert_eq!(answer.needed_rows, answer.rows.len());
}

/// What:
/// A start segment wider than the window wraps across rows and keeps every character.
/// Why:
/// Nothing is hidden just because the display area is too narrow.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a start segment wider than the window wraps across rows', () => { ... });
/// ```
#[test]
fn a_start_segment_wider_than_the_window_wraps_across_rows() {
    let text: &str = "abcdefghij";
    let lines: [LineOfTheConfiguration; 1] = [config_line(&["wide"], &[])];
    let segments: BTreeMap<String, SegmentForLayout> =
        segment_map(&[("wide", text_segment(text))]);
    let answer: LaidOutLines = laid_out(&lines, &segments, 4, None);
    assert_eq!(answer.rows, ["abcd", "efgh", "ij"]);
    assert_eq!(answer.rows.concat(), text);
    assert!(!answer.rows.iter().any(|row| return row.contains(ELLIPSIS)));
}

/// What:
/// Lines appear below one another in configuration order and a line with no valued segment takes no row.
/// Why:
/// The configuration's line order is what a person sees.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('configured lines appear in order and an empty line takes no row', () => { ... });
/// ```
#[test]
fn configured_lines_appear_in_order_and_an_empty_line_takes_no_row() {
    let lines: &[LineOfTheConfiguration] = &[
        config_line(&[], &[]),
        config_line(&["a"], &[]),
        config_line(&["none"], &[]),
        config_line(&["b"], &["c"]),
    ];
    let segments: BTreeMap<String, SegmentForLayout> = segment_map(&[
        ("a", text_segment("first")),
        ("none", valueless_segment()),
        ("b", text_segment("second")),
        ("c", text_segment("end")),
    ]);
    let window_width: usize =
        "second".width() + SEGMENT_GAP.width() + "end".width() + SEGMENT_GAP.width();
    let answer: LaidOutLines = laid_out(lines, &segments, window_width, None);
    let expected_rows: usize = lines[1].start.len() + lines[3].start.len();
    assert_eq!(answer.rows.len(), expected_rows);
    assert_eq!(answer.rows[0], "first");
    let last_row: &str = answer.rows[1].as_str();
    assert!(last_row.starts_with("second"), "{last_row:?}");
    assert_right_edge(last_row, window_width, "end");
}

/// What:
/// A layout that already fits the reserved rows is returned untouched,
/// with no cut mark.
/// Why:
/// The reserved count must only cut a layout that needs more rows than it allows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('reserved rows leave a fitting layout untouched', () => { ... });
/// ```
#[test]
fn reserved_rows_leave_a_fitting_layout_untouched() {
    let lines: [LineOfTheConfiguration; 1] = [config_line(&["a"], &[])];
    let segments: BTreeMap<String, SegmentForLayout> =
        segment_map(&[("a", text_segment("alpha"))]);
    let window_width: usize = "alpha".width() + ELLIPSIS.width();
    let unlimited: LaidOutLines = laid_out(&lines, &segments, window_width, None);
    let exact: LaidOutLines = laid_out(&lines, &segments, window_width, Some(unlimited.rows.len()));
    assert_eq!(unlimited.rows, [String::from("alpha")]);
    assert_eq!(exact.rows, unlimited.rows);
    assert_eq!(exact.needed_rows, unlimited.needed_rows);
}

/// What:
/// A remembered reserved count larger than the content adds blank rows above the content.
/// Why:
/// Bash and PowerShell reserve the remembered count for the next prompt in the folder,
/// and blank rows above the content give a late result room to fill.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('reserved rows beyond the content pad blank rows above', () => { ... });
/// ```
#[test]
fn reserved_rows_beyond_the_content_add_blank_rows_above_it() {
    // `lines` configures one line holding the `a` segment.
    let lines: [LineOfTheConfiguration; 1] = [config_line(&["a"], &[])];
    // `segments` gives `a` the text `alpha`.
    let segments: BTreeMap<String, SegmentForLayout> =
        segment_map(&[("a", text_segment("alpha"))]);
    // `window_width` leaves room for `alpha` and a gap.
    let window_width: usize = "alpha".width() + SEGMENT_GAP.width();
    // `content` is the unpadded layout for this one-row prompt.
    let content: LaidOutLines = laid_out(&lines, &segments, window_width, None);
    // `reserved` remembers two more rows than the content uses.
    let reserved: usize = content.rows.len() + 2;
    // `padded` is the layout asked to reserve those remembered rows.
    let padded: LaidOutLines = laid_out(&lines, &segments, window_width, Some(reserved));
    assert_eq!(
        padded.rows.len(),
        reserved,
        "the layout must return every remembered reserved row"
    );
    assert_eq!(
        padded.needed_rows,
        content.rows.len(),
        "needed rows count the content before blank reserved rows are added"
    );
    // `blank_count` is how many rows the layout adds above its content.
    let blank_count: usize = reserved - content.rows.len();
    for row in &padded.rows[..blank_count] {
        assert!(
            row.is_empty(),
            "a reserved row above the content must be blank, got {row:?}"
        );
    }
    assert_eq!(
        &padded.rows[blank_count..],
        &content.rows[..],
        "the content rows must stay below the blank reserved rows"
    );
}

/// What:
/// A reserved row count never drops a segment or marks a row with `…`.
/// Why:
/// The shell inserts missing rows instead,
/// so the layout always returns every row it needs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a reserved row count never cuts drops or marks rows', () => { ... });
/// ```
#[test]
fn a_reserved_row_count_never_cuts_drops_or_marks_rows() {
    let lines: [LineOfTheConfiguration; 1] = [config_line(&["one", "two", "three"], &[])];
    let segments: BTreeMap<String, SegmentForLayout> = segment_map(&[
        ("one", text_segment("one")),
        ("two", text_segment("two")),
        ("three", text_segment("three")),
    ]);
    let window_width: usize = "one".width();
    let full: LaidOutLines = laid_out(&lines, &segments, window_width, None);
    for reserved in [0, 1, full.rows.len().saturating_sub(1), full.rows.len()] {
        let limited: LaidOutLines =
            laid_out(&lines, &segments, window_width, Some(reserved));
        assert_eq!(limited.rows, full.rows, "reserved {reserved}");
        assert_eq!(limited.needed_rows, full.needed_rows);
        assert!(!limited.rows.iter().any(|row| return row.contains(ELLIPSIS)));
        let all_text: String = limited.rows.concat();
        assert!(all_text.contains("one"), "{all_text:?}");
        assert!(all_text.contains("two"), "{all_text:?}");
        assert!(all_text.contains("three"), "{all_text:?}");
    }
}

/// What:
/// End segments are not dropped when a reserved count is smaller than the full layout.
/// Why:
/// Reserved rows no longer remove segments from the end group either.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('end segments stay when a reserved count is smaller', () => { ... });
/// ```
#[test]
fn end_segments_stay_when_a_reserved_count_is_smaller() {
    let lines: [LineOfTheConfiguration; 1] = [config_line(&["a", "b"], &["end"])];
    let segments: BTreeMap<String, SegmentForLayout> = segment_map(&[
        ("a", text_segment("aaaa")),
        ("b", text_segment("bbbb")),
        ("end", text_segment("dock")),
    ]);
    let window_width: usize = "aaaa".width() + SEGMENT_GAP.width();
    let full: LaidOutLines = laid_out(&lines, &segments, window_width, None);
    let reserved_count: usize = lines[0].start.len();
    let limited: LaidOutLines =
        laid_out(&lines, &segments, window_width, Some(reserved_count));
    assert_eq!(limited.rows, full.rows);
    assert_eq!(limited.needed_rows, full.needed_rows);
    assert!(limited.rows.iter().any(|row| return row.contains("dock")));
    assert!(!limited.rows.iter().any(|row| return row.contains(ELLIPSIS)));
}

/// What:
/// Every tested window width and segment set keeps rows within the window,
/// shows no `…`,
/// and drops no character or segment.
/// Why:
/// The layout rules must hold across many widths and texts,
/// not only the examples above.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('all windows keep every character and no cut mark', () => { ... });
/// ```
#[test]
fn all_windows_keep_every_character_and_no_cut_mark() {
    const PARTS_OF_A_LINE: usize = 2;
    let sets: &[Vec<(String, String)>] = &[
        vec![
            (String::from("folder"), String::from("src")),
            (String::from("branch"), String::from("main")),
            (String::from("clock"), String::from("12:34")),
        ],
        vec![
            (String::from("wide"), String::from("你好")),
            (String::from("accent"), String::from("e\u{301}")),
            (String::from("tail"), String::from("done")),
        ],
        vec![
            (String::from("a"), String::from("aa")),
            (String::from("b"), String::from("bb")),
            (String::from("c"), String::from("cc")),
            (String::from("d"), String::from("dd")),
        ],
    ];
    for (set_index, set) in sets.iter().enumerate() {
        let mut entries: Vec<(&str, SegmentForLayout)> = Vec::new();
        let mut start_names: Vec<&str> = Vec::new();
        let mut end_names: Vec<&str> = Vec::new();
        let mut widest_segment: usize = 0;
        let mut widest_character: usize = 0;
        let mut total_width: usize = 0;
        let half: usize = set.len() / PARTS_OF_A_LINE;
        for (place, (name, text)) in set.iter().enumerate() {
            entries.push((name.as_str(), text_segment(text.as_str())));
            if place < half {
                start_names.push(name.as_str());
            } else {
                end_names.push(name.as_str());
            }
            let piece_width: usize = text.width();
            widest_segment = widest_segment.max(piece_width);
            for character in text.chars() {
                widest_character = widest_character.max(character.to_string().width());
            }
            total_width += piece_width;
            if place > 0 {
                total_width += SEGMENT_GAP.width();
            }
        }
        let segments: BTreeMap<String, SegmentForLayout> = segment_map(entries.as_slice());
        let lines: [LineOfTheConfiguration; 1] =
            [config_line(start_names.as_slice(), end_names.as_slice())];
        let widest_window: usize = total_width + SEGMENT_GAP.width();
        let narrowest_window: usize = 1;
        let expected_non_space: String = set
            .iter()
            .map(|(_, text)| return text.clone())
            .collect::<String>()
            .chars()
            .filter(|character| return !character.is_whitespace())
            .collect();
        for window_width in narrowest_window..=widest_window {
            let answer: LaidOutLines = lay_out_lines(&lines, &segments, window_width, None);
            assert!(
                !answer.rows.is_empty(),
                "set {set_index} at width {window_width}"
            );
            assert_eq!(answer.needed_rows, answer.rows.len());
            assert!(
                !answer.rows.iter().any(|row| return row.contains(ELLIPSIS)),
                "set {set_index} at width {window_width} must show no cut mark: {:?}",
                answer.rows
            );
            if window_width >= widest_character {
                for row in &answer.rows {
                    assert!(
                        row.width() <= window_width,
                        "set {set_index} at width {window_width}: row {row:?} is too wide"
                    );
                }
            }
            let shown_non_space: String = answer
                .rows
                .concat()
                .chars()
                .filter(|character| return !character.is_whitespace())
                .collect();
            assert_eq!(
                shown_non_space, expected_non_space,
                "set {set_index} at width {window_width} must keep every character in order"
            );
            if window_width >= widest_segment {
                let seen: Vec<String> = answer
                    .rows
                    .iter()
                    .flat_map(|row| return pieces_of(row))
                    .collect();
                let expected: Vec<String> =
                    set.iter().map(|(_, text)| return text.clone()).collect();
                assert_eq!(
                    seen, expected,
                    "set {set_index} at width {window_width} must keep whole segments"
                );
            }
            if !end_names.is_empty() && window_width >= widest_segment {
                let last_row: &str = answer.rows.last().expect("at least one row");
                let (_, last_text) = set.last().expect("end set");
                assert_right_edge(last_row, window_width, last_text.as_str());
            }
            if answer.rows.len() > 1 {
                let reserved_count: usize = answer.rows.len() - 1;
                let limited: LaidOutLines =
                    lay_out_lines(&lines, &segments, window_width, Some(reserved_count));
                assert_eq!(limited.rows, answer.rows);
                assert_eq!(limited.needed_rows, answer.needed_rows);
                assert!(!limited.rows.iter().any(|row| return row.contains(ELLIPSIS)));
            }
        }
    }
}

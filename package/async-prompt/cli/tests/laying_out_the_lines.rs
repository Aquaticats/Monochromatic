//! What:
//! How the prompt's configured lines are laid out into rows that fit the window.
//! Why:
//! The layout has to keep whole segments in order,
//! put the right-hand group at the right edge,
//! cut an over-wide segment and a reserved-row layout where the settings say,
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

/// Import the function that cuts a text to the window with the mark.
/// What:
/// `cut_segment` returns a text that fits the window,
/// keeping the end opposite the `CutEnd` it is given and placing `…` at the cut end.
/// Why:
/// The over-wide segment tests call it directly to check both ends.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { cutSegment } from '@monochromatic-dev/async-prompt/laying_out_the_lines/cutting_a_segment';
/// ```
use async_prompt::laying_out_the_lines::cutting_a_segment::cut_segment;

/// Import the function that marks a cut row with the mark.
/// What:
/// `mark_row_cut` returns a row ending with `…`,
/// trimming it only when the mark would not fit.
/// Why:
/// The reserved-row tests call it directly to check both its branches.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { markRowCut } from '@monochromatic-dev/async-prompt/laying_out_the_lines/cutting_a_segment';
/// ```
use async_prompt::laying_out_the_lines::cutting_a_segment::mark_row_cut;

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

/// Import the cut setting type.
/// What:
/// `CutEnd` has the variants `Start` and `End` and names the end a cut removes.
/// Why:
/// Each test sets which end of an over-wide segment is removed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CutEnd } from '@monochromatic-dev/async-prompt/laying_out_the_lines/what_the_layout_takes_and_gives';
/// ```
use async_prompt::laying_out_the_lines::what_the_layout_takes_and_gives::CutEnd;

/// Import the mark a cut leaves behind.
/// What:
/// `ELLIPSIS` is the one-character text `…`.
/// Why:
/// Expected cut rows are built from this constant instead of writing another copy.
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
/// `SegmentForLayout` holds one segment's text and which end its cut removes.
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
/// The layout calls it on every segment text, and a direct test checks style sequences stay whole.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { textWithSpacesCollapsedToSingle } from '@monochromatic-dev/async-prompt/laying_out_the_lines/visible_width_of_styled_text';
/// ```
use async_prompt::laying_out_the_lines::visible_width_of_styled_text::text_with_spaces_collapsed_to_single;

/// What:
/// Builds a segment setting with an owned copy of `text` and the cut end `cut`.
/// Why:
/// Most tests need the same `Some(String::from(text))` shape of a segment with a value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function textSegment(text: string, cut: CutEnd): SegmentForLayout {
///   return { text, cut };
/// }
/// ```
fn text_segment(
    text: &str,
    cut: CutEnd,
) -> SegmentForLayout {
    // What:
    // `Some(String::from(text))` builds the present variant of `Option` around
    // an owned `String` copied from the borrowed `&str` `text`.
    // Why:
    // `SegmentForLayout.text` is an `Option<String>`, so a valued segment needs `Some`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { text: String(text), cut };
    // ```
    return SegmentForLayout {
        text: Some(String::from(text)),
        cut,
    };
}

/// What:
/// Builds a segment setting with no value and the cut end `cut`.
/// Why:
/// The layout must skip a segment whose value is absent without taking a gap or a row.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function valuelessSegment(cut: CutEnd): SegmentForLayout {
///   return { text: undefined, cut };
/// }
/// ```
fn valueless_segment(cut: CutEnd) -> SegmentForLayout {
    // What:
    // `None` is the absent variant of `Option<String>`.
    // Why:
    // It stands for a segment with no value so the layout can leave it out.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { text: undefined, cut };
    // ```
    return SegmentForLayout {
        text: None,
        cut,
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
/// A segment that already fits the window is returned unchanged at either cut end.
/// Why:
/// Cutting must only happen when the whole segment is wider than the window.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a segment that fits is kept whole whatever its cut setting', () => { ... });
/// ```
#[test]
fn a_segment_that_fits_is_kept_whole_whatever_its_cut_setting() {
    for cut in [CutEnd::Start, CutEnd::End] {
        let text: &str = "fitting";
        let window_width: usize = text.width();
        assert_eq!(cut_segment(text, window_width, cut), text);
    }
}

/// What:
/// A segment wider than the window keeps the end opposite its cut setting and marks the cut end.
/// Why:
/// The `cut` setting decides which part of a branch name stays readable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('cutting a wide segment keeps the end opposite its cut setting', () => { ... });
/// ```
#[test]
fn cutting_a_wide_segment_keeps_the_end_the_setting_names() {
    let text: &str = "abcdefghij";
    let kept_text: &str = "abcd";
    let window_width: usize = kept_text.width() + ELLIPSIS.width();
    let keep: usize = kept_text.len();
    let cut_end: String = cut_segment(text, window_width, CutEnd::End);
    let cut_start: String = cut_segment(text, window_width, CutEnd::Start);
    assert_eq!(cut_end, format!("{kept_text}{ELLIPSIS}"));
    assert_eq!(
        cut_start,
        format!("{ELLIPSIS}{}", &text[text.len() - keep..])
    );
    assert_eq!(cut_end.width(), window_width);
    assert_eq!(cut_start.width(), window_width);
}

/// What:
/// A window with no room for a segment or the mark yields no text,
/// and a wide character is never split.
/// Why:
/// A row wider than the window is forbidden and a cut stops at a character boundary.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a narrow window keeps only the mark or nothing and wide characters stay whole', () => { ... });
/// ```
#[test]
fn a_narrow_window_keeps_only_the_mark_or_nothing_and_wide_characters_stay_whole() {
    let text: &str = "你好ab";
    let mark_width: usize = ELLIPSIS.width();
    let only_mark: String = cut_segment(text, mark_width, CutEnd::End);
    assert_eq!(only_mark, ELLIPSIS);
    let empty: String = cut_segment(
        text,
        mark_width.saturating_sub(ELLIPSIS.width()),
        CutEnd::Start,
    );
    assert_eq!(empty, String::new());
    let wide_at_boundary: String = cut_segment("你b", mark_width + 1, CutEnd::End);
    assert_eq!(wide_at_boundary, ELLIPSIS);
    assert!(wide_at_boundary.width() <= mark_width + 1);
    let wide_at_start_cut: String = cut_segment("b你", mark_width + 1, CutEnd::Start);
    assert_eq!(wide_at_start_cut, ELLIPSIS);
    assert!(wide_at_start_cut.width() <= mark_width + 1);
}

/// What:
/// An accent of its own takes no column and stays with its letter in a cut.
/// Why:
/// Counting characters instead of columns would cut inside a composed letter.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a zero-width accent stays beside its letter through a cut', () => { ... });
/// ```
#[test]
fn a_zero_width_accent_stays_beside_its_letter_through_a_cut() {
    let accented: &str = "e\u{301}";
    let tail: &str = "aaaa";
    let text: String = format!("{accented}{tail}");
    let kept_text: &str = "aa";
    let window_width: usize = accented.width() + kept_text.width() + ELLIPSIS.width();
    let cut_start: String = cut_segment(text.as_str(), window_width, CutEnd::Start);
    let kept: usize = window_width - ELLIPSIS.width();
    assert_eq!(
        cut_start,
        format!("{ELLIPSIS}{}", &text[text.len() - kept..])
    );
    assert!(cut_start.width() <= window_width);
    let cut_end: String = cut_segment(text.as_str(), window_width, CutEnd::End);
    assert!(cut_end.starts_with(accented), "{cut_end:?}");
    assert!(cut_end.width() <= window_width);
    let ending: String = format!("{tail}{accented}");
    let suffix_cut: String = cut_segment(ending.as_str(), window_width, CutEnd::Start);
    assert!(suffix_cut.ends_with(accented), "{suffix_cut:?}");
    assert!(suffix_cut.width() <= window_width);
    // A control character returns no width from `UnicodeWidthChar`;
    // production text is already made safe, so this only exercises that branch.
    let control_led: String = format!("\u{7}{tail}");
    let control_cut_end: String = cut_segment(control_led.as_str(), window_width, CutEnd::End);
    assert!(control_cut_end.starts_with('\u{7}'), "{control_cut_end:?}");
    assert!(control_cut_end.ends_with(ELLIPSIS), "{control_cut_end:?}");
    let control_tailed: String = format!("{tail}\u{7}");
    let control_cut_start: String =
        cut_segment(control_tailed.as_str(), window_width, CutEnd::Start);
    assert!(
        control_cut_start.ends_with('\u{7}'),
        "{control_cut_start:?}"
    );
    assert!(control_cut_start.starts_with(ELLIPSIS), "{control_cut_start:?}");
}

/// What:
/// A row marked as cut ends with the mark when it has room,
/// and is shortened when it does not.
/// Why:
/// The last reserved row shows that later segments were left out without passing the window.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('marking a cut row appends the mark or shortens the row to fit it', () => { ... });
/// ```
#[test]
fn marking_a_cut_row_appends_the_mark_or_shortens_the_row_to_fit_it() {
    let row: &str = "short";
    let roomy_window: usize = row.width() + ELLIPSIS.width();
    assert_eq!(mark_row_cut(row, roomy_window), format!("{row}{ELLIPSIS}"));
    let tight_window: usize = row.width();
    let keep: usize = tight_window - ELLIPSIS.width();
    assert_eq!(
        mark_row_cut(row, tight_window),
        format!("{}{ELLIPSIS}", &row[..keep])
    );
    assert_eq!(
        mark_row_cut(row, ELLIPSIS.width().saturating_sub(ELLIPSIS.width())),
        String::new()
    );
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
        ("a", text_segment("alpha", CutEnd::End)),
        ("b", text_segment("beta", CutEnd::End)),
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
        ("folder", text_segment("~/Monochromatic  ", CutEnd::End)),
        ("branch", text_segment("  on   main  ", CutEnd::End)),
        ("status", text_segment("[$?]   ", CutEnd::End)),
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
        ("folder", text_segment("work ", CutEnd::End)),
        ("clock", text_segment("14:57:05 ", CutEnd::End)),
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
        ("a", text_segment("aaaa", CutEnd::End)),
        ("b", text_segment("bbbb", CutEnd::End)),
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
        ("left", text_segment("left", CutEnd::End)),
        ("first", text_segment("12", CutEnd::End)),
        ("last", text_segment("34", CutEnd::End)),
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
        ("full", text_segment("filled", CutEnd::End)),
        ("clock", text_segment("12:34", CutEnd::End)),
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
        ("one", text_segment("aa", CutEnd::End)),
        ("two", text_segment("bb", CutEnd::End)),
        ("three", text_segment("cc", CutEnd::End)),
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
        ("a", text_segment("aa", CutEnd::End)),
        ("none", valueless_segment(CutEnd::End)),
        ("empty", text_segment("", CutEnd::End)),
        ("accent", text_segment("\u{301}", CutEnd::End)),
        ("b", text_segment("bb", CutEnd::End)),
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
        ("a", text_segment("aa", CutEnd::End)),
        ("b", text_segment("bb", CutEnd::End)),
    ]);
    let answer: LaidOutLines = laid_out(&lines, &segments, 0, None);
    assert!(answer.rows.is_empty());
    assert_eq!(answer.needed_rows, answer.rows.len());
}

/// What:
/// A start segment wider than the window is cut with the end its cut setting names.
/// Why:
/// One segment wider than the window stays on one row with its cut marked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a segment wider than the window is cut with the end its cut setting names', () => { ... });
/// ```
#[test]
fn a_segment_wider_than_the_window_is_cut_with_the_end_its_cut_setting_names() {
    let text: &str = "abcdefghij";
    let kept_text: &str = "abc";
    let window_width: usize = ELLIPSIS.width() + kept_text.width();
    let keep: usize = kept_text.len();
    let lines: &[LineOfTheConfiguration] =
        &[config_line(&["tail"], &[]), config_line(&["head"], &[])];
    let segments: BTreeMap<String, SegmentForLayout> = segment_map(&[
        ("tail", text_segment(text, CutEnd::Start)),
        ("head", text_segment(text, CutEnd::End)),
    ]);
    let answer: LaidOutLines = laid_out(lines, &segments, window_width, None);
    assert_eq!(
        answer.rows,
        [
            format!("{ELLIPSIS}{}", &text[text.len() - keep..]),
            format!("{kept_text}{ELLIPSIS}"),
        ]
    );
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
        ("a", text_segment("first", CutEnd::End)),
        ("none", valueless_segment(CutEnd::End)),
        ("b", text_segment("second", CutEnd::End)),
        ("c", text_segment("end", CutEnd::End)),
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
        segment_map(&[("a", text_segment("alpha", CutEnd::End))]);
    let window_width: usize = "alpha".width() + ELLIPSIS.width();
    let unlimited: LaidOutLines = laid_out(&lines, &segments, window_width, None);
    let exact: LaidOutLines = laid_out(&lines, &segments, window_width, Some(unlimited.rows.len()));
    assert_eq!(unlimited.rows, [String::from("alpha")]);
    assert_eq!(exact.rows, unlimited.rows);
    assert_eq!(exact.needed_rows, unlimited.needed_rows);
}

/// What:
/// When the layout needs more rows than reserved,
/// the latest segments go first and the last row is cut.
/// Why:
/// The worker keeps the prompt row and marks the row that could not show every segment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('reserved rows drop latest segments and mark the last row', () => { ... });
/// ```
#[test]
fn reserved_rows_drop_latest_segments_and_mark_the_last_row() {
    let lines: [LineOfTheConfiguration; 1] = [config_line(&["one", "two", "three"], &[])];
    let segments: BTreeMap<String, SegmentForLayout> = segment_map(&[
        ("one", text_segment("one", CutEnd::End)),
        ("two", text_segment("two", CutEnd::End)),
        ("three", text_segment("three", CutEnd::End)),
    ]);
    let window_width: usize = "one".width();
    let full: LaidOutLines = laid_out(&lines, &segments, window_width, None);
    assert_eq!(full.rows.len(), lines[0].start.len());
    let reserved_count: usize = full.rows.len().saturating_sub(1);
    let cut: LaidOutLines = laid_out(&lines, &segments, window_width, Some(reserved_count));
    assert_eq!(cut.rows.len(), reserved_count);
    assert_eq!(cut.needed_rows, full.rows.len());
    let last_kept: &str = "two";
    let keep: usize = window_width - ELLIPSIS.width();
    assert_eq!(cut.rows[0], "one");
    assert_eq!(cut.rows[1], format!("{}{ELLIPSIS}", &last_kept[..keep]));
    assert!(!cut.rows.iter().any(|row| return row.contains("three")));
}

/// What:
/// The last reserved row ends with the mark when it has room for it.
/// Why:
/// Cutting the last row must not always shorten a segment when a span is free.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('the last reserved row appends the mark when it fits', () => { ... });
/// ```
#[test]
fn the_last_reserved_row_appends_the_mark_when_it_fits() {
    let lines: [LineOfTheConfiguration; 1] = [config_line(&["a", "b", "c"], &[])];
    let segments: BTreeMap<String, SegmentForLayout> = segment_map(&[
        ("a", text_segment("a", CutEnd::End)),
        ("b", text_segment("b", CutEnd::End)),
        ("c", text_segment("c", CutEnd::End)),
    ]);
    let full_width: usize =
        "a".width() + SEGMENT_GAP.width() + "b".width() + SEGMENT_GAP.width() + "c".width();
    let window_width: usize = full_width.saturating_sub(SEGMENT_GAP.width());
    let full: LaidOutLines = laid_out(&lines, &segments, window_width, None);
    assert_eq!(full.rows.len(), lines[0].start.len().saturating_sub(1));
    let reserved_count: usize = full.rows.len().saturating_sub(1);
    let cut: LaidOutLines = laid_out(&lines, &segments, window_width, Some(reserved_count));
    assert_eq!(cut.rows.len(), reserved_count);
    assert_eq!(cut.needed_rows, full.rows.len());
    let row: &str = cut.rows[0].as_str();
    assert_eq!(row, format!("a{SEGMENT_GAP}b{ELLIPSIS}"));
    assert_eq!(row.width(), window_width);
}

/// What:
/// End segments,
/// latest in a line's configuration order,
/// are the first ones dropped.
/// Why:
/// A line's configuration lists its start segments before its end segments.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('end segments are dropped before the start segments of the same line', () => { ... });
/// ```
#[test]
fn end_segments_are_dropped_before_the_start_segments_of_the_same_line() {
    let lines: [LineOfTheConfiguration; 1] = [config_line(&["a", "b"], &["end"])];
    let segments: BTreeMap<String, SegmentForLayout> = segment_map(&[
        ("a", text_segment("aaaa", CutEnd::End)),
        ("b", text_segment("bbbb", CutEnd::End)),
        ("end", text_segment("dock", CutEnd::End)),
    ]);
    let window_width: usize = "aaaa".width() + SEGMENT_GAP.width();
    let full: LaidOutLines = laid_out(&lines, &segments, window_width, None);
    assert_eq!(full.rows.len(), lines[0].start.len() + lines[0].end.len());
    let reserved_count: usize = lines[0].start.len();
    let cut: LaidOutLines = laid_out(&lines, &segments, window_width, Some(reserved_count));
    assert_eq!(cut.rows.len(), reserved_count);
    assert_eq!(cut.needed_rows, full.rows.len());
    assert!(!cut.rows.iter().any(|row| return row.contains("dock")));
    assert!(cut.rows.iter().any(|row| return row.contains("aaaa")));
    assert!(cut.rows.iter().any(|row| return row.contains("bbbb")));
}

/// What:
/// When no rows are reserved,
/// the layout returns no rows and still reports how many it needed.
/// Why:
/// A shell with zero reserved rows must not paint a row,
/// and the state file still learns the need.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('no reserved rows returns no rows and the needed count', () => { ... });
/// ```
#[test]
fn no_reserved_rows_returns_no_rows_and_the_needed_count() {
    let lines: [LineOfTheConfiguration; 1] = [config_line(&["a"], &[])];
    let segments: BTreeMap<String, SegmentForLayout> =
        segment_map(&[("a", text_segment("alpha", CutEnd::End))]);
    let window_width: usize = "alpha".width();
    let full: LaidOutLines = laid_out(&lines, &segments, window_width, None);
    let cut: LaidOutLines = laid_out(&lines, &segments, window_width, Some(0));
    assert!(cut.rows.is_empty());
    assert_eq!(cut.needed_rows, full.rows.len());
}

/// What:
/// A line whose last segment is dropped disappears and leaves no empty row.
/// Why:
/// A segment with no value takes no room,
/// and a line with no valued segment takes no row.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a line disappears when its last segment is dropped', () => { ... });
/// ```
#[test]
fn a_line_disappears_when_its_last_segment_is_dropped() {
    let lines: &[LineOfTheConfiguration] = &[config_line(&["a"], &[]), config_line(&["b"], &[])];
    let segments: BTreeMap<String, SegmentForLayout> = segment_map(&[
        ("a", text_segment("aa", CutEnd::End)),
        ("b", text_segment("bb", CutEnd::End)),
    ]);
    let window_width: usize = "aa".width() + ELLIPSIS.width();
    let full: LaidOutLines = laid_out(lines, &segments, window_width, None);
    assert_eq!(full.rows.len(), lines.len());
    let cut: LaidOutLines = laid_out(lines, &segments, window_width, Some(1));
    assert_eq!(cut.rows.len(), 1);
    assert_eq!(cut.needed_rows, full.rows.len());
    assert_eq!(cut.rows[0], format!("aa{ELLIPSIS}"));
}

/// What:
/// Every tested window width and segment set keeps rows within the window,
/// splits no segment,
/// and leaves the end group at the right edge.
/// Why:
/// The layout rules must hold across many widths and texts,
/// not only the examples above.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('all windows keep rows inside the window and whole segments in place', () => { ... });
/// ```
#[test]
fn all_windows_keep_rows_inside_the_window_and_whole_segments_in_place() {
    const PARTS_OF_A_LINE: usize = 2;
    let sets: &[Vec<(String, String, CutEnd)>] = &[
        vec![
            (String::from("folder"), String::from("src"), CutEnd::End),
            (String::from("branch"), String::from("main"), CutEnd::Start),
            (String::from("clock"), String::from("12:34"), CutEnd::End),
        ],
        vec![
            (String::from("wide"), String::from("你好"), CutEnd::End),
            (
                String::from("accent"),
                String::from("e\u{301}"),
                CutEnd::Start,
            ),
            (String::from("tail"), String::from("done"), CutEnd::End),
        ],
        vec![
            (String::from("a"), String::from("aa"), CutEnd::End),
            (String::from("b"), String::from("bb"), CutEnd::Start),
            (String::from("c"), String::from("cc"), CutEnd::End),
            (String::from("d"), String::from("dd"), CutEnd::Start),
        ],
    ];
    for (set_index, set) in sets.iter().enumerate() {
        let mut entries: Vec<(&str, SegmentForLayout)> = Vec::new();
        let mut start_names: Vec<&str> = Vec::new();
        let mut end_names: Vec<&str> = Vec::new();
        let mut widest_segment: usize = 0;
        let mut total_width: usize = 0;
        let half: usize = set.len() / PARTS_OF_A_LINE;
        for (place, (name, text, cut)) in set.iter().enumerate() {
            entries.push((name.as_str(), text_segment(text.as_str(), *cut)));
            if place < half {
                start_names.push(name.as_str());
            } else {
                end_names.push(name.as_str());
            }
            let piece_width: usize = text.width();
            widest_segment = widest_segment.max(piece_width);
            total_width += piece_width;
            if place > 0 {
                total_width += SEGMENT_GAP.width();
            }
        }
        let segments: BTreeMap<String, SegmentForLayout> = segment_map(entries.as_slice());
        let lines: [LineOfTheConfiguration; 1] =
            [config_line(start_names.as_slice(), end_names.as_slice())];
        let widest_window: usize = total_width + SEGMENT_GAP.width();
        let narrowest_window: usize = ELLIPSIS.width();
        for window_width in narrowest_window..=widest_window {
            let answer: LaidOutLines = laid_out(&lines, &segments, window_width, None);
            assert!(
                !answer.rows.is_empty(),
                "set {set_index} at width {window_width}"
            );
            assert_eq!(answer.needed_rows, answer.rows.len());
            if window_width >= widest_segment {
                let mut seen: Vec<String> = Vec::new();
                for row in &answer.rows {
                    for piece in pieces_of(row) {
                        seen.push(piece);
                    }
                }
                let expected: Vec<String> =
                    set.iter().map(|(_, text, _)| return text.clone()).collect();
                assert_eq!(
                    seen, expected,
                    "set {set_index} at width {window_width} must keep every segment whole"
                );
            }
            if !end_names.is_empty() {
                let last_row: &str = answer.rows.last().expect("at least one row");
                let (_, last_text, last_cut) = set.last().expect("end set");
                let last_piece: String = cut_segment(last_text.as_str(), window_width, *last_cut);
                assert_right_edge(last_row, window_width, last_piece.as_str());
            }
            if answer.rows.len() > 1 {
                let reserved_count: usize = answer.rows.len() - 1;
                let cut: LaidOutLines =
                    laid_out(&lines, &segments, window_width, Some(reserved_count));
                assert!(cut.rows.len() <= reserved_count);
                assert_eq!(cut.needed_rows, answer.rows.len());
                if let Some(last_row) = cut.rows.last() {
                    assert!(last_row.ends_with(ELLIPSIS), "{last_row:?}");
                }
            }
        }
    }
}

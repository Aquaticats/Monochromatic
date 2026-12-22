//! What:
//!  Captured-fixture controls for shared-file hunk content helpers.
//! Why:
//!  The Rust hunk helpers must reproduce the TypeScript rows and the two hunk overlap controls.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // describe('shared-file hunk overlap')
//! ```

use super::{
    FAR_HUNK,
    FIRST_AGENT_LABEL,
    FIRST_HUNK,
    HUNK_LINES,
    LINE_SUFFIX_MAX,
    SECOND_AGENT_LABEL,
    SHARED_LINES,
    SHARED_PATH,
    edit_shared_hunk,
    lines_of,
    overlapping_second_start,
    shared_hunk_content,
};
use crate::scenario_file_hunks_test_support::load_hunk_fixture;

/// What:
///  Whether two hunk starts share at least one rewritten line.
/// Why:
///  The overlap control mirrors the TypeScript helper's half-open interval check.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Math.max(left, right) < Math.min(left + HUNK_LINES, right + HUNK_LINES)
/// ```
fn overlap(
    left: usize,
    right: usize,
) -> bool {
    return std::cmp::max(left, right) < std::cmp::min(left + HUNK_LINES, right + HUNK_LINES);
}

/// What:
///  Check every exported constant against the captured fixture.
/// Why:
///  Workloads and expectations read these values by their TypeScript names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(FIRST_HUNK).toEqual({ min: 2, max: 8 });
/// ```
#[test]
fn constants_match_captured_fixture() {
    let fixture = load_hunk_fixture();
    let constants = &fixture.constants;
    assert_eq!(SHARED_PATH, constants.shared_path.as_str());
    assert_eq!(SHARED_LINES, constants.shared_lines);
    assert_eq!(HUNK_LINES, constants.hunk_lines);
    assert_eq!(FIRST_HUNK.min, constants.first_hunk.min);
    assert_eq!(FIRST_HUNK.max, constants.first_hunk.max);
    assert_eq!(FAR_HUNK.min, constants.far_hunk.min);
    assert_eq!(FAR_HUNK.max, constants.far_hunk.max);
    assert_eq!(LINE_SUFFIX_MAX, constants.line_suffix_max);
    assert_eq!(FIRST_AGENT_LABEL, constants.first_agent_label.as_str());
    assert_eq!(SECOND_AGENT_LABEL, constants.second_agent_label.as_str());
}

/// What:
///  Check every captured overlapping start row.
/// Why:
///  Boundary and out-of-range starts must keep the one-line offset.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(overlappingSecondStart(row.firstFrom)).toBe(row.secondFrom);
/// ```
#[test]
fn overlapping_second_start_matches_captured_rows() {
    let fixture = load_hunk_fixture();
    for row in &fixture.overlapping_second_start {
        let actual = overlapping_second_start(row.first_from);
        assert_eq!(actual, row.second_from, "firstFrom {}", row.first_from);
    }
}

/// What:
///  Check that every seeded overlapping second hunk intersects the first hunk.
/// Why:
///  The overlapping scenario relies on the offset placing the second hunk inside the first.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (let firstFrom = FIRST_HUNK.min; firstFrom <= FIRST_HUNK.max; firstFrom++) {
///   expect(overlap({ left: firstFrom, right: overlappingSecondStart(firstFrom) })).toBe(true);
/// }
/// ```
#[test]
fn every_seeded_overlapping_hunk_start_overlaps_the_first_hunk() {
    let mut misses: Vec<(usize, usize)> = Vec::new();
    for first_from in FIRST_HUNK.min..=FIRST_HUNK.max {
        let second_from = overlapping_second_start(first_from);
        if !overlap(first_from, second_from) {
            misses.push((first_from, second_from));
        }
    }
    assert_eq!(misses, Vec::new());
}

/// What:
///  Check every captured `editSharedHunk` row.
/// Why:
///  Rewritten lines,
///  clipped starts and empty bases must match the TypeScript output line by line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(editSharedHunk(row)).toEqual(row.expected);
/// ```
#[test]
fn edit_shared_hunk_matches_captured_rows() {
    let fixture = load_hunk_fixture();
    for row in &fixture.edit_shared_hunk {
        let actual = edit_shared_hunk(row.base_lines.as_slice(), row.from, row.label.as_str());
        assert_eq!(
            actual, row.expected,
            "from {} label {}",
            row.from, row.label
        );
    }
}

/// What:
///  Check every captured `sharedHunkContent` row.
/// Why:
///  Independent preparations and the combined text must match all three captured fields.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(sharedHunkContent(row)).toEqual(row.expected);
/// ```
#[test]
fn shared_hunk_content_matches_captured_rows() {
    let fixture = load_hunk_fixture();
    for row in &fixture.shared_hunk_content {
        let actual =
            shared_hunk_content(row.base_lines.as_slice(), row.first_from, row.second_from);
        let expected = row.expected.to_content();
        assert_eq!(actual, expected, "{}", row.id);
    }
}

/// What:
///  Check every captured `linesOf` row.
/// Why:
///  Empty,
///  CRLF,
///  Unicode and trailing-newline text must split as the TypeScript helper does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(linesOf(row.text)).toEqual(row.expected);
/// ```
#[test]
fn lines_of_matches_captured_rows() {
    let fixture = load_hunk_fixture();
    for row in &fixture.lines_of {
        let actual = lines_of(row.text.as_str());
        assert_eq!(actual, row.expected, "{}", row.id);
    }
}

/// What:
///  Check each agent's independent hunk lands only in its own prepared text.
/// Why:
///  Mirrors the TypeScript unit control over the seeded minimum starts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(firstLines[FIRST_HUNK.min]).toBe(`${lines[FIRST_HUNK.min]} first_edit_${FIRST_HUNK.min}`);
/// ```
#[test]
fn independently_prepares_each_agent_hunk_on_the_base() {
    let mut lines: Vec<String> = Vec::new();
    for index in 0..SHARED_LINES {
        lines.push(format!("base line {index}"));
    }
    let content = shared_hunk_content(lines.as_slice(), FIRST_HUNK.min, FAR_HUNK.min);
    let first_lines = lines_of(content.first.as_str());
    let second_lines = lines_of(content.second.as_str());
    assert_eq!(
        first_lines[FIRST_HUNK.min],
        format!(
            "{} {FIRST_AGENT_LABEL}_edit_{}",
            lines[FIRST_HUNK.min], FIRST_HUNK.min
        )
    );
    assert_eq!(first_lines[FAR_HUNK.min], lines[FAR_HUNK.min]);
    assert_eq!(second_lines[FIRST_HUNK.min], lines[FIRST_HUNK.min]);
    assert_eq!(
        second_lines[FAR_HUNK.min],
        format!(
            "{} {SECOND_AGENT_LABEL}_edit_{}",
            lines[FAR_HUNK.min], FAR_HUNK.min
        )
    );
}

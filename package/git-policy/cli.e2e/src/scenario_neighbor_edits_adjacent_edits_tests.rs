//! What:
//!  Captured-fixture controls for the adjacent-edit subsumption content.
//! Why:
//!  The reference vectors pin every seeded line and placement,
//!  both direct edit operations and their rejected index paths.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // scenario-subsumption-fixture.unit.test.ts and applyFirstLineEdit/applySecondLineEdit
//! ```

/// Import the production content operations and constants under test.
/// What:
///     `adjacent_edit_content`,
/// `apply_first_line_edit`,
/// `apply_second_line_edit`,
///     the placement enum and the captured constants are the module's public API.
/// Why:
///     The TypeScript unit cases and direct fixture rows call these exact operations.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as adjacentEdits from './subsumption-adjacent-edits-fixture.ts';
/// ```
use super::{
    AdjacentEditContent,
    AdjacentEditError,
    AdjacentPlacement,
    FIRST_AGENT_LABEL,
    FIRST_LINE_MAX,
    FIRST_LINE_MIN,
    LINE_SUFFIX_MAX,
    PLACEMENTS,
    SECOND_AGENT_LABEL,
    SHARED_LINES,
    SHARED_PATH,
    adjacent_edit_content,
    apply_first_line_edit,
    apply_second_line_edit,
};
/// Import the shared line splitter for the structural placement checks.
/// What:
///     `split_lines` decodes canonical bytes and removes one final LF before splitting.
/// Why:
///     The TypeScript unit test splits both intended contents to check which line changed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { splitLines } from './content-fixture.ts';
/// ```
use crate::trace_replay_content::split_lines;
/// Import the deserializer derive for the typed fixture records.
/// What:
///     `Deserialize` maps the committed JSON fields to these named structures.
/// Why:
///     The captured rows are read by field name instead of walking untyped JSON.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.parse(text) as AdjacentEditsFixture
/// ```
use serde::Deserialize;

/// What:
///  Source revision and captured file paths recorded by the fixture.
/// Why:
///  The tests confirm the oracle names the TypeScript files it captured.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { revision: string; files: string[] }
/// ```
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct SourceFixture {
    /// Captured TypeScript revision.
    revision: String,
    /// Captured source file paths.
    files: Vec<String>,
}

/// What:
///  Normalization limits recorded by the fixture.
/// Why:
///  The tests confirm the capture declares every normalized field and its limit note.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { normalizedFields: string[]; note: string }
/// ```
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct NormalizationFixture {
    /// Output fields the capture normalized.
    normalized_fields: Vec<String>,
    /// Explanation of the normalization limits.
    note: String,
}

/// What:
///  Captured range of the first agent's edited line.
/// Why:
///  The captured minimum and maximum must match the production constants.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { min: number; max: number }
/// ```
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct FirstLineFixture {
    /// Smallest first edited line.
    min: i64,
    /// Largest first edited line.
    max: i64,
}

/// What:
///  Captured constants exported by the adjacent-edit fixture.
/// Why:
///  The production constants and placement words must match the oracle.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { SHARED_PATH; SHARED_LINES; FIRST_LINE; PLACEMENTS; LINE_SUFFIX_MAX; FIRST_AGENT_LABEL; SECOND_AGENT_LABEL }
/// ```
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ConstantsFixture {
    /// Captured shared repository path.
    #[serde(rename = "SHARED_PATH")]
    shared_path: String,
    /// Captured shared line count.
    #[serde(rename = "SHARED_LINES")]
    shared_lines: usize,
    /// Captured first edited line range.
    #[serde(rename = "FIRST_LINE")]
    first_line: FirstLineFixture,
    /// Captured placement word order.
    #[serde(rename = "PLACEMENTS")]
    placements: Vec<String>,
    /// Captured largest seeded line suffix.
    #[serde(rename = "LINE_SUFFIX_MAX")]
    line_suffix_max: i64,
    /// Captured first agent label.
    #[serde(rename = "FIRST_AGENT_LABEL")]
    first_agent_label: String,
    /// Captured second agent label.
    #[serde(rename = "SECOND_AGENT_LABEL")]
    second_agent_label: String,
}

/// What:
///  One captured adjacent content case without its base lines.
/// Why:
///  The whole fixture shares one base line list and every case compares both outputs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { at: number; placement: AdjacentPlacement; first: string; second: string }
/// ```
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct AdjacentContentCase {
    /// Line index the first agent edits.
    at: i64,
    /// Placement of the second agent's edit.
    placement: AdjacentPlacement,
    /// Captured first agent content.
    first: String,
    /// Captured second agent content.
    second: String,
}

/// What:
///  One captured content sample carrying its own base lines.
/// Why:
///  The shared-base sample uses the scenario's seeded line text rather than the unit-test lines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { baseLines: string[]; at: number; placement: AdjacentPlacement; first: string; second: string }
/// ```
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct SharedBaseSample {
    /// Base lines before either agent edits.
    base_lines: Vec<String>,
    /// Line index the first agent edits.
    at: i64,
    /// Placement of the second agent's edit.
    placement: AdjacentPlacement,
    /// Captured first agent content.
    first: String,
    /// Captured second agent content.
    second: String,
}

/// What:
///  One captured rejection name and message.
/// Why:
///  Node throws `RangeError` with exact text for each out-of-range line index.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { name: string; message: string }
/// ```
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct RecordedError {
    /// Caught error class name.
    name: String,
    /// Caught error message.
    message: String,
}

/// What:
///  Outcome of one captured direct edit call.
/// Why:
///  Each row records either the edited lines or the rejected error details.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { ok: true; lines: string[] } | { ok: false; error: { name; message } }
/// ```
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct EditResultFixture {
    /// Whether the operation returned a line list.
    ok: bool,
    /// Edited lines when the operation succeeded.
    #[serde(default)]
    lines: Option<Vec<String>>,
    /// Captured rejection when the operation failed.
    #[serde(default)]
    error: Option<RecordedError>,
}

/// What:
///  One captured direct call to an edit operation.
/// Why:
///  The same record shape carries first-edit rows and second-edit rows with a placement.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { id: string; lines: string[]; at: number; placement?: AdjacentPlacement; result: EditResult }
/// ```
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct EditCaseFixture {
    /// Case name from the capture.
    id: String,
    /// Line list before the operation.
    lines: Vec<String>,
    /// Line index passed to the operation.
    at: i64,
    /// Placement for a second-agent edit row.
    #[serde(default)]
    placement: Option<AdjacentPlacement>,
    /// Captured success lines or rejection.
    result: EditResultFixture,
}

/// What:
///  Complete adjacent-edits fixture document.
/// Why:
///  One typed root lets each test read only the cases it checks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.parse(readFileSync('adjacent_edits_cases.json', 'utf8'))
/// ```
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct AdjacentEditsFixture {
    /// Fixture schema version.
    schema_version: u32,
    /// Captured source revision and files.
    source: SourceFixture,
    /// Captured normalization limits.
    normalization: NormalizationFixture,
    /// Captured exported constants.
    constants: ConstantsFixture,
    /// Shared unit-test base lines.
    base_lines: Vec<String>,
    /// Every seeded line and placement content case.
    adjacent_edit_content: Vec<AdjacentContentCase>,
    /// One sample built from the scenario shared line text.
    shared_base_sample: SharedBaseSample,
    /// Direct first-agent edit cases.
    apply_first_line_edit: Vec<EditCaseFixture>,
    /// Direct second-agent edit cases.
    apply_second_line_edit: Vec<EditCaseFixture>,
}

/// What:
///  Read the committed adjacent-edits reference fixture.
/// Why:
///  Every content control compares against the same captured TypeScript output.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const fixture = JSON.parse(await readFile('adjacent_edits_cases.json', 'utf8'));
/// ```
fn fixture() -> AdjacentEditsFixture {
    // What: Parse the JSON document embedded at compile time.
    // Why: The fixture is the durable oracle and needs no filesystem setup.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return JSON.parse(await readFile(...));
    // ```
    return serde_json::from_str(include_str!(
        "../fixtures/scenario-neighbor-edits/adjacent_edits_cases.json"
    ))
    .expect("the adjacent edits fixture is JSON");
}

/// What:
///  Compare one edit result with its captured success lines or rejection.
/// Why:
///  Direct operation tests share one checker for successful and rejected rows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(captured(result)).toEqual(expected.result);
/// ```
fn assert_edit_result(
    result: Result<Vec<String>, AdjacentEditError>,
    expected: &EditResultFixture,
    case_id: &str,
) {
    // What: Branch on whether the captured row succeeded.
    // Why: The rejected rows compare error fields instead of lines.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (expected.ok) expect(result).toEqual(expected.lines);
    // else expect(error).toMatchObject(expected.error);
    // ```
    if expected.ok {
        // What: Require no captured error on a successful row.
        // Why: The fixture shape stores exactly one of lines and error.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // expect(expected.error).toBeUndefined();
        // ```
        assert!(
            expected.error.is_none(),
            "{case_id} unexpected error record"
        );
        // What: Read the edited lines or fail with the actual rejection.
        // Why: A success row must return the captured line list.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const actual = result;
        // ```
        let actual: Vec<String> = match result {
            Ok(lines) => lines,
            Err(error) => panic!("{case_id} unexpectedly rejected: {error}"),
        };
        // What: Compare the returned lines with the captured list.
        // Why: Every edited line must match the TypeScript output.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // expect(actual).toEqual(expected.lines);
        // ```
        let expected_lines: &Vec<String> = expected
            .lines
            .as_ref()
            .expect("a successful edit row records its lines");
        assert_eq!(&actual, expected_lines, "{case_id}");
        return;
    }
    // What: Require no captured lines on a rejected row.
    // Why: The rejection branch records only error details.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(expected.lines).toBeUndefined();
    // ```
    assert!(expected.lines.is_none(), "{case_id} unexpected lines");
    // What: Read the rejection or fail with the successful lines.
    // Why: A rejected row must surface the captured RangeError.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const error = caught;
    // ```
    let error: AdjacentEditError = match result {
        Ok(lines) => panic!("{case_id} unexpectedly returned {lines:?}"),
        Err(error) => error,
    };
    // What: Read the captured error record.
    // Why: The fixture stores its class name and exact message.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const recorded = expected.error;
    // ```
    let recorded: &RecordedError = expected
        .error
        .as_ref()
        .expect("a rejected edit row records its error");
    // What: Compare the class name, message and display text.
    // Why: The port preserves both the rejection name and exact wording.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(error.name).toBe(recorded.name);
    // expect(error.message).toBe(recorded.message);
    // expect(String(error)).toBe(recorded.message);
    // ```
    assert_eq!(error.name(), recorded.name.as_str(), "{case_id} name");
    assert_eq!(
        error.message(),
        recorded.message.as_str(),
        "{case_id} message"
    );
    assert_eq!(format!("{error}"), recorded.message, "{case_id} display");
    // What: Require the custom rejection to implement the standard error trait.
    // Why: Callers propagate it as a standard error like the other crate failures.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(error).toBeInstanceOf(Error);
    // ```
    let _standard_error: &dyn std::error::Error = &error;
    return;
}

/// What:
///  Check constants,
///  placement words and fixture metadata against the capture.
/// Why:
///  Shared labels and bounds drive seeded draws and reported detail strings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(SHARED_PATH).toBe('shared.txt');
/// ```
#[test]
fn constants_and_placement_words_match_capture() {
    // What: Read the committed fixture.
    // Why: Every expected value comes from the TypeScript oracle.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const captured = fixture;
    // ```
    let captured: AdjacentEditsFixture = fixture();
    // What: Check the fixture metadata and unnormalized capture.
    // Why: The corpus must stay tied to its captured revision without hidden edits.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(captured.schemaVersion).toBe(1);
    // ```
    assert_eq!(captured.schema_version, 1);
    assert!(!captured.source.revision.is_empty());
    assert!(
        captured
            .source
            .files
            .iter()
            .any(|file| return file.ends_with("subsumption-adjacent-edits-fixture.ts"))
    );
    assert!(captured.normalization.normalized_fields.is_empty());
    assert!(!captured.normalization.note.is_empty());
    // What: Compare every exported constant with its captured value.
    // Why: Seeded setup and details depend on these exact constants.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(SHARED_PATH).toBe(captured.constants.SHARED_PATH);
    // ```
    assert_eq!(SHARED_PATH, captured.constants.shared_path.as_str());
    assert_eq!(SHARED_LINES, captured.constants.shared_lines);
    assert_eq!(FIRST_LINE_MIN, captured.constants.first_line.min);
    assert_eq!(FIRST_LINE_MAX, captured.constants.first_line.max);
    assert_eq!(LINE_SUFFIX_MAX, captured.constants.line_suffix_max);
    assert_eq!(
        FIRST_AGENT_LABEL,
        captured.constants.first_agent_label.as_str()
    );
    assert_eq!(
        SECOND_AGENT_LABEL,
        captured.constants.second_agent_label.as_str()
    );
    // What: Compare the placement list and parsing round trip.
    // Why: A seeded placement draw indexes this list and fixture rows parse these words.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(PLACEMENTS).toEqual(captured.constants.PLACEMENTS);
    // ```
    let placement_words: Vec<&str> = PLACEMENTS
        .iter()
        .map(|placement| return placement.as_str())
        .collect();
    let expected_placement_words: Vec<&str> = captured
        .constants
        .placements
        .iter()
        .map(|word| return word.as_str())
        .collect();
    assert_eq!(placement_words, expected_placement_words);
    for placement in PLACEMENTS {
        assert_eq!(
            AdjacentPlacement::from_word(placement.as_str()),
            Some(placement)
        );
    }
    assert_eq!(AdjacentPlacement::from_word("unknown"), None);
}

/// What:
///  Replay the TypeScript seeded line and placement unit case.
/// Why:
///  Every line from the minimum to the maximum and every placement must put each edit on its intended line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(misses).toEqual([]);
/// ```
#[test]
fn adjacent_shared_file_content_places_the_second_agent_edit_next_to_the_first_for_every_seeded_line_and_placement()
 {
    // What: Read the fixture and its shared base lines.
    // Why: Every captured content row uses these exact base lines.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const lines = baseLines();
    // ```
    let captured: AdjacentEditsFixture = fixture();
    assert_eq!(captured.base_lines.len(), SHARED_LINES);
    // What: Count captured rows and verify each matches the operation output.
    // Why: The captured grid must cover the same seeded ranges the TypeScript loop checks.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const row of captured.adjacentEditContent) { ... }
    // ```
    let mut checked: usize = 0;
    for row in &captured.adjacent_edit_content {
        // What: Compute the intended content for this captured line and placement.
        // Why: The output must hold both agents' edits exactly.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const content = adjacentEditContent({ baseLines: lines, at: row.at, placement: row.placement });
        // ```
        let content: AdjacentEditContent =
            adjacent_edit_content(captured.base_lines.as_slice(), row.at, row.placement)
                .expect("a captured line and placement is valid");
        assert_eq!(
            content.first,
            row.first,
            "at {} {}",
            row.at,
            row.placement.as_str()
        );
        assert_eq!(
            content.second,
            row.second,
            "at {} {}",
            row.at,
            row.placement.as_str()
        );
        // What: Split both contents into lines for the structural assertions.
        // Why: The TypeScript unit test checks the exact first-agent line and the second edit's line.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const firstLines = splitLines(Buffer.from(content.first));
        // const secondLines = splitLines(Buffer.from(content.second));
        // ```
        let first_lines: Vec<String> = split_lines(content.first.as_bytes());
        let second_lines: Vec<String> = split_lines(content.second.as_bytes());
        let at_index: usize = usize::try_from(row.at).expect("a captured line is non-negative");
        // What: Check that the first agent's line holds its label in both contents.
        // Why: The second edit must sit beside the first edit rather than overwrite it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // expect(firstLines[at]).toBe(`first edit ${at}`);
        // expect(secondLines[at]).toBe(`first edit ${at}`);
        // ```
        let first_line_text: String = format!("{FIRST_AGENT_LABEL} edit {}", row.at);
        assert_eq!(first_lines[at_index], first_line_text);
        assert_eq!(second_lines[at_index], first_line_text);
        // What: Check the second agent's edit at the placement-specific position.
        // Why: An insert adds one line after the first edit while after and before replace a neighbor.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (placement === 'insert') { ... } else { ... }
        // ```
        if row.placement == AdjacentPlacement::Insert {
            let inserted_index: i64 = row.at + 1;
            assert_eq!(second_lines.len(), captured.base_lines.len() + 1);
            assert_eq!(
                second_lines
                    [usize::try_from(inserted_index).expect("inserted line is non-negative")],
                format!("{SECOND_AGENT_LABEL} insert {inserted_index}")
            );
        } else {
            let target: i64 = if row.placement == AdjacentPlacement::After {
                row.at + 1
            } else {
                row.at - 1
            };
            assert_eq!(
                second_lines[usize::try_from(target).expect("target line is non-negative")],
                format!("{SECOND_AGENT_LABEL} edit {target}")
            );
        }
        checked += 1;
    }
    // What: Verify the captured grid covers every seeded line and placement.
    // Why: A missing row would leave a seeded position untested.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(checked).toBe((FIRST_LINE.max - FIRST_LINE.min + 1) * PLACEMENTS.length);
    // ```
    let expected_count: usize = usize::try_from(FIRST_LINE_MAX - FIRST_LINE_MIN + 1)
        .expect("the captured range length fits usize")
        * PLACEMENTS.len();
    assert_eq!(checked, expected_count);
}

/// What:
///  Check the scenario's shared-base content sample against the capture.
/// Why:
///  It exercises the same operations on the seeded line text used by the scenario repository.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(adjacentEditContent(sample)).toEqual({ first: sample.first, second: sample.second });
/// ```
#[test]
fn adjacent_edit_content_matches_shared_base_sample() {
    // What: Read the fixture sample's lines, index and placement.
    // Why: The sample pins content from the scenario's shared line text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const sample = captured.sharedBaseSample;
    // ```
    let captured: AdjacentEditsFixture = fixture();
    let sample: &SharedBaseSample = &captured.shared_base_sample;
    // What: Compute both intended contents for the sample.
    // Why: The output must match the captured TypeScript strings.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const content = adjacentEditContent({...sample});
    // ```
    let content: AdjacentEditContent =
        adjacent_edit_content(sample.base_lines.as_slice(), sample.at, sample.placement)
            .expect("the sample placement is valid");
    assert_eq!(content.first, sample.first);
    assert_eq!(content.second, sample.second);
}

/// What:
///  Check every captured direct first-agent edit call.
/// Why:
///  Ordinary and negative indexes succeed and out-of-range indexes reject with the captured message.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(applyFirstLineEdit(row)).toEqual(row.result);
/// ```
#[test]
fn apply_first_line_edit_matches_captured_cases() {
    // What: Read the captured direct first-edit rows.
    // Why: These rows pin the operation without an enclosing content case.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const row of captured.applyFirstLineEdit) { ... }
    // ```
    let captured: AdjacentEditsFixture = fixture();
    for row in &captured.apply_first_line_edit {
        // What: Run the first-agent edit with the captured inputs.
        // Why: The result must match either the captured lines or rejection.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const result = applyFirstLineEdit({ lines: row.lines, at: row.at });
        // ```
        let result: Result<Vec<String>, AdjacentEditError> =
            apply_first_line_edit(row.lines.as_slice(), row.at);
        assert_edit_result(result, &row.result, row.id.as_str());
    }
}

/// What:
///  Check every captured direct second-agent edit call.
/// Why:
///  After,
///  before and insert placements and their rejected indexes must match the capture.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(applySecondLineEdit(row)).toEqual(row.result);
/// ```
#[test]
fn apply_second_line_edit_matches_captured_cases() {
    // What: Read the captured direct second-edit rows.
    // Why: These rows pin placement branches and rejection details.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const row of captured.applySecondLineEdit) { ... }
    // ```
    let captured: AdjacentEditsFixture = fixture();
    for row in &captured.apply_second_line_edit {
        // What: Read the captured placement of this second-agent row.
        // Why: Every second-edit row records which branch to run.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const placement = row.placement;
        // ```
        let placement: AdjacentPlacement = row
            .placement
            .expect("a second edit row records its placement");
        // What: Run the second-agent edit with the captured inputs.
        // Why: The result must match either the captured lines or rejection.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const result = applySecondLineEdit({ lines: row.lines, at: row.at, placement });
        // ```
        let result: Result<Vec<String>, AdjacentEditError> =
            apply_second_line_edit(row.lines.as_slice(), row.at, placement);
        assert_edit_result(result, &row.result, row.id.as_str());
    }
}

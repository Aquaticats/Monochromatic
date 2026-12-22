//! What:
//!  Adjacent-edit content for one shared file in the subsumption scenario.
//! Why:
//!  The first agent rewrites one line and the second agent edits the line after it,
//!  the line before it,
//!  or inserts a line directly after it,
//!  so the second agent's captured bytes hold both edits.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import { joinLines } from './content-fixture.ts';
//! // SHARED_PATH, SHARED_LINES, FIRST_LINE, PLACEMENTS, adjacentEditContent
//! ```

/// Import JavaScript number spelling for the label and rejection text.
/// What:
///     `javascript_number_to_string` formats an `f64` exactly as ECMAScript `String(value)` does.
/// Why:
///     The edit labels and the captured `RangeError` message embed the original line index,
///     and the TypeScript oracle prints it through `String`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// String(at)
/// ```
use crate::seeded_random_number_text::javascript_number_to_string;
/// Import the canonical line joiner shared with the trace replay content module.
/// What:
///     `join_lines` joins line strings with LF and appends one final LF,
///     treating an empty line list as the literal line `empty`.
/// Why:
///     Both intended agents' contents are canonical text with exactly one final LF,
///     so the captured content comparison uses the same bytes the TypeScript helper produces.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { joinLines } from './content-fixture.ts';
/// ```
use crate::trace_replay_content::join_lines;
/// Import serialization for the placement enum and intended-content record.
/// What:
///     `Deserialize` builds captured fixture values from JSON,
///     and `Serialize` writes the same record shape back.
/// Why:
///     The reference fixture stores placement words and intended `first` and `second` text by name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.parse(text) as AdjacentEditContent
/// ```
use serde::{
    Deserialize,
    Serialize,
};
/// Import the formatting trait for the custom edit rejection.
/// What:
///     `std::fmt::Display` lets the error print its message through formatting,
///     a sibling of `Debug` which prints the struct fields.
/// Why:
///     Callers and tests compare the displayed rejection text with the Node `RangeError` message.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Error.message is printed by String(error).
/// ```
use std::fmt;

/// What:
///  Repository path of the shared file.
/// Why:
///  The scenario writes this path and checks the branch tip's bytes at the same path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const SHARED_PATH = 'shared.txt';
/// ```
pub const SHARED_PATH: &str = "shared.txt";

/// What:
///  Number of lines in the shared file.
/// Why:
///  The scenario seeds this many lines before either agent edits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const SHARED_LINES = 60;
/// ```
pub const SHARED_LINES: usize = 60;

/// What:
///  Smallest line index the first agent edits.
/// Why:
///  The seeded draw for the first edited line includes this bound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// FIRST_LINE.min // 10
/// ```
pub const FIRST_LINE_MIN: i64 = 10;

/// What:
///  Largest line index the first agent edits.
/// Why:
///  The seeded draw for the first edited line includes this bound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// FIRST_LINE.max // 50
/// ```
pub const FIRST_LINE_MAX: i64 = 50;

/// What:
///  Largest suffix number drawn for a seeded shared base line.
/// Why:
///  The scenario repository seeds line suffixes from zero through this value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const LINE_SUFFIX_MAX = 9_999;
/// ```
pub const LINE_SUFFIX_MAX: i64 = 9_999;

/// What:
///  Label of the first agent and of its edit.
/// Why:
///  Attempt records and the first line's replacement text use this label.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const FIRST_AGENT_LABEL = 'first';
/// ```
pub const FIRST_AGENT_LABEL: &str = "first";

/// What:
///  Label of the second agent and of its edit.
/// Why:
///  Attempt records and the second line's replacement text use this label.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const SECOND_AGENT_LABEL = 'second';
/// ```
pub const SECOND_AGENT_LABEL: &str = "second";

/// What:
///  Where the second agent's edit sits relative to the first edited line.
/// Why:
///  The seeded placement selects one of these three behaviors,
///  and each arms a different edit branch.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AdjacentPlacement = 'after' | 'before' | 'insert';
/// ```
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum AdjacentPlacement {
    /// Rewrite the line directly after the first edited line.
    After,
    /// Rewrite the line directly before the first edited line.
    Before,
    /// Insert a new line directly after the first edited line.
    Insert,
}

/// What:
///  Every placement word in report and draw order.
/// Why:
///  The scenario draws an index into this list,
///  and the capture stores the same three words in this order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const PLACEMENTS = ['after', 'before', 'insert'] as const;
/// ```
pub const PLACEMENTS: [AdjacentPlacement; 3] = [
    AdjacentPlacement::After,
    AdjacentPlacement::Before,
    AdjacentPlacement::Insert,
];

/// Methods for the captured placement words.
impl AdjacentPlacement {
    /// What:
    ///  Return the TypeScript placement word.
    /// Why:
    ///  Failure details and fixtures print `after`,
    ///  `before` or `insert`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// placement // 'after' | 'before' | 'insert'
    /// ```
    pub fn as_str(&self) -> &'static str {
        // What: Match each placement to its captured lowercase word.
        // Why: Fixture comparisons and detail strings depend on those exact words.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this;
        // ```
        return match self {
            Self::After => "after",
            Self::Before => "before",
            Self::Insert => "insert",
        };
    }

    /// What:
    ///  Parse one placement word.
    /// Why:
    ///  Fixture rows and seeded values carry the TypeScript words,
    ///  and an unknown word is refused instead of choosing a default.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// word as AdjacentPlacement
    /// ```
    pub fn from_word(word: &str) -> Option<Self> {
        // What: Match the three accepted words and reject every other text.
        // Why: A typo must not silently act as one placement.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return PLACEMENTS.find((placement) => placement === word);
        // ```
        return match word {
            "after" => Some(Self::After),
            "before" => Some(Self::Before),
            "insert" => Some(Self::Insert),
            _ => None,
        };
    }
}

/// What:
///  Intended content of the first and second agents.
/// Why:
///  Preparation checks compare each captured attempt with these exact strings,
///  and the second string is the expected branch tip.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AdjacentEditContent = Readonly<{ first: string; second: string }>;
/// ```
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct AdjacentEditContent {
    /// Base with the first agent's line edit.
    pub first: String,
    /// Base with the first agent's edit and the second agent's adjacent edit.
    pub second: String,
}

/// What:
///  Rejection raised when a line edit names an index outside the line list.
/// Why:
///  JavaScript `Array.prototype.with` throws a `RangeError` for an invalid index,
///  and the port keeps that refusal as a value instead of panicking.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class RangeError extends Error {}
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AdjacentEditError {
    /// Exact rejection message the TypeScript operation throws.
    message: String,
}

/// Methods for building and describing an edit rejection.
impl AdjacentEditError {
    /// What:
    ///  Build the captured `RangeError` for one invalid line index.
    /// Why:
    ///  The message prints the original index through JavaScript number spelling.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// new RangeError(`Invalid index : ${String(index)}`)
    /// ```
    fn invalid_index(index: i64) -> Self {
        // What: Spell the original index the way `String(index)` does.
        // Why: Node's RangeError includes the original index and surrounding spaces.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const text = String(index);
        // ```
        let index_text: String = javascript_number_to_string(index as f64);
        // What: Build the rejection with the exact captured message.
        // Why: Callers and tests compare this message with Node's thrown RangeError.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return new RangeError(`Invalid index : ${indexText}`);
        // ```
        return Self {
            message: format!("Invalid index : {index_text}"),
        };
    }

    /// What:
    ///  Return the error name captured from Node.
    /// Why:
    ///  Test comparisons pin both the `RangeError` name and the message.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// error.name // 'RangeError'
    /// ```
    pub fn name(&self) -> &'static str {
        // What: Return the captured error class name.
        // Why: The fixture records `RangeError` for every invalid index.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return 'RangeError';
        // ```
        return "RangeError";
    }

    /// What:
    ///  Borrow the rejection message.
    /// Why:
    ///  Fixture checks compare the exact text without moving the error.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// error.message
    /// ```
    pub fn message(&self) -> &str {
        // What: Borrow the stored message text.
        // Why: The caller only reads it for comparison.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.message;
        // ```
        return self.message.as_str();
    }
}

/// What:
///  Print the rejection message alone.
/// Why:
///  `Display` matches how JavaScript prints an Error's message,
///  while the name stays available through `name`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// String(error)
/// ```
impl fmt::Display for AdjacentEditError {
    /// What:
    ///  Write the stored rejection message.
    /// Why:
    ///  Formatting an error uses its message field.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// write(error.message);
    /// ```
    fn fmt(
        &self,
        formatter: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        // What: Delegate text writing to the formatter.
        // Why: The message is already owned text.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return formatter.write_str(this.message);
        // ```
        return formatter.write_str(self.message.as_str());
    }
}

/// What:
///  Mark the edit rejection as a standard error type.
/// Why:
///  Callers can propagate it through `Box<dyn Error>` and `?` like other crate errors.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// RangeError extends Error
/// ```
impl std::error::Error for AdjacentEditError {}

/// What:
///  Resolve one `Array.prototype.with` index against the line count.
/// Why:
///  JavaScript treats a negative index as counting from the end and throws outside the list,
///  so both valid negative fixtures and rejections follow one rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const resolved = index < 0 ? lines.length + index : index;
/// if (resolved < 0 || resolved >= lines.length) throw new RangeError(`Invalid index : ${String(index)}`);
/// ```
fn resolve_with_index(
    length: usize,
    index: i64,
) -> Result<usize, AdjacentEditError> {
    // What: Convert the line count to the signed width used by JavaScript index arithmetic.
    // Why: The relative negative index rule adds the line count to the signed index.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const lengthNumber = lines.length;
    // ```
    let length_number: i64 =
        i64::try_from(length).expect("a line count fits a signed 64-bit integer");
    // What: Resolve a non-negative index directly and count a negative index from the end.
    // Why: `Array.prototype.with` uses one relative rule for every index.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const resolved = index >= 0 ? index : lengthNumber + index;
    // ```
    let resolved: i64 = if index >= 0 {
        index
    } else {
        length_number.saturating_add(index)
    };
    // What: Reject a resolved index outside the current line list.
    // Why: This is the captured RangeError branch.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (resolved < 0 || resolved >= lines.length) throw new RangeError(...);
    // ```
    if resolved < 0 || resolved >= length_number {
        return Err(AdjacentEditError::invalid_index(index));
    }
    // What: Return the validated line position.
    // Why: The caller indexes the line list with it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return resolved;
    // ```
    return Ok(resolved as usize);
}

/// What:
///  Resolve one `Array.prototype.toSpliced` start against the line count.
/// Why:
///  An insertion clamps a negative start to the first line and a start past the end to the end.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const start = relative < 0 ? Math.max(lines.length + relative, 0) : Math.min(relative, lines.length);
/// ```
fn resolve_spliced_start(
    length: usize,
    start: i64,
) -> usize {
    // What: Convert the line count to the signed width used by the start arithmetic.
    // Why: The negative start branch adds the line count.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const lengthNumber = lines.length;
    // ```
    let length_number: i64 =
        i64::try_from(length).expect("a line count fits a signed 64-bit integer");
    // What: Clamp a negative start to zero or a positive start to the list length.
    // Why: `toSpliced` inserts at the first or last position instead of rejecting.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const resolved = start < 0 ? Math.max(lengthNumber + start, 0) : Math.min(start, lengthNumber);
    // ```
    let resolved: i64 = if start < 0 {
        length_number.saturating_add(start).max(0)
    } else {
        start.min(length_number)
    };
    // What: Return the validated insertion position.
    // Why: The caller inserts before this line index, including at the end.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return resolved;
    // ```
    return resolved as usize;
}

/// What:
///  Rewrite one line through the first agent's edit.
/// Why:
///  The first preparation replaces exactly one base line and leaves the others unchanged.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function applyFirstLineEdit({ lines, at }): readonly string[] {
///   return lines.with(at, `first edit ${String(at)}`);
/// }
/// ```
///
/// Gotcha:
///  A negative line index is valid and counts from the end,
///  and the replacement label still prints the original negative index.
pub fn apply_first_line_edit(
    lines: &[String],
    at: i64,
) -> Result<Vec<String>, AdjacentEditError> {
    // What: Resolve which line the first agent rewrites.
    // Why: JavaScript `Array.prototype.with` accepts relative indexes and throws outside the list.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const resolved = at < 0 ? lines.length + at : at;
    // ```
    let resolved: usize = resolve_with_index(lines.len(), at)?;
    // What: Copy every line into the editable result.
    // Why: The edit returns a new list and leaves the base unchanged.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const edited = [...lines];
    // ```
    let mut edited: Vec<String> = lines.to_vec();
    // What: Spell the original line index as JavaScript does for the label.
    // Why: The captured fixture keeps the original index even for negative positions.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const indexText = String(at);
    // ```
    let index_text: String = javascript_number_to_string(at as f64);
    // What: Replace the resolved line with the first agent's label.
    // Why: The second agent's edit is applied to the list holding this line.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // edited[resolved] = `first edit ${indexText}`;
    // ```
    edited[resolved] = format!("{FIRST_AGENT_LABEL} edit {index_text}");
    // What: Return the edited line list.
    // Why: The caller joins or re-edits it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return edited;
    // ```
    return Ok(edited);
}

/// What:
///  Apply the second agent's adjacent edit to lines already holding the first edit.
/// Why:
///  The second preparation edits next to the first line or inserts a new line after it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function applySecondLineEdit({ lines, at, placement }): readonly string[] {
///   if (placement === 'insert') return lines.toSpliced(at + 1, 0, `second insert ${String(at + 1)}`);
///   const target = placement === 'after' ? at + 1 : at - 1;
///   return lines.with(target, `second edit ${String(target)}`);
/// }
/// ```
///
/// Gotcha:
///  `insert` clamps its start into the list,
///  while `after` and `before` use the relative `with` rule and reject an outside index.
pub fn apply_second_line_edit(
    lines: &[String],
    at: i64,
    placement: AdjacentPlacement,
) -> Result<Vec<String>, AdjacentEditError> {
    // What: Compute the line index the second agent names for an edit or insertion.
    // Why: The insert label and the after and before targets derive from the first line index.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const target = placement === 'after' ? at + 1 : at - 1;
    // ```
    let target: i64 = match placement {
        AdjacentPlacement::After => at.saturating_add(1),
        AdjacentPlacement::Before => at.saturating_sub(1),
        AdjacentPlacement::Insert => {
            // What: Compute the insertion label index as `at + 1`.
            // Why: `toSpliced` and its captured label both use the one-past position.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const insertIndex = at + 1;
            // ```
            let insert_index: i64 = at.saturating_add(1);
            // What: Resolve the clamped insertion position.
            // Why: `toSpliced` inserts at a boundary instead of throwing.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const start = Math.max(Math.min(insertIndex, lines.length), 0);
            // ```
            let start: usize = resolve_spliced_start(lines.len(), insert_index);
            // What: Copy the lines before inserting the new second-agent line.
            // Why: The edit returns a new list without changing the input.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const edited = [...lines];
            // ```
            let mut inserted: Vec<String> = lines.to_vec();
            // What: Spell the insertion index for the inserted line text.
            // Why: The captured fixture embeds `String(at + 1)` in the inserted line.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const indexText = String(insertIndex);
            // ```
            let index_text: String = javascript_number_to_string(insert_index as f64);
            // What: Insert the second agent's new line at the clamped position.
            // Why: This adds one line directly after the first edit for the seeded case.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // edited.splice(start, 0, `second insert ${indexText}`);
            // ```
            inserted.insert(start, format!("{SECOND_AGENT_LABEL} insert {index_text}"));
            // What: Return the list holding both edits.
            // Why: The caller joins it as the second agent's captured content.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return edited;
            // ```
            return Ok(inserted);
        }
    };
    // What: Resolve which existing line the second agent rewrites.
    // Why: The after and before placements share the `with` index rule.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const resolved = target < 0 ? lines.length + target : target;
    // ```
    let resolved: usize = resolve_with_index(lines.len(), target)?;
    // What: Copy the lines into the editable result.
    // Why: The edit returns a new list and leaves the input unchanged.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const edited = [...lines];
    // ```
    let mut edited: Vec<String> = lines.to_vec();
    // What: Spell the target line index for the replacement label.
    // Why: The captured fixture embeds `String(target)` in the second edit line.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const indexText = String(target);
    // ```
    let target_text: String = javascript_number_to_string(target as f64);
    // What: Replace the target line with the second agent's edit.
    // Why: The line after or before the first edit now holds the second agent's bytes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // edited[resolved] = `second edit ${targetText}`;
    // ```
    edited[resolved] = format!("{SECOND_AGENT_LABEL} edit {target_text}");
    // What: Return the list holding both edits.
    // Why: The caller joins it as the second agent's captured content.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return edited;
    // ```
    return Ok(edited);
}

/// What:
///  Build the first agent's captured content and the second agent's content holding both edits.
/// Why:
///  The scenario writes the first content before starting the first attempt and the second content before the second.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function adjacentEditContent({ baseLines, at, placement }): AdjacentEditContent {
///   const firstLines = applyFirstLineEdit({ lines: baseLines, at });
///   return {
///     first: joinLines(firstLines).toString('utf8'),
///     second: joinLines(applySecondLineEdit({ lines: firstLines, at, placement })).toString('utf8'),
///   };
/// }
/// ```
pub fn adjacent_edit_content(
    base_lines: &[String],
    at: i64,
    placement: AdjacentPlacement,
) -> Result<AdjacentEditContent, AdjacentEditError> {
    // What: Build the line list holding only the first agent's edit.
    // Why: The second agent's edit is applied on top of those lines.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const firstLines = applyFirstLineEdit({ lines: baseLines, at });
    // ```
    let first_lines: Vec<String> = apply_first_line_edit(base_lines, at)?;
    // What: Apply the second agent's adjacent edit to the first agent's lines.
    // Why: The second agent captures a file that already holds the first edit.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const secondLines = applySecondLineEdit({ lines: firstLines, at, placement });
    // ```
    let second_lines: Vec<String> = apply_second_line_edit(&first_lines, at, placement)?;
    // What: Join the first agent's lines into the canonical UTF-8 text.
    // Why: The scenario writes exact bytes for the first preparation.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const first = joinLines(firstLines).toString('utf8');
    // ```
    let first: String = String::from_utf8_lossy(&join_lines(&first_lines)).into_owned();
    // What: Join the line list holding both edits into the canonical UTF-8 text.
    // Why: The second preparation and the expected branch tip use these bytes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const second = joinLines(secondLines).toString('utf8');
    // ```
    let second: String = String::from_utf8_lossy(&join_lines(&second_lines)).into_owned();
    // What: Return both intended contents.
    // Why: Preparation checks and the tip comparison read these two strings.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { first, second };
    // ```
    return Ok(AdjacentEditContent {
        first,
        second,
    });
}

/// What:
///  Unit controls for the adjacent-edit content operations.
/// Why:
///  Keeps test functions in a sidecar file beside the production module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // see scenario_neighbor_edits_adjacent_edits_tests.rs
/// ```
#[cfg(test)]
#[path = "scenario_neighbor_edits_adjacent_edits_tests.rs"]
mod tests;

//! What:
//!  Independent hunk preparations for two agents editing one shared file.
//! Why:
//!  The shared-file scenarios need the base lines,
//!  each agent's prepared hunk and the combined text the branch holds when both hunks merge cleanly.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // overlappingSecondStart, editSharedHunk, sharedHunkContent, linesOf
//! ```

/// Import canonical line joining and splitting shared with the trace content fixture.
/// What:
///     `join_lines` appends one final LF and `split_lines` removes one trailing LF before splitting.
/// Why:
///     Prepared shared-file text uses the same canonical shape as every other scenario content.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { joinLines, splitLines } from './content-fixture.ts';
/// ```
use crate::trace_replay_content::{
    join_lines,
    split_lines,
};

/// What:
///  Inclusive range of one agent's hunk start line.
/// Why:
///  The workload draws the first and second starts from these two fixed ranges,
///  and `usize` (not `u32` or `i64`) indexes the line slice directly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SharedHunkStartRange = Readonly<{ min: number; max: number }>;
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SharedHunkStartRange {
    /// What:
    ///  First line index the seeded draw may return.
    /// Why:
    ///  `usize` matches the line array index without a cast.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// min: number;
    /// ```
    pub min: usize,
    /// What:
    ///  Last line index the seeded draw may return.
    /// Why:
    ///  `usize` lets the inclusive loop and range comparison stay the same type as `min`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// max: number;
    /// ```
    pub max: usize,
}

/// What:
///  Repository path of the shared file.
/// Why:
///  Both agents prepare edits for this one path and the expectation names it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const SHARED_PATH = 'shared.txt';
/// ```
pub const SHARED_PATH: &str = "shared.txt";

/// What:
///  Number of lines in the seeded shared file.
/// Why:
///  `usize` (not `u32` or `u64`) sizes the generated line array and indexes it directly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const SHARED_LINES = 60;
/// ```
pub const SHARED_LINES: usize = 60;

/// What:
///  Number of lines each agent rewrites.
/// Why:
///  `usize` compares with line indices without casts and sizes the hunk window.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const HUNK_LINES = 3;
/// ```
pub const HUNK_LINES: usize = 3;

/// What:
///  Inclusive range of the first agent's hunk start.
/// Why:
///  The scenario draws the first start through the seeded source from this range.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const FIRST_HUNK = { min: 2, max: 8 } as const;
/// ```
pub const FIRST_HUNK: SharedHunkStartRange = SharedHunkStartRange {
    min: 2,
    max: 8,
};

/// What:
///  Inclusive range of the second agent's far-apart hunk start.
/// Why:
///  Starts in this range leave both non-overlapping hunks inside the shared file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const FAR_HUNK = { min: 40, max: 50 } as const;
/// ```
pub const FAR_HUNK: SharedHunkStartRange = SharedHunkStartRange {
    min: 40,
    max: 50,
};

/// What:
///  Distance added to the first start for the second agent's overlapping hunk.
/// Why:
///  An offset of one line keeps the second hunk inside the first hunk for every seeded first start.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const OVERLAPPING_OFFSET = 1;
/// ```
const OVERLAPPING_OFFSET: usize = 1;

/// What:
///  Largest suffix number seeded into shared-file lines.
/// Why:
///  The workload draws one suffix from zero through this bound for each base line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const LINE_SUFFIX_MAX = 9_999;
/// ```
pub const LINE_SUFFIX_MAX: usize = 9_999;

/// What:
///  Label of the first agent and its edit text.
/// Why:
///  The prepared line suffix and the expectation map both key the first agent by this word.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const FIRST_AGENT_LABEL = 'first';
/// ```
pub const FIRST_AGENT_LABEL: &str = "first";

/// What:
///  Label of the second agent and its edit text.
/// Why:
///  The prepared line suffix and the expectation map both key the second agent by this word.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const SECOND_AGENT_LABEL = 'second';
/// ```
pub const SECOND_AGENT_LABEL: &str = "second";

/// What:
///  Content each agent prepares independently from the base.
/// Why:
///  Expectations compare captured attempts and the tip against these three texts,
///  and each field owns its `String` because it outlives the call that prepared the hunk.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SharedHunkContent = Readonly<{ first: string; second: string; combined: string }>;
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SharedHunkContent {
    /// What:
    ///  Base text with only the first agent's hunk.
    /// Why:
    ///  Owned `String` (not borrowed `&str`) reaches the expectation record after preparation returns.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// first: string;
    /// ```
    pub first: String,
    /// What:
    ///  Base text with only the second agent's hunk.
    /// Why:
    ///  Owned `String` keeps the independent second preparation beside the first.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// second: string;
    /// ```
    pub second: String,
    /// What:
    ///  Base text with both hunks applied in second-on-first order.
    /// Why:
    ///  Owned `String` lets the non-overlapping tip check compare the branch bytes directly.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// combined: string;
    /// ```
    pub combined: String,
}

/// What:
///  Compute the second agent's overlapping hunk start.
/// Why:
///  The overlapping scenario starts the second hunk one line after the first.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function overlappingSecondStart(firstFrom: number): number {
///   return firstFrom + OVERLAPPING_OFFSET;
/// }
/// ```
pub fn overlapping_second_start(first_from: usize) -> usize {
    // What: Add the fixed one-line offset to the first start.
    // Why: The returned start lies inside the first agent's three-line hunk.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return firstFrom + OVERLAPPING_OFFSET;
    // ```
    return first_from + OVERLAPPING_OFFSET;
}

/// What:
///  Rewrite a block of lines in one agent's prepared copy.
/// Why:
///  Each agent appends its own label and edited line index to exactly `HUNK_LINES` lines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function editSharedHunk({ baseLines, from, label }): readonly string[] {
///   return baseLines.map((line, index) =>
///     index >= from && index < from + HUNK_LINES ? `${line} ${label}_edit_${index}` : line);
/// }
/// ```
pub fn edit_shared_hunk(
    base_lines: &[String],
    from: usize,
    label: &str,
) -> Vec<String> {
    // What: Allocate the edited line list with the base's length.
    // Why: Every base line produces exactly one output line in the same order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const edited = [];
    // ```
    let mut edited: Vec<String> = Vec::with_capacity(base_lines.len());
    // What: Walk each line with its zero-based index.
    // Why: The hunk window selects lines by index and the suffix prints that index.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // baseLines.forEach((line, index) => { ... });
    // ```
    for (index, line) in base_lines.iter().enumerate() {
        // What: Test whether this line lies inside the half-open hunk window.
        // Why: The reference keeps indices `from <= index < from + HUNK_LINES`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const inHunk = (index >= from) && (index < from + HUNK_LINES);
        // ```
        let in_hunk: bool = (index >= from) && (index < (from + HUNK_LINES));
        if in_hunk {
            // What: Append the label and index suffix to the existing line.
            // Why: The prepared content marks whose edit it is and which line it changed.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // edited.push(`${line} ${label}_edit_${String(index)}`);
            // ```
            let replaced: String = format!("{line} {label}_edit_{index}");
            edited.push(replaced);
        } else {
            // What: Copy the untouched line into the result.
            // Why: Lines outside the hunk keep their base text.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // edited.push(line);
            // ```
            edited.push(line.clone());
        }
    }
    // What: Return the edited lines.
    // Why: The caller joins them into canonical text or applies the second hunk on top.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return edited;
    // ```
    return edited;
}

/// What:
///  Join lines into canonical UTF-8 text for a prepared hunk.
/// Why:
///  The TypeScript content fields are strings decoded from the joined `Buffer`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// joinLines(lines).toString('utf8');
/// ```
fn joined_text(lines: &[String]) -> String {
    // What: Join the lines into canonical bytes with one final LF.
    // Why: `joinLines` is the shared canonical text writer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const bytes = joinLines(lines);
    // ```
    let bytes: Vec<u8> = join_lines(lines);
    // What: Decode the bytes as lossy UTF-8 text.
    // Why: Node's `Buffer.toString('utf8')` replaces invalid sequences the same way.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return bytes.toString('utf8');
    // ```
    let text: String = String::from_utf8_lossy(bytes.as_slice()).into_owned();
    return text;
}

/// What:
///  Independently prepare each agent's hunk and their combination.
/// Why:
///  Both hunks are prepared from the base,
///  while the combined text applies the second hunk on the first agent's lines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function sharedHunkContent({ baseLines, firstFrom, secondFrom }): SharedHunkContent {
///   const firstLines = editSharedHunk({ baseLines, from: firstFrom, label: FIRST_AGENT_LABEL });
///   const secondLines = editSharedHunk({ baseLines, from: secondFrom, label: SECOND_AGENT_LABEL });
///   const combinedLines = editSharedHunk({ baseLines: firstLines, from: secondFrom, label: SECOND_AGENT_LABEL });
///   return { first: joinLines(firstLines).toString('utf8'), second: joinLines(secondLines).toString('utf8'), combined: joinLines(combinedLines).toString('utf8') };
/// }
/// ```
pub fn shared_hunk_content(
    base_lines: &[String],
    first_from: usize,
    second_from: usize,
) -> SharedHunkContent {
    // What: Prepare the first agent's lines from the untouched base.
    // Why: The first attempt captures only the first agent's edit.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const firstLines = editSharedHunk({ baseLines, from: firstFrom, label: FIRST_AGENT_LABEL });
    // ```
    let first_lines: Vec<String> = edit_shared_hunk(base_lines, first_from, FIRST_AGENT_LABEL);
    // What: Prepare the second agent's lines from the untouched base.
    // Why: Independent preparation must not contain the first agent's edit.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const secondLines = editSharedHunk({ baseLines, from: secondFrom, label: SECOND_AGENT_LABEL });
    // ```
    let second_lines: Vec<String> = edit_shared_hunk(base_lines, second_from, SECOND_AGENT_LABEL);
    // What: Apply the second agent's hunk on top of the first agent's lines.
    // Why: This is the branch text when both independent hunks merge cleanly.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const combinedLines = editSharedHunk({ baseLines: firstLines, from: secondFrom, label: SECOND_AGENT_LABEL });
    // ```
    let combined_lines: Vec<String> =
        edit_shared_hunk(first_lines.as_slice(), second_from, SECOND_AGENT_LABEL);
    // What: Decode each prepared line list into canonical text.
    // Why: The Scenario expectations compare captured and tip strings against these three texts.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { first: joinLines(firstLines).toString('utf8'), second: joinLines(secondLines).toString('utf8'), combined: joinLines(combinedLines).toString('utf8') };
    // ```
    let first: String = joined_text(first_lines.as_slice());
    let second: String = joined_text(second_lines.as_slice());
    let combined: String = joined_text(combined_lines.as_slice());
    // What: Return the three prepared texts.
    // Why: Callers compare attempts and the tip against them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { first, second, combined };
    // ```
    return SharedHunkContent {
        first,
        second,
        combined,
    };
}

/// What:
///  Split canonical text into lines without terminators.
/// Why:
///  Scenarios and controls decode prepared hunk text back into line arrays for inspection.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function linesOf(text: string): readonly string[] {
///   return splitLines(Buffer.from(text));
/// }
/// ```
pub fn lines_of(text: &str) -> Vec<String> {
    // What: Pass the string's UTF-8 bytes to the shared line splitter.
    // Why: `Buffer.from(text)` also uses UTF-8 bytes and strips one trailing LF before splitting.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return splitLines(Buffer.from(text));
    // ```
    return split_lines(text.as_bytes());
}

/// What:
///  Unit controls for the shared-file hunk content helpers.
/// Why:
///  Keeps test functions in a sidecar file as the repository's Rust rules require.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // see scenario_file_hunks_tests.rs
/// ```
#[cfg(test)]
#[path = "scenario_file_hunks_tests.rs"]
mod tests;

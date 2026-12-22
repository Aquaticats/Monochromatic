//! What:
//!  Deterministic synthetic file contents for trace replay.
//! Why:
//!  Replayed commits need bytes that end with exactly one LF and contain no CR,
//!  so the wrapper's final-newline normalization never changes captured bytes,
//!  and binary bytes start with NUL so Git treats them as binary.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // synthesizeLine, joinLines, splitLines, synthesizeText, editText, synthesizeBinary
//! ```

/// Import the array slice rules for JavaScript relative end indices.
/// What:
///     `javascript_slice_bounds` resolves `Array.prototype.slice` endpoints,
///     a sibling of manual `min` and `max` clamping.
/// Why:
///     `editText` slices current lines with potentially negative start indices,
///     so this helper keeps the negative-index rule in one place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { javascriptSliceBounds } from './trace-replay-array-slice';
/// ```
use crate::trace_replay_array_slice::javascript_slice_bounds;
/// Import the deterministic random source these generators draw from.
/// What:
///     `SeededRandom` is the Mulberry32 generator whose `next_float`,
///     `integer` and `pick` advance one shared state in draw order.
///     `SeededRandomError` is the error returned when an integer range is not a valid JS range.
/// Why:
///     Every synthesized line and byte consumes draws in the same order as the TypeScript reference,
///     and fractional deleted counts propagate the captured integer range error unchanged.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { SeededRandom } from './seeded-random-fixture';
/// import { SeededRandomError } from './seeded-random-fixture';
/// ```
use crate::seeded_random::{
    SeededRandom,
    SeededRandomError,
};
/// Import JavaScript number spelling for generated number words.
/// What:
///     `javascript_number_to_string` formats a float as ECMAScript `String(value)` does.
/// Why:
///     Generated lines embed integer draws and must spell them like the reference template string.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { javascript_number_to_string } from './seeded-random-number-text';
/// ```
use crate::seeded_random_number_text::{
    MAX_SAFE_INTEGER,
    javascript_number_to_string,
};

/// What:
///  Word pool for synthetic lines.
/// Why:
///  Lines choose readable fixed words so generated text stays deterministic and small.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const WORDS = ['alpha', 'bravo', 'commit', 'delta', 'echo', 'index', 'lock', 'merge', 'oscar', 'prepare', 'ref', 'tree'];
/// ```
const WORDS: [&str; 12] = [
    "alpha",
    "bravo",
    "commit",
    "delta",
    "echo",
    "index",
    "lock",
    "merge",
    "oscar",
    "prepare",
    "ref",
    "tree",
];
/// What:
///  Largest synthesized text size in bytes.
/// Why:
///  Trace sizes above it are capped to bound container memory,
///  matching `MAX_TEXT_BYTES` in the TypeScript module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const MAX_TEXT_BYTES = 32_768;
/// ```
pub const MAX_TEXT_BYTES: usize = 32_768;
/// What:
///  Largest synthesized binary size in bytes.
/// Why:
///  Trace sizes above it are capped to bound container memory,
///  matching `MAX_BINARY_BYTES` in the TypeScript module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const MAX_BINARY_BYTES = 8_192;
/// ```
pub const MAX_BINARY_BYTES: usize = 8_192;
/// What:
///  Average synthetic line length used to turn byte sizes into line counts.
/// Why:
///  `synthesizeText` divides the capped size by this number before rounding up.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const AVERAGE_LINE_BYTES = 40;
/// ```
const AVERAGE_LINE_BYTES: f64 = 40.0;
/// What:
///  Share of synthetic words that are numbers.
/// Why:
///  `synthesizeLine` compares one float draw against this share before choosing a number word.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NUMBER_WORD_SHARE = 0.25;
/// ```
const NUMBER_WORD_SHARE: f64 = 0.25;
/// What:
///  Largest number word.
/// Why:
///  Number words draw inclusively from zero through this value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NUMBER_WORD_MAX = 999;
/// ```
const NUMBER_WORD_MAX: f64 = 999.0;
/// What:
///  Largest byte value drawn for binary payloads.
/// Why:
///  Binary payload bytes draw inclusively from zero through this value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BYTE_MAX = 255;
/// ```
const BYTE_MAX: f64 = 255.0;

/// What:
///  Compute JavaScript `Math.min` over two numbers.
/// Why:
///  Rust `f64::min` ignores a NaN operand while JavaScript `Math.min` returns NaN,
///  and generated sizes must keep the reference answer for every number.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Math.min(left, right)
/// ```
fn javascript_min(
    left: f64,
    right: f64,
) -> f64 {
    // What: Return NaN when either operand is NaN.
    // Why: ECMAScript `Math.min` propagates NaN instead of choosing the other number.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (Number.isNaN(left) || Number.isNaN(right)) return Number.NaN;
    // ```
    if left.is_nan() || right.is_nan() {
        // What: `f64::NAN` constructs the special not-a-number float value.
        // Why: Returning it keeps later arithmetic and array-length coercion faithful to JavaScript.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return Number.NaN;
        // ```
        return f64::NAN;
    }
    // What: Return the smaller finite or infinite operand.
    // Why: `Math.min` chooses the numerically smaller value.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return left < right ? left : right;
    // ```
    return if left < right { left } else { right };
}

/// What:
///  Compute JavaScript `Math.max` over two numbers.
/// Why:
///  Rust `f64::max` ignores a NaN operand while JavaScript `Math.max` returns NaN,
///  and generated sizes must keep the reference answer for every number.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Math.max(left, right)
/// ```
fn javascript_max(
    left: f64,
    right: f64,
) -> f64 {
    // What: Return NaN when either operand is NaN.
    // Why: ECMAScript `Math.max` propagates NaN instead of choosing the other number.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (Number.isNaN(left) || Number.isNaN(right)) return Number.NaN;
    // ```
    if left.is_nan() || right.is_nan() {
        // What: `f64::NAN` constructs the special not-a-number float value.
        // Why: Returning it keeps later arithmetic and array-length coercion faithful to JavaScript.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return Number.NaN;
        // ```
        return f64::NAN;
    }
    // What: Return the larger finite or infinite operand.
    // Why: `Math.max` chooses the numerically larger value.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return left > right ? left : right;
    // ```
    return if left > right { left } else { right };
}

/// What:
///  Coerce a JavaScript number to an array length as `Array.from({ length })` does.
/// Why:
///  Captures pin fractional positive counts to their truncated length and negative or NaN counts to zero,
///  so generated line and byte loops must apply JavaScript `ToLength`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function toLength(value: number): number {
///   if (Number.isNaN(value) || value <= 0) return 0;
///   if (!Number.isFinite(value)) return Number.MAX_SAFE_INTEGER;
///   return Math.min(Math.trunc(value), Number.MAX_SAFE_INTEGER);
/// }
/// ```
fn array_length_of(value: f64) -> usize {
    // What: NaN and non-positive counts produce no elements.
    // Why: `Array.from({ length: NaN })` and negative lengths both yield an empty array.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (Number.isNaN(value) || value <= 0) return 0;
    // ```
    if value.is_nan() || value <= 0.0 {
        // What: Return the zero element count.
        // Why: The loop then allocates and visits nothing.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return 0;
        // ```
        return 0;
    }
    // What: Clamp positive infinity and huge finite values to the JavaScript safe integer bound.
    // Why: ECMAScript array-like lengths never exceed `MAX_SAFE_INTEGER`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const clamped = Number.isFinite(value) ? Math.min(Math.trunc(value), Number.MAX_SAFE_INTEGER) : Number.MAX_SAFE_INTEGER;
    // ```
    let clamped: f64 = if value.is_infinite() {
        MAX_SAFE_INTEGER
    } else {
        // What: Truncate the fractional part toward zero.
        // Why: `Array.from({ length: 2.5 })` produces two entries.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const truncated = Math.trunc(value);
        // ```
        let truncated: f64 = value.trunc();
        if truncated > MAX_SAFE_INTEGER {
            MAX_SAFE_INTEGER
        } else {
            truncated
        }
    };
    // What: Convert the clamped non-negative safe length to `usize`.
    // Why: `usize` is the loop count type, a sibling of `u32` and `i64`,
    //  and all these test values fit the target pointer width.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return clamped;
    // ```
    return clamped as usize;
}

/// What:
///  Synthesize one line without its terminator.
/// Why:
///  Lines combine a seeded count of number words and pool words,
///  and every draw advances the shared source in a fixed order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function synthesizeLine(random: SeededRandom): string
/// ```
pub fn synthesize_line(random: &mut SeededRandom) -> Result<String, SeededRandomError> {
    // What: Draw the number of words in this line inclusively from two through seven.
    // Why: This is the first draw of one line and bounds the word loop.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const count = random.integer({ min: 2, max: 7 });
    // ```
    let word_count: i64 = random.integer(
        2.0,
        7.0,
    )?;
    // What: Convert the validated count to `usize` for the loop and capacity.
    // Why: The draw is in `2..=7`, and `usize` is the loop count type here.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const count = Number(wordCount);
    // ```
    let count: usize = word_count as usize;
    // What: Collect the chosen words in order.
    // Why: Joining them with spaces reproduces the line text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const words = [];
    // ```
    let mut words: Vec<String> = Vec::with_capacity(count);
    for _ in 0..count {
        // What: Draw one float to choose between a number word and a pool word.
        // Why: `random.next() < NUMBER_WORD_SHARE` consumes one draw before either branch draws again.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const choice = random.next();
        // ```
        let choice: f64 = random.next_float();
        if choice < NUMBER_WORD_SHARE {
            // What: Draw a number word inclusively from zero through 999.
            // Why: This is the second draw for a number word and supplies its decimal digits.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const number = random.integer({ min: 0, max: 999 });
            // ```
            let number: i64 = random.integer(
                0.0,
                NUMBER_WORD_MAX,
            )?;
            // What: Spell the integer as JavaScript `String` would.
            // Why: The reference template string converts the JS number with its own spelling.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const text = String(number);
            // ```
            let number_text: String = javascript_number_to_string(number as f64);
            // What: Append the spelled number to the line's words.
            // Why: The joined output needs every chosen word in draw order.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // words.push(text);
            // ```
            words.push(number_text);
        } else {
            // What: Pick one pool word through an inclusive draw over the pool indices.
            // Why: This is the second draw for a pool word and `pick` refuses no non-empty pool.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const picked = random.pick(WORDS);
            // ```
            let picked: &&str = random.pick(&WORDS)?;
            // What: Own a copy of the picked word so the output owns its strings.
            // Why: `.to_owned()` produces an owned `String`, a sibling of the borrowed `&str` slice.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // words.push(picked);
            // ```
            words.push((*picked).to_owned());
        }
    }
    // What: Join the words with single spaces and return the line text.
    // Why: The reference joins with a space and adds no terminator.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return words.join(' ');
    // ```
    return Ok(words.join(" "));
}

/// What:
///  Join lines into canonical text with exactly one final LF.
/// Why:
///  This is the byte form every text generator returns,
///  and an empty list still yields the literal line `empty`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function joinLines(lines: readonly string[]): Buffer {
///   return Buffer.from(`${(lines.length === 0 ? ['empty'] : lines).join('\n')}\n`);
/// }
/// ```
pub fn join_lines(lines: &[String]) -> Vec<u8> {
    // What: Build the joined text, substituting `empty` for an empty list.
    // Why: `joinLines([])` is the captured bytes `empty\n`, not a bare newline.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let text = (lines.length === 0 ? ['empty'] : lines).join('\n');
    // ```
    let mut joined: String = if lines.is_empty() {
        String::from("empty")
    } else {
        lines.join("\n")
    };
    // What: Append the single canonical line terminator.
    // Why: Every canonical text ends with exactly one LF.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // text += '\n';
    // ```
    joined.push('\n');
    // What: Convert the UTF-8 text into bytes.
    // Why: The callers write and compare file bytes, and a JavaScript `Buffer` holds bytes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return Buffer.from(text, 'utf8');
    // ```
    return joined.into_bytes();
}

/// What:
///  Split canonical or raw text bytes into lines without terminators.
/// Why:
///  `editText` edits line arrays,
///  and the reference decodes UTF-8 with replacement and splits on LF.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function splitLines(bytes: Buffer): readonly string[] {
///   const text = bytes.toString('utf8');
///   return (text.endsWith('\n') ? text.slice(0, -1) : text).split('\n');
/// }
/// ```
pub fn split_lines(bytes: &[u8]) -> Vec<String> {
    // What: Decode the bytes as UTF-8, replacing invalid sequences with U+FFFD.
    // Why: Node's `bytes.toString('utf8')` uses the same replacement policy as lossy UTF-8 decoding.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const decoded = bytes.toString('utf8');
    // ```
    let decoded: std::borrow::Cow<'_, str> = String::from_utf8_lossy(bytes);
    // What: Borrow the decoded string slice for splitting.
    // Why: The next step only reads the text and allocates owned lines.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const text = decoded;
    // ```
    let text: &str = decoded.as_ref();
    // What: Drop one trailing LF when present before splitting.
    // Why: The reference trims exactly one final LF so `a\nb\n` becomes two lines and `a\n\n` keeps a blank last line.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const trimmed = text.endsWith('\n') ? text.slice(0, -1) : text;
    // ```
    let trimmed: &str = text.strip_suffix('\n').unwrap_or(text);
    // What: Split on LF into owned lines and return them.
    // Why: The edit routine replaces lines by index and joins them again.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return trimmed.split('\n');
    // ```
    return trimmed.split('\n').map(str::to_owned).collect();
}

/// What:
///  Synthesize canonical text of roughly a target size.
/// Why:
///  Scenario files need deterministic text sized from trace shapes,
///  with the cap bounding allocation and the size divided by the average line length.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function synthesizeText({ random, size }): Buffer
/// ```
pub fn synthesize_text(
    random: &mut SeededRandom,
    size: f64,
) -> Result<Vec<u8>, SeededRandomError> {
    // What: Cap the target size at the text limit.
    // Why: Trace sizes above the cap are bounded to limit memory.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const bounded = Math.min(size, MAX_TEXT_BYTES);
    // ```
    let bounded: f64 = javascript_min(
        size,
        MAX_TEXT_BYTES as f64,
    );
    // What: Divide the capped size by the average line length and round up.
    // Why: The line count approximates the target byte size.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const rounded = Math.ceil(bounded / AVERAGE_LINE_BYTES);
    // ```
    let rounded: f64 = (bounded / AVERAGE_LINE_BYTES).ceil();
    // What: Require at least one line.
    // Why: Even a zero or negative size gets one synthesized line before joining.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const linesNumber = Math.max(1, rounded);
    // ```
    let lines_number: f64 = javascript_max(
        1.0,
        rounded,
    );
    // What: Coerce the line count through JavaScript array-length rules.
    // Why: `Array.from({ length })` truncates fractions and yields zero lines for NaN.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const lines = Array.from({ length: linesNumber });
    // ```
    let line_count: usize = array_length_of(lines_number);
    // What: Generate each line in order.
    // Why: Every line consumes its own draws from the shared source.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const lines = Array.from({ length: lineCount }, () => synthesizeLine(random));
    // ```
    let mut lines: Vec<String> = Vec::with_capacity(line_count);
    for _ in 0..line_count {
        // What: Synthesize the next line.
        // Why: The joined text needs every generated line in draw order.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // lines.push(synthesizeLine(random));
        // ```
        lines.push(synthesize_line(random)?);
    }
    // What: Join the generated lines into canonical text bytes.
    // Why: The returned buffer is what replay writes to the worktree.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return joinLines(lines);
    // ```
    return Ok(join_lines(&lines));
}

/// What:
///  Replace a block of lines in current text and keep canonical termination.
/// Why:
///  Modification replay must always produce different canonical text,
///  with a seeded edit position and at least one inserted line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function editText({ random, current, added, deleted }): Buffer
/// ```
pub fn edit_text(
    random: &mut SeededRandom,
    current: &[u8],
    added: f64,
    deleted: f64,
) -> Result<Vec<u8>, SeededRandomError> {
    // What: Split the current bytes into line strings.
    // Why: Editing works on line arrays so the final newline stays canonical.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const lines = splitLines(current);
    // ```
    let lines: Vec<String> = split_lines(current);
    // What: Count the current lines as a JavaScript number.
    // Why: Both removal and edit position arithmetic use double values in the reference.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const lineCount = lines.length;
    // ```
    let line_count: usize = lines.len();
    // What: Bound the removed line count by what currently exists.
    // Why: Removing more lines than present cannot underflow the position range.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const removeCount = Math.min(deleted, lines.length);
    // ```
    let remove_count: f64 = javascript_min(
        deleted,
        line_count as f64,
    );
    // What: Compute the largest valid edit position after the removal.
    // Why: The reference draws `at` inclusively from zero through `lines.length - removeCount`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const maxAt = lines.length - removeCount;
    // ```
    let max_at: f64 = (line_count as f64) - remove_count;
    // What: Draw the edit position inclusively.
    // Why: This is the next draw after splitting,
    //  and a fractional bound raises the captured integer range error.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const at = random.integer({ min: 0, max: maxAt });
    // ```
    let at_drawn: i64 = random.integer(
        0.0,
        max_at,
    )?;
    // What: Widen the drawn edit position to a JavaScript number.
    // Why: Slice arithmetic below uses double endpoints like the reference.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const at = atDrawn;
    // ```
    let at: f64 = at_drawn as f64;
    // What: Bound the requested inserted line count by the per-file line cap.
    // Why: `added` above the cap is truncated by `Array.from`, while at least one line is intended.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const insertedNumber = Math.max(1, Math.min(added, MAX_TEXT_BYTES / AVERAGE_LINE_BYTES));
    // ```
    let inserted_number: f64 = javascript_max(
        1.0,
        javascript_min(
            added,
            MAX_TEXT_BYTES as f64 / AVERAGE_LINE_BYTES,
        ),
    );
    // What: Coerce the inserted count through array-length rules.
    // Why: `Array.from` truncates a fractional count and yields no lines for NaN.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const insertedCount = toLength(insertedNumber);
    // ```
    let inserted_count: usize = array_length_of(inserted_number);
    // What: Collect the inserted lines in draw order.
    // Why: The inserted block replaces the removed lines in the joined result.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const inserted = [];
    // ```
    let mut inserted: Vec<String> = Vec::with_capacity(inserted_count);
    for _ in 0..inserted_count {
        // What: Synthesize the inserted line text before its suffix draw.
        // Why: The reference evaluates `synthesizeLine(random)` first inside the template string.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const line = synthesizeLine(random);
        // ```
        let line: String = synthesize_line(random)?;
        // What: Draw the numeric suffix inclusively from zero through one million.
        // Why: This is the second draw for one inserted line, after the line words.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const suffix = random.integer({ min: 0, max: 1_000_000 });
        // ```
        let suffix_drawn: i64 = random.integer(
            0.0,
            1_000_000.0,
        )?;
        // What: Spell the suffix as JavaScript `String` would.
        // Why: The inserted line template appends the JS number spelling.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const suffixText = String(suffix);
        // ```
        let suffix_text: String = javascript_number_to_string(suffix_drawn as f64);
        // What: Form the inserted line as line text, one space, and suffix.
        // Why: This exact shape is what the reference pushes into the inserted array.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // inserted.push(`${line} ${suffixText}`);
        // ```
        inserted.push(format!("{line} {suffix_text}"));
    }
    // What: Resolve the head slice range before the edit.
    // Why: `lines.slice(0, at)` keeps the lines before the edit position.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const head = lines.slice(0, at);
    // ```
    let head_range: std::ops::Range<usize> = javascript_slice_bounds(
        0.0,
        at,
        line_count,
    );
    // What: Compute the tail start index after removed lines.
    // Why: `lines.slice(at + removeCount)` starts after the removed block.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const tailStart = at + removeCount;
    // ```
    let tail_start: f64 = at + remove_count;
    // What: Resolve the tail slice range through the current length.
    // Why: A negative start counts back from the end while a large start empties the tail.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const tail = lines.slice(tailStart);
    // ```
    let tail_range: std::ops::Range<usize> = javascript_slice_bounds(
        tail_start,
        line_count as f64,
        line_count,
    );
    // What: Build the edited line list from head, inserted lines and tail.
    // Why: The returned canonical text replaces exactly the removed block.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const edited = [...lines.slice(0, at), ...inserted, ...lines.slice(at + removeCount)];
    // ```
    let mut edited_lines: Vec<String> = Vec::new();
    edited_lines.extend_from_slice(&lines[head_range]);
    edited_lines.extend(inserted);
    edited_lines.extend_from_slice(&lines[tail_range]);
    // What: Join the edited lines into canonical bytes.
    // Why: The output always ends with one LF and stays valid for final-newline normalization.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return joinLines(edited);
    // ```
    return Ok(join_lines(&edited_lines));
}

/// What:
///  Synthesize binary bytes that start with NUL.
/// Why:
///  Replay writes binary payloads for binary changes,
///  and a leading NUL makes both Git and final-newline normalization treat the bytes as binary.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function synthesizeBinary({ random, size }): Buffer
/// ```
pub fn synthesize_binary(
    random: &mut SeededRandom,
    size: f64,
) -> Result<Vec<u8>, SeededRandomError> {
    // What: Cap the binary target size at the binary limit.
    // Why: Trace sizes above the cap are bounded to limit memory.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const bounded = Math.min(size, MAX_BINARY_BYTES);
    // ```
    let bounded: f64 = javascript_min(
        size,
        MAX_BINARY_BYTES as f64,
    );
    // What: Require at least two bytes so the NUL marker leaves room for payload.
    // Why: The reference clamps the length below at two before constructing the array.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const lengthNumber = Math.max(2, bounded);
    // ```
    let length_number: f64 = javascript_max(
        2.0,
        bounded,
    );
    // What: Coerce the length through JavaScript array-length rules.
    // Why: `Array.from` truncates a fractional length and yields zero bytes for NaN.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const length = toLength(lengthNumber);
    // ```
    let length: usize = array_length_of(length_number);
    // What: Collect the synthesized bytes.
    // Why: The returned vector is the file content written for the change.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const bytes = [];
    // ```
    let mut bytes: Vec<u8> = Vec::with_capacity(length);
    for index in 0..length {
        // What: Write the leading NUL for the first byte and draw a payload byte otherwise.
        // Why: Index zero never consumes a random draw, matching the reference callback.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // bytes.push(index === 0 ? 0 : random.integer({ min: 0, max: 255 }));
        // ```
        if index == 0 {
            // What: Push the NUL marker byte.
            // Why: The first byte marks the payload as binary.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // bytes.push(0);
            // ```
            bytes.push(0);
        } else {
            // What: Draw a payload byte inclusively from zero through 255.
            // Why: Every payload position consumes exactly one integer draw.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const value = random.integer({ min: 0, max: 255 });
            // ```
            let value: i64 = random.integer(
                0.0,
                BYTE_MAX,
            )?;
            // What: Narrow the validated draw to one byte and append it.
            // Why: `u8` is the byte element type, a sibling of `i64` and `u32`,
            //  and the draw range is exactly `0..=255`.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // bytes.push(value & 0xFF);
            // ```
            bytes.push(value as u8);
        }
    }
    // What: Return the synthesized byte vector.
    // Why: Callers write it as the change content.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return Buffer.from(bytes);
    // ```
    return Ok(bytes);
}

/// What:
///  Unit tests for content synthesis against the captured TypeScript corpus.
/// Why:
///  Keeps test functions in a sidecar file as the repository's Rust rules require.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // see trace_replay_content_tests.rs
/// ```
#[cfg(test)]
#[path = "trace_replay_content_tests.rs"]
mod tests;

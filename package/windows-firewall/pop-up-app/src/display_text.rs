//! What:
//!     Turns stranger-supplied names,
//!     paths and signer text into safe display words,
//!     and writes the fixed sentences the pop-up shows.
//! Why:
//!     A file name can carry control characters,
//!     line breaks,
//!     direction marks or enormous length;
//!     the layout must stay exactly one heading,
//!     one sentence,
//!     one path area and one signer line.
//! 
//! In TS you'd write (pseudocode):
//! ```ts
//! function cleanDisplayText(input: string): string;
//! function displayPath(input: string): string;
//! function messageSentence(connection: Connection): string;
//! function signerSentence(signer: string | null): string;
//! ```

/// Import the connection shape and protocol so the sentence names them.
/// What:
///     `crate::question::Connection` is the typed outgoing value,
///     and `Protocol` tells TCP from UDP.
/// Why:
///     The sentence depends on the connection's address,
/// port and protocol,
///     so it must see the parsed connection rather than a loose string.
/// 
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Connection, Protocol } from './question';
/// ```
use crate::question::{
    Connection,
    Protocol,
};

/// What:
///     `enum Cleaned` says what one input character becomes on screen.
/// Why:
///     Control and direction characters are handled differently from ordinary characters,
///     and a tiny enum keeps that decision in one match.
/// 
/// In TS you'd write (pseudocode):
/// ```ts
/// type Cleaned = { kind: 'keep'; value: string } | { kind: 'space' } | { kind: 'drop' };
/// ```
enum Cleaned {
    /// What:
    ///     `Cleaned::Keep(char)` carries a visible character through unchanged.
    /// Why:
    ///     Ordinary letters,
    ///     digits and punctuation must keep their exact text,
    ///     including characters like `é`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // { kind: 'keep', value: c }
    /// ```
    Keep(
        /// What:
        ///     `char` is the visible character kept unchanged.
        /// Why:
        ///     Ordinary text must pass through with its exact character.
        ///
        /// In TS you'd write (pseudocode):
        /// ```ts
        /// // c
        /// ```
        char,
    ),
    /// What:
    ///     `Cleaned::Space` marks a control or line-break character that becomes one collapsed space.
    /// Why:
    ///     A stranger name with a newline or tab must read as ordinary words on
    ///     one line rather than moving the layout or forging a new line.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // { kind: 'space' }
    /// ```
    Space,
    /// What:
    ///     `Cleaned::Drop` marks a direction mark,
    ///     zero-width mark or other invisible format character that disappears without leaving a gap.
    /// Why:
    ///     Invisible format marks must not reorder or join visible words.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // { kind: 'drop' }
    /// ```
    Drop,
}

/// What:
///     `fn classify(character: char) -> Cleaned` decides the display fate of one character.
/// Why:
///     Separating the decision from the accumulation loop makes the character ranges reviewable in one place.
/// 
/// In TS you'd write (pseudocode):
/// ```ts
/// function classify(c: string): Cleaned
/// ```
fn classify(character: char) -> Cleaned {
    // What: Drop invisible direction and format marks before they can reorder
    //       how the rest of the line is painted.
    // Why: Text direction marks can visually flip text and hide parts of a path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (isDirectionOrFormatMark(c)) return { kind: 'drop' };
    // ```
    if is_direction_or_format_mark(character) {
        // What: Return the drop decision for this invisible character.
        // Why: It must not leave a visible gap or affect neighbours.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { kind: 'drop' };
        // ```
        return Cleaned::Drop;
    }
    // What: Treat control characters and every kind of whitespace as a space.
    // Why: A newline, tab, carriage return or line separator must not create a
    //      second visual line or shift the layout.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (c.isControl() || /\s/.test(c)) return { kind: 'space' };
    // ```
    if character.is_control() || character.is_whitespace() {
        // What: Return the collapsed-space decision.
        // Why: The loop collapses repeated spaces to one.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { kind: 'space' };
        // ```
        return Cleaned::Space;
    }
    // What: Keep every other character exactly as given.
    // Why: The path's real letters, digits and symbols must survive unchanged.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { kind: 'keep', value: c };
    // ```
    return Cleaned::Keep(character);
}

/// What:
///     `fn is_direction_or_format_mark(character: char) -> bool` recognises bidi marks,
///     overrides,
///     isolates and invisible format characters.
/// Why:
///     These characters are invisible in source but change text order or hide content,
///     so cleaning strips them without a trace.
/// 
/// In TS you'd write (pseudocode):
/// ```ts
/// function isDirectionOrFormatMark(c: string): boolean
/// ```
fn is_direction_or_format_mark(character: char) -> bool {
    // What: Read the character's Unicode scalar value as a number.
    // Why: The invisible mark ranges are compared as exact scalar values.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const value = c.codePointAt(0);
    // ```
    let value = u32::from(character);
    // What: Check the listed invisible ranges and individual format marks.
    // Why: Direction marks and zero-width joiners are not all in one contiguous
    //      block, so each named range is tested.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return value === 0xAD || value === 0x61C || (value >= 0x200B && value <= 0x200F) || ...;
    // ```
    let listed = matches!(
        value,
        0x00AD
            | 0x061C
            | 0x180E
            | 0x200B..=0x200F
            | 0x202A..=0x202E
            | 0x2060..=0x206F
            | 0xFEFF
            | 0xFFF9..=0xFFFB
            | 0x110BD
            | 0x110CD
            | 0x13430..=0x1343F
            | 0x1BCA0..=0x1BCA3
            | 0x1D173..=0x1D17A
            | 0xE0001
            | 0xE0020..=0xE007F
    );
    // What: Hand back whether the value fell in an invisible range.
    // Why: The caller turns that answer into the drop decision.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return listed;
    // ```
    return listed;
}

/// What:
///     `fn clean_display_text(input: &str) -> String` strips invisible marks and
///     collapses control or line-break runs into single spaces.
/// Why:
///     Names and paths come from strangers' files;
///     this keeps their visible text
///     while guaranteeing one line's worth of layout for every input.
/// 
/// In TS you'd write (pseudocode):
/// ```ts
/// function cleanDisplayText(input: string): string
/// ```
pub fn clean_display_text(input: &str) -> String {
    // What: Accumulate the cleaned text into an owned string.
    // Why: The input may be freed before the window paints, so the result owns
    //      its characters.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let result = '';
    // ```
    let mut result = String::new();
    // What: Remember whether a space is waiting to be written.
    // Why: Collapsing runs of spaces, newlines and tabs to one space keeps the
    //      visual line count fixed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let pendingSpace = false;
    // ```
    let mut pending_space = false;
    // What: Visit each Unicode character, including multi-byte ones, one at a time.
    // Why: Cutting text bytes could split `é`; characters are read whole.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const character of input) { ... }
    // ```
    for character in input.chars() {
        // What: Classify this character before writing anything.
        // Why: Invisible and control characters need different handling.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const decision = classify(character);
        // ```
        let decision = classify(character);
        // What: Act on the classification.
        // Why: Keep characters append, spaces collapse, drops do nothing.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // switch (decision.kind) { ... }
        // ```
        match decision {
            // What: A visible character ends any pending space run.
            // Why: The one collapsed space goes between two visible characters,
            //      never at the start.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // case 'keep': if (pendingSpace && result.length > 0) result += ' '; pendingSpace = false; result += c;
            // ```
            Cleaned::Keep(visible) => {
                // What: Write one space if a whitespace run separates two visible
                //       parts and something was already written.
                // Why: Leading spaces are removed and internal whitespace is kept
                //      as a single separating space.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // if (pendingSpace && result.length > 0) result.push(' ');
                // ```
                if pending_space && !result.is_empty() {
                    // What: Append the single pending space.
                    // Why: Words in a path stay separated after cleaning.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // result += ' ';
                    // ```
                    result.push(' ');
                }
                // What: Clear the pending-space marker.
                // Why: The run has now been spent on one space.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // pendingSpace = false;
                // ```
                pending_space = false;
                // What: Append the visible character itself.
                // Why: The path's real text must be shown whole.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // result += visible;
                // ```
                result.push(visible);
            }
            // What: Remember that a space is waiting.
            // Why: Consecutive line breaks or tabs collapse to one space.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // case 'space': pendingSpace = true; break;
            // ```
            Cleaned::Space => {
                // What: Mark one pending space for the next visible character.
                // Why: The loop only emits it when another visible part follows.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // pendingSpace = true;
                // ```
                pending_space = true;
            }
            // What: Ignore an invisible format character completely.
            // Why: It must neither show nor create a gap in the text.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // case 'drop': break;
            // ```
            Cleaned::Drop => {}
        }
    }
    // What: Return the cleaned text without trailing spaces.
    // Why: Trailing whitespace is not part of any visible word.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return result;
    // ```
    return result;
}

/// What:
///     `const PATH_DISPLAY_MAX_CHARS` bounds how many characters of a path are shown.
/// Why:
///     Four lines of twelve-pixel text fit comfortably below this count,
///     so the end of a shortened path stays visible.
/// 
/// In TS you'd write (pseudocode):
/// ```ts
/// const PATH_DISPLAY_MAX_CHARS = 140;
/// ```
const PATH_DISPLAY_MAX_CHARS: usize = 140;

/// What:
///     `const PATH_HEAD_TARGET_CHARS` is the preferred length of the kept beginning.
/// Why:
///     Keeping the drive and first folders identifies the path,
///     while leaving the rest for the last folder and file name.
/// 
/// In TS you'd write (pseudocode):
/// ```ts
/// const PATH_HEAD_TARGET_CHARS = 44;
/// ```
const PATH_HEAD_TARGET_CHARS: usize = 44;

/// What:
///     `const PATH_MIDDLE_MARKER` marks where path text was left out.
/// Why:
///     The three dots show the middle was shortened without using a glyph fonts may miss.
/// 
/// In TS you'd write (pseudocode):
/// ```ts
/// const PATH_MIDDLE_MARKER = '...';
/// ```
const PATH_MIDDLE_MARKER: &str = "...";

/// What:
///     `fn is_path_separator(character: char) -> bool` recognises both Windows and slash separators.
/// Why:
///     Shortening cuts at a folder boundary so no folder name is split in half.
/// 
/// In TS you'd write (pseudocode):
/// ```ts
/// function isPathSeparator(c: string): boolean
/// ```
fn is_path_separator(character: char) -> bool {
    // What: Treat backslash and slash as separators.
    // Why: Paths from Windows and from tests can use either.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return c === '\\' || c === '/';
    // ```
    return matches!(character, '\\' | '/');
}

/// What:
///     `fn display_path(input: &str) -> String` cleans a path and shortens an overlong one
///     in its middle while keeping its beginning and its file name.
/// Why:
///     The path area has a fixed four-line height;
///     a path longer than that would lose its end,
///     which is the part that names the program.
/// 
/// In TS you'd write (pseudocode):
/// ```ts
/// function displayPath(input: string): string
/// ```
pub fn display_path(input: &str) -> String {
    // What: Clean the path first so invisible marks do not inflate its length.
    // Why: Cleaning and shortening must stay one step before display.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const cleaned = cleanDisplayText(input);
    // ```
    let cleaned = clean_display_text(input);
    // What: Collect the cleaned path into characters for safe slicing.
    // Why: Slicing by bytes could split a multi-byte folder or file name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const chars = [...cleaned];
    // ```
    let chars: Vec<char> = cleaned.chars().collect();
    // What: Return short paths whole.
    // Why: Only paths too long for the fixed area need shortening.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (chars.length <= PATH_DISPLAY_MAX_CHARS) return cleaned;
    // ```
    if chars.len() <= PATH_DISPLAY_MAX_CHARS {
        // What: Return the cleaned text unchanged.
        // Why: Most paths fit without any marker.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return cleaned;
        // ```
        return cleaned;
    }
    // What: Choose where the kept beginning ends, preferring a folder boundary.
    // Why: The drive and first folders identify the program.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let headEnd = chars.slice(0, PATH_HEAD_TARGET_CHARS + 1).findLastIndex(isPathSeparator);
    // ```
    let mut head_end = match chars
        .iter()
        .take(PATH_HEAD_TARGET_CHARS + 1)
        .rposition(|character| return is_path_separator(*character))
    {
        // What: Use the last folder boundary inside the target length.
        // Why: The kept beginning then ends at a complete folder name.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // Some(index) if index > 0 => index
        // ```
        Some(index) if index > 0 => index,
        // What: Fall back to the target length when no boundary exists.
        // Why: The result still keeps a readable beginning.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // _ => PATH_HEAD_TARGET_CHARS.min(chars.length)
        // ```
        _ => PATH_HEAD_TARGET_CHARS.min(chars.len()),
    };
    // What: Keep at least the first folder when the target only reached the drive root.
    // Why: The drive and first folders must both stay visible.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (headEnd <= 3) headEnd = nextSeparatorWithin(chars, headEnd, 80);
    // ```
    if head_end <= 3 {
        // What: Find the next separator after the root.
        // Why: It ends the first folder name.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const next = chars.findIndex((c, i) => i > headEnd && isPathSeparator(c));
        // ```
        let next = chars
            .iter()
            .enumerate()
            .skip(head_end + 1)
            .find(|(_, character)| return is_path_separator(**character))
            .map(|(index, _)| return index);
        // What: Accept the next boundary when it leaves room for the tail.
        // Why: An enormous first folder still must not crowd out the file name.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (next !== undefined && next <= 80) headEnd = next;
        // ```
        if let Some(index) = next {
            // What: Check the boundary fits the allowed head size.
            // Why: Beyond it the tail would lose the last folder or file name.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (index <= 80) headEnd = index;
            // ```
            if index <= 80 {
                // What: Use the first folder boundary.
                // Why: The first folder stays visible.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // headEnd = index;
                // ```
                head_end = index;
            }
        }
    }
    // What: Compute the room left for the tail after the head and marker.
    // Why: The shortened path must stay under the character limit.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const tailBudget = PATH_DISPLAY_MAX_CHARS - headEnd - PATH_MIDDLE_MARKER.length;
    // ```
    let marker_len = PATH_MIDDLE_MARKER.chars().count();
    // What: Keep at least twenty characters for the tail.
    // Why: The last folder and file name need room.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const tailBudget = Math.max(20, PATH_DISPLAY_MAX_CHARS - headEnd - markerLen);
    // ```
    let tail_budget = PATH_DISPLAY_MAX_CHARS
        .saturating_sub(head_end + marker_len)
        .max(20);
    // What: Find the earliest allowed start of the tail.
    // Why: The tail must not overlap the head.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const tailMinStart = chars.length - tailBudget;
    // ```
    let tail_min_start = chars.len().saturating_sub(tail_budget);
    // What: Prefer starting the tail at a folder separator.
    // Why: The last folder and file name then stay whole.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const tailStart = findSeparatorAtOrAfter(chars, tailMinStart) ?? tailMinStart;
    // ```
    let tail_start = chars
        .iter()
        .enumerate()
        .skip(tail_min_start)
        .find(|(_, character)| return is_path_separator(**character))
        .map(|(index, _)| return index)
        .unwrap_or(tail_min_start);
    // What: Build the kept beginning.
    // Why: The drive and first folders stay as cleaned text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const head = chars.slice(0, headEnd).join('');
    // ```
    let head: String = chars.iter().take(head_end).collect();
    // What: Build the kept ending from the chosen boundary.
    // Why: The last folder and file name stay whole.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const tail = chars.slice(tailStart).join('');
    // ```
    let tail: String = chars.iter().skip(tail_start).collect();
    // What: Join the two ends with the middle marker.
    // Why: The shown path stays within the area while naming both ends.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `${head}${PATH_MIDDLE_MARKER}${tail}`;
    // ```
    return format!("{head}{PATH_MIDDLE_MARKER}{tail}");
}

/// What:
///     `fn message_sentence(connection: &Connection) -> String` builds the one sentence under the program name.
/// Why:
///     The person must see the address and port that was refused,
///     and UDP where naming it helps.
/// 
/// In TS you'd write (pseudocode):
/// ```ts
/// function messageSentence(connection: Connection): string
/// ```
pub fn message_sentence(connection: &Connection) -> String {
    // What: Clean the address for display before inserting it.
    // Why: The address is shown in the sentence and must not inject lines.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const address = cleanDisplayText(connection.address);
    // ```
    let address = clean_display_text(&connection.address);
    // What: Read the port number for the sentence.
    // Why: The person chooses between this program and this port.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const port = connection.port;
    // ```
    let port = connection.port;
    // What: Choose the wording by protocol.
    // Why: TCP needs no protocol words; UDP is named where it helps.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (connection.protocol === 'udp') return `was stopped from reaching ${address}, port ${port} (UDP).`;
    // ```
    match connection.protocol {
        // What: Name UDP in the sentence after the port.
        // Why: UDP changes the firewall rule and is worth saying.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return `was stopped from reaching ${address}, port ${port} (UDP).`;
        // ```
        Protocol::Udp => return format!("was stopped from reaching {address}, port {port} (UDP)."),
        // What: Keep TCP plain, naming only the address and port.
        // Why: Saying TCP adds no needed detail for the usual case.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return `was stopped from reaching ${address}, port ${port}.`;
        // ```
        Protocol::Tcp => return format!("was stopped from reaching {address}, port {port}."),
    }
}

/// What:
///     `fn signer_sentence(signer: Option<&str>) -> String` builds the signature line,
///     saying "Not signed."
///     when no signer is known.
/// Why:
///     The owner fixed both wordings,
///     and the signer text itself is stranger data
///     that needs the same cleaning as a name.
/// 
/// In TS you'd write (pseudocode):
/// ```ts
/// function signerSentence(signer: string | null): string
/// ```
pub fn signer_sentence(signer: Option<&str>) -> String {
    // What: Read the signer text as a plain string or none.
    // Why: The question may omit the signer or send null.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const raw = signer ?? '';
    // ```
    let raw = signer.unwrap_or("");
    // What: Clean the signer text for display.
    // Why: A signature name also comes from a file and could carry invisible marks.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const cleaned = cleanDisplayText(raw);
    // ```
    let cleaned = clean_display_text(raw);
    // What: Choose the unsigned wording when nothing visible remains.
    // Why: A blank signer is the same situation as no signature.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (cleaned.length === 0) return 'Not signed.';
    // ```
    if cleaned.is_empty() {
        // What: Return the fixed unsigned line.
        // Why: The owner named these exact words.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return 'Not signed.';
        // ```
        return "Not signed.".to_string();
    }
    // What: Format the signed sentence naming the signer and its updates.
    // Why: The answer also covers updates signed by the same company.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `Signed by ${cleaned}. Your answer also covers its updates.`;
    // ```
    return format!("Signed by {cleaned}. Your answer also covers its updates.");
}

/// What:
///     `mod tests;` pulls in the sidecar tests for text cleaning and sentences.
/// Why:
///     The repository keeps unit tests in `*_tests.rs` records beside the code.
/// 
/// In TS you'd write (pseudocode):
/// ```ts
/// // import './display_text.test';
/// ```
#[cfg(test)]
#[path = "display_text_tests.rs"]
mod tests;

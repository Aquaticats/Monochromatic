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
//! function messageSentence(connection: Connection): string;
//! function signerSentence(signer: string | null): string;
//! function waitingText(waiting: number): string;
//! ```

/// Import the connection shape so the message sentence matches its direction.
/// What:
///     `crate::question::Connection` is the typed outgoing/incoming value from the question module in this same crate.
/// Why:
///     The sentence depends on the connection's direction and port,
/// so it must see the parsed connection rather than a loose string.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Connection } from './question';
/// ```
use crate::question::Connection;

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
///     `fn message_sentence(connection: &Connection) -> String` builds the one sentence under the program name.
/// Why:
///     The wording is fixed by the owner and depends on whether traffic was going out or a visitor came in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function messageSentence(connection: Connection): string
/// ```
pub fn message_sentence(connection: &Connection) -> String {
    // What: Choose the sentence by connection direction.
    // Why: Outgoing and incoming refusals say different things.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // switch (connection.direction) { ... }
    // ```
    match connection {
        // What: Outgoing traffic gets the fixed internet sentence.
        // Why: The owner named these exact words.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return 'was stopped from using the internet.';
        // ```
        Connection::Outgoing {
            ..
        } => return "was stopped from using the internet.".to_string(),
        // What: A visitor gets the port sentence with the number inserted.
        // Why: A visitor refusal names the port the person was turned away from.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return `turned away a visitor on port ${port}.`;
        // ```
        Connection::Incoming {
            port,
        } => {
            // What: Format the exact visitor sentence with its port number.
            // Why: The owner fixed the words and the period.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const sentence = `turned away a visitor on port ${port}.`;
            // ```
            let sentence = format!("turned away a visitor on port {port}.");
            // What: Return the formatted sentence.
            // Why: The window shows this line below the heading.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return sentence;
            // ```
            return sentence;
        }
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
///     `fn waiting_text(waiting: u32) -> String` makes the small "2 more" note on the right of the buttons,
///     or an empty string when nobody waits.
/// Why:
///     The owner asked for the waiting count beside the buttons and no words
///     when the count is zero.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function waitingText(waiting: number): string
/// ```
pub fn waiting_text(waiting: u32) -> String {
    // What: Treat zero waiting programs as no note at all.
    // Why: An empty label keeps the right side blank as designed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (waiting === 0) return '';
    // ```
    if waiting == 0 {
        // What: Return an empty displayed string.
        // Why: No count should appear when nothing waits behind this question.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return '';
        // ```
        return String::new();
    }
    // What: Format the count with the word "more".
    // Why: The owner's example is "2 more".
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `${waiting} more`;
    // ```
    return format!("{waiting} more");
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

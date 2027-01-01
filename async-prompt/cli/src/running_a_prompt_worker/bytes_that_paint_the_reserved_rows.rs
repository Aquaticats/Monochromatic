//! What:
//! Builds the bytes that draw rows above the prompt row and leave the cursor where it was.
//! Why:
//! The painter decides when a late result may be drawn;
//! which bytes do it depends only on the rows and on how many were reserved,
//! so it is a function of its own that a test can call without a terminal.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // bytes_that_paint_the_reserved_rows.ts
//! function paintBytes(rowsAbovePrompt: string[], reservedRows: number): Uint8Array;
//! ```

/// What:
/// The character that starts a GNU Readline non-printing span.
/// `char` is one Unicode character (siblings:
/// `u8`,
/// one raw byte;
/// `&str`,
/// borrowed text).
/// Why:
/// Bash rows encoded for its prompt variable wrap style bytes in this marker,
/// which direct terminal painting omits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const READLINE_START_IGNORE = '\x01';
/// ```
const READLINE_START_IGNORE: char = '\u{1}';

/// What:
/// The character that ends a GNU Readline non-printing span.
/// `char` is used for the same reason as `READLINE_START_IGNORE`.
/// Why:
/// Both Readline markers are removed before the worker writes a row to the terminal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const READLINE_END_IGNORE = '\x02';
/// ```
const READLINE_END_IGNORE: char = '\u{2}';

/// What:
/// Saves the cursor:
/// ESC then the digit 7.
/// `&str` is borrowed fixed text (sibling:
/// `String`,
/// owned and growable).
/// Why:
/// The prompt row and cursor must stay where the shell left them after painting the reserved rows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SAVE_CURSOR = '\x1b7';
/// ```
const SAVE_CURSOR: &str = "\x1b7";

/// What:
/// Restores the cursor saved by `SAVE_CURSOR`:
/// ESC then the digit 8.
/// `&str` is used for the same reason as `SAVE_CURSOR`.
/// Why:
/// Painting ends by putting the cursor back where the shell's line editor waits for typing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RESTORE_CURSOR = '\x1b8';
/// ```
const RESTORE_CURSOR: &str = "\x1b8";

/// What:
/// Erases from the cursor to the end of the row:
/// CSI then the letter K.
/// `&str` is used for the same reason as `SAVE_CURSOR`.
/// Why:
/// A painted row shorter than what stood there before leaves no old tail behind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ERASE_TO_END_OF_ROW = '\x1b[K';
/// ```
const ERASE_TO_END_OF_ROW: &str = "\x1b[K";

/// What:
/// Moves the cursor down one row:
/// CSI,
/// 1,
/// then the letter B.
/// `&str` is used for the same reason as `SAVE_CURSOR`.
/// Why:
/// Each reserved row after the first is reached by one CSI B move before its carriage return.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MOVE_DOWN_ONE_ROW = '\x1b[1B';
/// ```
const MOVE_DOWN_ONE_ROW: &str = "\x1b[1B";

/// What:
/// Moves the cursor down one row,
/// scrolling the screen up when it is on the bottom row:
/// ESC then the letter D.
/// `&str` is used for the same reason as `SAVE_CURSOR`.
/// Why:
/// Repeating this for each missing row makes room for new rows and scrolls only when the prompt reaches the bottom edge.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MOVE_DOWN_ONE_ROW_OR_SCROLL = '\x1bD';
/// ```
const MOVE_DOWN_ONE_ROW_OR_SCROLL: &str = "\x1bD";

/// What:
/// Turns the rows above the prompt row into one terminal paint sequence.
/// `rows_above_prompt` is borrowed encoded row text for every row above the prompt row;
/// `reserved_rows` is the copied count of rows the shell reserved above the prompt row;
/// `Vec<u8>` is the owned bytes to write to the terminal (sibling:
/// `&[u8]`,
/// borrowed).
/// Why:
/// This is the one place that builds the terminal sequence for a late result:
/// it moves down and scrolls first when more rows are needed than reserved,
/// saves the cursor at the prompt row,
/// moves up to the first row above the prompt,
/// inserts the missing rows there,
/// paints every row above the prompt with erase-to-end,
/// and restores the cursor on the prompt row so typed text stays intact.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function paintBytes(rowsAbovePrompt: string[], reservedRows: number): Uint8Array {
///   const neededRows = rowsAbovePrompt.length;
///   const rowsToPaint = Math.max(reservedRows, neededRows);
///   if (rowsToPaint === 0) return new Uint8Array();
///   const missingRows = Math.max(0, neededRows - reservedRows);
///   let out = '';
///   for (let i = 0; i < missingRows; i++) out += '\x1bD';
///   out += '\x1b7' + `\x1b[${rowsToPaint}A`;
///   if (missingRows > 0) out += `\x1b[${missingRows}L`;
///   for (let i = 0; i < rowsToPaint; i++) {
///     out += '\r\x1b[K' + stripReadlineMarkers(rowsAbovePrompt[i] ?? '');
///     if (i + 1 < rowsToPaint) out += '\x1b[1B';
///   }
///   return encode(out + '\x1b8');
/// }
/// ```
pub fn paint_bytes(
    rows_above_prompt: &[String],
    reserved_rows: usize,
) -> Vec<u8> {
    // What:
    // `rows_above_prompt.len()` counts the rows the current layout needs above the prompt row.
    // Why:
    // Comparing that count with the reserved rows decides whether and how many rows to insert.
    let needed_rows: usize = rows_above_prompt.len();
    // What:
    // `reserved_rows.max(needed_rows)` picks the rows to paint: enough for the layout and at least the old block.
    // Why:
    // Extra old rows are erased so a shorter layout leaves no stale text above the prompt.
    let rows_to_paint: usize = reserved_rows.max(needed_rows);
    // What:
    // `if rows_to_paint == 0` returns an empty byte list when nothing stands above the prompt row.
    // Why:
    // A one-row prompt with no new rows above needs no terminal write at all.
    if rows_to_paint == 0 {
        // `Vec::new()` starts an empty growable byte list.
        return Vec::new();
    }
    // What:
    // `needed_rows.saturating_sub(reserved_rows)` counts how many rows must be inserted above the prompt row.
    // Why:
    // That many insert-line rows make room for a late result that needs more rows than were reserved.
    let missing_rows: usize = needed_rows.saturating_sub(reserved_rows);
    // `Vec::new()` starts the byte list that grows with every sequence piece.
    let mut bytes: Vec<u8> = Vec::new();
    // What:
    // `for _ in 0..missing_rows` moves the cursor down one row or scrolls the screen up one row per missing row.
    // Why:
    // When the prompt sits on the bottom row, these scrolls make room first so inserting rows does not push it off the screen.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let i = 0; i < missingRows; i++) out += MOVE_DOWN_ONE_ROW_OR_SCROLL;
    // ```
    for _ in 0..missing_rows {
        // `bytes.extend_from_slice(MOVE_DOWN_ONE_ROW_OR_SCROLL.as_bytes())` appends ESC D.
        bytes.extend_from_slice(MOVE_DOWN_ONE_ROW_OR_SCROLL.as_bytes());
    }
    // What:
    // `bytes.extend_from_slice(SAVE_CURSOR.as_bytes())` appends ESC 7 after any scrolling.
    // Why:
    // Saving after the scrolls records the prompt row's final position so restoring the cursor lands on it.
    bytes.extend_from_slice(SAVE_CURSOR.as_bytes());
    // What:
    // `format!("\x1b[{rows_to_paint}A")` builds CSI, the row count and the letter A.
    // Why:
    // Moving up by the rows to paint lands on the first row above the prompt row after the shift.
    let move_up: String = format!("\x1b[{rows_to_paint}A");
    // `bytes.extend_from_slice(move_up.as_bytes())` appends the CSI A move.
    bytes.extend_from_slice(move_up.as_bytes());
    // What:
    // `if missing_rows > 0` runs only when new rows must appear above the prompt row.
    // Why:
    // The insert-line sequence opens blank rows above the prompt row without touching its text.
    if missing_rows > 0 {
        // What:
        // `format!("\x1b[{missing_rows}L")` builds CSI, the count and the letter L.
        // Why:
        // Inserting that many lines shifts the prompt row and typed text down intact.
        let insert_lines: String = format!("\x1b[{missing_rows}L");
        // `bytes.extend_from_slice(insert_lines.as_bytes())` appends the insert-line sequence.
        bytes.extend_from_slice(insert_lines.as_bytes());
    }
    // What:
    // `for index in 0..rows_to_paint` paints each row above the prompt row once, in order.
    // Why:
    // Every row above the prompt gets its new text or is erased, while the prompt row itself is left untouched.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let index = 0; index < rowsToPaint; index++) { ... }
    // ```
    for index in 0..rows_to_paint {
        // What:
        // `bytes.push(b'\r')` moves the cursor to column zero of this row.
        // Why:
        // CSI A keeps the prompt's column, so a carriage return is needed to start the row at its left edge.
        bytes.push(b'\r');
        // What:
        // `bytes.extend_from_slice(ERASE_TO_END_OF_ROW.as_bytes())` appends CSI K before the row's text.
        // Why:
        // Erasing while the cursor stands at column zero leaves no old tail behind,
        // unlike erasing after a full-width row leaves the cursor on the last column with a wrap pending.
        bytes.extend_from_slice(ERASE_TO_END_OF_ROW.as_bytes());
        // What:
        // `rows_above_prompt.get(index)` borrows the row at this position, or `None` when the layout has fewer rows.
        // Why:
        // A missing row writes no text, so the erase above cleared it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const row = rowsAbovePrompt[index] ?? '';
        // ```
        if let Some(row) = rows_above_prompt.get(index) {
            // `append_terminal_row(row, &mut bytes)` copies the row without Readline's markers.
            append_terminal_row(row, &mut bytes);
        }
        // What:
        // `if index + 1 < rows_to_paint` checks whether another row above the prompt follows.
        // Why:
        // The last painted row needs no downward move before the cursor restore.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (index + 1 < rowsToPaint) out += '\x1b[1B';
        // ```
        if index + 1 < rows_to_paint {
            // `bytes.extend_from_slice(MOVE_DOWN_ONE_ROW.as_bytes())` appends CSI 1 B;
            // the next turn's carriage return resets the column.
            bytes.extend_from_slice(MOVE_DOWN_ONE_ROW.as_bytes());
        }
    }
    // What:
    // `bytes.extend_from_slice(RESTORE_CURSOR.as_bytes())` appends ESC 8.
    // Why:
    // The cursor returns to the prompt row where readline or PSReadLine left it, with typed text intact.
    bytes.extend_from_slice(RESTORE_CURSOR.as_bytes());
    // `return bytes;` hands the complete paint sequence to the caller.
    return bytes;
}

/// What:
/// Copies one encoded render row into `bytes`,
/// dropping Readline's non-printing marker bytes.
/// `row` is borrowed encoded row text;
/// `bytes` is the growable output list lent mutably.
/// Why:
/// Bash's prompt rows mark SGR style bytes with SOH and STX for Readline,
/// while a direct terminal paint must carry only the SGR bytes and visible text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function appendTerminalRow(row: string, bytes: Uint8Array): void {
///   for (const character of row) {
///     if (character === '\x01' || character === '\x02') continue;
///     bytes.push(...encodeUtf8(character));
///   }
/// }
/// ```
fn append_terminal_row(
    row: &str,
    bytes: &mut Vec<u8>,
) {
    // What:
    // `String::with_capacity(row.len())` starts the owned cleaned text with room for the row's bytes.
    // Why:
    // Most rows have no marker to remove, and the cleaned text is built before one slice is appended.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let clean = '';
    // ```
    let mut clean: String = String::with_capacity(row.len());
    // What:
    // `for character in row.chars()` walks Unicode characters, not bytes.
    // Why:
    // A byte filter could split a multi-byte character such as `…`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const character of row) { ... }
    // ```
    for character in row.chars() {
        // What:
        // `if character == '\u{1}' || character == '\u{2}'` skips Readline's two markers.
        // Why:
        // A terminal must receive only escapes and visible text from this program.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (character === '\x01' || character === '\x02') continue;
        // ```
        if character == READLINE_START_IGNORE || character == READLINE_END_IGNORE {
            continue;
        }
        // `clean.push(character)` appends one kept character.
        clean.push(character);
    }
    // `bytes.extend_from_slice(clean.as_bytes())` copies the cleaned UTF-8 text into the paint sequence.
    bytes.extend_from_slice(clean.as_bytes());
}

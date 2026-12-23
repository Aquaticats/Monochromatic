//! What:
//! Paints the rows above the prompt row when bash or PowerShell on Linux receives a late result,
//! using the rows `render` would draw at that moment.
//! Why:
//! Bash with readline and PowerShell on Linux cannot redraw their own prompt when a result arrives,
//! so the worker moves to the first reserved row above the prompt row,
//! inserts any missing rows there,
//! paints the rows with erase-to-end,
//! and restores the cursor while leaving the prompt row and typed text intact.
//! zsh,
//! fish and PowerShell on Windows are left to their own redraw.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // painting_the_reserved_rows.ts
//! type PaintingSettings = { shell: PromptShell; windowWidth: number; reservedRows: number; exitStatus: number; commandStartedAt?: string; promptAppearedAt?: string; backgroundJobs: number };
//! class ReservedRowsPainter { paint(...): void }
//! function paintBytes(rowsAbovePrompt: string[], reservedRows: number): Uint8Array;
//! ```

/// Import the file type and its options builder.
/// What:
/// `File` is an owned open file handle,
/// and `OpenOptions::new().write(true).open(...)` opens a new file for writing only.
/// Its sibling `File::create` would truncate or create a path,
/// which a terminal device must not be.
/// Why:
/// The worker writes its paint bytes to `/dev/tty` through one open file for its whole lifetime.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { openSync } from 'node:fs';
/// const terminal = openSync('/dev/tty', 'w');
/// ```
use std::fs::{
    File,
    OpenOptions,
};

/// Import the write and flush methods.
/// What:
/// `Write` gives `write_all` and `flush`,
/// which file handles and standard output implement.
/// Why:
/// Each paint sequence is written in one call and flushed to the terminal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a writable stream has write and flush.
/// ```
use std::io::Write;

/// Import the borrowed path type.
/// What:
/// `Path` is a file path lent to a function;
/// its sibling `PathBuf` owns its text and can grow.
/// Why:
/// Painting reads the working folder,
/// results folder and optional state folder without owning them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a path is a plain string in TS.
/// ```
use std::path::Path;

/// Import the shell enum.
/// What:
/// `PromptShell` names bash,
/// zsh,
/// fish and PowerShell.
/// Why:
/// Only bash and PowerShell on Linux receive the worker's own painting.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PromptShell } from '../making_text_safe_for_a_shell_and_a_terminal/shell_whose_prompt_receives_text.ts';
/// ```
use crate::making_text_safe_for_a_shell_and_a_terminal::shell_whose_prompt_receives_text::PromptShell;

/// Import the prepared configuration type.
/// What:
/// `Configuration` holds the checked lines and compiled segment settings.
/// Why:
/// The worker hands its loaded configuration to the shared render on every paint.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Configuration } from '../reading_the_configuration/configuration_ready_to_use.ts';
/// ```
use crate::reading_the_configuration::configuration_ready_to_use::Configuration;

/// Import the machine view.
/// What:
/// `MachineThePromptRunsOn` holds the environment and file-tree root a render reads.
/// Why:
/// The shared render needs the same machine view `render` builds for known-at-once values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { MachineThePromptRunsOn } from '../reading_what_is_known_at_once/the_machine_the_prompt_runs_on.ts';
/// ```
use crate::reading_what_is_known_at_once::the_machine_the_prompt_runs_on::MachineThePromptRunsOn;

/// Import the shared render step.
/// What:
/// `render_from_files` draws every row and records the rows the prompt needed.
/// Why:
/// The worker paints the rows above the prompt from what `render` would draw at that moment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { renderFromFiles } from '../rendering_the_prompt/rendering_the_prompt_from_the_command_line.ts';
/// ```
use crate::rendering_the_prompt::rendering_the_prompt_from_the_command_line::render_from_files;

/// Import the render answer type.
/// What:
/// `PromptRenderAnswer` holds the encoded rows and the layout's needed row count.
/// Why:
/// The painter reads the rows from this answer before turning them into terminal bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { PromptRenderAnswer } from '../rendering_the_prompt/what_render_is_given_and_gives.ts';
/// ```
use crate::rendering_the_prompt::what_render_is_given_and_gives::PromptRenderAnswer;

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
/// The file the PowerShell hook writes into a prompt's results folder after its prompt is drawn.
/// `&str` is borrowed fixed text (sibling:
/// `String`,
/// owned and growable).
/// Why:
/// The worker waits for this marker before painting so an early result cannot land before the new prompt appears.
/// Its name has no `.result` suffix,
/// so the results reader skips it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PROMPT_DRAWN_MARKER_FILE = 'prompt-drawn';
/// ```
const PROMPT_DRAWN_MARKER_FILE: &str = "prompt-drawn";

/// What:
/// The pause between two looks while the worker waits for the new prompt to be drawn.
/// `Duration` is a span of time (siblings:
/// `u64` milliseconds,
/// `u128` nanoseconds).
/// Why:
/// Bash has no event to wait on for its line editor blocking and PowerShell uses a marker file,
/// so the painter polls without spinning the processor.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PROMPT_WAIT_POLL_INTERVAL = 5;
/// ```
const PROMPT_WAIT_POLL_INTERVAL: std::time::Duration = std::time::Duration::from_millis(5);

/// What:
/// The process name `/proc/<pid>/comm` gives for an interactive bash.
/// `&str` is borrowed fixed text (sibling:
/// `String`,
/// owned).
/// Why:
/// Only a real bash parent has the readline `do_select` wait the painter waits for;
/// another parent such as a test harness falls back to the terminal mode check.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BASH_PROCESS_NAME = 'bash';
/// ```
const BASH_PROCESS_NAME: &str = "bash";

/// What:
/// The process name `/proc/<pid>/comm` gives for a PowerShell on Linux.
/// `&str` is used for the same reason as `BASH_PROCESS_NAME`.
/// Why:
/// Only a real PowerShell parent gets the hook's prompt-drawn marker;
/// another parent falls back to the terminal mode check.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const POWERSHELL_PROCESS_NAME = 'pwsh';
/// ```
const POWERSHELL_PROCESS_NAME: &str = "pwsh";

/// What:
/// The wait-channel name bash shows while readline waits for a key.
/// `&str` is used for the same reason as `BASH_PROCESS_NAME`.
/// Why:
/// Seeing bash blocked in `select` means readline has already drawn and flushed its prompt before waiting.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BASH_LINE_EDITOR_WCHAN = 'do_select';
/// ```
const BASH_LINE_EDITOR_WCHAN: &str = "do_select";

/// What:
/// How long the bash wait keeps looking for `do_select` before falling back to the terminal mode check.
/// `Duration` is a span of time (siblings:
/// `u64` milliseconds,
/// `u128` nanoseconds).
/// Why:
/// A kernel or sandbox may make `/proc/<pid>/wchan` unreadable,
/// report `0`,
/// or name another select symbol;
/// the brief requires a late result not to be lost for the whole prompt on such a system,
/// so this short grace lets a normal prompt redraw reach readline's select wait and then falls back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BASH_WAIT_CHANNEL_FALLBACK_AFTER = 500;
/// ```
const BASH_WAIT_CHANNEL_FALLBACK_AFTER: std::time::Duration =
    std::time::Duration::from_millis(500);

/// What:
/// The environment variable a test sets to force the wait-channel reading instead of `/proc/<pid>/wchan`.
/// `&str` is used for the same reason as `BASH_PROCESS_NAME`.
/// Why:
/// This is a stand-in for a kernel or sandbox whose wait channel is unreadable or reports another symbol.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FORCED_WAIT_CHANNEL_VARIABLE = 'ASYNC_PROMPT_TEST_WCHAN_READING';
/// ```
const FORCED_WAIT_CHANNEL_VARIABLE: &str = "ASYNC_PROMPT_TEST_WCHAN_READING";

/// What:
/// The forced wait-channel value that stands in for an unreadable `/proc/<pid>/wchan`.
/// `&str` is used for the same reason as `BASH_PROCESS_NAME`.
/// Why:
/// A read failure yields no channel,
/// which the bash wait must treat as unavailable rather than waiting out the prompt.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const UNREADABLE_WAIT_CHANNEL_READING = 'unreadable';
/// ```
const UNREADABLE_WAIT_CHANNEL_READING: &str = "unreadable";

/// What:
/// The most parent processes `find_ancestor_with_command_name` looks through.
/// `usize` is what a range count uses (siblings:
/// `u32`,
/// `u64`).
/// Why:
/// Process trees on this machine are far shallower,
/// and the bound guarantees the walk ends.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MAX_ANCESTOR_STEPS = 64;
/// ```
const MAX_ANCESTOR_STEPS: usize = 64;

/// What:
/// Every value `start` gives the worker to paint a prompt's rows above the prompt row.
/// Why:
/// The worker needs the shell to know whether to paint,
/// the width and reserved count to paint and insert rows,
/// the values `render` takes for the same prompt,
/// and which shell process owns the prompt it must wait for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PaintingSettings = {
///   shell: PromptShell;
///   windowWidth: number;
///   reservedRows: number;
///   exitStatus: number;
///   commandStartedAt?: string;
///   promptAppearedAt?: string;
///   backgroundJobs: number;
///   promptOwnerPid?: number;
/// };
/// ```
#[derive(Clone, Debug)]
pub struct PaintingSettings {
    /// The shell whose prompt the worker may paint.
    pub shell: PromptShell,
    /// The terminal width in screen columns when the prompt appeared.
    pub window_width: usize,
    /// The rows the shell reserved when the prompt appeared.
    pub reserved_rows: usize,
    /// The last command's exit status for the prompt character's colour.
    pub exit_status: i32,
    /// When the last command started,
    /// in Unix epoch seconds,
    /// or `None` when no command ran.
    pub command_started_at: Option<String>,
    /// When the prompt appeared,
    /// in Unix epoch seconds,
    /// or `None` when the shell did not note it.
    pub prompt_appeared_at: Option<String>,
    /// How many background jobs the shell held when the prompt appeared.
    pub background_jobs: usize,
    /// The process number of the shell whose prompt the worker waits to see drawn,
    /// or `None` when `start` gave none.
    pub prompt_owner_pid: Option<i32>,
}

/// What:
/// Says whether the worker paints the reserved rows for `shell` on this platform.
/// `PromptShell` is copied because it is a small Copy enum (sibling:
/// `&PromptShell`,
/// borrowed).
/// `bool` is true for bash and PowerShell on Linux,
/// false for zsh,
/// fish and PowerShell on Windows.
/// Why:
/// Only bash and PowerShell on Linux lack their own redraw;
/// the other shells show results themselves.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function workerPaintsThePrompt(shell: PromptShell): boolean {
///   return process.platform === 'linux' && (shell === 'bash' || shell === 'powershell');
/// }
/// ```
pub fn worker_paints_the_prompt(shell: PromptShell) -> bool {
    // What:
    // `cfg!(target_os = "linux")` is a compile-time check turned into a runtime boolean.
    // `matches!(shell, ...)` asks whether the copied shell is bash or PowerShell.
    // Why:
    // The task keeps zsh, fish and PowerShell on Windows unpainted.
    return cfg!(target_os = "linux")
        && matches!(shell, PromptShell::Bash | PromptShell::PowerShell);
}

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

/// What:
/// Owns the open terminal and paints the reserved rows for one prompt's worker.
/// Why:
/// Keeping the terminal and settings together lets the worker repaint each arriving result without reopening the terminal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class ReservedRowsPainter {
///   settings: PaintingSettings;
///   terminal?: File;
///   paint(configuration, workingFolder, machine, resultsFolder, stateFolder): void;
/// }
/// ```
pub struct ReservedRowsPainter {
    /// The shell,
    /// width,
    /// reserved count and render values this prompt started with.
    settings: PaintingSettings,
    /// How many rows now stand above the prompt row,
    /// growing when rows are inserted.
    reserved_rows: usize,
    /// Whether this prompt has been seen drawn by its shell;
    /// once true,
    /// later results paint without waiting again.
    prompt_is_drawn: bool,
    /// The write-only terminal opened for painting,
    /// or `None` for a shell that is not painted.
    terminal: Option<File>,
    /// A duplicate of the liveness pipe's reading end used to notice when the prompt's worker is ended,
    /// or `None` when none was passed.
    liveness_probe: Option<File>,
}

/// What:
/// The painter for one prompt:
/// keeps the painting settings and the open terminal.
/// Why:
/// Its methods open the terminal once and paint each arriving result as `render` would draw it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class ReservedRowsPainter { /* ... */ }
/// ```
impl ReservedRowsPainter {
    /// What:
    /// Makes a painter for one prompt and opens the terminal when the worker paints this shell.
    /// `settings` is moved into the painter for the prompt's lifetime.
    /// Why:
    /// The worker holds one painter from start to end,
    /// and zsh,
    /// fish and PowerShell on Windows open no terminal.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function newPainter(settings: PaintingSettings): ReservedRowsPainter {
    ///   const terminal = workerPaintsThePrompt(settings.shell)
    ///     ? openSync('/dev/tty', 'w')
    ///     : undefined;
    ///   return { settings, terminal };
    /// }
    /// ```
    pub fn for_settings(
        settings: PaintingSettings,
        liveness_probe: Option<File>,
    ) -> ReservedRowsPainter {
        // What:
        // `if worker_paints_the_prompt(settings.shell)` asks whether this shell gets the worker's painting.
        // Why:
        // Only bash and PowerShell on Linux open `/dev/tty`; other shells leave their own redraw alone.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let terminal: File | undefined;
        // if (workerPaintsThePrompt(settings.shell)) terminal = openSync('/dev/tty', 'w');
        // ```
        let terminal: Option<File> = if worker_paints_the_prompt(settings.shell) {
            // What:
            // `OpenOptions::new().write(true).open("/dev/tty")` opens the shell's controlling terminal write-only;
            // `.ok()` turns an open failure into `None` so the worker keeps running without painting.
            // Why:
            // A worker in a session without a terminal must not fail its prompt work.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // try { terminal = openSync('/dev/tty', 'w'); } catch { terminal = undefined; }
            // ```
            OpenOptions::new().write(true).open("/dev/tty").ok()
        } else {
            // `None` means this shell is not painted by the worker.
            None
        };
        // `reserved_rows` starts from the count the shell reserved when this prompt appeared.
        let reserved_rows: usize = settings.reserved_rows;
        // What:
        // `ReservedRowsPainter { settings, reserved_rows, terminal }` builds the painter value.
        // Why:
        // The painter remembers how many rows now stand above the prompt as it inserts more.
        return ReservedRowsPainter {
            settings,
            reserved_rows,
            prompt_is_drawn: false,
            terminal,
            liveness_probe,
        };
    }

    /// What:
    /// Draws the prompt as `render` would at this moment and paints its rows above the prompt row.
    /// `configuration`,
    /// `working_folder`,
    /// `machine`,
    /// `results_folder` and `state_folder` are borrowed render inputs.
    /// Why:
    /// Each slow result that arrives makes the worker repaint the rows above the prompt without asking the shell,
    /// inserting missing rows when a late result needs more than were reserved.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// paint(configuration, workingFolder, machine, resultsFolder, stateFolder): void {
    ///   const terminal = this.terminal;
    ///   if (!terminal) return;
    ///   const answer = renderFromFiles(...);
    ///   const rowsAbovePrompt = answer.rows.slice(0, -1);
    ///   terminal.write(paintBytes(rowsAbovePrompt, this.reservedRows));
    ///   this.reservedRows = Math.max(this.reservedRows, rowsAbovePrompt.length);
    /// }
    /// ```
    pub fn paint(
        &mut self,
        configuration: &Configuration,
        working_folder: &Path,
        machine: &MachineThePromptRunsOn,
        results_folder: &Path,
        state_folder: Option<&Path>,
    ) {
        // What:
        // `if self.terminal.is_none()` returns early for a shell whose prompt the worker does not paint.
        // Why:
        // zsh, fish and PowerShell on Windows have no terminal here and must do nothing.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!this.terminal) return;
        // ```
        if self.terminal.is_none() {
            return;
        }
        // What:
        // `self.wait_until_the_prompt_is_drawn(results_folder)` waits for the shell's new prompt before painting,
        // returning `false` when the worker ended while it waited.
        // Why:
        // An early result must not paint over the previous command's output before the new prompt is drawn.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!this.waitUntilThePromptIsDrawn(resultsFolder)) return;
        // ```
        if !self.wait_until_the_prompt_is_drawn(results_folder) {
            return;
        }
        // What:
        // `let Some(terminal) = self.terminal.as_mut()` borrows the open terminal mutably now that waiting has not needed it.
        // Why:
        // Writing the paint bytes needs a mutable terminal file handle.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const terminal = this.terminal;
        // ```
        let Some(terminal) = self.terminal.as_mut() else {
            return;
        };
        // What:
        // `render_from_files(...)` produces every row `render` would draw at this moment.
        // `match` returns on a render failure so a failed paint never ends the worker.
        // Why:
        // The painted rows above the prompt are exactly what `render` would draw,
        // padded to the rows this prompt reserved, not to a count another draw later shrank.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const answer = renderFromFiles(..., this.reservedRows + 1);
        // ```
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let answer: PromptRenderAnswer;
        // try { answer = renderFromFiles(...); } catch { return; }
        // ```
        let answer: PromptRenderAnswer = match render_from_files(
            configuration,
            working_folder,
            machine,
            state_folder,
            self.settings.shell,
            self.settings.window_width,
            self.settings.exit_status,
            self.settings.command_started_at.as_deref(),
            // `.as_deref()` borrows the optional prompt appearance time text for this draw.
            self.settings.prompt_appeared_at.as_deref(),
            Some(results_folder),
            self.settings.background_jobs,
            // `self.reserved_rows + 1` is the prompt row plus the rows reserved above it.
            Some(self.reserved_rows.saturating_add(1)),
        ) {
            // `Ok(answer)` carries the drawn rows and needed count to paint.
            Ok(answer) => answer,
            // `Err(_error)` paints nothing and lets the worker keep running.
            Err(_error) => return,
        };
        // What:
        // `answer.rows.len().saturating_sub(1)` is how many rows stand above the prompt row, the last layout row.
        // `rows_above_prompt` borrows that prefix; the prompt row itself is left untouched.
        // Why:
        // The typed text waits on the prompt row and must stay intact while rows above it are painted.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const rowsAbovePrompt = answer.rows.slice(0, Math.max(0, answer.rows.length - 1));
        // ```
        let rows_above_prompt: &[String] = if answer.rows.is_empty() {
            // `&answer.rows[..]` is the empty slice when the layout produced no row.
            &answer.rows[..]
        } else {
            // `&answer.rows[..answer.rows.len() - 1]` borrows every row except the prompt row.
            &answer.rows[..answer.rows.len() - 1]
        };
        // What:
        // `paint_bytes(rows_above_prompt, self.reserved_rows)` builds one paint sequence with any missing rows inserted.
        // Why:
        // Writing it as one block keeps the terminal cursor anchored on the prompt row.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const bytes = paintBytes(rowsAbovePrompt, this.reservedRows);
        // ```
        let bytes: Vec<u8> = paint_bytes(rows_above_prompt, self.reserved_rows);
        // What:
        // `self.reserved_rows = self.reserved_rows.max(rows_above_prompt.len())` records the rows now above the prompt.
        // Why:
        // A later result in the same prompt knows the inserted rows are already there and does not insert again.
        self.reserved_rows = self.reserved_rows.max(rows_above_prompt.len());
        // What:
        // `terminal.write_all(&bytes)` writes every byte and `terminal.flush()` sends them now;
        // `let _ = ...` ignores a terminal write failure so prompt work continues.
        // Why:
        // A closed terminal must not crash the worker that may still be writing results.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // try { terminal.write(bytes); terminal.flush(); } catch {}
        // ```
        let _written: std::io::Result<()> = terminal.write_all(&bytes);
        let _flushed: std::io::Result<()> = terminal.flush();
    }

    /// What:
    /// Waits until this prompt's new prompt row has been drawn by its shell or until the prompt ends.
    /// `results_folder` is borrowed;
    /// `bool` is true when painting may go on and false when the worker ended.
    /// Why:
    /// Readline prepares the terminal before drawing its prompt and PowerShell queries the terminal before its prompt appears,
    /// so the terminal's mode alone still leaves a race;
    /// bash is watched for its line-editor select wait and PowerShell for its hook's marker file.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// waitUntilThePromptIsDrawn(resultsFolder: string): boolean {
    ///   if (this.promptIsDrawn) return true;
    ///   while (!this.livenessEnded()) {
    ///     if (this.promptDrawnNow(resultsFolder)) { this.promptIsDrawn = true; return true; }
    ///     sleep(5);
    ///   }
    ///   return false;
    /// }
    /// ```
    fn wait_until_the_prompt_is_drawn(
        &mut self,
        results_folder: &Path,
    ) -> bool {
        // What:
        // `if self.prompt_is_drawn` returns true at once after this prompt's first successful wait.
        // Why:
        // Later results of the same prompt arrive after the shell has already drawn its prompt row.
        if self.prompt_is_drawn {
            return true;
        }
        // What:
        // On non-Linux systems no shell is painted by the worker, so there is nothing to wait for.
        // Why:
        // The painter is only used for bash and PowerShell on Linux.
        #[cfg(not(target_os = "linux"))]
        {
            // `let _ = results_folder;` keeps the borrowed path used on this platform without waiting.
            let _ = results_folder;
            self.prompt_is_drawn = true;
            return true;
        }
        // What:
        // On Linux loop until the prompt is drawn or the worker ends.
        // Why:
        // The shell draws its prompt asynchronously after the worker starts.
        #[cfg(target_os = "linux")]
        {
            // What:
            // `let Some(owner_pid) = self.settings.prompt_owner_pid` reads the shell process number `start` passed,
            // and `let expected_name` names the process bash or PowerShell uses.
            // Why:
            // The bash wait and the PowerShell marker wait only apply when the parent really is that shell;
            // another parent falls back to the terminal mode check.
            let Some(owner_pid) = self.settings.prompt_owner_pid else {
                // `return self.wait_for_non_canonical_mode();` uses the terminal mode check when no shell number was passed.
                return self.wait_for_non_canonical_mode();
            };
            // `expected_name` is the process name this shell's prompt wait expects in `/proc/<pid>/comm`.
            let expected_name: &str = match self.settings.shell {
                // `PromptShell::Bash` waits for bash's line editor select wait.
                PromptShell::Bash => BASH_PROCESS_NAME,
                // `PromptShell::PowerShell` waits for the hook's marker file.
                PromptShell::PowerShell => POWERSHELL_PROCESS_NAME,
                // Other shells are not painted by the worker, so no name applies.
                _ => "",
            };
            // `let owner_is_shell = ...` asks `/proc/<pid>/comm` whether the parent is the expected shell.
            let owner_is_shell: bool = process_command_name(owner_pid)
                .is_some_and(|name| return name == expected_name);
            // What:
            // `if self.settings.shell == PromptShell::PowerShell && owner_is_shell` waits for the marker the PowerShell hook writes.
            // Why:
            // PowerShell sets the terminal non-canonical before its prompt text arrives, so only the shell's own marker proves the prompt was drawn.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (shell === 'powershell' && ownerIsShell) { ... }
            // ```
            if self.settings.shell == PromptShell::PowerShell && owner_is_shell {
                // `marker_path` is the marker file the hook writes inside this prompt's results folder.
                let marker_path: std::path::PathBuf =
                    results_folder.join(PROMPT_DRAWN_MARKER_FILE);
                // What:
                // `loop { ... }` polls until the marker exists or the worker's liveness pipe reports its end.
                // Why:
                // The worker must not paint before the prompt is drawn and must give up when the prompt has ended.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // while (true) { ... }
                // ```
                loop {
                    // `if marker_path.exists()` returns true once the hook has written its prompt-drawn marker.
                    if marker_path.exists() {
                        self.prompt_is_drawn = true;
                        return true;
                    }
                    // `if self.liveness_ended()` returns false when the prompt's liveness pipe already ended.
                    if self.liveness_ended() {
                        return false;
                    }
                    // `std::thread::sleep(PROMPT_WAIT_POLL_INTERVAL)` pauses between looks at the marker.
                    std::thread::sleep(PROMPT_WAIT_POLL_INTERVAL);
                }
            }
            // What:
            // `if self.settings.shell == PromptShell::Bash && owner_is_shell` waits until bash's readline is blocked in select with the terminal non-canonical.
            // Why:
            // Readline prepares the terminal before drawing its prompt, so the select wait after the redisplay is the first moment the prompt row is on the terminal.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (shell === 'bash' && ownerIsShell) { ... }
            // ```
            if self.settings.shell == PromptShell::Bash && owner_is_shell {
                // What:
                // `loop { ... }` polls until bash is waiting in readline with canonical mode off, or the liveness pipe ends.
                // Why:
                // Bash's prompt row is drawn and flushed just before readline enters its key wait.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // while (true) { ... }
                // ```
                // `unconfirmed_wait_since` remembers when the terminal became non-canonical without `do_select` being seen.
                let mut unconfirmed_wait_since: Option<std::time::Instant> = None;
                loop {
                    // `if self.liveness_ended()` returns false when the prompt's liveness pipe already ended.
                    if self.liveness_ended() {
                        return false;
                    }
                    // What:
                    // `terminal_is_non_canonical(terminal)` asks whether readline still holds the terminal in its typing mode,
                    // and `process_wait_channel(owner_pid)` names what bash is blocked on.
                    // Why:
                    // Both together mean bash is waiting for a key on the prompt it has just drawn.
                    let terminal_waiting: bool = self
                        .terminal
                        .as_ref()
                        .is_some_and(terminal_is_non_canonical);
                    // `wait_channel` is bash's blocking symbol from `/proc/<pid>/wchan`.
                    let wait_channel: Option<String> = process_wait_channel(owner_pid);
                    // `if terminal_waiting && wait_channel.as_deref() == Some(BASH_LINE_EDITOR_WCHAN)` returns true once the prompt is drawn.
                    if terminal_waiting
                        && wait_channel.as_deref() == Some(BASH_LINE_EDITOR_WCHAN)
                    {
                        self.prompt_is_drawn = true;
                        return true;
                    }
                    if terminal_waiting {
                        // What:
                        // `if unconfirmed_wait_since.is_none()` records the first moment the wait channel could not confirm `do_select`.
                        // Why:
                        // A normal prompt redraw reaches `do_select` almost at once;
                        // an unreadable,
                        // zero or differently named channel must fall back instead of waiting out the prompt.
                        if unconfirmed_wait_since.is_none() {
                            unconfirmed_wait_since = Some(std::time::Instant::now());
                        }
                        // `if unconfirmed_wait_since.is_some_and(...)` returns the terminal mode fallback after the grace.
                        if unconfirmed_wait_since.is_some_and(|since| {
                            return since.elapsed() >= BASH_WAIT_CHANNEL_FALLBACK_AFTER;
                        }) {
                            return self.wait_for_non_canonical_mode();
                        }
                    } else {
                        // `unconfirmed_wait_since = None` resets the grace when the terminal is canonical again.
                        unconfirmed_wait_since = None;
                    }
                    // `std::thread::sleep(PROMPT_WAIT_POLL_INTERVAL)` pauses between looks.
                    std::thread::sleep(PROMPT_WAIT_POLL_INTERVAL);
                }
            }
            // `return self.wait_for_non_canonical_mode();` falls back to the terminal mode check for another parent process.
            return self.wait_for_non_canonical_mode();
        }
    }

    /// What:
    /// Waits until the terminal has left canonical mode or the prompt's liveness pipe ends.
    /// Why:
    /// This narrows the race when no shell process number matches the expected shell,
    /// such as a worker started directly by a test harness.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// waitForNonCanonicalMode(): boolean {
    ///   while (true) {
    ///     if (this.livenessEnded()) return false;
    ///     if (terminalIsNonCanonical(this.terminal)) { this.promptIsDrawn = true; return true; }
    ///     sleep(5);
    ///   }
    /// }
    /// ```
    fn wait_for_non_canonical_mode(&mut self) -> bool {
        // What:
        // On non-Linux systems no shell is painted, so the wait succeeds at once.
        // Why:
        // The painter only runs for bash and PowerShell on Linux.
        #[cfg(not(target_os = "linux"))]
        {
            self.prompt_is_drawn = true;
            return true;
        }
        // What:
        // On Linux loop until the terminal mode changes or the liveness pipe ends.
        // Why:
        // Readline and PSReadLine both switch the terminal out of canonical mode when the line editor takes over.
        #[cfg(target_os = "linux")]
        {
            // `loop { ... }` repeats the mode and liveness checks.
            loop {
                // `if self.liveness_ended()` returns false when this prompt has already ended.
                if self.liveness_ended() {
                    return false;
                }
                // What:
                // `let Some(terminal) = self.terminal.as_ref()` borrows the terminal to read its modes,
                // and `terminal_is_non_canonical(terminal)` asks whether the line editor holds it.
                // Why:
                // A line editor in canonical mode has not taken over the terminal yet.
                let Some(terminal) = self.terminal.as_ref() else {
                    self.prompt_is_drawn = true;
                    return true;
                };
                // `if terminal_is_non_canonical(terminal)` succeeds once canonical mode is off.
                if terminal_is_non_canonical(terminal) {
                    self.prompt_is_drawn = true;
                    return true;
                }
                // `std::thread::sleep(PROMPT_WAIT_POLL_INTERVAL)` pauses between looks.
                std::thread::sleep(PROMPT_WAIT_POLL_INTERVAL);
            }
        }
    }

    /// What:
    /// Says whether the prompt's liveness pipe already holds an ending or closed.
    /// `bool` is true when the worker should stop waiting to paint.
    /// Why:
    /// The painter must not wait forever when the shell has already ended this prompt.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// livenessEnded(): boolean { return this.livenessProbe?.ready(0) ?? false; }
    /// ```
    fn liveness_ended(&self) -> bool {
        // What:
        // On Linux a zero-time poll on the liveness probe asks whether any byte or closing is already pending.
        // Why:
        // A ready pipe means the shell ended this prompt, so painting must stop.
        #[cfg(target_os = "linux")]
        {
            // `let Some(probe_file) = self.liveness_probe.as_ref()` borrows the duplicated liveness descriptor.
            let Some(probe_file) = self.liveness_probe.as_ref() else {
                return false;
            };
            // `watched` asks for readable bytes on the liveness probe.
            let mut watched: [rustix::event::PollFd<'_>; 1] =
                [rustix::event::PollFd::new(probe_file, rustix::event::PollFlags::IN)];
            // `no_wait` is a zero timeout so this check returns at once.
            let no_wait: rustix::event::Timespec = rustix::event::Timespec {
                tv_sec: 0,
                tv_nsec: 0,
            };
            // What:
            // `rustix::event::poll(&mut watched, Some(&no_wait))` returns how many descriptors are ready.
            // Why:
            // Any ready result means the pipe has a stop byte or its writing end closed.
            match rustix::event::poll(&mut watched, Some(&no_wait)) {
                // `Ok(ready_count)` is ready when at least one descriptor has data or closure.
                Ok(ready_count) => return ready_count > 0,
                // `Err(_)` treats an unreadable pipe as ended.
                Err(_) => return true,
            }
        }
        // What:
        // Outside Linux the painter never paints, so the probe is treated as not ended.
        // Why:
        // Only bash and PowerShell on Linux use the painter.
        #[cfg(not(target_os = "linux"))]
        {
            return false;
        }
    }
}

/// What:
/// Reads the command name of one process from `/proc/<pid>/comm`.
/// `Option<String>` is the trimmed name or `None` when the process is gone or unreadable.
/// Why:
/// The painter only uses the bash select wait or the PowerShell marker when the passed process is that shell.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function processCommandName(pid: number): string | undefined {
///   try { return readFileSync(`/proc/${pid}/comm`, 'utf8').trim(); } catch { return undefined; }
/// }
/// ```
#[cfg(target_os = "linux")]
fn process_command_name(pid: i32) -> Option<String> {
    // What:
    // `std::fs::read_to_string(format!("/proc/{pid}/comm"))` reads the process's command name;
    // `.ok()` turns a read failure into `None`, and `.map(|name| name.trim().to_string())` trims and owns it.
    // Why:
    // The name tells whether the parent is the shell whose prompt wait applies.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return readProcFile(pid, 'comm')?.trim();
    // ```
    return std::fs::read_to_string(format!("/proc/{pid}/comm"))
        .ok()
        .map(|name| return name.trim().to_string());
}

/// What:
/// Walks a process's ancestors for the nearest one whose command name is `name`.
/// `Option<i32>` is that process number or `None` when no ancestor in the bounded walk has the name.
/// Why:
/// A wrapper shell script around `async-prompt start` sits between the interactive shell and the worker,
/// so `start` walks past that wrapper to pass the real shell process number to the painter.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function findAncestorWithCommandName(pid: number, name: string): number | undefined {
///   for (let steps = 0; steps < MAX_ANCESTOR_STEPS; steps++) {
///     const comm = processCommandName(pid);
///     if (comm === undefined) return undefined;
///     if (comm === name) return pid;
///     pid = parentProcessId(pid);
///     if (pid === undefined || pid <= 1) return undefined;
///   }
///   return undefined;
/// }
/// ```
#[cfg(target_os = "linux")]
pub fn find_ancestor_with_command_name(
    starting_pid: i32,
    name: &str,
) -> Option<i32> {
    // What:
    // `pid` is the process number looked at this turn, starting from the given process and moving to its parent.
    // Why:
    // The nearest matching ancestor is the interactive shell that owns the prompt.
    let mut pid: i32 = starting_pid;
    // What:
    // `for _ in 0..MAX_ANCESTOR_STEPS` bounds the walk so a malformed process record cannot loop forever.
    // Why:
    // Process trees are finite, and a bounded walk satisfies the rule for recursive walks.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let step = 0; step < MAX_ANCESTOR_STEPS; step++) { ... }
    // ```
    for _ in 0..MAX_ANCESTOR_STEPS {
        // `if process_command_name(pid).as_deref() == Some(name)` returns this process when its name matches.
        if process_command_name(pid).as_deref() == Some(name) {
            return Some(pid);
        }
        // What:
        // `let parent_pid = parent_process_id(pid)?` reads this process's parent or returns `None`.
        // Why:
        // A missing process record means the walk left the live process tree.
        let parent_pid: i32 = parent_process_id(pid)?;
        // `if parent_pid <= 1` stops before the init process or an unset parent.
        if parent_pid <= 1 {
            return None;
        }
        // `pid = parent_pid` moves the walk to the next ancestor.
        pid = parent_pid;
    }
    // `None` means the bounded walk found no ancestor with the wanted name.
    return None;
}

/// What:
/// Reads the wait-channel symbol of one process from `/proc/<pid>/wchan`.
/// `Option<String>` is the trimmed symbol or `None` when it cannot be read.
/// Why:
/// Bash's `do_select` symbol shows that readline has finished drawing its prompt and is blocked waiting for a key.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function processWaitChannel(pid: number): string | undefined {
///   try { return readFileSync(`/proc/${pid}/wchan`, 'utf8').trim(); } catch { return undefined; }
/// }
/// ```
#[cfg(target_os = "linux")]
fn process_wait_channel(pid: i32) -> Option<String> {
    // What:
    // `if let Ok(forced) = std::env::var(FORCED_WAIT_CHANNEL_VARIABLE)` lets a test supply the reading.
    // Why:
    // A deterministic test needs to simulate an unreadable or differently reported wait channel on this kernel.
    if let Ok(forced) = std::env::var(FORCED_WAIT_CHANNEL_VARIABLE) {
        // `forced.trim()` ignores surrounding whitespace as reading the file does.
        let trimmed: &str = forced.trim();
        // `if trimmed == UNREADABLE_WAIT_CHANNEL_READING` stands in for a failed read.
        if trimmed == UNREADABLE_WAIT_CHANNEL_READING {
            return None;
        }
        // `return Some(trimmed.to_string())` gives the forced reading as owned text.
        return Some(trimmed.to_string());
    }
    // What:
    // `std::fs::read_to_string(format!("/proc/{pid}/wchan"))` reads the blocking symbol;
    // `.ok()` gives `None` on failure and `.map(...)` trims and owns it.
    // Why:
    // The symbol `do_select` shows bash is blocked in readline's key wait.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return readProcFile(pid, 'wchan')?.trim();
    // ```
    return std::fs::read_to_string(format!("/proc/{pid}/wchan"))
        .ok()
        .map(|wait_channel| return wait_channel.trim().to_string());
}

/// What:
/// Reads one process's parent process number from `/proc/<pid>/status`.
/// `Option<i32>` is the parent number or `None` when the record cannot be read or holds no `PPid` line.
/// Why:
/// Walking a process's ancestors needs each parent number to move one step up the process tree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parentProcessId(pid: number): number | undefined {
///   try {
///     const status = readFileSync(`/proc/${pid}/status`, 'utf8');
///     const line = status.split('\n').find((l) => l.startsWith('PPid:'));
///     return line ? Number(line.split(/\s+/)[1]) : undefined;
///   } catch { return undefined; }
/// }
/// ```
#[cfg(target_os = "linux")]
fn parent_process_id(pid: i32) -> Option<i32> {
    // What:
    // `std::fs::read_to_string(format!("/proc/{pid}/status"))` reads the process's status lines;
    // `.ok()` gives `None` on failure.
    // Why:
    // The parent number is one process a step above this one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const status = readProcFile(pid, 'status');
    // ```
    let status_text: String = std::fs::read_to_string(format!("/proc/{pid}/status")).ok()?;
    // `for line in status_text.lines()` walks the status lines one at a time.
    for line in status_text.lines() {
        // `let Some(parent_text) = line.strip_prefix("PPid:")` takes the parent number text after the label.
        let Some(parent_text) = line.strip_prefix("PPid:") else {
            continue;
        };
        // `parent_text.trim().parse::<i32>()` reads the number; `.ok()` gives `None` when malformed.
        return parent_text.trim().parse::<i32>().ok();
    }
    // `None` means this status record had no parent line.
    return None;
}

/// What:
/// Says whether the terminal behind `terminal` has canonical mode off.
/// `bool` is true when the line editor holds the terminal in its typing mode.
/// Why:
/// Both readline and PSReadLine turn canonical mode off when the line editor takes the terminal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function terminalIsNonCanonical(terminal: File): boolean {
///   try { return (tcgetattr(terminal).lflag & ICANON) === 0; } catch { return false; }
/// }
/// ```
#[cfg(target_os = "linux")]
fn terminal_is_non_canonical(terminal: &File) -> bool {
    // What:
    // `rustix::termios::tcgetattr(terminal)` reads the terminal's modes and gives a `Result`;
    // `.local_modes.contains(LocalModes::ICANON)` tests canonical mode; `.unwrap_or(true)` treats an unreadable terminal as still canonical.
    // Why:
    // Only when `ICANON` is clear has the line editor taken the terminal for typing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try { return !tcgetattr(terminal).local_modes.has(ICANON); } catch { return false; }
    // ```
    return rustix::termios::tcgetattr(terminal)
        .map(|termios| {
            return !termios
                .local_modes
                .contains(rustix::termios::LocalModes::ICANON);
        })
        .unwrap_or(false);
}

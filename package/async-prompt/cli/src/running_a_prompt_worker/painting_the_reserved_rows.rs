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

/// Import the shared owner of the flag that says the prompt has ended.
/// What:
/// `Arc` lets several threads own one value,
/// which goes away with its last owner;
/// its sibling `Rc` does the same within a single thread only.
/// Why:
/// The thread that reads the liveness pipe sets the flag while the painter waits in another.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: two closures can hold the same object.
/// ```
#[cfg(target_os = "linux")]
use std::sync::Arc;

/// Import the flag type two threads can use at once.
/// What:
/// `AtomicBool` is a true or false value that one thread may change while another reads it;
/// its sibling `bool` allows no such sharing.
/// Why:
/// The painter asks it at every look whether this prompt has ended.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Flag = { value: boolean };
/// ```
#[cfg(target_os = "linux")]
use std::sync::atomic::AtomicBool;

/// Import the word for how strictly a flag's reads are ordered.
/// What:
/// `Ordering::Relaxed` promises only that the flag itself is read whole;
/// its siblings `Acquire` and `SeqCst` also order the memory around it.
/// Why:
/// Nothing else is read because of this flag,
/// so the weakest promise is enough.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: `flag.value` is always read whole.
/// ```
#[cfg(target_os = "linux")]
use std::sync::atomic::Ordering;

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
#[cfg(target_os = "linux")]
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
#[cfg(target_os = "linux")]
const PROMPT_WAIT_POLL_INTERVAL: std::time::Duration = std::time::Duration::from_millis(5);

/// What:
/// The process name `/proc/<pid>/comm` gives for an interactive bash.
/// `&str` is borrowed fixed text (sibling:
/// `String`,
/// owned).
/// Why:
/// Only a real bash parent has the readline key wait the painter waits for;
/// another parent such as a test harness falls back to the terminal mode check.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BASH_PROCESS_NAME = 'bash';
/// ```
#[cfg(target_os = "linux")]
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
#[cfg(target_os = "linux")]
const POWERSHELL_PROCESS_NAME: &str = "pwsh";

/// What:
/// How long the bash wait keeps looking for readline's key wait before falling back to the terminal mode check.
/// `Duration` is a span of time (siblings:
/// `u64` milliseconds,
/// `u128` nanoseconds).
/// Why:
/// A kernel or sandbox may make `/proc/<pid>/wchan` unreadable,
/// report `0`,
/// or name a function this program does not know;
/// the brief requires a late result not to be lost for the whole prompt on such a system,
/// so this short grace lets a normal prompt redraw reach readline's select wait and then falls back.
/// The first late result of a prompt waits this long on such a system,
/// which a test compares with the time the known names take.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BASH_WAIT_CHANNEL_FALLBACK_AFTER = 500;
/// ```
#[cfg(target_os = "linux")]
pub const BASH_WAIT_CHANNEL_FALLBACK_AFTER: std::time::Duration =
    std::time::Duration::from_millis(500);

/// Import the process inspection helpers.
/// What:
/// `process_command_name` reads one process's name,
/// `process_wait_channel` reads what a process is blocked on,
/// `is_a_wait_for_a_key` says whether that is readline waiting for a key,
/// and `terminal_is_non_canonical` says whether a line editor holds the terminal.
/// Why:
/// The painter decides from those answers whether and how to paint the reserved rows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { isAWaitForAKey, processCommandName, processWaitChannel, terminalIsNonCanonical } from './telling_the_shell_process_from_its_ancestors.ts';
/// ```
#[cfg(target_os = "linux")]
use crate::running_a_prompt_worker::telling_the_shell_process_from_its_ancestors::{
    is_a_wait_for_a_key,
    process_command_name,
    process_wait_channel,
    terminal_is_non_canonical,
};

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
    /// The write-only terminal opened for painting,
    /// or `None` for a shell that is not painted.
    terminal: Option<File>,
    /// A duplicate of the liveness pipe's reading end used to notice when the prompt's worker is ended,
    /// or `None` when none was passed.
    #[cfg(target_os = "linux")]
    liveness_probe: Option<File>,
    /// The flag the thread that reads the liveness pipe sets once this prompt has ended,
    /// or `None` when none was passed.
    /// That thread takes the shell's stop byte out of the pipe,
    /// after which the pipe itself no longer shows the ending.
    #[cfg(target_os = "linux")]
    prompt_has_ended: Option<Arc<AtomicBool>>,
    /// Since when bash holds the terminal without anything showing that it waits for a key,
    /// or `None` when that has just been shown or bash let the terminal go.
    /// It outlives one paint,
    /// so a prompt waits for its fallback once and not again for every result.
    #[cfg(target_os = "linux")]
    unconfirmed_wait_since: Option<std::time::Instant>,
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
    pub fn for_settings(settings: PaintingSettings) -> ReservedRowsPainter {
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
            terminal,
            #[cfg(target_os = "linux")]
            liveness_probe: None,
            // `None` until the worker hands its flag over.
            #[cfg(target_os = "linux")]
            prompt_has_ended: None,
            #[cfg(target_os = "linux")]
            unconfirmed_wait_since: None,
        };
    }

    /// What:
    /// Keeps `probe_file`,
    /// a handle on the prompt's liveness pipe,
    /// and `prompt_has_ended`,
    /// the flag the pipe's reader sets,
    /// for the waits before painting.
    /// Both are moved in,
    /// so the painter lets go of them when it is dropped.
    /// Why:
    /// A wait for a prompt that already ended must give up instead of painting over what followed.
    /// The pipe shows a stop byte only until the reader takes it,
    /// and the flag shows the ending from then on.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// stopWaitingWhenThisPipeEnds(probeFile: File, promptHasEnded: { value: boolean }): void {
    ///   this.livenessProbe = probeFile;
    ///   this.promptHasEnded = promptHasEnded;
    /// }
    /// ```
    #[cfg(target_os = "linux")]
    pub fn stop_waiting_when_this_pipe_ends(
        &mut self,
        probe_file: File,
        prompt_has_ended: Arc<AtomicBool>,
    ) {
        // `Some(probe_file)` stores the handle as present.
        self.liveness_probe = Some(probe_file);
        // `Some(prompt_has_ended)` stores this owner of the shared flag as present.
        self.prompt_has_ended = Some(prompt_has_ended);
    }

    /// What:
    /// Asks the terminal how many columns its window has now,
    /// and gives the width the prompt appeared with when the terminal does not say.
    /// Why:
    /// The window can change size while a result is on its way.
    /// A row laid out for a wider window runs on into the prompt row and overwrites the typed text.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// windowWidthNow(): number { return this.terminal?.columns || this.settings.windowWidth; }
    /// ```
    fn window_width_now(&self) -> usize {
        // What:
        // `tcgetwinsize(terminal)` reads the window's size from the open terminal;
        // `.ok()` turns a failed read into `None`, and `.filter` drops the zero a terminal without a size gives.
        // Why:
        // Only a real width can lay out rows.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const columns = terminal.getWindowSize()[0];
        // ```
        #[cfg(target_os = "linux")]
        if let Some(columns) = self
            .terminal
            .as_ref()
            .and_then(|terminal| return rustix::termios::tcgetwinsize(terminal).ok())
            .map(|size| return usize::from(size.ws_col))
            .filter(|columns| return *columns > 0)
        {
            return columns;
        }
        return self.settings.window_width;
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
    ///   if (!this.waitUntilThePromptIsBeingEdited(resultsFolder)) return;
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
            self.window_width_now(),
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
        // `self.wait_until_the_prompt_is_being_edited(results_folder)` waits until the shell waits for typing on this prompt,
        // returning `false` when the prompt ended while it waited.
        // Why:
        // Only the write follows this look at the shell.
        // Drawing the rows takes long enough for an Enter to leave the prompt,
        // and rows written after that land on whatever took its place.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!this.waitUntilThePromptIsBeingEdited(resultsFolder)) return;
        // ```
        if !self.wait_until_the_prompt_is_being_edited(results_folder) {
            return;
        }
        // What:
        // `self.reserved_rows = self.reserved_rows.max(rows_above_prompt.len())` records the rows now above the prompt.
        // Why:
        // A later result in the same prompt knows the inserted rows are already there and does not insert again.
        self.reserved_rows = self.reserved_rows.max(rows_above_prompt.len());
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
    /// Waits until the shell's line editor is waiting on this prompt,
    /// or until the prompt ends.
    /// `results_folder` is borrowed;
    /// `bool` is true when painting may go on and false when the worker ended.
    /// Why:
    /// A paint is right only while the prompt's row is where the worker expects it:
    /// after it is drawn and before Enter leaves it.
    /// The question is asked before every paint,
    /// because a prompt left by an empty Enter keeps its worker until the next prompt's hook has ended it
    /// ([issue 7186](https://github.com/Aquaticats/Monochromatic/issues/7186)).
    /// Readline prepares the terminal before drawing its prompt and PowerShell queries the terminal before its prompt appears,
    /// so the terminal's mode alone still leaves a race;
    /// bash is watched for its line-editor select wait and PowerShell for its hook's marker file.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// waitUntilThePromptIsBeingEdited(resultsFolder: string): boolean {
    ///   while (!this.livenessEnded()) {
    ///     if (this.lineEditorWaitsNow(resultsFolder)) return true;
    ///     sleep(5);
    ///   }
    ///   return false;
    /// }
    /// ```
    fn wait_until_the_prompt_is_being_edited(
        &mut self,
        results_folder: &Path,
    ) -> bool {
        // What:
        // On non-Linux systems no shell is painted by the worker, so there is nothing to wait for.
        // Why:
        // The painter is only used for bash and PowerShell on Linux.
        #[cfg(not(target_os = "linux"))]
        {
            // `let _ = results_folder;` keeps the borrowed path used on this platform without waiting.
            let _ = results_folder;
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
            let owner_is_shell: bool =
                process_command_name(owner_pid).is_some_and(|name| return name == expected_name);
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
                let marker_path: std::path::PathBuf = results_folder.join(PROMPT_DRAWN_MARKER_FILE);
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
                    // `if self.liveness_ended()` returns false when the prompt's liveness pipe already ended.
                    if self.liveness_ended() {
                        return false;
                    }
                    // `if marker_path.exists()` returns true while the hook's marker stands:
                    // the hook writes it when the prompt is drawn and removes it when Enter leaves the prompt.
                    if marker_path.exists() {
                        return true;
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
                    // `wait_channel.as_deref()` lends the name as `Option<&str>`,
                    // and `.is_some_and(is_a_wait_for_a_key)` asks whether there is one and it is readline's key wait.
                    if terminal_waiting && wait_channel.as_deref().is_some_and(is_a_wait_for_a_key)
                    {
                        // This kernel names the wait, so a later one that is not named gets its full grace.
                        self.unconfirmed_wait_since = None;
                        return true;
                    }
                    if terminal_waiting {
                        // What:
                        // `if self.unconfirmed_wait_since.is_none()` records the first moment the wait channel could not confirm readline's key wait.
                        // Why:
                        // A normal prompt redraw reaches the key wait almost at once;
                        // an unreadable,
                        // zero or unknown channel must fall back instead of waiting out the prompt.
                        if self.unconfirmed_wait_since.is_none() {
                            self.unconfirmed_wait_since = Some(std::time::Instant::now());
                        }
                        // `if self.unconfirmed_wait_since.is_some_and(...)` returns the terminal mode fallback after the grace.
                        if self.unconfirmed_wait_since.is_some_and(|since| {
                            return since.elapsed() >= BASH_WAIT_CHANNEL_FALLBACK_AFTER;
                        }) {
                            return self.wait_for_non_canonical_mode();
                        }
                    } else {
                        // `self.unconfirmed_wait_since = None` resets the grace when the terminal is canonical again.
                        self.unconfirmed_wait_since = None;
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
    #[cfg(target_os = "linux")]
    fn wait_for_non_canonical_mode(&mut self) -> bool {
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
                return true;
            };
            // `if terminal_is_non_canonical(terminal)` succeeds once canonical mode is off.
            if terminal_is_non_canonical(terminal) {
                return true;
            }
            // `std::thread::sleep(PROMPT_WAIT_POLL_INTERVAL)` pauses between looks.
            std::thread::sleep(PROMPT_WAIT_POLL_INTERVAL);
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
    #[cfg(target_os = "linux")]
    fn liveness_ended(&self) -> bool {
        // What:
        // `.is_some_and(...)` runs the closure on the flag when there is one and is false without one;
        // `ended.load(Ordering::Relaxed)` reads the flag.
        // Why:
        // The pipe's reader has already taken the shell's stop byte out,
        // so the look at the pipe that follows would find nothing.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (this.promptHasEnded?.value) return true;
        // ```
        if self
            .prompt_has_ended
            .as_ref()
            .is_some_and(|ended| return ended.load(Ordering::Relaxed))
        {
            return true;
        }
        // `let Some(probe_file) = self.liveness_probe.as_ref()` borrows the duplicated liveness descriptor.
        let Some(probe_file) = self.liveness_probe.as_ref() else {
            return false;
        };
        // `watched` asks for readable bytes on the liveness probe.
        let mut watched: [rustix::event::PollFd<'_>; 1] = [rustix::event::PollFd::new(
            probe_file,
            rustix::event::PollFlags::IN,
        )];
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
}

//! What:
//! Paints the rows a prompt reserved when bash or PowerShell on Linux receives a late result,
//! using the rows `render` would draw at that moment.
//! Why:
//! Bash with readline and PowerShell on Linux cannot redraw their own prompt when a result arrives,
//! so the worker saves the cursor,
//! moves up to the first reserved row,
//! paints at most the reserved rows,
//! and restores the cursor.
//! zsh,
//! fish and PowerShell on Windows are left to their own redraw.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // painting_the_reserved_rows.ts
//! type PaintingSettings = { shell: PromptShell; windowWidth: number; reservedRows: number; exitStatus: number; commandStartedAt?: string; backgroundJobs: number };
//! class ReservedRowsPainter { paint(...): void }
//! function paintBytes(rows: string[], reservedRows: number): Uint8Array;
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

/// Import the shared render step and its row-count choice.
/// What:
/// `render_from_files` draws the rows and records a larger row need;
/// `ReservedRowsForRender::Fixed` makes it cut to the rows this prompt reserved.
/// Why:
/// The worker paints exactly what `render` would draw at that moment,
/// never past its reserved rows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { renderFromFiles, ReservedRowsForRender } from '../rendering_the_prompt/rendering_the_prompt_from_the_command_line.ts';
/// ```
use crate::rendering_the_prompt::rendering_the_prompt_from_the_command_line::{
    ReservedRowsForRender,
    render_from_files,
};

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
/// Every value `start` gives the worker to paint a prompt's reserved rows.
/// Why:
/// The worker needs the shell to know whether to paint,
/// the width and reserved count to cut rows,
/// and the values `render` takes for the same prompt.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PaintingSettings = {
///   shell: PromptShell;
///   windowWidth: number;
///   reservedRows: number;
///   exitStatus: number;
///   commandStartedAt?: string;
///   backgroundJobs: number;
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
    /// How many background jobs the shell held when the prompt appeared.
    pub background_jobs: usize,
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
/// Turns the rows a render produced into one terminal paint sequence.
/// `rows` is borrowed encoded row text;
/// `reserved_rows` is the copied count the prompt reserved;
/// `Vec<u8>` is the owned bytes to write to the terminal (sibling:
/// `&[u8]`,
/// borrowed).
/// Why:
/// The prototype's escape sequence saves the cursor,
/// moves up to the first reserved row,
/// paints each row with erase-to-end,
/// and restores the cursor,
/// and this is the one place that builds it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function paintBytes(rows: string[], reservedRows: number): Uint8Array {
///   if (reservedRows === 0) return new Uint8Array();
///   let out = '\x1b7' + `\x1b[${reservedRows}A`;
///   for (let i = 0; i < reservedRows; i++) {
///     out += '\r' + stripReadlineMarkers(rows[i] ?? '') + '\x1b[K';
///     if (i + 1 < reservedRows) out += '\x1b[1B';
///   }
///   return encode(out + '\x1b8');
/// }
/// ```
pub fn paint_bytes(
    rows: &[String],
    reserved_rows: usize,
) -> Vec<u8> {
    // What:
    // With no reserved rows there is nowhere to paint, so an empty byte list is returned.
    // Why:
    // A prompt that reserved zero rows must receive no bytes at all.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (reservedRows === 0) return new Uint8Array();
    // ```
    if reserved_rows == 0 {
        // `Vec::new()` starts an empty growable byte list.
        return Vec::new();
    }
    // `Vec::new()` starts the byte list that grows with every sequence piece.
    let mut bytes: Vec<u8> = Vec::new();
    // What:
    // `bytes.extend_from_slice(SAVE_CURSOR.as_bytes())` appends ESC 7.
    // Why:
    // The shell's cursor position is remembered before the worker moves it.
    bytes.extend_from_slice(SAVE_CURSOR.as_bytes());
    // What:
    // `format!("\x1b[{reserved_rows}A")` builds CSI, the row count and the letter A.
    // Why:
    // Moving up by the reserved row count lands on the first reserved row above the prompt row.
    let move_up: String = format!("\x1b[{reserved_rows}A");
    // `bytes.extend_from_slice(move_up.as_bytes())` appends the CSI A move.
    bytes.extend_from_slice(move_up.as_bytes());
    // What:
    // `for index in 0..reserved_rows` paints each reserved row once, in order.
    // Why:
    // The worker never paints more rows than were reserved, even when the render had fewer rows.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let index = 0; index < reservedRows; index++) { ... }
    // ```
    for index in 0..reserved_rows {
        // What:
        // `bytes.push(b'\r')` moves the cursor to column zero of this reserved row.
        // Why:
        // CSI A keeps the prompt's column, so a carriage return is needed to start the row at its left edge.
        bytes.push(b'\r');
        // What:
        // `rows.get(index)` borrows the row at this position, or `None` when the layout has fewer rows.
        // Why:
        // A missing row is painted empty so any older longer text is erased.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const row = rows[index] ?? '';
        // ```
        if let Some(row) = rows.get(index) {
            // `append_terminal_row(row, &mut bytes)` copies the row without Readline's markers.
            append_terminal_row(row, &mut bytes);
        }
        // `bytes.extend_from_slice(ERASE_TO_END_OF_ROW.as_bytes())` appends CSI K.
        bytes.extend_from_slice(ERASE_TO_END_OF_ROW.as_bytes());
        // What:
        // `if index + 1 < reserved_rows` checks whether another reserved row follows.
        // Why:
        // The last painted row needs no downward move before the cursor restore.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (index + 1 < reservedRows) out += '\x1b[1B';
        // ```
        if index + 1 < reserved_rows {
            // `bytes.extend_from_slice(MOVE_DOWN_ONE_ROW.as_bytes())` appends CSI 1 B;
            // the next turn's carriage return resets the column.
            bytes.extend_from_slice(MOVE_DOWN_ONE_ROW.as_bytes());
        }
    }
    // What:
    // `bytes.extend_from_slice(RESTORE_CURSOR.as_bytes())` appends ESC 8.
    // Why:
    // The cursor returns to the prompt row where readline or PSReadLine left it.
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
    /// The write-only terminal opened for painting,
    /// or `None` for a shell that is not painted.
    terminal: Option<File>,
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
        // `ReservedRowsPainter { settings, terminal }` builds the painter value.
        return ReservedRowsPainter {
            settings,
            terminal,
        };
    }

    /// What:
    /// Draws the prompt as `render` would at this moment and paints it on the terminal.
    /// `configuration`,
    /// `working_folder`,
    /// `machine`,
    /// `results_folder` and `state_folder` are borrowed render inputs.
    /// Why:
    /// Each slow result that arrives makes the worker repaint the reserved rows without asking the shell.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// paint(configuration, workingFolder, machine, resultsFolder, stateFolder): void {
    ///   const terminal = this.terminal;
    ///   if (!terminal) return;
    ///   const answer = renderFromFiles(..., { kind: 'fixed', rows: this.settings.reservedRows });
    ///   terminal.write(paintBytes(answer.rows, this.settings.reservedRows));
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
        // `let Some(terminal) = self.terminal.as_mut()` borrows the open terminal mutably or returns early.
        // Why:
        // zsh, fish and PowerShell on Windows have no terminal here and must do nothing.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const terminal = this.terminal;
        // if (!terminal) return;
        // ```
        let Some(terminal) = self.terminal.as_mut() else {
            return;
        };
        // What:
        // `render_from_files(...)` produces the rows cut to this prompt's reserved count.
        // `match` returns on a render failure so a failed paint never ends the worker.
        // Why:
        // The painted rows are exactly what `render` would draw at that moment,
        // including a larger row need recorded by the shared render.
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
            Some(results_folder),
            self.settings.background_jobs,
            ReservedRowsForRender::Fixed(self.settings.reserved_rows),
        ) {
            // `Ok(answer)` carries the drawn rows and needed count to paint.
            Ok(answer) => answer,
            // `Err(_error)` paints nothing and lets the worker keep running.
            Err(_error) => return,
        };
        // What:
        // `paint_bytes(&answer.rows, self.settings.reserved_rows)` builds one cursor-save-to-restore sequence.
        // Why:
        // Writing it as one block keeps the terminal cursor anchored on the prompt row.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const bytes = paintBytes(answer.rows, this.settings.reservedRows);
        // ```
        let bytes: Vec<u8> = paint_bytes(&answer.rows, self.settings.reserved_rows);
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
}

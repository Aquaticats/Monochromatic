//! What:
//! Runs one `async-prompt render` call from the process's environment and files,
//! updates the folder's kept row count when the layout needs more rows,
//! and prints the encoded rows.
//! Why:
//! The shell hook runs this on the prompt's repaint path,
//! where it must read the configuration,
//! the at-once values,
//! the prompt's results folder and the folder's state file,
//! then print rows ready for that shell.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // rendering_the_prompt_from_the_command_line.ts
//! function runRender(
//!   shell: PromptShell,
//!   windowWidth: number,
//!   exitStatus: number,
//!   commandStartedAt: string | undefined,
//!   resultsFolder: string | undefined,
//!   backgroundJobs: number,
//! ): void | Error;
//! ```

/// Import the environment and current-folder readers.
/// What:
/// `std::env` holds `current_dir`, which gives the folder the prompt shows.
/// Why:
/// Render draws the prompt of the folder it runs in, and the folder's Git and state files come from there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import:
/// const cwd = process.cwd();
/// ```
use std::env;

/// Import the sorted map type.
/// What:
/// `BTreeMap` owns its keys and keeps them sorted;
/// its sibling `HashMap` has no order.
/// Why:
/// The results map is empty when no results folder is passed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const results = new Map<string, string>();
/// ```
use std::collections::BTreeMap;

/// Import the write trait.
/// What:
/// `Write` gives `writeln!` on standard output and `flush`.
/// Why:
/// Render prints the encoded rows and flushes them before the program ends.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: `process.stdout.write` writes.
/// ```
use std::io::Write;

/// Import the borrowed and owned path types.
/// What:
/// `Path` is a borrowed file path;
/// its sibling `PathBuf` owns its text and can grow.
/// Why:
/// `run_render` takes the optional results folder by borrow and keeps owned paths in the request.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// // A path is a plain string in TS.
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// Import the shell enum.
/// What:
/// `PromptShell` names bash, zsh, fish and PowerShell.
/// Why:
/// The shell decides the row encoding and whether rows are cut to a reserved count.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PromptShell } from '../making_text_safe_for_a_shell_and_a_terminal/shell_whose_prompt_receives_text.ts';
/// ```
use crate::making_text_safe_for_a_shell_and_a_terminal::shell_whose_prompt_receives_text::PromptShell;

/// Import the kept-state data type.
/// What:
/// `KeptForFolder` holds the row counts by width and the last slow-segment values.
/// Why:
/// Render reads the folder's kept state, passes its last values to layout, and updates a larger row count.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { KeptForFolder } from '../keeping_what_a_folder_needed/kept_for_a_folder.ts';
/// ```
use crate::keeping_what_a_folder_needed::kept_for_a_folder::KeptForFolder;

/// Import the state-file readers and writers.
/// What:
/// `read_kept_state` reads a folder's state or the empty state,
/// `write_kept_state` replaces it whole by rename,
/// and `state_directory` gives the state folder.
/// Why:
/// Render reads the reserved rows and last values from there and records a larger row need.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readKeptState, writeKeptState, stateDirectory } from '../keeping_what_a_folder_needed/...';
/// ```
use crate::keeping_what_a_folder_needed::reading_and_writing_a_folders_state::{
    read_kept_state,
    write_kept_state,
};
use crate::keeping_what_a_folder_needed::where_the_state_of_a_folder_lives::state_directory;

/// Import the results reader.
/// What:
/// `read_results` reads every result file present in a prompt's results folder into a map by segment name.
/// Why:
/// Render treats each result present in the folder as a fresh value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readResults } from '../keeping_results_for_a_prompt/reading_writing_and_removing_results.ts';
/// ```
use crate::keeping_results_for_a_prompt::reading_writing_and_removing_results::read_results;

/// Import the configuration loader.
/// What:
/// `load_configuration` reads the person's configuration folder and the shipped default into prepared settings.
/// Why:
/// Render needs the configured lines, segment cuts and slow segment names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { loadConfiguration } from '../reading_the_configuration/reading_the_configuration_folder.ts';
/// ```
use crate::reading_the_configuration::reading_the_configuration_folder::load_configuration;

/// Import the prepared configuration type.
/// What:
/// `Configuration` holds the checked lines, compiled segment settings and account masking.
/// Why:
/// The worker keeps the configuration `start` loaded and hands it to the shared render without reading the files again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Configuration } from '../reading_the_configuration/configuration_ready_to_use.ts';
/// ```
use crate::reading_the_configuration::configuration_ready_to_use::Configuration;

/// Import the known-at-once reader and machine view.
/// What:
/// `read_segments_known_at_once` gathers folder, branch, operation, user/host and container values,
/// and `MachineThePromptRunsOn::as_it_is` copies this process's environment and root for it.
/// Why:
/// Render draws these values at once without starting any slow child.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readSegmentsKnownAtOnce } from '../reading_what_is_known_at_once/the_segments_known_at_once.ts';
/// import { MachineThePromptRunsOn } from '../reading_what_is_known_at_once/the_machine_the_prompt_runs_on.ts';
/// ```
use crate::reading_what_is_known_at_once::the_machine_the_prompt_runs_on::MachineThePromptRunsOn;
use crate::reading_what_is_known_at_once::the_segments_known_at_once::read_segments_known_at_once;

/// Import the pure render step and its input type.
/// What:
/// `render_the_prompt` builds encoded rows from all render inputs, and `PromptRenderInput` carries them.
/// Why:
/// The command line wrapper gathers the environment and files, then calls this one pure step.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { renderThePrompt } from './drawing_the_rows_from_the_parts.ts';
/// import type { PromptRenderInput } from './what_render_is_given_and_gives.ts';
/// ```
use crate::rendering_the_prompt::drawing_the_rows_from_the_parts::render_the_prompt;
use crate::rendering_the_prompt::what_render_is_given_and_gives::{
    PromptRenderAnswer,
    PromptRenderInput,
};

/// What:
/// The fewest rows a shell that reserves rows takes when the state file has no count for this width.
/// `usize` is the row-count type the layout and state map use (siblings: `u32`, `u64`).
/// Why:
/// A shell always has its prompt row,
/// and the render raises this remembered count to the rows the current layout needs,
/// so a first prompt in a new folder or a new shell never cuts a row known at once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DEFAULT_RESERVED_ROWS = 1;
/// ```
const DEFAULT_RESERVED_ROWS: usize = 1;

/// What:
/// Parses a Unix epoch time written in seconds, with an optional decimal fraction, into milliseconds.
/// `&str` is borrowed argument text (sibling: `String`, owned);
/// `Result<i64, String>` is the epoch millisecond count or a message;
/// `i64` is the signed millisecond type jiff's `Timestamp::from_millisecond` takes
/// (siblings: `u64` and `i128`, which would need conversions at that call).
/// Why:
/// Shell hooks pass their command start time, and shells write epoch seconds such as bash's `EPOCHREALTIME`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parseUnixSecondsToMilliseconds(text: string): number {
///   const match = /^(-?)(\\d+)(?:\\.(\\d*))?$/.exec(text.trim());
///   if (!match) throw new Error(`invalid epoch seconds: ${text}`);
///   const fraction = (match[3] ?? '').padEnd(3, '0').slice(0, 3);
///   const millis = Number(match[2]) * 1000 + Number(fraction);
///   return match[1] === '-' ? -millis : millis;
/// }
/// ```
pub fn parse_unix_seconds_to_milliseconds(text: &str) -> Result<i64, String> {
    // What:
    // `text.trim()` borrows the argument without leading or trailing whitespace.
    // Why:
    // A shell variable may carry a trailing newline.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const trimmed = text.trim();
    // ```
    let trimmed: &str = text.trim();
    // What:
    // `trimmed.strip_prefix('-')` answers the text after a leading minus or `None`;
    // the match binds the sign flag and the unsigned digits.
    // Why:
    // A negative epoch is rare but a valid signed time.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const negative = trimmed.startsWith('-');
    // const body = negative ? trimmed.slice(1) : trimmed;
    // ```
    let (negative, body): (bool, &str) = match trimmed.strip_prefix('-') {
        // `Some(rest)` is the text after the minus sign.
        Some(rest) => (true, rest),
        // `None` means the time has no minus sign.
        None => (false, trimmed),
    };
    // What:
    // `body.split_once('.')` splits the whole seconds from the optional fraction,
    // giving `None` when there is no decimal point.
    // Why:
    // Shells may pass whole seconds or seconds with microseconds.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const dot = body.indexOf('.');
    // const wholePart = dot === -1 ? body : body.slice(0, dot);
    // const fractionPart = dot === -1 ? '' : body.slice(dot + 1);
    // ```
    let (whole_part, fraction_part): (&str, &str) = match body.split_once('.') {
        // `Some((whole, fraction))` splits at the first decimal point.
        Some((whole, fraction)) => (whole, fraction),
        // `None` means the whole text is whole seconds.
        None => (body, ""),
    };
    // What:
    // `whole_part.is_empty()` or any non-ASCII-digit byte in either part is refused.
    // `bytes().all(...)` checks every byte is a decimal digit.
    // Why:
    // Only a plain unsigned decimal time is accepted; scientific notation or words are errors.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!/^\\d+$/.test(wholePart) || !/^\\d*$/.test(fractionPart)) throw new Error(...);
    // ```
    if whole_part.is_empty()
        || !whole_part.bytes().all(|byte| return byte.is_ascii_digit())
        || !fraction_part
            .bytes()
            .all(|byte| return byte.is_ascii_digit())
    {
        // What:
        // `Err(format!(...))` builds the failure with the original text so the person sees what was mistyped.
        // Why:
        // A shell hook passing a bad start time must report a clear reason.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // throw new Error(`invalid Unix epoch seconds: ${text}`);
        // ```
        return Err(format!("invalid Unix epoch seconds: {text}"));
    }
    // What:
    // `whole_part.parse::<i64>()` reads whole seconds; `.map_err(|error| ...)` turns a failure into our message;
    // `?` returns that failure early.
    // Why:
    // The whole seconds are multiplied by 1000 to become milliseconds.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const wholeSeconds = Number(wholePart);
    // ```
    let whole_seconds: i64 = whole_part
        .parse::<i64>()
        .map_err(|error| return format!("invalid Unix epoch seconds {text}: {error}"))?;
    // What:
    // `whole_seconds.checked_mul(1000)` multiplies without wrapping;
    // `.ok_or_else(|| format!(...))?` turns an overflow into an error.
    // Why:
    // An out-of-range time cannot be represented as epoch milliseconds.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const wholeMillis = wholeSeconds * 1000;
    // ```
    let whole_millis: i64 = whole_seconds
        .checked_mul(1_000)
        .ok_or_else(|| return format!("Unix epoch seconds {text} are out of range"))?;
    // What:
    // `String::new()` starts the three-digit millisecond fraction text.
    // Why:
    // The first three fractional digits are milliseconds, padded on the right with zeros.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const firstThree = fractionPart.padEnd(3, '0').slice(0, 3);
    // ```
    let mut fraction_text: String = String::new();
    // `for place in 0..3` reads the first three decimal fractional places.
    for place in 0..3 {
        // What:
        // `fraction_part.as_bytes().get(place)` borrows the digit byte or `None`;
        // `.map(|byte| u32::from(*byte - b'0'))` converts it to a number;
        // `.unwrap_or(0)` pads a missing place with zero.
        // Why:
        // `.5` is 500 milliseconds and `.123456` is 123 milliseconds.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const digit = fractionPart[place] ?? '0';
        // ```
        let digit: u32 = fraction_part
            .as_bytes()
            .get(place)
            .map(|byte| return u32::from(*byte - b'0'))
            .unwrap_or(0);
        // `digit.to_string()` gives the digit text; `fraction_text.push_str(...)` appends it.
        fraction_text.push_str(&digit.to_string());
    }
    // What:
    // `fraction_text.parse::<i64>()` reads the three-digit millisecond fraction as a number.
    // Why:
    // It adds to the whole seconds' milliseconds.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const fractionMillis = Number(firstThree);
    // ```
    let fraction_millis: i64 = fraction_text
        .parse::<i64>()
        .map_err(|error| return format!("invalid Unix epoch fraction in {text}: {error}"))?;
    // What:
    // `whole_millis.checked_add(fraction_millis)` adds the fraction without wrapping;
    // `.ok_or_else(...)` reports an overflow.
    // Why:
    // The sum is the complete epoch millisecond count.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const millis = wholeMillis + fractionMillis;
    // ```
    let millis: i64 = whole_millis
        .checked_add(fraction_millis)
        .ok_or_else(|| return format!("Unix epoch seconds {text} are out of range"))?;
    // What:
    // `if negative { -millis } else { millis }` applies the sign and the tail expression returns it.
    // Why:
    // A negative epoch time counts backwards from 1970.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return negative ? -millis : millis;
    // ```
    return if negative { Ok(-millis) } else { Ok(millis) };
}

/// What:
/// Reads the row count remembered in the folder's state for this shell and width.
/// `shell` is copied; `kept` is borrowed; `window_width` is the copied column count.
/// `Option<usize>` is the remembered count or `None` for a shell whose prompt may grow freely.
/// Why:
/// Bash and PowerShell start from the rows the last prompt in the same folder at the same width needed,
/// and the render raises that count to the rows the current layout needs;
/// zsh and fish move their input line when the prompt grows, so they are never cut.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function reservedRowsFor(shell: PromptShell, kept: KeptForFolder, width: number): number | undefined {
///   if (shell !== 'bash' && shell !== 'powershell') return undefined;
///   return kept.rowsByWidth.get(width) ?? 1;
/// }
/// ```
pub fn reserved_rows_for(
    shell: PromptShell,
    kept: &KeptForFolder,
    window_width: usize,
) -> Option<usize> {
    // What:
    // `matches!` asks whether `shell` is bash or PowerShell, whose line editor cannot redraw a changed prompt height.
    // Why:
    // Bash and PowerShell reserve rows fixed when the prompt appears; zsh and fish do not.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (shell === 'bash' || shell === 'powershell') return kept.rowsByWidth.get(width) ?? 1;
    // return undefined;
    // ```
    if matches!(shell, PromptShell::Bash | PromptShell::PowerShell) {
        // `reserved` is the copied stored row count or the default one row.
        let reserved: usize = kept
            .rows_by_width
            .get(&window_width)
            .copied()
            .unwrap_or(DEFAULT_RESERVED_ROWS);
        // `Some(reserved)` wraps the count as the reserved limit.
        return Some(reserved);
    }
    // `None` lets zsh and fish draw as many rows as the layout needs.
    return None;
}

/// What:
/// Says where one render takes its reserved row limit from.
/// `FromFolderState` reads the count the folder's state file kept,
/// while `Fixed` uses the count the current prompt reserved.
/// Why:
/// `render` lets the shell state decide while the worker paints only the rows bash or PowerShell reserved for this prompt.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ReservedRowsForRender = { kind: 'from-folder-state' } | { kind: 'fixed'; rows: number };
/// ```
pub enum ReservedRowsForRender {
    /// What:
    /// Take the row count from the folder's kept state, as the `render` command does.
    /// Why:
    /// The next prompt in the same folder at the same width reserves what the last one needed.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: 'from-folder-state' }
    /// ```
    FromFolderState,
    /// What:
    /// Use this fixed row count.
    /// `usize` is the row-count type the layout uses (siblings: `u32`, `u64`).
    /// Why:
    /// The worker must never paint past the rows the shell reserved when this prompt appeared.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: 'fixed'; rows: number }
    /// ```
    Fixed(
        /// The number of rows the prompt reserved.
        usize,
    ),
}

/// What:
/// Gathers the files, state, clock and at-once values one render reads,
/// draws the rows and records a larger row need in the folder's state file.
/// `configuration`, `working_folder`, `machine` and `state_folder` are borrowed inputs;
/// the shell, width, status, start time, results folder and jobs are the values one prompt passes;
/// `Result<PromptRenderAnswer, String>` is the drawn rows and needed count or a message.
/// Why:
/// Both the `render` command and the worker's late painting draw the prompt through this same code.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function renderFromFiles(configuration, workingFolder, machine, stateFolder, shell, width, status, startedAt, resultsFolder, jobs, reservedRowsChoice): PromptRenderAnswer | Error {
///   ...
/// }
/// ```
pub fn render_from_files(
    configuration: &Configuration,
    working_folder: &Path,
    machine: &MachineThePromptRunsOn,
    state_folder: Option<&Path>,
    shell: PromptShell,
    window_width: usize,
    exit_status: i32,
    command_started_at: Option<&str>,
    results_folder: Option<&Path>,
    background_jobs: usize,
    reserved_rows_choice: ReservedRowsForRender,
) -> Result<PromptRenderAnswer, String> {
    // What:
    // `read_segments_known_at_once(working_folder, machine)` reads every at-once value for this folder.
    // Why:
    // Render draws folder, branch, operation, user, host and container markers at once.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const knownAtOnce = readSegmentsKnownAtOnce(workingFolder, machine);
    // ```
    let known_at_once = read_segments_known_at_once(working_folder, machine);
    // What:
    // `match results_folder` reads the results folder when one was passed, or starts an empty map.
    // Why:
    // A fresh result present in that folder replaces its slow segment's kept last value.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const results = resultsFolder === undefined ? new Map() : readResults(resultsFolder);
    // ```
    let results: BTreeMap<String, String> = match results_folder {
        // `Some(folder)` reads every result present in that folder.
        Some(folder) => read_results(folder),
        // `None` means no results folder; the map starts empty.
        None => BTreeMap::new(),
    };
    // What:
    // `match state_folder` reads the folder's state or starts the empty state.
    // Why:
    // Reserved rows and kept last values come from the state file when one is usable.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const kept = stateFolder === undefined ? emptyKept() : readKeptState(workingFolder, stateFolder);
    // ```
    let kept: KeptForFolder = match state_folder {
        // `Some(directory)` reads the kept state for this working folder.
        Some(directory) => read_kept_state(working_folder, directory),
        // `None` means no state folder can be named.
        None => KeptForFolder::default(),
    };
    // What:
    // `match command_started_at` parses optional shell-provided epoch seconds into milliseconds.
    // Why:
    // The duration segment subtracts the start time from now; an invalid value is an ordinary failure.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const startedMs = startedAt === undefined ? undefined : parseUnixSecondsToMilliseconds(startedAt);
    // ```
    let command_started_at_ms: Option<i64> = match command_started_at {
        // `Some(text)` parses the borrowed epoch seconds and propagates a parse failure.
        Some(text) => Some(parse_unix_seconds_to_milliseconds(text)?),
        // `None` means no command start time was passed.
        None => None,
    };
    // What:
    // `jiff::Timestamp::now().as_millisecond()` reads the current moment in epoch milliseconds.
    // Why:
    // The clock segment and the duration difference both use this one reading.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const nowMs = Date.now();
    // ```
    let now_ms: i64 = jiff::Timestamp::now().as_millisecond();
    // What:
    // `machine.variable_text("HOME")` borrows the home folder text; `.map(PathBuf::from)` owns it.
    // Why:
    // The folder segment contracts a path under the user's home folder to `~`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const homeFolder = machine.variableText('HOME');
    // ```
    let home_folder: Option<PathBuf> = machine.variable_text("HOME").map(PathBuf::from);
    // What:
    // `rustix::process::geteuid().is_root()` asks whether this process's effective user is root.
    // Why:
    // Starship's username default colours root red bold and other users yellow bold.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const userIsRoot = process.geteuid() === 0;
    // ```
    // What:
    // On Unix `rustix::process::geteuid().is_root()` asks whether this process's effective user is root;
    // on Windows no Unix effective user exists, so it is never root.
    // Why:
    // Starship's username default colours root red bold and other users yellow bold,
    // and Windows has no such root account.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const userIsRoot = process.platform !== 'win32' && process.geteuid() === 0;
    // ```
    #[cfg(unix)]
    let user_is_root: bool = rustix::process::geteuid().is_root();
    #[cfg(not(unix))]
    let user_is_root: bool = false;
    // What:
    // The struct literal builds the complete `PromptRenderInput` from all gathered values,
    // starting with no row limit so its needed row count can be read before choosing the limit.
    // Why:
    // The pure render takes one record with every input,
    // and the remembered row count is raised to whatever this layout needs before it is stored back.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const input: PromptRenderInput = { ..., reservedRows: undefined };
    // ```
    let mut render_input: PromptRenderInput = PromptRenderInput {
        shell,
        window_width,
        exit_status,
        command_started_at_ms,
        now_ms,
        background_jobs,
        working_folder: working_folder.to_path_buf(),
        home_folder,
        user_is_root,
        configuration: configuration.clone(),
        known_at_once,
        results,
        last_values: kept.last_values.clone(),
        // `None` lets this first layout report every row the current prompt needs.
        reserved_rows: None,
    };
    // What:
    // `match reserved_rows_choice` picks the row limit the caller asked for.
    // Why:
    // The render command starts from the folder's remembered count raised to the rows drawn now,
    // while the worker uses exactly the count the shell reserved when the prompt appeared.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const reservedRows = choice.kind === 'fixed'
    //   ? choice.rows
    //   : reservedRowsFor(shell, kept, width) === undefined
    //     ? undefined
    //     : Math.max(remembered, renderThePrompt(input).neededRows);
    // ```
    let reserved_rows: Option<usize> = match reserved_rows_choice {
        // `FromFolderState` starts from the count remembered for this shell, folder and width.
        ReservedRowsForRender::FromFolderState => match reserved_rows_for(shell, &kept, window_width) {
            // `Some(remembered_rows)` is the count read from state or the one-row floor.
            Some(remembered_rows) => {
                // What:
                // `render_the_prompt(&render_input)` runs once with no row limit to read `needed_rows`.
                // `needed_rows` copies that row count from the answer.
                // Why:
                // A first prompt or a new shell must reserve enough rows for every segment known now,
                // so none of those rows is cut with `…`.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const rowsNeeded = renderThePrompt(input).neededRows;
                // ```
                let rows_needed: usize = render_the_prompt(&render_input).needed_rows;
                // What:
                // `remembered_rows.max(rows_needed)` picks the larger of the remembered count and the rows drawn now.
                // Why:
                // Remembered rows still let slow results keep the room earlier prompts needed,
                // while the current rows are never cut when nothing was remembered yet.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const reserved = Math.max(rememberedRows, rowsNeeded);
                // ```
                let reserved: usize = remembered_rows.max(rows_needed);
                // `Some(reserved)` wraps the raised count as this render's limit.
                Some(reserved)
            }
            // `None` means zsh or fish, whose prompt may grow freely and needs no limit.
            None => None,
        },
        // `Fixed(count)` uses exactly the count the current prompt reserved.
        ReservedRowsForRender::Fixed(count) => Some(count),
    };
    // What:
    // `render_input.reserved_rows = reserved_rows;` stores the chosen limit in the render request.
    // Why:
    // The pure render then draws its rows cut to that count when it is present.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // input.reservedRows = reservedRows;
    // ```
    render_input.reserved_rows = reserved_rows;
    // What:
    // `render_the_prompt(&render_input)` produces the encoded rows and the needed row count.
    // Why:
    // Those rows are painted or printed, and that count decides whether the folder's reserved rows grow.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const answer = renderThePrompt(render_input);
    // ```
    let answer: PromptRenderAnswer = render_the_prompt(&render_input);
    // What:
    // `if let Some(directory) = state_folder` updates the state only when one exists;
    // `answer.needed_rows > previous_rows` checks for a larger need at this width.
    // Why:
    // The owner chose that "the state file records the larger count for the next prompt in that folder";
    // a layout that needs no more rows leaves the file untouched.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (stateFolder !== undefined && answer.neededRows > (kept.rowsByWidth.get(width) ?? 0)) {
    //   kept.rowsByWidth.set(width, answer.neededRows);
    //   try { writeKeptState(workingFolder, stateFolder, kept); } catch {}
    // }
    // ```
    if let Some(directory) = state_folder {
        // `previous_rows` is the stored count for this width or 0 when absent.
        let previous_rows: usize = kept.rows_by_width.get(&window_width).copied().unwrap_or(0);
        if answer.needed_rows > previous_rows {
            // `let mut updated = kept.clone()` copies the state so the old file stays whole on a write failure.
            let mut updated: KeptForFolder = kept.clone();
            // `insert` stores the larger row count for this width.
            updated
                .rows_by_width
                .insert(window_width, answer.needed_rows);
            // `write_kept_state` replaces the state file whole by rename; a failure is ignored so the prompt still draws.
            let _save_result: Result<(), String> =
                write_kept_state(working_folder, directory, &updated);
        }
    }
    // `Ok(answer)` returns the drawn rows and needed count to the caller.
    return Ok(answer);
}

/// What:
/// Runs one render from this process's folder, environment, configuration and state,
/// then prints the encoded rows.
/// `shell`, `window_width`, `exit_status`, `background_jobs` are copied inputs;
/// `command_started_at` is optional borrowed Unix epoch seconds;
/// `results_folder` is an optional borrowed results-folder path;
/// `Result<(), String>` is success or a message printed to standard error by the command line runner.
/// Why:
/// This is the whole `async-prompt render` command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runRender(shell, width, status, startedAt, resultsFolder, jobs): void | Error {
///   ...
/// }
/// ```
pub fn run_render(
    shell: PromptShell,
    window_width: usize,
    exit_status: i32,
    command_started_at: Option<&str>,
    results_folder: Option<&Path>,
    background_jobs: usize,
) -> Result<(), String> {
    // What:
    // `load_configuration()?` reads the configuration files and returns any folder-listing failure early.
    // Why:
    // Render draws the lines and segment cuts from the same prepared configuration `start` read.
    let loaded = load_configuration()?;
    // What:
    // The struct destructuring moves the prepared configuration out; `loaded.notices` is dropped.
    // Why:
    // The `start` command already prints configuration notices once for each prompt,
    // and a repaint must not write over the prompt row with a repeat notice.
    let configuration: Configuration = loaded.configuration;
    // What:
    // `env::current_dir()` reads this process's working folder.
    // `.map_err(|error| ...)` turns a failure into a message; `?` returns it.
    // Why:
    // The prompt shows the folder the shell runs in, and its Git and state files belong to that folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const workingFolder = process.cwd();
    // ```
    let working_folder: PathBuf = env::current_dir().map_err(|error| {
        return format!("cannot read the working folder: {error}");
    })?;
    // What:
    // `MachineThePromptRunsOn::as_it_is()` copies the environment and `/` root for the known-at-once readers.
    // Why:
    // The readers check user, host, container and Git files through that view.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const machine = createMachineView();
    // ```
    let machine: MachineThePromptRunsOn = MachineThePromptRunsOn::as_it_is();
    // What:
    // `state_directory()` reads the XDG state folder as an `Option<PathBuf>`.
    // Why:
    // Without a usable state folder, the folder's kept state is simply empty.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const stateFolder = stateDirectory();
    // ```
    let state_folder: Option<PathBuf> = state_directory();
    // What:
    // `render_from_files(...)` gathers values, draws the rows and records a larger row need.
    // Why:
    // The command line wrapper shares this one drawing path with the worker's late painting.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const answer = renderFromFiles(configuration, workingFolder, machine, stateFolder, shell, width, status, startedAt, resultsFolder, jobs, { kind: 'from-folder-state' });
    // ```
    let answer: PromptRenderAnswer = render_from_files(
        &configuration,
        &working_folder,
        &machine,
        state_folder.as_deref(),
        shell,
        window_width,
        exit_status,
        command_started_at,
        results_folder,
        background_jobs,
        ReservedRowsForRender::FromFolderState,
    )?;
    // What:
    // `let mut stdout = std::io::stdout();` borrows this process's standard output for writing.
    // Why:
    // The hook reads the rows from standard output.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const out = process.stdout;
    // ```
    let mut stdout = std::io::stdout();
    // What:
    // `for row in &answer.rows` borrows each already-encoded row in order.
    // Why:
    // Each row becomes one output line.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const row of answer.rows) console.log(row);
    // ```
    for row in &answer.rows {
        // What:
        // `writeln!(stdout, "{row}")` writes the row and a line feed;
        // `.map_err(|error| ...)` turns a write failure into our message; `?` returns it.
        // Why:
        // The shell receives rows separated by newlines.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // process.stdout.write(row + '\\n');
        // ```
        writeln!(stdout, "{row}").map_err(|error| {
            return format!("cannot print a prompt row: {error}");
        })?;
    }
    // What:
    // `stdout.flush()` pushes buffered bytes out before `main` exits with `process::exit`.
    // `.map_err(...)` and `?` report a flush failure.
    // Why:
    // A shell reading through a pipe must receive every row before this process ends.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // // Node writes synchronously enough for these rows.
    // ```
    stdout.flush().map_err(|error| {
        return format!("cannot flush the prompt rows: {error}");
    })?;
    // What:
    // `Ok(())` constructs the success variant with no value.
    // Why:
    // The command line runner sees exit code zero.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return;
    // ```
    return Ok(());
}

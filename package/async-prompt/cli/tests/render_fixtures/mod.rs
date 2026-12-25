#![allow(dead_code)]
//! What:
//! Shared fixtures for the render tests:
//! disposable folders under the package's build folder,
//! configuration loading,
//! shell-encoding width helpers,
//! and a real `bash --norc --noprofile -i` session on a pseudo-terminal.
//! Why:
//! No test writes under `/tmp` or touches a real home,
//! and the bash prompt-width check needs the real line editor reading render's variable value.

/// Import the file functions.
/// What:
/// `fs` makes folders,
/// writes files and removes the disposable folder.
/// Why:
/// Each fixture creates real configuration and working folders for tests.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
/// ```
use std::fs;

/// Import the raw descriptor wrapper and file type.
/// What:
/// `OwnedFd` owns one operating system descriptor,
/// and `BorrowedFd` lends one without closing it.
/// Why:
/// The pseudo-terminal master and slave become `File`s and the child sets its controlling terminal through a borrowed descriptor.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: descriptors are plain numbers in Node.
/// ```
use std::os::fd::{
    BorrowedFd,
    OwnedFd,
};

/// Import the Unix command extension trait.
/// What:
/// `CommandExt` adds `pre_exec`,
/// code that runs in the child between fork and exec.
/// Why:
/// The bash child must become a session leader with the pseudo-terminal as its controlling terminal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawn } from 'node:child_process';
/// ```
use std::os::unix::process::CommandExt;

/// Import the borrowed and owned path types.
/// What:
/// `Path` is a borrowed file path;
/// its sibling `PathBuf` owns its text and can grow.
/// Why:
/// Helpers take borrowed fixture paths and return owned paths they built.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// Import the child process types and stream selections.
/// What:
/// `Command` starts a program,
/// `Child` is its handle,
/// `Stdio` picks its streams,
/// and `ExitStatus` says how it ended.
/// Why:
/// The pseudo-terminal bash test starts bash with its three streams on the terminal and ends it deterministically.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawn } from 'node:child_process';
/// ```
use std::process::{
    Child,
    Command,
    ExitStatus,
    Stdio,
};

/// Import the atomic counter.
/// What:
/// `AtomicU64` is a 64-bit whole number changed safely from several threads.
/// Why:
/// Each scratch folder gets a unique number even when tests run beside each other.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: JS runs on one thread.
/// ```
use std::sync::atomic::{
    AtomicU64,
    Ordering,
};

/// Import the message channel and timeout error.
/// What:
/// `mpsc::channel` makes a one-way queue between threads;
/// `Receiver` is its reading end and `RecvTimeoutError` says whether a wait timed out or ended.
/// Why:
/// A reader thread waits on the pseudo-terminal while the test waits with a deadline for the prompt.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: MessageChannel serves this role.
/// ```
use std::sync::mpsc::{
    self,
    Receiver,
    RecvTimeoutError,
};

/// Import the thread starter.
/// What:
/// `std::thread::spawn` starts a function beside the caller in the same process.
/// Why:
/// Reading the pseudo-terminal blocks,
/// so one thread reads while the test waits with a timeout.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Worker } from 'node:worker_threads';
/// ```
use std::thread;

/// Import the clock and span types.
/// What:
/// `Instant` is a monotonic moment and `Duration` a span of time.
/// Why:
/// Every wait in these tests has a deadline so nothing waits forever.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: Date.now() and setTimeout use milliseconds.
/// ```
use std::time::{
    Duration,
    Instant,
};

/// Import the read and write traits.
/// What:
/// `Read` gives `read` on the pseudo-terminal master,
/// and `Write` gives `write_all` and `flush`.
/// Why:
/// The test reads bash's output and types characters into the terminal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: streams carry these methods in Node.
/// ```
use std::io::{
    Read,
    Write,
};

/// Import the epoch clock and constant.
/// What:
/// `SystemTime` is the wall clock and `UNIX_EPOCH` the moment it counts from.
/// Why:
/// A scratch folder name includes a time number so runs in parallel processes do not collide.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: Date.now() gives milliseconds.
/// ```
use std::time::{
    SystemTime,
    UNIX_EPOCH,
};

/// Import the pseudo-terminal calls.
/// What:
/// `openpt`,
/// `grantpt`,
/// `unlockpt` and `ioctl_tiocgptpeer` open the master and slave sides of a terminal.
/// Why:
/// The bash line-editor test needs a real terminal so readline counts the prompt's width.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No Node equivalent; a native addon or a pty library would do this.
/// ```
use rustix::pty::{
    OpenptFlags,
    grantpt,
    ioctl_tiocgptpeer,
    openpt,
    unlockpt,
};

/// Import the terminal window-size call and its structure.
/// What:
/// `tcsetwinsize` sets a terminal's row and column counts,
/// and `Winsize` carries them.
/// Why:
/// The test chooses a narrow 20-column window so a miscounted style sequence changes readline's wrap output.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No direct Node call for terminal window size on a raw descriptor.
/// ```
use rustix::termios::{
    Winsize,
    tcsetwinsize,
};

/// Import the width trait.
/// What:
/// `UnicodeWidthStr` counts the screen columns of a visible text.
/// Why:
/// Render tests assert that every row fits its window in visible columns.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import stringWidth from 'string-width';
/// ```
use unicode_width::UnicodeWidthStr;

/// Import the listener that ignores every terminal event.
/// What:
/// `alacritty_terminal` is the Alacritty terminal emulator as a library,
/// the part of it that turns a program's bytes into a screen of rows.
/// `VoidListener` takes the events a terminal reports,
/// such as a bell or a new window title,
/// and does nothing with them.
/// Why:
/// `screen_after` only reads the finished screen,
/// and bash asks the terminal nothing it has to answer.
/// The screen tests' listener answers such questions,
/// which a running shell needs and finished bytes do not.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ignoreEvents = (): void => {};
/// ```
use alacritty_terminal::event::VoidListener;

/// Import the terminal grid index types.
/// What:
/// `Line` is a row number,
/// `Column` a column number and `Point` pairs them.
/// Why:
/// `screen_after` reads each row of the screen by those coordinates.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Point = { line: number; column: number };
/// ```
use alacritty_terminal::index::{
    Column,
    Line,
    Point,
};

/// Import the terminal settings and terminal type.
/// What:
/// `Config` holds scrollback and mode settings,
/// and `Term` is the screen grid that bytes are drawn onto.
/// Why:
/// `screen_after` draws bash's output onto one `Term` and reads it back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Terminal } from '@xterm/headless';
/// ```
use alacritty_terminal::term::{
    Config,
    Term,
};

/// Import the terminal size value.
/// What:
/// `TermSize` is a small record of columns and screen rows,
/// kept in the library's public test module.
/// Why:
/// `Term::new` asks for the size of the screen it draws.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TermSize = { columns: number; screenLines: number };
/// ```
use alacritty_terminal::term::test::TermSize;

/// Import the byte parser that drives the terminal.
/// What:
/// `Processor` reads text and control sequences from bytes and calls the matching method of `Term` for each.
/// Why:
/// The bytes bash printed have to reach the screen grid as a terminal would take them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built into @xterm/headless: terminal.write(bytes) parses them.
/// ```
use alacritty_terminal::vte::ansi::Processor;

/// Import the configuration loader.
/// What:
/// `load_configuration_from_folder` reads and prepares the `.jsonc` files in one folder.
/// Why:
/// Each test writes its own configuration and loads it into the prepared type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { loadConfigurationFromFolder } from '../src/reading_the_configuration/reading_the_configuration_folder.ts';
/// ```
use async_prompt::reading_the_configuration::reading_the_configuration_folder::load_configuration_from_folder;

/// Import the prepared configuration type.
/// What:
/// `Configuration` holds the configured lines,
/// segment settings and account masking.
/// Why:
/// The test input builder takes one prepared configuration.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Configuration } from '../src/reading_the_configuration/configuration_ready_to_use.ts';
/// ```
use async_prompt::reading_the_configuration::configuration_ready_to_use::Configuration;

/// Import the known-at-once value record.
/// What:
/// `SegmentsKnownAtOnce` holds folder,
/// branch,
/// operation,
/// user/host and container marker values.
/// Why:
/// Tests set known-at-once values directly without reading the machine's real files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { SegmentsKnownAtOnce } from '../src/reading_what_is_known_at_once/the_segments_known_at_once.ts';
/// ```
use async_prompt::reading_what_is_known_at_once::the_segments_known_at_once::SegmentsKnownAtOnce;

/// Import the user-and-host record.
/// What:
/// `UserAndHost` holds the optional user and host names Starship would show.
/// Why:
/// Every test input starts with both hidden.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { UserAndHost } from '../src/reading_what_is_known_at_once/reading_the_user_and_host.ts';
/// ```
use async_prompt::reading_what_is_known_at_once::reading_the_user_and_host::UserAndHost;

/// Import the render request type.
/// What:
/// `PromptRenderInput` holds every input a render reads.
/// Why:
/// The builder returns this type for tests to adjust.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { PromptRenderInput } from '../src/rendering_the_prompt/what_render_is_given_and_gives.ts';
/// ```
use async_prompt::rendering_the_prompt::what_render_is_given_and_gives::PromptRenderInput;

/// Import the shell enum.
/// What:
/// `PromptShell` names bash,
/// zsh,
/// fish and PowerShell.
/// Why:
/// Width helpers decode each shell's markers differently.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PromptShell } from '../src/making_text_safe_for_a_shell_and_a_terminal/shell_whose_prompt_receives_text.ts';
/// ```
use async_prompt::making_text_safe_for_a_shell_and_a_terminal::shell_whose_prompt_receives_text::PromptShell;

/// Import the SGR sequence finder.
/// What:
/// `style_sequence_length` gives the byte length of one SGR style sequence at the start of text.
/// Why:
/// The visible-text helper strips those exact zero-width sequences.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { styleSequenceLength } from '../src/making_text_safe_for_a_shell_and_a_terminal/style_sequence_in_prompt_text.ts';
/// ```
use async_prompt::making_text_safe_for_a_shell_and_a_terminal::style_sequence_in_prompt_text::style_sequence_length;

/// What:
/// The first scratch folder number in this test process.
/// `u64` matches `AtomicU64` (siblings:
/// `u32`,
/// `usize`).
/// Why:
/// The counter starts at zero and gives every scratch folder its own number.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// let nextFolderNumber = 0n;
/// ```
static NEXT_FOLDER_NUMBER: AtomicU64 = AtomicU64::new(0);

/// What:
/// One fresh folder under the package's build directory,
/// removed when dropped.
/// Why:
/// Tests never write under `/tmp` or touch a real configuration,
/// state or home folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class RenderScratch {
///   readonly path: string;
///   constructor(name: string) { /* under target/test-scratch */ }
///   dir(relative: string): string { /* mkdir and return */ }
///   dispose(): void { /* rm recursive */ }
/// }
/// ```
pub struct RenderScratch {
    /// The root folder this scratch owns.
    pub path: PathBuf,
}

impl RenderScratch {
    /// What:
    /// Makes one unique folder under `target/test-scratch` and returns its owner.
    /// `name` is borrowed text that labels the folder (sibling:
    /// `String`,
    /// owned).
    /// Why:
    /// Each test gets a private place for its files and the folder removes itself on drop.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function newScratch(name: string): RenderScratch { ... }
    /// ```
    pub fn new(name: &str) -> RenderScratch {
        // What:
        // `env!("CARGO_MANIFEST_DIR")` is the package folder known at compile time.
        // `PathBuf::from` owns that path.
        // Why:
        // Test scratch lives under the package's build output, never under `/tmp`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const packageRoot = new URL('..', import.meta.url).pathname;
        // ```
        let package_root: PathBuf = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        // What:
        // `SystemTime::now().duration_since(UNIX_EPOCH)` reads wall time since 1970;
        // `.expect(...)` takes its span and `.as_nanos()` gives nanoseconds.
        // Why:
        // A time number and the process number keep folders of parallel test processes apart.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const timeNumber = Date.now();
        // ```
        let time_number: u128 = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("clock after epoch")
            .as_nanos();
        // `next` is this folder's counter value; `fetch_add(1, Ordering::Relaxed)` increments it atomically.
        let next: u64 = NEXT_FOLDER_NUMBER.fetch_add(1, Ordering::Relaxed);
        // What:
        // `format!` joins the test name, process number, time number and counter into one folder name.
        // Why:
        // Every test and every parallel process gets a folder name no other run shares.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const folderName = `${name}-${process.pid}-${timeNumber}-${next}`;
        // ```
        let folder_name: String = format!("{name}-{}-{time_number}-{next}", std::process::id());
        // `package_root.join("target").join("test-scratch").join(folder_name)` builds the full path.
        let path: PathBuf = package_root
            .join("target")
            .join("test-scratch")
            .join(folder_name);
        // `fs::create_dir_all(&path)` makes the folder and missing parents.
        fs::create_dir_all(&path).expect("make render scratch folder");
        // `RenderScratch { path }` returns the owner whose drop removes the folder.
        return RenderScratch {
            path,
        };
    }

    /// What:
    /// Makes a child folder below this scratch and returns its owned path.
    /// `relative` is borrowed relative path text (sibling:
    /// `String`,
    /// owned).
    /// Why:
    /// Tests lay out working,
    /// configuration,
    /// state and home folders inside their scratch.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function dir(relative: string): string { mkdirSync(join(this.path, relative), { recursive: true }); return join(this.path, relative); }
    /// ```
    pub fn dir(
        &self,
        relative: &str,
    ) -> PathBuf {
        // `self.path.join(relative)` builds the child path without touching the filesystem.
        let folder: PathBuf = self.path.join(relative);
        // `fs::create_dir_all(&folder)` creates the folder and missing parents.
        fs::create_dir_all(&folder).expect("make scratch folder");
        // `return folder;` hands the owned path to the test.
        return folder;
    }
}

impl Drop for RenderScratch {
    /// What:
    /// Removes this scratch folder and everything under it.
    /// Why:
    /// The test leaves no files behind when it ends,
    /// including on an assertion failure.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // rmSync(this.path, { recursive: true, force: true });
    /// ```
    fn drop(&mut self) {
        // What:
        // `fs::remove_dir_all(&self.path)` removes the folder and its contents;
        // `let _ = ...` ignores a failure that leaves only a folder under the build directory.
        // Why:
        // Cleanup must not replace a test's own failure with a removal error.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // try { rmSync(this.path, { recursive: true, force: true }); } catch {}
        // ```
        let _cleanup_result: std::io::Result<()> = fs::remove_dir_all(&self.path);
    }
}

/// What:
/// Writes `json` as `prompt.jsonc` in a fresh configuration folder and loads it.
/// `scratch` is borrowed;
/// `json` is borrowed JSONC text (sibling:
/// `String`,
/// owned).
/// `Configuration` is the owned prepared configuration.
/// Why:
/// Tests need a real loaded configuration for the lines and segment cut settings they check.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function configurationFrom(scratch: RenderScratch, json: string): Configuration {
///   const folder = scratch.dir('config');
///   writeFileSync(join(folder, 'prompt.jsonc'), json);
///   const loaded = loadConfigurationFromFolder(folder);
///   return loaded.configuration;
/// }
/// ```
pub fn configuration_from(
    scratch: &RenderScratch,
    json: &str,
) -> Configuration {
    // `config_folder` is the scratch folder where the configuration file goes.
    let config_folder: PathBuf = scratch.dir("config");
    // `fs::write(config_folder.join("prompt.jsonc"), json)` writes the test's JSONC configuration.
    fs::write(config_folder.join("prompt.jsonc"), json).expect("write render test configuration");
    // What:
    // `load_configuration_from_folder(&config_folder)` reads the file and shipped default;
    // `.expect(...)` takes the loaded value or fails the test with the message.
    // Why:
    // The render reads the same prepared type the program's own loader builds.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const loaded = loadConfigurationFromFolder(folder);
    // ```
    let loaded =
        load_configuration_from_folder(&config_folder).expect("load render test configuration");
    // `return loaded.configuration;` hands the prepared configuration to the test.
    return loaded.configuration;
}

/// What:
/// Builds a known-at-once record with only the folder set and every conditional value hidden.
/// `folder` is borrowed;
/// `SegmentsKnownAtOnce` owns its folder copy.
/// Why:
/// Every render test starts from a known record and changes only the values it is checking.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function knownAtOnceFor(folder: string): SegmentsKnownAtOnce {
///   return { folder, gitBranch: undefined, gitOperation: undefined, userAndHost: {}, containerOrNetworkNamespace: undefined };
/// }
/// ```
pub fn known_at_once_for(folder: &Path) -> SegmentsKnownAtOnce {
    // What:
    // `folder.to_path_buf()` copies the borrowed folder path into an owned one.
    // Why:
    // The record owns its folder field past the call.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const folderCopy = folder;
    // ```
    let folder_copy: PathBuf = folder.to_path_buf();
    // `SegmentsKnownAtOnce { ... }` builds the record with all optional values absent.
    return SegmentsKnownAtOnce {
        folder: folder_copy,
        git_branch: None,
        git_operation: None,
        user_and_host: UserAndHost {
            user: None,
            host: None,
        },
        container_or_network_namespace: None,
    };
}

/// What:
/// Builds a render request for one loaded configuration,
/// working folder and shell.
/// `configuration` is moved into the request;
/// `working_folder` is owned;
/// `shell` is copied;
/// `window_width` is copied.
/// `PromptRenderInput` owns every field a render reads.
/// Why:
/// Tests state only the fields they vary from this common starting point.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function promptInput(configuration: Configuration, folder: string, shell: PromptShell, width: number): PromptRenderInput {
///   return { shell, windowWidth: width, exitStatus: 0, nowMs: 1700000000000, backgroundJobs: 0, workingFolder: folder, ... };
/// }
/// ```
pub fn prompt_input(
    configuration: Configuration,
    working_folder: PathBuf,
    shell: PromptShell,
    window_width: usize,
) -> PromptRenderInput {
    // `known` is the starting known-at-once record with only this folder.
    let known: SegmentsKnownAtOnce = known_at_once_for(&working_folder);
    // `PromptRenderInput { ... }` fills the remaining fields with fixed test values.
    return PromptRenderInput {
        shell,
        window_width,
        exit_status: 0,
        command_started_at_ms: None,
        now_ms: 1_700_000_000_000,
        background_jobs: 0,
        working_folder: working_folder.clone(),
        home_folder: None,
        user_is_root: false,
        configuration,
        known_at_once: known,
        results: Default::default(),
        last_values: Default::default(),
        // `None` starts a test render with no remembered reserved row count.
        reserved_rows: None,
    };
}

/// What:
/// Removes ANSI SGR style sequences from encoded prompt text and decodes the shell markers.
/// `shell` picks how zsh's doubled percents and `%{`/`%}` markers decode;
/// `row` is borrowed encoded text;
/// `String` is the owned visible text a terminal draws.
/// Why:
/// Tests check the visible width and hostile text of each shell's encoded row.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function visibleTextOfRow(shell: PromptShell, row: string): string {
///   let text = row;
///   if (shell === 'bash') text = text.replace(/[\\x01\\x02]/g, '');
///   if (shell === 'zsh') text = text.replaceAll('%{', '').replaceAll('%}', '');
///   text = stripSgr(text);
///   if (shell === 'zsh') text = text.replaceAll('%%', '%');
///   return text;
/// }
/// ```
pub fn visible_text_of_row(
    shell: PromptShell,
    row: &str,
) -> String {
    // `String::new()` starts the owned visible text before any shell decoding.
    // Why:
    // The loop copies non-style bytes and decodes shell markers as it goes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let visible = '';
    // ```
    let mut visible_text: String = String::new();
    // What:
    // `rest` is the remaining borrowed suffix of `row`; `&str` is borrowed text (sibling: `String`, owned).
    // Why:
    // The loop advances over one style sequence or one character per turn.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let rest = row;
    // ```
    let mut rest: &str = row;
    // `while !rest.is_empty()` walks the whole row.
    while !rest.is_empty() {
        // What:
        // `style_sequence_length(rest)` returns the byte length of a leading SGR sequence, or `None`.
        // Why:
        // Style bytes draw no visible characters.
        if let Some(length) = style_sequence_length(rest) {
            // `rest = &rest[length..]` skips the style sequence.
            rest = &rest[length..];
            continue;
        }
        // What:
        // `rest.chars().next()` reads the next character; `let Some(character) = ... else { break; }` binds it.
        // Why:
        // Shell markers and ordinary characters are decoded one at a time.
        let Some(character) = rest.chars().next() else {
            break;
        };
        // What:
        // `match (shell, character)` handles the shell-specific markers and keeps visible characters.
        // Bash's `\x01` and `\x02` and zsh's `%{` `%}` markers are dropped;
        // zsh's doubled `%` becomes one `%`.
        // Why:
        // The tests read what the terminal draws, not the line editor's markers.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // switch (shell) { ... }
        // ```
        match shell {
            // What:
            // `PromptShell::Bash` drops Readline's start and end markers and copies everything else.
            // Why:
            // The markers only tell the line editor to skip style bytes.
            PromptShell::Bash => {
                if character != '\u{1}' && character != '\u{2}' {
                    visible_text.push(character);
                }
            }
            // What:
            // `PromptShell::Zsh` decodes `%{` and `%}` markers and `%%` back to `%`.
            // Why:
            // The encoded row doubles percent signs and wraps styles in `%{...%}`.
            PromptShell::Zsh => {
                if character == '%' && rest.starts_with("%{") {
                    rest = &rest[2..];
                    continue;
                }
                if character == '%' && rest.starts_with("%}") {
                    rest = &rest[2..];
                    continue;
                }
                if character == '%' && rest.starts_with("%%") {
                    visible_text.push('%');
                    rest = &rest[2..];
                    continue;
                }
                visible_text.push(character);
            }
            // What:
            // `PromptShell::Fish | PromptShell::PowerShell` copies every non-style character.
            // Why:
            // Neither shell adds non-printing markers around SGR sequences.
            PromptShell::Fish | PromptShell::PowerShell => {
                visible_text.push(character);
            }
        }
        // `rest = &rest[character.len_utf8()..]` advances past the character just copied or dropped.
        rest = &rest[character.len_utf8()..];
    }
    // `return visible_text;` hands the decoded visible text back.
    return visible_text;
}

/// What:
/// Counts the visible screen columns of one encoded row.
/// `shell` picks the marker decoding;
/// `row` is borrowed encoded text;
/// `usize` is the column count.
/// Why:
/// Tests assert no row is wider than the window even after styles and shell markers were added.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function visibleWidthOfRow(shell: PromptShell, row: string): number {
///   return stringWidth(visibleTextOfRow(shell, row));
/// }
/// ```
pub fn visible_width_of_row(
    shell: PromptShell,
    row: &str,
) -> usize {
    // `shown` is the decoded text the terminal draws.
    let shown: String = visible_text_of_row(shell, row);
    // `.width()` counts its screen columns with `UnicodeWidthStr`.
    return shown.width();
}

/// What:
/// Removes ANSI SGR sequences from raw terminal output bytes.
/// `bytes` is borrowed output (sibling:
/// `Vec<u8>`,
/// owned);
/// `Vec<u8>` is the owned filtered bytes (sibling:
/// `&[u8]`,
/// borrowed).
/// Why:
/// The bash width test compares readline's cursor behavior for a styled prompt and a plain one
/// after ignoring only the style bytes the plain one lacks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function stripSgr(bytes: Uint8Array): Uint8Array {
///   let out = [];
///   for (let i = 0; i < bytes.length; i++) {
///     if (bytes[i] === 0x1b && bytes[i+1] === 0x5b) { ... skip to m ... }
///     else out.push(bytes[i]);
///   }
///   return Uint8Array.from(out);
/// }
/// ```
pub fn strip_sgr(bytes: &[u8]) -> Vec<u8> {
    // `Vec::new()` starts the owned filtered bytes.
    let mut out: Vec<u8> = Vec::new();
    // `index` starts at byte 0 and moves through the output.
    let mut index: usize = 0;
    while index < bytes.len() {
        // What:
        // `bytes[index] == 0x1b && bytes.get(index + 1) == Some(&b'[')` tests for a CSI introducer.
        // Why:
        // Only an SGR sequence ending in `m` is dropped; other terminal controls stay.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (bytes[i] === 0x1b && bytes[i+1] === 0x5b) { ... }
        // ```
        if bytes[index] == 0x1b && bytes.get(index + 1) == Some(&b'[') {
            // `cursor` walks parameter bytes after `ESC [`.
            let mut cursor: usize = index + 2;
            // `while cursor < bytes.len()` scans digits, `;` and `:`.
            while cursor < bytes.len()
                && (bytes[cursor].is_ascii_digit()
                    || bytes[cursor] == b';'
                    || bytes[cursor] == b':')
            {
                cursor += 1;
            }
            // What:
            // `bytes.get(cursor) == Some(&b'm')` checks for the SGR terminator.
            // Why:
            // Only an SGR sequence is dropped; another CSI command is copied as it came.
            if bytes.get(cursor) == Some(&b'm') {
                // `index = cursor + 1` skips the whole SGR sequence.
                index = cursor + 1;
                continue;
            }
        }
        // `out.push(bytes[index])` copies one byte that is not part of an SGR sequence.
        out.push(bytes[index]);
        index += 1;
    }
    return out;
}

/// What:
/// The rows of a pseudo-terminal that bash is started on and that `screen_after` draws.
/// `u16` is the whole number type a terminal's window size uses
/// (siblings:
/// `usize`,
/// `u32`).
/// Why:
/// Both have to agree,
/// so the drawn screen is the one bash laid its lines out for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TERMINAL_ROWS = 24;
/// ```
const TERMINAL_ROWS: u16 = 24;

/// What:
/// What a terminal shows:
/// the text of each screen row from top to bottom,
/// and the cursor's row and column.
/// `Vec<String>` is an owned list of owned texts.
/// `i32` is the signed row number the terminal library uses,
/// and `usize` the column.
/// Why:
/// Two runs of bash are the same to a person when their screens and cursors are,
/// whatever bytes drew them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ShownScreen = { rows: string[]; cursorRow: number; cursorColumn: number };
/// ```
#[derive(Debug, Eq, PartialEq)]
pub struct ShownScreen {
    /// The text of every screen row from top to bottom.
    pub rows: Vec<String>,
    /// The cursor's zero-based screen row.
    pub cursor_row: i32,
    /// The cursor's zero-based column.
    pub cursor_column: usize,
}

/// What:
/// Draws `output` onto a new terminal `columns` wide and returns what it shows.
/// `&[u8]` lends the bytes a program printed
/// (sibling:
/// `Vec<u8>`,
/// owned).
/// Why:
/// Bash redraws a line in more than one way
/// (`doc/troubleshooting/bash-before-5-3-patch-17-prints-a-styled-multibyte-prompt-twice.md`):
/// bash before 5.3 patch 17 prints a prompt holding color bytes and a character of several bytes a second time
/// while the typed text arrives,
/// which leaves the screen as it was.
/// A test about where bash counts the cursor has to read the screen,
/// not the bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function screenAfter(output: Uint8Array, columns: number): ShownScreen {
///   const terminal = new Terminal({ cols: columns, rows: TERMINAL_ROWS });
///   terminal.write(output);
///   return { rows: rowTexts(terminal), cursorRow: terminal.buffer.cursorY, cursorColumn: terminal.buffer.cursorX };
/// }
/// ```
pub fn screen_after(
    output: &[u8],
    columns: u16,
) -> ShownScreen {
    // `TermSize::new` takes columns and rows as `usize`; `usize::from` widens each `u16` without loss.
    let size: TermSize = TermSize::new(usize::from(columns), usize::from(TERMINAL_ROWS));
    // What:     `Term::new(Config::default(), &size, VoidListener)` makes an empty screen with default settings;
    //           `&size` lends the size, and `VoidListener` ignores terminal events.
    // Why:      The bytes need a screen to be drawn on.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const terminal = new Terminal({ cols: columns, rows: TERMINAL_ROWS });
    // ```
    let mut terminal: Term<VoidListener> = Term::new(Config::default(), &size, VoidListener);
    // `Processor::new()` starts a parser with no half-read control sequence.
    let mut parser: Processor = Processor::new();
    // `&mut terminal` lends the screen for the parser to draw on.
    parser.advance(&mut terminal, output);
    // `Vec::new()` starts the owned list of row texts.
    let mut rows: Vec<String> = Vec::new();
    for row in 0..i32::from(TERMINAL_ROWS) {
        // `Point::new` names the row's first and last cells.
        let start: Point = Point::new(Line(row), Column(0));
        let end: Point = Point::new(Line(row), Column(usize::from(columns) - 1));
        // `bounds_to_string` returns the text between the two cells.
        rows.push(terminal.bounds_to_string(start, end));
    }
    // `renderable_content().cursor.point` is where the terminal shows its cursor.
    let cursor: Point = terminal.renderable_content().cursor.point;
    // `ShownScreen { ... }` builds the record, and `return` hands it to the caller.
    return ShownScreen {
        rows,
        cursor_row: cursor.line.0,
        cursor_column: cursor.column.0,
    };
}

/// What:
/// Runs `bash --norc --noprofile -i` on a pseudo-terminal with `PS1='${__async_prompt_text}'`
/// and that variable set to `prompt_value`,
/// types `typed`,
/// and returns the bytes bash printed.
/// `home` is borrowed and becomes the child's `HOME`;
/// `prompt_value` is borrowed;
/// `typed` is borrowed;
/// `columns` is the terminal width in columns;
/// `Vec<u8>` is the collected terminal output before exit.
/// Why:
/// Only a real interactive bash shows whether Readline counts render's style markers as zero-width.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function bashPtyOutput(home: string, promptValue: string, typed: string, columns: number): Uint8Array { ... }
/// ```
pub fn bash_pty_output(
    home: &Path,
    prompt_value: &str,
    typed: &str,
    columns: u16,
) -> Vec<u8> {
    // What:
    // `openpt(OpenptFlags::RDWR | OpenptFlags::NOCTTY | OpenptFlags::CLOEXEC)` opens the master side
    // of a new pseudo-terminal; `.expect(...)` takes the owned descriptor.
    // Why:
    // The test needs a real terminal device for bash's line editor.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const master = openpt();
    // ```
    let master: OwnedFd = openpt(OpenptFlags::RDWR | OpenptFlags::NOCTTY | OpenptFlags::CLOEXEC)
        .expect("open pseudo-terminal master");
    // `grantpt(&master)` and `unlockpt(&master)` make the slave side available to open.
    grantpt(&master).expect("grant pseudo-terminal");
    unlockpt(&master).expect("unlock pseudo-terminal");
    // `slave` is the other side of the terminal, owned by this process until spawn clones it.
    let slave: OwnedFd = ioctl_tiocgptpeer(&master, OpenptFlags::RDWR | OpenptFlags::NOCTTY)
        .expect("open pseudo-terminal slave");
    // What:
    // `Winsize { ... }` fixes the terminal at `TERMINAL_ROWS` rows and `columns` columns, with no pixel size.
    // Why:
    // The test picks a narrow width where a miscounted prompt wraps at the wrong column.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const winsize = { rows: TERMINAL_ROWS, cols: columns, pixelWidth: 0, pixelHeight: 0 };
    // ```
    let winsize: Winsize = Winsize {
        ws_row: TERMINAL_ROWS,
        ws_col: columns,
        ws_xpixel: 0,
        ws_ypixel: 0,
    };
    // `tcsetwinsize(&master, winsize)` applies that size to the terminal pair.
    tcsetwinsize(&master, winsize).expect("set pseudo-terminal size");
    // `master_file` owns the reading side; `master_writer` is a duplicate for typing.
    let master_file: std::fs::File = std::fs::File::from(master);
    let mut master_writer: std::fs::File = master_file.try_clone().expect("clone pty master");
    // What:
    // Three cloned slave descriptors become the child's standard input, output and error;
    // `File::from(OwnedFd)` wraps each owned descriptor.
    // Why:
    // Bash must see a terminal on all three descriptors to run interactive readline.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const stdinFd = slave.dup(); const stdoutFd = slave.dup(); const stderrFd = slave.dup();
    // ```
    let slave_in: std::fs::File =
        std::fs::File::from(slave.try_clone().expect("clone pty slave for stdin"));
    let slave_out: std::fs::File =
        std::fs::File::from(slave.try_clone().expect("clone pty slave for stdout"));
    let slave_err: std::fs::File = std::fs::File::from(slave);
    // `controlling_slave` stays a duplicate whose raw number the child uses to set the controlling terminal.
    let controlling_slave: OwnedFd = slave_in
        .try_clone()
        .expect("duplicate pty slave for controlling terminal")
        .into();
    // `controlling_number` is the raw descriptor number lent to the child's pre-exec step.
    let controlling_number: i32 = std::os::fd::AsRawFd::as_raw_fd(&controlling_slave);
    // What:
    // `Command::new("bash")` describes starting bash; the arguments skip startup files and ask for interactive mode.
    // Why:
    // The test runs the same bash a person would without loading their own startup files.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const command = spawnCommand('bash', ['--norc', '--noprofile', '-i']);
    // ```
    let mut command: Command = Command::new("bash");
    command.args(["--norc", "--noprofile", "-i"]);
    // What:
    // `.env_clear()` removes inherited variables; `.env(...)` adds only the test's own.
    // Why:
    // The host's prompt, locale and user configuration must not change bash's line editor.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // command.env = { HOME: home, PS1: '${__async_prompt_text}', __async_prompt_text: promptValue, ... };
    // ```
    command.env_clear();
    command.env("HOME", home);
    command.env("PATH", "/usr/bin:/bin");
    command.env("TERM", "xterm");
    command.env("LANG", "C.UTF-8");
    command.env("LC_ALL", "C.UTF-8");
    command.env("PS1", "${__async_prompt_text}");
    command.env("__async_prompt_text", prompt_value);
    // What:
    // `.stdin(...)`, `.stdout(...)` and `.stderr(...)` connect the child's streams to the pseudo-terminal.
    // Why:
    // Readline reads keystrokes and writes the prompt on that terminal.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // command.stdio = [stdinFd, stdoutFd, stderrFd];
    // ```
    command.stdin(Stdio::from(slave_in));
    command.stdout(Stdio::from(slave_out));
    command.stderr(Stdio::from(slave_err));
    // What:
    // `unsafe { command.pre_exec(move || { ... }) }` registers the child's setup before exec:
    // `setsid()` starts a new session, `ioctl_tiocsctty` takes the slave as its controlling terminal.
    // Why:
    // Interactive bash needs its own session and controlling terminal.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // // Node has no direct pre-exec hook; a native layer would call setsid and TIOCSCTTY.
    // ```
    unsafe {
        command.pre_exec(move || {
            // What:
            // `rustix::process::setsid()` makes the child a session leader;
            // `.map_err(std::io::Error::from)?` turns a failure into an I/O error for the spawn.
            // Why:
            // A process can take a controlling terminal only after starting its own session.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // setsid();
            // ```
            rustix::process::setsid().map_err(std::io::Error::from)?;
            // What:
            // `BorrowedFd::borrow_raw(controlling_number)` lends the slave descriptor;
            // `rustix::process::ioctl_tiocsctty(...)` sets it as the controlling terminal.
            // Why:
            // Bash's terminal handling and readline require a controlling terminal.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // ioctl(fd, TIOCSCTTY, 0);
            // ```
            let controlling: BorrowedFd<'_> = BorrowedFd::borrow_raw(controlling_number);
            rustix::process::ioctl_tiocsctty(controlling).map_err(std::io::Error::from)?;
            return Ok(());
        });
    }
    // What:
    // `command.spawn()` starts bash and returns the `Child` handle; `.expect(...)` takes it.
    // Why:
    // The test drives this one bash session and ends it before returning.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const child = command.spawn();
    // ```
    let mut child: Child = command.spawn().expect("start bash on a pseudo-terminal");
    // What:
    // `drop(controlling_slave)` closes the parent's duplicate now that the child has inherited it.
    // Why:
    // Only the terminal pair should remain open.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // controllingFd.close();
    // ```
    std::mem::drop(controlling_slave);
    // What:
    // `mpsc::channel::<Vec<u8>>()` makes a queue for output chunks read by the helper thread.
    // Why:
    // The reading thread blocks on the terminal while this test waits with a deadline.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const channel = new MessageChannel();
    // ```
    let (sender, receiver): (mpsc::Sender<Vec<u8>>, Receiver<Vec<u8>>) = mpsc::channel();
    // What:
    // `thread::spawn(move || { ... })` reads the master descriptor until it closes or errors.
    // Why:
    // Reading blocks, so it runs beside the timed wait on the receiving end.
    thread::spawn(move || {
        // `reader` owns the master reading file for the thread's whole life.
        let mut reader: std::fs::File = master_file;
        // `buffer` is a fixed 4096-byte array for one read; its siblings `Vec<u8>` and `&mut [u8]` are growable or borrowed.
        let mut buffer: [u8; 4096] = [0; 4096];
        loop {
            // `reader.read(&mut buffer)` blocks until bytes, end of file or an error.
            let read_result: std::io::Result<usize> = reader.read(&mut buffer);
            match read_result {
                // `Ok(0)` means no more output will come.
                Ok(0) => break,
                // What:
                // `Ok(count)` gives the number of bytes read;
                // `buffer[..count].to_vec()` copies them into an owned chunk for the sender.
                // Why:
                // The test collects output chunks across time.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // sender.postMessage(buffer.slice(0, count));
                // ```
                Ok(count) => {
                    // `sender.send(...)` posts the chunk; `.is_err()` ends the reader if the test is gone.
                    if sender.send(buffer[..count].to_vec()).is_err() {
                        break;
                    }
                }
                // An error means the terminal closed; the thread ends.
                Err(_) => break,
            }
        }
    });
    // `collected` is every output byte read so far.
    let mut collected: Vec<u8> = Vec::new();
    // `prompt_deadline` bounds how long bash may take to show its first prompt.
    let prompt_deadline: Instant = Instant::now() + Duration::from_secs(5);
    // `prompt_seen` records whether the prompt character arrived before the deadline.
    let mut prompt_seen: bool = false;
    while Instant::now() < prompt_deadline {
        // What:
        // `receiver.recv_timeout(Duration::from_millis(50))` waits up to 50 ms for one chunk.
        // `Ok(chunk)` extends `collected`; timeout or disconnect leaves the loop's condition to decide.
        // Why:
        // The prompt arrives in one or more chunks; checking the accumulated bytes finds it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const chunk = channel.receive(50);
        // ```
        match receiver.recv_timeout(Duration::from_millis(50)) {
            Ok(chunk) => {
                collected.extend_from_slice(&chunk);
                // `String::from_utf8_lossy(&collected).contains("❯")` asks whether the prompt character appeared.
                if String::from_utf8_lossy(&collected).contains('❯') {
                    prompt_seen = true;
                    break;
                }
            }
            Err(RecvTimeoutError::Timeout) => continue,
            Err(RecvTimeoutError::Disconnected) => break,
        }
    }
    // What:
    // `if prompt_seen && !typed.is_empty()` types the test's characters only after the prompt is ready.
    // Why:
    // Typing before bash starts readline would lose the input.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (promptSeen && typed !== '') masterWriter.write(typed);
    // ```
    if prompt_seen && !typed.is_empty() {
        // `master_writer.write_all(typed.as_bytes())` writes the typed characters into the terminal input.
        master_writer
            .write_all(typed.as_bytes())
            .expect("type into the pseudo-terminal");
        // `master_writer.flush()` sends the typed bytes now.
        master_writer.flush().expect("flush typed bytes");
        // What:
        // The loop collects output until the typed characters have come back and the terminal is quiet for 200 ms,
        // or until a 5-second deadline.
        // Why:
        // Readline echoes typed characters and redraws the prompt in response.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const deadline = Date.now() + 5000; let quietSince = Date.now();
        // while (Date.now() < deadline) { ... }
        // ```
        let typing_deadline: Instant = Instant::now() + Duration::from_secs(5);
        let mut quiet_since: Instant = Instant::now();
        while Instant::now() < typing_deadline {
            match receiver.recv_timeout(Duration::from_millis(50)) {
                Ok(chunk) => {
                    collected.extend_from_slice(&chunk);
                    quiet_since = Instant::now();
                }
                Err(RecvTimeoutError::Timeout) => {
                    let saw_typed: bool = String::from_utf8_lossy(&collected).contains(typed);
                    // `Instant::now().duration_since(quiet_since) >= Duration::from_millis(200)` tests for quiet time.
                    if saw_typed
                        && Instant::now().duration_since(quiet_since) >= Duration::from_millis(200)
                    {
                        break;
                    }
                }
                Err(RecvTimeoutError::Disconnected) => break,
            }
        }
    } else if prompt_seen {
        // A short quiet wait collects any prompt bytes still in flight when nothing is typed.
        let quiet_deadline: Instant = Instant::now() + Duration::from_millis(100);
        while Instant::now() < quiet_deadline {
            if let Ok(chunk) = receiver.recv_timeout(Duration::from_millis(20)) {
                collected.extend_from_slice(&chunk);
            }
        }
    }
    // `output` keeps the bytes printed through the typed line, before the exit commands add more.
    let output: Vec<u8> = collected.clone();
    // What:
    // `master_writer.write_all(b"\x03exit\n")` interrupts readline and leaves bash so the test ends it cleanly.
    // `let _ = ...` ignores a write error if bash already ended.
    // Why:
    // No bash process may be left running after the test.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // writer.write('\\x03exit\\n');
    // ```
    let _written: std::io::Result<()> = master_writer.write_all(b"\x03exit\n");
    // `let _flushed: std::io::Result<()> = ...` ignores a flush error for the same reason.
    let _flushed: std::io::Result<()> = master_writer.flush();
    // What:
    // The wait loop gives bash up to 3 seconds to exit after the commands.
    // `child.try_wait()` asks without blocking whether it has ended.
    // Why:
    // A bash that does not exit must be killed by its process number, never left behind.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // // poll child exit with deadline, then kill if needed
    // ```
    let exit_deadline: Instant = Instant::now() + Duration::from_secs(3);
    let mut child_exited: bool = false;
    while Instant::now() < exit_deadline {
        match child.try_wait() {
            Ok(Some(_status)) => {
                child_exited = true;
                break;
            }
            Ok(None) => {
                std::thread::sleep(Duration::from_millis(20));
            }
            Err(_) => break,
        }
    }
    // What:
    // `if !child_exited { let _ = child.kill(); }` ends a bash that did not leave in time.
    // `child.wait()` then reaps it so no zombie remains.
    // Why:
    // Every process the test started must be gone before it returns.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!exited) child.kill(); child.wait();
    // ```
    if !child_exited {
        let _kill_result: std::io::Result<()> = child.kill();
    }
    let _wait_status: std::io::Result<ExitStatus> = child.wait();
    // What:
    // `drop(master_writer)` closes the last writing side so the reading thread sees the terminal end.
    // Why:
    // The reader thread can then finish and release its descriptor.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // writer.close();
    // ```
    std::mem::drop(master_writer);
    // What:
    // `assert!(prompt_seen, ...)` fails the test when bash never showed the prompt,
    // before `return output;` hands the collected bytes back.
    // Why:
    // A missing prompt means the width check has nothing to compare.
    assert!(
        prompt_seen,
        "bash did not show its prompt: {}",
        String::from_utf8_lossy(&output)
    );
    return output;
}

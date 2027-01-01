//! What:
//! `before-enter init` in a terminal,
//! `init SHELL` printing the hook,
//! and the one offer when no shell has the line.
//! Why:
//! A person ticks the shells in a list,
//! a script prints one hook,
//! and the hook itself never meets a question.

use monochromatic_empty_home as _;

mod common;

/// Import the file functions.
/// What:
/// `fs` is the part of the standard library that reads and writes files.
/// Why:
/// The tests check start files and the record of the offer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { existsSync, mkdirSync, readFileSync } from 'node:fs';
/// ```
use std::fs;

/// Import reading and writing on the terminal.
/// What:
/// `Read` and `Write` are traits for reading bytes and writing them.
/// Why:
/// The pretend terminal is read and keys are written into it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Readable } from 'node:stream';
/// ```
use std::io::{
    Read,
    Write,
};

/// Import the borrowed and owned path types.
/// What:
/// `Path` is a borrowed file path and `PathBuf` owns its text.
/// Why:
/// The tests name a home of their own and its files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// Import the channel between threads.
/// What:
/// `mpsc` lets the reading thread pass bytes to the test thread.
/// Why:
/// Reading a terminal waits,
/// so it runs in a thread of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { MessageChannel } from 'node:worker_threads';
/// ```
use std::sync::mpsc;

/// Import the thread starter.
/// What:
/// `thread` starts a function that runs beside the test.
/// Why:
/// The terminal is read while the test waits and writes keys.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Worker } from 'node:worker_threads';
/// ```
use std::thread;

/// Import the length of a wait.
/// What:
/// `Duration` is a length of time with its unit built in.
/// Why:
/// Every wait has a limit so a broken program fails a test instead of blocking it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const limit = 15_000;
/// ```
use std::time::{
    Duration,
    Instant,
};

/// Import the description of a program for a pretend terminal.
/// What:
/// `CommandBuilder` holds a program,
/// its arguments and its variables.
/// Why:
/// `before-enter init` needs a terminal to show the list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawn } from 'node-pty';
/// ```
use portable_pty::CommandBuilder;

/// Import the pretend terminals.
/// What:
/// `native_pty_system` gives the kind of pretend terminal this system has.
/// Why:
/// A shell asks for a terminal and a list reads keys from one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawn } from 'node-pty';
/// ```
use portable_pty::native_pty_system;

/// Import the terminal size.
/// What:
/// `PtySize` is the number of rows and columns.
/// Why:
/// The list wraps its lines by the width of the terminal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// spawn(program, args, { cols: 120, rows: 24 });
/// ```
use portable_pty::PtySize;

/// Import the link maker.
/// What:
/// `symlink` makes a file that points to another one.
/// Why:
/// The four shell program names stand in a folder on the test's own path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { symlinkSync } from 'node:fs';
/// ```
use std::os::unix::fs::symlink;

/// Import the result of a finished program.
/// What:
/// `Output` is the exit code together with both outputs.
/// Why:
/// Each test compares the exact answer of the program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type SpawnSyncReturns } from 'node:child_process';
/// ```
use std::process::Output;

/// Import which shell a line belongs to.
/// What:
/// `ALL_SHELLS` names fish,
/// bash,
/// zsh and pwsh.
/// Why:
/// Every one of the four shells is checked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Shell } from '@monochromatic-dev/before-enter/reading_shell_text/shell_names.ts';
/// ```
use before_enter::reading_shell_text::shell_names::Shell;

/// Import the name of a shell.
/// What:
/// `shell_name` gives the name of a shell as text.
/// Why:
/// The name selects the start file and the printed hook.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { shellName } from '@monochromatic-dev/before-enter/reading_shell_text/shell_names.ts';
/// ```
use before_enter::reading_shell_text::shell_names::shell_name;

/// Import the hook of each shell.
/// What:
/// `hook_text` prints the code that a start file runs for one shell.
/// Why:
/// `init SHELL` must print exactly this and nothing else.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { hookText } from '@monochromatic-dev/before-enter/answering_the_shell_and_the_person/hook_text_for_each_shell.ts';
/// ```
use before_enter::answering_the_shell_and_the_person::hook_text_for_each_shell::hook_text;

/// Import the real-shell program lookup.
/// What:
/// `shell_path` finds fish,
/// bash,
/// zsh and pwsh on this computer.
/// Why:
/// The start files are only written for shells that are there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { shellPath } from './common/hooks.ts';
/// ```
use crate::common::hooks::shell_path;

/// What:
/// The four shells that every test covers.
/// Why:
/// The rule names fish,
/// bash,
/// zsh and pwsh.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ALL_SHELLS = [Shell.Fish, Shell.Bash, Shell.Zsh, Shell.Pwsh];
/// ```
const ALL_SHELLS: [Shell; 4] = [Shell::Fish, Shell::Bash, Shell::Zsh, Shell::Pwsh];

/// What:
/// The folder that has a file named after each installed shell.
/// Why:
/// `before-enter init` looks for each shell on `PATH`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const shellProgramsIn = (home: string): string | undefined => format!('{home}/bin:/usr/bin:/bin');
/// ```
fn shell_programs_in(home: &Path) -> Option<String> {
    let bin: PathBuf = home.join("bin");
    fs::create_dir_all(&bin).expect("makes the bin folder");
    for shell in ALL_SHELLS {
        let Some(program) = shell_path(shell) else {
            println!("skipping {}: not installed", shell_name(shell));
            return None;
        };
        let link: PathBuf = bin.join(shell_name(shell));
        if !link.exists() {
            symlink(program, link).expect("links the shell program");
        }
    }
    return Some(format!("{}:/usr/bin:/bin", bin.display()));
}

/// What:
/// What the list printed and what it changed.
/// Why:
/// The test checks the list itself and the files it left behind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ListRun = { output: string; succeeded: boolean };
/// ```
struct ListRun {
    /// Everything the program printed in the terminal.
    output: String,
    /// Whether the program ended with code 0.
    succeeded: bool,
}

/// What:
/// Runs `before-enter init` in a pretend terminal and presses Enter.
/// Why:
/// The list needs a person at a terminal and all shells ticked at first.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const runList = (home: string, pathValue: string): ListRun => { const pty = openpty(); ... };
/// ```
fn run_list(
    home: &Path,
    path_value: &str,
) -> ListRun {
    let pair = native_pty_system()
        .openpty(PtySize {
            rows: 24,
            cols: 120,
            pixel_width: 0,
            pixel_height: 0,
        })
        .expect("opens a pretend terminal");
    let mut command = CommandBuilder::new(common::hooks::before_enter_binary());
    command.arg("init");
    command.env_clear();
    for (name, value) in [
        ("HOME", home.display().to_string()),
        ("PATH", path_value.to_owned()),
        ("XDG_CONFIG_HOME", home.join("config").display().to_string()),
        ("XDG_STATE_HOME", home.join("state").display().to_string()),
        ("XDG_DATA_HOME", home.join("data").display().to_string()),
        ("ZDOTDIR", home.display().to_string()),
        ("TERM", String::from("xterm-256color")),
        ("LANG", String::from("C.UTF-8")),
    ] {
        command.env(name, value);
    }
    let mut child = pair
        .slave
        .spawn_command(command)
        .expect("starts before-enter in the terminal");
    drop(pair.slave);
    let mut reader = pair
        .master
        .try_clone_reader()
        .expect("clones the terminal reader");
    let mut writer = pair
        .master
        .take_writer()
        .expect("takes the terminal writer");
    let (sender, receiver) = mpsc::channel();
    thread::spawn(move || {
        let mut buffer: [u8; 4096] = [0; 4096];
        loop {
            match reader.read(&mut buffer) {
                Ok(0) => break,
                Ok(count) => {
                    if sender.send(buffer[..count].to_vec()).is_err() {
                        break;
                    }
                }
                Err(error) if error.kind() == std::io::ErrorKind::Interrupted => continue,
                Err(_) => break,
            }
        }
    });
    let deadline: Instant = Instant::now() + Duration::from_secs(15);
    let mut output: Vec<u8> = Vec::new();
    let mut sent_enter: bool = false;
    let succeeded: bool = loop {
        let remaining: Duration = deadline.saturating_duration_since(Instant::now());
        if remaining.is_zero() {
            let _ = child.kill();
            let _ = child.wait();
            break false;
        }
        let wait: Duration = remaining.min(Duration::from_millis(100));
        if let Ok(chunk) = receiver.recv_timeout(wait) {
            output.extend_from_slice(&chunk);
        }
        if !sent_enter && String::from_utf8_lossy(&output).contains("Up and Down move") {
            writer.write_all(b"\r").expect("presses Enter");
            writer.flush().expect("flushes Enter");
            sent_enter = true;
        }
        if let Ok(Some(status)) = child.try_wait() {
            break status.success();
        }
    };
    while let Ok(chunk) = receiver.try_recv() {
        output.extend_from_slice(&chunk);
    }
    return ListRun {
        output: String::from_utf8_lossy(&output).into_owned(),
        succeeded,
    };
}

/// What:
/// `before-enter init` shows all installed shells and puts the line into every ticked one.
/// Why:
/// A person ticks shells instead of finding and editing four start files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(run.succeeded).toBe(true); for (const shell of shells) expect(fs.readFileSync(start(shell))).toContain(shell);
/// ```
#[test]
fn init_shows_the_list_and_writes_the_ticked_shells() {
    let home: tempfile::TempDir = common::scratch();
    let Some(path_value) = shell_programs_in(home.path()) else {
        return;
    };
    let run: ListRun = run_list(home.path(), &path_value);
    assert!(run.succeeded, "{}", run.output);
    for shell in ALL_SHELLS {
        assert!(
            run.output.contains(shell_name(shell)),
            "{shell:?} is not in the list: {}",
            run.output
        );
    }
    let bash: String = fs::read_to_string(home.path().join(".bashrc")).expect("reads .bashrc");
    assert!(bash.contains("before-enter init bash"), "{bash}");
}

/// What:
/// `before-enter init SHELL` prints exactly the hook of that shell for all four shells.
/// Why:
/// The line in a start file evaluates this and nothing else.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(stdout).toBe(hookText(shell));
/// ```
#[test]
fn init_prints_the_hook_of_each_shell() {
    for shell in ALL_SHELLS {
        let home: tempfile::TempDir = common::scratch();
        let output: Output =
            common::run_cli_in_home(&["init", shell_name(shell)], "", home.path(), &[]);
        assert_eq!(output.status.code(), Some(0));
        assert_eq!(common::stdout_text(&output), hook_text(shell));
        assert_eq!(common::stderr_text(&output), "");
    }
}

/// What:
/// A person's commands offer the list once,
/// while the hook's own `check` neither reads a start file nor offers anything.
/// Why:
/// A question at every Enter would break the shell,
/// and a repeated sentence would annoy a person.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(check.stderr).toBe(''); expect(info.stderr).toContain('--every-shell'); expect(second.stderr).toBe('');
/// ```
#[test]
fn only_a_person_command_offers_the_list_once() {
    let checked_home: tempfile::TempDir = common::scratch();
    let checked: Output = common::run_cli_in_home(
        &["check", "--shell=bash"],
        "echo hi",
        checked_home.path(),
        &[],
    );
    assert_eq!(checked.status.code(), Some(0));
    assert_eq!(common::stderr_text(&checked), "");
    assert!(
        !checked_home
            .path()
            .join("state")
            .join("before-enter")
            .join("told-about-every-shell")
            .exists()
    );
    for arguments in [&["info"][..], &["explain", "--shell=bash"][..]] {
        let home: tempfile::TempDir = common::scratch();
        let first: Output = common::run_cli_in_home(arguments, "echo hi", home.path(), &[]);
        assert_eq!(first.status.code(), Some(0));
        assert!(
            common::stderr_text(&first).contains(
                "no shell has its hook yet; add it to every shell with: before-enter init --every-shell"
            ),
            "{}",
            common::stderr_text(&first)
        );
        let second: Output = common::run_cli_in_home(arguments, "echo hi", home.path(), &[]);
        assert_eq!(
            common::stderr_text(&second),
            "",
            "arguments {arguments:?} were told twice"
        );
    }
}

#![allow(dead_code)]
//! What:
//! Shared test fixtures:
//! scratch directories under the build folder,
//! rule-folder writers and binary runs.
//! Why:
//! No test may write under `/tmp`;
//! every rule fixture and CLI run gets a disposable home.

/// The real-shell pseudo-terminal test driver.
pub mod hooks;

/// The screen-reading fixture built on an emulated terminal.
pub mod screen;

/// Import the file functions.
/// What:
/// `fs` is the part of the standard library that reads,
/// writes and lists files.
/// Its functions wait until the work is done and hand back a failure as a value instead of throwing it.
/// Why:
/// Makes the folders of each test and writes its rule files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdirSync, readFileSync, writeFileSync } from 'node:fs';
/// ```
use std::fs;

/// Import the methods for writing.
/// What:
/// `Write` is a trait,
/// which is close to a TS interface:
/// files,
/// terminals and standard output all offer its methods.
/// Rust lets you call the methods of a trait only where the trait is imported.
/// Why:
/// The typed line is written to the input of the program,
/// which needs this trait.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import:
/// process.stdout.write(text);
/// ```
use std::io::Write;

/// Import the path that is only lent.
/// What:
/// `Path` is a file path that belongs to someone else.
/// A function that takes one can look at it but cannot keep it;
/// its sibling `PathBuf` owns its text.
/// Why:
/// A folder that a test made is only looked at here,
/// so it is lent.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a path is a plain string in TS.
/// function loadDirectory(directory: string): ParsedFiles;
/// ```
use std::path::Path;

/// Import the path that can be kept.
/// What:
/// `PathBuf` is a file path that owns its text and can grow.
/// Rust has a type of its own for paths because a file name on Linux may hold bytes that are no valid text;
/// its sibling `Path` is the same thing,
/// only lent.
/// Why:
/// New paths are put together here and given to the test to keep.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// // A path is a plain string in TS.
/// ```
use std::path::PathBuf;

/// Import the way to start another program.
/// What:
/// `Command` describes a program,
/// its arguments and its variables,
/// and then starts it.
/// It never goes through a shell,
/// so no argument has to be quoted.
/// Why:
/// Starts the program under test the way a hook would.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawn } from 'node:child_process';
/// ```
use std::process::Command;

/// Import the result of a finished program.
/// What:
/// `Output` is the exit code together with everything the program wrote to its two outputs.
/// They are bytes and not text,
/// because a program may print anything.
/// Why:
/// The test gets everything the program printed,
/// and its exit code.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type SpawnSyncReturns } from 'node:child_process';
/// ```
use std::process::Output;

/// Import the choice of where a started program reads and writes.
/// What:
/// `Stdio` says for each of the standard streams whether a started program shares ours,
/// talks to us through a pipe,
/// or gets none.
/// Why:
/// The test has to write the input of the program and read both its outputs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawn } from 'node:child_process';
/// spawn(name, words, { stdio: 'ignore' }); // or 'pipe'
/// ```
use std::process::Stdio;

/// What:
/// A function that applies all rules to a line.
/// Why:
/// Many tests only need the result for a line,
/// without starting the program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { evaluate } from '@monochromatic-dev/before-enter/applying_rules_to_a_line/applying_every_rule.ts';
/// ```
use before_enter::applying_rules_to_a_line::applying_every_rule::evaluate;

/// What:
/// What came out of applying all rules to a line.
/// Why:
/// This is what those tests get.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { EvalResult } from '@monochromatic-dev/before-enter/applying_rules_to_a_line/what_a_rule_looks_at_and_changes.ts';
/// ```
use before_enter::applying_rules_to_a_line::what_a_rule_looks_at_and_changes::EvalResult;

/// What:
/// A function that makes everything the files say ready to run.
/// Why:
/// Those tests still go through every step that the program goes through.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { compile } from '@monochromatic-dev/before-enter/preparing_rules/preparing_every_rule.ts';
/// ```
use before_enter::preparing_rules::preparing_every_rule::compile;

/// What:
/// All rules,
/// ready to run,
/// with the files they came from.
/// Why:
/// Some tests look at the rules before any line is checked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CompiledProgram } from '@monochromatic-dev/before-enter/preparing_rules/rules_ready_to_run.ts';
/// ```
use before_enter::preparing_rules::rules_ready_to_run::CompiledProgram;

/// What:
/// A function that reads every rule file in a folder.
/// Why:
/// Rules are read from real files,
/// so reading them is tested along the way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { loadDirectory } from '@monochromatic-dev/before-enter/reading_rule_files/reading_the_rule_folder.ts';
/// ```
use before_enter::reading_rule_files::reading_the_rule_folder::load_directory;

/// What:
/// Which shell a line belongs to:
/// bash,
/// zsh or fish.
/// Why:
/// The test says which shell the line belongs to.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Shell } from '@monochromatic-dev/before-enter/reading_shell_text/shell_names.ts';
/// ```
use before_enter::reading_shell_text::shell_names::Shell;

/// The scratch root beside the build output,
/// never the system temporary directory.
pub fn scratch_root() -> PathBuf {
    let root: PathBuf = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("target")
        .join("test-scratch");
    fs::create_dir_all(&root).expect("make scratch root");
    return root;
}

/// One empty disposable directory removed on drop.
pub fn scratch() -> tempfile::TempDir {
    return tempfile::tempdir_in(scratch_root()).expect("make scratch directory");
}

/// Writes rule files into the config folder under one disposable home and returns the home.
pub fn home_with_rules(files: &[(&str, &str)]) -> (tempfile::TempDir, PathBuf) {
    let home: tempfile::TempDir = scratch();
    let rules: PathBuf = home
        .path()
        .join("config")
        .join("monochromatic-dev")
        .join("before-enter");
    fs::create_dir_all(&rules).expect("make rule folder");
    for (name, content) in files {
        fs::write(rules.join(name), content).expect("write rule file");
    }
    return (home, rules);
}

/// Loads and compiles one rule folder.
pub fn compile_rules(rules: &Path) -> CompiledProgram {
    let parsed = load_directory(rules).expect("load rule folder");
    return compile(parsed);
}

/// Compiles rules from inline file contents and evaluates one line.
pub fn evaluate_inline(
    files: &[(&str, &str)],
    line: &str,
    shell: Shell,
    floor: Option<usize>,
) -> EvalResult {
    let (home, rules) = home_with_rules(files);
    let program: CompiledProgram = compile_rules(&rules);
    let result: EvalResult = evaluate(&program, line, shell, floor);
    drop(home);
    return result;
}

/// Runs the compiled binary with a disposable home and the given rule files.
pub fn run_cli(
    args: &[&str],
    stdin_text: &str,
    files: &[(&str, &str)],
    extra_env: &[(&str, &str)],
) -> Output {
    let (home, _rules) = home_with_rules(files);
    return run_cli_in_home(args, stdin_text, home.path(), extra_env);
}

/// Runs the compiled binary against an existing home directory.
pub fn run_cli_in_home(
    args: &[&str],
    stdin_text: &str,
    home: &Path,
    extra_env: &[(&str, &str)],
) -> Output {
    let mut command = Command::new(env!("CARGO_BIN_EXE_before-enter"));
    command
        .args(args)
        .env("HOME", home)
        .env("XDG_CONFIG_HOME", home.join("config"))
        .env("XDG_STATE_HOME", home.join("state"))
        .env("XDG_DATA_HOME", home.join("data"))
        // A rule with `notify` posts to this bus. Nothing listens there unless a test names another one,
        // so no test reaches the desktop of whoever runs it.
        .env(
            "DBUS_SESSION_BUS_ADDRESS",
            format!("unix:path={}", home.join("no-session-bus").display()),
        )
        .env_remove("BEFORE_ENTER")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    for (name, value) in extra_env {
        command.env(name, value);
    }
    let mut child = command.spawn().expect("start before-enter");
    if let Some(mut stdin) = child.stdin.take() {
        let _ = stdin.write_all(stdin_text.as_bytes());
    }
    return child.wait_with_output().expect("wait for before-enter");
}

/// Standard output as UTF-8 text.
pub fn stdout_text(output: &Output) -> String {
    return String::from_utf8_lossy(&output.stdout).to_string();
}

/// Standard error as UTF-8 text.
pub fn stderr_text(output: &Output) -> String {
    return String::from_utf8_lossy(&output.stderr).to_string();
}

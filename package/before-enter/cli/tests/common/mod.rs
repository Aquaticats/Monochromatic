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

/// What:
/// The part of the standard library that reads and writes files.
/// Why:
/// Makes the folders of each test and writes its rule files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { fs } from 'std';
/// ```
use std::fs;

/// What:
/// A trait,
/// which is a set of methods a type can offer;
/// this one writes bytes to an output.
/// Why:
/// The typed line is written to the input of the program,
/// which needs this trait.
use std::io::Write;

/// What:
/// A file path lent by someone else;
/// its sibling `PathBuf` is owned.
/// Why:
/// A folder that a test made is only looked at here,
/// so it is lent.
use std::path::Path;

/// What:
/// A file path that this code owns;
/// its sibling `Path` is only lent.
/// Why:
/// New paths are put together here and given to the test to keep.
use std::path::PathBuf;

/// What:
/// A description of another program to start.
/// Why:
/// Starts the program under test the way a hook would.
use std::process::Command;

/// What:
/// What a finished program printed,
/// and its exit code.
/// Why:
/// The test gets everything the program printed,
/// and its exit code.
use std::process::Output;

/// What:
/// Where a started program gets its input from and where its output goes.
/// Why:
/// The test has to write the input of the program and read both its outputs.
use std::process::Stdio;

/// What:
/// A function that applies all rules to a line.
/// Why:
/// Many tests only need the result for a line,
/// without starting the program.
use before_enter::applying_rules_to_a_line::applying_every_rule::evaluate;

/// What:
/// What came out of applying all rules to a line.
/// Why:
/// This is what those tests get.
use before_enter::applying_rules_to_a_line::what_a_rule_looks_at_and_changes::EvalResult;

/// What:
/// A function that makes everything the files say ready to run.
/// Why:
/// Those tests still go through every step that the program goes through.
use before_enter::preparing_rules::preparing_every_rule::compile;

/// What:
/// All rules,
/// ready to run,
/// with the files they came from.
/// Why:
/// Some tests look at the rules before any line is checked.
use before_enter::preparing_rules::rules_ready_to_run::CompiledProgram;

/// What:
/// A function that reads every rule file in a folder.
/// Why:
/// Rules are read from real files,
/// so reading them is tested along the way.
use before_enter::reading_rule_files::reading_the_rule_folder::load_directory;

/// What:
/// Which shell a line belongs to:
/// bash,
/// zsh or fish.
/// Why:
/// The test says which shell the line belongs to.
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

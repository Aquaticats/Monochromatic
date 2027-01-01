#![cfg(unix)]

//! What:
//! Checks how a tool-version entry is switched on,
//! how its command is started and ended,
//! and what version text its output gives.
//! Why:
//! The owner chose that built-in versions are declared entries with switches,
//! a command and an output pattern,
//! and that a prompt never installs a toolchain or shows a failed child's output.

use monochromatic_empty_home as _;

mod tool_version_entry_fixtures;

/// Import the hang limit every test of this repository waits under.
/// What:
/// `monochromatic_waiting_in_tests` is this repository's own library for tests that wait.
/// `A_HANG` is how long a test waits for something that has to come before it says that it never came.
/// Why:
/// The waits here are for real shells and processes,
/// and on a busy computer PowerShell alone took longer than the ten seconds these tests once gave it.
/// A test that passes never waits longer than it has to.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { A_HANG } from '../../../waiting-in-tests/core-rust/src/lib.ts';
/// ```
use monochromatic_waiting_in_tests::A_HANG;

/// Import the file functions.
/// What:
/// `fs` is the part of the standard library that makes and removes folders.
/// Why:
/// Each test builds its own disposable folder and stand-in commands.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdirSync, symlinkSync } from 'node:fs';
/// ```
use std::fs;

/// Import the symbolic link function.
/// What:
/// `symlink` creates one path that points at another.
/// Why:
/// One switch test checks that a link to a folder counts as a folder,
/// as Starship follows links by default.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { symlinkSync } from 'node:fs';
/// ```
use std::os::unix::fs::symlink;

/// Import the borrowed and owned path types.
/// What:
/// `Path` is a borrowed file path;
/// its sibling `PathBuf` owns its text and can grow.
/// Why:
/// Tests pass fixture folders by path and keep paths they made.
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

/// Import the clock and span types.
/// What:
/// `Duration` is a span of time and `Instant` is a moment on the monotonic clock.
/// Why:
/// The ended-mid-run test waits for its stand-in to start under a bounded deadline.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const startedAt = performance.now();
/// await new Promise((resolve) => setTimeout(resolve, 10));
/// ```
use std::time::{
    Duration,
    Instant,
};

/// Import the pattern library.
/// What:
/// `regex` is the usual pattern library for Rust,
/// kept by the Rust project itself.
/// `Regex` is one compiled pattern.
/// Why:
/// Output-pattern tests build the same `OutputPattern` the configuration prepares.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const pattern = new RegExp('^v?(\\\\S+)', 'u');
/// ```
use regex::Regex;

/// What:
/// Import the switch decision under test.
/// `entry_is_switched_on` checks folder names,
/// extensions,
/// folders and environment variables with exclusions.
/// Why:
/// Every switch test calls it over a disposable folder and environment snapshot.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { entryIsSwitchedOn } from '@monochromatic-dev/async-prompt/running_a_tool_version_entry/deciding_whether_an_entry_is_switched_on.ts';
/// ```
use async_prompt::running_a_tool_version_entry::deciding_whether_an_entry_is_switched_on::entry_is_switched_on;

/// What:
/// Import the precaution constant and its variable name.
/// Why:
/// The precaution test checks the exact environment a child receives.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PRECAUTIONS, RUSTUP_AUTO_INSTALL_VARIABLE } from '@monochromatic-dev/async-prompt/running_a_tool_version_entry/the_precautions_a_tool_command_runs_with.ts';
/// ```
use async_prompt::running_a_tool_version_entry::the_precautions_a_tool_command_runs_with::{
    PRECAUTIONS,
    RUSTUP_AUTO_INSTALL_VARIABLE,
};

/// What:
/// Import the output-to-version function under test.
/// Why:
/// The output cases check stdout/stderr choice,
/// invalid UTF-8 and the output pattern directly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { versionTextFromOutput } from '@monochromatic-dev/async-prompt/running_a_tool_version_entry/a_commands_output_as_version_text.ts';
/// ```
use async_prompt::running_a_tool_version_entry::a_commands_output_as_version_text::version_text_from_output;

/// What:
/// Import the command starter under test.
/// Why:
/// The runner cases start stand-in commands and check what they return or that ending them gives no result.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { startEntryCommand } from '@monochromatic-dev/async-prompt/running_a_tool_version_entry/starting_a_command_its_caller_can_end.ts';
/// ```
use async_prompt::running_a_tool_version_entry::starting_a_command_its_caller_can_end::start_entry_command;

/// What:
/// Import the compiled output pattern type.
/// Why:
/// Tests construct patterns for the output function and the command runner.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type OutputPattern } from '@monochromatic-dev/async-prompt/reading_the_configuration/configuration_ready_to_use.ts';
/// ```
use async_prompt::reading_the_configuration::configuration_ready_to_use::OutputPattern;

/// What:
/// Import the machine view type.
/// Why:
/// Helper functions take an environment snapshot with this type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type MachineThePromptRunsOn } from '@monochromatic-dev/async-prompt/reading_what_is_known_at_once/the_machine_the_prompt_runs_on.ts';
/// ```
use async_prompt::reading_what_is_known_at_once::the_machine_the_prompt_runs_on::MachineThePromptRunsOn;

use crate::tool_version_entry_fixtures::{
    command_line,
    load_configuration,
    machine_with_stand_ins,
    machine_with_variables,
    scratch_folder,
    switches_with,
    write_file,
    write_stand_in,
};

/// What:
/// How long the ended-mid-run test waits for its stand-in to report that it started.
/// Why:
/// Every wait has a deadline,
/// and a started shell script writes its marker well within this span.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CHILD_START_DEADLINE_MS = 5_000;
/// ```
const CHILD_START_DEADLINE: Duration = A_HANG;

/// What:
/// The pause between looks for the stand-in's start marker.
/// Why:
/// The test sleeps between looks so it spends no processor time spinning.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const START_MARKER_POLL_MS = 10;
/// ```
const START_MARKER_POLL_INTERVAL: Duration = Duration::from_millis(10);

/// What:
/// How long the hanging stand-in sleeps if the test fails to end it.
/// Why:
/// It is longer than the test's start deadline,
/// so a child left running would outlast the test's own wait.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const HANGING_CHILD_SECONDS = 30;
/// ```
const HANGING_CHILD_SECONDS: u32 = 30;

/// What:
/// The non-zero exit status the failing stand-in uses.
/// Why:
/// Any non-zero status must make the runner give no result;
/// the test names its chosen status once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FAILING_STATUS = 3;
/// ```
const FAILING_STATUS: u8 = 3;

/// What:
/// Builds one compiled output pattern from the text a test writes.
/// Why:
/// Every output case needs the same shape the configuration prepares.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pattern(text: string): OutputPattern {
///   return { text, pattern: new RegExp(text, 'u') };
/// }
/// ```
fn pattern(text: &str) -> OutputPattern {
    // What:
    // `Regex::new(text)` compiles the pattern or returns an error;
    // `.expect(...)` takes the compiled pattern or fails the test with the message.
    // Why:
    // The patterns written in this file are valid regular expressions.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const compiled = new RegExp(text, 'u');
    // ```
    let compiled: Regex = Regex::new(text).expect("test pattern compiles");
    // What:
    // The struct literal stores the pattern's own text beside its compiled form.
    // Why:
    // `OutputPattern` keeps both fields.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { text, pattern: compiled };
    // ```
    return OutputPattern {
        text: text.to_string(),
        pattern: compiled,
    };
}

/// What:
/// Makes a folder under the test's scratch folder and returns its path.
/// Why:
/// Each switch case builds a small separate folder so names do not leak between cases.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function makeFolder(root: string, relative: string): string {
///   const folder = join(root, relative);
///   mkdirSync(folder, { recursive: true });
///   return folder;
/// }
/// ```
fn make_folder(
    root: &Path,
    relative: &str,
) -> PathBuf {
    // What:
    // `root.join(relative)` builds the child folder path and `mkdir_all` makes it.
    // Why:
    // The folder must exist before its children are written or scanned.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const folder = join(root, relative);
    // mkdirSync(folder, { recursive: true });
    // ```
    let folder: PathBuf = root.join(relative);
    fs::create_dir_all(&folder).expect("make fixture folder");
    return folder;
}

/// A file switch turns the entry on only when the named file is present.
#[test]
fn file_name_switch_matches_a_present_file() {
    let scratch = scratch_folder("file-name-switch");
    let with_marker: PathBuf = make_folder(scratch.path(), "with-marker");
    write_file(&with_marker.join("bun.lock"), "");
    let empty: PathBuf = make_folder(scratch.path(), "empty");
    let switches = switches_with(&["bun.lock"], &[], &[], &[]);
    let machine: MachineThePromptRunsOn = machine_with_variables(&[]);
    assert!(entry_is_switched_on(&with_marker, &machine, &switches));
    assert!(!entry_is_switched_on(&empty, &machine, &switches));
    // A folder that does not exist has no matching names either.
    let missing: PathBuf = scratch.path().join("missing");
    assert!(!entry_is_switched_on(&missing, &machine, &switches));
}

/// An extension switch matches the last suffix and the whole suffix after the first dot.
#[test]
fn extension_switch_matches_both_suffix_forms_and_skips_hidden_files() {
    let scratch = scratch_folder("extension-switch");
    let gradle_folder: PathBuf = make_folder(scratch.path(), "gradle-project");
    write_file(&gradle_folder.join("build.gradle.kts"), "");
    let machine: MachineThePromptRunsOn = machine_with_variables(&[]);
    let whole_suffix = switches_with(&[], &["gradle.kts"], &[], &[]);
    let last_suffix = switches_with(&[], &["kts"], &[], &[]);
    let middle = switches_with(&[], &["gradle"], &[], &[]);
    assert!(entry_is_switched_on(
        &gradle_folder,
        &machine,
        &whole_suffix
    ));
    assert!(entry_is_switched_on(&gradle_folder, &machine, &last_suffix));
    assert!(!entry_is_switched_on(&gradle_folder, &machine, &middle));

    let hidden_folder: PathBuf = make_folder(scratch.path(), "hidden-extension");
    write_file(&hidden_folder.join(".secret.rs"), "");
    let rust_extension = switches_with(&[], &["rs"], &[], &[]);
    assert!(!entry_is_switched_on(
        &hidden_folder,
        &machine,
        &rust_extension
    ));

    let hidden_name_folder: PathBuf = make_folder(scratch.path(), "hidden-name");
    write_file(&hidden_name_folder.join(".node-version"), "");
    let hidden_name = switches_with(&[".node-version"], &[], &[], &[]);
    assert!(entry_is_switched_on(
        &hidden_name_folder,
        &machine,
        &hidden_name
    ));
}

/// A folder switch matches only a direct child folder and follows a link to one.
#[test]
fn folder_switch_matches_only_direct_child_folders() {
    let scratch = scratch_folder("folder-switch");
    let machine: MachineThePromptRunsOn = machine_with_variables(&[]);
    let switches = switches_with(&[], &[], &["node_modules"], &[]);

    let with_folder: PathBuf = make_folder(scratch.path(), "with-folder");
    make_folder(&with_folder, "node_modules");
    assert!(entry_is_switched_on(&with_folder, &machine, &switches));

    let with_file: PathBuf = make_folder(scratch.path(), "with-file");
    write_file(&with_file.join("node_modules"), "");
    assert!(!entry_is_switched_on(&with_file, &machine, &switches));

    let hidden_folder: PathBuf = make_folder(scratch.path(), "hidden-folder");
    make_folder(&hidden_folder, ".terraform");
    let terraform_switches = switches_with(&[], &[], &[".terraform"], &[]);
    assert!(entry_is_switched_on(
        &hidden_folder,
        &machine,
        &terraform_switches
    ));

    let real_folder: PathBuf = make_folder(scratch.path(), "real-modules");
    let linked_folder: PathBuf = make_folder(scratch.path(), "linked-folder");
    let link_path: PathBuf = linked_folder.join("link_modules");
    // What:
    // `symlink` creates the link from `link_path` to the existing folder `real_folder`.
    // Why:
    // Starship's default scan follows symbolic links.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // symlinkSync(realFolder, linkPath);
    // ```
    symlink(&real_folder, &link_path).expect("make folder link");
    let link_switches = switches_with(&[], &[], &["link_modules"], &[]);
    assert!(entry_is_switched_on(
        &linked_folder,
        &machine,
        &link_switches
    ));
}

/// An environment switch needs the variable set,
/// and an empty value still counts as set.
#[test]
fn environment_switch_counts_a_set_empty_variable() {
    let scratch = scratch_folder("environment-switch");
    let switches = switches_with(&[], &[], &[], &["VIRTUAL_ENV"]);
    let absent: MachineThePromptRunsOn = machine_with_variables(&[]);
    assert!(!entry_is_switched_on(scratch.path(), &absent, &switches));
    let empty_value: MachineThePromptRunsOn = machine_with_variables(&[("VIRTUAL_ENV", "")]);
    assert!(entry_is_switched_on(
        scratch.path(),
        &empty_value,
        &switches
    ));
    let other_variable: MachineThePromptRunsOn = machine_with_variables(&[("OTHER", "1")]);
    assert!(!entry_is_switched_on(
        scratch.path(),
        &other_variable,
        &switches
    ));
}

/// Exclusions in every list turn the entry off and negative-only lists follow Starship's rule.
#[test]
fn exclusions_turn_the_entry_off_from_any_switch_list() {
    let scratch = scratch_folder("switch-exclusions");
    let machine: MachineThePromptRunsOn = machine_with_variables(&[]);

    let file_folder: PathBuf = make_folder(scratch.path(), "files");
    write_file(&file_folder.join("package.json"), "");
    let file_switches = switches_with(&["package.json", "!bunfig.toml"], &[], &[], &[]);
    assert!(entry_is_switched_on(&file_folder, &machine, &file_switches));
    write_file(&file_folder.join("bunfig.toml"), "");
    assert!(!entry_is_switched_on(
        &file_folder,
        &machine,
        &file_switches
    ));

    let extension_folder: PathBuf = make_folder(scratch.path(), "extensions");
    write_file(&extension_folder.join("main.rs"), "");
    let extension_switches = switches_with(&[], &["rs", "!ts"], &[], &[]);
    assert!(entry_is_switched_on(
        &extension_folder,
        &machine,
        &extension_switches
    ));
    write_file(&extension_folder.join("other.ts"), "");
    assert!(!entry_is_switched_on(
        &extension_folder,
        &machine,
        &extension_switches
    ));

    let folder_folder: PathBuf = make_folder(scratch.path(), "folders");
    make_folder(&folder_folder, "node_modules");
    let folder_switches = switches_with(&[], &[], &["node_modules", "!vendor"], &[]);
    assert!(entry_is_switched_on(
        &folder_folder,
        &machine,
        &folder_switches
    ));
    make_folder(&folder_folder, "vendor");
    assert!(!entry_is_switched_on(
        &folder_folder,
        &machine,
        &folder_switches
    ));

    let env_switches = switches_with(&[], &[], &[], &["VIRTUAL_ENV", "!CI"]);
    let virtual_env: MachineThePromptRunsOn = machine_with_variables(&[("VIRTUAL_ENV", "/venv")]);
    assert!(entry_is_switched_on(
        scratch.path(),
        &virtual_env,
        &env_switches
    ));
    let with_ci: MachineThePromptRunsOn =
        machine_with_variables(&[("VIRTUAL_ENV", "/venv"), ("CI", "1")]);
    assert!(!entry_is_switched_on(
        scratch.path(),
        &with_ci,
        &env_switches
    ));

    let cross_folder: PathBuf = make_folder(scratch.path(), "cross");
    write_file(&cross_folder.join("marker"), "");
    let cross_switches = switches_with(&["marker"], &[], &[], &["!CI"]);
    assert!(entry_is_switched_on(
        &cross_folder,
        &machine,
        &cross_switches
    ));
    assert!(!entry_is_switched_on(
        &cross_folder,
        &with_ci,
        &cross_switches
    ));

    let negative_file_switches = switches_with(&["!blocked"], &[], &[], &[]);
    let negative_folder: PathBuf = make_folder(scratch.path(), "negative-file");
    assert!(!entry_is_switched_on(
        &negative_folder,
        &machine,
        &negative_file_switches
    ));

    let negative_env_switches = switches_with(&[], &[], &[], &["!CI"]);
    assert!(entry_is_switched_on(
        scratch.path(),
        &machine,
        &negative_env_switches
    ));
    assert!(!entry_is_switched_on(
        scratch.path(),
        &with_ci,
        &negative_env_switches
    ));

    let file_or_env = switches_with(&["marker"], &[], &[], &["VIRTUAL_ENV"]);
    let empty_env_folder: PathBuf = make_folder(scratch.path(), "file-only");
    write_file(&empty_env_folder.join("marker"), "");
    assert!(entry_is_switched_on(
        &empty_env_folder,
        &machine,
        &file_or_env
    ));
    let env_only_folder: PathBuf = make_folder(scratch.path(), "env-only");
    assert!(entry_is_switched_on(
        &env_only_folder,
        &virtual_env,
        &file_or_env
    ));
}

/// The shipped default's nodejs and python switch lists behave as Starship's own modules do.
#[test]
fn shipped_default_switch_lists_are_used_by_the_decision() {
    let scratch = scratch_folder("shipped-switches");
    let config_folder: PathBuf = make_folder(scratch.path(), "config");
    let loaded = load_configuration(&config_folder);
    let nodejs = loaded
        .configuration
        .segments
        .get("nodejs")
        .expect("shipped nodejs segment");
    let python = loaded
        .configuration
        .segments
        .get("python")
        .expect("shipped python segment");
    let machine: MachineThePromptRunsOn = machine_with_variables(&[]);

    let package_folder: PathBuf = make_folder(scratch.path(), "package");
    write_file(&package_folder.join("package.json"), "{}");
    assert!(entry_is_switched_on(
        &package_folder,
        &machine,
        &nodejs.switches
    ));
    write_file(&package_folder.join("bunfig.toml"), "");
    assert!(!entry_is_switched_on(
        &package_folder,
        &machine,
        &nodejs.switches
    ));

    let script_folder: PathBuf = make_folder(scratch.path(), "script");
    write_file(&script_folder.join("main.ts"), "");
    assert!(entry_is_switched_on(
        &script_folder,
        &machine,
        &nodejs.switches
    ));

    let empty_folder: PathBuf = make_folder(scratch.path(), "empty");
    assert!(!entry_is_switched_on(
        &empty_folder,
        &machine,
        &python.switches
    ));
    let virtual_env: MachineThePromptRunsOn = machine_with_variables(&[("VIRTUAL_ENV", "/venv")]);
    assert!(entry_is_switched_on(
        &empty_folder,
        &virtual_env,
        &python.switches
    ));
}

/// An output pattern keeps its first group,
/// or its whole match when it has no group.
#[test]
fn output_pattern_with_and_without_a_group_gives_the_version() {
    let with_group = pattern("^v?(\\S+)");
    assert_eq!(
        version_text_from_output(b"v1.2.3\n", b"", Some(&with_group)).as_deref(),
        Some("1.2.3")
    );
    let without_group = pattern("\\d+\\.\\d+");
    assert_eq!(
        version_text_from_output(b"tool 4.5.6\n", b"", Some(&without_group)).as_deref(),
        Some("4.5")
    );
    let no_match = pattern("^tool\\s+(\\S+)");
    assert_eq!(
        version_text_from_output(b"other 1.0\n", b"", Some(&no_match)),
        None
    );
    let empty_group = pattern("^tool(x?)");
    assert_eq!(
        version_text_from_output(b"tool\n", b"", Some(&empty_group)),
        None
    );
}

/// Stdout wins when it has text,
/// stderr answers when stdout is empty,
/// and bad or empty text gives no result.
#[test]
fn output_choice_uses_stdout_then_stderr_and_rejects_empty_or_invalid_text() {
    assert_eq!(
        version_text_from_output(b"  9.9.9 \n", b"", None).as_deref(),
        Some("9.9.9")
    );
    assert_eq!(
        version_text_from_output(b"1.0\n", b"2.0\n", None).as_deref(),
        Some("1.0")
    );
    assert_eq!(
        version_text_from_output(b"", b"2.0\n", None).as_deref(),
        Some("2.0")
    );
    assert_eq!(version_text_from_output(b"", b"", None), None);
    assert_eq!(version_text_from_output(b"   \n", b"", None), None);
    assert_eq!(version_text_from_output(b"\xff", b"", None), None);
    assert_eq!(version_text_from_output(b"", b"\xff", None), None);
}

/// Hidden and control characters in a tool's output become visible names.
#[test]
fn version_text_is_made_visible_for_the_terminal() {
    let with_group = pattern("^tool\\s+(\\S+)");
    let hostile: &[u8] = b"tool 1.2.3\x1b[2J$(id)\n";
    assert_eq!(
        version_text_from_output(hostile, b"", Some(&with_group)).as_deref(),
        Some("1.2.3^[[2J$(id)")
    );
    let lines: &[u8] = b"line one\nline two\x1b[2J\n";
    assert_eq!(
        version_text_from_output(lines, b"", None).as_deref(),
        Some("line one^Jline two^[[2J")
    );
}

/// A stand-in command's output gives the version through the runner and its pattern.
#[test]
fn a_command_prints_its_version_through_the_runner() {
    let scratch = scratch_folder("runner-success");
    let stand_ins: PathBuf = make_folder(scratch.path(), "bin");
    write_stand_in(&stand_ins, "version-tool", "printf 'v1.2.3\\n'");
    let machine: MachineThePromptRunsOn = machine_with_stand_ins(&stand_ins, &[]);
    let command: Vec<String> = command_line(&["version-tool"]);
    let started = start_entry_command(
        scratch.path(),
        &command,
        &machine,
        Some(pattern("^v?(\\S+)")),
    )
    .expect("stand-in starts");
    let result: Option<String> = started.result();
    assert_eq!(result.as_deref(), Some("1.2.3"));
}

/// A stand-in without an output pattern gives its trimmed output.
#[test]
fn a_command_without_a_pattern_gives_its_trimmed_output() {
    let scratch = scratch_folder("runner-no-pattern");
    let stand_ins: PathBuf = make_folder(scratch.path(), "bin");
    write_stand_in(&stand_ins, "plain-tool", "printf '  9.9.9  \\n'");
    let machine: MachineThePromptRunsOn = machine_with_stand_ins(&stand_ins, &[]);
    let command: Vec<String> = command_line(&["plain-tool"]);
    let started =
        start_entry_command(scratch.path(), &command, &machine, None).expect("stand-in starts");
    assert_eq!(started.result().as_deref(), Some("9.9.9"));
}

/// A stand-in that writes only to stderr still gives a version.
#[test]
fn a_command_writing_stderr_gives_its_version() {
    let scratch = scratch_folder("runner-stderr");
    let stand_ins: PathBuf = make_folder(scratch.path(), "bin");
    write_stand_in(&stand_ins, "stderr-tool", "printf 'Python 3.14.10\\n' >&2");
    let machine: MachineThePromptRunsOn = machine_with_stand_ins(&stand_ins, &[]);
    let command: Vec<String> = command_line(&["stderr-tool"]);
    let started = start_entry_command(
        scratch.path(),
        &command,
        &machine,
        Some(pattern("^Python\\s+(\\S+)")),
    )
    .expect("stand-in starts");
    assert_eq!(started.result().as_deref(), Some("3.14.10"));
}

/// A stand-in ending with a failing status gives no result even when it printed a version.
#[test]
fn a_failing_command_gives_no_result() {
    let scratch = scratch_folder("runner-failure");
    let stand_ins: PathBuf = make_folder(scratch.path(), "bin");
    let failing_body: String = format!("printf '1.0.0\\n'\nexit {FAILING_STATUS}");
    write_stand_in(&stand_ins, "failing-tool", failing_body.as_str());
    let machine: MachineThePromptRunsOn = machine_with_stand_ins(&stand_ins, &[]);
    let command: Vec<String> = command_line(&["failing-tool"]);
    let started =
        start_entry_command(scratch.path(), &command, &machine, None).expect("stand-in starts");
    assert_eq!(started.result(), None);
}

/// A stand-in that exits successfully and prints nothing gives no result.
#[test]
fn a_silent_command_gives_no_result() {
    let scratch = scratch_folder("runner-silent");
    let stand_ins: PathBuf = make_folder(scratch.path(), "bin");
    write_stand_in(&stand_ins, "silent-tool", ":");
    let machine: MachineThePromptRunsOn = machine_with_stand_ins(&stand_ins, &[]);
    let command: Vec<String> = command_line(&["silent-tool"]);
    let started =
        start_entry_command(scratch.path(), &command, &machine, None).expect("stand-in starts");
    assert_eq!(started.result(), None);
}

/// A stand-in printing control characters and shell text gives visible version text.
#[test]
fn a_command_printing_hostile_text_gives_visible_text() {
    let scratch = scratch_folder("runner-hostile");
    let stand_ins: PathBuf = make_folder(scratch.path(), "bin");
    write_stand_in(
        &stand_ins,
        "hostile-tool",
        "printf 'tool 1.2.3\\033[2J$(id)\\n'",
    );
    let machine: MachineThePromptRunsOn = machine_with_stand_ins(&stand_ins, &[]);
    let command: Vec<String> = command_line(&["hostile-tool"]);
    let started = start_entry_command(
        scratch.path(),
        &command,
        &machine,
        Some(pattern("^tool\\s+(\\S+)")),
    )
    .expect("stand-in starts");
    assert_eq!(started.result().as_deref(), Some("1.2.3^[[2J$(id)"));
}

/// A stand-in ended while it runs gives no result.
#[test]
fn a_command_ended_mid_run_gives_no_result() {
    let scratch = scratch_folder("runner-ended");
    let stand_ins: PathBuf = make_folder(scratch.path(), "bin");
    let hanging_body: String =
        format!("printf started > \"$1\"\nexec sleep {HANGING_CHILD_SECONDS}");
    write_stand_in(&stand_ins, "hanging-tool", hanging_body.as_str());
    let marker: PathBuf = scratch.path().join("started-marker");
    let marker_text: String = marker.to_string_lossy().into_owned();
    let machine: MachineThePromptRunsOn = machine_with_stand_ins(&stand_ins, &[]);
    let command: Vec<String> = command_line(&["hanging-tool", marker_text.as_str()]);
    let mut started =
        start_entry_command(scratch.path(), &command, &machine, Some(pattern("^1\\.0")))
            .expect("stand-in starts");
    let deadline: Instant = Instant::now() + CHILD_START_DEADLINE;
    // What:
    // The loop sleeps in small steps until the stand-in has written its marker,
    // while the deadline bounds the wait.
    // Why:
    // Ending a child before it has exec'd could race with the start of the test's stand-in.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // while (!existsSync(marker) && Date.now() < deadline) await sleep(10);
    // ```
    while !marker.exists() && Instant::now() < deadline {
        std::thread::sleep(START_MARKER_POLL_INTERVAL);
    }
    let saw_marker: bool = marker.exists();
    started.end();
    let result: Option<String> = started.result();
    assert!(saw_marker, "the stand-in never wrote its start marker");
    assert_eq!(result, None);
}

/// A command runs in the prompt's folder,
/// with its arguments and the prompt's precautions.
#[test]
fn a_command_runs_in_the_prompt_folder_with_arguments_and_precautions() {
    let scratch = scratch_folder("runner-context");
    let folder: PathBuf = make_folder(scratch.path(), "project");
    write_file(&folder.join("version.txt"), "8.8.8");
    let stand_ins: PathBuf = make_folder(scratch.path(), "bin");
    write_stand_in(
        &stand_ins,
        "context-tool",
        "IFS= read -r line < version.txt\nprintf '%s %s %s\\n' \"$1\" \"$line\" \"$RUSTUP_AUTO_INSTALL\"",
    );
    let machine: MachineThePromptRunsOn =
        machine_with_stand_ins(&stand_ins, &[("RUSTUP_AUTO_INSTALL", "1")]);
    let command: Vec<String> = command_line(&["context-tool", "--tag"]);
    let started = start_entry_command(&folder, &command, &machine, None).expect("stand-in starts");
    assert_eq!(started.result().as_deref(), Some("--tag 8.8.8 0"));
    assert!(PRECAUTIONS.iter().any(|(name, value)| {
        return *name == RUSTUP_AUTO_INSTALL_VARIABLE && *value == "0";
    }));
}

/// A program missing from `PATH` gives no command handle.
#[test]
fn a_missing_program_gives_no_started_command() {
    let scratch = scratch_folder("runner-missing");
    let stand_ins: PathBuf = make_folder(scratch.path(), "empty-bin");
    let machine: MachineThePromptRunsOn = machine_with_stand_ins(&stand_ins, &[]);
    let command: Vec<String> = command_line(&["missing-tool"]);
    let started = start_entry_command(scratch.path(), &command, &machine, None);
    assert!(started.is_none());
}

/// An empty command list starts nothing and ends without a panic.
#[test]
fn an_empty_command_list_gives_no_started_command() {
    let scratch = scratch_folder("runner-empty");
    let machine: MachineThePromptRunsOn = machine_with_variables(&[]);
    let command: Vec<String> = Vec::new();
    let started = start_entry_command(scratch.path(), &command, &machine, None);
    assert!(started.is_none());
}

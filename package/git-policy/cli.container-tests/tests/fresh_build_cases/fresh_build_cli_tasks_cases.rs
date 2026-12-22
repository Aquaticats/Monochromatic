//! What:
//!  Replays the captured command-line rejections and package task declarations.
//! Why:
//!  the command must refuse every word outside `--release` with the captured status and text,
//!  and the package tasks must keep the build step and proof order.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // expect(words).toEqual(['node', 'bin/native-build-fresh.ts']);
//! ```


/// Import the command-line parser under test.
///
/// What:
///     `parse_build_fresh_words` parses the words with clap and returns the profile or refusal;
///     its sibling `run_build_fresh_command` runs the whole command.
/// Why:
///     the captured CLI rejections check both the parser and the compiled binary.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // profileOfWords({ words })
/// ```
use git_policy_cli_container_tests::fresh_build_command::parse_build_fresh_words;

/// Import the supervisor's bounded captured run for the CLI binary.
///
/// What:
///     `output_of_within_bound` captures both output streams to anonymous files under a ceiling;
///     its sibling `Command::output` blocks on pipes with no bound.
/// Why:
///     the rejection cases compare the binary's exact status and streams.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // spawnSync(process.execPath, [cli, ...args], { encoding: 'utf8' })
/// ```
use monochromatic_starting_and_watching_programs::starting_programs_catching_signals_and_keeping_their_output::captured_child_run_to_its_end::output_of_within_bound;

/// Import file,
/// path and process types for the BUILD reader and binary spawn.
///
/// What:
///     `fs` reads the package `BUILD`,
///     `Path`/`PathBuf` name its path and
///     `Command`/`Stdio` start the binary with null input;
///     their siblings are the fresh-build fixture helpers.
/// Why:
///     the task-order test reads the real committed BUILD file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // readFile(join(import.meta.dirname, '..', 'BUILD'), 'utf8')
/// ```
use std::fs;
use std::path::{
    Path,
    PathBuf,
};
use std::process::{
    Command,
    Stdio,
};

/// Import the duration for the bounded CLI run.
///
/// What:
///     `Duration` is the supervisor's ceiling unit;
///     its sibling `u64` milliseconds would leave the unit unnamed.
/// Why:
///     a rejection binary must end well under five seconds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // deadlineMilliseconds: 5_000
/// ```
use std::time::Duration;

/// Import fixture helpers.
///
/// What:
///     `read_fixture`,
///     `strings`,
///     `scratch_dir` and `assert_fixed_message`
///     read captured cases and create one disposable root;
///     their siblings serve the build-step replay.
/// Why:
///     both captured documents use the same JSON reader.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // JSON.parse(readFileSync(...))
/// ```
use crate::fresh_build_support::{
    assert_fixed_message,
    read_fixture,
    scratch_dir,
    strings,
};
use serde_json::Value;

/// What:
///  `target_words_of` reads one target block's runnable and arguments from the package BUILD.
/// Why:
///  the package tasks must run the captured words in the captured order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function targetWordsOf({ targetName }) {
///   const lines = written.split('\n');
///   const at = lines.findIndex((line) => line.trim() === `name="${targetName}",`);
///   ...
/// }
/// ```
fn target_words_of(target_name: &str) -> Vec<String> {
    // `build_path` is the wrapper package's committed Pants BUILD file.
    let build_path: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../cli/BUILD");
    // `written` is the BUILD file's whole text.
    let written: String = fs::read_to_string(build_path.as_path()).expect("BUILD file is readable");
    // `lines` borrows each line of the BUILD file.
    let lines: Vec<&str> = written.split('\n').collect();
    // `marker` is the target name line searched for.
    let marker: String = format!("name=\"{target_name}\",");
    // `at` is the searched line's index, or none.
    let at: Option<usize> = lines
        .iter()
        .position(|line| return line.trim() == marker);
    // `start` is the target block's first line index.
    let start: usize = at.unwrap_or_else(|| panic!("BUILD holds no target named {target_name}"));
    // `close` finds the closing parenthesis line after the target starts.
    let close: Option<usize> = lines
        .iter()
        .enumerate()
        .position(|(index, line)| return index > start && *line == ")");
    // `block` slices the target block's lines.
    let block: &[&str] = match close {
        Some(index) => &lines[start..index],
        None => &lines[start..],
    };
    // `runnable_line` is the target's runnable line.
    let runnable_line: &&str = block
        .iter()
        .find(|line| return line.trim().starts_with("runnable="))
        .unwrap_or_else(|| panic!("the {target_name} target has no runnable"));
    // `runnable` is the quoted runnable label.
    let runnable: String = runnable_line
        .split('"')
        .nth(1)
        .unwrap_or("")
        .to_owned();
    // `program` maps the Pants runnable labels to the started program names.
    let program: String = if runnable == "//:cargo" {
        String::from("cargo")
    } else if runnable == "//:node" {
        String::from("node")
    } else {
        runnable
    };
    // `args_line` is the target's argument line.
    let args_line: &&str = block
        .iter()
        .find(|line| return line.trim().starts_with("args="))
        .unwrap_or_else(|| panic!("the {target_name} target has no args"));
    // `after_marker` starts at the argument list text after `args=`.
    let after_marker: &str = &args_line[args_line
        .find("args=")
        .expect("args line holds args=")
        + "args=".len()..];
    // `raw_args` trims surrounding whitespace from the argument list.
    let raw_args: &str = after_marker.trim();
    // `args_text` removes the Pants trailing comma before JSON parsing.
    let args_text: &str = raw_args.strip_suffix(',').unwrap_or(raw_args);
    // `args_value` is the parsed argument JSON array.
    let args_value: Value = serde_json::from_str(args_text).expect("target args is JSON");
    // `words` begins with the program name.
    let mut words: Vec<String> = vec![program];
    words.extend(strings(&args_value));
    return words;
}

/// Every captured CLI rejection matches both the parser and the compiled binary.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// describe('cli', async () => { ... });
/// ```
#[test]
fn cli_rejections_match_captured_cases() {
    // `fixture` is the committed CLI rejection document.
    let fixture: Value = read_fixture("cli.json");
    for item in fixture["cases"].as_array().expect("cli cases") {
        // `name` identifies the case in failure text.
        let name: &str = item["name"].as_str().expect("case name");
        // `args` are the captured command-line words.
        let args: Vec<String> = strings(&item["input"]["args"]);
        // `expected` holds the captured status and streams.
        let expected: &Value = &item["expected"];
        match parse_build_fresh_words(args.as_slice()) {
            Ok(profile) => {
                panic!("cli case {name} parsed as {profile:?}");
            }
            Err(error) => {
                assert_eq!(error.class_name(), "Error", "cli case {name}");
                let expected_stderr: &str = expected["stderr"]
                    .as_str()
                    .expect("expected stderr");
                assert_eq!(
                    format!("{}\n", error.message()),
                    expected_stderr,
                    "cli case {name}"
                );
            }
        }
        // `scratch` is one disposable folder for the binary run.
        let scratch = scratch_dir("cli");
        // `runtime` is a disposable runtime directory for the child.
        let runtime: PathBuf = scratch.path().join("runtime");
        fs::create_dir_all(runtime.as_path()).expect("cli runtime folder exists");
        // `command` starts the compiled fresh-build binary.
        let mut command: Command = Command::new(env!("CARGO_BIN_EXE_build_fresh"));
        command.args(args.as_slice());
        command.current_dir(scratch.path());
        command.env_clear();
        command.env("HOME", scratch.path());
        command.env("XDG_RUNTIME_DIR", runtime.as_path());
        command.stdin(Stdio::null());
        // `output` is the binary's captured status and streams.
        let output: std::process::Output =
            output_of_within_bound(&mut command, Duration::from_secs(5))
                .expect("fresh-build binary starts");
        assert_eq!(
            output.status.code(),
            expected["status"].as_i64().map(|value| return value as i32),
            "cli case {name} status"
        );
        // `stdout` and `stderr` decode the captured streams.
        let stdout: String = String::from_utf8_lossy(&output.stdout).into_owned();
        let stderr: String = String::from_utf8_lossy(&output.stderr).into_owned();
        assert_fixed_message(
            stdout.as_str(),
            expected["stdout"].as_str().expect("expected stdout"),
        );
        assert_fixed_message(
            stderr.as_str(),
            expected["stderr"].as_str().expect("expected stderr"),
        );
    }
}

/// Translate only the captured Node program and script.
/// The profile, argument order and each proof's position still come from TypeScript.
fn compiled_words(captured: &Value) -> Vec<String> {
    let words: Vec<String> = strings(captured);
    let [program, script, arguments @ ..] = words.as_slice() else {
        panic!("expected a captured program and its script");
    };
    assert_eq!(program, "node");
    let binary: &str = match script.as_str() {
        "bin/native-build-fresh.ts" => "build_fresh",
        "bin/service-manager-proof.ts" => "service_manager_proof",
        "bin/service-manager-install-proof.ts" => "service_manager_install_proof",
        _ => panic!("unexpected build or proof script {script}"),
    };
    let mut expected: Vec<String> = [
        "cargo", "run", "--locked", "--offline", "--quiet", "--manifest-path",
        "../cli.container-tests/Cargo.toml", "--bin", binary, "--",
    ].into_iter().map(String::from).collect();
    expected.extend_from_slice(arguments);
    return expected;
}

/// Every captured BUILD task keeps the fresh-build profile and proof step order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// describe('tasks', async () => { ... });
/// ```
#[test]
fn build_task_words_and_proof_step_order_match_captured_cases() {
    // `fixture` is the committed task declaration document.
    let fixture: Value = read_fixture("tasks.json");
    for item in fixture["buildTasks"]
        .as_array()
        .expect("build tasks")
    {
        // `task` is the task's colon-spelled name.
        let task: &str = item["task"].as_str().expect("task name");
        // `target_name` is the BUILD target's dotted spelling.
        let target_name: String = task.replace(':', ".");
        assert_eq!(
            target_words_of(target_name.as_str()),
            compiled_words(&item["words"]),
            "build task {task}"
        );
    }
    for item in fixture["proofTasks"]
        .as_array()
        .expect("proof tasks")
    {
        // `task` is the proof task's colon-spelled name.
        let task: &str = item["task"].as_str().expect("task name");
        // `dotted` is the task's target spelling.
        let dotted: String = task.replace(':', ".");
        // `expected_steps` are the captured two step word lists.
        let expected_steps: &Vec<Value> = item["steps"]
            .as_array()
            .expect("proof task steps");
        // `first_target` and `second_target` are the two Pants step targets.
        let first_target: String = format!("_{dotted}_step_0");
        let second_target: String = format!("_{dotted}_step_1");
        // `first` and `second` are the actual step word lists.
        let first: Vec<String> = target_words_of(first_target.as_str());
        let second: Vec<String> = target_words_of(second_target.as_str());
        assert_eq!(
            first,
            compiled_words(&expected_steps[0]),
            "proof task {task} step 0"
        );
        assert_eq!(
            second,
            compiled_words(&expected_steps[1]),
            "proof task {task} step 1"
        );
        for step in [&first, &second] {
            assert!(
                !step.join(" ").contains("cargo build"),
                "proof task {task} starts no bare cargo build"
            );
        }
    }
}

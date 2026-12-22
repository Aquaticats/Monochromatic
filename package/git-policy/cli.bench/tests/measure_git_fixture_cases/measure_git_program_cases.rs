//! What:
//!  Replays the CLI rejection and report document fixtures against the Rust binary and library.
//! Why:
//!  flags,
//!  fixed clocks,
//!  normalized document text and verdict status follow the existing CLI behavior.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // for (const testCase of programFixture.cases) assert.deepEqual(await run(testCase), testCase.expected);
//! ```

/// Shared fixture reading and normalization.
use crate::measure_git_support::{
    JsonValue,
    SequenceClock,
    array_items,
    case_id,
    cases_with_operation,
    expected_value,
    field,
    fixture_directory,
    link_helper,
    load_fixture,
    normalize_text,
    short_directory_path,
    string_value,
};
/// The document serializer under replay.
use git_policy_cli_bench::measure_git_document::serialize_document;
/// The validated command-line builder for option checks.
use git_policy_cli_bench::measure_git_options::{
    MeasureGitCommand,
    ProgramOptions,
    validate_command,
};
/// The program orchestration under replay.
use git_policy_cli_bench::measure_git_program::measure_program;
/// The random source trait.
use git_policy_cli_bench::measure_git_sample_edits::RandomSource;
/// Process execution for CLI cases.
use std::process::Command;
/// Shared ownership of the fixed random source.
use std::sync::Arc;
/// File-system paths for disposable fixtures.
use std::path::Path;
/// Standard path buffer type.
use std::path::PathBuf;

/// The committed program document.
const PROGRAM_FIXTURE: &str = include_str!("../../fixtures/service-measurement/program.json");
/// The captured fixed timestamp for program runs.
const FIXED_TIMESTAMP: &str = "2026-01-02T03:04:05.678Z";

/// A fixed random source returning half.
struct FixedRandom;

/// What:
///  `impl RandomSource for FixedRandom` returns a fixed value.
/// Why:
///  program runs under replay use deterministic edit text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Math.random = () => 0.5;
/// ```
impl RandomSource for FixedRandom {
    /// What:
    ///  Return the captured fractional value.
    /// Why:
    ///  edit lines receive deterministic text.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return 0.5;
    /// ```
    fn next_random(&self) -> f64 {
        return 0.5;
    }
}

/// Run the compiled CLI binary with isolated HOME and XDG_RUNTIME_DIR in a fixture.
fn run_binary(
    program: &Path,
    arguments: &[String],
    home: &Path,
) -> (i32, String, String) {
    // What: Start the CLI binary with the captured arguments and isolated home.
    // Why:
    //  CLI rejections and report artifacts are observed exactly as the user runs them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const child = spawn(process.execPath, [cliPath, ...args], { env: { ...process.env, HOME: home } });
    // ```
    let output = Command::new(program)
        .args(arguments)
        .current_dir(home)
        .env("HOME", home)
        .env("XDG_RUNTIME_DIR", home.join("runtime-unused"))
        .output()
        .expect("compiled CLI binary starts");
    return (
        output.status.code().unwrap_or(-1),
        String::from_utf8_lossy(output.stdout.as_slice()).into_owned(),
        String::from_utf8_lossy(output.stderr.as_slice()).into_owned(),
    );
}

/// Find the first stderr line beginning with `Error:`.
fn error_line(stderr: &str) -> String {
    // What: Scan stderr lines for the reference error message prefix.
    // Why:
    //  Node prints the error message as `Error: ...` without stack frames in the captured value.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // stderr.trim().split('\n').find((line) => line.startsWith('Error:'));
    // ```
    for line in stderr.split('\n') {
        if line.starts_with("Error:") {
            return String::from(line.trim());
        }
    }
    return String::from(stderr.trim());
}

/// Build the validated program options for one captured program case.
fn program_options(
    binary: PathBuf,
    only: String,
    samples: i64,
) -> ProgramOptions {
    // What: Build the option record directly for library replay.
    // Why:
    //  the program's phases need fixed timestamp, clock and random sources.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const options = { binary, samples, only: new Set([only]), ... };
    // ```
    return ProgramOptions {
        binary,
        samples,
        output: None,
        shape: None,
        hooks_from: None,
        tools: Vec::new(),
        only: Some(
            only
                .split(',')
                .map(String::from)
                .collect::<std::collections::HashSet<String>>(),
        ),
        trace_directory: None,
        cold: false,
        files: None,
        new_files: None,
        change_rules: false,
        pause_milliseconds: None,
    };
}

/// Run the CLI rejection cases and the no-scenario document through production.
#[tokio::test]
async fn cli_rejections_and_no_scenario_run_match_captured_cases() {
    let fixture: JsonValue = load_fixture(PROGRAM_FIXTURE);
    for case in cases_with_operation(&fixture, "programRejection") {
        // What: Run the compiled binary with the captured arguments.
        // Why:
        //  invalid flags print the exact error message and exit nonzero before measurement.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const outcome = await runCli(case.input.arguments, {});
        // ```
        let temp = fixture_directory("measure-git-cli-reject-");
        let home = temp.path().join("home");
        std::fs::create_dir_all(home.as_path()).expect("home exists");
        let binary = temp.path().join("wrapper-binary");
        std::fs::write(binary.as_path(), "wrapper-bytes\n").expect("wrapper binary exists");
        // What: Replace the captured `<binary>` placeholder with the fixture binary path.
        // Why:  the corpus normalizes only that path to keep the arguments portable.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const args = case.input.arguments.map((value) => value === '<binary>' ? binary : value);
        // ```
        let mut arguments: Vec<String> = Vec::new();
        for item in array_items(field(field(case, "input"), "arguments")) {
            arguments.push(string_value(item).replace("<binary>", binary.to_string_lossy().as_ref()));
        }
        let (code, stdout, stderr) = run_binary(
            Path::new(env!("CARGO_BIN_EXE_measure_git")),
            arguments.as_slice(),
            home.as_path(),
        );
        let expected = expected_value(case);
        let expected_code: i32 = match field(expected, "exitCode") {
            JsonValue::Number(value) => *value as i32,
            _ => panic!("exit code is a number"),
        };
        assert_eq!(code, expected_code, "{}", case_id(case));
        assert_eq!(
            stdout,
            string_value(field(expected, "stdout")),
            "{}",
            case_id(case)
        );
        assert_eq!(
            error_line(stderr.as_str()),
            string_value(field(expected, "errorMessage")),
            "{}",
            case_id(case)
        );
    }
    for case in cases_with_operation(&fixture, "programNoScenario") {
        // What: Run one no-scenario measurement through the production program.
        // Why:
        //  the document text and clean verdict match the captured run with a fixed clock.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const evidence = await measureAll(); const document = { schemaVersion: 3, ... };
        // ```
        let temp = fixture_directory("measure-git-no-scenario-");
        let home_directory = temp.path().join("home");
        std::fs::create_dir_all(home_directory.as_path()).expect("home directory exists");
        let home_short = short_directory_path(home_directory.as_path());
        let binary = temp.path().join("wrapper-binary");
        std::fs::write(binary.as_path(), "wrapper-bytes\n").expect("wrapper binary exists");
        let keygen: PathBuf = link_helper(temp.path().join("keygen").as_path(), "ssh-keygen");
        let options = program_options(
            binary.clone(),
            String::from("__none__"),
            5,
        );
        let output = measure_program(
            options,
            &SequenceClock::from_durations(&[]),
            Arc::new(FixedRandom),
            String::from(FIXED_TIMESTAMP),
            keygen.to_string_lossy().as_ref(),
        )
        .await
        .expect("no-scenario program completes");
        let expected = expected_value(case);
        let binary_text: String = binary.to_string_lossy().into_owned();
        let rendered: String = serialize_document(&output.document)
            .expect("document serializes");
        let normalized: String =
            normalize_text(rendered.as_str(), &[(binary_text.as_str(), "<binary>")]);
        assert_eq!(
            normalized,
            string_value(field(expected, "documentText")),
            "{}",
            case_id(case)
        );
        assert_eq!(output.report_lines.len(), 0, "{}", case_id(case));
        assert!(output.verdict.is_ok(), "{}", case_id(case));
        assert!(home_short.path.is_empty() == false);
        let _ = validate_command(MeasureGitCommand {
            binary: Some(binary.to_string_lossy().into_owned()),
            samples: String::from("5"),
            output: None,
            shape: None,
            hooks_from: None,
            tools: Vec::new(),
            only: Some(String::from("__none__")),
            trace_directory: None,
            cold: false,
            files: None,
            new_files: None,
            change_rules: false,
            pause: None,
        })
        .expect("options validate");
    }
}

/// Run the commit-service stand-in scenario through the production program.
#[tokio::test]
async fn cli_commit_service_stand_in_run_matches_captured_document() {
    let fixture: JsonValue = load_fixture(PROGRAM_FIXTURE);
    for case in cases_with_operation(&fixture, "programCommitScenario") {
        // What: Build one disposable home, wrapper stand-in and keygen stand-in.
        // Why:  the production program runs real Git directly and the native stand-in wrapped.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const commitRun = await runCli(['--binary', wrapperProgram, '--samples', '5', '--only', 'commit-service']);
        // ```
        let temp = fixture_directory("measure-git-commit-scenario-");
        let home_directory = temp.path().join("home");
        std::fs::create_dir_all(home_directory.as_path()).expect("home directory exists");
        let home_short = short_directory_path(home_directory.as_path());
        let wrapper_program = link_helper(temp.path().join("bin").as_path(), "wrapper-stand-in");
        let keygen = link_helper(temp.path().join("keygen").as_path(), "ssh-keygen");
        let expected = expected_value(case);
        let wrapper_text: String = wrapper_program.to_string_lossy().into_owned();
        let options = program_options(
            wrapper_program.clone(),
            String::from("commit-service"),
            5,
        );
        // What: Supply one fixed duration per timed call, including the initial status check.
        // Why:  the captured report records the exact elapsed milliseconds.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const durations = [1, 11, 21, 31, 41, 51, 61, 71, 81, 91, 101];
        // ```
        let durations: Vec<f64> = vec![
            1.0, 11.0, 21.0, 31.0, 41.0, 51.0, 61.0, 71.0, 81.0, 91.0, 101.0,
        ];
        let output = measure_program(
            options,
            &SequenceClock::from_durations(durations.as_slice()),
            Arc::new(FixedRandom),
            String::from(FIXED_TIMESTAMP),
            keygen.to_string_lossy().as_ref(),
        )
        .await
        .expect("commit scenario program completes");
        let rendered: String = serialize_document(&output.document)
            .expect("document serializes");
        let normalized: String =
            normalize_text(rendered.as_str(), &[(wrapper_text.as_str(), "<binary>")]);
        assert_eq!(
            normalized,
            string_value(field(expected, "documentText")),
            "{}",
            case_id(case)
        );
        let expected_stdout: String = string_value(field(expected, "stdout")).to_string();
        let actual_stdout: String = if output.report_lines.is_empty() {
            String::new()
        } else {
            format!("{}\n", output.report_lines.join("\n"))
        };
        assert_eq!(actual_stdout, expected_stdout, "{}", case_id(case));
        assert!(output.verdict.is_ok(), "{}", case_id(case));
        assert!(!home_short.path.is_empty());
    }
}

//! What:
//!  The built executable caller helper,
//!  inert stand-in answer builders and disposable CLI case setup.
//! Why:
//!  CLI caller tests must drive the real binary through its entry point with
//!  only a disposable fixed PATH environment.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! spawnSync(process.execPath, [driver, ...args], { env });
//! ```

/// Import the bounded child runner from the shared program library.
/// What:
///     `output_of_within_bound` runs one command and captures both streams
///     within a duration bound;
///     the sibling `Command::output` has no bound.
/// Why:
///     A hung executable must fail the test rather than wait forever.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawnSync } from 'node:child_process';
/// ```
use monochromatic_starting_and_watching_programs::starting_programs_catching_signals_and_keeping_their_output::captured_child_run_to_its_end::output_of_within_bound;
/// Import JSON value and object helpers.
/// What:
///     `Value` holds parsed fixture records,
///     `object_of` builds record objects,
///     `fresh_case` creates the disposable folder,
///     `case_environment` builds the fixed PATH map,
///     and `write_stand_in_config` writes scripted answers;
///     the sibling record readers own file comparisons.
/// Why:
///     CLI tests script stand-ins and compare process streams.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // fixture helpers
/// ```
use serde_json::Value;
use std::path::Path;
use std::process::Command;
use std::time::Duration;

use super::{
    case_environment,
    fresh_case,
    object_of,
    prepare_case_directories,
    write_stand_in_config,
};

/// The bound a CLI test child gets before it is stopped.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const bound = 30_000;
/// ```
pub const CLI_CHILD_BOUND: Duration = Duration::from_secs(30);

/// What one CLI child run answered.
/// Why:
///  The executable caller tests compare status,
///  standard output and standard error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CliOutcome = { status: number; stdout: string; stderr: string };
/// ```
pub struct CliOutcome {
    /// The exit status,
    /// or minus one when a signal ended the child.
    pub status: i32,
    /// Standard output text.
    pub stdout: String,
    /// Standard error text.
    pub stderr: String,
}

/// What:
///  Run the built executable in one disposable case with the fixed PATH
///  environment.
/// Why:
///  CLI caller tests must drive the real binary through its entry point.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// spawnSync(process.execPath, [driver, ...args], { env });
/// ```
pub fn run_cli_binary(
    case_directory: &Path,
    argv: &[String],
    env_word: Option<&str>,
) -> CliOutcome {
    // What: `command` starts the built driver executable.
    // Why: The test exercises the real CLI entry point.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const child = spawn('node', ['e2e/sanoid-coverage-guest.ts', ...args], { env });
    // ```
    let mut command: Command = Command::new(env!("CARGO_BIN_EXE_check_guest_snapshot_schedule"));
    command.args(argv);
    // What: Clear inherited variables and set only the case environment.
    // Why: No real home,
    // session bus or account backend word reaches the driver.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // child.env = { ...caseEnvironment };
    // ```
    command.env_clear();
    for (variable, value) in case_environment(case_directory) {
        command.env(variable, value);
    }
    if let Some(word) = env_word {
        command.env("MVM_BACKEND", word);
    }
    // What: `output` captures the child's answer within a fixed bound.
    // Why: A hung child must fail the test rather than wait forever.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const output = execFileSync(...);
    // ```
    let output = output_of_within_bound(&mut command, CLI_CHILD_BOUND)
        .expect("the driver executable runs and ends within its bound");
    return CliOutcome {
        status: output.status.code().unwrap_or(-1),
        stdout: String::from_utf8_lossy(output.stdout.as_slice()).into_owned(),
        stderr: String::from_utf8_lossy(output.stderr.as_slice()).into_owned(),
    };
}

/// What:
///  Build a one-answer JSON array for a stand-in program.
/// Why:
///  The CLI tests script one answer per stand-in program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// [{ status, stdout, stderr }];
/// ```
pub fn answer_list(
    status: i32,
    stdout: Option<&str>,
    stderr: Option<&str>,
) -> Value {
    // What: `fields` collects the answer's present fields.
    // Why: Absent fields stay absent from the fixture answer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const fields = [['status', status]];
    // ```
    let mut fields: Vec<(&str, Value)> = vec![("status", Value::from(status))];
    if let Some(text) = stdout {
        fields.push(("stdout", Value::String(text.to_owned())));
    }
    if let Some(text) = stderr {
        fields.push(("stderr", Value::String(text.to_owned())));
    }
    return Value::Array(vec![object_of(fields)]);
}

/// What:
///  Build the answers object from named program answer arrays.
/// Why:
///  The stand-in config expects a map keyed by program name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Object.fromEntries(entries);
/// ```
pub fn answers_of(entries: Vec<(&str, Value)>) -> Value {
    // What: `answer_object` turns the pairs into a JSON object.
    // Why: The stand-in reads `answers[program]`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return Object.fromEntries(entries);
    // ```
    return object_of(entries);
}

/// What:
///  Check that an absent log folder was not created.
/// Why:
///  Validation and backend failures must create no folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(existsSync(logs)).toBe(false);
/// ```
pub fn assert_no_logs(case_directory: &Path) {
    // What: Test the case's logs folder absence.
    // Why: A pre-step refusal must leave no directory.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(existsSync(join(caseDir, 'logs'))).toBe(false);
    // ```
    assert!(
        !case_directory.join("logs").exists(),
        "the refused run created no logs folder"
    );
}

/// What:
///  Create one disposable CLI case with its directories and stand-in answers.
/// Why:
///  Every executable caller test starts from the same inert layout.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const caseDir = await mkdtemp(...); installStandIns(caseDir); writeAnswers(...);
/// ```
pub fn cli_case(prefix: &str, answers: Value) -> tempfile::TempDir {
    // What: `scratch` owns the disposable directory.
    // Why: Dropping it removes the case files.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const caseDir = await mkdtemp(...);
    // ```
    let scratch: tempfile::TempDir = fresh_case(prefix);
    prepare_case_directories(scratch.path());
    write_stand_in_config(scratch.path(), &answers);
    return scratch;
}

/// What:
///  Build a log folder path inside one CLI case.
/// Why:
///  Every CLI caller passes an explicit disposable log folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// join(caseDir, 'logs');
/// ```
pub fn logs_of(case_directory: &Path) -> String {
    // What: `text` is the logs folder's path text.
    // Why: The CLI receives it as one argument word.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return join(caseDir, 'logs');
    // ```
    return case_directory.join("logs").to_string_lossy().into_owned();
}

/// What:
///  Resolve the real recipe path text used in normalized CLI records.
/// Why:
///  Recipe calls name the ZFS binding's recipe driver under the repository.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// '<repo>/package/zfs/request-to-openzfs-kernel-device/e2e/run-fixture.ts';
/// ```
pub fn recipe_path_placeholder() -> &'static str {
    // What: Return the fixed placeholder for the recipe driver path.
    // Why: CLI calls to the node stand-in name this recipe file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return '<repo>/package/zfs/request-to-openzfs-kernel-device/e2e/run-fixture.ts';
    // ```
    return "<repo>/package/zfs/request-to-openzfs-kernel-device/e2e/run-fixture.ts";
}

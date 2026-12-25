//! What:
//!  The Rust equivalent of `run-fixture-program.ts`:
//!  run a program in a fixture's environment and process group,
//!  bound it by a ceiling,
//!  and read back its output,
//!  recorded calls,
//!  copied containerfiles and target evidence files.
//! Why:
//!  Golden and fixture controls need one runner that kills everything a program started,
//!  reports the process-limit diagnostic on failure and returns the fixture's recorded artifacts.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import { runInFixture, runShellCommand } from './run-fixture-program.ts';
//! ```

/// Import bounded failures.
use crate::bounded_tool_error::BoundedToolError;
/// Import the shared command options and runners.
use crate::bounded_tool_command::{
    run_bounded_command,
    run_bounded_command_awaiting,
};
/// Import the runner options for streams,
/// input and output targets.
use crate::bounded_tool_command_options::{
    BoundedToolOptions,
    OutputTarget,
    StandardInput,
};
/// Import the disposable fixture layout.
use crate::bounded_tool_fixture_directory::BoundedToolFixture;
/// Import fixture reading helpers.
use crate::bounded_tool_fixture_reading::{
    read_tree,
    split_calls,
};
/// Import process-group reaper registration.
use crate::bounded_tool_process_group::{
    unwatch_group,
    watch_group,
};
/// Import process-limit detection and its exact diagnostic.
use crate::claim_identity_process_limits::{
    CGROUP_ROOT,
    mentions_process_limit,
    process_limit_message,
};
/// Import owned arguments.
use std::ffi::OsString;
/// Import path types for programs and working directories.
use std::path::{
    Path,
    PathBuf,
};
/// Import file and directory reading.
use std::fs;
/// Import ordered environment entries.
use std::collections::BTreeMap;
/// Import the ceiling duration.
use std::time::Duration;

/// What:
///  Longest a fixture program may run before it is killed with everything it started.
/// Why:
///  The TypeScript ceiling is 45 seconds and the default test timeout is longer,
///  so a hung fixture test fails with this message first.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const fixtureProgramCeilingMilliseconds = 45_000;
/// ```
pub const FIXTURE_PROGRAM_CEILING: Duration = Duration::from_millis(45_000);

/// What:
///  What one fixture program did and left behind.
/// Why:
///  Golden comparisons pin status,
///  both streams,
///  recorded calls,
///  containerfiles and evidence files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ScriptRun = { status: number; stdout: string; stderr: string; calls: string[][]; containerfiles: string[]; evidenceFiles: [string,string][] };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScriptRun {
    /// Exit status,
    /// or one when a signal ended the program.
    pub status: i32,
    /// Captured standard output text.
    pub stdout: String,
    /// Captured standard error text.
    pub stderr: String,
    /// Recorded stand-in call argument lists.
    pub calls: Vec<Vec<String>>,
    /// Copied containerfile texts in numeric build order.
    pub containerfiles: Vec<String>,
    /// Target evidence files as relative path and text pairs in path order.
    pub evidence_files: Vec<(String, String)>,
}

/// What:
///  One request to run a program in a fixture.
///  The references borrow the caller's program,
///  arguments,
///  paths and environment for one call.
/// Why:
///  The request carries every input the TypeScript named arguments carry without positional ambiguity.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Request = { fake; program; programArguments; workingDirectory?; extraEnvironment; ceilingMilliseconds? };
/// ```
pub struct FixtureProgramRequest<'a> {
    /// Fixture whose directory and environment the program receives.
    pub fixture: &'a BoundedToolFixture,
    /// Executable name or path.
    pub program: &'a Path,
    /// Arguments passed one by one.
    pub arguments: &'a [OsString],
    /// Directory to run in;
    /// the fixture working directory when absent.
    pub working_directory: Option<&'a Path>,
    /// Environment entries added over the fixture environment.
    pub extra_environment: &'a BTreeMap<String, String>,
    /// Ceiling;
    /// `FIXTURE_PROGRAM_CEILING` when absent.
    pub ceiling: Option<Duration>,
}

/// What:
///  The built command and labels of one fixture request.
/// Why:
///  The blocking and awaiting paths share the same stream,
///  group and environment setup.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const command = spawn(program, args, { cwd, env, detached: true, stdio: ['ignore','pipe','pipe'] });
/// ```
struct PreparedFixtureCall {
    /// The command with fixture environment and working directory.
    command: std::process::Command,
    /// Supervisor options with ceiling and group hooks.
    options: BoundedToolOptions,
    /// Program text used in failure messages.
    program_label: String,
    /// Arguments joined by spaces used in ceiling messages.
    arguments_label: String,
}

/// What:
///  Hardest process group management options:
///  starts a group,
///  watches it,
///  captures both streams and bounds the wait by the ceiling.
/// Why:
///  Every fixture run must leave nothing behind and report a hung program's ceiling.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { detached: true, signal: ceiling, killSignal: 'SIGKILL', stdio: ['ignore','pipe','pipe'] };
/// ```
fn prepare_call(request: &FixtureProgramRequest<'_>) -> PreparedFixtureCall {
    let program_label: String = request.program.to_string_lossy().into_owned();
    let mut argument_parts: Vec<String> = Vec::new();
    for argument in request.arguments {
        argument_parts.push(argument.to_string_lossy().into_owned());
    }
    let arguments_label: String = argument_parts.join(" ");
    let mut command: std::process::Command = std::process::Command::new(request.program);
    command.args(request.arguments);
    let directory: &Path = request
        .working_directory
        .unwrap_or(request.fixture.working_directory.as_path());
    command.current_dir(directory);
    command.env_clear();
    command.envs(&request.fixture.environment);
    command.envs(request.extra_environment);
    let ceiling: Duration = request.ceiling.unwrap_or(FIXTURE_PROGRAM_CEILING);
    let options: BoundedToolOptions = BoundedToolOptions {
        deadline: Some(ceiling),
        standard_input: StandardInput::Null,
        standard_output: OutputTarget::Capture,
        standard_error: OutputTarget::Capture,
        process_group: true,
        on_started: Some(Box::new(|pid: u32| watch_group(pid))),
        on_ended: Some(Box::new(|pid: u32| unwatch_group(pid))),
    };
    return PreparedFixtureCall {
        command,
        options,
        program_label,
        arguments_label,
    };
}

/// What:
///  Turns one supervisor outcome into a fixture run or a tooling refusal.
/// Why:
///  A ceiling and a process-limit failure both become `CargoMutantsToolingError` with exact sentences,
///  and a successful run reads the fixture artifacts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if (code !== 0 && mentionsProcessLimit(stderr)) throw new CargoMutantsToolingError(...);
/// return { status, stdout, stderr, calls, containerfiles, evidenceFiles };
/// ```
fn finish_call(
    fixture: &BoundedToolFixture,
    program_label: &str,
    arguments_label: &str,
    result: Result<crate::bounded_tool_output::BoundedToolOutput, BoundedToolError>,
) -> Result<ScriptRun, BoundedToolError> {
    let output = match result {
        Ok(output) => output,
        Err(BoundedToolError::Deadline {
            deadline,
            output: _,
            program: _,
        }) => {
            return Err(BoundedToolError::tooling(format!(
                "{program_label} {arguments_label} ran for more than {} ms and was killed with everything it started.",
                deadline.as_millis()
            )));
        }
        Err(error) => return Err(error),
    };
    let status: i32 = output.status;
    let stdout: String = output.standard_output_text();
    let stderr: String = output.standard_error_text();
    if status != 0 && mentions_process_limit(stderr.as_str()) {
        let limit: String =
            process_limit_message(program_label, Path::new("/proc"), CGROUP_ROOT);
        return Err(BoundedToolError::tooling(format!(
            "{limit} The program wrote: {}",
            stderr.trim()
        )));
    }
    let names: Vec<String> = directory_names(&fixture.directory)?;
    let calls: Vec<Vec<String>> = match names.iter().any(|name| {
        return name == "calls.log";
    }) {
        true => {
            let bytes: Vec<u8> = fs::read(fixture.directory.join("calls.log"))?;
            let text: String = String::from_utf8_lossy(bytes.as_slice()).into_owned();
            split_calls(text.as_str())
        }
        false => Vec::new(),
    };
    let containerfiles: Vec<String> = read_containerfiles(fixture, &names)?;
    let target: PathBuf = fixture.working_directory.join("target");
    let evidence_files: Vec<(String, String)> = match target.is_dir() {
        true => read_tree(target.as_path(), "")?,
        false => Vec::new(),
    };
    return Ok(ScriptRun {
        status,
        stdout,
        stderr,
        calls,
        containerfiles,
        evidence_files,
    });
}

/// What:
///  Lists one directory's entry names.
/// Why:
///  Fixture cleanup and artifact reading inspect names without following them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await readdir(directory);
/// ```
fn directory_names(directory: &Path) -> std::io::Result<Vec<String>> {
    let mut names: Vec<String> = Vec::new();
    for entry in fs::read_dir(directory)? {
        names.push(entry?.file_name().to_string_lossy().into_owned());
    }
    return Ok(names);
}

/// What:
///  Reads copied containerfiles in numeric build order.
/// Why:
///  The TypeScript fixture sorts `containerfile.<number>` by its number rather than by text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// names.filter((n) => n.startsWith('containerfile.')).toSorted((a,b) => Number(a.split('.')[1]) - Number(b.split('.')[1])).map(readFile);
/// ```
fn read_containerfiles(
    fixture: &BoundedToolFixture,
    names: &[String],
) -> std::io::Result<Vec<String>> {
    let mut selected: Vec<(u64, String)> = Vec::new();
    for name in names {
        if let Some(number_text) = name.strip_prefix("containerfile.") {
            let number: u64 = number_text.parse::<u64>().unwrap_or(0);
            selected.push((number, name.clone()));
        }
    }
    selected.sort_by(|first, second| {
        return first.0.cmp(&second.0);
    });
    let mut contents: Vec<String> = Vec::new();
    for (_, name) in selected {
        let bytes: Vec<u8> = fs::read(fixture.directory.join(name))?;
        contents.push(String::from_utf8_lossy(bytes.as_slice()).into_owned());
    }
    return Ok(contents);
}

/// What:
///  Runs one fixture request and awaits it on the current tokio runtime.
/// Why:
///  A tokio caller keeps its worker free while the fixture program runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await runInFixture(request);
/// ```
pub async fn run_in_fixture_awaiting(
    request: FixtureProgramRequest<'_>
) -> Result<ScriptRun, BoundedToolError> {
    let fixture: &BoundedToolFixture = request.fixture;
    let mut prepared: PreparedFixtureCall = prepare_call(&request);
    let options: BoundedToolOptions = std::mem::take(&mut prepared.options);
    let result = run_bounded_command_awaiting(&mut prepared.command, options).await;
    return finish_call(
        fixture,
        prepared.program_label.as_str(),
        prepared.arguments_label.as_str(),
        result,
    );
}

/// What:
///  Runs one fixture request synchronously through the same supervisor.
/// Why:
///  Synchronous fixture controls use the same process group and artifact readers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// runInFixtureSync(request);
/// ```
pub fn run_in_fixture(request: FixtureProgramRequest<'_>) -> Result<ScriptRun, BoundedToolError> {
    let fixture: &BoundedToolFixture = request.fixture;
    let mut prepared: PreparedFixtureCall = prepare_call(&request);
    let options: BoundedToolOptions = std::mem::take(&mut prepared.options);
    let result = run_bounded_command(&mut prepared.command, options);
    return finish_call(
        fixture,
        prepared.program_label.as_str(),
        prepared.arguments_label.as_str(),
        result,
    );
}

/// What:
///  Runs one script executable in a fixture with the default ceiling.
/// Why:
///  A Rust adapter executable stands where the TypeScript ran a Node script.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// runScript({ fake, script, args, extraEnvironment });
/// ```
pub fn run_script(
    fixture: &BoundedToolFixture,
    script: &Path,
    arguments: &[OsString],
    extra_environment: &BTreeMap<String, String>,
) -> Result<ScriptRun, BoundedToolError> {
    let request = FixtureProgramRequest {
        fixture,
        program: script,
        arguments,
        working_directory: None,
        extra_environment,
        ceiling: None,
    };
    return run_in_fixture(request);
}

/// What:
///  Runs a shell command inside a fixture,
///  for the compatibility entry point.
/// Why:
///  Existing callers name `sh -c` commands and pass their working directory;
///  controls with a native helper use `run_in_fixture` instead.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// runShellCommand({ fake, command, workingDirectory, extraEnvironment, ceilingMilliseconds });
/// ```
pub fn run_shell_command(
    fixture: &BoundedToolFixture,
    command: &str,
    working_directory: &Path,
    extra_environment: &BTreeMap<String, String>,
    ceiling: Option<Duration>,
) -> Result<ScriptRun, BoundedToolError> {
    let arguments: [OsString; 2] = [OsString::from("-c"), OsString::from(command)];
    let request = FixtureProgramRequest {
        fixture,
        program: Path::new("sh"),
        arguments: arguments.as_slice(),
        working_directory: Some(working_directory),
        extra_environment,
        ceiling,
    };
    return run_in_fixture(request);
}

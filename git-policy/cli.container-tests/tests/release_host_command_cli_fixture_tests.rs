//! What:
//!  The captured release host command cases over the real native executable
//!  and the recording `pants` stand-in.
//! Why:
//!  The command's filter forwarding,
//!  dropped `--` words,
//!  nextest environment,
//!  output order,
//!  notices,
//!  refusals and exit statuses are compared with the TypeScript capture.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const recorded = JSON.parse(readFileSync('fixtures/release-host-command/cases.json', 'utf8'));
//! ```

use monochromatic_empty_home as _;

/// What:
///  Imports the typed fixture response record for the recorded answers helper.
///  The sibling raw JSON map would repeat every camelCase response field;
///  `RecordedResponse` shares one schema with the helper binary.
/// Why:
///  Each case writes one response file beside the `pants` symlink.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RecordedResponse = { ... };
/// ```
use git_policy_cli_container_tests::smoke_execution_fixture_response::RecordedResponse;
/// What:
///  Imports serde's JSON value for fixture access and invocation comparison.
///  The sibling typed fixture struct would duplicate the harness schema;
///  `Value` serves the nested expected records directly.
/// Why:
///  One fixture holds every command case.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.parse(text)
/// ```
use serde_json::Value;
/// What:
///  Imports filesystem operations for disposable case folders and response files.
///  The sibling `PathBuf` only names paths;
///  `fs` creates folders and writes files.
/// Why:
///  Each case materializes a bin folder,
///  a response and a home folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdir, writeFile } from 'node:fs/promises';
/// ```
use std::fs;
/// What:
///  Imports the Unix directory-builder mode extension.
///  The sibling `fs::set_permissions` would also change an existing folder;
///  `DirBuilderExt::mode` creates the runtime folder owner-only.
/// Why:
///  The disposable XDG runtime folder is mode 0700.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await mkdir(runtime, { recursive: true, mode: 0o700 });
/// ```
use std::os::unix::fs::DirBuilderExt;
/// What:
///  Imports Unix permission reading and setting for the exact runtime mode.
///  The sibling `fs::Permissions` alone cannot build mode 0700;
///  `from_mode` states the exact bits independent of the process mask.
/// Why:
///  The guide requires a fixture to state a mode itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await chmod(runtime, 0o700);
/// ```
use std::os::unix::fs::PermissionsExt;
/// What:
///  Imports `Path` and `PathBuf` for fixture and disposable case paths.
///  The sibling `&str` cannot join native paths cleanly;
///  `PathBuf` owns built paths.
/// Why:
///  Each case creates paths for its stand-in,
///  response and invocation record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};
/// What:
///  Imports the process command builder for the real command binary.
///  The sibling shell would split words;
///  `Command` passes each argument whole and clears the host environment.
/// Why:
///  The test runs the actual command entry over the captured words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawnSync } from 'node:child_process';
/// ```
use std::process::Command;

/// What:
///  `fixture_root` returns the committed release host command fixture folder.
///  `PathBuf` owns the joined path;
///  the sibling static `&str` cannot include the build-time manifest folder.
/// Why:
///  Every case is read from the same committed document.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// join(import.meta.dirname, 'fixtures/release-host-command')
/// ```
fn fixture_root() -> PathBuf {
    // `join` builds the fixture folder from the package manifest directory.
    return PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("fixtures")
        .join("release-host-command");
}

/// What:
///  `read_fixture` loads and parses the committed command case document.
///  The returned `Value` owns the parsed JSON for the loop.
/// Why:
///  The test compares every captured case with one parse.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.parse(readFileSync(join(fixtureRoot, 'cases.json'), 'utf8'))
/// ```
fn read_fixture() -> Value {
    // `join` locates the case document inside the fixture folder.
    let path: PathBuf = fixture_root().join("cases.json");
    // `read` loads the fixture bytes or panics naming the path.
    let bytes: Vec<u8> =
        fs::read(path.as_path()).expect("release host command fixture is readable");
    // `from_slice` parses the fixture JSON.
    return serde_json::from_slice(bytes.as_slice())
        .expect("release host command fixture is valid JSON");
}

/// What:
///  `string_list` converts a JSON string array into owned strings.
///  `&Value` borrows the fixture array because only its items are copied.
/// Why:
///  Captured command arguments are a string array.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// value as string[]
/// ```
fn string_list(value: &Value) -> Vec<String> {
    // `as_array` checks the expected array shape.
    let items: &Vec<Value> = value.as_array().expect("fixture string list is an array");
    // `Vec::new` collects the owned strings.
    let mut strings: Vec<String> = Vec::new();
    for item in items {
        // `as_str` requires each item to be text.
        strings.push(
            item.as_str()
                .expect("fixture list item is a string")
                .to_owned(),
        );
    }
    // `strings` holds the decoded list in order.
    return strings;
}

/// What:
///  `scratch_root` makes one disposable folder under the package target.
///  `prefix: &str` names the folder in error messages;
///  the returned `TempDir` owns cleanup.
/// Why:
///  Scratch never uses the system temporary folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const folder = await mkdtemp(join(scratchParent, prefix));
/// ```
fn scratch_root(prefix: &str) -> tempfile::TempDir {
    // `join` builds the fixture base under the package target.
    let base: PathBuf = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("target")
        .join("release-host-command-fixtures");
    // `create_dir_all` makes the base once for all cases.
    fs::create_dir_all(base.as_path()).expect("fixture scratch base is created");
    // `tempdir_in` makes one unique folder under that base.
    return tempfile::Builder::new()
        .prefix(prefix)
        .tempdir_in(base.as_path())
        .expect("fixture scratch folder is created");
}

/// What:
///  `stand_in_program` returns the native recorded answers helper executable.
///  `PathBuf` owns the build-time path;
///  the sibling `&str` cannot hold the joined target location.
/// Why:
///  The fixture symlinks this helper as the `pants` program the real runner starts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.execPath
/// ```
fn stand_in_program() -> PathBuf {
    // `env!` embeds Cargo's path to this package's helper binary.
    return PathBuf::from(env!("CARGO_BIN_EXE_smoke_execution_recorded_answers"));
}

/// What:
///  `write_response` writes one typed response JSON for the `pants` stand-in
///  and points its invocation record at `record_path`.
///  `&Path` borrows both destination paths and `&Value` borrows the fixture response;
///  the sibling raw JSON write would repeat every field name.
/// Why:
///  The helper reads the response and writes the recorded arguments and environment the test compares.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// writeFileSync(responsePath, JSON.stringify({ ...response, recordPath }));
/// ```
fn write_response(
    response_path: &Path,
    record_path: &Path,
    response: &Value,
) {
    // `from_value` parses the captured response into the shared helper record.
    let mut typed: RecordedResponse =
        serde_json::from_value(response.clone()).expect("host command response deserializes");
    // `Some` tells the helper to write its invocation record at this path.
    typed.record_path = Some(record_path.to_string_lossy().into_owned());
    // `to_string_pretty` formats the typed response as indented JSON.
    let mut text: String =
        serde_json::to_string_pretty(&typed).expect("response serializes as JSON");
    // `push` ends the file with a newline.
    text.push('\n');
    // `write` stores the response file bytes.
    fs::write(response_path, text.as_bytes()).expect("response file is written");
}

/// What:
///  `run_command_case` starts the actual command with one captured case and
///  returns its captured output and invocation record.
///  `&Path` borrows the disposable case folder and `&Value` borrows the input.
/// Why:
///  The test compares status,
///  both streams and the stand-in invocation with the fixture.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const output = spawnSync(process.execPath, [script, ...args], { env });
/// ```
fn run_command_case(
    case_root: &Path,
    input: &Value,
) -> (std::process::Output, Option<Value>) {
    // `bin` holds the `pants` symlink and response file.
    let bin: PathBuf = case_root.join("bin");
    // `home` names a disposable HOME inside the case folder.
    let home: PathBuf = case_root.join("home");
    // `runtime` names the owner-only XDG runtime folder.
    let runtime: PathBuf = case_root.join("xdg-runtime");
    // `create_dir_all` makes the bin folder before linking the stand-in.
    fs::create_dir_all(bin.as_path()).expect("case bin folder is created");
    // `create_dir_all` makes the disposable home folder.
    fs::create_dir_all(home.as_path()).expect("case home folder is created");
    // `DirBuilder` creates the runtime folder with owner-only bits.
    fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(runtime.as_path())
        .expect("case runtime folder is created");
    // `from_mode` sets exact owner-only permissions independent of umask.
    fs::set_permissions(runtime.as_path(), fs::Permissions::from_mode(0o700))
        .expect("case runtime folder mode is set");
    // `pants_path` is the program name the real runner resolves through PATH.
    let pants_path: PathBuf = bin.join("pants");
    // `symlink` points the fixture program name at the native helper.
    std::os::unix::fs::symlink(stand_in_program(), pants_path.as_path())
        .expect("pants symlink is created");
    // `response_path` holds the captured stand-in behavior for the helper.
    let response_path: PathBuf = bin.join("response.json");
    // `record_path` names where the helper writes its invocation record.
    let record_path: PathBuf = case_root.join("record.json");
    // `write_response` materializes the recorded answer and record path.
    write_response(
        response_path.as_path(),
        record_path.as_path(),
        &input["response"],
    );
    // `args` borrows the captured command words.
    let args: Vec<String> = string_list(&input["args"]);
    // `path_text` spells the stand-in folder for the child.
    let path_text: String = bin.to_string_lossy().into_owned();
    // `home_text` spells the disposable home for the child.
    let home_text: String = home.to_string_lossy().into_owned();
    // `runtime_text` spells the runtime folder for the child.
    let runtime_text: String = runtime.to_string_lossy().into_owned();
    // `response_text` tells the stand-in where its response file sits.
    let response_text: String = response_path.to_string_lossy().into_owned();
    // `output` runs the actual release host command over the captured words.
    let output = Command::new(env!("CARGO_BIN_EXE_run_release_host_controls"))
        .args(args.as_slice())
        .env_clear()
        .env("PATH", path_text)
        .env("HOME", home_text)
        .env("XDG_RUNTIME_DIR", runtime_text)
        .env("SMOKE_EXECUTION_RESPONSE", response_text)
        .output()
        .expect("release host command binary runs");
    // `exists` checks whether this case's helper wrote an invocation record.
    if !record_path.exists() {
        // `None` means the stand-in did not start or record this case.
        return (output, None);
    }
    // `read` loads the helper's invocation record bytes.
    let record_bytes: Vec<u8> =
        fs::read(record_path.as_path()).expect("invocation record is readable");
    // `from_slice` parses the recorded arguments and environment.
    let recorded: Value =
        serde_json::from_slice(record_bytes.as_slice()).expect("invocation record is valid JSON");
    // `Some` returns the recorded invocation beside the command output.
    return (output, Some(recorded));
}

/// What:
///  `captured_command_cases_match` replays every captured command case through
///  the real executable and recording stand-in.
/// Why:
///  Filter forwarding,
///  dropped separators,
///  notices,
///  refusals and exit statuses are the user-facing command contract.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const testCase of cases) { ... }
/// ```
#[test]
fn captured_command_cases_match() {
    // `read_fixture` loads the committed command cases.
    let recorded: Value = read_fixture();
    // `cases` lists every command case.
    let cases: &Vec<Value> = recorded["cases"].as_array().expect("cases are a list");
    for test_case in cases {
        // `as_str` names the case in assertion messages.
        let name: &str = test_case["name"].as_str().expect("case name is a string");
        // `input` holds the command arguments and stand-in response.
        let input: &Value = &test_case["input"];
        // `expected` holds the exit status,
        // both streams and the recorded invocation.
        let expected: &Value = &test_case["expected"];
        // `case_root` gives this case one disposable folder.
        let case_root = scratch_root(format!("command-{name}").as_str());
        // `output` is the command result and optional helper invocation record.
        let (output, actual_record) = run_command_case(case_root.path(), input);
        // `as_i64` reads the captured exit status.
        let expected_code: i64 = expected["exitCode"].as_i64().expect("exitCode is a number");
        assert_eq!(
            output.status.code().map(i64::from),
            Some(expected_code),
            "{name}: stderr={}",
            String::from_utf8_lossy(output.stderr.as_slice())
        );
        // `stdout_text` decodes the command's standard output.
        let stdout_text: String = String::from_utf8_lossy(output.stdout.as_slice()).into_owned();
        // `stderr_text` decodes the command's standard error.
        let stderr_text: String = String::from_utf8_lossy(output.stderr.as_slice()).into_owned();
        assert_eq!(
            stdout_text,
            expected["stdout"].as_str().expect("stdout is a string"),
            "{name}"
        );
        assert_eq!(
            stderr_text,
            expected["stderr"].as_str().expect("stderr is a string"),
            "{name}"
        );
        // `wanted_record` is the captured helper invocation record.
        let wanted_record: &Value = &expected["recorded"];
        // `match` compares the recorded invocation with the captured one.
        match actual_record {
            Some(actual) => {
                assert_eq!(&actual, wanted_record, "{name}");
            }
            None => {
                // `panic!` names a case whose stand-in wrote no record.
                panic!("{name}: the pants stand-in wrote no invocation record");
            }
        }
    }
}

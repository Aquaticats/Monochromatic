//! What:
//!  The Rust CLI replay of the committed btrfs host command reference corpus.
//! Why:
//!  The corpus was captured from the live TypeScript before the Rust port,
//!  and every captured success and rejection path runs here through the real
//!  `run_btrfs_host_tests` executable and the native stand-in program.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/git-policy/cli/bin/native-test-host-btrfs.unit.test.ts
//! ```

use monochromatic_empty_home as _;

/// Import serde's JSON value for fixture access.
///
/// What:
///  `Value` reads the one committed cases document;
///  the sibling typed structs would duplicate every fixture field shape.
/// Why:
///  the test compares the captured JSON records directly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.parse(readFileSync('fixtures/btrfs-host-command/cases.json', 'utf8'));
/// ```
use serde_json::Value;
/// Import filesystem and permission helpers for disposable cases.
///
/// What:
///  `fs` reads the fixture and writes scenario,
///  call and non-executable files;
///  `PermissionsExt` sets the non-executable mode independently of the umask.
/// Why:
///  every case owns one fresh folder under the package build directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { chmodSync, writeFileSync } from 'node:fs';
/// ```
use std::fs;
use std::os::unix::fs::PermissionsExt;
/// Import path types for case files.
///
/// What:
///  `Path` borrows a case folder and `PathBuf` owns joined file paths;
///  the sibling `String` would lose path joining.
/// Why:
///  each case writes and names its own scenario and call files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};
/// Import the process command builder for the real wrapper binary.
///
/// What:
///  `Command` runs `run_btrfs_host_tests` with each captured word whole;
///  the sibling shell would parse words and split empty arguments.
/// Why:
///  the fixture compares the exact command-line behavior of the deployed CLI.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawnSync } from 'node:child_process';
/// ```
use std::process::{
    Command,
    Output,
};

/// Read the committed reference corpus.
///
/// What:
///  returns the parsed JSON document;
///  the sibling reading the file at run time would miss compile-time input tracking.
/// Why:
///  the corpus is a committed test input of this crate.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const document = JSON.parse(readFileSync('cases.json', 'utf8'));
/// ```
fn cases_document() -> Value {
    // What: parse the compile-time included corpus text.
    // Why:  a malformed fixture fails before any case runs.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return JSON.parse(includeText);
    // ```
    // Only the program's name in the usage line is translated.
    // The recorded text stays as the TypeScript printed it.
    let named: String = include_str!("../fixtures/btrfs-host-command/cases.json").replace(
        "usage: native-test-host-btrfs.ts ",
        "usage: run_btrfs_host_tests ",
    );
    return serde_json::from_str(named.as_str()).expect("the btrfs host command fixtures are JSON");
}

/// Make one disposable case folder under the package build directory.
///
/// What:
///  returns a `TempDir` whose lifetime removes the folder;
///  the sibling system temp directory is forbidden by the crate's lint.
/// Why:
///  each fixture case writes standalone scenario and call files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// fs.mkdtempSync(join(packageTarget, 'btrfs-host-command-'))
/// ```
fn scratch_root(prefix: &str) -> tempfile::TempDir {
    // What: ensure the package target scratch base exists.
    // Why:  `tempdir_in` requires its parent directory.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // fs.mkdirSync(base, { recursive: true });
    // ```
    let base: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("target")
        .join("btrfs-host-command-fixture-tests");
    fs::create_dir_all(base.as_path()).expect("the fixture scratch base exists");
    // What: sanitize the prefix for a file name.
    // Why:  fixture ids hold slashes that cannot appear in one file-name prefix.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const safe = prefix.replaceAll('/', '-');
    // ```
    let safe: String = prefix.replace('/', "-");
    // What: create the temporary folder inside the package target.
    // Why:  the test never writes under the system temporary directory.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return fs.mkdtempSync(join(base, safe));
    // ```
    return tempfile::Builder::new()
        .prefix(safe.as_str())
        .tempdir_in(base)
        .expect("the case folder is made under the package target");
}

/// Read one JSON array of strings into owned words.
///
/// What:
///  returns `Vec<String>` because the child command owns its argument storage;
///  the sibling borrowing `&[Value]` would not be convertible at the call site.
/// Why:
///  the fixture stores argument words as a JSON string array.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const words = input.arguments as string[];
/// ```
fn string_list(value: &Value) -> Vec<String> {
    // What: read every element as a string.
    // Why:  the fixture's words are plain JSON strings.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return value.map((word) => word as string);
    // ```
    return value
        .as_array()
        .expect("the words field is an array")
        .iter()
        .map(|word| return word.as_str().expect("each word is a string").to_owned())
        .collect();
}

/// Expand the expected bytes of one stream field.
///
/// What:
///  `expected` and `stream` are borrowed because one expectation is read once;
///  the sibling returning `String` would lose invalid UTF-8 bytes.
/// Why:
///  the corpus records text,
///  raw byte arrays or one repeated text rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const bytes = expected[stream] !== undefined ? Buffer.from(expected[stream]) : Buffer.from(expected[stream + 'Bytes']);
/// ```
fn expected_bytes(
    expected: &Value,
    stream: &str,
) -> Vec<u8> {
    // What: read the plain text form when present.
    // Why:  most streams round-trip through UTF-8.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (typeof expected[stream] === 'string') return Buffer.from(expected[stream], 'utf8');
    // ```
    if let Some(text) = expected.get(stream).and_then(Value::as_str) {
        return text.as_bytes().to_vec();
    }
    // What: read the compact repeated text rule for the large output case.
    // Why:  expanding the rule here keeps the committed corpus small.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (expected[stream + 'Repeat']) return Buffer.from(expected[stream + 'Repeat'].text.repeat(expected[stream + 'Repeat'].count));
    // ```
    if let Some(repeat) = expected
        .get(format!("{stream}Repeat").as_str())
        .and_then(Value::as_object)
    {
        let text: String = repeat["text"]
            .as_str()
            .expect("the repeated rule names text")
            .to_owned();
        let count: usize = usize::try_from(
            repeat["count"]
                .as_u64()
                .expect("the repeated rule names a count"),
        )
        .expect("the repeated count fits usize");
        return text.repeat(count).into_bytes();
    }
    // What: read the byte-array form for streams that are not valid UTF-8.
    // Why:  byte equality covers invalid UTF-8 output as well as text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return Buffer.from(expected[stream + 'Bytes']);
    // ```
    let bytes_key: String = format!("{stream}Bytes");
    let bytes: &Vec<Value> = expected
        .get(bytes_key.as_str())
        .and_then(Value::as_array)
        .unwrap_or_else(|| panic!("expectation names {stream}, {bytes_key} or {stream}Repeat"));
    return bytes
        .iter()
        .map(|byte| {
            return u8::try_from(byte.as_u64().expect("each expected byte is a number"))
                .expect("each expected byte fits u8");
        })
        .collect();
}

/// Run one captured case through the real Rust wrapper binary.
///
/// What:
///  takes the case id and returns the captured JSON case object;
///  the sibling returning only status would leave stream comparison outside.
/// Why:
///  the generic loop and the named unit-test controls share one runner.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function checkCase(id: string): void
/// ```
fn check_case(case_id: &str) {
    // What: find the requested case in the committed corpus.
    // Why:  the two named controls and the loop all look up by id.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const testCase = document.cases.find((one) => one.id === id)!;
    // ```
    let document: Value = cases_document();
    let cases: &Vec<Value> = document["cases"]
        .as_array()
        .expect("the corpus holds a cases array");
    let test_case: &Value = cases
        .iter()
        .find(|case| return case["id"].as_str() == Some(case_id))
        .unwrap_or_else(|| panic!("the corpus holds case {case_id}"));
    // What: create a fresh disposable folder for this case.
    // Why:  scenario, call and non-executable files must not collide.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const caseDir = mkdtempSync(...);
    // ```
    let scratch: tempfile::TempDir = scratch_root(case_id);
    let case_dir: &Path = scratch.path();
    // What: read the case input kind and expected record.
    // Why:  the kind decides which command words and files to prepare.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const { kind, arguments: args = [], program } = testCase.input;
    // ```
    let input: &Value = &test_case["input"];
    let expected: &Value = &test_case["expected"];
    let kind: &str = input["kind"].as_str().expect("case input kind is a string");
    // What: build the real wrapper command and prepare the case files.
    // Why:  the wrapper receives the chosen program word and its arguments.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const command = spawnSync(wrapper, words, { env });
    // ```
    let mut command: Command = Command::new(env!("CARGO_BIN_EXE_run_btrfs_host_tests"));
    command.current_dir(case_dir);
    command.env("HOME", case_dir);
    command.env("XDG_RUNTIME_DIR", case_dir);
    command.env_remove("DBUS_SESSION_BUS_ADDRESS");
    let calls_path: PathBuf = case_dir.join("calls.jsonl");
    // What: map each input kind to the words handed to the wrapper.
    // Why:  usage, missing and non-executable cases exercise their rejection paths.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // switch (kind) { case 'usage-no-arguments': break; ... }
    // ```
    match kind {
        "usage-no-arguments" => {}
        "usage-empty-program" => {
            command.arg("");
        }
        "missing-program" => {
            command.arg(input["program"].as_str().expect("missing program word"));
        }
        "not-executable" => {
            // What: create a mode-644 file the wrapper cannot execute.
            // Why:  the failed start must report Node's EACCES sentence.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const file = join(caseDir, 'not-executable'); writeFileSync(file, '...'); chmodSync(file, 0o644); args = [file];
            // ```
            let file: PathBuf = case_dir.join("not-executable");
            fs::write(file.as_path(), "#!/bin/sh\nexit 0\n")
                .expect("the non-executable fixture is written");
            fs::set_permissions(file.as_path(), fs::Permissions::from_mode(0o644))
                .expect("the fixture mode is set");
            command.arg(file.to_string_lossy().into_owned());
        }
        "stand-in" => {
            // What: write this case's scenario file and point the stand-in at it.
            // Why:  the native helper replays the captured stream steps.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const scenarioPath = join(caseDir, 'scenario.json'); writeFileSync(scenarioPath, JSON.stringify(input.scenario));
            // ```
            let scenario_path: PathBuf = case_dir.join("scenario.json");
            let scenario_text: String = serde_json::to_string(&input["scenario"])
                .expect("the captured scenario serializes");
            fs::write(scenario_path.as_path(), scenario_text)
                .expect("the case scenario file is written");
            command.env(
                "BTRFS_HOST_COMMAND_STAND_IN_SCENARIO",
                scenario_path.as_os_str(),
            );
            command.env("BTRFS_HOST_COMMAND_STAND_IN_CALLS", calls_path.as_os_str());
            // What: hand the wrapper the native stand-in path and captured words.
            // Why:  the wrapper forwards every following word unchanged.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // args = [env.CARGO_BIN_EXE_btrfs_host_command_stand_in, ...stringList(input.arguments)];
            // ```
            command.arg(env!("CARGO_BIN_EXE_btrfs_host_command_stand_in"));
            for word in string_list(&input["arguments"]) {
                command.arg(word);
            }
        }
        other => panic!("unknown case input kind {other}"),
    }
    // What: run the wrapper and capture both streams as raw bytes.
    // Why:  byte equality checks text, invalid UTF-8 and rejection sentences.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const ran = spawnSync(wrapper, words);
    // ```
    let ran: Output = command.output().expect("the wrapper binary starts");
    // What: read the wrapper status and compare it with the captured status.
    // Why:  a signal-ended wrapper would report no code here.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(ran.status).toBe(expected.status);
    // ```
    let status: i64 = i64::from(ran.status.code().unwrap_or(-1));
    assert_eq!(
        status,
        expected["status"]
            .as_i64()
            .expect("expected status is a number"),
        "case {case_id} status"
    );
    // What: expand the expected output bytes for both streams.
    // Why:  the comparison is byte for byte rather than decoded text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(ran.stdout).toEqual(expectedStdout);
    // ```
    let expected_stdout: Vec<u8> = expected_bytes(expected, "stdout");
    let mut expected_stderr: Vec<u8> = expected_bytes(expected, "stderr");
    // What: replace this case folder's absolute path in expected stderr for the not-executable case.
    // Why:  the corpus records the disposable path as `<case-root>`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (kind === 'not-executable') expectedStderr = expectedStderr.replaceAll(caseDir, '<case-root>');
    // ```
    if kind == "not-executable" {
        let case_text: String = case_dir.to_string_lossy().into_owned();
        let expected_text: String =
            String::from_utf8(expected_stderr).expect("the not-executable expectation is UTF-8");
        expected_stderr = expected_text
            .replace(case_text.as_str(), "<case-root>")
            .into_bytes();
    }
    // What: compare the actual standard error bytes after the same path normalization.
    // Why:  both sides carry the same placeholder for the disposable folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const actualStderr = kind === 'not-executable' ? ran.stderr.replaceAll(caseDir, '<case-root>') : ran.stderr;
    // ```
    let actual_stderr: Vec<u8> = if kind == "not-executable" {
        let case_text: String = case_dir.to_string_lossy().into_owned();
        let actual_text: String = String::from_utf8_lossy(ran.stderr.as_slice()).into_owned();
        actual_text
            .replace(case_text.as_str(), "<case-root>")
            .into_bytes()
    } else {
        ran.stderr.clone()
    };
    assert_eq!(
        ran.stdout, expected_stdout,
        "case {case_id} standard output"
    );
    assert_eq!(
        actual_stderr, expected_stderr,
        "case {case_id} standard error"
    );
    // What: compare the recorded stand-in argument words when the expected record names them.
    // Why:  the wrapper must pass the chosen program and every word unchanged.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (expected.calls) expect(readCalls()).toEqual(expected.calls);
    // ```
    if let Some(expected_calls) = expected.get("calls") {
        let calls_text: String = fs::read_to_string(calls_path.as_path()).unwrap_or_default();
        let recorded: Vec<Value> = calls_text
            .lines()
            .filter(|line| return !line.is_empty())
            .map(|line| return serde_json::from_str(line).expect("a call record is JSON"))
            .collect();
        assert_eq!(
            Value::from(recorded),
            expected_calls.clone(),
            "case {case_id} calls"
        );
    }
}

/// Replay every captured case.
///
/// What:
///  loops over the corpus and checks each case;
///  the sibling separate tests per id would miss a newly added case.
/// Why:
///  the committed corpus is the durable oracle for the Rust port.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const testCase of document.cases) checkCase(testCase.id);
/// ```
#[test]
fn captured_btrfs_host_command_cases_match() {
    // What: read every case id in corpus order.
    // Why:  each id names one captured behavior or rejection path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const testCase of cases) checkCase(testCase.id);
    // ```
    let document: Value = cases_document();
    let cases: &Vec<Value> = document["cases"]
        .as_array()
        .expect("the corpus holds a cases array");
    assert!(!cases.is_empty(), "the corpus holds at least one case");
    for test_case in cases {
        let case_id: &str = test_case["id"].as_str().expect("case id is a string");
        check_case(case_id);
    }
}

/// Check the first TypeScript unit test term by name.
///
/// What:
///  replays the captured summary case of the TypeScript unit test;
///  the sibling relying on the loop alone would hide the mapped test name.
/// Why:
///  the TypeScript test name and its Rust replacement must stay visible.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('prints the distinct controls that did not run and their count after the program\'s own output', ...)
/// ```
#[test]
fn prints_the_distinct_controls_that_did_not_run_and_their_count_after_the_programs_own_output() {
    // What: replay the captured summary case.
    // Why:  this Rust test replaces the named TypeScript term.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // runWrapperOver({ source: '...' });
    // ```
    check_case("unit-test/prints-distinct-controls-after-program-output");
}

/// Check the second TypeScript unit test term by name.
///
/// What:
///  replays the captured child status case of the TypeScript unit test;
///  the sibling relying on the loop alone would hide the mapped test name.
/// Why:
///  the TypeScript test name and its Rust replacement must stay visible.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('answers the status the program exited with', ...)
/// ```
#[test]
fn answers_the_status_the_program_exited_with() {
    // What: replay the captured nonzero status case.
    // Why:  this Rust test replaces the named TypeScript term.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(runWrapperOver({ source: 'process.exitCode = 3' }).status).toBe(3);
    // ```
    check_case("unit-test/answers-the-child-status");
}

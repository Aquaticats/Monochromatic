//! What:
//!  Replays all captured fuzz controls executable cases through the compiled binary.
//! Why:
//!  Real process stdout,
//!  stderr,
//!  exit status,
//!  evidence files,
//!  cargo invocations and scratch cleanup must match the TypeScript capture.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // for (const testCase of fixture.cases) compare(runBinary(testCase), testCase.expected);
//! ```

/// What:
///  Process start and artifact readers for the compiled binary.
/// Why:
///  The replay compares real streams and files with the capture.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as binaryRun from './fuzz_controls_executable_binary_run';
/// ```
use crate::fuzz_controls_executable_binary_run::{
    ExecutableProcess,
    find_evidence_directory,
    read_evidence_files,
    read_invocations,
    scratch_entries,
};
/// What:
///  Repository materialization,
///  overrides,
///  cargo stand-in setup and binary copying.
/// Why:
///  Every case needs one fresh isolated repository and working directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as fixtureRepository from './fuzz_controls_executable_fixture_repository';
/// ```
use crate::fuzz_controls_executable_fixture_repository::{
    apply_module_edits,
    apply_overrides,
    copy_executable,
    install_cargo,
    materialize_repository,
    module_edits_from_case,
    repository_files,
};
/// What:
///  Fixture readers and normalization helpers.
/// Why:
///  Each case's expected JSON fields and disposable root replacements come from the shared support.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as support from './fuzz_controls_executable_support';
/// ```
use crate::fuzz_controls_executable_support::{
    NormalizationPaths,
    array,
    boolean,
    disposable,
    field,
    fixture,
    normalize_text,
    string,
};
use git_policy_cli_container_tests::fuzz_controls_plant_table::plants;
/// What:
///  `plants` is the ordered planted table whose names the success case must cover.
/// Why:
///  The named-controls test checks every row against captured output and invocations.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { plants } from '../src/fuzz_controls_plant_table.rs';
/// ```
/// What:
///  `CRATE_ENTRIES` is the table the record was made with.
/// Why:
///  The missing-inputs case counts against it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CRATE_ENTRIES } from './fuzz-options-snapshot';
/// ```
use git_policy_cli_container_tests::fuzz_options_snapshot::CRATE_ENTRIES;
/// What:
///  `Value` is the parsed fixture and nested expected records.
/// Why:
///  The replay reads expected fields by name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Value = unknown;
/// ```
use serde_json::Value;
/// What:
///  `fs` creates fixture directories and sets runtime permissions.
/// Why:
///  Each process runs with an owner-only runtime directory and disposable folders.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { chmodSync, mkdirSync } from 'node:fs';
/// ```
use std::fs;
/// What:
///  `PermissionsExt` sets the runtime folder to mode 0700.
///  Its sibling `fs::Permissions` alone lacks numeric mode creation.
/// Why:
///  The fixture runtime directory stays private like the capture's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// chmodSync(runtime, 0o700);
/// ```
use std::os::unix::fs::PermissionsExt;

/// What:
///  The recorded refusal with its count of entries reduced by those of every recorded crate but the wrapper.
///  `&str` borrows the record's sentence;
///  `String` is the new one.
/// Why:
///  A repository with no manifest names no dependency,
///  so only the wrapper's entries are counted missing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function withoutTheEntriesOfUnnamedCrates(recorded: string): string
/// ```
fn without_the_entries_of_unnamed_crates(recorded: &str) -> String {
    // What: `skip(1)` leaves out the wrapper's row; `map` takes each row's length and `sum` adds them.
    // Why:  Those are the entries the empty repository no longer asks for.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const unnamed = rows.slice(1).reduce((total, row) => total + row.names.length, 0);
    // ```
    let unnamed: usize = CRATE_ENTRIES
        .iter()
        .skip(1)
        .map(|row| return row.names.len())
        .sum();
    // What: `split_whitespace` cuts at spaces; `filter_map` keeps the words that parse as a number.
    // Why:  The count is the only number in the sentence.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const count = Number(recorded.split(/\s+/).find((word) => /^\d+$/.test(word)));
    // ```
    let count: usize = recorded
        .split_whitespace()
        .filter_map(|word| return word.parse::<usize>().ok())
        .next()
        .expect("the record states a count");
    return recorded.replacen(&count.to_string(), &(count - unnamed).to_string(), 1);
}

/// What:
///  `strings` maps one JSON string array to owned argument words.
/// Why:
///  Captured `arguments` arrays become process arguments.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// value.map((item) => String(item));
/// ```
fn strings(value: &Value) -> Vec<String> {
    // What: `words` collects each array item as owned text.
    // Why:  The process command accepts one owned slice.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const words: string[] = [];
    // ```
    let mut words: Vec<String> = Vec::<String>::new();
    for item in array(value) {
        words.push(String::from(string(item)));
    }
    return words;
}

/// What:
///  `check_case` runs one captured case and compares every expected field.
/// Why:
///  All eleven cases share the same isolated fixture and normalization rules.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function checkCase(testCase): void { ... }
/// ```
fn check_case(case_value: &Value) {
    // What: `case_id` names this case in failure messages and its disposable folder.
    // Why:  Each replay failure should point at one captured case.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const caseId = testCase.id;
    // ```
    let case_id: &str = string(field(case_value, "id"));
    // What: `root` owns every disposable folder for this case.
    // Why:  Dropping it removes the repository and working tree after the assertions.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const root = await mkdtemp(...);
    // ```
    let root = disposable(&format!("{case_id}-"));
    // What: Name the source repository and working directory as separate sibling folders.
    // Why:  The fixture proves source resolution and evidence location are independent.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const repository = join(root, 'repository');
    // const workingDirectory = join(root, 'working');
    // ```
    let repository = root.path().join("repository");
    let working_directory = root.path().join("working");
    // What: Name the isolated home, runtime, temporary and program folders.
    // Why:  The child runs with only these fixture paths in its environment.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const home = join(root, 'home'); const runtime = join(root, 'runtime');
    // const temporary = join(root, 'tmp'); const programDirectory = join(root, 'bin');
    // ```
    let home = root.path().join("home");
    let runtime_directory = root.path().join("runtime");
    let temporary_directory = root.path().join("tmp");
    let program_directory = root.path().join("bin");
    for directory in [
        working_directory.as_path(),
        home.as_path(),
        runtime_directory.as_path(),
        temporary_directory.as_path(),
        program_directory.as_path(),
    ] {
        // What: Create each disposable directory.
        // Why:  The child cwd and environment paths must exist before start.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // mkdirSync(directory, { recursive: true });
        // ```
        if let Err(error) = fs::create_dir_all(directory) {
            panic!(
                "{case_id}: create fixture directory {}: {error}",
                directory.display()
            );
        }
    }
    // What: Make the runtime directory owner-only.
    // Why:  The captured environment kept XDG_RUNTIME_DIR private.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // chmodSync(runtime, 0o700);
    // ```
    if let Err(error) = fs::set_permissions(
        runtime_directory.as_path(),
        fs::Permissions::from_mode(0o700),
    ) {
        panic!("{case_id}: make runtime directory private: {error}");
    }
    // What: `sources_only` selects the minimal repository for the copy-refusal case.
    // Why:  The missing-inputs case must lack every copied entry.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const sourcesOnly = testCase.sourcesOnly === true;
    // ```
    let sources_only: bool = match case_value.get("sourcesOnly") {
        Some(value) => boolean(value),
        None => false,
    };
    materialize_repository(repository.as_path(), sources_only);
    apply_overrides(repository.as_path(), array(field(case_value, "overrides")));
    apply_module_edits(repository.as_path(), module_edits_from_case(case_value));
    // What: `cargo_present` decides whether the inert cargo link is installed.
    // Why:  The start-failure case leaves PATH without cargo.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const cargoPresent = testCase.cargoPresent !== false;
    // ```
    let cargo_present: bool = match case_value.get("cargoPresent") {
        Some(value) => boolean(value),
        None => true,
    };
    install_cargo(
        program_directory.as_path(),
        field(case_value, "outcomes"),
        cargo_present,
    );
    // What: `executable` is the compiled binary copied into the fixture repository.
    // Why:  The process resolves its source repository from this path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const executable = copyExecutable(repository);
    // ```
    let executable = copy_executable(repository.as_path());
    // What: Snapshot the fixture repository files before running a plant.
    // Why:  Every plant must restore its module and add no repository file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const before = repositoryFiles(repository);
    // ```
    let before: Vec<(String, Vec<u8>)> = repository_files(repository.as_path());
    // What: Build the isolated process description for this case.
    // Why:  The binary runs with fixture cwd and only fixture environment paths.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const process = new ExecutableProcess(...);
    // ```
    let process = ExecutableProcess {
        executable,
        working_directory: working_directory.clone(),
        program_directory: program_directory.clone(),
        home,
        runtime_directory,
        temporary_directory,
    };
    // What: Run the executable with the captured argument words.
    // Why:  This is the real process contract the fixture replays.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const output = runExecutable(process, arguments);
    // ```
    let output = process.run(strings(field(case_value, "arguments")).as_slice());
    // What: Locate the retained evidence folder under the fixture working directory.
    // Why:  Output and evidence content normalize its disposable path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const evidence = findEvidenceDirectory(workingDirectory);
    // ```
    let evidence = find_evidence_directory(working_directory.as_path());
    // What: `paths` maps the disposable roots to their captured placeholders.
    // Why:  Both runs and two captures differ only in temporary path names.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const paths = { repository, workingDirectory, evidence };
    // ```
    let paths = NormalizationPaths {
        repository: repository.as_path(),
        working_directory: working_directory.as_path(),
        evidence: evidence.as_deref(),
    };
    let expected: &Value = field(case_value, "expected");
    // What: Compare the process exit status with the capture.
    // Why:  Success ends zero and every refusal ends one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // assert.equal(output.status, expected.status);
    // ```
    let actual_status: Option<i64> = output.status.code().map(i64::from);
    assert_eq!(
        actual_status,
        field(expected, "status").as_i64(),
        "{case_id}: exit status; stdout={:?} stderr={:?}",
        String::from_utf8_lossy(output.stdout.as_slice()),
        String::from_utf8_lossy(output.stderr.as_slice())
    );
    // What: Normalize and compare standard output.
    // Why:  Baseline, plant observation and evidence lines must match byte for byte.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // assert.equal(normalize(stdout), expected.stdout);
    // ```
    let stdout_text = String::from_utf8_lossy(output.stdout.as_slice()).into_owned();
    assert_eq!(
        normalize_text(stdout_text.as_str(), &paths),
        string(field(expected, "stdout")),
        "{case_id}: stdout"
    );
    // What: Normalize and compare standard error with its captured refusal line.
    // Why:  Every refusal prints one `Name: message` line on stderr.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // assert.equal(normalize(stderr).replace(/\n$/, ''), expected.stderr);
    // ```
    let stderr_text = String::from_utf8_lossy(output.stderr.as_slice()).into_owned();
    let recorded_stderr: &str = string(field(expected, "stderr"));
    // What: An empty repository has no manifest, so the run knows the wrapper only.
    // Why:  The record also counted the entries of the crates then listed by hand.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (caseId === 'copy-inputs-missing') stderr = stderr.replace(String(count), String(count - unnamed));
    // ```
    let expected_stderr: String = if case_id == "copy-inputs-missing" {
        without_the_entries_of_unnamed_crates(recorded_stderr)
    } else {
        recorded_stderr.to_owned()
    };
    let expected_stderr_text: String = if expected_stderr.is_empty() {
        String::new()
    } else {
        format!("{expected_stderr}\n")
    };
    assert_eq!(
        normalize_text(stderr_text.as_str(), &paths),
        expected_stderr_text,
        "{case_id}: stderr"
    );
    // What: Check the expected error record agrees with the captured refusal line.
    // Why:  The fixture keeps both names and the one printed sentence consistent.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (expected.error !== null) assert.equal(expected.stderr, `${expected.error.name}: ${expected.error.message}`);
    // ```
    let expected_error: &Value = field(expected, "error");
    if expected_error.is_null() {
        assert!(
            expected_stderr.is_empty(),
            "{case_id}: successful case has no stderr line"
        );
    } else {
        // What: `error_name` and `error_message` are the captured refusal fields.
        // Why:  Their joined line must equal the expected stderr line.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const name = expected.error.name; const message = expected.error.message;
        // ```
        let error_name: &str = string(field(expected_error, "name"));
        let error_message: &str = string(field(expected_error, "message"));
        assert_eq!(
            recorded_stderr.to_string(),
            format!("{error_name}: {error_message}"),
            "{case_id}: error record agrees with stderr"
        );
    }
    // What: Compare every evidence file name and normalized content.
    // Why:  baseline.log, planted logs and results.json are durable artifacts.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // assert.deepEqual(readEvidenceFiles(evidence), expected.evidenceFiles);
    // ```
    assert!(
        evidence.is_some(),
        "{case_id}: retained evidence folder exists"
    );
    assert_eq!(
        read_evidence_files(evidence.as_deref(), &paths),
        crate::captured_results_at_current_locations::with_current_locations(field(
            expected,
            "evidenceFiles"
        )),
        "{case_id}: evidence files"
    );
    // What: Compare every recorded cargo invocation after path normalization.
    // Why:  Arguments, cwd, CARGO_TARGET_DIR and copied inputs are part of the contract.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // assert.deepEqual(readInvocations(programDirectory), expected.invocations);
    // ```
    assert_eq!(
        read_invocations(program_directory.as_path(), &paths),
        *field(expected, "invocations"),
        "{case_id}: invocations"
    );
    // What: Compare the scratch folder entries left after the run.
    // Why:  The disposable copy root must be removed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // assert.deepEqual(readScratchEntries(repository), expected.scratchEntries);
    // ```
    let entries: Vec<Value> = scratch_entries(repository.as_path())
        .into_iter()
        .map(Value::from)
        .collect();
    assert_eq!(
        Value::Array(entries),
        *field(expected, "scratchEntries"),
        "{case_id}: scratch entries"
    );
    // What: Compare the fixture repository files after the run with the before snapshot.
    // Why:  Every planted module must be restored and no repository file may remain changed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // assert.deepEqual(repositoryFiles(repository), before);
    // ```
    assert_eq!(
        repository_files(repository.as_path()),
        before,
        "{case_id}: fixture repository files stay restored"
    );
}

/// What:
///  `fuzz_controls_executable_cases_match_the_capture` replays every captured process case.
/// Why:
///  The binary must keep the exact stdout,
///  stderr,
///  statuses,
///  evidence and invocation contract.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const testCase of fixture.cases) checkCase(testCase);
/// ```
#[test]
fn fuzz_controls_executable_cases_match_the_capture() {
    let fixture_value: Value = fixture();
    let cases: &[Value] = array(field(&fixture_value, "cases"));
    assert!(!cases.is_empty(), "fixture holds executable cases");
    for case_value in cases {
        check_case(case_value);
    }
}

/// What:
///  `fuzz_controls_executable_covers_every_named_plant` checks every planted table row appears in the success capture.
/// Why:
///  The CLI invocation proof must name every defect and its evidence log.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// assert.equal(case.invocations.length, plants.length + 1);
/// for (const plant of plants) assert.ok(case.stdout.includes(plant.name));
/// ```
#[test]
fn fuzz_controls_executable_covers_every_named_plant() {
    let fixture_value: Value = fixture();
    let cases: &[Value] = array(field(&fixture_value, "cases"));
    let mut found: Option<&Value> = None;
    for case_value in cases {
        if case_value.get("id").and_then(Value::as_str) == Some("all-named-controls-noticed") {
            found = Some(case_value);
            break;
        }
    }
    let case_value: &Value = match found {
        Some(value) => value,
        None => panic!("fixture has all-named-controls-noticed case"),
    };
    let expected: &Value = field(case_value, "expected");
    assert_eq!(field(expected, "status").as_i64(), Some(0));
    let table = plants();
    assert_eq!(
        array(field(expected, "invocations")).len(),
        table.len() + 1,
        "one baseline plus one invocation per named plant"
    );
    let stdout_text: &str = string(field(expected, "stdout"));
    let mut planted_lines: usize = 0;
    for line in stdout_text.lines() {
        if line.starts_with("Planted defect \"") {
            planted_lines += 1;
        }
    }
    assert_eq!(
        planted_lines,
        table.len(),
        "one stdout line per named plant"
    );
    for plant in &table {
        let needle: String = format!("Planted defect \"{}\": noticed by ", plant.name);
        assert!(
            stdout_text.contains(needle.as_str()),
            "stdout names plant {}",
            plant.name
        );
    }
    let evidence_files = match field(expected, "evidenceFiles").as_object() {
        Some(files) => files,
        None => panic!("evidenceFiles is an object"),
    };
    assert!(evidence_files.contains_key("results.json"));
    for index in 0..table.len() {
        let log_name: String = format!("planted-{index}.log");
        assert!(
            evidence_files.contains_key(log_name.as_str()),
            "evidence holds {log_name}"
        );
    }
}

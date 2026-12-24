//! What:
//!  Corpus replay controls for the ported Sanoid snapshot schedule guest driver.
//! Why:
//!  Every committed TypeScript reference case is replayed through the reusable
//!  module and compared with the captured record.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! for (const c of cases) expect(actual).toEqual(c.expected);
//! ```

// Share the corpus readers and disposable case builders.
mod guest_snapshot_schedule_support;

/// Include the option and backend term controls.
/// What:
///     The sibling case module tests the pure option scan terms;
///     the parent binary owns the support module.
/// Why:
///     One test binary avoids dead-code warnings in shared support.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // option term tests
/// ```
#[path = "guest_snapshot_schedule_cases/option_terms.rs"]
mod option_terms_cases;

/// Include the create CLI caller controls.
/// What:
///     The sibling case module drives the built executable through create;
///     the parent binary owns the support module.
/// Why:
///     Create listing rejection and recipe ordering are separate terms.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // create CLI caller tests
/// ```
#[path = "guest_snapshot_schedule_cases/cli_create.rs"]
mod cli_create_cases;

/// Include the raw option and arm CLI caller controls.
/// What:
///     The sibling case module drives raw words and the arm output;
///     the parent binary owns the support module.
/// Why:
///     Legacy option scan and arm judgement are separate CLI terms.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // option and arm CLI caller tests
/// ```
#[path = "guest_snapshot_schedule_cases/cli_option.rs"]
mod cli_option_cases;

/// Include the backend refusal and environment fallback CLI controls.
/// What:
///     The sibling case module drives backend and step refusals;
///     the parent binary owns the support module.
/// Why:
///     Those refusals and defaults are separate CLI terms.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // refusal and fallback CLI caller tests
/// ```
#[path = "guest_snapshot_schedule_cases/cli_refusal.rs"]
mod cli_refusal_cases;

/// Import the shared supervisor-backed runner.
/// What:
///     `SupervisorProgramRunner::with_environment` runs commands with one disposable environment;
///     the sibling recording runner answers scripted outputs in unit tests.
/// Why:
///     Corpus cases reach only the case's native stand-in links.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // spawn with the case environment
/// ```
use git_policy_cli_container_tests::guest_execution_program_runner::SupervisorProgramRunner;
/// Import the library driver entry and environment record.
/// What:
///     `run_check_guest_snapshot_schedule` runs one corpus case,
///     `CheckGuestSnapshotScheduleEnvironment` carries provider lookup values,
///     and `default_check_guest_snapshot_schedule_log_directory` names the default log folder;
///     the sibling executable calls the same entry.
/// Why:
///     Corpus cases drive the reusable module directly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await import('./e2e/sanoid-coverage-guest.ts');
/// ```
use git_policy_cli_e2e::check_guest_snapshot_schedule_environment::CheckGuestSnapshotScheduleEnvironment;
use git_policy_cli_e2e::check_guest_snapshot_schedule_options::default_check_guest_snapshot_schedule_log_directory;
use git_policy_cli_e2e::check_guest_snapshot_schedule_run::run_check_guest_snapshot_schedule;
use guest_snapshot_schedule_support as support;
/// Import JSON,
/// filesystem,
/// I/O and path types.
/// What:
///     `Value` holds fixture records,
///     `fs` reads copied snapshot files,
///     `Write` writes the failure line into captured stderr,
///     `PermissionsExt` checks copied folder modes,
///     and `Path`/`PathBuf` join case paths;
///     the sibling `Stdio` configures pipes only.
/// Why:
///     The test creates disposable cases and compares their records.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readFileSync, writeFileSync } from 'node:fs';
/// import { join } from 'node:path';
/// ```
use serde_json::Value;
use std::fs;
use std::io::Write;
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  Run one reference case through the reusable driver module and compare its
///  whole record with the committed corpus answer.
/// Why:
///  The corpus is the durable TypeScript oracle for the driver behavior.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const actual = await runCase(c);
/// expect(actual).toEqual(c.expected);
/// ```
fn replay_reference_case(test_case: &Value) {
    // What: `name` identifies the case in failure messages.
    // Why: A mismatch must name the fixture row.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const name = c.name;
    // ```
    let name: &str = support::field(test_case, "name");
    let input: &Value = &test_case["input"];
    let scratch: tempfile::TempDir = support::fresh_case("guest-snapshot-schedule-");
    let case_directory: &Path = scratch.path();
    support::prepare_case_directories(case_directory);
    // What: `pre_stale` says whether an old snapshot folder and stale file
    // stand before the driver runs.
    // Why: The build step must replace that folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const preStale = Boolean(input.preStale);
    // ```
    let pre_stale: bool = input["preStale"].as_bool() == Some(true);
    if pre_stale {
        let logs_directory: PathBuf = case_directory.join("logs");
        let snapshot_directory: PathBuf = logs_directory.join("snapshot");
        support::make_owner_only_directory(snapshot_directory.as_path());
        support::make_owner_only_directory(logs_directory.as_path());
        fs::write(snapshot_directory.join("stale.txt"), b"stale\n")
            .expect("the stale snapshot file is written");
    }
    // What: `provider_record` writes the optional virtual provider record.
    // Why: A local-beam-gcloud guest's hostname depends on that record.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (input.providerRecord) writeProviderRecord(input.providerRecord);
    // ```
    if !input["providerRecord"].is_null() {
        let record: &Value = &input["providerRecord"];
        let record_name: &str = support::field(record, "name");
        let record_text: &str = support::field(record, "text");
        let records_directory: PathBuf = case_directory.join("provider-records");
        fs::create_dir_all(records_directory.as_path())
            .expect("the provider records folder exists");
        fs::write(
            records_directory.join(format!("{record_name}.json")),
            record_text,
        )
        .expect("the provider record is written");
    }
    support::write_stand_in_config(case_directory, &input["answers"]);
    // What: `raw_argv` is the fixture argument list before placeholder
    // replacement.
    // Why: Each word may name the disposable case folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const rawArgv = input.argv;
    // ```
    let raw_argv: Vec<String> = support::string_list(&input["argv"]);
    // What: `argv` owns the materialized argument words.
    // Why: The driver runs with real disposable log paths.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const argv = rawArgv.map((word) => materialize(word));
    // ```
    let mut argv: Vec<String> = Vec::new();
    for word in &raw_argv {
        argv.push(support::materialize_path_text(
            word.as_str(),
            case_directory,
        ));
    }
    // What: `env_word` and `provider_override` hold the two fixture environment
    // values after placeholder replacement.
    // Why: The run takes its environment as a typed record rather than process
    // state.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const envWord = input.env.MVM_BACKEND;
    // const providerOverride = materialize(input.env.MVM_PROVIDER_RECORDS_DIR);
    // ```
    let mut env_word: Option<String> = None;
    let mut provider_override: Option<String> = None;
    if let Some(environment_members) = input["env"].as_object() {
        for (key, value) in environment_members {
            let text: &str = value.as_str().expect("environment value is a string");
            let materialized: String = support::materialize_path_text(text, case_directory);
            if key == "MVM_BACKEND" {
                env_word = Some(materialized);
            } else if key == "MVM_PROVIDER_RECORDS_DIR" {
                provider_override = Some(materialized);
            } else {
                panic!("{name}: unknown fixture environment variable {key}");
            }
        }
    }
    // What: `cli_package_directory` is the wrapper TS package folder inside
    // this disposable case.
    // Why: The default log folder resolves below its `target` folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const cliPackageDirectory = join(caseDir, 'repo/package/git-policy/cli');
    // ```
    let cli_package_directory: PathBuf = case_directory
        .join("repo")
        .join("package")
        .join("git-policy")
        .join("cli");
    // What: `default_log_directory` is the driver's default folder for this
    // case.
    // Why: Normalization replaces that path with `<default-log-dir>`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const defaultLogDir = defaultLogDirectory();
    // ```
    let default_log_directory: String =
        default_check_guest_snapshot_schedule_log_directory(cli_package_directory.as_path());
    // What: `package_root` is the tiny tree holding every snapshot entry and
    // the sample fixture bytes.
    // Why: Snapshot copying reads these entries without touching the real
    // checkout.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const packageRoot = tinyPackageRoot(caseDir);
    // ```
    let package_root: PathBuf = support::tiny_package_root(case_directory);
    // What: `environment` holds the disposable home and provider override.
    // Why: Virtual provider records are read below the disposable home or
    // override.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const environment = { home: join(caseDir, 'home'), providerRecordsOverride: providerOverride };
    // ```
    let environment: CheckGuestSnapshotScheduleEnvironment =
        CheckGuestSnapshotScheduleEnvironment::with_values(
            case_directory.join("home"),
            provider_override,
        );
    // What: `runner` starts the native stand-ins with the case environment.
    // Why: Every step command reaches only the case's stand-in links.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // // spawn uses the case environment
    // ```
    let mut runner: SupervisorProgramRunner =
        SupervisorProgramRunner::with_environment(support::case_environment(case_directory));
    // What: `stdout` and `stderr` capture the driver's lines.
    // Why: The corpus compares both streams.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const stdout = []; const stderr = [];
    // ```
    let mut stdout: Vec<u8> = Vec::new();
    let mut stderr: Vec<u8> = Vec::new();
    // What: Run the driver on this case.
    // Why: This is the ported TypeScript top-level module behavior.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await run(argv);
    // ```
    let outcome = run_check_guest_snapshot_schedule(
        argv.as_slice(),
        env_word.as_deref(),
        cli_package_directory.as_path(),
        package_root.as_path(),
        &environment,
        &mut runner,
        &mut stdout,
        &mut stderr,
    );
    // What: `exit_status` is zero for success and one for a refusal.
    // Why: The TypeScript module's uncaught failure exits with status one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // process.exitCode = 1;
    // ```
    let exit_status: i32 = match &outcome {
        Ok(()) => 0,
        Err(failure) => {
            writeln!(&mut stderr, "{failure}").expect("the failure line is written");
            1
        }
    };
    // What: `stdout_text` and `stderr_text` normalize disposable paths.
    // Why: The corpus stores placeholders rather than case paths.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // normalize(Buffer.concat(stdout).toString('utf8'));
    // ```
    let stdout_text: String = support::normalize_text(
        String::from_utf8_lossy(stdout.as_slice()).as_ref(),
        case_directory,
        default_log_directory.as_str(),
    );
    let stderr_text: String = support::normalize_text(
        String::from_utf8_lossy(stderr.as_slice()).as_ref(),
        case_directory,
        default_log_directory.as_str(),
    );
    // What: `calls` are the normalized stand-in invocations in order.
    // Why: The corpus pins command ordering and complete argument arrays.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const calls = readCalls();
    // ```
    let calls: Value = support::read_calls(case_directory, default_log_directory.as_str());
    // What: `uses_default_log_directory` chooses which folder record to compare.
    // Why: One case runs with the default log folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const usesDefault = Boolean(input.defaultLogDirectory);
    // ```
    let uses_default_log_directory: bool = input["defaultLogDirectory"].as_bool() == Some(true);
    // What: `logs_record` compares the log folder's existence and mode.
    // Why: The corpus records whether and how the folder was created.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const logDirectory = fileRecord(usesDefault ? defaultLogDir : join(caseDir, 'logs'));
    // ```
    let logs_record: Value = if uses_default_log_directory {
        support::file_record(
            Path::new(default_log_directory.as_str()),
            "<default-log-dir>",
        )
    } else {
        support::file_record(case_directory.join("logs").as_path(), "<case>/logs")
    };
    // What: `files` lists every log file except the snapshot tree.
    // Why: The corpus pins log names, modes and contents.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const files = listLogFiles(join(caseDir, 'logs'));
    // ```
    let files: Value = support::list_log_files(case_directory.join("logs").as_path());
    // What: `snapshot_directory` is the replaced snapshot folder.
    // Why: The build step removes a stale entry and copies the tiny package.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const snapshot = join(caseDir, 'logs/snapshot');
    // ```
    let snapshot_directory: PathBuf = case_directory.join("logs").join("snapshot");
    let snapshot_exists: bool = snapshot_directory.exists();
    if snapshot_exists {
        // What: Read the copied manifest and library bytes back.
        // Why: The sample fixtures must survive snapshot materialization
        // unchanged.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // expect(readFileSync(snapshot + '/package/git-policy/cli/Cargo.toml', 'utf8')).toBe(SAMPLE_MANIFEST);
        // ```
        let copied_manifest: String = fs::read_to_string(
            snapshot_directory
                .join("package")
                .join("git-policy")
                .join("cli")
                .join("Cargo.toml"),
        )
        .expect("the copied sample manifest is readable");
        assert_eq!(
            copied_manifest,
            support::SAMPLE_MANIFEST,
            "{name} sample manifest"
        );
        let copied_library: String = fs::read_to_string(
            snapshot_directory
                .join("package")
                .join("git-policy")
                .join("cli")
                .join("src")
                .join("lib.rs"),
        )
        .expect("the copied sample library is readable");
        assert_eq!(
            copied_library,
            support::SAMPLE_LIBRARY,
            "{name} sample library"
        );
    }
    // What: `stale_removed` records whether the stale file disappeared on a
    // pre-stale case.
    // Why: The corpus records that check only where a stale file was planted.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const staleRemoved = preStale ? !existsSync(join(snapshot, 'stale.txt')) : null;
    // ```
    let stale_removed: Value = if pre_stale {
        Value::Bool(!snapshot_directory.join("stale.txt").exists())
    } else {
        Value::Null
    };
    // What: `actual` is the complete record compared with the corpus row.
    // Why: Every observable field of the run is pinned.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // ({ exitStatus, stdout, stderr, calls, logDirectory, files, snapshotExists, staleRemoved });
    // ```
    let actual: Value = support::object_of(vec![
        ("exitStatus", Value::from(exit_status)),
        ("stdout", Value::String(stdout_text)),
        ("stderr", Value::String(stderr_text)),
        ("calls", calls),
        ("logDirectory", logs_record),
        ("files", files),
        ("snapshotExists", Value::Bool(snapshot_exists)),
        ("staleRemoved", stale_removed),
    ]);
    // What: `actual_text` is a readable mismatch message.
    // Why: A failing case names every differing field.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const actualText = JSON.stringify(actual, null, 2);
    // ```
    let actual_text: String =
        serde_json::to_string_pretty(&actual).expect("the actual reference record serializes");
    assert_eq!(actual, test_case["expected"], "case {name}\n{actual_text}");
}

/// What:
///  Compare every committed reference case with the replayed driver record.
/// Why:
///  The corpus was captured from the live TypeScript before any Rust edit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const c of cases) expect(actual).toEqual(c.expected);
/// ```
#[test]
fn reference_corpus_cases_match_the_ported_driver_record() {
    // What: `document` is the committed corpus JSON.
    // Why: It is the durable oracle for the driver.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const document = JSON.parse(readFileSync('cases.json', 'utf8'));
    // ```
    let document: Value = support::fixture();
    let case_list: &Vec<Value> = support::cases(&document);
    assert!(!case_list.is_empty(), "the reference corpus holds cases");
    // What: `rejections` counts cases expected to exit nonzero.
    // Why: A corpus with no rejection path would leave errors unproven.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const rejections = cases.filter((c) => c.expected.exitStatus !== 0).length;
    // ```
    let mut rejections: usize = 0;
    for test_case in case_list {
        if test_case["expected"]["exitStatus"].as_i64() != Some(0) {
            rejections = rejections.saturating_add(1);
        }
        replay_reference_case(test_case);
    }
    assert!(rejections > 0, "the corpus includes rejection cases");
}

//! What:
//!  The captured release smoke command-line cases over the native binary.
//! Why:
//!  Command-line misuses,
//!  missing binaries,
//!  route answers and refusals,
//!  the version check,
//!  archive way in and leftover scratch folders are compared with the TypeScript capture.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const recorded = JSON.parse(readFileSync('fixtures/release-smoke-execution/release-smoke-cli.json', 'utf8'));
//! ```

use monochromatic_empty_home as _;

/// What:
///  Declares the shared fixture helper module.
/// Why:
///  The test needs scratch folders,
///  fixture reading,
///  helper symlinks and response files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as support from './support.ts';
/// ```
#[path = "smoke_execution_test_support/mod.rs"]
mod support;

/// Declares the shared root-normalization helper.
#[path = "smoke_execution_test_support/normalize_root.rs"]
mod normalize_root;

/// What:
///  Imports the typed fixture response record for the wrapper stand-in.
///  The sibling raw map would repeat every camelCase answer field.
/// Why:
///  Each CLI case writes one wrapper response file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { goodAnswers } from './stand-in-wrapper-for-release-smoke-tests.ts';
/// ```
use git_policy_cli_container_tests::smoke_execution_fixture_response::RecordedResponse;
/// What:
///  Imports the fixture archive builder for the archive way-in cases.
///  The sibling `tar` shell text would duplicate the builder's staging rules;
///  `create_release_archive` stages real gzip tar archives.
/// Why:
///  The good archive and missing-executable cases use real release archive layouts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { createReleaseArchive } from './release-archive-for-tests.ts';
/// ```
use git_policy_cli_container_tests::smoke_execution_release_archive_builder::{
    ReleaseArchiveEntry,
    create_release_archive,
};
/// What:
///  Imports serde's JSON value for fixture access.
/// Why:
///  One fixture holds every command case.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.parse(text)
/// ```
use serde_json::Value;
/// What:
///  Imports filesystem operations for case folders,
///  response files,
///  raw non-archives and runner temp checks.
///  `DirBuilderExt` is imported below for mode 0700;
///  `fs` reads metadata and directory entries.
/// Why:
///  Each case materializes its captured layout and checks leftovers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdir, readdir, stat, writeFile } from 'node:fs/promises';
/// ```
use std::fs;
/// What:
///  Imports the Unix directory-builder mode extension.
///  The sibling `fs::set_permissions` would alter an existing folder;
///  `DirBuilderExt::mode` creates the runner temp folder owner-only.
/// Why:
///  The captured runner temp folder is mode 0700.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await mkdir(runnerTemp, { recursive: true, mode: 0o700 });
/// ```
use std::os::unix::fs::DirBuilderExt;
/// What:
///  Imports Unix permission reading for the runner temp mode check.
///  The sibling `fs::Permissions` alone does not expose raw mode bits.
/// Why:
///  The fixture records the runner temp folder's octal mode.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// (st.mode & 0o777).toString(8)
/// ```
use std::os::unix::fs::PermissionsExt;
/// What:
///  Imports `Path` and `PathBuf` for case and archive paths.
///  The sibling `&str` cannot join native paths cleanly;
///  `PathBuf` owns built paths.
/// Why:
///  The captured archive name and runner temp path are built per case.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { basename, join } from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};
/// What:
///  Imports the process command builder for the real release smoke binary.
///  The sibling shell would parse words;
///  `Command` passes each argument whole and clears the host environment.
/// Why:
///  The test runs the actual CLI entry over the captured words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawnSync } from 'node:child_process';
/// ```
use std::process::Command;

/// What:
///  `archive_name_of` reads the archive file name from a case's `--archive` argument.
///  `&[String]` borrows the mapped arguments because only the matching path is read.
/// Why:
///  The test stages an archive under the same file name the captured argv names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// basename(argv.find(arg => arg.endsWith('.tar.gz')))
/// ```
fn archive_name_of(argv: &[String]) -> String {
    for argument in argv {
        if argument.contains("<case-root>/dist/") {
            // `file_name` takes the last path component of the marked argument.
            let name = Path::new(argument)
                .file_name()
                .expect("archive argument has a file name")
                .to_string_lossy()
                .into_owned();
            return name;
        }
    }
    // `panic!` names the missing archive argument in a setup case.
    panic!("archive setup case has no archive path in argv");
}

/// What:
///  `wrapper_response` builds the wrapper-mode helper response from the fixture's answers object.
///  `&Value` borrows the answers object because the map is cloned into the response value.
/// Why:
///  Every CLI case supplies its own answer lines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const answers = { ...goodAnswers, ...fixtureAnswers };
/// ```
fn wrapper_response(answers: &Value) -> RecordedResponse {
    // `as_object` checks the answers object shape.
    let mut map = answers.as_object().expect("answers is an object").clone();
    // `insert` selects the wrapper mode in the helper.
    map.insert(String::from("mode"), Value::from("wrapper"));
    // `from_value` parses the typed response from the combined object.
    return serde_json::from_value(Value::Object(map)).expect("wrapper answers deserialize");
}

/// What:
///  `setup_archive_case` materializes the captured archive setup under the case folder.
///  `&str` borrows the setup name and `&Path` the case folder;
///  `&str` borrows the archive name.
/// Why:
///  Good archive,
///  archive without executable and raw non-archive cases start from different files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await createReleaseArchive({ parentFolder: join(caseDir, 'dist'), archiveName, entries });
/// ```
fn setup_archive_case(
    setup_name: &str,
    case_dir: &Path,
    archive_name: &str,
) {
    // `join` names the dist folder holding the archive.
    let dist: PathBuf = case_dir.join("dist");
    // `create_dir_all` makes the dist folder before staging.
    fs::create_dir_all(dist.as_path()).expect("archive dist folder is created");
    // `match` stages the three captured setup shapes.
    match setup_name {
        "good-archive" => {
            // `read` loads the native helper bytes used as the release executable.
            let helper_bytes: Vec<u8> =
                fs::read(support::helper_program().as_path()).expect("native helper is readable");
            // `vec!` stages the executable beside the README.
            let entries: Vec<ReleaseArchiveEntry> = vec![
                ReleaseArchiveEntry::Executable {
                    relative_path: String::from("monochromatic-git-policy-cli"),
                    bytes: helper_bytes,
                },
                ReleaseArchiveEntry::Text {
                    relative_path: String::from("README.md"),
                    text: String::from("# readme\n"),
                },
            ];
            // `create_release_archive` packs the real gzip archive.
            create_release_archive(dist.as_path(), archive_name, entries.as_slice())
                .expect("good fixture archive is created");
        }
        "archive-without-executable" => {
            // `vec!` stages only the README.
            let entries: Vec<ReleaseArchiveEntry> = vec![ReleaseArchiveEntry::Text {
                relative_path: String::from("README.md"),
                text: String::from("# readme\n"),
            }];
            // `create_release_archive` packs the archive without its executable.
            create_release_archive(dist.as_path(), archive_name, entries.as_slice())
                .expect("archive without executable is created");
        }
        "raw-not-archive" => {
            // `join` names the raw file with the release archive's name.
            let raw_path: PathBuf = dist.join(archive_name);
            // `write` stores the captured non-archive bytes.
            fs::write(raw_path.as_path(), b"this is not a gzip archive\n")
                .expect("raw non-archive file is written");
        }
        other => {
            // `panic!` names a setup shape the port does not handle.
            panic!("unknown CLI archive setup {other}");
        }
    }
}

/// What:
///  `runner_temp_entries` lists the runner temp folder's direct entry names sorted.
///  `&Path` borrows the folder because only its entries are read.
/// Why:
///  The capture records that no link or extraction folder remains.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// readdirSync(parent).sort()
/// ```
fn runner_temp_entries(runner_temp: &Path) -> Vec<String> {
    // `read_dir` lists the runner temp folder's entries.
    let entries = fs::read_dir(runner_temp).expect("runner temp folder is readable");
    // `Vec::new` collects the entry names.
    let mut names: Vec<String> = Vec::new();
    for entry in entries {
        // `expect` unwraps the directory entry this test owns.
        let readable = entry.expect("runner temp entry is readable");
        // `push` stores one entry name as text.
        names.push(readable.file_name().to_string_lossy().into_owned());
    }
    // `sort` makes the list order independent of the filesystem.
    names.sort();
    return names;
}

/// What:
///  `captured_cli_cases_match` runs the actual release smoke binary over every
///  captured command case and compares output,
///  exit status and leftover scratch.
/// Why:
///  The command line and its artifacts are the user-facing contract.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const testCase of cases) { ... }
/// ```
#[test]
fn captured_cli_cases_match() {
    // `support::read_fixture` loads the committed CLI fixture.
    let recorded: Value = support::read_fixture("release-smoke-cli.json");
    // `cases` lists every command case.
    let cases: &Vec<Value> = recorded["cases"].as_array().expect("cases are a list");
    for test_case in cases {
        // `as_str` names the case in assertion messages.
        let name: &str = test_case["name"].as_str().expect("case name is a string");
        // `input` holds argv,
        // answers and optional archive setup.
        let input: &Value = &test_case["input"];
        // `expected` holds exit status,
        // output and runner temp state.
        let expected: &Value = &test_case["expected"];
        // `case_root` gives this case one disposable work root.
        let case_root = support::scratch_root(format!("cli-{name}").as_str());
        // `root_path` is this case's normalized `<work-root>`.
        let root_path: PathBuf = case_root.path().to_path_buf();
        // `case_dir` is this case's normalized `<case-root>`.
        let case_dir: PathBuf = root_path.join("cli").join(name);
        // `runner_temp` is the owner-only runner temp folder every case starts with.
        let runner_temp: PathBuf = case_dir.join("runner-temp");
        // `create` makes the runner temp folder with mode 0700.
        fs::DirBuilder::new()
            .recursive(true)
            .mode(0o700)
            .create(runner_temp.as_path())
            .expect("runner temp folder is created");
        // `from_mode` sets exact owner-only bits independent of umask.
        fs::set_permissions(runner_temp.as_path(), fs::Permissions::from_mode(0o700))
            .expect("runner temp mode is set");
        // `wrapper_path` is the shared wrapper path the captured argv names.
        let wrapper_folder: PathBuf = root_path.join("cli").join("bin");
        // `symlink_helper` makes the wrapper path point at the native helper.
        let _wrapper_path: PathBuf =
            support::symlink_helper(wrapper_folder.as_path(), "monochromatic-git-policy-cli");
        // `response_path` holds this case's wrapper answers for the helper.
        let response_path: PathBuf = case_dir.join("wrapper-response.json");
        // `wrapper_response` builds the typed wrapper response.
        let wrapper = wrapper_response(&input["answers"]);
        // `write_response` stores the wrapper answers response file.
        support::write_response(response_path.as_path(), &wrapper);
        // `raw_argv` borrows the captured command words.
        let raw_argv: Vec<String> = support::string_list(&input["argv"]);
        // `setup_name` selects the archive setup when the case names one.
        let setup_name: Option<&str> = input.get("setupName").and_then(Value::as_str);
        if let Some(setup_value) = setup_name {
            // `archive_name` reads the archive file name from the captured argv.
            let archive_name: String = archive_name_of(raw_argv.as_slice());
            // `setup_archive_case` stages the captured archive or raw file.
            setup_archive_case(setup_value, case_dir.as_path(), archive_name.as_str());
        }
        // `root_text` spells this case's root for marker replacement.
        let root_text: String = root_path.to_string_lossy().into_owned();
        // `case_text` spells this case's folder for marker replacement.
        let case_text: String = case_dir.to_string_lossy().into_owned();
        // `mapped_argv` replaces the captured markers with this case's paths.
        let mapped_argv: Vec<String> = raw_argv
            .iter()
            .map(|argument| {
                return argument
                    .replace("<case-root>", case_text.as_str())
                    .replace("<work-root>", root_text.as_str());
            })
            .collect();
        // `runner_temp_text` spells the runner temp folder for the child.
        let runner_temp_text: String = runner_temp.to_string_lossy().into_owned();
        // `home_text` names a disposable HOME inside the case folder.
        let home_text: String = case_dir.join("home").to_string_lossy().into_owned();
        // `response_text` names the wrapper response file for the child.
        let response_text: String = response_path.to_string_lossy().into_owned();
        // `output` runs the actual release smoke binary over the mapped words.
        let output = Command::new(env!("CARGO_BIN_EXE_release_smoke"))
            .args(mapped_argv.as_slice())
            .env_clear()
            .env("HOME", home_text)
            .env("RUNNER_TEMP", runner_temp_text)
            .env("PATH", "/usr/bin:/bin")
            .env("SMOKE_EXECUTION_RESPONSE", response_text)
            .output()
            .expect("release smoke binary runs");
        // `as_i64` reads the captured exit status.
        let expected_code: i64 = expected["exitCode"].as_i64().expect("exitCode is a number");
        assert_eq!(
            output.status.code().map(i64::from),
            Some(expected_code),
            "{name}: stderr={}",
            String::from_utf8_lossy(output.stderr.as_slice())
        );
        // `stdout_text` decodes the binary's standard output.
        let stdout_text: String = String::from_utf8_lossy(output.stdout.as_slice()).into_owned();
        // `stderr_text` decodes the binary's standard error.
        let stderr_text: String = String::from_utf8_lossy(output.stderr.as_slice()).into_owned();
        assert_eq!(
            normalize_root::normalize_root(stdout_text.as_str(), root_path.as_path()),
            expected["stdout"].as_str().expect("stdout is a string"),
            "{name}"
        );
        assert_eq!(
            normalize_root::normalize_root(stderr_text.as_str(), root_path.as_path()),
            expected["stderr"].as_str().expect("stderr is a string"),
            "{name}"
        );
        // `runner_temp_expected` holds the captured folder state.
        let runner_temp_expected: &Value = &expected["runnerTemp"];
        assert_eq!(
            Value::from(runner_temp.exists()),
            runner_temp_expected["exists"],
            "{name}"
        );
        if runner_temp_expected["exists"].as_bool() == Some(true) {
            // `metadata` reads the runner temp folder mode.
            let metadata =
                fs::metadata(runner_temp.as_path()).expect("runner temp metadata is readable");
            // `format!` spells the octal mode string the fixture records.
            let actual_mode: String = format!("{:o}", metadata.permissions().mode() & 0o777);
            assert_eq!(
                Value::from(actual_mode),
                runner_temp_expected["mode"],
                "{name}"
            );
            let actual_entries: Vec<String> = runner_temp_entries(runner_temp.as_path());
            assert_eq!(
                actual_entries,
                support::string_list(&runner_temp_expected["entries"]),
                "{name}"
            );
        }
    }
}

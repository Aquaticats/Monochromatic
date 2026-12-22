//! What:
//!  Replays `fixtures/install-execution/install-command.json` against the Rust
//!  `install_wrapper` binary with native stand-in programs.
//! Why:
//!  Captured statuses,
//!  streams,
//!  repository state,
//!  lockfile text and recorded calls are the oracle for the ported install flow.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // for (const item of installCommandFixture.cases) replayInstall(item);
//! ```

/// Import the fixture setup and install run record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { createInstallFixture } from './stand-in-install-programs-for-tests.ts';
/// ```
use super::install_execution_install_fixture::{
    InstallFixture,
    InstallRun,
};
/// Import the captured case readers and value normalizers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { loadFixture, cases, caseInput, caseExpected, normalizeJsonValue } from './support.ts';
/// ```
use crate::install_execution_case_support::{
    case_expected,
    case_input,
    case_name,
    cases,
    load_fixture,
    normalize_json_value,
    object_value,
    string_list,
};
/// Import the journal timestamp formatter to check the recorded `--since` moment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { journalSince } from './native-install-steps.ts';
/// ```
use git_policy_cli_container_tests::installation_journal_since::journal_since;
/// Import the JSON value tree for expected records and recorded calls.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // JSON fixture values
/// ```
use serde_json::Value;

/// What:
///  `journal_arguments` returns the raw recorded journal argument arrays.
/// Why:
///  The `--since` value must be checked before its normalized placeholder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function journalArguments(fixture: InstallFixture): string[][] { ... }
/// ```
fn journal_arguments(fixture: &InstallFixture) -> Vec<Vec<String>> {
    // `arguments` collects each recorded journal call's word list.
    let mut arguments: Vec<Vec<String>> = Vec::new();
    for call in fixture.recorded_calls("journalctl.jsonl") {
        // `words` holds one call's argument strings.
        let Some(words) = call.as_array() else {
            panic!("a journal call is an argument array");
        };
        let mut read: Vec<String> = Vec::new();
        for word in words {
            read.push(
                word.as_str()
                    .expect("a journal argument is a string")
                    .to_owned(),
            );
        }
        arguments.push(read);
    }
    return arguments;
}

/// What:
///  `validate_journal_since` checks every recorded journal start moment against
///  the clock readings around the installer run.
/// Why:
///  The fixture normalizes the timestamp,
///  so the replay verifies its format and that it names the current run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// assert(Math.abs(Date.now() - sinceMoment) < 60_000);
/// ```
fn validate_journal_since(
    fixture: &InstallFixture,
    run: &InstallRun,
) {
    for words in journal_arguments(fixture) {
        for word in words {
            let Some(stamp) = word.strip_prefix("--since=") else {
                continue;
            };
            // `start_milliseconds` is the earliest journal start in the run window.
            let start_milliseconds: i64 = run.before_milliseconds.saturating_sub(2_000);
            // `end_milliseconds` is the latest journal start in the run window.
            let end_milliseconds: i64 = run.after_milliseconds.saturating_sub(2_000);
            // `start_second` and `end_second` bound the whole seconds in that window.
            let start_second: i64 = start_milliseconds.div_euclid(1_000);
            let end_second: i64 = end_milliseconds.div_euclid(1_000);
            // `matched` records whether one second in the window formats to the stamp.
            let mut matched: bool = false;
            for second in start_second..=end_second {
                // `candidate` is the captured formatter's text for that second.
                let candidate: String = journal_since(second.saturating_mul(1_000))
                    .expect("the run moment formats as a journal stamp");
                if stamp == candidate {
                    matched = true;
                    break;
                }
            }
            assert!(
                matched,
                "the journal --since {stamp} names a second during the installer run"
            );
        }
    }
}

/// What:
///  `calls_value` builds the captured calls object from fixture call logs.
/// Why:
///  The expected record groups recorded calls by program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { pants: ..., git: ..., journalctl: ..., chromapm: ... }
/// ```
fn calls_value(fixture: &InstallFixture) -> Value {
    // `entries` holds each program's recorded call array.
    let mut entries: Vec<(&str, Value)> = Vec::new();
    for (field, log_name) in [
        ("pants", "pants.jsonl"),
        ("git", "git.jsonl"),
        ("journalctl", "journalctl.jsonl"),
        ("chromapm", "chromapm.jsonl"),
    ] {
        entries.push((field, Value::Array(fixture.recorded_calls(log_name))));
    }
    return object_value(entries);
}

/// What:
///  `install_command_corpus_matches_captured_cases` runs every captured install
///  command case against the Rust binary.
/// Why:
///  Every accepted,
///  mismatched and interrupted install path is held to the
///  TypeScript oracle.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const item of installCommandFixture.cases) assert.deepEqual(actual, item.expected);
/// ```
#[test]
fn install_command_corpus_matches_captured_cases() {
    // `fixture_value` is the committed install command corpus.
    let fixture_value: Value = load_fixture("install-command.json");
    // `seen` counts the replayed cases.
    let mut seen: usize = 0;
    for item in cases(&fixture_value) {
        seen += 1;
        // `name` is the captured case name.
        let name: &str = case_name(item);
        // `input` borrows the case input.
        let input: &Value = case_input(item);
        // `version` is the release the fixture stand-ins report.
        let version: &str = input
            .get("version")
            .and_then(Value::as_str)
            .expect("the install case holds a version");
        // `options` borrows the fixture option object.
        let options: &Value = input
            .get("options")
            .expect("the install case holds options");
        let replace_pants: bool = input
            .get("replacePants")
            .is_some_and(|value| return !value.is_null());
        // `fixture` owns the disposable checkout and stand-ins.
        let fixture: InstallFixture = InstallFixture::create(version, options, name, replace_pants);
        // `args` owns the command arguments after the repository pair.
        let args: Vec<String> =
            string_list(input.get("args").expect("the install case holds args"));
        // `worktree` tells whether the install runs in a linked worktree.
        let is_worktree: bool = input
            .get("worktree")
            .and_then(Value::as_bool)
            .unwrap_or(false);
        // `repository` is the checkout text passed to the installer.
        let repository: String = if is_worktree {
            fixture.add_worktree().to_string_lossy().into_owned()
        } else {
            fixture.repository_text()
        };
        // `run` is the installer's completed result.
        let run: InstallRun = fixture.run_installer(repository.as_str(), args.as_slice());
        validate_journal_since(&fixture, &run);
        // `actual_raw` builds the captured expected record shape.
        let actual_raw: Value = object_value(vec![
            ("status", Value::from(run.status)),
            ("stdout", Value::String(run.stdout)),
            ("stderr", Value::String(run.stderr)),
            (
                "commitSubjects",
                Value::Array(
                    fixture
                        .commit_subjects()
                        .into_iter()
                        .map(Value::String)
                        .collect::<Vec<Value>>(),
                ),
            ),
            ("lockFileText", Value::String(fixture.lock_file_text())),
            (
                "committedLockText",
                Value::String(fixture.committed_lock_text()),
            ),
            (
                "stagedPathNames",
                Value::Array(
                    fixture
                        .staged_path_names()
                        .into_iter()
                        .map(Value::String)
                        .collect::<Vec<Value>>(),
                ),
            ),
            (
                "globalLockText",
                match fixture.global_lock_text() {
                    Some(text) => Value::String(text),
                    None => Value::Null,
                },
            ),
            ("calls", calls_value(&fixture)),
        ]);
        // `actual` applies the documented path and hash normalizations.
        let actual: Value = normalize_json_value(
            &actual_raw,
            fixture.root_text().as_str(),
            fixture.cwd_text().as_str(),
        );
        assert_eq!(actual, *case_expected(item), "{name}");
    }
    assert!(seen > 0, "captured install command cases ran");
}

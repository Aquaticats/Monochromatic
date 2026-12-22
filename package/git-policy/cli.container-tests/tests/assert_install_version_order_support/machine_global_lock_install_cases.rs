//! What:
//!  Replays captured equal and newer machine-global lock rows through the Rust
//!  install command fixture.
//! Why:
//!  The TypeScript control loops both rows through the installer; the captured
//!  oracle holds the equal row beside the newer row with status,
//!  unchanged lock text and zero chromapm calls.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! for (const globalLocked of [releaseVersion, '0.6.1-alpha.47']) {
//!   const fixture = await createInstallFixture({ version: releaseVersion, options: { globalLockVersion: globalLocked } });
//!   const before = await readFile(fixture.globalLockPath, 'utf8');
//!   const printed = await install({ fixture, args: [releaseVersion] });
//!   expect([globalLocked, printed.status]).toEqual([globalLocked, 0]);
//!   expect(await recordedCalls({ directory: fixture.directory, fileName: 'chromapm.jsonl' })).toHaveLength(0);
//!   expect(await readFile(fixture.globalLockPath, 'utf8')).toBe(before);
//! }
//! ```

use super::captured_cases_fixture;
/// Import the captured fixture reader for one install invocation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { createInstallFixture } from './stand-in-install-programs-for-tests.ts';
/// ```
use super::install_command_fixture::{
    InstallCommandFixture,
    InstallRun,
};
/// Import release comparison to prove the loop covers equal and newer rows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // compareReleases
/// ```
use git_policy_cli_container_tests::installation_release_version::compare_releases;
/// Import `Ordering` for the equal and newer row outcomes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Math.sign(compareReleases(...))
/// ```
use std::cmp::Ordering;
/// Import the JSON value tree for captured cases and expected records.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // JSON value
/// ```
use serde_json::Value;

/// What:
///  `expected_string_list` reads one expected string array member.
/// Why:
///  Commit subjects and staged path names are captured as JSON string lists.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function expectedStringList(value: unknown, name: string): string[] { return value[name]; }
/// ```
fn expected_string_list(
    expected: &Value,
    name: &str,
) -> Vec<String> {
    // `array` borrows the expected JSON array.
    let array: &Vec<Value> = expected
        .get(name)
        .and_then(Value::as_array)
        .unwrap_or_else(|| panic!("the install case holds expected {name}"));
    // `items` collects each string in order.
    let mut items: Vec<String> = Vec::new();
    for element in array {
        // `text` is one expected string item.
        let text: &str = element
            .as_str()
            .expect("an expected string list item is text");
        items.push(text.to_owned());
    }
    return items;
}

/// What:
///  `check_machine_global_lock_equal_and_newer_rows` replays the captured rows
///  through the install binary fixture.
/// Why:
///  Every row leaves the machine-global lock byte-identical,
///  records no chromapm call and returns status zero,
///  while the equal row is exercised as well as the newer one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // replay each captured install case and compare the resulting checkout and lock state
/// ```
pub fn check_machine_global_lock_equal_and_newer_rows() {
    // `fixture_document` owns the committed fixture capture.
    let fixture_document: Value = captured_cases_fixture();
    // `cases` borrows every captured install case.
    let cases: &Vec<Value> = fixture_document
        .get("installCases")
        .and_then(Value::as_array)
        .expect("the fixture holds installCases");
    // `saw_equal` records that the equal-row arm ran.
    let mut saw_equal: bool = false;
    // `saw_newer` records that the newer-row arm ran.
    let mut saw_newer: bool = false;
    for item in cases {
        // `name` is the captured case name.
        let name: &str = item
            .get("name")
            .and_then(Value::as_str)
            .expect("the install case has a name");
        // `input` borrows the case input.
        let input: &Value = item.get("input").expect("the install case holds input");
        // `version` is the release the fixture installs.
        let version: &str = input
            .get("version")
            .and_then(Value::as_str)
            .expect("the install input names its release");
        // `options` borrows the fixture option object.
        let options: &Value = input
            .get("options")
            .expect("the install input holds options");
        // `global_locked` is the machine-global lock row under test.
        let global_locked: &str = options
            .get("globalLockVersion")
            .and_then(Value::as_str)
            .expect("the case names its machine-global lock row");
        // `args` reads the installer arguments after the repository pair.
        let mut args: Vec<String> = Vec::new();
        for argument in input
            .get("args")
            .and_then(Value::as_array)
            .expect("the install input holds args")
        {
            // `word` is one captured installer argument.
            let word: &str = argument
                .as_str()
                .expect("an install argument is text");
            args.push(word.to_owned());
        }
        // `expected` borrows the captured expected record.
        let expected: &Value = item
            .get("expected")
            .expect("the install case holds expected");
        // `lock_order` compares the row with the release being installed.
        let lock_order: Ordering = compare_releases(global_locked, version)
            .expect("the captured lock row is an orderable release");
        if lock_order == Ordering::Equal {
            saw_equal = true;
        }
        if lock_order == Ordering::Greater {
            saw_newer = true;
        }
        // `fixture` owns one disposable checkout and stand-in tool path.
        let fixture: InstallCommandFixture = InstallCommandFixture::create(version, options);
        // `before_lock` reads the machine-global lock before the install.
        let before_lock: String = fixture
            .global_lock_text()
            .expect("the fixture wrote its machine-global lock");
        // `run` is the completed installer result.
        let run: InstallRun = fixture.run_installer(args.as_slice());
        // `expected_status` is the captured numeric status.
        let expected_status: i32 = i32::try_from(
            expected
                .get("status")
                .and_then(Value::as_i64)
                .expect("the install case records its status"),
        )
        .expect("the captured status fits an exit code");
        assert_eq!(run.status, expected_status, "{name} status");
        assert_eq!(
            run.stderr,
            expected
                .get("stderr")
                .and_then(Value::as_str)
                .expect("the install case records stderr"),
            "{name} stderr"
        );
        // `stdout_suffix` is the captured successful install ending.
        let stdout_suffix: &str = expected
            .get("stdoutEndsWith")
            .and_then(Value::as_str)
            .expect("the install case records its stdout ending");
        assert!(
            run.stdout.ends_with(stdout_suffix),
            "{name} stdout ended with {}",
            run.stdout
        );
        assert_eq!(
            fixture.commit_subjects(),
            expected_string_list(expected, "commitSubjects"),
            "{name} commit subjects"
        );
        assert_eq!(
            fixture.lock_file_text(),
            expected
                .get("lockFileText")
                .and_then(Value::as_str)
                .expect("the install case records its lockfile text"),
            "{name} lockfile text"
        );
        assert_eq!(
            fixture.committed_lock_text(),
            expected
                .get("committedLockText")
                .and_then(Value::as_str)
                .expect("the install case records its committed lockfile text"),
            "{name} committed lockfile text"
        );
        assert_eq!(
            fixture.staged_path_names(),
            expected_string_list(expected, "stagedPathNames"),
            "{name} staged path names"
        );
        // `expected_global_lock` is the captured lock text after the install.
        let expected_global_lock: &str = expected
            .get("globalLockText")
            .and_then(Value::as_str)
            .expect("the install case records its machine-global lock text");
        assert_eq!(before_lock, expected_global_lock, "{name} initial lock");
        assert_eq!(
            fixture.global_lock_text().as_deref(),
            Some(expected_global_lock),
            "{name} machine-global lock text"
        );
        // `expected_chromapm_calls` is the captured chromapm call list.
        let expected_chromapm_calls: Value = expected
            .get("chromapmCalls")
            .expect("the install case records its chromapm calls")
            .clone();
        // `actual_chromapm_calls` is the call log the stand-in recorded.
        let actual_chromapm_calls: Vec<Value> = fixture.recorded_calls("chromapm.jsonl");
        // `expected_call_count` is how many calls the capture expects.
        let expected_call_count: usize = expected_chromapm_calls
            .as_array()
            .expect("the captured chromapm calls are an array")
            .len();
        assert_eq!(
            actual_chromapm_calls.len(),
            expected_call_count,
            "{name} chromapm call count"
        );
        assert_eq!(
            Value::Array(actual_chromapm_calls),
            expected_chromapm_calls,
            "{name} chromapm calls"
        );
    }
    assert!(saw_equal, "the equal machine-global lock row ran");
    assert!(saw_newer, "the newer machine-global lock row ran");
}

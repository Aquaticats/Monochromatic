//! What:
//!  Caller controls for the compiled `check_guest_deferred_origin` executable.
//! Why:
//!  The real binary must parse the documented flags,
//!  print the captured refusals,
//!  keep the default log folder out of the repository,
//!  and reject malformed flag lines through clap before any command starts.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const output = spawnSync(driver, argv, { env });
//! ```

use monochromatic_empty_home as _;

/// Import the shared support module.
/// What:
///     It runs fixture cases and builds disposable fixed-PATH setups
///     (sibling fixture tests compare the run cases through the library).
/// Why:
///     Caller tests need the same stand-ins and records as process output.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runCase } from './support.ts';
/// ```
mod check_guest_deferred_origin_support;

/// Import the case runner,
/// mode and fixture helpers.
/// What:
///     `run_case` builds the actual record;
/// `cases_of` reads embedded JSON;
///     `fresh_root` makes a disposable directory;
/// `install_stand_ins` links the native stand-ins;
/// `log_files` and `read_calls` check that a rejected
///     flag line started nothing (sibling helpers are used only by these controls).
/// Why:
///     CLI caller controls observe the compiled executable directly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// runCase(testCase, 'binary');
/// ```
use check_guest_deferred_origin_support::check_guest_deferred_origin_case::{
    cases_of,
    run_case,
};
use check_guest_deferred_origin_support::check_guest_deferred_origin_fixture::{
    fresh_root,
    log_files,
    read_calls,
};
use check_guest_deferred_origin_support::check_guest_deferred_origin_stand_in::install_stand_ins;
use git_policy_cli_e2e::check_guest_deferred_origin::default_log_dir;
use serde_json::Value;
use std::collections::BTreeMap;
use std::fs;
use std::path::{
    Path,
    PathBuf,
};
use std::process::Command;

/// The committed command-line cases document.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// readFileSync('fixtures/guest-deferred-origin/cli-cases.json', 'utf8');
/// ```
const CLI_CASES_TEXT: &str = include_str!("../fixtures/guest-deferred-origin/cli-cases.json");

/// The default log folder name inside the wrapper package's target folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// 'deferred-origin-guest-logs';
/// ```
const DEFAULT_LOG_DIRECTORY_NAME: &str = "deferred-origin-guest-logs";

/// Compare every command-line fixture case through the compiled executable.
///
/// The default-log case runs through the library in the other test because the
/// executable would write the repository's package target folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const testCase of cliCases.filter(c => !c.input.defaultLogDir)) expect(runCase(testCase, 'binary')).toEqual(testCase.expected);
/// ```
#[test]
fn cli_binary_cases_match_captured_records() {
    // What: Walk every captured command-line case except the default folder one.
    // Why:  The binary must match the captured exit status, output, calls and
    //       logs.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const testCase of cases) { if (testCase.input.defaultLogDir) continue; ... }
    // ```
    let cases = cases_of(CLI_CASES_TEXT);
    let mut seen: usize = 0;
    for case in &cases {
        // What: Read whether the case omits `--log-dir`.
        // Why:  That case belongs to the library default-folder comparison.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (testCase.input.defaultLogDir === true) continue;
        // ```
        if case["input"]["defaultLogDir"].as_bool().unwrap_or(false) {
            continue;
        }
        // What: Read this case's name for a failing assertion message.
        // Why:  A difference names the case that disagreed.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const name = testCase.name;
        // ```
        let name: &str = case["name"].as_str().expect("case name is text");
        // What: Run the case through the compiled executable and compare.
        // Why:  The real CLI exit status and streams prove the entry binding.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // expect(runCase(testCase, 'binary')).toEqual(testCase.expected);
        // ```
        let actual = run_case(case, true);
        assert_eq!(actual, case["expected"], "binary cli case {name}");
        seen = seen.saturating_add(1);
    }
    assert!(seen > 0, "binary cli cases ran");
}

/// The default log folder resolves to the wrapper package's target folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(resolve(import.meta.dirname, '..', 'target', 'deferred-origin-guest-logs')).toBe(packageTarget);
/// ```
#[test]
fn default_log_folder_is_the_wrapper_package_target_folder() {
    // What: Read the repository's package root from this crate's manifest.
    // Why:  The expected folder is relative to `package`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const packageRoot = resolve(import.meta.dirname, '../../..');
    // ```
    let manifest: &Path = Path::new(env!("CARGO_MANIFEST_DIR"));
    let package_root: &Path = manifest
        .ancestors()
        .nth(2)
        .expect("the package root is above this sidecar");
    // What: Build the path the TypeScript driver defaults to.
    // Why:  The Rust binary must keep the user-facing default path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const expected = join(packageRoot, 'git-policy/cli/target/deferred-origin-guest-logs');
    // ```
    let expected: PathBuf = package_root
        .join("git-policy")
        .join("cli")
        .join("target")
        .join(DEFAULT_LOG_DIRECTORY_NAME);
    // What: Compare the driver's answer with that resolved path.
    // Why:  A changed default would write logs somewhere a person does not look.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(defaultLogDir()).toBe(expected);
    // ```
    assert_eq!(
        PathBuf::from(default_log_dir()),
        expected,
        "default log folder"
    );
}

/// One malformed command line the clap grammar must refuse before any child.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type BadLine = { name: string; argv: string[]; needle: string };
/// ```
struct BadCommandLine {
    /// The case name for the failure message.
    name: &'static str,
    /// The words passed after the executable name.
    argv: &'static [&'static str],
    /// A word the clap diagnostic must mention.
    needle: &'static str,
}

/// The malformed lines in this control.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const badLines = [{ name: 'unknown flag', argv: ['create', '--no-such-flag'], needle: '--no-such-flag' }, ...];
/// ```
const BAD_COMMAND_LINES: [BadCommandLine; 4] = [
    BadCommandLine {
        name: "unknown flag",
        argv: &["create", "--no-such-flag"],
        needle: "--no-such-flag",
    },
    BadCommandLine {
        name: "missing name value",
        argv: &["create", "--name"],
        needle: "--name",
    },
    BadCommandLine {
        name: "missing log folder value",
        argv: &["run", "--log-dir"],
        needle: "--log-dir",
    },
    BadCommandLine {
        name: "extra positional word",
        argv: &["run", "extra"],
        needle: "extra",
    },
];

/// Every malformed flag line exits two with clap's message and starts nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const bad of badLines) expect(spawnSync(driver, bad.argv).status).toBe(2);
/// ```
#[test]
fn malformed_flag_lines_are_refused_by_clap_before_any_command() {
    // What: Walk each malformed flag line.
    // Why:  Every one must fail in parsing without making a log folder or call.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const bad of BAD_COMMAND_LINES) { ... }
    // ```
    for bad in &BAD_COMMAND_LINES {
        // What: Make a disposable case root for this bad line.
        // Why:  A refused line must leave no logs and no stand-in calls.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const root = await freshRoot('deferred-origin-bad-');
        // ```
        let root: tempfile::TempDir = fresh_root("deferred-origin-bad-");
        let case_dir: &Path = root.path();
        // What: Make the case's fixed PATH folder and home.
        // Why:  The child receives only these folders and stand-ins.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // await mkdir(join(caseDir, 'bin'), { recursive: true });
        // ```
        let bin_dir: PathBuf = case_dir.join("bin");
        fs::create_dir_all(bin_dir.as_path()).expect("the fixed PATH folder is made");
        let home_dir: PathBuf = case_dir.join("home");
        fs::create_dir_all(home_dir.as_path()).expect("the case home is made");
        install_stand_ins(bin_dir.as_path());
        // What: Build the fixed environment with no session variables.
        // Why:  Any child would be inert, and none may be started.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const env = { PATH: binDir, HOME: homeDir };
        // ```
        let mut variables: BTreeMap<String, String> = BTreeMap::new();
        variables.insert(String::from("PATH"), bin_dir.to_string_lossy().into_owned());
        variables.insert(
            String::from("HOME"),
            home_dir.to_string_lossy().into_owned(),
        );
        // What: Start the compiled binary with the malformed words.
        // Why:  Parsing must fail before backend resolution or log creation.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const output = spawnSync(driver, bad.argv, { env });
        // ```
        let mut command: Command = Command::new(env!("CARGO_BIN_EXE_check_guest_deferred_origin"));
        let _ = command.args(bad.argv);
        let _ = command.current_dir(case_dir);
        command.env_clear();
        for (name, value) in &variables {
            let _ = command.env(name, value);
        }
        let output = command.output().expect("the driver executable runs");
        // What: Check the usage exit status.
        // Why:  Clap answers two for a command line it refuses.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // expect(output.status).toBe(2);
        // ```
        assert_eq!(output.status.code(), Some(2), "{} exits two", bad.name);
        // What: Check the diagnostic names the offending word.
        // Why:  A person must know which flag or value to fix.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // expect(output.stderr).toContain(bad.needle);
        // ```
        let stderr: String = String::from_utf8_lossy(output.stderr.as_slice()).into_owned();
        assert!(
            stderr.contains(bad.needle),
            "{} names {} in: {stderr}",
            bad.name,
            bad.needle
        );
        // What: Check that no child call was recorded.
        // Why:  A malformed flag line must not reach a guest command.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // expect(readCalls(callsPath)).toEqual([]);
        // ```
        let calls: Value = read_calls(case_dir.join("calls.jsonl").as_path());
        assert_eq!(
            calls,
            Value::Array(Vec::new()),
            "{} starts no command",
            bad.name
        );
        // What: Check that no log file or snapshot folder exists.
        // Why:  Parsing fails before the driver creates its log folder.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // expect(logFiles(join(caseDir, 'logs'))).toEqual([]);
        // ```
        let logs = log_files(case_dir.join("logs").as_path());
        assert!(logs.is_empty(), "{} creates no log", bad.name);
    }
}

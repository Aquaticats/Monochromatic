//! What:
//!  Executable caller controls for raw option scanning and the arm output.
//! Why:
//!  The clap raw word capture must feed the same legacy scan the TypeScript driver used,
//!  and the arm judgement prints one claim-count line.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(parse(['--help']).step).toBe(undefined);
//! ```

use crate::guest_snapshot_schedule_support as support;
/// Import the fixed driver words and green marker list.
/// What:
///     `DEFAULT_GUEST_NAME` is the default guest name,
///     `GREEN_MARKERS` lists the required arm claim lines,
///     and the sibling scripts hold the arm script text;
///     the corpus covers those scripts end to end.
/// Why:
///     The option and arm CLI observations name those two constants.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { DEFAULT_GUEST_NAME, GREEN_MARKERS } from './constants';
/// ```
use git_policy_cli_e2e::check_guest_snapshot_schedule_constants::{
    DEFAULT_GUEST_NAME,
    GREEN_MARKERS,
};
/// Import JSON,
/// filesystem and permission types.
/// What:
///     `Value` builds and reads JSON records,
///     `fs` reads the written arm log,
///     `PermissionsExt` checks the log mode,
///     and `PathBuf` joins the log path;
///     the sibling `Path` borrows that path.
/// Why:
///     The arm test checks output,
///     calls and the guest log.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readFileSync, statSync } from 'node:fs';
/// ```
use serde_json::Value;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;
/// Import the CLI caller helpers.
/// What:
///     `run_cli_binary` runs the built executable,
///     `cli_case` creates a disposable stand-in layout,
///     `answer_list` and `answers_of` script answers,
///     `logs_of` names the log folder,
///     and `assert_no_logs` checks a refusal created nothing;
///     the sibling records module compares calls.
/// Why:
///     These tests drive the real binary with inert stand-ins.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // spawn the driver with the stand-in PATH
/// ```
use support::cli_runner::{
    CliOutcome,
    answer_list,
    answers_of,
    assert_no_logs,
    cli_case,
    logs_of,
    run_cli_binary,
};

/// What:
///  Check the executable's legacy option scan,
///  leading separator,
///  unknown flag and flag-first terms.
/// Why:
///  The clap raw word capture must feed the same scan the TypeScript driver used.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(parse(['--help']).step).toBe(undefined);
/// ```
#[test]
fn cli_preserves_raw_word_scan_and_leading_separator() {
    // What: `help_case` runs with `--help` as the first word.
    // Why: `--help` is a step word, not clap's help flag.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const run = spawn(driver, ['--help', '--backend', 'libvirt']);
    // ```
    let help_answers: Value = answers_of(vec![]);
    let help_case: tempfile::TempDir = cli_case("guest-snapshot-cli-help-", help_answers);
    let help_logs: String = logs_of(help_case.path());
    let help_argv: Vec<String> = vec![
        String::from("--help"),
        String::from("--backend"),
        String::from("libvirt"),
        String::from("--log-dir"),
        help_logs,
    ];
    let help_outcome: CliOutcome = run_cli_binary(help_case.path(), help_argv.as_slice(), None);
    assert_eq!(help_outcome.status, 1);
    assert_eq!(
        help_outcome.stderr,
        "GuestDriverError: unknown step '--help'; use create, prepare, build, arm, destroy, all\n"
    );
    assert_no_logs(help_case.path());
    // What: `separator_case` puts `--` as the first word.
    // Why: The sentinel keeps it as the step rather than clap's terminator.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // spawn(driver, ['--', '--backend', 'libvirt']);
    // ```
    let separator_case: tempfile::TempDir =
        cli_case("guest-snapshot-cli-separator-", answers_of(vec![]));
    let separator_argv: Vec<String> = vec![
        String::from("--"),
        String::from("--backend"),
        String::from("libvirt"),
    ];
    let separator_outcome: CliOutcome =
        run_cli_binary(separator_case.path(), separator_argv.as_slice(), None);
    assert_eq!(separator_outcome.status, 1);
    assert_eq!(
        separator_outcome.stderr,
        "GuestDriverError: unknown step '--'; use create, prepare, build, arm, destroy, all\n"
    );
    // What: `flag_first_case` puts `--name` first.
    // Why: The legacy scan treats the first word as the step.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // spawn(driver, ['--name', 'named-guest', 'run', '--backend', 'libvirt']);
    // ```
    let flag_first_case: tempfile::TempDir =
        cli_case("guest-snapshot-cli-flag-first-", answers_of(vec![]));
    let flag_first_argv: Vec<String> = vec![
        String::from("--name"),
        String::from("named-guest"),
        String::from("run"),
        String::from("--backend"),
        String::from("libvirt"),
    ];
    let flag_first_outcome: CliOutcome =
        run_cli_binary(flag_first_case.path(), flag_first_argv.as_slice(), None);
    assert_eq!(flag_first_outcome.status, 1);
    assert_eq!(
        flag_first_outcome.stderr,
        "GuestDriverError: unknown step '--name'; use create, prepare, build, arm, destroy, all\n"
    );
    // What: `keep_case` uses an unknown flag and the bare keep flag.
    // Why: Unknown flags are ignored and keep-guest prints the default name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // spawn(driver, ['destroy', '--unknown', 'word', '--backend', 'libvirt', '--keep-guest', '--log-dir', logs]);
    // ```
    let keep_case: tempfile::TempDir = cli_case("guest-snapshot-cli-keep-", answers_of(vec![]));
    let keep_logs: String = logs_of(keep_case.path());
    let keep_argv: Vec<String> = vec![
        String::from("destroy"),
        String::from("--unknown"),
        String::from("word"),
        String::from("--backend"),
        String::from("libvirt"),
        String::from("--keep-guest"),
        String::from("--log-dir"),
        keep_logs,
    ];
    let keep_outcome: CliOutcome = run_cli_binary(keep_case.path(), keep_argv.as_slice(), None);
    assert_eq!(keep_outcome.status, 0);
    assert_eq!(keep_outcome.stdout, format!("kept {DEFAULT_GUEST_NAME}\n"));
    assert_eq!(keep_outcome.stderr, "");
    let keep_calls: Value = support::records::read_calls(keep_case.path(), "");
    assert_eq!(keep_calls, Value::Array(Vec::new()));
}

/// What:
///  Check the executable's arm success output,
///  guest arguments and log file.
/// Why:
///  The arm judgement prints one claim-count line and records the guest log.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(run.stdout).toBe('sanoid coverage arm passed 13 claim(s)\n');
/// ```
#[test]
fn cli_arm_judges_markers_and_prints_the_claim_count() {
    // What: `markers_text` is the exact green marker block, one per line.
    // Why: A green arm prints every line the driver requires.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const markersText = GREEN_MARKERS.map((line) => `${line}\n`).join('');
    // ```
    let mut markers_text: String = String::new();
    for marker in GREEN_MARKERS {
        markers_text.push_str(marker);
        markers_text.push('\n');
    }
    // What: `answers` scripts the `mvm exec` success with the marker block.
    // Why: The stand-in writes this text into the guest arm log.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // { mvm: [{ status: 0, stdout: markersText }] };
    // ```
    let answers: Value = answers_of(vec![(
        "mvm",
        answer_list(0, Some(markers_text.as_str()), None),
    )]);
    let scratch: tempfile::TempDir = cli_case("guest-snapshot-cli-arm-", answers);
    let logs: String = logs_of(scratch.path());
    let argv: Vec<String> = vec![
        String::from("arm"),
        String::from("--backend"),
        String::from("ovh"),
        String::from("--name"),
        String::from("g1"),
        String::from("--log-dir"),
        logs,
    ];
    let outcome: CliOutcome = run_cli_binary(scratch.path(), argv.as_slice(), None);
    assert_eq!(outcome.status, 0);
    assert_eq!(
        outcome.stdout,
        format!(
            "sanoid coverage arm passed {} claim(s)\n",
            GREEN_MARKERS.len()
        )
    );
    assert_eq!(outcome.stderr, "");
    // What: `calls` are the normalized invocations; one `mvm exec` ran.
    // Why: The guest hostname check uses the OVH `mvm-g1` form.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(calls).toHaveLength(1); expect(calls[0].args.at(-1)).toContain('CLI_GIT_ZFS_SANOID_GUEST=mvm-g1');
    // ```
    let calls: Value = support::records::read_calls(scratch.path(), "");
    let call_array: &Vec<Value> = calls.as_array().expect("calls array");
    assert_eq!(call_array.len(), 1);
    assert_eq!(call_array[0]["program"], "mvm");
    let words: &Vec<Value> = call_array[0]["args"].as_array().expect("argument array");
    let first_words: Vec<&str> = words
        .iter()
        .take(5)
        .map(|word| return word.as_str().expect("word is a string"))
        .collect();
    assert_eq!(first_words, vec!["--backend", "ovh", "exec", "g1", "--"]);
    let guest_line: &str = words[5].as_str().expect("guest line is a string");
    assert!(guest_line.contains("CLI_GIT_ZFS_SANOID_GUEST=mvm-g1"));
    assert!(guest_line.contains("test \"$(hostname)\" = mvm-g1 &&"));
    // What: `arm_log` is the step log written inside the case logs folder.
    // Why: The driver reads this file back and judges its markers.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(readFileSync(join(caseDir, 'logs/guest-arm.log'), 'utf8')).toBe(markersText);
    // ```
    let arm_log_path: PathBuf = scratch.path().join("logs").join("guest-arm.log");
    let arm_log: String = fs::read_to_string(arm_log_path.as_path()).expect("the arm log exists");
    assert_eq!(arm_log, markers_text);
    let arm_log_metadata = fs::metadata(arm_log_path.as_path()).expect("arm log metadata");
    assert_eq!(arm_log_metadata.permissions().mode() & 0o777, 0o600);
}

//! What:
//!     Real-call controls for the remaining Result printer combinations and exit statuses.
//! Why:
//!     Every Print impl and every status channel must be exercised at the binary boundary.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // output-and-exit-status.test.ts: spawn the built rust-cli-fy against fixture crates
//! ```

use monochromatic_empty_home as _;

/// What:
///     Fixture builders and the tool runner shared by the integration tests.
/// Why:
///     Every control needs a disposable crate and a real process invocation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as support from './support/mod.ts';
/// ```
mod support;

/// What:
///     `Path` is a borrowed path and `PathBuf` owns one.
/// Why:
///     Fixture manifest paths are joined and passed to the tool.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Plain strings.
/// ```
use std::path::{
    Path,
    PathBuf,
};
/// What:
///     `Output` holds a process's streams and status.
/// Why:
///     Every control asserts on stdout,
///     stderr and the exact exit code.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // { status: number | null; stdout: string; stderr: string }
/// ```
use std::process::Output;
/// What:
///     The shared fixture builder and process helper.
/// Why:
///     The controls use one fixture shape and one process helper.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { makeStandaloneCrate, runTool, SUCCESS_STATUS, FAILURE_STATUS } from './support/mod.ts';
/// ```
use support::{
    FAILURE_STATUS,
    SUCCESS_STATUS,
    make_standalone_crate,
    run_tool,
};

/// What:
///     `EXIT_SEVEN_STATUS` is the status the fixture program chooses with `exit(7)`.
/// Why:
///     The tool must pass through a called program's chosen nonzero status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const EXIT_SEVEN_STATUS = 7;
/// ```
const EXIT_SEVEN_STATUS: i32 = 7;
/// What:
///     `PANIC_EXIT_STATUS` is the status Rust's runtime gives a panicking `main`.
/// Why:
///     Rust's standard runtime exits with 101 after an uncaught panic.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PANIC_EXIT_STATUS = 101;
/// ```
const PANIC_EXIT_STATUS: i32 = 101;
/// What:
///     `SIGNAL_EXIT_STATUS_BASE` is the shell convention's base for a signal-killed process.
/// Why:
///     Shells report a signal `n` as status `128 + n`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SIGNAL_EXIT_STATUS_BASE = 128;
/// ```
const SIGNAL_EXIT_STATUS_BASE: i32 = 128;
/// What:
///     `SIGTERM_NUMBER` is signal 15,
///     the termination signal the fixture sends itself.
/// Why:
///     The expected status is `SIGNAL_EXIT_STATUS_BASE + SIGTERM_NUMBER`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SIGTERM_NUMBER = 15;
/// ```
const SIGTERM_NUMBER: i32 = 15;

/// What:
///     Runs the tool with one UTF-8 fixture path converted to text.
/// Why:
///     Test fixture paths live under Cargo's UTF-8 target directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pathText(path: string): string { return path; }
/// ```
fn path_text(path: &Path) -> &str {
    // `to_str` succeeds for UTF-8 paths, which all Cargo target fixture paths are.
    return path.to_str().expect("the fixture path is UTF-8");
}

/// What:
///     Checks the Debug/Debug,
///     Display/Debug and Debug/Display Result printers for Ok and Err.
/// Why:
///     The three remaining autoref levels must print the right text and fail on Err.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const fnName of ['debug_debug_ok', ...]) expect(runTool(folder, [manifest, fnName]).stdout).toBe(...);
/// ```
#[test]
fn remaining_result_type_combinations_print_and_fail() {
    let source: &str = r#"use std::fmt;

#[derive(Debug)]
pub struct DebugOnly;

pub struct DisplayOnly;

impl fmt::Display for DisplayOnly {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        return formatter.write_str("displayed");
    }
}

pub fn debug_debug_ok() -> Result<DebugOnly, DebugOnly> {
    return Ok(DebugOnly);
}

pub fn debug_debug_err() -> Result<DebugOnly, DebugOnly> {
    return Err(DebugOnly);
}

pub fn display_debug_ok() -> Result<DisplayOnly, DebugOnly> {
    return Ok(DisplayOnly);
}

pub fn display_debug_err() -> Result<DisplayOnly, DebugOnly> {
    return Err(DebugOnly);
}

pub fn debug_display_ok() -> Result<DebugOnly, DisplayOnly> {
    return Ok(DebugOnly);
}

pub fn debug_display_err() -> Result<DebugOnly, DisplayOnly> {
    return Err(DisplayOnly);
}
"#;
    let folder = make_standalone_crate("result-combinations", "result-combinations", None, source);
    let manifest: PathBuf = folder.path().join("Cargo.toml");
    let cases: [(&str, i32, &str, &str); 6] = [
        ("debug_debug_ok", SUCCESS_STATUS, "DebugOnly\n", ""),
        ("debug_debug_err", FAILURE_STATUS, "", "DebugOnly\n"),
        ("display_debug_ok", SUCCESS_STATUS, "displayed\n", ""),
        ("display_debug_err", FAILURE_STATUS, "", "DebugOnly\n"),
        ("debug_display_ok", SUCCESS_STATUS, "DebugOnly\n", ""),
        ("debug_display_err", FAILURE_STATUS, "", "displayed\n"),
    ];
    for (function, expected_status, expected_stdout, expected_stderr) in cases {
        let output: Output = run_tool(folder.path(), &[path_text(&manifest), function]);
        assert_eq!(
            output.status.code(),
            Some(expected_status),
            "{function} failed: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert_eq!(
            String::from_utf8_lossy(&output.stdout),
            expected_stdout,
            "{function} stdout"
        );
        assert_eq!(
            String::from_utf8_lossy(&output.stderr),
            expected_stderr,
            "{function} stderr"
        );
    }
}

/// What:
///     Checks that a called program's `exit(7)` passes through as status 7.
/// Why:
///     Replacing every failure with status 1 would hide a program's chosen status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(runTool(folder, [manifest, 'exit_seven']).status).toBe(7);
/// ```
#[test]
fn exit_status_seven_passes_through() {
    let folder = make_standalone_crate(
        "exit-seven",
        "exit-seven",
        None,
        "pub fn exit_seven() -> u32 {\n    std::process::exit(7);\n}\n",
    );
    let manifest: PathBuf = folder.path().join("Cargo.toml");
    let output: Output = run_tool(folder.path(), &[path_text(&manifest), "exit_seven"]);
    assert_eq!(output.status.code(), Some(EXIT_SEVEN_STATUS));
    assert_eq!(String::from_utf8_lossy(&output.stdout), "");
    assert_eq!(String::from_utf8_lossy(&output.stderr), "");
}

/// What:
///     Checks that a panicking function exits with Rust's panic status and panic text.
/// Why:
///     Panic status 101 must pass through instead of becoming status 1.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(runTool(folder, [manifest, 'panic_now']).status).toBe(101);
/// ```
#[test]
fn a_panicking_function_exits_with_panic_status() {
    let folder = make_standalone_crate(
        "panic-status",
        "panic-status",
        None,
        "pub fn panic_now() -> u32 {\n    panic!(\"boom\");\n}\n",
    );
    let manifest: PathBuf = folder.path().join("Cargo.toml");
    let output: Output = run_tool(folder.path(), &[path_text(&manifest), "panic_now"]);
    assert_eq!(output.status.code(), Some(PANIC_EXIT_STATUS));
    assert_eq!(String::from_utf8_lossy(&output.stdout), "");
    assert!(String::from_utf8_lossy(&output.stderr).contains("boom"));
}

/// What:
///     Checks that a signal-killed program reports status 128 plus the signal number.
/// Why:
///     Unix shells use 128 + signal;
///     a plain status 1 would lose the signal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(runTool(folder, [manifest, 'terminate']).status).toBe(128 + 15);
/// ```
#[cfg(unix)]
#[test]
fn a_signal_killed_function_reports_shell_signal_status() {
    let folder = make_standalone_crate(
        "signal-status",
        "signal-status",
        None,
        "pub fn terminate() -> u32 {\n    let _status = std::process::Command::new(\"sh\")\n        .arg(\"-c\")\n        .arg(\"kill -TERM $PPID\")\n        .status();\n    return 0;\n}\n",
    );
    let manifest: PathBuf = folder.path().join("Cargo.toml");
    let output: Output = run_tool(folder.path(), &[path_text(&manifest), "terminate"]);
    assert_eq!(
        output.status.code(),
        Some(SIGNAL_EXIT_STATUS_BASE + SIGTERM_NUMBER)
    );
    assert_eq!(String::from_utf8_lossy(&output.stdout), "");
}

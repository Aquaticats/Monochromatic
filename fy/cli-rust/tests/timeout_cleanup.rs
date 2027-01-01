//! What:
//!     Real-call control that a timed-out call kills the generated program as well as `rust-cli-fy`.
//! Why:
//!     A generated program waiting forever must not outlive the timeout test that started the call.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // timeout-cleanup.test.ts: start a hung call with a timeout and check no child process survives
//! ```

use monochromatic_empty_home as _;

/// What:
///     Fixture builders and the tool runner shared by the integration tests.
/// Why:
///     The control needs a disposable crate and the timeout helper.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as support from './support/mod.ts';
/// ```
mod support;

/// What:
///     `Path` is a borrowed path and `PathBuf` owns one.
/// Why:
///     Fixture paths are joined and passed to process listing and the tool.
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
///     `Command` runs `ps` and `kill` for the surviving-process check.
/// Why:
///     The control must find and clean up a generated program left by a broken timeout helper.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { execFileSync } from 'node:child_process';
/// ```
use std::process::Command;
/// What:
///     `Duration` and `Instant` bound the process-cleanup poll and the tool timeout.
/// Why:
///     Waiting for a killed process to vanish needs a short deadline.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: Date.now() and setTimeout milliseconds.
/// ```
use std::time::{
    Duration,
    Instant,
};
/// What:
///     `make_standalone_crate` creates the hung fixture,
///     and `run_tool_with_timeout_group` starts it and returns its process group on timeout.
/// Why:
///     The control needs a future that never resolves,
///     the timed-out process group and a process-group scanner.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { generatedProgramsInGroup, makeStandaloneCrate, runToolWithTimeoutGroup } from './support/mod.ts';
/// ```
use support::{
    generated_programs_in_group,
    make_standalone_crate,
    run_tool_with_timeout_group,
};

/// What:
///     The source whose future never becomes ready,
///     so the generated program parks forever.
/// Why:
///     The timeout helper must kill the generated program child when its call runs past the deadline.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const HANG_SOURCE = `
///   export function hang() { return new Promise(() => {}); }
/// `;
/// ```
const HANG_SOURCE: &str = "use std::future::Future;\n\npub fn hang() -> impl Future<Output = u32> {\n    return std::future::pending();\n}\n";

/// What:
///     Converts a UTF-8 fixture path to text for a tool argument.
/// Why:
///     Fixture paths live under Cargo's UTF-8 target directory.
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
///     Checks that a hanging generated program was running and a timed-out call leaves no process behind.
/// Why:
///     Killing only the tool leaves its generated program running;
///     the helper must kill the whole process group after the hung program started.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const timedOut = runToolWithTimeoutGroup(folder, [manifest, 'hang'], 5_000);
/// expect(timedOut.runningGeneratedPrograms.length).toBeGreaterThan(0);
/// const survivors = generatedProgramsInGroup(timedOut.groupId);
/// survivors.forEach(pid => kill(pid));
/// expect(survivors).toEqual([]);
/// ```
#[test]
fn a_timed_out_call_leaves_no_generated_program() {
    // What:     `if let Err(reason) = ...` runs the block only when `generated_programs_in_group` answers the failure arm `Err`.
    // Why:      A runner without a usable `ps` cannot observe the process group, so the control prints its reason and skips.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try { generatedProgramsInGroup(0); }
    // catch (reason) { console.error(`skipping the timeout cleanup control: ${reason}`); return; }
    // ```
    if let Err(reason) = generated_programs_in_group(0) {
        eprintln!("skipping the timeout cleanup control: {reason}");
        return;
    }
    let folder = make_standalone_crate(
        "timeout-process-group",
        "timeout-process-group",
        None,
        HANG_SOURCE,
    );
    let manifest: PathBuf = folder.path().join("Cargo.toml");
    let arguments: [&str; 2] = [path_text(&manifest), "hang"];
    // `timed_out` holds the timed-out process group and the programs seen before the kill.
    let timed_out =
        match run_tool_with_timeout_group(folder.path(), &arguments, Duration::from_secs(5)) {
            Ok(_) => panic!("the timeout helper must stop a call that never finishes"),
            Err(timed_out) => timed_out,
        };
    assert!(
        !timed_out.running_generated_programs.is_empty(),
        "the hung generated program must be running before the timeout kill"
    );
    // `deadline` bounds waiting for the killed generated program to disappear from ps.
    let deadline: Instant = Instant::now() + Duration::from_secs(2);
    // `remaining` is the last surviving process id list in the timed-out process group.
    let mut remaining: Vec<u32> = generated_programs_in_group(timed_out.group_id)
        .expect("list the timed-out process group after ps answered the precheck");
    while !remaining.is_empty() && Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(20));
        remaining = generated_programs_in_group(timed_out.group_id)
            .expect("list the timed-out process group after ps answered the precheck");
    }
    if !remaining.is_empty() {
        // Clean up any process left by a broken timeout helper before failing the control.
        for pid in &remaining {
            let _ = Command::new("kill")
                .args(["-s", "KILL", "--", &pid.to_string()])
                .status();
        }
        panic!(
            "the timed-out call left generated programs running: {:?}",
            remaining
        );
    }
}

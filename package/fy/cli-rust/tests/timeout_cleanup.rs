//! What:
//!     Real-call control that a timed-out call kills the generated program as well as `rust-cli-fy`.
//! Why:
//!     A generated program waiting forever must not outlive the timeout test that started the call.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // timeout-cleanup.test.ts: start a hung call with a timeout and check no child process survives
//! ```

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
///     The control needs a future that never resolves and the timed-out process group.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { makeStandaloneCrate, runToolWithTimeoutGroup } from './support/mod.ts';
/// ```
use support::{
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
///     Finds generated call processes that belong to one process group.
/// Why:
///     Matching the group id finds a survivor wherever `CARGO_TARGET_DIR` placed its binary.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function survivingGeneratedPrograms(groupId: number): number[] {
///   return execFileSync('ps', ['-eo', 'pid=,pgid=,args='], { encoding: 'utf8' })
///     .split('\n').filter(line => Number(fields[1]) === groupId && line.includes('rust_cli_fy_call_'))
///     .map(line => Number(fields[0]));
/// }
/// ```
fn surviving_generated_programs(group_id: u32) -> Vec<u32> {
    // `output` captures every process id, process group id and command line.
    let output = Command::new("ps")
        .args(["-eo", "pid=,pgid=,args="])
        .output()
        .expect("run ps for the timeout-control process list");
    // `text` is the process table as text.
    let text: String = String::from_utf8_lossy(&output.stdout).into_owned();
    // `pids` collects matching generated-program process ids.
    let mut pids: Vec<u32> = Vec::new();
    for line in text.lines() {
        // `fields` reads pid,
        // pgid and the remaining command arguments.
        let fields: [&str; 2] = match line
            .split_whitespace()
            .take(2)
            .collect::<Vec<&str>>()
            .as_slice()
        {
            [pid_text, pgid_text] => [*pid_text, *pgid_text],
            _ => continue,
        };
        // `pgid` reads the second process table column.
        let pgid: u32 = match fields[1].parse() {
            Ok(pgid) => pgid,
            Err(_) => continue,
        };
        if pgid != group_id || !line.contains("rust_cli_fy_call_") {
            continue;
        }
        // `pid` reads the leading numeric process id.
        let pid: u32 = match fields[0].parse() {
            Ok(pid) => pid,
            Err(_) => continue,
        };
        if pid != std::process::id() {
            pids.push(pid);
        }
    }
    return pids;
}

/// What:
///     Checks that a timed-out call leaves no generated program process behind.
/// Why:
///     Killing only the tool leaves its generated program running;
///     the helper must kill the whole process group.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const result = catchPanic(() => runToolWithTimeout(folder, [manifest, 'hang'], 5_000));
/// expect(result).toBePanic();
/// const survivors = survivingGeneratedPrograms(folder);
/// survivors.forEach(pid => kill(pid));
/// expect(survivors).toEqual([]);
/// ```
#[test]
fn a_timed_out_call_leaves_no_generated_program() {
    let folder = make_standalone_crate(
        "timeout-process-group",
        "timeout-process-group",
        None,
        HANG_SOURCE,
    );
    let manifest: PathBuf = folder.path().join("Cargo.toml");
    let arguments: [&str; 2] = [path_text(&manifest), "hang"];
    // `group_id` is the timed-out call's process group id.
    let group_id: u32 =
        match run_tool_with_timeout_group(folder.path(), &arguments, Duration::from_secs(5)) {
            Ok(_) => panic!("the timeout helper must stop a call that never finishes"),
            Err(group_id) => group_id,
        };
    // `deadline` bounds waiting for the killed generated program to disappear from ps.
    let deadline: Instant = Instant::now() + Duration::from_secs(2);
    // `remaining` is the last surviving process id list in the timed-out process group.
    let mut remaining: Vec<u32> = surviving_generated_programs(group_id);
    while !remaining.is_empty() && Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(20));
        remaining = surviving_generated_programs(group_id);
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

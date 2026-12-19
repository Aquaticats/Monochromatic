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
///     and `run_tool_with_timeout` starts it.
/// Why:
///     The control needs a future that never resolves and the bounded runner.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { makeStandaloneCrate, runToolWithTimeout } from './support/mod.ts';
/// ```
use support::{
    make_standalone_crate,
    run_tool_with_timeout,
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
///     Finds generated call processes whose command line names a chosen fixture folder.
/// Why:
///     A surviving generated program still names its binary path inside the fixture target directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function survivingGeneratedPrograms(root: string): number[] {
///   return execFileSync('ps', ['-eo', 'pid,args'], { encoding: 'utf8' })
///     .split('\n').filter(line => line.includes(root) && line.includes('rust_cli_fy_call_'))
///     .map(line => Number(line.trim().split(/\s+/)[0]));
/// }
/// ```
fn surviving_generated_programs(fixture_root: &Path) -> Vec<u32> {
    // `root_text` filters process args to this test's fixture folder.
    let root_text: &str = path_text(fixture_root);
    // `output` captures the current process table with arguments.
    let output = Command::new("ps")
        .args(["-eo", "pid,args"])
        .output()
        .expect("run ps for the timeout-control process list");
    // `text` is the process table as text.
    let text: String = String::from_utf8_lossy(&output.stdout).into_owned();
    // `pids` collects matching generated-program process ids.
    let mut pids: Vec<u32> = Vec::new();
    for line in text.lines().skip(1) {
        // `args` checks the fixture path and generated binary name.
        let trimmed: &str = line.trim_start();
        let (pid_text, args_text) = match trimmed.split_once(' ') {
            Some((pid, args)) => (pid, args.trim_start()),
            None => continue,
        };
        if !args_text.contains(root_text) || !args_text.contains("rust_cli_fy_call_") {
            continue;
        }
        // `parse` reads the leading numeric process id.
        let pid: u32 = match pid_text.parse() {
            Ok(pid) => pid,
            Err(_) => continue,
        };
        pids.push(pid);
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
    // `result` catches the helper's timeout panic so the surviving process check can run.
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        return run_tool_with_timeout(folder.path(), &arguments, Duration::from_secs(5));
    }));
    assert!(
        result.is_err(),
        "the timeout helper must stop a call that never finishes"
    );
    // `deadline` bounds waiting for the killed generated program to disappear from ps.
    let deadline: Instant = Instant::now() + Duration::from_secs(2);
    // `remaining` is the last surviving process id list.
    let mut remaining: Vec<u32> = surviving_generated_programs(folder.path());
    while !remaining.is_empty() && Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(20));
        remaining = surviving_generated_programs(folder.path());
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

//! What:
//!     Real-call control that two concurrent calls on one crate cannot swap programs.
//! Why:
//!     Holding the entry lock until the program has started keeps a second call from replacing
//!     the binary path while the first call is between build and exec.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // program-swap.test.ts: delay the first exec with strace and start a second call during it
//! ```

use monochromatic_empty_home as _;

/// What:
///     Fixture builders and the tool runner shared by the integration tests.
/// Why:
///     The control needs a disposable crate and a way to start the built command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as support from './support/mod.ts';
/// ```
mod support;

/// What:
///     `fs` reads the generated script and finds its binary path.
/// Why:
///     The control polls the script for the first call and names the delayed binary path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readFileSync, readdirSync } from 'node:fs';
/// ```
use std::fs;
/// What:
///     `Path` is a borrowed path and `PathBuf` owns one.
/// Why:
///     Fixture,
///     script and binary paths are passed around the threads.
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
///     `Command` starts the strace-wrapped tool,
///     and `Output` holds its streams and status.
/// Why:
///     The first call is delayed under strace while the second call starts normally.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawnSync } from 'node:child_process';
/// ```
use std::process::{
    Command,
    Output,
};
/// What:
///     `thread` runs the delayed first call beside the second call.
/// Why:
///     Both calls must run at the same time to attempt a swap.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // worker_threads
/// ```
use std::thread;
/// What:
///     `Duration` and `Instant` bound the startup poll and the sleep between polls.
/// Why:
///     The poll waits for the first call to write its script without waiting forever.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Date.now() and setTimeout(ms)
/// ```
use std::time::{
    Duration,
    Instant,
};
/// What:
///     The shared fixture builder,
///     tool runner,
///     program path and inherited-target helper.
/// Why:
///     The control uses the built command and a disposable fixture crate.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { BIN, clearInheritedTargetDirectory, makeStandaloneCrate, runTool, SUCCESS_STATUS } from './support/mod.ts';
/// ```
use support::{
    BIN,
    SUCCESS_STATUS,
    clear_inherited_target_directory,
    make_standalone_crate,
    run_tool,
};

/// What:
///     `SWAP_DELAY` is how long strace delays the first call's execve.
/// Why:
///     The second call has time to acquire the lock and rebuild before the first execs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SWAP_DELAY = '2s';
/// ```
const SWAP_DELAY: &str = "2s";
/// What:
///     `STARTUP_POLL_MILLIS` is the pause between polls for the first call's generated script.
/// Why:
///     Polling quickly catches the short build window without busy spinning.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const STARTUP_POLL_MILLIS = 10;
/// ```
const STARTUP_POLL_MILLIS: u64 = 10;
/// What:
///     `STARTUP_DEADLINE_SECONDS` bounds the wait for the first call's script.
/// Why:
///     A broken build or hook must fail the control instead of hanging.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const STARTUP_DEADLINE_SECONDS = 10;
/// ```
const STARTUP_DEADLINE_SECONDS: u64 = 10;

/// What:
///     Finds the generated script and binary paths under a crate's target directory.
/// Why:
///     The strace path filter delays only the generated binary's execve.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function scriptAndBinary(crateRoot: string): { script: string; binary: string } {
///   const dirs = readdirSync(join(crateRoot, 'target/rust-cli-fy'));
///   const entry = join(crateRoot, 'target/rust-cli-fy', dirs[0]);
///   const script = readdirSync(entry).find(name => name.endsWith('.rs'));
///   return { script: join(entry, script), binary: join(crateRoot, 'target/debug', script.slice(0, -3)) };
/// }
/// ```
fn script_and_binary(crate_root: &Path) -> (PathBuf, PathBuf) {
    let entry_parent: PathBuf = crate_root.join("target/rust-cli-fy");
    let entry_directory: PathBuf = fs::read_dir(&entry_parent)
        .expect("list entry folders")
        .next()
        .expect("an entry exists")
        .expect("read entry folder")
        .path();
    let mut script_path: Option<PathBuf> = None;
    for entry in fs::read_dir(&entry_directory).expect("list entry files") {
        let path: PathBuf = entry.expect("read entry file").path();
        if path
            .extension()
            .is_some_and(|extension| return extension == "rs")
        {
            script_path = Some(path);
            break;
        }
    }
    let script: PathBuf = script_path.expect("the entry has a generated script");
    let stem: String = script
        .file_stem()
        .expect("the script has a stem")
        .to_string_lossy()
        .into_owned();
    let binary: PathBuf = crate_root
        .join("target/debug")
        .join(format!("{stem}{}", std::env::consts::EXE_SUFFIX));
    return (script, binary);
}

/// What:
///     Checks that a delayed first call and a simultaneous second call each run their own program.
/// Why:
///     Dropping the entry lock before the program starts lets the second call replace the binary path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(delayed.stdout).toBe('from alpha\n');
/// expect(second.stdout).toBe('from beta\n');
/// ```
#[test]
fn two_concurrent_calls_on_one_crate_cannot_swap_programs() {
    if Command::new("strace").arg("--version").output().is_err() {
        eprintln!("strace is unavailable; skipping the swap control");
        return;
    }
    let source: &str = "pub fn warmup() -> String {\n    return String::from(\"warm\");\n}\n\npub fn alpha() -> String {\n    return String::from(\"from alpha\");\n}\n\npub fn beta() -> String {\n    return String::from(\"from beta\");\n}\n";
    let folder = make_standalone_crate("program-swap", "program-swap", None, source);
    let manifest: PathBuf = folder.path().join("Cargo.toml");
    let manifest_text: &str = manifest.to_str().expect("manifest path is UTF-8");
    let warmup: Output = run_tool(folder.path(), &[manifest_text, "warmup"]);
    assert_eq!(warmup.status.code(), Some(SUCCESS_STATUS));
    let (script_path, binary_path) = script_and_binary(folder.path());
    let folder_path: PathBuf = folder.path().to_path_buf();
    let strace_log: PathBuf = folder.path().join("strace.log");
    let binary_text: String = binary_path.to_string_lossy().into_owned();
    let manifest_owned: String = manifest_text.to_owned();
    let strace_log_text: String = strace_log.to_string_lossy().into_owned();
    let folder_for_thread: PathBuf = folder_path.clone();
    let injected: String = format!("--inject=execve:delay_enter={SWAP_DELAY}");
    let first = thread::spawn(move || {
        // `command` starts strace around the built tool so the delayed call is the one traced.
        let mut command = Command::new("strace");
        command
            .args([
                "-f",
                "-o",
                strace_log_text.as_str(),
                "-P",
                binary_text.as_str(),
                injected.as_str(),
                BIN,
                manifest_owned.as_str(),
                "alpha",
            ])
            .current_dir(&folder_for_thread)
            .env("CARGO_NET_OFFLINE", "true");
        // What: remove an inherited target folder so the fixture keeps its own.
        // Why: the test finds the generated script and binary under the fixture's own `target` folder.
        clear_inherited_target_directory(&mut command);
        return command
            .output()
            .expect("start the delayed rust-cli-fy call");
    });
    let deadline: Instant = Instant::now() + Duration::from_secs(STARTUP_DEADLINE_SECONDS);
    loop {
        let script_text: String = fs::read_to_string(&script_path).unwrap_or_default();
        if script_text.contains("::alpha(") {
            break;
        }
        assert!(
            Instant::now() < deadline,
            "the first call did not write its script"
        );
        thread::sleep(Duration::from_millis(STARTUP_POLL_MILLIS));
    }
    let second: Output = run_tool(folder.path(), &[manifest_text, "beta"]);
    let first_output: Output = first.join().expect("the delayed call thread ends");
    assert_eq!(
        first_output.status.code(),
        Some(SUCCESS_STATUS),
        "alpha failed: {}",
        String::from_utf8_lossy(&first_output.stderr)
    );
    assert_eq!(
        String::from_utf8_lossy(&first_output.stdout),
        "from alpha\n",
        "the first call ran its own program"
    );
    assert_eq!(
        second.status.code(),
        Some(SUCCESS_STATUS),
        "beta failed: {}",
        String::from_utf8_lossy(&second.stderr)
    );
    assert_eq!(
        String::from_utf8_lossy(&second.stdout),
        "from beta\n",
        "the second call ran its own program"
    );
}

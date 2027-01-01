//! What:
//!     Real-call controls for choosing the Tokio runtime flavor and rejecting unusable Tokio packages.
//! Why:
//!     Path Tokio,
//!     Tokio 0.2,
//!     multi-thread Tokio and runtime-bound plain functions only show at the real Cargo boundary.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // async-runtime-selection.test.ts: spawn the built rust-cli-fy against runtime-shape fixtures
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
///     `fs` reads generated scripts and lists entry folders.
/// Why:
///     The controls check the executor source and dependency the call compiled.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readdirSync, readFileSync } from 'node:fs';
/// ```
use std::fs;
/// What:
///     `Path` is a borrowed path and `PathBuf` owns one.
/// Why:
///     Fixture roots and generated entry files are joined as paths.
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
///     `Duration` bounds the lost-wakeup control's run.
/// Why:
///     A missing notification must fail the test instead of hanging forever.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: milliseconds as a number.
/// ```
use std::time::Duration;
/// What:
///     The shared fixture builders and tool runners.
/// Why:
///     The controls use one crate shape and one process helper.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FAILURE_STATUS, SUCCESS_STATUS, fixtureFolder, makeStandaloneCrateWithDependencies, runTool, runToolWithTimeout, writeCrateAt } from './support/mod.ts';
/// ```
use support::{
    SUCCESS_STATUS,
    fixture_folder,
    make_standalone_crate,
    make_standalone_crate_with_dependencies,
    run_tool,
    run_tool_with_timeout,
    write_crate_at,
};

/// What:
///     The Tokio 0.2 dependency section a crate can build with time and rt-core.
/// Why:
///     Older registry Tokio must keep using the standard executor after the generated program leaves its dependency alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TOKIO_OLD_MANIFEST = '\\n[dependencies]\\ntokio = { version = "0.2", default-features = false, features = ["time", "rt-core"] }\\n';
/// ```
const TOKIO_OLD_MANIFEST: &str = "\n[dependencies]\ntokio = { version = \"0.2\", default-features = false, features = [\"time\", \"rt-core\"] }\n";

/// What:
///     The multi-thread Tokio dependency section.
/// Why:
///     The resolved `rt-multi-thread` feature selects the multi-thread runtime and enables `block_in_place`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TOKIO_MULTI_THREAD_MANIFEST = '\\n[dependencies]\\ntokio = { version = "1", features = ["rt", "rt-multi-thread", "time"] }\\n';
/// ```
const TOKIO_MULTI_THREAD_MANIFEST: &str = "\n[dependencies]\ntokio = { version = \"1\", features = [\"rt\", \"rt-multi-thread\", \"time\"] }\n";

/// What:
///     The current-thread Tokio dependency section.
/// Why:
///     The runtime-bound plain function fixture needs Tokio's spawn and timer APIs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TOKIO_TIME_MANIFEST = '\\n[dependencies]\\ntokio = { version = "1", features = ["rt", "time"] }\\n';
/// ```
const TOKIO_TIME_MANIFEST: &str =
    "\n[dependencies]\ntokio = { version = \"1\", features = [\"rt\", \"time\"] }\n";

/// What:
///     The multi-thread async source that checks the runtime flavor and calls `block_in_place`.
/// Why:
///     `block_in_place` panics on a current-thread runtime and the flavor reports which builder ran.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MULTI_THREAD_SOURCE = `
///   export async function inBlockInPlace() { return tokio.task.blockInPlace(() => 4); }
///   export async function flavor() { return String(tokio.runtime.Handle.current().runtimeFlavor()); }
/// `;
/// ```
const MULTI_THREAD_SOURCE: &str = "pub async fn in_block_in_place() -> u32 {\n    return tokio::task::block_in_place(|| 4);\n}\n\npub async fn flavor() -> String {\n    return format!(\"{:?}\", tokio::runtime::Handle::current().runtime_flavor());\n}\n";

/// What:
///     The Tokio source whose plain functions return runtime-bound futures.
/// Why:
///     Calling them outside a runtime must panic,
///     while an async block expression evaluates and awaits them on the runtime.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PLAIN_FUTURE_SOURCE = `
///   export function job() { return tokio.spawn(async () => 5); }
///   export function sleeper() { return tokio.time.sleep(1); }
/// `;
/// ```
const PLAIN_FUTURE_SOURCE: &str = "use std::time::Duration;\n\npub fn job() -> tokio::task::JoinHandle<u32> {\n    return tokio::spawn(async { 5 });\n}\n\npub fn sleeper() -> tokio::time::Sleep {\n    return tokio::time::sleep(Duration::from_millis(1));\n}\n";

/// What:
///     The standard-executor source whose future parks inside `poll` after spawning its waker thread.
/// Why:
///     The nested park consumes the unpark token,
///     so only the notified flag prevents a lost wakeup.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PARK_INSIDE_POLL_SOURCE = `
///   export function parkInsidePoll() {
///     // spawn a thread that wakes after 50ms, then park_timeout(300ms) inside poll, return pending
///   }
/// `;
/// ```
const PARK_INSIDE_POLL_SOURCE: &str = "use std::future::Future;\nuse std::pin::Pin;\nuse std::task::{Context, Poll};\nuse std::time::Duration;\n\nstruct ParkOnce(bool);\n\nimpl Future for ParkOnce {\n    type Output = String;\n\n    fn poll(mut self: Pin<&mut Self>, context: &mut Context<'_>) -> Poll<String> {\n        if self.0 {\n            return Poll::Ready(String::from(\"done\"));\n        }\n        self.0 = true;\n        let waker = context.waker().clone();\n        std::thread::spawn(move || {\n            std::thread::sleep(Duration::from_millis(50));\n            waker.wake();\n        });\n        std::thread::park_timeout(Duration::from_millis(300));\n        return Poll::Pending;\n    }\n}\n\npub fn park_inside_poll() -> impl Future<Output = String> {\n    return ParkOnce(false);\n}\n";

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
///     Runs one expression call against a fixture crate.
/// Why:
///     Expression controls share the same manifest and `--expr` argument order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runExpression(folder: string, manifest: string, expression: string): Output {
///   return runTool(folder, [manifest, '--expr', expression]);
/// }
/// ```
fn run_expression(
    cwd: &Path,
    manifest: &Path,
    expression: &str,
) -> Output {
    return run_tool(cwd, &[path_text(manifest), "--expr", expression]);
}

/// What:
///     Reads the single generated script under a fixture crate's target directory.
/// Why:
///     The runtime flavor controls check which builder the call compiled.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function generatedScriptSource(crateRoot: string): string { ... }
/// ```
fn generated_script_source(crate_root: &Path) -> String {
    let parent: PathBuf = crate_root.join("target/rust-cli-fy");
    let mut entries = fs::read_dir(&parent).expect("list generated entry folders");
    let entry: PathBuf = entries
        .next()
        .expect("one generated entry folder exists")
        .expect("read the generated entry folder")
        .path();
    for file in fs::read_dir(&entry).expect("list generated entry files") {
        let path: PathBuf = file.expect("read generated entry file").path();
        if path
            .extension()
            .is_some_and(|extension| return extension == "rs")
        {
            return fs::read_to_string(&path).expect("read the generated script");
        }
    }
    panic!("the generated entry has a script");
}

/// What:
///     Checks that a path Tokio 1.x dependency keeps the standard executor and the call succeeds.
/// Why:
///     A path dependency cannot be pinned as a crates.io dependency,
///     and main handled this plain call before async support.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(runTool(root, [outer, 'plain_sync']).stdout).toBe('sync\n');
/// expect(script).not.toContain('tokio = { version =');
/// ```
#[test]
fn a_path_tokio_dependency_uses_the_standard_executor() {
    let root = fixture_folder("path-tokio");
    let tokio_folder: PathBuf = root.path().join("tokio");
    write_crate_at(
        &tokio_folder,
        "[package]\nname = \"tokio\"\nversion = \"1.54.2\"\nedition = \"2024\"\n",
        "pub fn marker() -> &'static str {\n    return \"path-tokio\";\n}\n",
    );
    let outer_folder: PathBuf = root.path().join("outer");
    let manifest: PathBuf = write_crate_at(
        &outer_folder,
        "[package]\nname = \"path-tokio-outer\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[workspace]\n\n[dependencies]\ntokio = { path = \"../tokio\", version = \"1.54.2\" }\n",
        "pub fn plain_sync() -> String {\n    return String::from(\"sync\");\n}\n",
    );
    let output: Output = run_tool(root.path(), &[path_text(&manifest), "plain_sync"]);
    assert_eq!(
        output.status.code(),
        Some(SUCCESS_STATUS),
        "call failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(String::from_utf8_lossy(&output.stdout), "sync\n");
    let script: String = generated_script_source(&outer_folder);
    assert!(!script.contains("tokio = { version ="));
    assert!(script.contains("RustCliFyThreadWaker"));
}

/// What:
///     Checks that a registry Tokio 0.2 dependency keeps the standard executor and the call succeeds.
/// Why:
///     Tokio 0.2 does not have the `rt` feature the generated Tokio 1.x dependency requests.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(runTool(folder, [manifest, 'plain_sync']).stdout).toBe('sync\n');
/// expect(script).not.toContain('tokio = { version =');
/// ```
#[test]
fn a_tokio_zero_point_two_dependency_uses_the_standard_executor() {
    let folder = make_standalone_crate_with_dependencies(
        "old-tokio",
        "old-tokio",
        "pub fn plain_sync() -> String {\n    return String::from(\"sync\");\n}\n",
        TOKIO_OLD_MANIFEST,
    );
    let manifest: PathBuf = folder.path().join("Cargo.toml");
    let output: Output = run_tool(folder.path(), &[path_text(&manifest), "plain_sync"]);
    assert_eq!(
        output.status.code(),
        Some(SUCCESS_STATUS),
        "call failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(String::from_utf8_lossy(&output.stdout), "sync\n");
    let script: String = generated_script_source(folder.path());
    assert!(!script.contains("tokio = { version ="));
    assert!(script.contains("RustCliFyThreadWaker"));
}

/// What:
///     Checks that an `rt-multi-thread` crate gets the multi-thread runtime and can call `block_in_place`.
/// Why:
///     A current-thread runtime panics in `block_in_place` and reports the wrong flavor.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(runTool(folder, [manifest, 'in_block_in_place']).stdout).toBe('4\n');
/// expect(runTool(folder, [manifest, 'flavor']).stdout).toBe('MultiThread\n');
/// expect(script).toContain('Builder::new_multi_thread');
/// ```
#[test]
fn a_multi_thread_tokio_crate_runs_block_in_place_on_the_multi_thread_runtime() {
    let folder = make_standalone_crate_with_dependencies(
        "multi-thread-tokio",
        "multi-thread-tokio",
        MULTI_THREAD_SOURCE,
        TOKIO_MULTI_THREAD_MANIFEST,
    );
    let manifest: PathBuf = folder.path().join("Cargo.toml");
    for (function, expected_stdout) in [("in_block_in_place", "4\n"), ("flavor", "MultiThread\n")] {
        let output: Output = run_tool(folder.path(), &[path_text(&manifest), function]);
        assert_eq!(
            output.status.code(),
            Some(SUCCESS_STATUS),
            "{function} failed: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert_eq!(String::from_utf8_lossy(&output.stdout), expected_stdout);
    }
    let script: String = generated_script_source(folder.path());
    assert!(script.contains("default-features = false, features = [\"rt\", \"rt-multi-thread\"]"));
    assert!(script.contains("::tokio::runtime::Builder::new_multi_thread"));
    assert!(!script.contains("new_current_thread"));
}

/// What:
///     Checks that plain functions returning runtime-bound futures panic outside the runtime,
///     and that an `async { ... }` expression runs them on the runtime.
/// Why:
///     A plain function stays outside any runtime by owner decision,
///     while wrapping its call in an async expression requests the runtime.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(runTool(folder, [manifest, 'job']).status).toBe(101);
/// expect(runTool(folder, [manifest, 'sleeper']).status).toBe(101);
/// expect(runExpression(folder, manifest, 'async { job().await.unwrap() }').stdout).toBe('5\n');
/// expect(runExpression(folder, manifest, 'async { sleeper().await; 7 }').stdout).toBe('7\n');
/// ```
#[test]
fn a_plain_function_returning_a_runtime_bound_future_panics_until_wrapped_in_an_async_block() {
    let folder = make_standalone_crate_with_dependencies(
        "plain-runtime-future",
        "plain-runtime-future",
        PLAIN_FUTURE_SOURCE,
        TOKIO_TIME_MANIFEST,
    );
    let manifest: PathBuf = folder.path().join("Cargo.toml");
    for function in ["job", "sleeper"] {
        let output: Output = run_tool(folder.path(), &[path_text(&manifest), function]);
        assert_eq!(
            output.status.code(),
            Some(101),
            "{function} outside the runtime must panic: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        let stderr: String = String::from_utf8_lossy(&output.stderr).into_owned();
        assert!(
            stderr.contains("no reactor running"),
            "{function} panic names the missing runtime: {stderr}"
        );
    }
    let job_output: Output =
        run_expression(folder.path(), &manifest, "async { job().await.unwrap() }");
    assert_eq!(
        job_output.status.code(),
        Some(SUCCESS_STATUS),
        "async job failed: {}",
        String::from_utf8_lossy(&job_output.stderr)
    );
    assert_eq!(String::from_utf8_lossy(&job_output.stdout), "5\n");
    let sleeper_output: Output =
        run_expression(folder.path(), &manifest, "async { sleeper().await; 7 }");
    assert_eq!(
        sleeper_output.status.code(),
        Some(SUCCESS_STATUS),
        "async sleeper failed: {}",
        String::from_utf8_lossy(&sleeper_output.stderr)
    );
    assert_eq!(String::from_utf8_lossy(&sleeper_output.stdout), "7\n");
}

/// What:
///     Checks that a park inside `poll` does not lose the waker notification in the standard executor.
/// Why:
///     The nested park consumes the unpark token,
///     so the notified flag must keep the executor polling.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(runToolWithTimeout(folder, [manifest, 'park_inside_poll'], 20_000).stdout).toBe('done\n');
/// ```
#[test]
fn a_park_inside_poll_does_not_lose_the_standard_executor_wakeup() {
    let folder = make_standalone_crate("lost-wakeup", "lost-wakeup", None, PARK_INSIDE_POLL_SOURCE);
    let manifest: PathBuf = folder.path().join("Cargo.toml");
    let output: Output = run_tool_with_timeout(
        folder.path(),
        &[path_text(&manifest), "park_inside_poll"],
        Duration::from_secs(20),
    );
    assert_eq!(
        output.status.code(),
        Some(SUCCESS_STATUS),
        "park_inside_poll failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(String::from_utf8_lossy(&output.stdout), "done\n");
    assert_eq!(String::from_utf8_lossy(&output.stderr), "");
}

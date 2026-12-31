//! What:
//!     Real-call controls for awaiting async functions and returning plain values in `rust-cli-fy`.
//! Why:
//!     The compiler's future detection,
//!     the standard-library executor,
//!     the called crate's locked Tokio runtime,
//!     and the plain-call no-runtime rule only show at the binary boundary with real crates.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // async-calls.test.ts: spawn the built rust-cli-fy against async fixture crates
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
///     `fs` reads generated scripts and locks and lists generated entry folders.
/// Why:
///     The Tokio controls check the exact dependency and that lock entries stayed unchanged.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readdirSync, readFileSync } from 'node:fs';
/// ```
use std::fs;
/// What:
///     `Path` is a borrowed filesystem path and `PathBuf` owns one.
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
///     The shared fixture builders and tool runner.
/// Why:
///     The controls use one crate shape and one process helper.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FAILURE_STATUS, SUCCESS_STATUS, makeStandaloneCrate, makeStandaloneCrateWithDependencies, runTool } from './support/mod.ts';
/// ```
use support::{
    FAILURE_STATUS,
    SUCCESS_STATUS,
    make_standalone_crate,
    make_standalone_crate_with_dependencies,
    run_tool,
};

/// What:
///     A crate without Tokio whose async function yields once before answering.
/// Why:
///     The standard-library executor must keep polling and wake from a pending future,
///     not assume a future finishes on its first poll.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NO_TOKIO_SOURCE = `
///   class YieldOnce { ... }
///   export async function greet(name: string): Promise<string> { await new YieldOnce(); return 'hello ' + name; }
/// `;
/// ```
const NO_TOKIO_SOURCE: &str = "use std::future::Future;\nuse std::pin::Pin;\nuse std::task::{Context, Poll};\n\nstruct YieldOnce(bool);\n\nimpl Future for YieldOnce {\n    type Output = ();\n\n    fn poll(mut self: Pin<&mut Self>, context: &mut Context<'_>) -> Poll<()> {\n        if self.0 {\n            return Poll::Ready(());\n        }\n        self.0 = true;\n        context.waker().wake_by_ref();\n        return Poll::Pending;\n    }\n}\n\npub async fn greet(name: &str) -> String {\n    YieldOnce(false).await;\n    return format!(\"hello {name}\");\n}\n";

/// What:
///     A crate without Tokio whose async functions return `Result::Ok` and `Result::Err`.
/// Why:
///     The awaited value must reach the same Result printer and exit status as a plain return value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ASYNC_RESULT_SOURCE = `
///   export async function accept(): Promise<Result<string, string>> { return Ok('accepted'); }
///   export async function refuse(): Promise<Result<string, string>> { return Err('refused'); }
/// `;
/// ```
const ASYNC_RESULT_SOURCE: &str = "pub async fn accept() -> Result<String, String> {\n    return Ok(String::from(\"accepted\"));\n}\n\npub async fn refuse() -> Result<String, String> {\n    return Err(String::from(\"refused\"));\n}\n";

/// What:
///     A crate whose library uses Tokio's timer and asks whether a runtime context is active.
/// Why:
///     The timer future needs a Tokio runtime,
///     and the plain function must see no runtime even in a Tokio crate.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TOKIO_SOURCE = `
///   export async function wakeAfterDelay() { await tokio.time.sleep(1).await; return 'woke'; }
///   export async function hasRuntime() { return tokio.runtime.Handle.tryCurrent().isOk(); }
///   export function plainRuntimeState() { return tokio.runtime.Handle.tryCurrent().isOk() ? 'inside' : 'outside'; }
/// `;
/// ```
const TOKIO_SOURCE: &str = "pub async fn wake_after_delay() -> String {\n    tokio::time::sleep(std::time::Duration::from_millis(1)).await;\n    return String::from(\"woke\");\n}\n\npub async fn has_runtime() -> bool {\n    return tokio::runtime::Handle::try_current().is_ok();\n}\n\npub async fn flavor() -> String {\n    return format!(\"{:?}\", tokio::runtime::Handle::current().runtime_flavor());\n}\n\npub fn plain_runtime_state() -> &'static str {\n    if tokio::runtime::Handle::try_current().is_ok() {\n        return \"inside\";\n    }\n    return \"outside\";\n}\n";

/// What:
///     The manifest dependency section that declares Tokio as a direct normal dependency.
/// Why:
///     The crate's library needs Tokio's runtime and time features for its timer future.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TOKIO_DEPENDENCY_MANIFEST = '\n[dependencies]\ntokio = { version = "1", features = ["rt", "time"] }\n';
/// ```
const TOKIO_DEPENDENCY_MANIFEST: &str =
    "\n[dependencies]\ntokio = { version = \"1\", features = [\"rt\", \"time\"] }\n";

/// What:
///     The manifest section that declares Tokio only as a development dependency.
/// Why:
///     A dev dependency never enters the library,
///     so the generated program must use the standard executor.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DEV_TOKIO_MANIFEST = '\n[dev-dependencies]\ntokio = { version = "1" }\n';
/// ```
const DEV_TOKIO_MANIFEST: &str = "\n[dev-dependencies]\ntokio = { version = \"1\" }\n";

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
///     The Tokio controls check the dependency and runtime code the call actually compiled.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function generatedScriptSource(crateRoot: string): string {
///   const entry = readdirSync(join(crateRoot, 'target/rust-cli-fy'))[0];
///   const script = readdirSync(join(crateRoot, 'target/rust-cli-fy', entry)).find(name => name.endsWith('.rs'));
///   return readFileSync(..., 'utf8');
/// }
/// ```
fn generated_script_source(crate_root: &Path) -> String {
    let entry: PathBuf = generated_entry_directory(crate_root);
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
///     Finds the single generated entry folder under a fixture crate's target directory.
/// Why:
///     Both the generated script and the verified entry lock live in that folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function generatedEntryDirectory(crateRoot: string): string {
///   const entries = readdirSync(join(crateRoot, 'target/rust-cli-fy'));
///   return join(crateRoot, 'target/rust-cli-fy', entries[0]);
/// }
/// ```
fn generated_entry_directory(crate_root: &Path) -> PathBuf {
    let parent: PathBuf = crate_root.join("target/rust-cli-fy");
    let mut entries = fs::read_dir(&parent).expect("list generated entry folders");
    let entry = entries
        .next()
        .expect("one generated entry folder exists")
        .expect("read the generated entry folder");
    assert!(
        entries.next().is_none(),
        "one crate keeps one generated entry folder"
    );
    return entry.path();
}

/// What:
///     Collects package blocks of a Cargo.lock without the generated script's own root block.
/// Why:
///     Adding the `rt` feature to the generated Tokio dependency must change no locked dependency entry.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function lockPackageBlocks(lockText: string): string[] {
///   return lockText.split('[[package]]').slice(1)
///     .filter(block => !block.includes('name = "rust_cli_fy_call_'))
///     .map(block => block.trim()).sort();
/// }
/// ```
fn lock_package_blocks(lock_text: &str) -> Vec<String> {
    // `records` collects every package block except the generated script's root package.
    let mut records: Vec<String> = Vec::new();
    for block in lock_text.split("[[package]]").skip(1) {
        let trimmed: &str = block.trim();
        if trimmed
            .lines()
            .any(|line| return line.starts_with("name = \"rust_cli_fy_call_"))
        {
            continue;
        }
        records.push(String::from(trimmed));
    }
    records.sort();
    return records;
}

/// What:
///     Reads the first `version` line following the `tokio` package name in a Cargo.lock.
/// Why:
///     The expected generated Tokio dependency version comes from the fixture's own lock,
///     not from a copied version string.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function lockedTokioVersion(lockText: string): string {
///   const lines = lockText.split('\n');
///   for (let i = 0; i < lines.length; i++) if (lines[i] === 'name = "tokio"') return lines[i + 1].split('"')[1];
///   throw new Error('tokio is locked');
/// }
/// ```
fn locked_tokio_version(lock_text: &str) -> String {
    // `lines` walks the lockfile lines so the version line directly after the name can be read.
    let mut lines = lock_text.lines();
    while let Some(line) = lines.next() {
        if line == "name = \"tokio\"" {
            // `next` reads the version line that Cargo writes after every package name.
            let version_line: &str = lines.next().expect("tokio package has a version line");
            // `strip_prefix` and `strip_suffix` remove the TOML string syntax around the version.
            let value: &str = version_line
                .strip_prefix("version = \"")
                .expect("tokio version line uses TOML string syntax");
            return String::from(
                value
                    .strip_suffix('"')
                    .expect("the version string is closed"),
            );
        }
    }
    panic!("the fixture lock pins tokio");
}

/// What:
///     Checks that an async function in a crate without Tokio is awaited on the standard executor.
/// Why:
///     The word and expression forms both await a future,
///     and a pending future proves the standard executor parks and re-polls it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(runTool(folder, [manifest, 'greet', 'world']).stdout).toBe('hello world\n');
/// expect(runExpression(folder, manifest, 'greet("world")').stdout).toBe('hello world\n');
/// expect(runExpression(folder, manifest, 'async { 40 + 2 }').stdout).toBe('42\n');
/// ```
#[test]
fn an_async_function_without_tokio_is_awaited() {
    let folder = make_standalone_crate("async-no-tokio", "async-no-tokio", None, NO_TOKIO_SOURCE);
    let manifest: PathBuf = folder.path().join("Cargo.toml");
    let word_output: Output = run_tool(folder.path(), &[path_text(&manifest), "greet", "world"]);
    assert_eq!(
        word_output.status.code(),
        Some(SUCCESS_STATUS),
        "word call failed: {}",
        String::from_utf8_lossy(&word_output.stderr)
    );
    assert_eq!(
        String::from_utf8_lossy(&word_output.stdout),
        "hello world\n"
    );
    assert_eq!(String::from_utf8_lossy(&word_output.stderr), "");
    let expression_cases: [(&str, &str); 2] = [
        ("greet(\"world\")", "hello world\n"),
        ("async { 40 + 2 }", "42\n"),
    ];
    for (expression, expected_stdout) in expression_cases {
        let output: Output = run_expression(folder.path(), &manifest, expression);
        assert_eq!(
            output.status.code(),
            Some(SUCCESS_STATUS),
            "{expression} failed: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert_eq!(String::from_utf8_lossy(&output.stdout), expected_stdout);
        assert_eq!(String::from_utf8_lossy(&output.stderr), "");
    }
    let script: String = generated_script_source(folder.path());
    assert!(script.contains("RustCliFyThreadWaker"));
    assert!(!script.contains("tokio = { version ="));
}

/// What:
///     Checks that an async function in a Tokio crate awaits on the crate's locked Tokio runtime.
/// Why:
///     A Tokio timer future needs a Tokio runtime,
///     and the generated manifest must depend on the exact locked Tokio version with only the runtime feature.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(runTool(folder, [manifest, 'wake_after_delay']).stdout).toBe('woke\n');
/// expect(runTool(folder, [manifest, 'has_runtime']).stdout).toBe('true\n');
/// expect(runExpression(folder, manifest, 'wake_after_delay()').stdout).toBe('woke\n');
/// expect(script).toContain(`tokio = { version = "=${lockedVersion}", default-features = false, features = ["rt"] }`);
/// expect(lockPackageBlocks(entryLock)).toEqual(lockPackageBlocks(sourceLock));
/// ```
#[test]
fn an_async_function_in_a_tokio_crate_uses_the_locked_tokio_runtime() {
    let folder = make_standalone_crate_with_dependencies(
        "async-tokio",
        "async-tokio",
        TOKIO_SOURCE,
        TOKIO_DEPENDENCY_MANIFEST,
    );
    let manifest: PathBuf = folder.path().join("Cargo.toml");
    for (function, expected_stdout) in [
        ("wake_after_delay", "woke\n"),
        ("has_runtime", "true\n"),
        ("flavor", "CurrentThread\n"),
    ] {
        let output: Output = run_tool(folder.path(), &[path_text(&manifest), function]);
        assert_eq!(
            output.status.code(),
            Some(SUCCESS_STATUS),
            "{function} failed: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert_eq!(String::from_utf8_lossy(&output.stdout), expected_stdout);
        assert_eq!(String::from_utf8_lossy(&output.stderr), "");
    }
    let expression_output: Output = run_expression(folder.path(), &manifest, "wake_after_delay()");
    assert_eq!(
        expression_output.status.code(),
        Some(SUCCESS_STATUS),
        "expression call failed: {}",
        String::from_utf8_lossy(&expression_output.stderr)
    );
    assert_eq!(String::from_utf8_lossy(&expression_output.stdout), "woke\n");
    assert_eq!(String::from_utf8_lossy(&expression_output.stderr), "");
    let source_lock: String =
        fs::read_to_string(folder.path().join("Cargo.lock")).expect("read the fixture Cargo.lock");
    let locked_version: String = locked_tokio_version(&source_lock);
    let script: String = generated_script_source(folder.path());
    let expected_dependency: String = format!(
        "tokio = {{ version = \"={locked_version}\", default-features = false, features = [\"rt\"] }}"
    );
    assert!(
        script.contains(&expected_dependency),
        "the generated script names the locked Tokio dependency: {script}"
    );
    assert!(script.contains("::tokio::runtime::Builder::new_current_thread"));
    assert!(!script.contains("new_multi_thread"));
    let entry_lock: String =
        fs::read_to_string(generated_entry_directory(folder.path()).join("Cargo.lock"))
            .expect("read the generated entry Cargo.lock");
    assert_eq!(
        lock_package_blocks(&entry_lock),
        lock_package_blocks(&source_lock),
        "adding the Tokio runtime feature changed no lock entry"
    );
}

/// What:
///     Checks that a Tokio crate's plain function runs outside any Tokio runtime.
/// Why:
///     Only a future is awaited inside a runtime;
///     a plain call must still see no current Tokio handle.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(runTool(folder, [manifest, 'plain_runtime_state']).stdout).toBe('outside\n');
/// expect(runExpression(folder, manifest, 'plain_runtime_state()').stdout).toBe('outside\n');
/// ```
#[test]
fn a_plain_function_in_a_tokio_crate_runs_outside_any_runtime() {
    let folder = make_standalone_crate_with_dependencies(
        "plain-in-tokio",
        "plain-in-tokio",
        TOKIO_SOURCE,
        TOKIO_DEPENDENCY_MANIFEST,
    );
    let manifest: PathBuf = folder.path().join("Cargo.toml");
    let word_output: Output = run_tool(
        folder.path(),
        &[path_text(&manifest), "plain_runtime_state"],
    );
    assert_eq!(
        word_output.status.code(),
        Some(SUCCESS_STATUS),
        "word call failed: {}",
        String::from_utf8_lossy(&word_output.stderr)
    );
    assert_eq!(String::from_utf8_lossy(&word_output.stdout), "outside\n");
    assert_eq!(String::from_utf8_lossy(&word_output.stderr), "");
    let expression_output: Output =
        run_expression(folder.path(), &manifest, "plain_runtime_state()");
    assert_eq!(
        expression_output.status.code(),
        Some(SUCCESS_STATUS),
        "expression call failed: {}",
        String::from_utf8_lossy(&expression_output.stderr)
    );
    assert_eq!(
        String::from_utf8_lossy(&expression_output.stdout),
        "outside\n"
    );
    assert_eq!(String::from_utf8_lossy(&expression_output.stderr), "");
}

/// What:
///     Checks that an awaited `Result::Err` still prints on stderr and exits nonzero.
/// Why:
///     Awaiting a future must hand its output to the shared Result printer rather than unwrap it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(runTool(folder, [manifest, 'accept']).stdout).toBe('accepted\n');
/// expect(runTool(folder, [manifest, 'refuse']).status).toBe(1);
/// expect(runTool(folder, [manifest, 'refuse']).stderr).toBe('refused\n');
/// expect(runExpression(folder, manifest, 'refuse()').stderr).toBe('refused\n');
/// ```
#[test]
fn an_awaited_result_keeps_its_exit_status() {
    let folder = make_standalone_crate("async-result", "async-result", None, ASYNC_RESULT_SOURCE);
    let manifest: PathBuf = folder.path().join("Cargo.toml");
    let accepted: Output = run_tool(folder.path(), &[path_text(&manifest), "accept"]);
    assert_eq!(accepted.status.code(), Some(SUCCESS_STATUS));
    assert_eq!(String::from_utf8_lossy(&accepted.stdout), "accepted\n");
    assert_eq!(String::from_utf8_lossy(&accepted.stderr), "");
    let refused: Output = run_tool(folder.path(), &[path_text(&manifest), "refuse"]);
    assert_eq!(refused.status.code(), Some(FAILURE_STATUS));
    assert_eq!(String::from_utf8_lossy(&refused.stdout), "");
    assert_eq!(String::from_utf8_lossy(&refused.stderr), "refused\n");
    let refused_expression: Output = run_expression(folder.path(), &manifest, "refuse()");
    assert_eq!(refused_expression.status.code(), Some(FAILURE_STATUS));
    assert_eq!(String::from_utf8_lossy(&refused_expression.stdout), "");
    assert_eq!(
        String::from_utf8_lossy(&refused_expression.stderr),
        "refused\n"
    );
}

/// What:
///     Checks that a Tokio dev dependency does not select the Tokio runtime.
/// Why:
///     Only a direct normal Tokio dependency means the library uses Tokio;
///     a dev dependency stays out of the library and needs no Tokio build for the call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(runTool(folder, [manifest, 'plain_async']).stdout).toBe('ready\n');
/// expect(script).not.toContain('tokio = { version =');
/// expect(script).toContain('RustCliFyThreadWaker');
/// ```
#[test]
fn a_tokio_dev_dependency_does_not_select_the_tokio_runtime() {
    let folder = make_standalone_crate_with_dependencies(
        "dev-tokio",
        "dev-tokio",
        "pub async fn plain_async() -> String {\n    return String::from(\"ready\");\n}\n",
        DEV_TOKIO_MANIFEST,
    );
    let manifest: PathBuf = folder.path().join("Cargo.toml");
    let output: Output = run_tool(folder.path(), &[path_text(&manifest), "plain_async"]);
    assert_eq!(
        output.status.code(),
        Some(SUCCESS_STATUS),
        "dev dependency call failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(String::from_utf8_lossy(&output.stdout), "ready\n");
    assert_eq!(String::from_utf8_lossy(&output.stderr), "");
    let script: String = generated_script_source(folder.path());
    assert!(!script.contains("tokio = { version ="));
    assert!(script.contains("RustCliFyThreadWaker"));
}

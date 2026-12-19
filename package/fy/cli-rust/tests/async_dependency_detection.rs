//! What:
//!     Real-call controls for how `rust-cli-fy` finds Tokio in the called crate's resolved host dependency graph.
//! Why:
//!     Transitive,
//!     optional,
//!     target-specific,
//!     build,
//!     renamed and workspace-inherited dependencies only work at the real Cargo boundary.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // async-dependency-detection.test.ts: spawn the built rust-cli-fy against dependency graph fixtures
//! ```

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
///     `fs` reads generated scripts and locks and writes build-script fixtures.
/// Why:
///     The controls inspect the generated manifest and compare entry lock entries.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readdirSync, readFileSync, writeFileSync } from 'node:fs';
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
///     The shared fixture builders and tool runner.
/// Why:
///     The controls use one crate shape and one process helper.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { fixtureFolder, generateLockfile, makeStandaloneCrateWithDependencies, runTool, writeCrateAt, FAILURE_STATUS, SUCCESS_STATUS } from './support/mod.ts';
/// ```
use support::{
    SUCCESS_STATUS,
    fixture_folder,
    generate_lockfile,
    make_standalone_crate_with_dependencies,
    run_tool,
    write_crate_at,
};

/// What:
///     The inner library source that uses Tokio's timer.
/// Why:
///     A transitive graph control needs another crate to own the Tokio dependency.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const INNER_TOKIO_SOURCE = `
///   export async function sleepy(): Promise<string> { await tokio.time.sleep(1); return 'slept'; }
/// `;
/// ```
const INNER_TOKIO_SOURCE: &str = "pub async fn sleepy() -> String {\n    tokio::time::sleep(std::time::Duration::from_millis(1)).await;\n    return String::from(\"slept\");\n}\n";

/// What:
///     The outer library source that calls and re-exports the inner async function.
/// Why:
///     Both a wrapped call and a re-exported function must use the transitive Tokio runtime.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const OUTER_SOURCE = `export { sleepy } from 'inner-fixture'; export async function wrapped() { return inner.sleepy().await; }`;
/// ```
const OUTER_SOURCE: &str = "pub use inner_fixture::sleepy;\n\npub async fn wrapped() -> String {\n    return inner_fixture::sleepy().await;\n}\n";

/// What:
///     The direct Tokio dependency section that enables only time.
/// Why:
///     The generated program's added `rt` feature must be the one that supplies the runtime and change no lock entry.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TOKIO_TIME_ONLY_MANIFEST = '\\n[dependencies]\\ntokio = { version = "1", features = ["time"] }\\n';
/// ```
const TOKIO_TIME_ONLY_MANIFEST: &str =
    "\n[dependencies]\ntokio = { version = \"1\", features = [\"time\"] }\n";

/// What:
///     The direct Tokio dependency section with the optional flag.
/// Why:
///     An optional dependency left off must not enter the resolved graph.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const OPTIONAL_TOKIO_MANIFEST = '\\n[dependencies]\\ntokio = { version = "1", optional = true, features = ["rt", "time"] }\\n';
/// ```
const OPTIONAL_TOKIO_MANIFEST: &str = "\n[dependencies]\ntokio = { version = \"1\", optional = true, features = [\"rt\", \"time\"] }\n";

/// What:
///     The optional Tokio manifest with a default feature that enables it.
/// Why:
///     An enabled optional dependency must count in the resolved graph.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const OPTIONAL_ON_TOKIO_MANIFEST = '\\n[features]\\ndefault = ["with-tokio"]\\nwith-tokio = ["dep:tokio"]\\n[dependencies]\\ntokio = { version = "1", optional = true, features = ["rt", "time"] }\\n';
/// ```
const OPTIONAL_ON_TOKIO_MANIFEST: &str = "\n[features]\ndefault = [\"with-tokio\"]\nwith-tokio = [\"dep:tokio\"]\n\n[dependencies]\ntokio = { version = \"1\", optional = true, features = [\"rt\", \"time\"] }\n";

/// What:
///     The dependency section whose Tokio target matches only Windows.
/// Why:
///     A dependency for another platform must stay out of the host graph.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const WINDOWS_TOKIO_MANIFEST = '\\n[target.\\'cfg(windows)\\'.dependencies]\\ntokio = { version = "1", features = ["rt", "time"] }\\n';
/// ```
const WINDOWS_TOKIO_MANIFEST: &str = "\n[target.'cfg(windows)'.dependencies]\ntokio = { version = \"1\", features = [\"rt\", \"time\"] }\n";

/// What:
///     The dependency section that renames Tokio to `tk`.
/// Why:
///     Renaming a dependency must still resolve to the Tokio package.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RENAMED_TOKIO_MANIFEST = '\\n[dependencies]\\ntk = { package = "tokio", version = "1", features = ["rt", "time"] }\\n';
/// ```
const RENAMED_TOKIO_MANIFEST: &str = "\n[dependencies]\ntk = { package = \"tokio\", version = \"1\", features = [\"rt\", \"time\"] }\n";

/// What:
///     The manifest sections that inherit Tokio from the package's workspace.
/// Why:
///     Workspace-inherited dependencies must resolve like declared dependencies.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const WORKSPACE_TOKIO_MANIFEST = '\\n[workspace.dependencies]\\ntokio = { version = "1", features = ["rt", "time"] }\\n\\n[dependencies]\\ntokio.workspace = true\\n';
/// ```
const WORKSPACE_TOKIO_MANIFEST: &str = "\n[workspace.dependencies]\ntokio = { version = \"1\", features = [\"rt\", \"time\"] }\n\n[dependencies]\ntokio.workspace = true\n";

/// What:
///     The async source whose Tokio timer needs the runtime and time features.
/// Why:
///     The call only succeeds when the generated program builds the Tokio runtime.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SLEEPY_SOURCE = `export async function sleepy() { await tokio.time.sleep(1); return 'slept'; }`;
/// ```
const SLEEPY_SOURCE: &str = "pub async fn sleepy() -> String {\n    tokio::time::sleep(std::time::Duration::from_millis(1)).await;\n    return String::from(\"slept\");\n}\n";

/// What:
///     The async source with no Tokio reference that answers immediately.
/// Why:
///     Dependency exclusion controls must still prove the call runs on the standard executor.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PLAIN_ASYNC_SOURCE = `export async function plainAsync() { return 'ready'; }`;
/// ```
const PLAIN_ASYNC_SOURCE: &str =
    "pub async fn plain_async() -> String {\n    return String::from(\"ready\");\n}\n";

/// What:
///     The async source that uses Tokio's timer through a renamed dependency.
/// Why:
///     The renamed dependency must link the same Tokio runtime.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RENAMED_SLEEPY_SOURCE = `export async function sleepy() { await tk.time.sleep(1); return 'slept'; }`;
/// ```
const RENAMED_SLEEPY_SOURCE: &str = "pub async fn sleepy() -> String {\n    tk::time::sleep(std::time::Duration::from_millis(1)).await;\n    return String::from(\"slept\");\n}\n";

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
///     Reads the single generated script under a fixture crate's target directory.
/// Why:
///     The controls check the Tokio dependency and executor the call compiled.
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
///     Collects package blocks of a Cargo.lock without the generated script's own root block.
/// Why:
///     Adding the `rt` feature to a time-only crate must change no locked dependency entry.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function lockPackageBlocks(lockText: string): string[] { ... }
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
///     Checks that a transitive normal Tokio dependency selects the Tokio runtime.
/// Why:
///     A crate that receives Tokio through another dependency has already paid for Tokio
///     and its async futures panic on the standard executor.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(runTool(root, [outer, 'wrapped']).stdout).toBe('slept\n');
/// expect(runTool(root, [outer, 'sleepy']).stdout).toBe('slept\n');
/// expect(script).toContain('tokio = { version =');
/// ```
#[test]
fn a_transitive_normal_tokio_dependency_selects_the_tokio_runtime() {
    let root = fixture_folder("async-transitive");
    let inner_folder: PathBuf = root.path().join("inner");
    write_crate_at(
        &inner_folder,
        "[package]\nname = \"inner-fixture\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[dependencies]\ntokio = { version = \"1\", features = [\"rt\", \"time\"] }\n",
        INNER_TOKIO_SOURCE,
    );
    let outer_folder: PathBuf = root.path().join("outer");
    let outer_manifest: PathBuf = write_crate_at(
        &outer_folder,
        "[package]\nname = \"outer-fixture\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[workspace]\n\n[dependencies]\ninner-fixture = { path = \"../inner\" }\n",
        OUTER_SOURCE,
    );
    for function in ["wrapped", "sleepy"] {
        let output: Output = run_tool(root.path(), &[path_text(&outer_manifest), function]);
        assert_eq!(
            output.status.code(),
            Some(SUCCESS_STATUS),
            "{function} failed: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert_eq!(String::from_utf8_lossy(&output.stdout), "slept\n");
    }
    let script: String = generated_script_source(&outer_folder);
    assert!(script.contains("tokio = { version ="));
    assert!(script.contains("::tokio::runtime::Builder::new_current_thread"));
}

/// What:
///     Checks that an optional Tokio dependency left off keeps the standard executor.
/// Why:
///     An optional dependency that is not enabled does not enter the resolved graph.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(runTool(folder, [manifest, 'plain_async']).stdout).toBe('ready\n');
/// expect(script).not.toContain('tokio = { version =');
/// ```
#[test]
fn an_optional_tokio_dependency_left_off_uses_the_standard_executor() {
    let folder = make_standalone_crate_with_dependencies(
        "optional-tokio-off",
        "optional-tokio-off",
        PLAIN_ASYNC_SOURCE,
        OPTIONAL_TOKIO_MANIFEST,
    );
    let manifest: PathBuf = folder.path().join("Cargo.toml");
    let output: Output = run_tool(folder.path(), &[path_text(&manifest), "plain_async"]);
    assert_eq!(
        output.status.code(),
        Some(SUCCESS_STATUS),
        "call failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(String::from_utf8_lossy(&output.stdout), "ready\n");
    let script: String = generated_script_source(folder.path());
    assert!(!script.contains("tokio = { version ="));
    assert!(script.contains("RustCliFyThreadWaker"));
}

/// What:
///     Checks that an optional Tokio dependency enabled by a feature selects the Tokio runtime.
/// Why:
///     Optional dependencies count when their feature enables them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(runTool(folder, [manifest, 'sleepy']).stdout).toBe('slept\n');
/// expect(script).toContain('tokio = { version =');
/// ```
#[test]
fn an_enabled_optional_tokio_dependency_selects_the_tokio_runtime() {
    let folder = make_standalone_crate_with_dependencies(
        "optional-tokio-on",
        "optional-tokio-on",
        SLEEPY_SOURCE,
        OPTIONAL_ON_TOKIO_MANIFEST,
    );
    let manifest: PathBuf = folder.path().join("Cargo.toml");
    let output: Output = run_tool(folder.path(), &[path_text(&manifest), "sleepy"]);
    assert_eq!(
        output.status.code(),
        Some(SUCCESS_STATUS),
        "call failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(String::from_utf8_lossy(&output.stdout), "slept\n");
    assert!(generated_script_source(folder.path()).contains("tokio = { version ="));
}

/// What:
///     Checks that a Windows-only Tokio dependency stays out of the Linux host graph.
/// Why:
///     A dependency for another platform is not built and must not select the Tokio runtime.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(runTool(folder, [manifest, 'plain_async']).stdout).toBe('ready\n');
/// expect(script).not.toContain('tokio = { version =');
/// ```
#[test]
fn a_tokio_dependency_for_another_target_uses_the_standard_executor() {
    let folder = make_standalone_crate_with_dependencies(
        "windows-tokio",
        "windows-tokio",
        PLAIN_ASYNC_SOURCE,
        WINDOWS_TOKIO_MANIFEST,
    );
    let manifest: PathBuf = folder.path().join("Cargo.toml");
    let output: Output = run_tool(folder.path(), &[path_text(&manifest), "plain_async"]);
    assert_eq!(
        output.status.code(),
        Some(SUCCESS_STATUS),
        "call failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(String::from_utf8_lossy(&output.stdout), "ready\n");
    let script: String = generated_script_source(folder.path());
    assert!(!script.contains("tokio = { version ="));
    assert!(script.contains("RustCliFyThreadWaker"));
}

/// What:
///     Checks that a Tokio build dependency does not select the Tokio runtime.
/// Why:
///     Build dependencies never link the called library.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(runTool(folder, [manifest, 'plain_async']).stdout).toBe('ready\n');
/// expect(script).not.toContain('tokio = { version =');
/// ```
#[test]
fn a_tokio_build_dependency_uses_the_standard_executor() {
    let folder: tempfile::TempDir = fixture_folder("build-tokio");
    let manifest_path: PathBuf = write_crate_at(
        folder.path(),
        "[package]\nname = \"build-tokio\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[workspace]\n\n[build-dependencies]\ntokio = { version = \"1\", features = [\"rt\"] }\n",
        PLAIN_ASYNC_SOURCE,
    );
    fs::write(folder.path().join("build.rs"), "fn main() {}\n").expect("write build script");
    generate_lockfile(&manifest_path);
    let output: Output = run_tool(folder.path(), &[path_text(&manifest_path), "plain_async"]);
    assert_eq!(
        output.status.code(),
        Some(SUCCESS_STATUS),
        "call failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(String::from_utf8_lossy(&output.stdout), "ready\n");
    let script: String = generated_script_source(folder.path());
    assert!(!script.contains("tokio = { version ="));
    assert!(script.contains("RustCliFyThreadWaker"));
}

/// What:
///     Checks that a renamed Tokio dependency selects the Tokio runtime.
/// Why:
///     The resolved package name is Tokio even when the edge name is `tk`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(runTool(folder, [manifest, 'sleepy']).stdout).toBe('slept\n');
/// expect(script).toContain('tokio = { version =');
/// ```
#[test]
fn a_renamed_tokio_dependency_selects_the_tokio_runtime() {
    let folder = make_standalone_crate_with_dependencies(
        "renamed-tokio",
        "renamed-tokio",
        RENAMED_SLEEPY_SOURCE,
        RENAMED_TOKIO_MANIFEST,
    );
    let manifest: PathBuf = folder.path().join("Cargo.toml");
    let output: Output = run_tool(folder.path(), &[path_text(&manifest), "sleepy"]);
    assert_eq!(
        output.status.code(),
        Some(SUCCESS_STATUS),
        "call failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(String::from_utf8_lossy(&output.stdout), "slept\n");
    assert!(generated_script_source(folder.path()).contains("tokio = { version ="));
}

/// What:
///     Checks that a workspace-inherited Tokio dependency selects the Tokio runtime.
/// Why:
///     A workspace dependency resolves the same way as one written in the package manifest.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(runTool(folder, [manifest, 'sleepy']).stdout).toBe('slept\n');
/// expect(script).toContain('tokio = { version =');
/// ```
#[test]
fn a_workspace_inherited_tokio_dependency_selects_the_tokio_runtime() {
    let folder = make_standalone_crate_with_dependencies(
        "workspace-tokio",
        "workspace-tokio",
        SLEEPY_SOURCE,
        WORKSPACE_TOKIO_MANIFEST,
    );
    let manifest: PathBuf = folder.path().join("Cargo.toml");
    let output: Output = run_tool(folder.path(), &[path_text(&manifest), "sleepy"]);
    assert_eq!(
        output.status.code(),
        Some(SUCCESS_STATUS),
        "call failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(String::from_utf8_lossy(&output.stdout), "slept\n");
    assert!(generated_script_source(folder.path()).contains("tokio = { version ="));
}

/// What:
///     Checks that a time-only Tokio crate gets the generated `rt` feature without any lock entry changing.
/// Why:
///     The generated program must add only the `rt` feature and still satisfy `--locked` with the copied lock.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(runTool(folder, [manifest, 'sleepy']).stdout).toBe('slept\n');
/// expect(script).toContain('features = ["rt"]');
/// expect(lockPackageBlocks(entryLock)).toEqual(lockPackageBlocks(sourceLock));
/// ```
#[test]
fn a_time_only_tokio_crate_gets_the_generated_rt_feature_without_lock_changes() {
    let folder = make_standalone_crate_with_dependencies(
        "time-only-tokio",
        "time-only-tokio",
        SLEEPY_SOURCE,
        TOKIO_TIME_ONLY_MANIFEST,
    );
    let manifest: PathBuf = folder.path().join("Cargo.toml");
    let output: Output = run_tool(folder.path(), &[path_text(&manifest), "sleepy"]);
    assert_eq!(
        output.status.code(),
        Some(SUCCESS_STATUS),
        "call failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(String::from_utf8_lossy(&output.stdout), "slept\n");
    let script: String = generated_script_source(folder.path());
    assert!(script.contains("default-features = false, features = [\"rt\"]"));
    let source_lock: String =
        fs::read_to_string(folder.path().join("Cargo.lock")).expect("read fixture lock");
    let parent: PathBuf = folder.path().join("target/rust-cli-fy");
    let mut entries = fs::read_dir(&parent).expect("list generated entry folders");
    let entry: PathBuf = entries
        .next()
        .expect("one generated entry exists")
        .expect("read generated entry")
        .path();
    let entry_lock: String = fs::read_to_string(entry.join("Cargo.lock")).expect("read entry lock");
    assert_eq!(
        lock_package_blocks(&entry_lock),
        lock_package_blocks(&source_lock),
        "adding the rt feature changed no lock entry"
    );
}

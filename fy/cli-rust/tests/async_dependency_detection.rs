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
///     The async source whose Tokio timer and runtime flavor expose the chosen runtime.
/// Why:
///     The multi-thread selection fixtures call `plain`,
///     `flavor` and `sleepy`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FLAVOR_SOURCE = `
///   export function plain() { return 'sync'; }
///   export async function flavor() { return String(tokio.runtime.Handle.current().runtimeFlavor()); }
///   export async function sleepy() { await tokio.time.sleep(1); return 'slept'; }
/// `;
/// ```
const FLAVOR_SOURCE: &str = "use std::time::Duration;\n\npub fn plain() -> String {\n    return String::from(\"sync\");\n}\n\npub async fn flavor() -> String {\n    return format!(\"{:?}\", tokio::runtime::Handle::current().runtime_flavor());\n}\n\npub async fn sleepy() -> String {\n    tokio::time::sleep(Duration::from_millis(1)).await;\n    return String::from(\"slept\");\n}\n";

/// What:
///     The minimal proc-macro source used by proc-macro fixture crates.
/// Why:
///     The fixture needs a compiling proc-macro crate to put Tokio behind a proc-macro dependency.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PROC_MACRO_SOURCE = `use proc_macro::TokenStream; #[proc_macro] pub fn noop(_: TokenStream) -> TokenStream { TokenStream::new() }`;
/// ```
const PROC_MACRO_SOURCE: &str = "use proc_macro::TokenStream;\n\n#[proc_macro]\npub fn noop(_: TokenStream) -> TokenStream {\n    return TokenStream::new();\n}\n";

/// What:
///     Returns a known target triple that is not the host running the test.
/// Why:
///     The other-target control must exclude Tokio because of the target triple on every host.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function nonHostTargetTriple(): string { return process.platform === 'win32' ? 'x86_64-unknown-linux-gnu' : 'x86_64-pc-windows-msvc'; }
/// ```
fn non_host_target_triple() -> &'static str {
    // A Windows host uses a Linux target triple; every other host uses the Windows MSVC triple.
    if cfg!(target_os = "windows") {
        return "x86_64-unknown-linux-gnu";
    }
    return "x86_64-pc-windows-msvc";
}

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
///     Checks that a Tokio dependency for another target triple stays out of the host graph.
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
    let folder = fixture_folder("other-target-tokio");
    // `target` is a known target triple that is not the host running this test.
    let target: &str = non_host_target_triple();
    // `manifest_text` depends on Tokio only for that other target triple.
    let manifest_text: String = format!(
        "[package]\nname = \"other-target-tokio\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[workspace]\n\n[target.{target}.dependencies]\ntokio = {{ version = \"1\", features = [\"rt\", \"time\"] }}\n"
    );
    let manifest: PathBuf = write_crate_at(folder.path(), &manifest_text, PLAIN_ASYNC_SOURCE);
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

/// What:
///     Checks that a Tokio dev-dependency enabling `rt-multi-thread` does not make the runtime multi-thread.
/// Why:
///     Dev-dependencies never enter the library's normal build,
///     and the generated Tokio dependency now enables its own features.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(runTool(folder, [manifest, 'plain']).stdout).toBe('sync\n');
/// expect(runTool(folder, [manifest, 'flavor']).stdout).toBe('CurrentThread\n');
/// expect(script).toContain('features = ["rt"]');
/// ```
#[test]
fn a_tokio_dev_dependency_does_not_make_the_runtime_multi_thread() {
    let folder = make_standalone_crate_with_dependencies(
        "dev-multi-tokio",
        "dev-multi-tokio",
        FLAVOR_SOURCE,
        "\n[dependencies]\ntokio = { version = \"1\", features = [\"rt\", \"time\"] }\n\n[dev-dependencies]\ntokio = { version = \"1\", features = [\"rt-multi-thread\", \"macros\"] }\n",
    );
    let manifest: PathBuf = folder.path().join("Cargo.toml");
    let output: Output = run_tool(folder.path(), &[path_text(&manifest), "flavor"]);
    assert_eq!(
        output.status.code(),
        Some(SUCCESS_STATUS),
        "flavor failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(String::from_utf8_lossy(&output.stdout), "CurrentThread\n");
    let script: String = generated_script_source(folder.path());
    assert!(script.contains("default-features = false, features = [\"rt\"]"));
    assert!(!script.contains("new_multi_thread"));
    let plain: Output = run_tool(folder.path(), &[path_text(&manifest), "plain"]);
    assert_eq!(plain.status.code(), Some(SUCCESS_STATUS));
    assert_eq!(String::from_utf8_lossy(&plain.stdout), "sync\n");
}

/// What:
///     Checks that a sibling workspace member enabling `rt-multi-thread` does not make the runtime multi-thread.
/// Why:
///     A sibling member's features are workspace union,
///     not the called crate's own normal build.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(runTool(folder, [calledManifest, 'flavor']).stdout).toBe('CurrentThread\n');
/// expect(script).not.toContain('new_multi_thread');
/// ```
#[test]
fn a_sibling_workspace_member_tokio_feature_does_not_make_the_runtime_multi_thread() {
    let root = fixture_folder("ws-sibling-tokio");
    fs::write(
        root.path().join("Cargo.toml"),
        "[workspace]\nmembers = [\"called\", \"sibling\"]\nresolver = \"2\"\n",
    )
    .expect("write workspace manifest");
    let called_folder: PathBuf = root.path().join("called");
    fs::create_dir_all(called_folder.join("src")).expect("create called src");
    let called_manifest: PathBuf = called_folder.join("Cargo.toml");
    fs::write(
        &called_manifest,
        "[package]\nname = \"ws-called\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[dependencies]\ntokio = { version = \"1\", features = [\"rt\", \"time\"] }\n",
    )
    .expect("write called manifest");
    fs::write(called_folder.join("src/lib.rs"), FLAVOR_SOURCE).expect("write called source");
    let sibling_folder: PathBuf = root.path().join("sibling");
    fs::create_dir_all(sibling_folder.join("src")).expect("create sibling src");
    fs::write(
        sibling_folder.join("Cargo.toml"),
        "[package]\nname = \"ws-sibling-member\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[dependencies]\ntokio = { version = \"1\", features = [\"rt-multi-thread\"] }\n",
    )
    .expect("write sibling manifest");
    fs::write(sibling_folder.join("src/lib.rs"), "pub fn x() {}\n").expect("write sibling source");
    generate_lockfile(&root.path().join("Cargo.toml"));
    let output: Output = run_tool(root.path(), &[path_text(&called_manifest), "flavor"]);
    assert_eq!(
        output.status.code(),
        Some(SUCCESS_STATUS),
        "flavor failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(String::from_utf8_lossy(&output.stdout), "CurrentThread\n");
    let script: String = generated_script_source(root.path());
    assert!(script.contains("default-features = false, features = [\"rt\"]"));
    assert!(!script.contains("new_multi_thread"));
}

/// What:
///     Checks that a build-dependency Tokio with `rt-multi-thread` does not make the runtime multi-thread.
/// Why:
///     Build dependencies run while compiling and never link the called library.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(runTool(folder, [manifest, 'flavor']).stdout).toBe('CurrentThread\n');
/// expect(script).not.toContain('new_multi_thread');
/// ```
#[test]
fn a_build_dependency_tokio_feature_does_not_make_the_runtime_multi_thread() {
    let folder = fixture_folder("buildmulti-tokio");
    let manifest: PathBuf = write_crate_at(
        folder.path(),
        "[package]\nname = \"buildmulti-tokio\"\nversion = \"0.1.0\"\nedition = \"2024\"\nbuild = \"build.rs\"\n\n[workspace]\n\n[dependencies]\ntokio = { version = \"1\", features = [\"rt\", \"time\"] }\n\n[build-dependencies]\ntokio = { version = \"1\", features = [\"rt\", \"rt-multi-thread\"] }\n",
        FLAVOR_SOURCE,
    );
    fs::write(folder.path().join("build.rs"), "fn main() {}\n").expect("write build script");
    generate_lockfile(&manifest);
    let output: Output = run_tool(folder.path(), &[path_text(&manifest), "flavor"]);
    assert_eq!(
        output.status.code(),
        Some(SUCCESS_STATUS),
        "flavor failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(String::from_utf8_lossy(&output.stdout), "CurrentThread\n");
    let script: String = generated_script_source(folder.path());
    assert!(script.contains("default-features = false, features = [\"rt\"]"));
    assert!(!script.contains("new_multi_thread"));
}

/// What:
///     Checks that a proc-macro dependency using Tokio with `rt-multi-thread` does not make the runtime multi-thread.
/// Why:
///     Proc-macros run while compiling and their dependencies are not part of the called library.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(runTool(folder, [calledManifest, 'flavor']).stdout).toBe('CurrentThread\n');
/// expect(script).not.toContain('new_multi_thread');
/// ```
#[test]
fn a_proc_macro_tokio_feature_does_not_make_the_runtime_multi_thread() {
    let root = fixture_folder("pmacro-tokio");
    let pm_folder: PathBuf = root.path().join("pm");
    fs::create_dir_all(pm_folder.join("src")).expect("create proc-macro src");
    fs::write(
        pm_folder.join("Cargo.toml"),
        "[package]\nname = \"fx-pm-multi\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[workspace]\n\n[lib]\nproc-macro = true\n\n[dependencies]\ntokio = { version = \"1\", features = [\"rt\", \"rt-multi-thread\"] }\n",
    )
    .expect("write proc-macro manifest");
    fs::write(pm_folder.join("src/lib.rs"), PROC_MACRO_SOURCE).expect("write proc-macro source");
    let called_folder: PathBuf = root.path().join("called");
    let called_manifest: PathBuf = write_crate_at(
        &called_folder,
        "[package]\nname = \"pm-called\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[workspace]\n\n[dependencies]\ntokio = { version = \"1\", features = [\"rt\", \"time\"] }\nfx-pm-multi = { path = \"../pm\" }\n",
        FLAVOR_SOURCE,
    );
    let output: Output = run_tool(root.path(), &[path_text(&called_manifest), "flavor"]);
    assert_eq!(
        output.status.code(),
        Some(SUCCESS_STATUS),
        "flavor failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(String::from_utf8_lossy(&output.stdout), "CurrentThread\n");
    let script: String = generated_script_source(&called_folder);
    assert!(script.contains("default-features = false, features = [\"rt\"]"));
    assert!(!script.contains("new_multi_thread"));
}

/// What:
///     Checks that a proc-macro's Tokio dependency alone does not add Tokio to the generated program.
/// Why:
///     A crate with no Tokio in its normal build must keep the standard executor even when a proc-macro uses Tokio.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(runTool(folder, [calledManifest, 'ready']).stdout).toBe('ready\n');
/// expect(script).not.toContain('tokio = { version =');
/// ```
#[test]
fn a_proc_macro_tokio_dependency_does_not_add_tokio_to_the_generated_program() {
    let root = fixture_folder("pmacro-only-tokio");
    let pm_folder: PathBuf = root.path().join("pm");
    fs::create_dir_all(pm_folder.join("src")).expect("create proc-macro src");
    fs::write(
        pm_folder.join("Cargo.toml"),
        "[package]\nname = \"fx-pm-only\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[workspace]\n\n[lib]\nproc-macro = true\n\n[dependencies]\ntokio = { version = \"1\", features = [\"rt\", \"rt-multi-thread\"] }\n",
    )
    .expect("write proc-macro manifest");
    fs::write(pm_folder.join("src/lib.rs"), PROC_MACRO_SOURCE).expect("write proc-macro source");
    let called_folder: PathBuf = root.path().join("called");
    let called_manifest: PathBuf = write_crate_at(
        &called_folder,
        "[package]\nname = \"pm-only-called\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[workspace]\n\n[dependencies]\nfx-pm-only = { path = \"../pm\" }\n",
        "pub fn plain() -> String {\n    return String::from(\"sync\");\n}\n\npub async fn ready() -> String {\n    return String::from(\"ready\");\n}\n",
    );
    let output: Output = run_tool(root.path(), &[path_text(&called_manifest), "ready"]);
    assert_eq!(
        output.status.code(),
        Some(SUCCESS_STATUS),
        "ready failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(String::from_utf8_lossy(&output.stdout), "ready\n");
    let script: String = generated_script_source(&called_folder);
    assert!(!script.contains("tokio = { version ="));
    assert!(script.contains("RustCliFyThreadWaker"));
}

/// What:
///     Checks that a proc-macro with only Tokio `rt` does not add Tokio to the generated program.
/// Why:
///     A proc-macro dependency's Tokio is compile-time only and must not add build cost to the call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(runTool(folder, [calledManifest, 'ready']).stdout).toBe('ready\n');
/// expect(script).not.toContain('tokio = { version =');
/// ```
#[test]
fn a_proc_macro_with_only_rt_tokio_does_not_add_tokio_to_the_generated_program() {
    let root = fixture_folder("pmacro-rt-only-tokio");
    let pm_folder: PathBuf = root.path().join("pm");
    fs::create_dir_all(pm_folder.join("src")).expect("create proc-macro src");
    fs::write(
        pm_folder.join("Cargo.toml"),
        "[package]\nname = \"fx-pm-rt\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[workspace]\n\n[lib]\nproc-macro = true\n\n[dependencies]\ntokio = { version = \"1\", features = [\"rt\"] }\n",
    )
    .expect("write proc-macro manifest");
    fs::write(pm_folder.join("src/lib.rs"), PROC_MACRO_SOURCE).expect("write proc-macro source");
    let called_folder: PathBuf = root.path().join("called");
    let called_manifest: PathBuf = write_crate_at(
        &called_folder,
        "[package]\nname = \"pm-rt-called\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[workspace]\n\n[dependencies]\nfx-pm-rt = { path = \"../pm\" }\n",
        "pub async fn ready() -> String {\n    return String::from(\"ready\");\n}\n",
    );
    let output: Output = run_tool(root.path(), &[path_text(&called_manifest), "ready"]);
    assert_eq!(
        output.status.code(),
        Some(SUCCESS_STATUS),
        "ready failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(String::from_utf8_lossy(&output.stdout), "ready\n");
    let script: String = generated_script_source(&called_folder);
    assert!(!script.contains("tokio = { version ="));
}

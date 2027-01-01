//! What:
//!     Real-call controls for the Tokio decision cache stored with a call entry.
//! Why:
//!     The cache must be skipped when its lock or manifest inputs change,
//!     reused unchanged on a repeat call,
//!     and rebuilt when its file is corrupt.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // tokio-decision-cache.test.ts: spawn the built rust-cli-fy against cache invalidation fixtures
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
///     `fs` reads cache files and writes fixture manifest and lock changes.
/// Why:
///     The controls inspect cache keys and edit manifests and locks between calls.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { existsSync, readdirSync, readFileSync, writeFileSync } from 'node:fs';
/// ```
use std::fs;
/// What:
///     `Path` is a borrowed path and `PathBuf` owns one.
/// Why:
///     Fixture and entry paths are joined and passed to the tool.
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
///     Every control asserts the call succeeds and prints the expected value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // { status: number | null; stdout: string; stderr: string }
/// ```
use std::process::Output;
/// What:
///     `FAILURE_STATUS` is the exit status a refused call returns.
/// Why:
///     The graph-read failure control expects a nonzero exit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FAILURE_STATUS = 1;
/// ```
use support::FAILURE_STATUS;
/// What:
///     `SUCCESS_STATUS` is the exit status a successful call returns.
/// Why:
///     The controls assert success explicitly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SUCCESS_STATUS = 0;
/// ```
use support::SUCCESS_STATUS;
/// What:
///     `fixture_folder` creates a root holding sibling fixture crates.
/// Why:
///     The path-manifest invalidation control needs an inner and outer crate in one folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { fixtureFolder } from './support/mod.ts';
/// ```
use support::fixture_folder;
/// What:
///     `make_standalone_crate_with_dependencies` creates a Tokio fixture with extra manifest sections.
/// Why:
///     The lock and repeat-call controls need a direct Tokio crate.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { makeStandaloneCrateWithDependencies } from './support/mod.ts';
/// ```
use support::make_standalone_crate_with_dependencies;
/// What:
///     `run_tool` starts the built command with fixture arguments.
/// Why:
///     The controls exercise the cache at the real command boundary.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runTool } from './support/mod.ts';
/// ```
use support::run_tool;
/// What:
///     `run_tool_with_environment` starts the command with extra environment variables.
/// Why:
///     The RUSTFLAGS invalidation control changes cfg selection for the child call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runToolWithEnvironment } from './support/mod.ts';
/// ```
use support::run_tool_with_environment;
/// What:
///     `write_crate_at` writes a complete fixture manifest and source and generates its lock.
/// Why:
///     The path-manifest control needs exact sibling manifests.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { writeCrateAt } from './support/mod.ts';
/// ```
use support::write_crate_at;

/// What:
///     The inner library source that awaits Tokio's timer.
/// Why:
///     Changing the inner Tokio features must change the generated runtime flavor.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const INNER_SOURCE = `export async function sleepy() { await tokio.time.sleep(1); return 'slept'; }`;
/// ```
const INNER_SOURCE: &str = "pub async fn sleepy() -> String {\n    tokio::time::sleep(std::time::Duration::from_millis(1)).await;\n    return String::from(\"slept\");\n}\n";

/// What:
///     The outer library source that awaits the inner async function.
/// Why:
///     The outer call resolves Tokio through the inner path dependency.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const OUTER_SOURCE = `export async function wrapped() { return inner.sleepy().await; }`;
/// ```
const OUTER_SOURCE: &str =
    "pub async fn wrapped() -> String {\n    return inner_fixture::sleepy().await;\n}\n";

/// What:
///     The direct Tokio dependency section for the lock-edit and repeat controls.
/// Why:
///     The fixture needs a cached Tokio decision to invalidate or reuse.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TOKIO_MANIFEST = '\\n[dependencies]\\ntokio = { version = "1", features = ["rt", "time"] }\\n';
/// ```
const TOKIO_MANIFEST: &str =
    "\n[dependencies]\ntokio = { version = \"1\", features = [\"rt\", \"time\"] }\n";

/// What:
///     The plain sync source used by the direct Tokio fixtures.
/// Why:
///     A plain function works on both binaries and leaves the cache as the only changed state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PLAIN_SYNC_SOURCE = `export function plainSync() { return 'sync'; }`;
/// ```
const PLAIN_SYNC_SOURCE: &str =
    "pub fn plain_sync() -> String {\n    return String::from(\"sync\");\n}\n";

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
///     Finds the single generated entry folder under a fixture's target directory.
/// Why:
///     The cache file and generated script live in that entry folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function entryDirectory(crateRoot: string): string { ... }
/// ```
fn entry_directory(crate_root: &Path) -> PathBuf {
    let parent: PathBuf = crate_root.join("target/rust-cli-fy");
    let mut entries = fs::read_dir(&parent).expect("list generated entry folders");
    let entry: PathBuf = entries
        .next()
        .expect("one generated entry folder exists")
        .expect("read the generated entry folder")
        .path();
    assert!(
        entries.next().is_none(),
        "one crate keeps one generated entry folder"
    );
    return entry;
}

/// What:
///     Reads the single generated script under a fixture's entry folder.
/// Why:
///     The manifest-edit control checks which Tokio builder was generated after invalidation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function generatedScriptSource(crateRoot: string): string { ... }
/// ```
fn generated_script_source(crate_root: &Path) -> String {
    for file in fs::read_dir(entry_directory(crate_root)).expect("list entry files") {
        let path: PathBuf = file.expect("read entry file").path();
        if path
            .extension()
            .is_some_and(|extension| return extension == "rs")
        {
            return fs::read_to_string(&path).expect("read generated script");
        }
    }
    panic!("the generated entry has a script");
}

/// What:
///     Reads the `key` string from an entry's Tokio decision cache file.
/// Why:
///     The controls compare cache keys before and after an input changes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function cacheKey(path: string): string {
///   return JSON.parse(readFileSync(path, 'utf8')).key;
/// }
/// ```
fn cache_key(cache_path: &Path) -> String {
    let text: String = fs::read_to_string(cache_path).expect("read Tokio decision cache");
    let document: serde_json::Value =
        serde_json::from_str(&text).expect("decode Tokio decision cache JSON");
    return String::from(
        document
            .get("key")
            .and_then(serde_json::Value::as_str)
            .expect("cache document has a string key"),
    );
}

/// What:
///     Checks that editing a path dependency manifest invalidates the cached runtime decision.
/// Why:
///     Enabling `rt-multi-thread` in the inner manifest changes the runtime flavor without changing the lock.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(first.stdout).toBe('slept\n');
/// expect(scriptBefore).toContain('new_current_thread');
/// expect(second.stdout).toBe('slept\n');
/// expect(scriptAfter).toContain('new_multi_thread');
/// ```
#[test]
fn a_manifest_edit_invalidates_the_cached_tokio_runtime_decision() {
    let root = fixture_folder("cache-manifest-edit");
    let inner_folder: PathBuf = root.path().join("inner");
    write_crate_at(
        &inner_folder,
        "[package]\nname = \"inner-fixture\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[dependencies]\ntokio = { version = \"1\", features = [\"rt\", \"time\"] }\n",
        INNER_SOURCE,
    );
    let outer_folder: PathBuf = root.path().join("outer");
    let manifest: PathBuf = write_crate_at(
        &outer_folder,
        "[package]\nname = \"outer-fixture\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[workspace]\n\n[dependencies]\ninner-fixture = { path = \"../inner\" }\n",
        OUTER_SOURCE,
    );
    let first: Output = run_tool(root.path(), &[path_text(&manifest), "wrapped"]);
    assert_eq!(first.status.code(), Some(SUCCESS_STATUS));
    assert_eq!(String::from_utf8_lossy(&first.stdout), "slept\n");
    let cache_path: PathBuf = entry_directory(&outer_folder).join("tokio-decision.json");
    let key_before: String = cache_key(&cache_path);
    assert!(generated_script_source(&outer_folder).contains("new_current_thread"));
    fs::write(
        inner_folder.join("Cargo.toml"),
        "[package]\nname = \"inner-fixture\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[workspace]\n\n[dependencies]\ntokio = { version = \"1\", features = [\"rt\", \"rt-multi-thread\", \"time\"] }\n",
    )
    .expect("edit inner manifest");
    let second: Output = run_tool(root.path(), &[path_text(&manifest), "wrapped"]);
    assert_eq!(
        second.status.code(),
        Some(SUCCESS_STATUS),
        "second call failed: {}",
        String::from_utf8_lossy(&second.stderr)
    );
    assert_eq!(String::from_utf8_lossy(&second.stdout), "slept\n");
    assert_ne!(cache_key(&cache_path), key_before);
    assert!(generated_script_source(&outer_folder).contains("new_multi_thread"));
}

/// What:
///     Checks that editing the source lock invalidates the cached Tokio decision key.
/// Why:
///     The lock bytes are part of what the runtime resolution reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(first.status).toBe(SUCCESS_STATUS);
/// expect(keyAfter).not.toBe(keyBefore);
/// expect(second.stdout).toBe('sync\n');
/// ```
#[test]
fn a_lock_edit_changes_the_cached_tokio_decision_key() {
    let folder = make_standalone_crate_with_dependencies(
        "cache-lock-edit",
        "cache-lock-edit",
        PLAIN_SYNC_SOURCE,
        TOKIO_MANIFEST,
    );
    let manifest: PathBuf = folder.path().join("Cargo.toml");
    let first: Output = run_tool(folder.path(), &[path_text(&manifest), "plain_sync"]);
    assert_eq!(first.status.code(), Some(SUCCESS_STATUS));
    assert_eq!(String::from_utf8_lossy(&first.stdout), "sync\n");
    let cache_path: PathBuf = entry_directory(folder.path()).join("tokio-decision.json");
    let key_before: String = cache_key(&cache_path);
    let lock_path: PathBuf = folder.path().join("Cargo.lock");
    let mut lock_text: String = fs::read_to_string(&lock_path).expect("read fixture lock");
    lock_text.push_str("\n# cache-key-edit\n");
    fs::write(&lock_path, lock_text).expect("edit fixture lock");
    let second: Output = run_tool(folder.path(), &[path_text(&manifest), "plain_sync"]);
    assert_eq!(
        second.status.code(),
        Some(SUCCESS_STATUS),
        "second call failed: {}",
        String::from_utf8_lossy(&second.stderr)
    );
    assert_eq!(String::from_utf8_lossy(&second.stdout), "sync\n");
    assert_ne!(cache_key(&cache_path), key_before);
}

/// What:
///     Checks that a corrupt cache file is ignored and rewritten by the next call.
/// Why:
///     A partial or foreign cache file must not break a call or be trusted.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// writeFileSync(cachePath, '{broken');
/// expect(runTool(...).stdout).toBe('sync\n');
/// expect(JSON.parse(readFileSync(cachePath, 'utf8')).key).toBeString();
/// ```
#[test]
fn a_corrupt_tokio_decision_cache_is_rebuilt() {
    let folder = make_standalone_crate_with_dependencies(
        "cache-corrupt",
        "cache-corrupt",
        PLAIN_SYNC_SOURCE,
        TOKIO_MANIFEST,
    );
    let manifest: PathBuf = folder.path().join("Cargo.toml");
    let first: Output = run_tool(folder.path(), &[path_text(&manifest), "plain_sync"]);
    assert_eq!(first.status.code(), Some(SUCCESS_STATUS));
    let cache_path: PathBuf = entry_directory(folder.path()).join("tokio-decision.json");
    fs::write(&cache_path, "{broken").expect("corrupt cache file");
    let second: Output = run_tool(folder.path(), &[path_text(&manifest), "plain_sync"]);
    assert_eq!(
        second.status.code(),
        Some(SUCCESS_STATUS),
        "second call failed: {}",
        String::from_utf8_lossy(&second.stderr)
    );
    assert_eq!(String::from_utf8_lossy(&second.stdout), "sync\n");
    let key: String = cache_key(&cache_path);
    assert!(!key.is_empty());
}

/// What:
///     Checks that a repeat call leaves the cache file untouched.
/// Why:
///     A cache hit returns before writing,
///     so the cache file keeps its inode.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const before = inode(cachePath);
/// expect(runTool(...).stdout).toBe('sync\n');
/// expect(inode(cachePath)).toBe(before);
/// ```
#[cfg(unix)]
#[test]
fn a_repeat_call_reuses_the_cache_without_rewriting_it() {
    let folder = make_standalone_crate_with_dependencies(
        "cache-repeat-hit",
        "cache-repeat-hit",
        PLAIN_SYNC_SOURCE,
        TOKIO_MANIFEST,
    );
    let manifest: PathBuf = folder.path().join("Cargo.toml");
    let first: Output = run_tool(folder.path(), &[path_text(&manifest), "plain_sync"]);
    assert_eq!(first.status.code(), Some(SUCCESS_STATUS));
    let cache_path: PathBuf = entry_directory(folder.path()).join("tokio-decision.json");
    let inode_before: u64 = cache_inode(&cache_path);
    let second: Output = run_tool(folder.path(), &[path_text(&manifest), "plain_sync"]);
    assert_eq!(second.status.code(), Some(SUCCESS_STATUS));
    assert_eq!(String::from_utf8_lossy(&second.stdout), "sync\n");
    assert_eq!(
        cache_inode(&cache_path),
        inode_before,
        "the cached decision was read without rewriting the cache file"
    );
}

/// What:
///     Reads the Unix inode number of a cache file.
/// Why:
///     Atomic replacement changes the inode while a cache hit leaves the file untouched.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function cacheInode(path: string): number { return statSync(path).ino; }
/// ```
#[cfg(unix)]
fn cache_inode(path: &Path) -> u64 {
    // `MetadataExt` adds the Unix inode field to file metadata.
    use std::os::unix::fs::MetadataExt as _;
    return fs::metadata(path).expect("read cache metadata").ino();
}

/// What:
///     Checks that editing another workspace's root manifest invalidates the cached runtime decision.
/// Why:
///     A path dependency in another workspace can inherit Tokio features from that workspace's root manifest.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(first.stdout).toBe('MultiThread\n');
/// expect(second.stdout).toBe('CurrentThread\n');
/// ```
#[test]
fn a_path_dependency_workspace_root_edit_invalidates_the_cached_tokio_decision() {
    let root = fixture_folder("cache-other-workspace-root");
    let other_workspace: PathBuf = root.path().join("ws2");
    let inner_folder: PathBuf = other_workspace.join("inner");
    fs::create_dir_all(inner_folder.join("src")).expect("create inner source folder");
    fs::write(
        other_workspace.join("Cargo.toml"),
        "[workspace]\nmembers = [\"inner\"]\nresolver = \"2\"\n\n[workspace.dependencies]\ntokio = { version = \"1\", features = [\"rt\", \"rt-multi-thread\", \"time\"] }\n",
    )
    .expect("write other workspace manifest");
    fs::write(
        inner_folder.join("Cargo.toml"),
        "[package]\nname = \"ca-inner\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[dependencies]\ntokio = { workspace = true }\n",
    )
    .expect("write inner manifest");
    fs::write(
        inner_folder.join("src/lib.rs"),
        "pub async fn flavor() -> String {\n    return format!(\"{:?}\", tokio::runtime::Handle::current().runtime_flavor());\n}\n",
    )
    .expect("write inner source");
    let outer_folder: PathBuf = root.path().join("outer");
    let manifest: PathBuf = write_crate_at(
        &outer_folder,
        "[package]\nname = \"ca-outer\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[workspace]\n\n[dependencies]\nca-inner = { path = \"../ws2/inner\" }\n",
        "pub async fn flavor() -> String {\n    return ca_inner::flavor().await;\n}\n",
    );
    let first: Output = run_tool(root.path(), &[path_text(&manifest), "flavor"]);
    assert_eq!(
        first.status.code(),
        Some(SUCCESS_STATUS),
        "first call failed: {}",
        String::from_utf8_lossy(&first.stderr)
    );
    assert_eq!(String::from_utf8_lossy(&first.stdout), "MultiThread\n");
    let cache_path: PathBuf = entry_directory(&outer_folder).join("tokio-decision.json");
    let key_before: String = cache_key(&cache_path);
    assert!(generated_script_source(&outer_folder).contains("new_multi_thread"));
    fs::write(
        other_workspace.join("Cargo.toml"),
        "[workspace]\nmembers = [\"inner\"]\nresolver = \"2\"\n\n[workspace.dependencies]\ntokio = { version = \"1\", features = [\"rt\", \"time\"] }\n",
    )
    .expect("edit other workspace manifest");
    let second: Output = run_tool(root.path(), &[path_text(&manifest), "flavor"]);
    assert_eq!(
        second.status.code(),
        Some(SUCCESS_STATUS),
        "second call failed: {}",
        String::from_utf8_lossy(&second.stderr)
    );
    assert_eq!(String::from_utf8_lossy(&second.stdout), "CurrentThread\n");
    assert_ne!(cache_key(&cache_path), key_before);
    assert!(generated_script_source(&outer_folder).contains("new_current_thread"));
}

/// What:
///     Checks that changing RUSTFLAGS invalidates the cached Tokio decision.
/// Why:
///     A cfg flag in RUSTFLAGS can select a different target dependency graph.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(first.stdout).toBe('ready\n');
/// expect(second.stdout).toBe('slept\n');
/// ```
#[test]
fn a_rustflags_edit_invalidates_the_cached_tokio_decision() {
    let folder = fixture_folder("cache-rustflags-edit");
    let manifest: PathBuf = write_crate_at(
        folder.path(),
        "[package]\nname = \"cache-rustflags\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[workspace]\n\n[target.\'cfg(fx_flag)\'.dependencies]\ntokio = { version = \"1\", features = [\"rt\", \"time\"] }\n",
        "#[cfg(fx_flag)]\npub async fn sleepy() -> String {\n    tokio::time::sleep(std::time::Duration::from_millis(1)).await;\n    return String::from(\"slept\");\n}\n\n#[cfg(not(fx_flag))]\npub async fn sleepy() -> String {\n    return String::from(\"ready\");\n}\n",
    );
    let first: Output = run_tool(folder.path(), &[path_text(&manifest), "sleepy"]);
    assert_eq!(
        first.status.code(),
        Some(SUCCESS_STATUS),
        "first call failed: {}",
        String::from_utf8_lossy(&first.stderr)
    );
    assert_eq!(String::from_utf8_lossy(&first.stdout), "ready\n");
    let second: Output = run_tool_with_environment(
        folder.path(),
        &[path_text(&manifest), "sleepy"],
        &[("RUSTFLAGS", "--cfg fx_flag")],
    );
    assert_eq!(
        second.status.code(),
        Some(SUCCESS_STATUS),
        "second call failed: {}",
        String::from_utf8_lossy(&second.stderr)
    );
    assert_eq!(String::from_utf8_lossy(&second.stdout), "slept\n");
}

/// What:
///     Checks that a failed graph read prints one diagnostic line and writes no Tokio decision cache.
/// Why:
///     A failed graph read must not silently run a Tokio crate on the standard executor,
///     and must not cache the uncertain decision.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(output.status.code()).toBe(1);
/// expect(output.stderr.split('\n').filter(l => l.includes('cannot read the normal dependency graph')).length).toBe(1);
/// expect(output.stderr).toContain('this call is refused');
/// expect(output.stderr).not.toContain('will run on the standard executor');
/// expect(output.stderr).toContain('--package cache-graph-failure --locked --edges normal,no-proc-macro');
/// expect(existsSync(decisionPath)).toBe(false);
/// ```
#[test]
fn a_failed_graph_read_prints_one_line_and_caches_nothing() {
    let folder = make_standalone_crate_with_dependencies(
        "cache-graph-failure",
        "cache-graph-failure",
        PLAIN_SYNC_SOURCE,
        TOKIO_MANIFEST,
    );
    let manifest: PathBuf = folder.path().join("Cargo.toml");
    // `changed_manifest` asks for Tokio 2 while the existing lock pins Tokio 1.
    let changed_manifest: String = "[package]\nname = \"cache-graph-failure\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[workspace]\n\n[dependencies]\ntokio = { version = \"2\", features = [\"rt\", \"time\"] }\n".into();
    fs::write(&manifest, changed_manifest).expect("change fixture manifest without updating lock");
    let output: Output = run_tool(folder.path(), &[path_text(&manifest), "plain_sync"]);
    assert_eq!(output.status.code(), Some(FAILURE_STATUS));
    assert_eq!(String::from_utf8_lossy(&output.stdout), "");
    let stderr: String = String::from_utf8_lossy(&output.stderr).into_owned();
    assert!(
        stderr.contains("cannot read the normal dependency graph"),
        "the diagnostic names the graph read failure: {stderr}"
    );
    assert!(
        stderr.contains("this call is refused")
            && !stderr.contains("will run on the standard executor"),
        "the diagnostic says the call is refused: {stderr}"
    );
    assert!(
        stderr.contains("cache-graph-failure"),
        "the diagnostic names the crate: {stderr}"
    );
    let diagnostic_lines: Vec<&str> = stderr
        .lines()
        .filter(|line| return line.contains("cannot read the normal dependency graph"))
        .collect();
    assert_eq!(
        diagnostic_lines.len(),
        1,
        "the graph failure prints one diagnostic line: {stderr}"
    );
    let first_line: &str = stderr.lines().next().unwrap_or("");
    assert!(
        first_line.contains("cannot read the normal dependency graph")
            && first_line.contains("this call is refused")
            && first_line
                .contains("--package cache-graph-failure --locked --edges normal,no-proc-macro")
            && first_line.contains("and retry"),
        "the whole graph diagnostic stays on one line: {stderr}"
    );
    let cache_path: PathBuf = entry_directory(folder.path()).join("tokio-decision.json");
    assert!(
        !cache_path.exists(),
        "a failed graph read writes no Tokio decision cache"
    );
}

/// What:
///     Checks that editing a proc-macro path dependency manifest invalidates the cached Tokio decision.
/// Why:
///     The unfiltered tree includes proc-macro package manifests in the cache key,
///     even though proc-macro Tokio features stay out of runtime selection.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(first.stdout).toBe('sync\n');
/// expect(second.stdout).toBe('slept\n');
/// expect(scriptAfter).toContain('tokio = { version =');
/// expect(lockAfter).toEqual(lockBefore);
/// ```
#[test]
fn a_proc_macro_path_dependency_manifest_edit_invalidates_the_cached_tokio_decision() {
    // `root` holds the called crate and its proc-macro path dependency.
    let root = fixture_folder("cache-proc-macro-manifest");
    // `pm_folder` is the proc-macro crate whose manifest changes from proc-macro to normal library.
    let pm_folder: PathBuf = root.path().join("pm");
    fs::create_dir_all(pm_folder.join("src")).expect("create proc-macro source folder");
    let pm_manifest: PathBuf = pm_folder.join("Cargo.toml");
    fs::write(
        &pm_manifest,
        "[package]\nname = \"fx-pm\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[workspace]\n\n[lib]\nproc-macro = true\n\n[dependencies]\ntokio = { version = \"1\", features = [\"rt\", \"rt-multi-thread\", \"time\"] }\n",
    )
    .expect("write proc-macro manifest");
    fs::write(
        pm_folder.join("src").join("lib.rs"),
        "use proc_macro::TokenStream;\n\n#[proc_macro]\npub fn noop(_: TokenStream) -> TokenStream {\n    return TokenStream::new();\n}\n",
    )
    .expect("write proc-macro source");
    // `called_folder` holds the called crate whose cache starts with no Tokio runtime.
    let called_folder: PathBuf = root.path().join("called");
    let manifest: PathBuf = write_crate_at(
        &called_folder,
        "[package]\nname = \"pm-called\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[workspace]\n\n[dependencies]\nfx-pm = { path = \"../pm\" }\n",
        "pub fn plain() -> String {\n    return String::from(\"sync\");\n}\n",
    );
    // `lock_path` holds the called lock whose bytes must stay unchanged across the manifest edit.
    let lock_path: PathBuf = called_folder.join("Cargo.lock");
    let lock_before: Vec<u8> = fs::read(&lock_path).expect("read called lock");
    let first: Output = run_tool(root.path(), &[path_text(&manifest), "plain"]);
    assert_eq!(
        first.status.code(),
        Some(SUCCESS_STATUS),
        "first call failed: {}",
        String::from_utf8_lossy(&first.stderr)
    );
    assert_eq!(String::from_utf8_lossy(&first.stdout), "sync\n");
    let cache_path: PathBuf = entry_directory(&called_folder).join("tokio-decision.json");
    let key_before: String = cache_key(&cache_path);
    assert!(!generated_script_source(&called_folder).contains("tokio = { version ="));
    // The proc-macro manifest becomes a normal library using the same locked Tokio dependency.
    fs::write(
        &pm_manifest,
        "[package]\nname = \"fx-pm\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[workspace]\n\n[dependencies]\ntokio = { version = \"1\", features = [\"rt\", \"rt-multi-thread\", \"time\"] }\n",
    )
    .expect("rewrite proc-macro manifest as normal library");
    fs::write(
        pm_folder.join("src").join("lib.rs"),
        "use std::time::Duration;\n\npub async fn sleepy() -> String {\n    tokio::time::sleep(Duration::from_millis(1)).await;\n    return String::from(\"slept\");\n}\n",
    )
    .expect("rewrite proc-macro source as normal library");
    fs::write(
        called_folder.join("src").join("lib.rs"),
        "pub fn plain() -> String {\n    return String::from(\"sync\");\n}\n\npub async fn sleepy() -> String {\n    return fx_pm::sleepy().await;\n}\n",
    )
    .expect("rewrite called source to call the normal library");
    let second: Output = run_tool(root.path(), &[path_text(&manifest), "sleepy"]);
    assert_eq!(
        second.status.code(),
        Some(SUCCESS_STATUS),
        "second call failed: {}",
        String::from_utf8_lossy(&second.stderr)
    );
    assert_eq!(String::from_utf8_lossy(&second.stdout), "slept\n");
    assert_ne!(cache_key(&cache_path), key_before);
    assert!(generated_script_source(&called_folder).contains("tokio = { version ="));
    assert_eq!(
        fs::read(&lock_path).expect("read called lock after edit"),
        lock_before,
        "the called manifest and lock stayed unchanged"
    );
}

/// What:
///     Writes a fixture crate whose Tokio dependency is selected by the cfg `fx_flag`.
/// Why:
///     The Cargo rustflags controls need a graph that changes between calls with and without the cfg flag.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function makeCfgFlagCrate(label: string): { folder: TempDir; manifest: string } {
///   return writeCrateAt(folder, manifestWithCfgDependency, sourceWithCfg);
/// }
/// ```
fn make_cfg_flag_crate(label: &str) -> (tempfile::TempDir, PathBuf) {
    // `folder` is the disposable fixture root.
    let folder = fixture_folder(label);
    // `manifest` is the called crate manifest whose Tokio dependency is cfg-gated.
    let manifest: PathBuf = write_crate_at(
        folder.path(),
        "[package]\nname = \"cache-cfg-flag\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[workspace]\n\n[target.'cfg(fx_flag)'.dependencies]\ntokio = { version = \"1\", features = [\"rt\", \"time\"] }\n",
        "#[cfg(fx_flag)]\npub async fn sleepy() -> String {\n    tokio::time::sleep(std::time::Duration::from_millis(1)).await;\n    return String::from(\"slept\");\n}\n\n#[cfg(not(fx_flag))]\npub async fn sleepy() -> String {\n    return String::from(\"ready\");\n}\n",
    );
    return (folder, manifest);
}

/// What:
///     Checks that `CARGO_BUILD_RUSTFLAGS` invalidates the cached Tokio decision.
/// Why:
///     Cargo's build rustflags can select a cfg-gated dependency graph just like `RUSTFLAGS`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(runTool(folder, [manifest, 'sleepy']).stdout).toBe('ready\n');
/// expect(runToolWithEnvironment(folder, [manifest, 'sleepy'], [['CARGO_BUILD_RUSTFLAGS', '--cfg fx_flag']]).stdout).toBe('slept\n');
/// expect(runTool(folder, [manifest, 'sleepy']).stdout).toBe('ready\n');
/// ```
#[test]
fn a_cargo_build_rustflags_edit_invalidates_the_cached_tokio_decision() {
    // `(folder, manifest)` is the cfg-gated fixture.
    let (folder, manifest) = make_cfg_flag_crate("cache-cargo-build-rustflags");
    let first: Output = run_tool(folder.path(), &[path_text(&manifest), "sleepy"]);
    assert_eq!(first.status.code(), Some(SUCCESS_STATUS));
    assert_eq!(String::from_utf8_lossy(&first.stdout), "ready\n");
    let second: Output = run_tool_with_environment(
        folder.path(),
        &[path_text(&manifest), "sleepy"],
        &[("CARGO_BUILD_RUSTFLAGS", "--cfg fx_flag")],
    );
    assert_eq!(
        second.status.code(),
        Some(SUCCESS_STATUS),
        "second call failed: {}",
        String::from_utf8_lossy(&second.stderr)
    );
    assert_eq!(String::from_utf8_lossy(&second.stdout), "slept\n");
    let third: Output = run_tool(folder.path(), &[path_text(&manifest), "sleepy"]);
    assert_eq!(
        third.status.code(),
        Some(SUCCESS_STATUS),
        "third call failed: {}",
        String::from_utf8_lossy(&third.stderr)
    );
    assert_eq!(String::from_utf8_lossy(&third.stdout), "ready\n");
}

/// What:
///     Checks that `CARGO_TARGET_<triple>_RUSTFLAGS` invalidates the cached Tokio decision.
/// Why:
///     Cargo's target-specific rustflags variable is a separate cache input from the general rustflags variables.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(runTool(folder, [manifest, 'sleepy']).stdout).toBe('ready\n');
/// expect(runToolWithEnvironment(folder, [manifest, 'sleepy'], [['CARGO_TARGET_X86_64_UNKNOWN_LINUX_GNU_RUSTFLAGS', '--cfg fx_flag']]).stdout).toBe('slept\n');
/// ```
#[cfg(all(target_os = "linux", target_arch = "x86_64"))]
#[test]
fn a_cargo_target_rustflags_edit_invalidates_the_cached_tokio_decision() {
    // `(folder, manifest)` is the cfg-gated fixture.
    let (folder, manifest) = make_cfg_flag_crate("cache-cargo-target-rustflags");
    let first: Output = run_tool(folder.path(), &[path_text(&manifest), "sleepy"]);
    assert_eq!(first.status.code(), Some(SUCCESS_STATUS));
    assert_eq!(String::from_utf8_lossy(&first.stdout), "ready\n");
    let second: Output = run_tool_with_environment(
        folder.path(),
        &[path_text(&manifest), "sleepy"],
        &[(
            "CARGO_TARGET_X86_64_UNKNOWN_LINUX_GNU_RUSTFLAGS",
            "--cfg fx_flag",
        )],
    );
    assert_eq!(
        second.status.code(),
        Some(SUCCESS_STATUS),
        "second call failed: {}",
        String::from_utf8_lossy(&second.stderr)
    );
    assert_eq!(String::from_utf8_lossy(&second.stdout), "slept\n");
}

/// What:
///     Checks that editing a path dependency manifest with a tab in its path invalidates the cached decision.
/// Why:
///     Splitting cargo tree lines at the first tab would omit that manifest and keep a stale runtime choice.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(first.stdout).toBe('CurrentThread\n');
/// expect(manifestPaths.some(path => path.includes('lib\tb'))).toBe(true);
/// expect(second.stdout).toBe('MultiThread\n');
/// ```
#[test]
fn a_tab_in_a_path_dependency_manifest_invalidates_the_cached_tokio_decision() {
    // `root` holds the called crate and a path dependency whose folder name contains a tab.
    let root = fixture_folder("cache-tab-path");
    // `dependency_folder` is the path dependency folder with a tab in its name.
    let dependency_folder: PathBuf = root.path().join("lib\tb");
    write_crate_at(
        &dependency_folder,
        "[package]\nname = \"tab-inner\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[workspace]\n\n[dependencies]\ntokio = { version = \"1\", features = [\"rt\", \"time\"] }\n",
        "pub async fn flavor() -> String {\n    return format!(\"{:?}\", tokio::runtime::Handle::current().runtime_flavor());\n}\n",
    );
    // `outer_folder` holds the called crate that depends on the tab-path package.
    let outer_folder: PathBuf = root.path().join("outer");
    let manifest: PathBuf = write_crate_at(
        &outer_folder,
        "[package]\nname = \"tab-outer\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[workspace]\n\n[dependencies]\ntab-inner = { path = \"../lib\\tb\" }\n",
        "pub async fn flavor() -> String {\n    return tab_inner::flavor().await;\n}\n",
    );
    let first: Output = run_tool(root.path(), &[path_text(&manifest), "flavor"]);
    assert_eq!(
        first.status.code(),
        Some(SUCCESS_STATUS),
        "first call failed: {}",
        String::from_utf8_lossy(&first.stderr)
    );
    assert_eq!(String::from_utf8_lossy(&first.stdout), "CurrentThread\n");
    let cache_path: PathBuf = entry_directory(&outer_folder).join("tokio-decision.json");
    let key_before: String = cache_key(&cache_path);
    let cache_text: String = fs::read_to_string(&cache_path).expect("read cache document");
    let cache_document: serde_json::Value =
        serde_json::from_str(&cache_text).expect("decode cache document");
    let manifest_paths: Vec<&str> = cache_document
        .get("manifests")
        .and_then(serde_json::Value::as_array)
        .expect("cache document has manifests")
        .iter()
        .filter_map(|entry| {
            return entry
                .get("path")
                .and_then(serde_json::Value::as_str)
                .filter(|path| return path.contains("lib\tb"));
        })
        .collect();
    assert!(
        !manifest_paths.is_empty(),
        "the cache key includes the tab-path manifest"
    );
    fs::write(
        dependency_folder.join("Cargo.toml"),
        "[package]\nname = \"tab-inner\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[workspace]\n\n[dependencies]\ntokio = { version = \"1\", features = [\"rt\", \"rt-multi-thread\", \"time\"] }\n",
    )
    .expect("edit tab-path dependency manifest");
    let second: Output = run_tool(root.path(), &[path_text(&manifest), "flavor"]);
    assert_eq!(
        second.status.code(),
        Some(SUCCESS_STATUS),
        "second call failed: {}",
        String::from_utf8_lossy(&second.stderr)
    );
    assert_eq!(String::from_utf8_lossy(&second.stdout), "MultiThread\n");
    assert_ne!(cache_key(&cache_path), key_before);
    assert!(generated_script_source(&outer_folder).contains("new_multi_thread"));
}

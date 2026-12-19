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
        "[package]\nname = \"inner-fixture\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[dependencies]\ntokio = { version = \"1\", features = [\"rt\", \"rt-multi-thread\", \"time\"] }\n",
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

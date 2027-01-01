//! What:
//!     Controls for the Tokio decision cache key and cache-file validation.
//! Why:
//!     A cache key or validation check that misses an input could keep or trust a stale runtime decision.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import * as tokioDecisionCache from './tokio_decision_cache.ts';
//! ```

/// What:
///     Every item in `tokio_decision_cache.rs`.
/// Why:
///     The controls call the cache key and cache read helpers directly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as tokioDecisionCache from './tokio_decision_cache.ts';
/// ```
use super::*;
/// What:
///     `OsStr` is the borrowed form of one environment variable value.
///     Its sibling `String` holds only UTF-8 text.
/// Why:
///     The key tests pass rustflags values that can contain arbitrary bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: environment values are strings.
/// ```
use std::ffi::OsStr;

/// What:
///     Builds a temporary target and entry paths whose called and workspace manifests exist.
/// Why:
///     Cache read and write controls need real files to hash and a real entry cache path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function cacheFixture(): { folder: TempDir; target: CrateTarget; paths: EntryPaths } { ... }
/// ```
fn cache_fixture() -> (
    tempfile::TempDir,
    crate::crate_target::CrateTarget,
    crate::entry_files::EntryPaths,
) {
    // `target_directory` is this package's target folder used by other unit fixture folders.
    let target_directory = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target");
    std::fs::create_dir_all(&target_directory).expect("create package target folder");
    // `folder` is a disposable folder under this package's target temporary directory.
    let folder = tempfile::Builder::new()
        .prefix("tokio-decision-cache-test-")
        .tempdir_in(&target_directory)
        .expect("make the cache fixture folder");
    // `called_folder` holds the called crate manifest and source.
    let called_folder = folder.path().join("called");
    std::fs::create_dir_all(&called_folder).expect("create the called crate folder");
    // `workspace_manifest` is the workspace root manifest that governs the called crate.
    let workspace_manifest = folder.path().join("Cargo.toml");
    std::fs::write(
        &workspace_manifest,
        "[workspace]\nmembers = [\"called\"]\nresolver = \"2\"\n",
    )
    .expect("write workspace manifest");
    // `called_manifest` is the called crate manifest.
    let called_manifest = called_folder.join("Cargo.toml");
    std::fs::write(
        &called_manifest,
        "[package]\nname = \"cache-fixture\"\nversion = \"0.1.0\"\nedition = \"2024\"\n",
    )
    .expect("write called manifest");
    // `workspace_lock` is the lockfile path beside the workspace manifest.
    let workspace_lock = folder.path().join("Cargo.lock");
    std::fs::write(&workspace_lock, "version = 4\n").expect("write lockfile");
    // `target` names the fixture paths the cache helpers read.
    let target = crate::crate_target::CrateTarget {
        manifest_path: called_manifest,
        package_name: String::from("cache-fixture"),
        library_name: String::from("cache_fixture"),
        crate_directory: called_folder,
        workspace_lock_path: workspace_lock,
        target_directory: folder.path().join("target"),
        build_directory: None,
    };
    // `paths` names the entry folder and cache file for the fixture target.
    let paths = crate::entry_files::entry_paths(&target);
    crate::entry_files::create_entry_directory(&paths).expect("create the fixture entry folder");
    return (folder, target, paths);
}

/// What:
///     Reads and decodes the cache JSON document from one entry.
/// Why:
///     The validation controls edit fields and rewrite the same document.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readCacheDocument(path: string): unknown { return JSON.parse(readFileSync(path, 'utf8')); }
/// ```
fn read_cache_document(path: &std::path::Path) -> serde_json::Value {
    // `read_to_string` reads the cache file body.
    let text: String = std::fs::read_to_string(path).expect("read cache document");
    // `from_str` decodes the JSON document for editing.
    return serde_json::from_str(&text).expect("decode cache document JSON");
}

/// What:
///     Writes one edited cache JSON document back to its file.
/// Why:
///     The validation controls change one field between reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeCacheDocument(path: string, document: unknown): void { writeFileSync(path, JSON.stringify(document) + '\n'); }
/// ```
fn write_cache_document(
    path: &std::path::Path,
    document: &serde_json::Value,
) {
    // `to_string` encodes the edited JSON document.
    let mut text: String = serde_json::to_string(document).expect("encode cache document JSON");
    text.push('\n');
    std::fs::write(path, text).expect("rewrite cache document");
}

/// What:
///     Checks that the Tokio decision cache key changes with the host target,
///     lock bytes,
///     manifest path,
///     manifest content hash and every rustflags variable.
/// Why:
///     Each of those inputs can change the normal Tokio graph or runtime flavor.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const base = tokioDecisionKey('host-a', undefined, undefined, undefined, undefined, targetName, lock, manifests);
/// expect(base).not.toBe(tokioDecisionKey('host-b', ...));
/// expect(base).not.toBe(tokioDecisionKey('host-a', undefined, undefined, undefined, undefined, targetName, lock2, manifests));
/// expect(base).not.toBe(tokioDecisionKey('host-a', '--cfg x', ...));
/// expect(base).not.toBe(tokioDecisionKey('host-a', undefined, '--cfg x', ...));
/// expect(base).not.toBe(tokioDecisionKey('host-a', undefined, undefined, '--cfg x', ...));
/// expect(base).not.toBe(tokioDecisionKey('host-a', undefined, undefined, undefined, '--cfg x', targetName, ...));
/// ```
#[test]
fn the_tokio_decision_key_covers_host_lock_manifest_and_rustflags_inputs() {
    // `manifests` is one manifest path and content hash pair.
    let manifests: Vec<(String, String)> = vec![(
        String::from("/crate/Cargo.toml"),
        String::from("manifest-hash-a"),
    )];
    // `target_name` is the target-specific rustflags variable for `host-a`.
    let target_name: &str = "CARGO_TARGET_HOST_A_RUSTFLAGS";
    // `base` is the key for the baseline inputs.
    let base: String = tokio_decision_key(
        "host-a",
        None,
        None,
        None,
        None,
        target_name,
        b"lock-a",
        &manifests,
    );
    assert_ne!(
        base,
        tokio_decision_key(
            "host-b",
            None,
            None,
            None,
            None,
            target_name,
            b"lock-a",
            &manifests,
        ),
        "the host target changes the key"
    );
    assert_ne!(
        base,
        tokio_decision_key(
            "host-a",
            None,
            None,
            None,
            None,
            target_name,
            b"lock-b",
            &manifests,
        ),
        "the lock bytes change the key"
    );
    assert_ne!(
        base,
        tokio_decision_key(
            "host-a",
            Some(OsStr::new("--cfg fx_flag")),
            None,
            None,
            None,
            target_name,
            b"lock-a",
            &manifests,
        ),
        "RUSTFLAGS changes the key"
    );
    assert_ne!(
        base,
        tokio_decision_key(
            "host-a",
            None,
            Some(OsStr::new("--cfg fx_flag")),
            None,
            None,
            target_name,
            b"lock-a",
            &manifests,
        ),
        "CARGO_ENCODED_RUSTFLAGS changes the key"
    );
    assert_ne!(
        base,
        tokio_decision_key(
            "host-a",
            None,
            None,
            Some(OsStr::new("--cfg fx_flag")),
            None,
            target_name,
            b"lock-a",
            &manifests,
        ),
        "CARGO_BUILD_RUSTFLAGS changes the key"
    );
    assert_ne!(
        base,
        tokio_decision_key(
            "host-a",
            None,
            None,
            None,
            Some(OsStr::new("--cfg fx_flag")),
            target_name,
            b"lock-a",
            &manifests,
        ),
        "CARGO_TARGET_<triple>_RUSTFLAGS changes the key"
    );
    // `changed_hash` changes only the manifest content hash.
    let changed_hash: Vec<(String, String)> = vec![(
        String::from("/crate/Cargo.toml"),
        String::from("manifest-hash-b"),
    )];
    assert_ne!(
        base,
        tokio_decision_key(
            "host-a",
            None,
            None,
            None,
            None,
            target_name,
            b"lock-a",
            &changed_hash,
        ),
        "a manifest content hash changes the key"
    );
    // `changed_path` changes only the manifest path.
    let changed_path: Vec<(String, String)> = vec![(
        String::from("/other/Cargo.toml"),
        String::from("manifest-hash-a"),
    )];
    assert_ne!(
        base,
        tokio_decision_key(
            "host-a",
            None,
            None,
            None,
            None,
            target_name,
            b"lock-a",
            &changed_path,
        ),
        "a manifest path changes the key"
    );
    assert_eq!(
        target_rustflags_variable_name("x86_64-unknown-linux-gnu"),
        "CARGO_TARGET_X86_64_UNKNOWN_LINUX_GNU_RUSTFLAGS"
    );
}

/// What:
///     Checks that raw non-UTF-8 rustflags bytes stay distinct in the cache key.
/// Why:
///     Lossy UTF-8 conversion would map different byte values to one replacement character.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const raw = Uint8Array.from([0xff]);
/// const replacement = new TextEncoder().encode('\ufffd');
/// expect(keyWith(raw)).not.toBe(keyWith(replacement));
/// ```
#[cfg(unix)]
#[test]
fn non_utf8_rustflags_bytes_stay_distinct_in_the_key() {
    // `raw_value` is the invalid UTF-8 byte 0xff as an OS string.
    use std::os::unix::ffi::OsStrExt as _;
    let raw_value = OsStr::from_bytes(&[0xff]);
    // `replacement_value` is the UTF-8 encoding of the replacement character.
    let replacement_value = OsStr::from_bytes("\u{fffd}".as_bytes());
    // `manifests` is one manifest path and content hash pair.
    let manifests: Vec<(String, String)> = vec![(
        String::from("/crate/Cargo.toml"),
        String::from("manifest-hash-a"),
    )];
    assert_ne!(
        tokio_decision_key(
            "host-a",
            Some(raw_value),
            None,
            None,
            None,
            "CARGO_TARGET_HOST_A_RUSTFLAGS",
            b"lock-a",
            &manifests,
        ),
        tokio_decision_key(
            "host-a",
            Some(replacement_value),
            None,
            None,
            None,
            "CARGO_TARGET_HOST_A_RUSTFLAGS",
            b"lock-a",
            &manifests,
        ),
        "raw non-UTF-8 bytes must not collapse to the replacement character"
    );
}

/// What:
///     Checks that a cache read rejects another host,
///     an old schema,
///     another tool version and a cached non-semver runtime version.
/// Why:
///     Each field or identity mismatch must force a fresh graph lookup instead of trusting stale data.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(readCached(target, paths, lock, 'host-a')).toBeDefined();
/// expect(readCached(target, paths, lock, 'host-b')).toBeUndefined();
/// document.schema = 1; expect(readCached(...)).toBeUndefined();
/// document.tool_version = '0.0.0'; expect(readCached(...)).toBeUndefined();
/// document.runtime.version = 'not-semver'; expect(readCached(...)).toBeUndefined();
/// ```
#[test]
fn the_cache_read_requires_matching_host_schema_tool_version_and_semver() {
    let (_folder, target, paths) = cache_fixture();
    // `manifest_paths` includes the called manifest and its workspace manifest.
    let manifest_paths: Vec<String> = vec![
        String::from(target.manifest_path.to_str().expect("called manifest path")),
        workspace_manifest_path(&target).expect("workspace manifest path"),
    ];
    // `runtime` is a valid cached current-thread Tokio choice.
    let runtime: Option<ResolvedTokioRuntime> = Some(ResolvedTokioRuntime {
        version: String::from("1.54.2"),
        multi_thread: false,
    });
    write_cached_tokio_decision(
        &paths,
        b"lock-bytes",
        "host-a",
        &manifest_paths,
        &runtime,
        None,
    )
    .expect("write valid cache");
    let hit = read_cached_tokio_decision(&target, &paths, b"lock-bytes", "host-a")
        .expect("the valid cache hits");
    let choice = hit.runtime.expect("the cached runtime is present");
    assert_eq!(choice.version, "1.54.2");
    assert!(!choice.multi_thread);
    assert!(
        read_cached_tokio_decision(&target, &paths, b"lock-bytes", "host-b").is_none(),
        "another host misses the cache"
    );
    // `schema_document` is the valid cache file document edited for the schema check.
    let mut schema_document: serde_json::Value = read_cache_document(&paths.tokio_decision_path);
    schema_document["schema"] = serde_json::Value::from(1u64);
    write_cache_document(&paths.tokio_decision_path, &schema_document);
    assert!(
        read_cached_tokio_decision(&target, &paths, b"lock-bytes", "host-a").is_none(),
        "an old schema misses the cache"
    );
    write_cached_tokio_decision(
        &paths,
        b"lock-bytes",
        "host-a",
        &manifest_paths,
        &runtime,
        None,
    )
    .expect("rewrite valid cache");
    let mut tool_document: serde_json::Value = read_cache_document(&paths.tokio_decision_path);
    tool_document["tool_version"] = serde_json::Value::String(String::from("0.0.0"));
    write_cache_document(&paths.tokio_decision_path, &tool_document);
    assert!(
        read_cached_tokio_decision(&target, &paths, b"lock-bytes", "host-a").is_none(),
        "another tool version misses the cache"
    );
    write_cached_tokio_decision(
        &paths,
        b"lock-bytes",
        "host-a",
        &manifest_paths,
        &runtime,
        None,
    )
    .expect("rewrite valid cache");
    let mut semver_document: serde_json::Value = read_cache_document(&paths.tokio_decision_path);
    let runtime_object = semver_document
        .get_mut("runtime")
        .and_then(serde_json::Value::as_object_mut)
        .expect("cache document has a runtime object");
    runtime_object.insert(
        String::from("version"),
        serde_json::Value::String(String::from("not-semver")),
    );
    write_cache_document(&paths.tokio_decision_path, &semver_document);
    assert!(
        read_cached_tokio_decision(&target, &paths, b"lock-bytes", "host-a").is_none(),
        "a cached non-semver version misses the cache"
    );
}

/// What:
///     Checks that a cache with a valid key but without the called or workspace manifest is rejected.
/// Why:
///     Presence checks keep an edited manifest list from answering with an incomplete key input set.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// rewriteCacheKeyedOn([workspaceManifest]); expect(readCached(...)).toBeUndefined();
/// rewriteCacheKeyedOn([calledManifest]); expect(readCached(...)).toBeUndefined();
/// ```
#[test]
fn the_cache_read_requires_the_called_and_workspace_manifests() {
    let (_folder, target, paths) = cache_fixture();
    // `called_manifest` and `workspace_manifest` are the two required manifest paths.
    let called_manifest: String =
        String::from(target.manifest_path.to_str().expect("called manifest path"));
    let workspace_manifest: String =
        workspace_manifest_path(&target).expect("workspace manifest path");
    // `manifest_paths` lists both required manifests for the initial valid cache.
    let manifest_paths: Vec<String> = vec![called_manifest.clone(), workspace_manifest.clone()];
    let runtime: Option<ResolvedTokioRuntime> = Some(ResolvedTokioRuntime {
        version: String::from("1.54.2"),
        multi_thread: false,
    });
    // `rewrite_without` rewrites the cache document to keep one manifest and recompute a valid key.
    let rewrite_without = |keep: &str| {
        write_cached_tokio_decision(
            &paths,
            b"lock-bytes",
            "host-a",
            &manifest_paths,
            &runtime,
            None,
        )
        .expect("write valid cache");
        // `document` is the valid cache document edited to drop one manifest.
        let mut document: serde_json::Value = read_cache_document(&paths.tokio_decision_path);
        let mut kept_hashes: Vec<(String, String)> = Vec::new();
        let original_manifests = document
            .get("manifests")
            .and_then(serde_json::Value::as_array)
            .expect("cache document has manifests")
            .clone();
        for entry in &original_manifests {
            let path = entry
                .get("path")
                .and_then(serde_json::Value::as_str)
                .expect("manifest entry has a path");
            if path != keep {
                continue;
            }
            kept_hashes.push((
                String::from(path),
                String::from(
                    entry
                        .get("hash")
                        .and_then(serde_json::Value::as_str)
                        .expect("manifest entry has a hash"),
                ),
            ));
        }
        let kept_values: Vec<serde_json::Value> = original_manifests
            .into_iter()
            .filter(|entry| {
                return entry
                    .get("path")
                    .and_then(serde_json::Value::as_str)
                    .is_some_and(|path| return path == keep);
            })
            .collect();
        let rustflags = std::env::var_os("RUSTFLAGS");
        let encoded_rustflags = std::env::var_os("CARGO_ENCODED_RUSTFLAGS");
        let key = tokio_decision_key(
            "host-a",
            rustflags.as_deref(),
            encoded_rustflags.as_deref(),
            std::env::var_os("CARGO_BUILD_RUSTFLAGS").as_deref(),
            std::env::var_os("CARGO_TARGET_HOST_A_RUSTFLAGS").as_deref(),
            "CARGO_TARGET_HOST_A_RUSTFLAGS",
            b"lock-bytes",
            &kept_hashes,
        );
        let object = document.as_object_mut().expect("document is a JSON object");
        object.insert(
            String::from("manifests"),
            serde_json::Value::Array(kept_values),
        );
        object.insert(String::from("key"), serde_json::Value::String(key));
        write_cache_document(&paths.tokio_decision_path, &document);
    };
    rewrite_without(&workspace_manifest);
    assert!(
        read_cached_tokio_decision(&target, &paths, b"lock-bytes", "host-a").is_none(),
        "a cache missing the called manifest is rejected"
    );
    rewrite_without(&called_manifest);
    assert!(
        read_cached_tokio_decision(&target, &paths, b"lock-bytes", "host-a").is_none(),
        "a cache missing the workspace manifest is rejected"
    );
}

/// What:
///     Checks that a standard-executor fallback reason round-trips with the cached decision.
/// Why:
///     A cached fallback lets repeat calls print the reason and keep the standard script untouched.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// writeCached(paths, lock, host, manifests, undefined, 'standard executor reason');
/// const hit = readCached(target, paths, lock, host)!;
/// expect(hit.runtime).toBeUndefined();
/// expect(hit.standardReason).toBe('standard executor reason');
/// ```
#[test]
fn the_cache_round_trips_a_standard_executor_reason() {
    let (_folder, target, paths) = cache_fixture();
    // `manifest_paths` includes the called manifest and its workspace manifest.
    let manifest_paths: Vec<String> = vec![
        String::from(target.manifest_path.to_str().expect("called manifest path")),
        workspace_manifest_path(&target).expect("workspace manifest path"),
    ];
    // `reason` is the one-line fallback diagnostic stored with the entry.
    let reason: &str = "rust-cli-fy: crate fixture will run on the standard executor";
    write_cached_tokio_decision(
        &paths,
        b"lock-bytes",
        "host-a",
        &manifest_paths,
        &None,
        Some(reason),
    )
    .expect("write fallback cache");
    // `hit` is the cached decision read back with the same inputs.
    let hit = read_cached_tokio_decision(&target, &paths, b"lock-bytes", "host-a")
        .expect("the fallback decision hits");
    assert!(hit.runtime.is_none());
    assert_eq!(hit.standard_reason.as_deref(), Some(reason));
}

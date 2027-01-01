//! What:
//!     Stores and checks the entry cache of the called crate's Tokio runtime decision.
//! Why:
//!     A repeat call reuses the cached decision keyed by the lock,
//!     manifests and host target instead of running `cargo tree` again.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function readCachedTokioDecision(target: CrateTarget, paths: EntryPaths, sourceLock: Uint8Array, host: string): (ResolvedTokioRuntime | undefined) | undefined;
//! ```

/// What:
///     `CrateTarget` supplies the called manifest and workspace lock paths read by the cache key.
/// Why:
///     Cache validation needs the called manifest and workspace manifest locations.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type CrateTarget } from './crate_target.ts';
/// ```
use crate::crate_target::CrateTarget;
/// What:
///     `EntryPaths` names the cache file inside the entry folder,
///     `sha256_hex` hashes key inputs and `write_atomic` replaces the cache file safely.
/// Why:
///     The decision belongs to the entry and is replaced only as a complete file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { writeAtomic, sha256Hex, type EntryPaths } from './entry_files.ts';
/// ```
use crate::entry_files::{
    EntryPaths,
    sha256_hex,
    write_atomic,
};
/// What:
///     `CliError` carries a cache write failure message.
/// Why:
///     `?` returns the failure instead of panicking.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CliError } from './error.ts';
/// ```
use crate::error::CliError;
/// What:
///     `OsStr` is the borrowed form of an environment variable value.
///     Its sibling `String` only holds UTF-8 text and cannot represent every environment value.
/// Why:
///     Rustflags environment variables enter the cache key without losing non-UTF-8 bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: process.env values are strings; bytes are compared directly.
/// ```
use std::ffi::OsStr;

/// What:
///     `ResolvedTokioRuntime` holds the exact Tokio version and whether the resolved features enable multi-thread.
/// Why:
///     The generated manifest pins the resolved version and the generated executor chooses the matching runtime flavor.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ResolvedTokioRuntime = { version: string; multiThread: boolean };
/// ```
pub(crate) struct ResolvedTokioRuntime {
    /// Exact resolved Tokio version written into the generated manifest.
    pub(crate) version: String,
    /// Whether the resolved Tokio features include `rt-multi-thread`.
    pub(crate) multi_thread: bool,
}

/// What:
///     `CachedTokioDecision` holds a cached runtime choice and any standard-executor fallback reason.
/// Why:
///     A fallback decided on the first call stays with the entry so repeat calls avoid rewriting and rebuilding.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CachedTokioDecision = { runtime: ResolvedTokioRuntime | undefined; standardReason: string | undefined };
/// ```
pub(crate) struct CachedTokioDecision {
    /// The cached Tokio runtime,
    /// or no runtime.
    pub(crate) runtime: Option<ResolvedTokioRuntime>,
    /// The one-line reason a Tokio attempt fell back to the standard executor,
    /// or absent.
    pub(crate) standard_reason: Option<String>,
}

/// What:
///     `CACHE_SCHEMA` is the cache file format version for a stored Tokio runtime decision.
/// Why:
///     A cache file written by another format is ignored instead of misread.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CACHE_SCHEMA = 4;
/// ```
const CACHE_SCHEMA: u64 = 4;
/// What:
///     `CACHE_TOOL_VERSION` is this tool's own Cargo package version stored beside the schema.
/// Why:
///     A cache written by another tool version is ignored even when the schema number still matches.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CACHE_TOOL_VERSION = '0.1.0';
/// ```
const CACHE_TOOL_VERSION: &str = env!("CARGO_PKG_VERSION");
/// What:
///     `CACHE_KEY_PREFIX` names the key material for the Tokio decision cache.
/// Why:
///     Domain separation keeps the hash input distinct from other hashes in the tool.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CACHE_KEY_PREFIX = 'rust-cli-fy-tokio-decision-v4\n';
/// ```
const CACHE_KEY_PREFIX: &str = "rust-cli-fy-tokio-decision-v4\n";

/// What:
///     `workspace_manifest_path` derives the workspace Cargo.toml path beside the called workspace lockfile.
/// Why:
///     Cache validation requires the workspace manifest to be one of the hashed inputs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function workspaceManifestPath(target: CrateTarget): string | undefined {
///   return dirname(target.workspaceLockPath) + '/Cargo.toml';
/// }
/// ```
pub(crate) fn workspace_manifest_path(target: &CrateTarget) -> Option<String> {
    // `parent` is the workspace root folder that holds Cargo.lock and Cargo.toml.
    let parent = target.workspace_lock_path.parent()?;
    // `join` builds the manifest path beside the lockfile.
    let manifest = parent.join("Cargo.toml");
    // `to_str` refuses a non-UTF-8 workspace manifest path.
    return Some(String::from(manifest.to_str()?));
}

/// What:
///     `hash_manifests` reads each manifest and returns its path and SHA-256 hash sorted by path.
/// Why:
///     A changed manifest invalidates the cached Tokio decision.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function hashManifests(paths: string[]): [string, string][] | undefined {
///   return paths.map(path => [path, sha256Hex(readFileSync(path))]).sort();
/// }
/// ```
fn hash_manifests(manifest_paths: &[String]) -> Option<Vec<(String, String)>> {
    // `hashes` collects each manifest path and its content digest.
    let mut hashes: Vec<(String, String)> = Vec::new();
    for path in manifest_paths {
        // `std::fs::read` returns missing or unreadable manifest bytes as a cache miss instead of an error.
        let contents = match std::fs::read(path) {
            Ok(contents) => contents,
            Err(_) => return None,
        };
        hashes.push((path.clone(), sha256_hex(&contents)));
    }
    hashes.sort();
    return Some(hashes);
}

/// What:
///     `append_bytes` writes one byte slice into cache key material.
/// Why:
///     Hashing raw environment bytes keeps every rustflags value distinct.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function appendBytes(material: number[], bytes: Uint8Array): void {
///   material.push(...bytes);
/// }
/// ```
fn append_bytes(
    material: &mut Vec<u8>,
    bytes: &[u8],
) {
    material.extend_from_slice(bytes);
}

/// What:
///     `append_environment_input` writes one optional environment value into cache key material.
/// Why:
///     Unset and empty values stay distinct while the value bytes enter the hash unchanged.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function appendEnvironmentInput(material: number[], name: string, value: string | undefined): void {
///   material.push(...name, '=');
///   material.push(...(value === undefined ? ['0'] : ['1', ...value]));
///   material.push('\n');
/// }
/// ```
fn append_environment_input(
    material: &mut Vec<u8>,
    name: &str,
    value: Option<&OsStr>,
) {
    // `append_bytes` writes the environment variable name.
    append_bytes(material, name.as_bytes());
    material.push(b'=');
    // `match` writes an unset marker or the present flag and raw value bytes.
    match value {
        Some(present) => {
            material.push(b'1');
            append_bytes(material, present.as_encoded_bytes());
        }
        None => material.push(b'0'),
    }
    material.push(b'\n');
}

/// What:
///     `target_rustflags_variable_name` forms the Cargo environment variable for one target's rustflags.
/// Why:
///     Cargo names target rustflags variables with an uppercase target triple whose hyphens are underscores.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function targetRustflagsVariableName(target: string): string {
///   return `CARGO_TARGET_${target.toUpperCase().replaceAll('-', '_')}_RUSTFLAGS`;
/// }
/// ```
fn target_rustflags_variable_name(host_target: &str) -> String {
    // `normalized` is Cargo's uppercase underscore form of the target triple.
    let normalized: String = host_target.to_ascii_uppercase().replace('-', "_");
    return format!("CARGO_TARGET_{normalized}_RUSTFLAGS");
}

/// What:
///     `tokio_decision_key` hashes the schema,
///     tool version,
///     host target,
///     every rustflags environment value,
///     source lock bytes and manifest path hashes into one cache key.
/// Why:
///     Any change to what the resolution read produces a different key and forces a fresh graph lookup.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function tokioDecisionKey(host: string, rustflags: string | undefined, encodedRustflags: string | undefined, buildRustflags: string | undefined, targetRustflags: string | undefined, targetRustflagsName: string, sourceLock: Uint8Array, manifests: [string, string][]): string {
///   return sha256Hex(`rust-cli-fy-tokio-decision-v4\n${version}\n${schema}\n${host}\n` + env + sha256Hex(sourceLock) + manifests.map(([p, h]) => `${p}\n${h}\n`).join(''));
/// }
/// ```
fn tokio_decision_key(
    host_target: &str,
    rustflags: Option<&OsStr>,
    encoded_rustflags: Option<&OsStr>,
    build_rustflags: Option<&OsStr>,
    target_rustflags: Option<&OsStr>,
    target_rustflags_name: &str,
    source_lock: &[u8],
    manifest_hashes: &[(String, String)],
) -> String {
    // `material` is the exact byte text hashed into the cache key.
    let mut material: Vec<u8> = Vec::new();
    append_bytes(&mut material, CACHE_KEY_PREFIX.as_bytes());
    append_bytes(&mut material, CACHE_TOOL_VERSION.as_bytes());
    material.push(b'\n');
    append_bytes(&mut material, CACHE_SCHEMA.to_string().as_bytes());
    material.push(b'\n');
    append_bytes(&mut material, host_target.as_bytes());
    material.push(b'\n');
    // `append_environment_input` covers every rustflags input that can change cfg gating.
    append_environment_input(&mut material, "RUSTFLAGS", rustflags);
    append_environment_input(&mut material, "CARGO_ENCODED_RUSTFLAGS", encoded_rustflags);
    append_environment_input(&mut material, "CARGO_BUILD_RUSTFLAGS", build_rustflags);
    append_environment_input(&mut material, target_rustflags_name, target_rustflags);
    append_bytes(&mut material, sha256_hex(source_lock).as_bytes());
    material.push(b'\n');
    for (path, hash) in manifest_hashes {
        append_bytes(&mut material, path.as_bytes());
        material.push(b'\n');
        append_bytes(&mut material, hash.as_bytes());
        material.push(b'\n');
    }
    return sha256_hex(&material);
}

/// What:
///     `read_cached_tokio_decision` returns a cached decision only when its key inputs still match.
/// Why:
///     A valid cache hit avoids `cargo tree` on repeat calls;
///     any changed input falls back to resolving the graph again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readCachedTokioDecision(target: CrateTarget, paths: EntryPaths, sourceLock: Uint8Array, host: string): CachedTokioDecision | undefined {
///   // undefined means miss; a decision with no runtime means standard executor.
/// }
/// ```
pub(crate) fn read_cached_tokio_decision(
    target: &CrateTarget,
    paths: &EntryPaths,
    source_lock: &[u8],
    host_target: &str,
) -> Option<CachedTokioDecision> {
    // `read_to_string` treats a missing or unreadable cache as a miss.
    let text = match std::fs::read_to_string(&paths.tokio_decision_path) {
        Ok(text) => text,
        Err(_) => return None,
    };
    // `from_str` parses the cache document or falls back to a fresh lookup.
    let document: serde_json::Value = match serde_json::from_str(&text) {
        Ok(document) => document,
        Err(_) => return None,
    };
    // `as_u64` checks the schema version before reading any cached decision.
    if document.get("schema").and_then(serde_json::Value::as_u64) != Some(CACHE_SCHEMA) {
        return None;
    }
    // `as_str` checks the tool version stored beside the schema number.
    if document
        .get("tool_version")
        .and_then(serde_json::Value::as_str)
        != Some(CACHE_TOOL_VERSION)
    {
        return None;
    }
    // `as_str` reads the stored key that must match the current inputs.
    let stored_key = document.get("key").and_then(serde_json::Value::as_str)?;
    // `as_array` reads the manifest hashes recorded at resolution time.
    let manifests = document
        .get("manifests")
        .and_then(serde_json::Value::as_array)?;
    // `to_str` refuses a non-UTF-8 called manifest path.
    let called_manifest = target.manifest_path.to_str()?;
    // `workspace_manifest_path` names the workspace manifest that must be present in the cache inputs.
    let workspace_manifest = workspace_manifest_path(target)?;
    // `hashes` collects the current manifest hashes after verifying each stored one.
    let mut hashes: Vec<(String, String)> = Vec::new();
    // `has_called` and `has_workspace` prove the required manifests are in the cache input list.
    let mut has_called: bool = false;
    let mut has_workspace: bool = false;
    for entry in manifests {
        // `as_str` reads one recorded manifest path.
        let path = entry.get("path").and_then(serde_json::Value::as_str)?;
        // `as_str` reads the recorded content hash for that manifest.
        let stored_hash = entry.get("hash").and_then(serde_json::Value::as_str)?;
        if path == called_manifest {
            has_called = true;
        }
        if path == workspace_manifest {
            has_workspace = true;
        }
        // `std::fs::read` detects a deleted or unreadable manifest as a cache miss.
        let contents = match std::fs::read(path) {
            Ok(contents) => contents,
            Err(_) => return None,
        };
        // `sha256_hex` hashes the current manifest contents for comparison.
        let actual_hash = sha256_hex(&contents);
        if actual_hash != stored_hash {
            return None;
        }
        hashes.push((String::from(path), actual_hash));
    }
    if !has_called || !has_workspace {
        return None;
    }
    hashes.sort();
    // `rustflags` and `encoded_rustflags` are the direct rustflags inputs to the cache key.
    let rustflags = std::env::var_os("RUSTFLAGS");
    let encoded_rustflags = std::env::var_os("CARGO_ENCODED_RUSTFLAGS");
    // `build_rustflags` is Cargo's general build rustflags input.
    let build_rustflags = std::env::var_os("CARGO_BUILD_RUSTFLAGS");
    // `target_rustflags_name` is the target-specific rustflags variable for the host target.
    let target_rustflags_name: String = target_rustflags_variable_name(host_target);
    // `target_rustflags` is the target-specific rustflags value.
    let target_rustflags = std::env::var_os(&target_rustflags_name);
    // `decision_key` recomputes the key over the current host, rustflags, lock and manifest hashes.
    let computed_key = tokio_decision_key(
        host_target,
        rustflags.as_deref(),
        encoded_rustflags.as_deref(),
        build_rustflags.as_deref(),
        target_rustflags.as_deref(),
        &target_rustflags_name,
        source_lock,
        &hashes,
    );
    if computed_key != stored_key {
        return None;
    }
    // `runtime_value` holds either JSON null or the cached Tokio version and flavor fields.
    let runtime_value = document.get("runtime")?;
    // `match` decodes no runtime or a validated Tokio runtime record.
    let runtime = match runtime_value {
        serde_json::Value::Null => None,
        value => {
            // `as_str` reads the cached exact Tokio version.
            let version = value.get("version").and_then(serde_json::Value::as_str)?;
            // `parse` rejects a corrupted non-semver version string.
            if cargo_metadata::semver::Version::parse(version).is_err() {
                return None;
            }
            // `as_bool` reads whether multi-thread was enabled.
            let multi_thread = value
                .get("multi_thread")
                .and_then(serde_json::Value::as_bool)?;
            Some(ResolvedTokioRuntime {
                version: String::from(version),
                multi_thread,
            })
        }
    };
    // `standard_reason` is the cached fallback line,
    // or absent for a runtime or plain standard decision.
    let standard_reason: Option<String> = match document.get("standard_reason") {
        None => None,
        Some(serde_json::Value::Null) => None,
        Some(serde_json::Value::String(reason_text)) => Some(reason_text.clone()),
        Some(_) => return None,
    };
    // `Some(...)` is a hit with its runtime and optional fallback reason.
    return Some(CachedTokioDecision {
        runtime,
        standard_reason,
    });
}

/// What:
///     `write_cached_tokio_decision` stores the resolved runtime and its cache key in the entry.
/// Why:
///     A later call with the same lock,
///     manifests and host target can reuse the decision without running Cargo tree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeCachedTokioDecision(paths: EntryPaths, sourceLock: Uint8Array, host: string, manifestPaths: string[], runtime: ResolvedTokioRuntime | undefined, standardReason: string | undefined): void {
///   const manifests = hashManifests(manifestPaths);
///   if (!manifests) return;
///   writeAtomic(paths.tokioDecisionPath, JSON.stringify({ schema: 4, key: tokioDecisionKey(host, sourceLock, manifests), manifests, runtime, standard_reason: standardReason ?? null }) + '\n');
/// }
/// ```
pub(crate) fn write_cached_tokio_decision(
    paths: &EntryPaths,
    source_lock: &[u8],
    host_target: &str,
    manifest_paths: &[String],
    runtime: &Option<ResolvedTokioRuntime>,
    standard_reason: Option<&str>,
) -> Result<(), CliError> {
    // `hash_manifests` returns no cache write when a manifest cannot be read.
    let manifest_hashes = match hash_manifests(manifest_paths) {
        Some(hashes) => hashes,
        None => return Ok(()),
    };
    // `rustflags` and `encoded_rustflags` are the direct rustflags inputs to the cache key.
    let rustflags = std::env::var_os("RUSTFLAGS");
    let encoded_rustflags = std::env::var_os("CARGO_ENCODED_RUSTFLAGS");
    // `build_rustflags` is Cargo's general build rustflags input.
    let build_rustflags = std::env::var_os("CARGO_BUILD_RUSTFLAGS");
    // `target_rustflags_name` is the target-specific rustflags variable for the host target.
    let target_rustflags_name: String = target_rustflags_variable_name(host_target);
    // `target_rustflags` is the target-specific rustflags value.
    let target_rustflags = std::env::var_os(&target_rustflags_name);
    // `key` is the cache key over host, rustflags, lock and manifest hashes.
    let key = tokio_decision_key(
        host_target,
        rustflags.as_deref(),
        encoded_rustflags.as_deref(),
        build_rustflags.as_deref(),
        target_rustflags.as_deref(),
        &target_rustflags_name,
        source_lock,
        &manifest_hashes,
    );
    // `manifest_values` converts each manifest path and hash into a JSON object.
    let mut manifest_values: Vec<serde_json::Value> = Vec::new();
    for (path, hash) in &manifest_hashes {
        // `manifest_object` holds one manifest path and its content hash.
        let mut manifest_object = serde_json::Map::new();
        manifest_object.insert(
            String::from("path"),
            serde_json::Value::String(path.clone()),
        );
        manifest_object.insert(
            String::from("hash"),
            serde_json::Value::String(hash.clone()),
        );
        manifest_values.push(serde_json::Value::Object(manifest_object));
    }
    // `runtime_value` is JSON null or the Tokio version and flavor object.
    let runtime_value = match runtime {
        Some(choice) => {
            // `runtime_object` holds the cached Tokio version and multi-thread flag.
            let mut runtime_object = serde_json::Map::new();
            runtime_object.insert(
                String::from("version"),
                serde_json::Value::String(choice.version.clone()),
            );
            runtime_object.insert(
                String::from("multi_thread"),
                serde_json::Value::Bool(choice.multi_thread),
            );
            serde_json::Value::Object(runtime_object)
        }
        None => serde_json::Value::Null,
    };
    // `document_object` holds every field of the cache file.
    let mut document_object = serde_json::Map::new();
    document_object.insert(
        String::from("schema"),
        serde_json::Value::from(CACHE_SCHEMA),
    );
    document_object.insert(
        String::from("tool_version"),
        serde_json::Value::String(String::from(CACHE_TOOL_VERSION)),
    );
    document_object.insert(String::from("key"), serde_json::Value::String(key));
    document_object.insert(
        String::from("manifests"),
        serde_json::Value::Array(manifest_values),
    );
    document_object.insert(String::from("runtime"), runtime_value);
    // `standard_reason_value` is JSON null or the one-line fallback reason.
    let standard_reason_value = match standard_reason {
        Some(reason) => serde_json::Value::String(String::from(reason)),
        None => serde_json::Value::Null,
    };
    document_object.insert(String::from("standard_reason"), standard_reason_value);
    // `document` is the complete cache file value.
    let document = serde_json::Value::Object(document_object);
    // `to_string` encodes the JSON cache file body or reports why it failed.
    let mut text = match serde_json::to_string(&document) {
        Ok(text) => text,
        Err(error) => {
            return Err(CliError::new(format!(
                "cannot encode the Tokio decision cache {}: {error}",
                paths.tokio_decision_path.display()
            )));
        }
    };
    text.push('\n');
    // `write_atomic` replaces the cache file safely inside the held entry lock.
    write_atomic(&paths.tokio_decision_path, text.as_bytes())?;
    return Ok(());
}

/// The controls of this file,
/// compiled only for a test run.
#[cfg(test)]
#[path = "tokio_decision_cache_tests.rs"]
mod tests;

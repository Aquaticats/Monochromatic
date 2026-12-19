//! What:
//!     Finds whether the called crate's normal host build graph contains a registry Tokio 1.x.
//! Why:
//!     A future can wait on Tokio timers or tasks even when Tokio arrives through another dependency,
//!     while path or older Tokio crates must keep using the standard executor.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function resolvedTokioRuntime(target: CrateTarget): TokioRuntime | undefined
//! ```

/// What:
///     `CrateTarget` supplies the manifest path and crate folder Cargo tree reads.
/// Why:
///     The graph is read for the exact called package in its workspace.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type CrateTarget } from './crate_target.ts';
/// ```
use crate::crate_target::CrateTarget;
/// What:
///     `EntryPaths` names the entry folder whose cached Tokio decision is read and written.
/// Why:
///     The cache lives with the generated entry and is guarded by the entry lock.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type EntryPaths } from './entry_files.ts';
/// ```
use crate::entry_files::EntryPaths;
/// What:
///     `CliError` carries a failure message when the cache or host target cannot be read.
/// Why:
///     `?` returns the failure instead of panicking.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CliError } from './error.ts';
/// ```
use crate::error::CliError;
/// What:
///     `TreePackage`,
///     `parse_tree_packages` and `collect_manifest_paths` parse cargo tree lines and list input manifests.
/// Why:
///     The graph parser and cache-input list sit beside the resolver in their own module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { collectManifestPaths, parseTreePackages, type TreePackage } from './normal_dependency_tree.ts';
/// ```
use crate::normal_dependency_tree::{
    TreePackage,
    collect_manifest_paths,
    parse_tree_packages,
};
/// What:
///     `lockfile_refusal` recognizes Cargo's stale-lock error text without naming its internal flag.
/// Why:
///     A graph read failure on a stale lock gets the plain lock-update explanation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { lockfileRefusal } from './source_lock.ts';
/// ```
use crate::source_lock::lockfile_refusal;
/// What:
///     `ResolvedTokioRuntime` and `read_cached_tokio_decision` own the entry cache record.
/// Why:
///     The resolver reads a current cached decision,
///     while the caller stores a freshly resolved one after verifying its lock.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readCachedTokioDecision, type ResolvedTokioRuntime } from './tokio_decision_cache.ts';
/// ```
use crate::tokio_decision_cache::{
    ResolvedTokioRuntime,
    read_cached_tokio_decision,
};
/// What:
///     `GraphFailureInfo` holds the graph failure reason and lock staleness for the caller's diagnostic.
/// Why:
///     The diagnostic waits for the standard-executor lock attempt to know whether the call is refused.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type GraphFailureInfo } from './tokio_graph_failure.ts';
/// ```
use crate::tokio_graph_failure::GraphFailureInfo;
/// What:
///     `TreeResolutionOutcome`,
///     `resolve_tree_packages` and `collect_unfiltered_tree_packages` select the runtime and unfiltered manifests.
/// Why:
///     The tree scan sits in its own module beside the cache-resolution flow.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { collectUnfilteredTreePackages, resolveTreePackages, type TreeResolutionOutcome } from './tokio_tree_resolution.ts';
/// ```
use crate::tokio_tree_resolution::{
    TreeResolutionOutcome,
    collect_unfiltered_tree_packages,
    resolve_tree_packages,
};
/// What:
///     `Command` runs `cargo tree` and `rustc -vV`.
///     Its sibling shape is a shell string,
///     which would need quoting.
/// Why:
///     The graph comes from Cargo's own normal-edge tree for the toolchain host.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawnSync } from 'node:child_process';
/// ```
use std::process::Command;
/// What:
///     `OnceLock` stores one fallback host target triple for the whole process.
///     Its sibling `LazyLock` also computes once but only for a constant initializer.
/// Why:
///     An uncommon target needs at most one `rustc -vV` process per call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const hostTargetTriple = new Map<string, string>();
/// ```
use std::sync::OnceLock;

/// What:
///     `TokioResolution` carries the runtime,
///     the manifest paths a fresh graph read touched and its host target.
/// Why:
///     The caller writes the cache only after the generated lock verifies,
///     and a failed or cached resolution has no fresh cache inputs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TokioResolution = { runtime: ResolvedTokioRuntime | undefined; standardReason: string | undefined; manifestPaths: string[] | undefined; hostTarget: string | undefined; graphFailure: GraphFailureInfo | undefined };
/// ```
pub(crate) struct TokioResolution {
    /// The resolved registry Tokio 1.x runtime,
    /// or no runtime.
    pub(crate) runtime: Option<ResolvedTokioRuntime>,
    /// One-line reason a Tokio attempt fell back to the standard executor,
    /// or absent.
    pub(crate) standard_reason: Option<String>,
    /// Manifest paths from a successful graph read,
    /// or absent on failure or a cache hit.
    pub(crate) manifest_paths: Option<Vec<String>>,
    /// Host target for a fresh cache write,
    /// or absent on failure or a cache hit.
    pub(crate) host_target: Option<&'static str>,
    /// Facts for the one-line graph failure diagnostic,
    /// or absent when the graph was read.
    pub(crate) graph_failure: Option<GraphFailureInfo>,
}

/// What:
///     `resolved_tokio_runtime` reads the cached Tokio decision or resolves the normal host graph and stores it.
/// Why:
///     A repeat call reuses the decision with its entry and skips the graph read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function resolvedTokioRuntime(target: CrateTarget, paths: EntryPaths, sourceLock: Uint8Array): ResolvedTokioRuntime | undefined {
///   const host = hostTargetTriple();
///   const cached = readCachedTokioDecision(target, paths, sourceLock, host);
///   if (cached !== undefined) return cached;
///   const resolution = resolveTokioRuntimeUncached(target, sourceLock);
///   if (resolution.manifestPaths) writeCachedTokioDecision(paths, sourceLock, host, resolution.manifestPaths, resolution.runtime);
///   return resolution.runtime;
/// }
/// ```
pub(crate) fn resolved_tokio_runtime(
    target: &CrateTarget,
    paths: &EntryPaths,
    source_lock: &[u8],
) -> Result<TokioResolution, CliError> {
    // `host_target` is the host input to the cache key.
    let host_target: &str = host_target_triple()?;
    // A valid cached decision returns without running Cargo tree again.
    if let Some(cached) = read_cached_tokio_decision(target, paths, source_lock, host_target) {
        // `None` cache inputs mark a cache hit without a new cache write.
        return Ok(TokioResolution {
            runtime: cached.runtime,
            standard_reason: cached.standard_reason,
            manifest_paths: None,
            host_target: None,
            graph_failure: None,
        });
    }
    // `resolution` reads the normal host dependency graph from Cargo tree.
    let mut resolution: TokioResolution = resolve_tokio_runtime_uncached(target, source_lock)?;
    if resolution.manifest_paths.is_some() {
        // `Some(...)` records the host target for a fresh cache write after the lock verifies.
        resolution.host_target = Some(host_target);
    }
    return Ok(resolution);
}

/// What:
///     `resolve_tokio_runtime_uncached` runs the filtered graph read and unfiltered manifest read together,
///     then merges their local manifest paths.
/// Why:
///     The two `cargo tree` reads do not depend on each other,
///     so running them at the same time keeps the fresh-call cost near one read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function resolveTokioRuntimeUncached(target: CrateTarget, sourceLock: Uint8Array): TokioResolution {
///   return Promise.all([resolveFilteredTreeUncached(target, sourceLock), collectUnfilteredTreePackages(target)])
///     .then(([resolution, unfiltered]) => mergeManifestPaths(resolution, unfiltered));
/// }
/// ```
fn resolve_tokio_runtime_uncached(
    target: &CrateTarget,
    source_lock: &[u8],
) -> Result<TokioResolution, CliError> {
    return resolve_tokio_runtime_with_reader(target, source_lock, start_unfiltered_tree_reader);
}

/// What:
///     `ManifestTreeStarter` is the function shape that starts the unfiltered manifest tree thread.
/// Why:
///     A unit control can pass a failed start without exhausting OS threads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ManifestTreeStarter = (target: CrateTarget) => Result<ThreadHandle<ManifestPackage[] | undefined>, Error>;
/// ```
type ManifestTreeStarter =
    fn(&CrateTarget) -> std::io::Result<std::thread::JoinHandle<Option<Vec<TreePackage>>>>;

/// What:
///     `start_unfiltered_tree_reader` builds the named unfiltered manifest tree thread.
/// Why:
///     `Builder::spawn` reports an OS thread limit as an error instead of panicking like `thread::spawn`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function startUnfilteredTreeReader(target: CrateTarget): ThreadHandle {
///   return new Thread('rust-cli-fy-manifest-tree').spawn(() => collectUnfilteredTreePackages(target));
/// }
/// ```
fn start_unfiltered_tree_reader(
    target: &CrateTarget
) -> std::io::Result<std::thread::JoinHandle<Option<Vec<TreePackage>>>> {
    // `manifest_target` owns the called crate facts for the unfiltered tree thread.
    let manifest_target: CrateTarget = target.clone();
    // `Builder::spawn` returns a failed start as an error for the one-line graph diagnostic.
    return std::thread::Builder::new()
        .name(String::from("rust-cli-fy-manifest-tree"))
        .spawn(move || return collect_unfiltered_tree_packages(&manifest_target));
}

/// What:
///     `resolve_tokio_runtime_with_reader` reads both trees concurrently and merges their manifests.
/// Why:
///     The filtered graph read and unfiltered manifest read run in parallel,
///     and a failed thread start becomes the one-line graph diagnostic.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function resolveTokioRuntimeWithReader(target: CrateTarget, sourceLock: Uint8Array, startReader: ManifestTreeStarter): TokioResolution {
///   const handle = startReader(target);
///   if (handle.error) return graphReadFailure(target, `cannot start the unfiltered manifest tree thread: ${handle.error.message}`);
///   const filtered = resolveFilteredTreeUncached(target, sourceLock);
///   const manifests = handle.join();
///   return mergeManifestPaths(filtered, manifests);
/// }
/// ```
fn resolve_tokio_runtime_with_reader(
    target: &CrateTarget,
    source_lock: &[u8],
    start_reader: ManifestTreeStarter,
) -> Result<TokioResolution, CliError> {
    // `manifest_handle` starts the unfiltered tree read before the filtered graph read runs.
    let manifest_handle = match start_reader(target) {
        Ok(handle) => handle,
        Err(error) => {
            return Ok(graph_read_failure(
                target,
                format!("cannot start the unfiltered manifest tree thread: {error}"),
                false,
            ));
        }
    };
    // `filtered_result` runs the filtered graph read while the unfiltered tree runs in its thread.
    let filtered_result: Result<TokioResolution, CliError> =
        resolve_filtered_tree_uncached(target, source_lock);
    // `manifest_packages` joins the manifest read and propagates any unexpected panic.
    let manifest_packages: Option<Vec<TreePackage>> = match manifest_handle.join() {
        Ok(packages) => packages,
        Err(error) => std::panic::resume_unwind(error),
    };
    // `merged_resolution` is the filtered graph result; `?` returns a graph cache or read error.
    let mut merged_resolution: TokioResolution = filtered_result?;
    // `unfiltered_paths` adds local manifests for proc-macro and other unfiltered tree packages.
    if let Some(extra_packages) = manifest_packages
        && let Some(unfiltered_paths) = collect_manifest_paths(target, &extra_packages)
        && let Some(paths) = &mut merged_resolution.manifest_paths
    {
        paths.extend(unfiltered_paths);
        paths.sort();
        paths.dedup();
    }
    return Ok(merged_resolution);
}

/// What:
///     `resolve_filtered_tree_uncached` reads the called crate's normal host dependency graph with `cargo tree`.
/// Why:
///     `cargo tree --package <called> --edges normal,no-proc-macro` shows only the called package's normal target build:
///     default-members,
///     dev,
///     build,
///     proc-macro,
///     sibling workspace members and other platform targets stay out,
///     and it does not need dev-only crates downloaded.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function resolveFilteredTreeUncached(target: CrateTarget, sourceLock: Uint8Array): TokioResolution {
///   const stdout = spawnSync('cargo', ['tree', '--manifest-path', target.manifestPath, '--package', target.packageName, '--locked', '--prefix', 'none', '--edges', 'normal,no-proc-macro', '--format', '{p}\\t{f}']);
///   if (failed) return graphReadFailure(target, firstErrorLine(stderr));
///   return walkTreeLines(stdout);
/// }
/// ```
fn resolve_filtered_tree_uncached(
    target: &CrateTarget,
    source_lock: &[u8],
) -> Result<TokioResolution, CliError> {
    // `command` asks Cargo tree for normal edges only and skips proc-macro dependencies
    // because proc-macros run while compiling, not in the called library.
    let mut command: Command = Command::new("cargo");
    command.current_dir(&target.crate_directory);
    command.env("CARGO_TERM_COLOR", "never");
    command.arg("tree");
    command.arg("--manifest-path").arg(&target.manifest_path);
    command.arg("--package").arg(&target.package_name);
    command.arg("--locked");
    command.arg("--prefix").arg("none");
    command.arg("--edges").arg("normal,no-proc-macro");
    command.arg("--format").arg("{p}\t{f}");
    // `output` captures cargo tree's standard output and standard error.
    let output = match command.output() {
        Ok(output) => output,
        Err(error) => {
            return Ok(graph_read_failure(
                target,
                format!("cannot start cargo tree: {error}"),
                false,
            ));
        }
    };
    if !output.status.success() {
        // `from_utf8_lossy` keeps Cargo's error text for the one-line diagnostic.
        let stderr = String::from_utf8_lossy(&output.stderr).into_owned();
        // `stale_lock` records whether Cargo refused a stale lock instead of another graph error.
        let stale_lock: bool = lockfile_refusal(target, &stderr).is_some();
        // `reason` names what failed using the stale-lock explanation or Cargo's first error line.
        let reason: String = if stale_lock {
            String::from(
                "the called crate's Cargo.lock needs updating; run `cargo generate-lockfile` or `cargo update`",
            )
        } else {
            match first_nonempty_line(&stderr) {
                Some(line) => line,
                None => String::from("cargo tree failed without a message"),
            }
        };
        return Ok(graph_read_failure(target, reason, stale_lock));
    }
    // `stdout` holds one tab-separated package and feature line per graph package.
    let stdout: String = match String::from_utf8(output.stdout) {
        Ok(text) => text,
        Err(error) => {
            return Ok(graph_read_failure(
                target,
                format!("cargo tree output is not UTF-8: {error}"),
                false,
            ));
        }
    };
    // `packages` parses the tree output or reports an unreadable graph.
    let packages: Vec<TreePackage> = match parse_tree_packages(&stdout) {
        Some(packages) => packages,
        None => {
            return Ok(graph_read_failure(
                target,
                String::from("cargo tree printed no readable package lines"),
                false,
            ));
        }
    };
    // `lock_text` lets the resolver check that a Tokio version is pinned at crates.io.
    let lock_text: &str = match std::str::from_utf8(source_lock) {
        Ok(text) => text,
        Err(error) => {
            return Ok(graph_read_failure(
                target,
                format!(
                    "the Cargo.lock at {} is not UTF-8: {error}",
                    target.workspace_lock_path.display()
                ),
                false,
            ));
        }
    };
    // `outcome` checks the root package and finds the called graph's registry Tokio 1.x.
    let runtime: Option<ResolvedTokioRuntime> =
        match resolve_tree_packages(target, &packages, lock_text) {
            TreeResolutionOutcome::Resolved {
                runtime,
            } => runtime,
            TreeResolutionOutcome::WrongRoot => {
                return Ok(graph_read_failure(
                    target,
                    format!(
                        "cargo tree output did not list crate {}",
                        target.package_name
                    ),
                    false,
                ));
            }
            TreeResolutionOutcome::LockFailure {
                reason,
            } => {
                return Ok(graph_read_failure(target, reason, false));
            }
        };
    // `manifest_paths` lists every local manifest and workspace root the filtered graph read depends on.
    let manifest_paths: Option<Vec<String>> = collect_manifest_paths(target, &packages);
    return Ok(TokioResolution {
        runtime,
        standard_reason: None,
        manifest_paths,
        host_target: None,
        graph_failure: None,
    });
}

/// What:
///     `graph_read_failure` writes one diagnostic line and returns the standard-executor fallback.
/// Why:
///     A graph read failure must name the crate and failure,
///     say whether async calls fall back or the call is refused,
///     and avoid caching an uncertain decision.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function graphReadFailure(target: CrateTarget, reason: string, staleLock: boolean): TokioResolution {
///   console.error(staleLock ? `... this call is refused; run cargo tree ... --locked ...` : `... async calls ... standard executor ...`);
///   return { runtime: undefined, manifestPaths: undefined, hostTarget: undefined };
/// }
/// ```
fn graph_read_failure(
    _target: &CrateTarget,
    reason: String,
    stale_lock: bool,
) -> TokioResolution {
    return TokioResolution {
        runtime: None,
        standard_reason: None,
        manifest_paths: None,
        host_target: None,
        graph_failure: Some(GraphFailureInfo {
            reason,
            stale_lock,
        }),
    };
}

/// What:
///     `first_nonempty_line` returns the first trimmed nonblank line of Cargo's error text.
/// Why:
///     The one-line graph diagnostic needs Cargo's actual failure without multi-line noise.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function firstNonemptyLine(text: string): string | undefined {
///   return text.split('\n').map(line => line.trim()).find(line => line.length > 0);
/// }
/// ```
fn first_nonempty_line(text: &str) -> Option<String> {
    for line in text.lines() {
        // `trim` removes Cargo's indentation around error lines.
        let trimmed: &str = line.trim();
        if !trimmed.is_empty() {
            return Some(String::from(trimmed));
        }
    }
    return None;
}

/// What:
///     `host_target_triple` returns the host target triple used in the cache key.
/// Why:
///     The cache key records the host target without spawning Rustc on common targets;
///     cargo tree itself reads the graph for the toolchain's host.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function hostTargetTriple(): string {
///   return compileTimeHostTarget() ?? execFileSync('rustc', ['-vV']).split('\n').find(line => line.startsWith('host: ')).slice(6).trim();
/// }
/// ```
fn host_target_triple() -> Result<&'static str, CliError> {
    // `compile_time_host_target` covers common build targets from compile-time cfg flags.
    if let Some(host) = compile_time_host_target() {
        return Ok(host);
    }
    /// What:
    ///     `HOST_TARGET_TRIPLE` stores the first fallback lookup result for every later call in this process.
    /// Why:
    ///     An uncommon target needs at most one `rustc -vV` process per call.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const HOST_TARGET_TRIPLE = { value: undefined as string | Error | undefined };
    /// ```
    static HOST_TARGET_TRIPLE: OnceLock<Result<String, String>> = OnceLock::new();
    // `get_or_init` computes the triple once and returns the stored result.
    let cached: &Result<String, String> = HOST_TARGET_TRIPLE.get_or_init(read_host_target_triple);
    // `match` returns the cached host text or a fresh tool error clone.
    match cached {
        Ok(host) => return Ok(host.as_str()),
        Err(message) => return Err(CliError::new(message.clone())),
    }
}

/// What:
///     `compile_time_host_target` maps compile-time architecture and environment flags to the host triple.
/// Why:
///     Reading the target from the binary avoids a `rustc` child process on every call for common targets.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function compileTimeHostTarget(): string | undefined {
///   if (process.platform === 'linux' && cfg.targetEnv === 'gnu' && process.arch === 'x64') return 'x86_64-unknown-linux-gnu';
///   return undefined;
/// }
/// ```
fn compile_time_host_target() -> Option<&'static str> {
    // `arch` and `os` name the running binary's architecture and operating system.
    let arch: &str = std::env::consts::ARCH;
    let os: &str = std::env::consts::OS;
    // GNU and musl Linux targets cover the repository's Linux builds.
    if os == "linux" && cfg!(target_env = "gnu") {
        if arch == "x86_64" {
            return Some("x86_64-unknown-linux-gnu");
        }
        if arch == "aarch64" {
            return Some("aarch64-unknown-linux-gnu");
        }
    }
    if os == "linux" && cfg!(target_env = "musl") {
        if arch == "x86_64" {
            return Some("x86_64-unknown-linux-musl");
        }
        if arch == "aarch64" {
            return Some("aarch64-unknown-linux-musl");
        }
    }
    // Apple targets in this repository are arm64 only.
    if os == "macos" && arch == "aarch64" {
        return Some("aarch64-apple-darwin");
    }
    // The Windows MSVC target is listed for completeness even though Windows is out of scope.
    if os == "windows" && cfg!(target_env = "msvc") && arch == "x86_64" {
        return Some("x86_64-pc-windows-msvc");
    }
    // `None` lets the rustc fallback answer an uncovered target.
    return None;
}

/// What:
///     `read_host_target_triple` runs `rustc -vV` and extracts the host target triple line.
/// Why:
///     `OnceLock::get_or_init` takes a named function here because the lookup reads no outer state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readHostTargetTriple(): string {
///   return execFileSync('rustc', ['-vV']).split('\n').find(line => line.startsWith('host: ')).slice(6).trim();
/// }
/// ```
fn read_host_target_triple() -> Result<String, String> {
    // `output` captures rustc's version text, which includes the host line.
    let output = match Command::new("rustc").arg("-vV").output() {
        Ok(output) => output,
        Err(error) => {
            return Err(format!(
                "cannot start rustc -vV to learn the host target platform: {error}"
            ));
        }
    };
    if !output.status.success() {
        // `from_utf8_lossy` keeps rustc's error text for the tool message.
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(format!(
            "rustc -vV failed while learning the host target platform: {}",
            stderr.trim()
        ));
    }
    // `from_utf8_lossy` reads rustc's version text.
    let stdout = String::from_utf8_lossy(&output.stdout);
    for line in stdout.lines() {
        // `strip_prefix` finds the one line naming the host triple.
        if let Some(host) = line.strip_prefix("host: ") {
            return Ok(host.trim().to_owned());
        }
    }
    return Err(String::from(
        "rustc -vV printed no host target platform line",
    ));
}

/// The controls of this file,
/// compiled only for a test run.
#[cfg(test)]
#[path = "resolved_tokio_runtime_tests.rs"]
mod tests;

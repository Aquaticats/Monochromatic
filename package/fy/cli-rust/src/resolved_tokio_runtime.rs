//! What:
//!     Finds whether the called crate's resolved dependency graph on this platform contains a registry Tokio 1.x.
//! Why:
//!     A future can wait on Tokio timers or tasks even when Tokio arrives through another dependency,
//!     while path or older Tokio crates must keep using the standard executor.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function resolvedTokioRuntime(target: CrateTarget): TokioRuntime | undefined
//! ```

/// What:
///     `CrateTarget` supplies the manifest path and crate folder Cargo metadata reads.
/// Why:
///     The resolved graph is read for the exact called package in its workspace.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type CrateTarget } from './crate_target.ts';
/// ```
use crate::crate_target::CrateTarget;
/// What:
///     `CliError` carries a failure message when the host target platform cannot be read.
/// Why:
///     `cargo metadata --filter-platform` needs the host target triple.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CliError } from './error.ts';
/// ```
use crate::error::CliError;
/// What:
///     `DependencyKind`,
///     `MetadataCommand`,
///     `Package` and `PackageId` are the typed view of Cargo metadata.
///     Their sibling shape is parsing Cargo's JSON output by hand.
/// Why:
///     The resolved graph names each package,
///     its version and source and the kinds of each edge.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { DependencyKind, MetadataCommand, type Package, type PackageId } from 'cargo_metadata';
/// ```
use cargo_metadata::{
    DependencyKind,
    MetadataCommand,
    Package,
    PackageId,
};
/// What:
///     `Path` is a borrowed filesystem path.
///     Its sibling `PathBuf` owns one but is not needed for comparing metadata manifest paths.
/// Why:
///     The called package is matched by its canonical manifest path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Plain strings.
/// ```
use std::path::Path;
/// What:
///     `Command` runs `rustc -vV` to learn the host target triple.
///     Its sibling shape is a shell string,
///     which would need quoting.
/// Why:
///     Cargo metadata filters the resolved graph to one platform.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawnSync } from 'node:child_process';
/// ```
use std::process::Command;
/// What:
///     `OnceLock` stores one host target triple for the whole process.
///     Its sibling `LazyLock` also computes once but only for a constant initializer.
/// Why:
///     Every call that resolves Tokio needs the same host triple without repeated `rustc` processes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const hostTargetTriple = new Map<string, string>();
/// ```
use std::sync::OnceLock;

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
///     `resolved_tokio_runtime` reads the called crate's resolved graph filtered to the host platform.
/// Why:
///     Only normal edges count,
///     optional dependencies count only when enabled,
///     and other platform targets stay out,
///     matching what the called library actually builds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function resolvedTokioRuntime(target: CrateTarget): ResolvedTokioRuntime | undefined {
///   const metadata = cargoMetadata({ manifestPath: target.manifestPath, locked: true, filterPlatform: host });
///   const root = metadata.packages.find(p => p.manifestPath === target.manifestPath);
///   return walkNormalEdges(metadata, root.id).find(p => isRegistryTokio1(p));
/// }
/// ```
pub(crate) fn resolved_tokio_runtime(
    target: &CrateTarget
) -> Result<Option<ResolvedTokioRuntime>, CliError> {
    // `host_target_triple` gives `cargo metadata --filter-platform` the platform Cargo is building for.
    let host_target: &str = host_target_triple()?;
    // `command` is Cargo's own metadata command with the called crate manifest and host platform filter.
    let mut command: MetadataCommand = MetadataCommand::new();
    command.manifest_path(&target.manifest_path);
    command.current_dir(&target.crate_directory);
    // `vec!` builds the extra Cargo flags: no lock changes and only the host platform's graph.
    command.other_options(vec![
        String::from("--locked"),
        String::from("--filter-platform"),
        String::from(host_target),
    ]);
    // `exec` runs Cargo metadata; a stale or unreadable graph leaves the existing lock and build errors in place.
    let metadata = match command.exec() {
        Ok(metadata) => metadata,
        Err(_) => return Ok(None),
    };
    // `called_package` is the package whose manifest the caller named.
    let mut called_package_candidate: Option<&Package> = None;
    for package in &metadata.packages {
        if Path::new(package.manifest_path.as_str()) == target.manifest_path.as_path() {
            called_package_candidate = Some(package);
            break;
        }
    }
    let called_package: &Package = match called_package_candidate {
        Some(package) => package,
        None => return Ok(None),
    };
    // `resolve` holds the nodes and normal dependency edges Cargo resolved.
    let resolve = match &metadata.resolve {
        Some(resolve) => resolve,
        None => return Ok(None),
    };
    // `pending` is the work stack of package ids still to visit.
    let mut pending: Vec<&PackageId> = Vec::new();
    pending.push(&called_package.id);
    // `visited` records package ids already inspected so cycles terminate.
    let mut visited: Vec<&PackageId> = Vec::new();
    // The loop visits every package reachable from the called package through normal edges.
    while let Some(package_id) = pending.pop() {
        // A package reached along two dependency paths needs one visit.
        let mut already_visited: bool = false;
        for seen in &visited {
            if *seen == package_id {
                already_visited = true;
                break;
            }
        }
        if already_visited {
            continue;
        }
        visited.push(package_id);
        // `node` carries this package's resolved features and outgoing edges.
        let mut found_node = None;
        for node in &resolve.nodes {
            if &node.id == package_id {
                found_node = Some(node);
                break;
            }
        }
        let node = match found_node {
            Some(node) => node,
            None => continue,
        };
        // `package` carries this package's name, version and source.
        let mut found_package = None;
        for package in &metadata.packages {
            if &package.id == package_id {
                found_package = Some(package);
                break;
            }
        }
        let package: &Package = match found_package {
            Some(package) => package,
            None => continue,
        };
        // A registry Tokio 1.x package supplies the runtime and its resolved features choose the runtime flavor.
        if package.name.as_ref() == "tokio" && is_registry_tokio_1(package) {
            // `multi_thread` is true when the crate's resolved Tokio features enable the multi-thread runtime.
            let mut multi_thread: bool = false;
            for feature in &node.features {
                if feature.as_ref() == "rt-multi-thread" {
                    multi_thread = true;
                    break;
                }
            }
            // `Ok(Some(...))` returns the found runtime to the call runner.
            return Ok(Some(ResolvedTokioRuntime {
                version: package.version.to_string(),
                multi_thread,
            }));
        }
        // Each outgoing normal dependency joins the stack; dev and build edges never link the library.
        for dependency in &node.deps {
            // `is_normal` treats an edge as normal when at least one dependency kind is normal.
            let mut is_normal: bool = false;
            for kind in &dependency.dep_kinds {
                if kind.kind == DependencyKind::Normal {
                    is_normal = true;
                    break;
                }
            }
            if is_normal {
                pending.push(&dependency.pkg);
            }
        }
    }
    // `Ok(None)` reports that no reachable registry Tokio 1.x package exists.
    return Ok(None);
}

/// What:
///     `is_registry_tokio_1` reports whether one resolved package is Tokio major version 1 from crates.io.
/// Why:
///     The generated manifest writes `tokio = { version = "=..." }` without a registry or path,
///     so only a crates.io Tokio 1.x entry can be pinned without changing the called crate's lock.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isRegistryTokio1(pkg: Package): boolean {
///   return pkg.name === 'tokio' && pkg.version.major === 1 && pkg.source?.isCratesIo === true;
/// }
/// ```
fn is_registry_tokio_1(package: &Package) -> bool {
    // `version.major` reads the leading version number; its sibling `minor` and `patch` parts do not decide the major line.
    let is_major_one: bool = package.version.major == 1;
    // `is_crates_io` checks the exact crates.io registry source; path and git sources return false.
    let mut is_crates_io: bool = false;
    if let Some(source) = &package.source {
        is_crates_io = source.is_crates_io();
    }
    return is_major_one && is_crates_io;
}

/// What:
///     `host_target_triple` reads and caches the host target triple from `rustc -vV`.
/// Why:
///     Cargo metadata needs the triple for `--filter-platform` so dependencies for other targets stay out.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function hostTargetTriple(): string {
///   return execFileSync('rustc', ['-vV']).split('\n').find(line => line.startsWith('host: ')).slice(6).trim();
/// }
/// ```
fn host_target_triple() -> Result<&'static str, CliError> {
    /// What:
    ///     `HOST_TARGET_TRIPLE` stores the first lookup result for every later call in this process.
    /// Why:
    ///     Repeated calls need the host triple without spawning `rustc -vV` again.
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

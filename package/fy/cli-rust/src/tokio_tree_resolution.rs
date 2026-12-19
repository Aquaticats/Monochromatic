//! What:
//!     Resolves the called package's Tokio runtime from parsed cargo tree packages.
//! Why:
//!     The root-name guard and unfiltered manifest tree sit apart from the cache-resolution flow.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function resolveTreePackages(target: CrateTarget, packages: TreePackage[], lockText: string): TreeResolutionOutcome;
//! function collectUnfilteredTreePackages(target: CrateTarget): TreePackage[] | undefined;
//! ```

/// What:
///     `CrateTarget` supplies the called package name and workspace lock path for tree resolution.
/// Why:
///     The root-name guard compares its package name and lock source checks read its lock path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type CrateTarget } from './crate_target.ts';
/// ```
use crate::crate_target::CrateTarget;
/// What:
///     `lockfile_pins_crates_io_package` checks that a Tokio version is pinned at crates.io.
/// Why:
///     Only a crates.io Tokio 1.x entry can be pinned by the generated plain Tokio dependency.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { lockfilePinsCratesIoPackage } from './lockfile_policy.ts';
/// ```
use crate::lockfile_policy::lockfile_pins_crates_io_package;
/// What:
///     `parse_tree_packages` turns cargo tree lines into package names,
///     versions,
///     features and manifests.
/// Why:
///     Two tree reads feed their package lines through the same literal parser.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { parseTreePackages, type TreePackage } from './normal_dependency_tree.ts';
/// ```
use crate::normal_dependency_tree::{
    TreePackage,
    parse_tree_packages,
};
/// What:
///     `ResolvedTokioRuntime` holds the exact Tokio version and whether its features enable multi-thread.
/// Why:
///     The selected tree line supplies both fields for the generated manifest and runtime choice.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type ResolvedTokioRuntime } from './tokio_decision_cache.ts';
/// ```
use crate::tokio_decision_cache::ResolvedTokioRuntime;
/// What:
///     `Command` runs the unfiltered `cargo tree` manifest scan.
///     Its sibling shape is a shell string,
///     which would need quoting.
/// Why:
///     The manifest scan needs Cargo's own workspace and path package selection.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawnSync } from 'node:child_process';
/// ```
use std::process::Command;

/// What:
///     `TreeResolutionOutcome` is the result of checking the first tree package and scanning Tokio lines.
/// Why:
///     The root-name check runs before pin and feature lookups,
///     and a lock parse failure becomes a graph diagnostic.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TreeResolutionOutcome =
///   | { kind: 'resolved'; runtime: ResolvedTokioRuntime | undefined }
///   | { kind: 'wrong-root' }
///   | { kind: 'lock-failure'; reason: string };
/// ```
pub(crate) enum TreeResolutionOutcome {
    /// The tree listed the called package first and yields its registry Tokio runtime.
    Resolved {
        /// The selected runtime,
        /// or no crates.io Tokio 1.x.
        runtime: Option<ResolvedTokioRuntime>,
    },
    /// The first package was not the called package.
    WrongRoot,
    /// The source lock could not be read while checking the lock source.
    LockFailure {
        /// The lock parse error text.
        reason: String,
    },
}

/// What:
///     `resolve_tree_packages` checks the first package is the called crate and finds its registry Tokio 1.x.
/// Why:
///     The root-name guard rejects a graph printed for another package,
///     and the first crates.io Tokio 1.x line supplies its own enabled features.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function resolveTreePackages(target: CrateTarget, packages: TreePackage[], lockText: string): TreeResolutionOutcome {
///   if (packages[0]?.name !== target.packageName) return { kind: 'wrong-root' };
///   for (const pkg of packages) { /* check pinned crates.io Tokio 1.x */ }
///   return { kind: 'resolved', runtime };
/// }
/// ```
pub(crate) fn resolve_tree_packages(
    target: &CrateTarget,
    packages: &[TreePackage],
    lock_text: &str,
) -> TreeResolutionOutcome {
    // The first tree line must be the called crate; otherwise the graph output is not for this call.
    let root_matches: bool = match packages.first() {
        Some(package) => package.name == target.package_name,
        None => false,
    };
    if !root_matches {
        return TreeResolutionOutcome::WrongRoot;
    }
    // `runtime` becomes the first reachable crates.io Tokio 1.x with its own tree features.
    let mut runtime: Option<ResolvedTokioRuntime> = None;
    for package in packages {
        if package.name != "tokio" {
            continue;
        }
        // `parse` checks the tree version is a semantic version before checking its major line.
        let version = match cargo_metadata::semver::Version::parse(&package.version) {
            Ok(version) => version,
            Err(_) => continue,
        };
        if version.major != 1 {
            continue;
        }
        // `is_crates_io` checks the lock source so path,
        // git or alternate-registry Tokio stays on the standard executor.
        let is_crates_io: bool = match lockfile_pins_crates_io_package(
            lock_text,
            &target.workspace_lock_path,
            "tokio",
            &package.version,
        ) {
            Ok(pinned) => pinned,
            Err(error) => {
                return TreeResolutionOutcome::LockFailure {
                    reason: error.to_string(),
                };
            }
        };
        if !is_crates_io {
            continue;
        }
        // `multi_thread` uses this tree line's features, which are the called build's own Tokio features.
        let mut multi_thread: bool = false;
        for feature in &package.features {
            if feature == "rt-multi-thread" {
                multi_thread = true;
                break;
            }
        }
        // `Some(...)` records the found runtime and stops at the first registry Tokio 1.x.
        runtime = Some(ResolvedTokioRuntime {
            version: package.version.clone(),
            multi_thread,
        });
        break;
    }
    return TreeResolutionOutcome::Resolved {
        runtime,
    };
}

/// What:
///     `collect_unfiltered_tree_packages` reads local package manifests from the unfiltered package tree.
/// Why:
///     The cache key must include proc-macro and other excluded local manifests,
///     while the offline flag avoids downloading dev-only registry crates.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function collectUnfilteredTreePackages(target: CrateTarget): TreePackage[] | undefined {
///   for (const edges of ['normal,build,dev', 'normal,build']) {
///     const out = spawnSync('cargo', ['tree', '--manifest-path', target.manifestPath, '--package', target.packageName, '--locked', '--prefix', 'none', '--edges', edges, '--format', '{p}\\t{f}', '--offline']);
///     if (out.status === 0) return parseTreePackages(out.stdout);
///   }
///   return undefined;
/// }
/// ```
pub(crate) fn collect_unfiltered_tree_packages(target: &CrateTarget) -> Option<Vec<TreePackage>> {
    for edges in ["normal,build,dev", "normal,build"] {
        // `command` asks Cargo tree for all package kinds without filtering feature nodes.
        let mut command: Command = Command::new("cargo");
        command.current_dir(&target.crate_directory);
        command.env("CARGO_TERM_COLOR", "never");
        command.arg("tree");
        command.arg("--manifest-path").arg(&target.manifest_path);
        command.arg("--package").arg(&target.package_name);
        command.arg("--locked");
        command.arg("--prefix").arg("none");
        command.arg("--edges").arg(edges);
        command.arg("--format").arg("{p}\t{f}");
        command.arg("--offline");
        // `output` captures the unfiltered tree; a failure falls back to the next edge set.
        let output = match command.output() {
            Ok(output) => output,
            Err(_) => continue,
        };
        if !output.status.success() {
            continue;
        }
        // `stdout` holds the unfiltered tree text when Cargo printed UTF-8.
        let stdout: String = match String::from_utf8(output.stdout) {
            Ok(text) => text,
            Err(_) => continue,
        };
        // `Some(...)` returns the parsed package lines when they are readable.
        if let Some(packages) = parse_tree_packages(&stdout) {
            return Some(packages);
        }
    }
    return None;
}

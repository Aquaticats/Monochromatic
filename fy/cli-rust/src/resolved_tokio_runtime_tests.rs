//! What:
//!     Controls for resolving a Tokio runtime from parsed cargo tree packages.
//! Why:
//!     The first tree package must be the called crate before any Tokio line can select a runtime.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import * as resolvedTokioRuntime from './resolved_tokio_runtime.ts';
//! ```

/// What:
///     Every item in `resolved_tokio_runtime.rs` and the package line shape.
/// Why:
///     The controls call the tree package resolution helper directly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as resolvedTokioRuntime from './resolved_tokio_runtime.ts';
/// import { type TreePackage } from './normal_dependency_tree.ts';
/// ```
use super::*;
/// What:
///     `TreeResolutionOutcome` and `resolve_tree_packages` own the first-package guard and Tokio scan.
/// Why:
///     The controls call the moved tree resolution helper directly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { resolveTreePackages, type TreeResolutionOutcome } from './tokio_tree_resolution.ts';
/// ```
use crate::tokio_tree_resolution::{
    TreeResolutionOutcome,
    resolve_tree_packages,
};
/// What:
///     `PathBuf` owns the dummy paths in a direct resolution target.
/// Why:
///     The resolution helper only reads the called package name and lock path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Plain strings.
/// ```
use std::path::PathBuf;

/// What:
///     Builds a target whose package name and lock path can be used without touching the filesystem.
/// Why:
///     The resolution helper takes a `CrateTarget` and reads only its package name and lock path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function resolutionTarget(): CrateTarget {
///   return { packageName: 'called', manifestPath: '/called/Cargo.toml', workspaceLockPath: '/called/Cargo.lock', ... };
/// }
/// ```
fn resolution_target() -> CrateTarget {
    return CrateTarget {
        manifest_path: PathBuf::from("/called/Cargo.toml"),
        package_name: String::from("called"),
        library_name: String::from("called"),
        crate_directory: PathBuf::from("/called"),
        workspace_lock_path: PathBuf::from("/called/Cargo.lock"),
        target_directory: PathBuf::from("/called/target"),
        build_directory: None,
    };
}

/// What:
///     Checks that a tree whose first package is another crate is refused before a Tokio line is read.
/// Why:
///     Without the root-name check a graph printed for another package could select a runtime for this call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const outcome = resolveTreePackages(target, [otherPackage, tokioPackage], pinnedTokioLock);
/// expect(outcome.kind).toBe('wrong-root');
/// ```
#[test]
fn a_tree_not_starting_with_the_called_crate_is_refused() {
    // `target` names the called crate.
    let target = resolution_target();
    // `packages` lists another package first and a crates.io Tokio line second.
    let packages: Vec<TreePackage> = vec![
        TreePackage {
            name: String::from("other-package"),
            version: String::from("1.0.0"),
            features: Vec::new(),
            local_manifest: None,
        },
        TreePackage {
            name: String::from("tokio"),
            version: String::from("1.54.2"),
            features: vec![String::from("rt")],
            local_manifest: None,
        },
    ];
    // `lock_text` pins the Tokio line at crates.io so only the root check refuses it.
    let lock_text: &str = "[[package]]\nname = \"tokio\"\nversion = \"1.54.2\"\nsource = \"registry+https://github.com/rust-lang/crates.io-index\"\n";
    match resolve_tree_packages(&target, &packages, lock_text) {
        TreeResolutionOutcome::WrongRoot => {}
        _ => panic!("a tree starting with another package must be refused"),
    }
}

/// What:
///     Checks that a tree starting with the called crate finds its crates.io Tokio runtime.
/// Why:
///     The root check must accept the normal cargo tree output and keep reading its Tokio line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const outcome = resolveTreePackages(target, [calledPackage, tokioPackage], pinnedTokioLock);
/// expect(outcome.kind).toBe('resolved');
/// expect(outcome.runtime.version).toBe('1.54.2');
/// ```
#[test]
fn a_tree_starting_with_the_called_crate_finds_its_tokio_runtime() {
    // `target` names the called crate.
    let target = resolution_target();
    // `packages` lists the called package first and a crates.io Tokio line second.
    let packages: Vec<TreePackage> = vec![
        TreePackage {
            name: String::from("called"),
            version: String::from("0.1.0"),
            features: Vec::new(),
            local_manifest: None,
        },
        TreePackage {
            name: String::from("tokio"),
            version: String::from("1.54.2"),
            features: vec![String::from("rt")],
            local_manifest: None,
        },
    ];
    // `lock_text` pins the Tokio line at crates.io.
    let lock_text: &str = "[[package]]\nname = \"tokio\"\nversion = \"1.54.2\"\nsource = \"registry+https://github.com/rust-lang/crates.io-index\"\n";
    let resolved_runtime = match resolve_tree_packages(&target, &packages, lock_text) {
        TreeResolutionOutcome::Resolved {
            runtime,
        } => runtime,
        _ => panic!("the called package tree must resolve"),
    };
    let runtime = resolved_runtime.expect("the tokio line yields a runtime");
    assert_eq!(runtime.version, "1.54.2");
    assert!(!runtime.multi_thread);
}

/// What:
///     `failing_reader` reports a failed thread start like an exhausted thread limit.
/// Why:
///     The control needs a deterministic failed `Builder` start without touching OS limits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function failingReader(_target: CrateTarget): Result<ThreadHandle, Error> { return Err(new Error('thread limit')); }
/// ```
fn failing_reader(
    _target: &CrateTarget
) -> std::io::Result<std::thread::JoinHandle<Option<Vec<TreePackage>>>> {
    return Err(std::io::Error::other("thread limit"));
}

/// What:
///     Checks that a failed manifest tree thread start becomes a one-line graph diagnostic.
/// Why:
///     A busy OS thread limit must not panic the call;
///     it reports the failure and lets the standard-executor attempt decide the outcome.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const resolution = resolveTokioRuntimeWithReader(target, lock, failingReader);
/// expect(resolution.graphFailure.diagnosticLine(target, false)).toContain('cannot start the unfiltered manifest tree thread: thread limit');
/// ```
#[test]
fn a_failed_manifest_tree_thread_start_becomes_a_graph_diagnostic() {
    // `target` names the called crate.
    let target = resolution_target();
    // `resolution` is the graph result from a failed thread start.
    let resolution = resolve_tokio_runtime_with_reader(&target, b"lock", failing_reader)
        .expect("a failed thread start becomes a resolution");
    assert!(resolution.runtime.is_none());
    assert!(resolution.manifest_paths.is_none());
    // `failure` holds the graph failure facts carried to the caller.
    let failure = resolution
        .graph_failure
        .expect("a failed thread start records a graph failure");
    // `line` is the one-line diagnostic formatted for a running standard call.
    let line: String = failure.diagnostic_line(&target, false);
    assert!(line.contains("cannot start the unfiltered manifest tree thread: thread limit"));
    assert!(line.contains("standard executor"));
}

//! What:
//!     Controls for the unfiltered cargo tree command shape.
//! Why:
//!     The offline flag keeps the manifest scan from downloading dev-only registry crates.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import * as tokioTreeResolution from './tokio_tree_resolution.ts';
//! ```

/// What:
///     Every item in `tokio_tree_resolution.rs`.
/// Why:
///     The control builds the unfiltered command directly and inspects its arguments.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as tokioTreeResolution from './tokio_tree_resolution.ts';
/// ```
use super::*;
/// What:
///     `PathBuf` owns the dummy paths of the command target.
/// Why:
///     The command builder reads only the target's paths and package name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Plain strings.
/// ```
use std::path::PathBuf;

/// What:
///     Builds a called-crate target for command-shape controls.
/// Why:
///     The command builder needs every path field to produce the complete argument list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function commandTarget(): CrateTarget {
///   return { manifestPath: '/called/Cargo.toml', packageName: 'called', crateDirectory: '/called', ... };
/// }
/// ```
fn command_target() -> CrateTarget {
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
///     Checks that the unfiltered tree command carries `--offline`,
///     the chosen edges,
///     the called package and the locked flag.
/// Why:
///     Removing the offline flag would make Cargo fetch dev-only crates the call does not need.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const args = [...unfilteredTreeCommand(commandTarget(), 'normal,build,dev').args].map(String);
/// expect(args).toContain('--offline');
/// expect(args).toContain('normal,build,dev');
/// expect(args).toContain('--package');
/// expect(args).toContain('--locked');
/// ```
#[test]
fn the_unfiltered_tree_command_is_offline_and_locked() {
    // `target` names the called crate used to build the command.
    let target = command_target();
    // `args` collects the command's own arguments as text for assertions.
    let args: Vec<String> = unfiltered_tree_command(&target, "normal,build,dev")
        .get_args()
        .map(|argument| return argument.to_string_lossy().into_owned())
        .collect();
    assert!(args.contains(&String::from("--offline")));
    assert!(args.contains(&String::from("--locked")));
    assert!(args.contains(&String::from("normal,build,dev")));
    assert!(args.contains(&String::from("--package")));
    assert!(args.contains(&String::from("called")));
}

/// What:
///     `fallback_runner` fails the full dev edge set and returns one package for `normal,build`.
/// Why:
///     The control proves the fallback edge set is tried when the unfiltered dev read fails.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function fallbackRunner(_target: CrateTarget, edges: string): TreePackage[] | undefined {
///   return edges === 'normal,build' ? [{ name: 'fx-pm', version: '0.1.0', features: [], localManifest: undefined }] : undefined;
/// }
/// ```
fn fallback_runner(
    _target: &CrateTarget,
    edges: &str,
) -> Option<Vec<TreePackage>> {
    if edges != "normal,build" {
        return None;
    }
    // `Some(...)` returns one parsed package for the fallback edge set.
    return Some(vec![TreePackage {
        name: String::from("fx-pm"),
        version: String::from("0.1.0"),
        features: Vec::new(),
        local_manifest: None,
    }]);
}

/// What:
///     Checks that a failed `normal,build,dev` read falls back to `normal,build`.
/// Why:
///     Removing the fallback edge set would make the unfiltered manifest read return nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const packages = collectUnfilteredTreePackagesWithRunner(commandTarget(), fallbackRunner);
/// expect(packages![0].name).toBe('fx-pm');
/// ```
#[test]
fn the_unfiltered_tree_falls_back_to_normal_build_edges() {
    // `target` names the called crate used by the runner.
    let target = command_target();
    // `packages` are the packages returned through the fallback edge set.
    let packages: Vec<TreePackage> =
        collect_unfiltered_tree_packages_with_runner(&target, fallback_runner)
            .expect("the normal,build fallback returns packages");
    assert_eq!(packages[0].name, "fx-pm");
}

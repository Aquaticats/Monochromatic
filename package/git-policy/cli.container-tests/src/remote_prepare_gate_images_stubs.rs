//! What:
//!  Write the Cargo dependency stand-in tree of one image build stage.
//! Why:
//!  Cargo resolves and compiles dependencies from copied manifests and locks plus
//!  empty target files while real sources are still absent.
//!  Captured from `package/git-policy/cli/bin/native-layered-build.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // writeDependencyStubs({ treeRoot, crates })
//! ```

/// What:
/// imports crate::container_image_containerfile::IMAGE_ROOT_DIRECTORY.
/// Why:
/// the module keeps each helper it reads named at its boundary.
use crate::container_image_containerfile::IMAGE_ROOT_DIRECTORY;
/// What:
/// imports crate::fuzz_options_paths::path_text.
/// Why:
/// the module keeps each helper it reads named at its boundary.
use crate::fuzz_options_paths::path_text;
/// What:
/// imports crate::release_smoke_paths::resolve_path.
/// Why:
/// the module keeps each helper it reads named at its boundary.
use crate::release_smoke_paths::resolve_path;
/// What:
/// imports GateCommandRequest,
/// GateCommandRunner.
/// Why:
/// the module keeps each helper it reads named at its boundary.
use crate::remote_prepare_gate_command::{
    GateCommandRequest,
    GateCommandRunner,
};
/// What:
/// imports crate::remote_prepare_gate_step::RENTED_GATE_STEP_DEADLINE_MILLISECONDS.
/// Why:
/// the module keeps each helper it reads named at its boundary.
use crate::remote_prepare_gate_step::RENTED_GATE_STEP_DEADLINE_MILLISECONDS;
/// What:
/// imports crate::remote_prepare_snapshot_entries::relative_path_components.
/// Why:
/// the module keeps each helper it reads named at its boundary.
use crate::remote_prepare_snapshot_entries::relative_path_components;
/// What:
/// imports crate::remote_prepare_verification_command::run_verification_command_or_throw.
/// Why:
/// the module keeps each helper it reads named at its boundary.
use crate::remote_prepare_verification_command::run_verification_command_or_throw;
/// What:
/// imports crate::remote_prepare_verification_error::NativeVerificationError.
/// Why:
/// the module keeps each helper it reads named at its boundary.
use crate::remote_prepare_verification_error::NativeVerificationError;
/// What:
/// imports serde_json::Value.
/// Why:
/// the module keeps each helper it reads named at its boundary.
use serde_json::Value;
/// What:
/// imports std::path::Path.
/// Why:
/// the module keeps each helper it reads named at its boundary.
use std::path::Path;
/// What:
/// imports std::path::PathBuf.
/// Why:
/// the module keeps each helper it reads named at its boundary.
use std::path::PathBuf;

/// What:
///  `STAND_IN_BY_KIND` lists the target kinds with stand-ins and their file text.
/// Why:
///  Library and test targets are empty files;
///  binary,
///  example and build targets need an entry point.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const standInByKind = new Map([['lib', ''], ['rlib', ''], ['test', ''], ['bin', 'fn main() {}\n'], ['example', 'fn main() {}\n'], ['custom-build', 'fn main() {}\n']]);
/// ```
const STAND_IN_BY_KIND: [(&str, &str); 6] = [
    ("lib", ""),
    ("rlib", ""),
    ("test", ""),
    ("bin", "fn main() {}\n"),
    ("example", "fn main() {}\n"),
    ("custom-build", "fn main() {}\n"),
];

/// What:
///  `StandIn` is one target source file to create in the stand-in tree.
/// Why:
///  Collecting targets before writing keeps malformed metadata from writing half a tree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type StandIn = { readonly file: string; readonly contents: string };
/// ```
struct StandIn {
    /// Destination source file path.
    file: PathBuf,
    /// Contents of that file.
    contents: &'static str,
}

/// What:
///  `is_string_list` checks that a JSON value is an array of strings.
/// Why:
///  Cargo target kinds must be a string list before a stand-in is chosen.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isStringList(value): value is string[] { return Array.isArray(value) && value.every((item) => typeof item === 'string'); }
/// ```
fn is_string_list(value: &Value) -> bool {
    let Some(items) = value.as_array() else {
        return false;
    };
    for item in items {
        if !item.is_string() {
            return false;
        }
    }
    return true;
}

/// What:
///  `metadata_targets` validates cargo metadata and flattens every package's targets.
/// Why:
///  A malformed metadata document is refused with the exact TypeScript sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function metadataTargets(value): readonly MetadataTarget[]
/// ```
fn metadata_targets(value: &Value) -> Result<Vec<(Vec<String>, String)>, NativeVerificationError> {
    let Some(root) = value.as_object() else {
        return Err(NativeVerificationError::new(
            "Cargo metadata did not return an object.",
        ));
    };
    let Some(packages) = root.get("packages") else {
        return Err(NativeVerificationError::new(
            "Cargo metadata did not return a package list.",
        ));
    };
    let Some(package_list) = packages.as_array() else {
        return Err(NativeVerificationError::new(
            "Cargo metadata did not return a package list.",
        ));
    };
    let mut targets: Vec<(Vec<String>, String)> = Vec::new();
    for package in package_list {
        let Some(package_object) = package.as_object() else {
            return Err(NativeVerificationError::new(
                "Cargo metadata returned a package that is not an object.",
            ));
        };
        let Some(target_list) = package_object.get("targets") else {
            return Err(NativeVerificationError::new(
                "Cargo metadata returned a package without targets.",
            ));
        };
        let Some(target_array) = target_list.as_array() else {
            return Err(NativeVerificationError::new(
                "Cargo metadata returned a package without targets.",
            ));
        };
        for target in target_array {
            let Some(target_object) = target.as_object() else {
                return Err(NativeVerificationError::new(
                    "Cargo metadata returned a target without kind and source path.",
                ));
            };
            let Some(kinds_value) = target_object.get("kind") else {
                return Err(NativeVerificationError::new(
                    "Cargo metadata returned a target without kind and source path.",
                ));
            };
            let Some(source_path) = target_object.get("src_path").and_then(Value::as_str)
            else {
                return Err(NativeVerificationError::new(
                    "Cargo metadata returned a target without kind and source path.",
                ));
            };
            if !is_string_list(kinds_value) {
                return Err(NativeVerificationError::new(
                    "Cargo metadata returned a target without kind and source path.",
                ));
            }
            let mut kinds: Vec<String> = Vec::new();
            for kind in kinds_value.as_array().unwrap_or(&Vec::new()) {
                if let Some(text) = kind.as_str() {
                    kinds.push(text.to_owned());
                }
            }
            targets.push((kinds, source_path.to_owned()));
        }
    }
    return Ok(targets);
}

/// What:
///  `stand_in_contents_of` returns the content for the first kind with a stand-in.
/// Why:
///  Cargo's reported kind decides whether a target needs an entry point.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const kind = target.kind.find((candidate) => standInByKind.has(candidate)); const contents = kind === undefined ? undefined : standInByKind.get(kind);
/// ```
fn stand_in_contents_of(kinds: &[String]) -> Option<&'static str> {
    for kind in kinds {
        for (known, contents) in STAND_IN_BY_KIND {
            if kind == known {
                return Some(contents);
            }
        }
    }
    return None;
}

/// What:
///  `write_crate_stand_ins` writes one crate's stand-in tree and copies its manifest and lock.
/// Why:
///  The stand-in tree mirrors the real package layout below `image-root/package`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function writeCrateStandIns({ treeRoot, crate }): Promise<void>
/// ```
fn write_crate_stand_ins(
    runner: &mut dyn GateCommandRunner,
    tree_root: &Path,
    crate_name: &str,
) -> Result<(), NativeVerificationError> {
    let real_dir: PathBuf = tree_root.join("package").join(crate_name);
    let stub_dir: PathBuf = tree_root
        .join(IMAGE_ROOT_DIRECTORY)
        .join("package")
        .join(crate_name);
    if let Err(error) = std::fs::create_dir_all(stub_dir.as_path()) {
        return Err(NativeVerificationError::new(error.to_string()));
    }
    let manifest_path: PathBuf = real_dir.join("Cargo.toml");
    let args: Vec<String> = vec![
        String::from("metadata"),
        String::from("--no-deps"),
        String::from("--format-version"),
        String::from("1"),
        String::from("--offline"),
        String::from("--locked"),
        String::from("--manifest-path"),
        path_text(manifest_path.as_path()),
    ];
    let request: GateCommandRequest<'_> = GateCommandRequest {
        program: "cargo",
        args: args.as_slice(),
        deadline_milliseconds: RENTED_GATE_STEP_DEADLINE_MILLISECONDS,
        working_directory: None,
        environment_additions: &[],
        environment_removals: &[],
    };
    let described = run_verification_command_or_throw(runner, &request)?;
    let parsed: Value = match serde_json::from_str(described.stdout.as_str()) {
        Ok(value) => value,
        Err(error) => return Err(NativeVerificationError::new(error.to_string())),
    };
    let targets = metadata_targets(&parsed)?;
    let real_absolute: PathBuf = match resolve_path(real_dir.as_path()) {
        Ok(path) => path,
        Err(error) => return Err(NativeVerificationError::new(error.to_string())),
    };
    let mut stand_ins: Vec<StandIn> = Vec::new();
    for (kinds, source_path) in targets {
        let source_absolute: PathBuf = match resolve_path(Path::new(source_path.as_str())) {
            Ok(path) => path,
            Err(error) => return Err(NativeVerificationError::new(error.to_string())),
        };
        let inside: String = relative_path_components(
            real_absolute.as_path(),
            source_absolute.as_path(),
        );
        if inside.starts_with("..") {
            return Err(NativeVerificationError::new(format!(
                "Target {source_path} of {crate_name} lies outside the crate."
            )));
        }
        let contents: &'static str = match stand_in_contents_of(kinds.as_slice()) {
            Some(value) => value,
            None => {
                return Err(NativeVerificationError::new(format!(
                    "Target {inside} of {crate_name} has kinds {}, none with a stand-in.",
                    kinds.join(", ")
                )));
            }
        };
        stand_ins.push(StandIn {
            file: stub_dir.join(inside.as_str()),
            contents,
        });
    }
    for name in ["Cargo.toml", "Cargo.lock"] {
        let source: PathBuf = real_dir.join(name);
        let destination: PathBuf = stub_dir.join(name);
        if let Err(error) = std::fs::copy(source.as_path(), destination.as_path()) {
            return Err(NativeVerificationError::new(error.to_string()));
        }
    }
    for stand_in in stand_ins {
        if let Some(parent) = stand_in.file.parent()
            && let Err(error) = std::fs::create_dir_all(parent)
        {
            return Err(NativeVerificationError::new(error.to_string()));
        }
        if let Err(error) = std::fs::write(stand_in.file.as_path(), stand_in.contents) {
            return Err(NativeVerificationError::new(error.to_string()));
        }
    }
    return Ok(());
}

/// What:
///  `write_dependency_stubs_with` writes the stand-in tree for every crate.
/// Why:
///  The image's dependency layer copies this tree instead of the real sources.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function writeDependencyStubs({ treeRoot, crates }): Promise<void>
/// ```
pub fn write_dependency_stubs_with(
    runner: &mut dyn GateCommandRunner,
    tree_root: &Path,
    crates: &[String],
) -> Result<(), NativeVerificationError> {
    for crate_name in crates {
        write_crate_stand_ins(runner, tree_root, crate_name.as_str())?;
    }
    return Ok(());
}

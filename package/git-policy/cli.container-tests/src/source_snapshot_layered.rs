//! What:
//!  Dependency stand-ins and the shared layered build lines of the gate image.
//! Why:
//!  The dependency layer compiles registry crates from manifests and empty stand-in targets,
//!  then the source layer copies the real sources over them,
//!  so a source edit rebuilds only the crates it belongs to.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { imageRootDirectory, imagePackageRoot, touchedCargoRun, builderPreludeLines, writeDependencyStubs } from './native-layered-build.ts';
//! ```

/// What:
///  `SourceSnapshotError` carries the metadata shape and path safety refusals.
/// Why:
///  The fixture compares the captured error name and sentence for every rejected input.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { NativeVerificationError } from './native-verification-process.ts';
/// ```
use crate::source_snapshot_error::SourceSnapshotError;
/// What:
///  `run_command` runs Cargo metadata without a shell through the shared supervisor.
/// Why:
///  The invocation records the complete argument array and working directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { runCommand } from './native-verification-process.ts';
/// ```
use crate::source_snapshot_command::run_command_in_environment;
/// Import ordered maps for an explicit child environment.
use std::collections::BTreeMap;
/// What:
///  `path_text` and `resolve_lexically` spell and normalize paths as Node does.
/// Why:
///  The target containment check compares normalized absolute paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { relative, resolve } from 'node:path';
/// ```
use crate::fuzz_options_paths::{
    path_text,
    resolve_lexically,
};
/// What:
///  `Value` is the parsed Cargo metadata document.
/// Why:
///  Metadata fields are validated at run time before any stand-in is written.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Metadata = unknown;
/// ```
use serde_json::Value;
/// What:
///  `Path` and `PathBuf` are borrowed and owned filesystem paths.
/// Why:
///  Paths are joined and compared without taking ownership of caller inputs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Path = string;
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  The existing ported image root constants and instruction line helpers.
/// Why:
///  Reusing the single ported implementations avoids duplicating the layered build text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { imageRootDirectory, imagePackageRoot, touchedCargoRun, builderPreludeLines };
/// ```
pub use crate::container_image_containerfile::{
    IMAGE_PACKAGE_ROOT,
    IMAGE_ROOT_DIRECTORY,
    builder_prelude_lines,
    touched_cargo_run,
};

/// What:
///  `MetadataTarget` is one target entry reduced to its kinds and source path.
/// Why:
///  Stand-in creation needs only those two fields Cargo reports.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type MetadataTarget = { readonly kind: readonly string[]; readonly src_path: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
struct MetadataTarget {
    /// Target kinds Cargo reported.
    kind: Vec<String>,
    /// Source path Cargo reported.
    src_path: String,
}

/// What:
///  Whether a JSON value can be read by property name,
///  which in JavaScript includes arrays.
/// Why:
///  The captured array metadata document reports a missing package list,
///  not a non-object refusal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isRecord(value: unknown): value is Record<string, unknown> {
///   return typeof value === 'object' && value !== null;
/// }
/// ```
fn is_record(value: &Value) -> bool {
    // JavaScript arrays are objects for property access.
    match value {
        Value::Object(_) | Value::Array(_) => return true,
        _ => return false,
    }
}

/// What:
///  Read a JSON array whose every entry is a string.
/// Why:
///  Cargo target kinds must be a string list before a stand-in kind is chosen.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isStringList(value: unknown): value is string[] {
///   return Array.isArray(value) && value.every(item => typeof item === 'string');
/// }
/// ```
fn is_string_list(value: &Value) -> Option<Vec<String>> {
    // Only a JSON array of strings passes the guard.
    let items: &Vec<Value> = match value {
        Value::Array(items) => items,
        _ => return None,
    };
    let mut words: Vec<String> = Vec::new();
    for item in items {
        let word: &str = match item {
            Value::String(word) => word.as_str(),
            _ => return None,
        };
        words.push(word.to_string());
    }
    return Some(words);
}

/// What:
///  Validate a parsed Cargo metadata document and return every target of every package.
/// Why:
///  The target list drives which stand-in files are written,
///  and each malformed shape has its own captured sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function metadataTargets(value: unknown): readonly MetadataTarget[] { ... }
/// ```
fn metadata_targets(value: &Value) -> Result<Vec<MetadataTarget>, SourceSnapshotError> {
    // Check the document itself first.
    if !is_record(value) {
        return Err(SourceSnapshotError::CargoMetadataInvalidObject);
    }
    // Read the packages array from an object document.
    let packages: &Vec<Value> = match value {
        Value::Object(members) => match members.get("packages") {
            Some(Value::Array(packages)) => packages,
            _ => return Err(SourceSnapshotError::CargoMetadataMissingPackages),
        },
        _ => return Err(SourceSnapshotError::CargoMetadataMissingPackages),
    };
    let mut targets: Vec<MetadataTarget> = Vec::new();
    for package in packages {
        // Each package must be an object with a targets array.
        if !is_record(package) {
            return Err(SourceSnapshotError::CargoMetadataPackageNotObject);
        }
        let package_targets: &Vec<Value> = match package {
            Value::Object(members) => match members.get("targets") {
                Some(Value::Array(items)) => items,
                _ => return Err(SourceSnapshotError::CargoMetadataPackageWithoutTargets),
            },
            _ => return Err(SourceSnapshotError::CargoMetadataPackageWithoutTargets),
        };
        for target in package_targets {
            // Each target must be an object with a string kind list and source path.
            let members = match target {
                Value::Object(members) => members,
                _ => return Err(SourceSnapshotError::CargoMetadataTargetInvalid),
            };
            let kind: Vec<String> = match members.get("kind").and_then(is_string_list) {
                Some(kind) => kind,
                None => return Err(SourceSnapshotError::CargoMetadataTargetInvalid),
            };
            let src_path: String = match members.get("src_path") {
                Some(Value::String(text)) => text.clone(),
                _ => return Err(SourceSnapshotError::CargoMetadataTargetInvalid),
            };
            targets.push(MetadataTarget {
                kind,
                src_path,
            });
        }
    }
    return Ok(targets);
}

/// What:
///  The stand-in contents for one Cargo target kind,
///  when one exists.
/// Why:
///  Libraries and tests need an empty crate root while entry points need a main function.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const standInByKind = new Map([
///   ['lib', ''], ['rlib', ''], ['test', ''],
///   ['bin', 'fn main() {}\n'], ['example', 'fn main() {}\n'], ['custom-build', 'fn main() {}\n'],
/// ]);
/// ```
fn stand_in_contents(kind: &str) -> Option<&'static str> {
    // Match the supported target kinds to their stand-in text.
    match kind {
        "lib" | "rlib" | "test" => return Some(""),
        "bin" | "example" | "custom-build" => return Some("fn main() {}\n"),
        _ => return None,
    }
}

/// What:
///  Copy one file byte for byte and keep its permission bits.
/// Why:
///  The stand-in tree must hold the same manifests and modes as the real tree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await copyFile(source, destination);
/// ```
fn copy_file_keeping_mode(
    source: &Path,
    destination: &Path,
) -> Result<(), SourceSnapshotError> {
    // Read the source mode before copying and apply it to the destination.
    let metadata = match std::fs::metadata(source) {
        Ok(metadata) => metadata,
        Err(error) => {
            return Err(SourceSnapshotError::Io {
                message: error.to_string(),
            });
        }
    };
    if let Err(error) = std::fs::copy(source, destination) {
        return Err(SourceSnapshotError::Io {
            message: error.to_string(),
        });
    }
    if let Err(error) = std::fs::set_permissions(destination, metadata.permissions()) {
        return Err(SourceSnapshotError::Io {
            message: error.to_string(),
        });
    }
    return Ok(());
}

/// What:
///  Write one crate's stand-in tree from its manifest and its recorded metadata.
/// Why:
///  Cargo can resolve and compile the dependency graph before any real source exists.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function writeCrateStandIns({ treeRoot, crate }): Promise<void> { ... }
/// ```
fn write_crate_stand_ins(
    tree_root: &Path,
    crate_folder: &str,
    working_directory: &Path,
    cargo_program: &Path,
    environment: Option<&BTreeMap<String, String>>,
) -> Result<(), SourceSnapshotError> {
    // Build the real and stand-in crate directories.
    let real_directory: PathBuf = tree_root.join("package").join(crate_folder);
    let stub_directory: PathBuf = tree_root
        .join(IMAGE_ROOT_DIRECTORY)
        .join("package")
        .join(crate_folder);
    if let Err(error) = std::fs::create_dir_all(&stub_directory) {
        return Err(SourceSnapshotError::Io {
            message: error.to_string(),
        });
    }
    // Ask Cargo for the crate's targets through the manifest.
    let manifest: PathBuf = real_directory.join("Cargo.toml");
    let arguments: Vec<String> = vec![
        String::from("metadata"),
        String::from("--no-deps"),
        String::from("--format-version"),
        String::from("1"),
        String::from("--offline"),
        String::from("--locked"),
        String::from("--manifest-path"),
        path_text(&manifest),
    ];
    let described = run_command_in_environment(
        cargo_program,
        "cargo",
        arguments.as_slice(),
        working_directory,
        environment,
    )?;
    // Parse and validate the metadata document.
    let document: Value = match serde_json::from_str(described.stdout.as_str()) {
        Ok(value) => value,
        Err(error) => {
            return Err(SourceSnapshotError::InvalidMetadataJson {
                message: error.to_string(),
            });
        }
    };
    let targets: Vec<MetadataTarget> = metadata_targets(&document)?;
    // Normalize the crate directory once for the containment check.
    let absolute_real: PathBuf = resolve_lexically(working_directory, &real_directory);
    let mut stand_ins: Vec<(PathBuf, &'static str)> = Vec::new();
    for target in targets {
        // Resolve the target source path against the working directory.
        let absolute_source: PathBuf =
            resolve_lexically(working_directory, Path::new(&target.src_path));
        let inside: &Path = match absolute_source.strip_prefix(&absolute_real) {
            Ok(inside) => inside,
            Err(_) => {
                return Err(SourceSnapshotError::TargetOutsideCrate {
                    source_path: PathBuf::from(&target.src_path),
                    crate_folder: crate_folder.to_string(),
                });
            }
        };
        // Find the first target kind that has a stand-in.
        let mut contents: Option<&'static str> = None;
        for kind in &target.kind {
            if let Some(text) = stand_in_contents(kind.as_str()) {
                contents = Some(text);
                break;
            }
        }
        let text: &'static str = match contents {
            Some(text) => text,
            None => {
                return Err(SourceSnapshotError::TargetKindWithoutStandIn {
                    inside: path_text(inside),
                    crate_folder: crate_folder.to_string(),
                    kinds: target.kind.join(", "),
                });
            }
        };
        stand_ins.push((stub_directory.join(inside), text));
    }
    // Copy the manifest and lock file before writing the target stand-ins.
    for name in ["Cargo.toml", "Cargo.lock"] {
        copy_file_keeping_mode(
            &real_directory.join(name),
            &stub_directory.join(name),
        )?;
    }
    for (file, text) in stand_ins {
        // Create the target's parent folder and write its stand-in bytes.
        if let Some(parent) = file.parent()
            && let Err(error) = std::fs::create_dir_all(parent)
        {
            return Err(SourceSnapshotError::Io {
                message: error.to_string(),
            });
        }
        if let Err(error) = std::fs::write(&file, text) {
            return Err(SourceSnapshotError::Io {
                message: error.to_string(),
            });
        }
    }
    return Ok(());
}

/// What:
///  Write the stand-in tree of one build stage through the given Cargo program.
/// Why:
///  Tests use a disposable Cargo stand-in without changing the process environment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function writeDependencyStubs({ treeRoot, crates }): Promise<void> {
///   await Promise.all(crates.map(crate => writeCrateStandIns({ treeRoot, crate })));
/// }
/// ```
pub fn write_dependency_stubs_with_program(
    tree_root: &Path,
    crates: &[String],
    working_directory: &Path,
    cargo_program: &Path,
) -> Result<(), SourceSnapshotError> {
    return write_dependency_stubs_with_program_and_environment(
        tree_root,
        crates,
        working_directory,
        cargo_program,
        None,
    );
}

/// Write the stand-in tree of one build stage in an explicit child environment.
///
/// What:
///  passes the environment to every Cargo metadata query,
///  and otherwise writes each crate's stand-ins in the requested order.
/// Why:
///  the workflow's Cargo metadata queries resolve through its local closed PATH.
///
pub fn write_dependency_stubs_with_program_and_environment(
    tree_root: &Path,
    crates: &[String],
    working_directory: &Path,
    cargo_program: &Path,
    environment: Option<&BTreeMap<String, String>>,
) -> Result<(), SourceSnapshotError> {
    // Write each crate's stand-ins in the requested order.
    for crate_folder in crates {
        write_crate_stand_ins(
            tree_root,
            crate_folder.as_str(),
            working_directory,
            cargo_program,
            environment,
        )?;
    }
    return Ok(());
}

/// What:
///  Write the stand-in tree with the inherited Cargo program and working directory.
/// Why:
///  This is the default face of the ported TypeScript function.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await writeDependencyStubs({ treeRoot, crates });
/// ```
pub fn write_dependency_stubs(
    tree_root: &Path,
    crates: &[String],
) -> Result<(), SourceSnapshotError> {
    // Use the current directory only for this call.
    let working_directory: PathBuf = match std::env::current_dir() {
        Ok(directory) => directory,
        Err(error) => {
            return Err(SourceSnapshotError::Io {
                message: error.to_string(),
            });
        }
    };
    return write_dependency_stubs_with_program(
        tree_root,
        crates,
        &working_directory,
        Path::new("cargo"),
    );
}

//! What:
//!  Disposable project trees and exact tree manifests for the snapshot replays.
//! Why:
//!  Captured trees compare file bytes,
//!  permission bits and link targets byte for byte.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { lstat, readdir, readlink } from 'node:fs/promises';
//! ```

/// What:
///  `CRATE_ENTRIES` is the wrapper crate entry table materialized into fixture trees.
/// Why:
///  The disposable project has exactly the paths the snapshot table names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { crateEntryNames } from './native-wrapper-snapshot.ts';
/// ```
use git_policy_cli_container_tests::fuzz_options_snapshot::CRATE_ENTRIES;
/// What:
///  `SourceSnapshotError` is the typed refusal compared with the captured error.
/// Why:
///  The replays check both its `name` and exact sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // throw new NativeVerificationError(message);
/// ```
use git_policy_cli_container_tests::source_snapshot_error::SourceSnapshotError;
/// What:
///  `Value` builds the tree manifest JSON.
/// Why:
///  Manifest rows are compared as JSON values with the fixtures.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // JSON.stringify(rows)
/// ```
use serde_json::Value;
/// What:
///  `PermissionsExt` sets and reads Unix permission bits.
/// Why:
///  The fixtures record three-digit octal modes and compare them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // (stat.mode & 0o777).toString(8)
/// ```
use std::os::unix::fs::PermissionsExt;
/// What:
///  `Path` and `PathBuf` are borrowed and owned filesystem paths.
/// Why:
///  Tree helpers accept borrowed roots and join owned child paths.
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
///  `TempDir` owns one disposable fixture folder.
/// Why:
///  Tests create their trees under the package target folder and clean them up.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // await mkdtemp(join(scratchRoot(), prefix))
/// ```
use tempfile::TempDir;

use super::source_snapshot_fixture_json::{
    boolean,
    field,
    normalize_root,
    object,
    string,
    string_array,
};

/// Make one disposable folder under the package target directory.
pub fn scratch_dir(prefix: &str) -> TempDir {
    let base: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("target")
        .join("source-snapshot-fixture-tests");
    std::fs::create_dir_all(&base).expect("fixture scratch base exists");
    return tempfile::Builder::new()
        .prefix(prefix)
        .tempdir_in(&base)
        .expect("fixture scratch directory is made");
}

/// Create a directory with an explicit mode.
pub fn mkdir_mode(
    path: &Path,
    mode: u32,
) {
    std::fs::create_dir_all(path).expect("fixture directory is made");
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(mode))
        .expect("fixture directory mode is set");
}

/// Write a file and set an explicit mode.
pub fn write_mode(
    path: &Path,
    text: &str,
    mode: u32,
) {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).expect("fixture file parent exists");
    }
    std::fs::write(path, text).expect("fixture file is written");
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(mode))
        .expect("fixture file mode is set");
}

/// Record the tree below one folder,
/// or JSON null when the folder is absent.
pub fn tree_manifest(dir: &Path) -> Value {
    // An absent root is recorded as null.
    let metadata = match std::fs::symlink_metadata(dir) {
        Ok(metadata) => metadata,
        Err(error) => {
            if error.kind() == std::io::ErrorKind::NotFound {
                return Value::Null;
            }
            panic!("fixture tree root is readable: {error}");
        }
    };
    if !metadata.is_dir() {
        panic!("fixture tree root is a directory");
    }
    let mut rows: Vec<(String, Value)> = Vec::new();
    walk_tree(dir, String::new(), &mut rows);
    rows.sort_by(|left, right| return left.0.cmp(&right.0));
    let mut values: Vec<Value> = Vec::new();
    for (_, value) in rows {
        values.push(value);
    }
    return Value::Array(values);
}

/// Collect one directory's children in capture shape.
fn walk_tree(
    root: &Path,
    relative: String,
    rows: &mut Vec<(String, Value)>,
) {
    let full: PathBuf = if relative.is_empty() {
        root.to_path_buf()
    } else {
        root.join(&relative)
    };
    let mut names: Vec<String> = Vec::new();
    for listed in std::fs::read_dir(&full).expect("fixture directory is listed") {
        let entry = listed.expect("fixture directory entry is readable");
        names.push(entry.file_name().to_string_lossy().into_owned());
    }
    names.sort();
    for name in names {
        // Join the child's relative and full path.
        let child_relative: String = if relative.is_empty() {
            name
        } else {
            format!("{relative}/{name}")
        };
        let child_full: PathBuf = root.join(&child_relative);
        let metadata = std::fs::symlink_metadata(&child_full).expect("fixture child is statable");
        let row: Value = if metadata.file_type().is_symlink() {
            // Record the stored link target text.
            let target: String = std::fs::read_link(&child_full)
                .expect("fixture symlink is readable")
                .to_string_lossy()
                .into_owned();
            object(vec![
                ("kind", Value::String(String::from("symlink"))),
                ("path", Value::String(child_relative.clone())),
                ("target", Value::String(target)),
            ])
        } else if metadata.is_dir() {
            // Record the directory mode and recurse into it.
            let mode: String = format!("{:03o}", metadata.permissions().mode() & 0o777);
            walk_tree(root, child_relative.clone(), rows);
            object(vec![
                ("kind", Value::String(String::from("dir"))),
                ("mode", Value::String(mode)),
                ("path", Value::String(child_relative.clone())),
            ])
        } else {
            // Record the file mode and exact UTF-8 text.
            let mode: String = format!("{:03o}", metadata.permissions().mode() & 0o777);
            let text: String =
                std::fs::read_to_string(&child_full).expect("fixture file is UTF-8 text");
            object(vec![
                ("kind", Value::String(String::from("file"))),
                ("mode", Value::String(mode)),
                ("path", Value::String(child_relative.clone())),
                ("text", Value::String(without_recorded_crates(&text))),
            ])
        };
        rows.push((child_relative, row));
    }
}

/// What a manifest's text was before the recorded crates were declared in it,
/// which is what the record holds.
fn without_recorded_crates(text: &str) -> String {
    return match text.find(crate::recorded_wrapper_crates::FIRST_ADDED_LINE) {
        Some(start) => text[..start].replace(crate::recorded_wrapper_crates::HIDDEN_LINE, ""),
        None => text.to_owned(),
    };
}

/// Record the sorted paths below one folder,
/// or JSON null when it is absent.
pub fn copied_paths(dir: &Path) -> Value {
    // Read the full manifest and return its path strings in order.
    match tree_manifest(dir) {
        Value::Null => return Value::Null,
        Value::Array(rows) => {
            let mut paths: Vec<String> = Vec::new();
            for row in rows {
                paths.push(string(field(&row, "path")));
            }
            return string_array(paths.as_slice());
        }
        _ => panic!("tree manifest is an array or null"),
    }
}

/// Materialize the minimal package tree the captured wrapper snapshot entries name.
pub fn materialize_package_tree(root: &Path) {
    // Write every entry of the wrapper crate table at its captured path.
    for crate_entries in CRATE_ENTRIES {
        for name in crate_entries.names {
            let crate_folder: &str = crate_entries.crate_folder;
            if matches!(
                *name,
                ".config"
                    | "e2e"
                    | "layout-allow-list"
                    | "layout-placement"
                    | "src"
                    | "fixtures"
                    | "data"
            ) {
                // Directory entries hold one sample file.
                let directory: PathBuf = root.join("package").join(crate_folder).join(name);
                mkdir_mode(&directory, 0o755);
                write_mode(
                    &directory.join("inside.txt"),
                    format!("inside {crate_folder}/{name}\n").as_str(),
                    0o644,
                );
            } else {
                // File entries hold stable fixture content; locks carry mode 600.
                let file: PathBuf = root.join("package").join(crate_folder).join(name);
                let text: String = match *name {
                    "Cargo.toml" => format!(
                        "[package]\nname = \"fixture-{}\"\n",
                        crate_folder.replace('/', "-")
                    ),
                    "Cargo.lock" => format!("# lock {crate_folder}\n"),
                    "build.rs" => String::from("fn main() {}\n"),
                    other => format!("fixture {crate_folder}/{other}\n"),
                };
                let mode: u32 = if *name == "Cargo.lock" { 0o600 } else { 0o644 };
                write_mode(&file, text.as_str(), mode);
            }
        }
    }
    crate::recorded_wrapper_crates::declare_recorded_crates(&root.join("package"));
}

/// Materialize the repository root files and package folder the gate snapshot copies.
pub fn materialize_source_root_files(
    root: &Path,
    settings: &str,
) {
    // Write root clippy configuration and placement planning data.
    write_mode(&root.join("clippy.toml"), "# root clippy\n", 0o644);
    write_mode(
        &root.join("doc/planning/cli-git-source-layout-groups.json"),
        "{ \"groups\": [] }\n",
        0o644,
    );
    // Write the sample exchange folder the wrapper's catalog-specifier tests read.
    let sample: PathBuf = root.join("package/chromapm/cli/tests/what_other_programs_read");
    mkdir_mode(sample.as_path(), 0o755);
    write_mode(&sample.join("case.txt"), "sample exchange\n", 0o644);
    // Write the requested settings file combination.
    match settings {
        "current" => {
            write_mode(
                &root.join("monochromatic-git-policy-cli.config.jsonc"),
                "{ \"settings\": \"current\" }\n",
                0o644,
            );
            write_mode(
                &root.join("cli-git.config.jsonc"),
                "{ \"settings\": \"earlier\" }\n",
                0o644,
            );
        }
        "earlier" => {
            write_mode(
                &root.join("cli-git.config.jsonc"),
                "{ \"settings\": \"earlier\" }\n",
                0o644,
            );
        }
        "missing" => {}
        other => panic!("unknown settings fixture {other}"),
    }
}

/// Assert one captured outcome against a Rust result.
pub fn assert_outcome(
    expected: &Value,
    actual: Result<(), SourceSnapshotError>,
    root: &Path,
) {
    // Successful outcomes have no value payload in these captures.
    if boolean(field(expected, "ok")) {
        assert!(actual.is_ok(), "expected success, got {actual:?}");
        return;
    }
    let error = actual.expect_err("expected the captured refusal");
    let expected_error: &Value = field(expected, "error");
    assert_eq!(error.name(), string(field(expected_error, "name")));
    assert_eq!(
        normalize_root(error.to_string().as_str(), root),
        string(field(expected_error, "message"))
    );
}

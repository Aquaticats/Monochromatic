//! What:
//!  Fixture readers and disposable-tree helpers for the planted reports command tests.
//! Why:
//!  Operation and binary checks materialize the same case inputs,
//!  permissions and unit-state maps from the committed corpus.

/// Import the shared unit state record the inspector returns.
use git_policy_cli_container_tests::gate_verdict_unit_running::UnitState;
/// Import parsed JSON values and objects.
use serde_json::{
    Map,
    Value,
};
/// Import the sorted map keyed by unit name.
use std::collections::BTreeMap;
/// Import the file and directory operations that materialize case inputs.
use std::fs;
/// Import the permission bit setter used for unreadable evidence roots.
use std::os::unix::fs::PermissionsExt;
/// Import the borrowed and owned path types.
use std::path::{
    Path,
    PathBuf,
};
/// Import the disposable directory builder under the package build folder.
use tempfile::TempDir;

/// Load the committed reconcile fixture corpus.
///
/// What:
///  Parses `fixtures/planted-reports-command/reconcile.json` from the package source tree.
/// Why:
///  The captured TypeScript behavior is the durable oracle for the Rust port.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.parse(readFileSync(`${fixtureDir}/reconcile.json`, 'utf8'))
/// ```
pub fn fixture() -> Value {
    let text: &str = include_str!("../../fixtures/planted-reports-command/reconcile.json");
    return serde_json::from_str(text).expect("the reconcile fixture is JSON");
}

/// Borrow the fixture's cases array.
///
/// What:
///  Returns the ordered cases list and panics only when the fixture shape is wrong.
/// Why:
///  Every replay test walks the same ordered list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// fixture.cases;
/// ```
pub fn cases(fixture: &Value) -> &Vec<Value> {
    return fixture["cases"]
        .as_array()
        .expect("the reconcile fixture holds a cases array");
}

/// Read one required text field from a fixture object.
///
/// What:
///  Returns an owned copy of the string or panics naming the field.
/// Why:
///  Fixture inputs and expectations are JSON text values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// value[key] as string;
/// ```
pub fn text(
    value: &Value,
    key: &str,
) -> String {
    return value[key]
        .as_str()
        .unwrap_or_else(|| panic!("field {key} is text"))
        .to_string();
}

/// Create one disposable root below the package target directory.
///
/// What:
///  Makes the shared scratch base and one unique directory inside it.
/// Why:
///  Tests never write under `/tmp` or the real verification tree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// mkdtemp(join(packageRoot, 'target/planted-reports-command-tests/reconcile-'));
/// ```
pub fn scratch(prefix: &str) -> TempDir {
    let base: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("target")
        .join("planted-reports-command-tests");
    fs::create_dir_all(base.as_path()).expect("fixture scratch base exists");
    let safe_prefix: String = prefix.replace('/', "-");
    return tempfile::Builder::new()
        .prefix(safe_prefix.as_str())
        .tempdir_in(base.as_path())
        .expect("fixture scratch directory is made under the package target");
}

/// Materialize one fixture input's directories and files under a root.
///
/// What:
///  Creates listed directories first and then writes every listed file's exact text.
/// Why:
///  Operation and binary runs read the same tree shape TypeScript saw during capture.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const dir of input.directories ?? []) await mkdir(join(root, dir), { recursive: true });
/// for (const [file, text] of Object.entries(input.files ?? {})) await writeFile(join(root, file), text);
/// ```
pub fn materialize(
    root: &Path,
    input: &Value,
) {
    if let Some(directories) = input["directories"].as_array() {
        for directory in directories.iter() {
            let relative: &str = directory.as_str().expect("input directory is text");
            fs::create_dir_all(root.join(relative)).expect("input directory is made");
        }
    }
    if let Some(files) = input["files"].as_object() {
        for (relative, text_value) in files.iter() {
            let file_text: &str = text_value.as_str().expect("input file text is text");
            let path: PathBuf = root.join(relative);
            if let Some(parent) = path.parent() {
                fs::create_dir_all(parent).expect("input file parent exists");
            }
            fs::write(path.as_path(), file_text).expect("input file is written");
        }
    }
}

/// Remove read and search permission from every listed unreadable directory.
///
/// What:
///  Sets mode `000` on each relative path and returns the touched paths.
/// Why:
///  The unreadable-root case must fail with `EACCES` for the unprivileged test account.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const dir of input.unreadable ?? []) await chmod(join(root, dir), 0o000);
/// ```
pub fn mark_unreadable(
    root: &Path,
    input: &Value,
) -> Vec<PathBuf> {
    let mut touched: Vec<PathBuf> = Vec::new();
    if let Some(entries) = input["unreadable"].as_array() {
        for entry in entries.iter() {
            let relative: &str = entry.as_str().expect("unreadable path is text");
            let path: PathBuf = root.join(relative);
            let mut permissions = fs::metadata(path.as_path())
                .expect("unreadable path metadata reads")
                .permissions();
            permissions.set_mode(0o000);
            fs::set_permissions(path.as_path(), permissions).expect("unreadable mode is set");
            touched.push(path);
        }
    }
    return touched;
}

/// Restore traversable permissions so the disposable tree can be removed.
///
/// What:
///  Sets mode `755` on every path returned by `mark_unreadable`.
/// Why:
///  TempDir cleanup cannot remove entries below a directory left mode `000`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const dir of touched) await chmod(dir, 0o755);
/// ```
pub fn restore_permissions(paths: &[PathBuf]) {
    for path in paths.iter() {
        let mut permissions = fs::metadata(path.as_path())
            .expect("touched path metadata reads")
            .permissions();
        permissions.set_mode(0o755);
        fs::set_permissions(path.as_path(), permissions).expect("touched mode is restored");
    }
}

/// Read the fixture's unit-state map keyed by unit name.
///
/// What:
///  Builds one `UnitState` per unit entry and leaves unknown units to the caller's empty fallback.
/// Why:
///  The validation callback receives only a unit name and looks up the captured answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// new Map(Object.entries(input.inspect ?? {}));
/// ```
pub fn inspect_states(input: &Value) -> BTreeMap<String, UnitState> {
    let mut states: BTreeMap<String, UnitState> = BTreeMap::new();
    if let Some(object) = input["inspect"].as_object() {
        for (unit, answer) in object.iter() {
            let state: String = match answer["state"].as_str() {
                Some(found) => found.to_string(),
                None => String::new(),
            };
            let invocation: String = match answer["invocation"].as_str() {
                Some(found) => found.to_string(),
                None => String::new(),
            };
            states.insert(
                unit.clone(),
                UnitState {
                    state,
                    invocation,
                },
            );
        }
    }
    return states;
}

/// Build one manifest text that defers the captured obligation for tests that write records late.
///
/// What:
///  Returns the manifest text from the fixture's first obligation-bearing case.
/// Why:
///  A late-record test reuses the corpus's exact obligation without duplicating its digest constants.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.stringify({ plantedControlsDeferred: obligation });
/// ```
pub fn first_obligation_manifest_text(fixture: &Value) -> String {
    for case in cases(fixture).iter() {
        let files: &Map<String, Value> = match case["input"]["files"].as_object() {
            Some(found) => found,
            None => continue,
        };
        for (relative, text_value) in files.iter() {
            if !relative.ends_with("/manifest.json") {
                continue;
            }
            let manifest_text: &str = text_value.as_str().expect("manifest file text is text");
            if manifest_text.contains("plantedControlsDeferred") {
                return manifest_text.to_string();
            }
        }
    }
    panic!("the fixture holds one obligation manifest");
}

/// Build one passing record text from the fixture for tests that publish a record late.
///
/// What:
///  Returns the text of the first `planted-controls-passed.json` case file that holds a passed record.
/// Why:
///  The late-record test must satisfy the same proof reader as the captured evidence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.stringify(plantedControlsPassedRecord(...));
/// ```
pub fn first_passing_record_text(fixture: &Value) -> String {
    for case in cases(fixture).iter() {
        let files: &Map<String, Value> = match case["input"]["files"].as_object() {
            Some(found) => found,
            None => continue,
        };
        for (relative, text_value) in files.iter() {
            if !relative.ends_with("/planted-controls-passed.json") {
                continue;
            }
            let record_text: &str = text_value.as_str().expect("record file text is text");
            if record_text.contains("\"plantedControls\":true") {
                return record_text.to_string();
            }
        }
    }
    panic!("the fixture holds one passing record");
}

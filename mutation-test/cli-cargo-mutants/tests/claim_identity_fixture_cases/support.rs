//! What:
//!  Fixture loading,
//!  disposable tree materialization and token expansion.
//! Why:
//!  Every replay test reads an ordinary fixture case from a disposable tree with controlled errors.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const { root, files } = prepareCase(testCase);
//! ```

/// Import the typed system failure.
use monochromatic_mutation_test_cli_cargo_mutants::claim_identity_errors::SystemError;
/// Import the reader trait and production reader.
use monochromatic_mutation_test_cli_cargo_mutants::claim_identity_proc_files::{
    ProcFiles,
    SYSTEM_PROC_FILES,
};
/// Import JSON values for fixture reading.
use serde_json::Value;
/// Import ordered error maps.
use std::collections::BTreeMap;
/// Import filesystem setup calls.
use std::fs;
/// Import Unix symlink creation.
use std::os::unix::fs::symlink;
/// Import path types.
use std::path::{
    Path,
    PathBuf,
};
/// Import the disposable directory holder and its builder.
use tempfile::{
    Builder,
    TempDir,
};

/// What:
///  A reader over a disposable fixture tree with controlled injected failures.
/// Why:
///  The TypeScript capture simulates failures on paths that hold no host state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const files = { readFile, readlink, readdir };
/// ```
pub struct FixtureProcFiles {
    /// Path text to injected failure.
    errors: BTreeMap<String, SystemError>,
}

/// What:
///  Reads text,
///  links and directory entries from the real filesystem unless the path is injected.
/// Why:
///  All replay cases point at disposable trees under one case root.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const files = { readFile, readlink, readdir };
/// ```
impl ProcFiles for FixtureProcFiles {
    /// Reads text or returns the injected failure.
    fn read_text(
        &self,
        path: &Path,
    ) -> Result<String, SystemError> {
        let key: String = path.to_string_lossy().into_owned();
        if let Some(failure) = self.errors.get(key.as_str()) {
            return Err(failure.clone());
        }
        return SYSTEM_PROC_FILES.read_text(path);
    }

    /// Reads a link or returns the injected failure.
    fn read_link(
        &self,
        path: &Path,
    ) -> Result<String, SystemError> {
        let key: String = path.to_string_lossy().into_owned();
        if let Some(failure) = self.errors.get(key.as_str()) {
            return Err(failure.clone());
        }
        return SYSTEM_PROC_FILES.read_link(path);
    }

    /// Lists a directory or returns the injected failure.
    fn read_dir(
        &self,
        path: &Path,
    ) -> Result<Vec<String>, SystemError> {
        let key: String = path.to_string_lossy().into_owned();
        if let Some(failure) = self.errors.get(key.as_str()) {
            return Err(failure.clone());
        }
        return SYSTEM_PROC_FILES.read_dir(path);
    }
}

/// What:
///  One materialized fixture case and its injected filesystem.
/// Why:
///  The temporary directory must outlive all reads of the case tree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const { root, files } = prepareCase(testCase);
/// ```
pub struct PreparedCase {
    /// Keeps the disposable root alive.
    _temp: TempDir,
    /// Root of the materialized tree.
    root: PathBuf,
    /// Fake system process root.
    system_proc: PathBuf,
    /// Fake system control group root.
    system_cgroup: PathBuf,
    /// Reader with injected failures.
    files: FixtureProcFiles,
}

/// What:
///  Construction and token expansion for one prepared fixture case.
/// Why:
///  Every replay module expands the same three tokens and materializes the same setup shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// case.root.join('system-proc');
/// ```
impl PreparedCase {
    /// What:
    ///  Creates the disposable root and materializes dirs,
    ///  symlinks,
    ///  files and errors.
    /// Why:
    ///  The setup shape is shared by every fixture file.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// materializeSetup(root, testCase.setup);
    /// ```
    pub fn new(test_case: &Value) -> Self {
        let base: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("target")
            .join("test-fixtures");
        fs::create_dir_all(base.as_path()).expect("fixture base directory");
        let temp: TempDir = Builder::new()
            .prefix("claim-identity-case-")
            .tempdir_in(base.as_path())
            .expect("disposable fixture directory");
        let root: PathBuf = temp.path().to_path_buf();
        let setup: &Value = test_case.get("setup").unwrap_or(&Value::Null);
        if let Some(dirs) = setup.get("dirs").and_then(Value::as_array) {
            for relative in dirs {
                let name: &str = relative.as_str().expect("dir is text");
                fs::create_dir_all(root.join(name)).expect("fixture dir");
            }
        }
        if let Some(symlinks) = setup.get("symlinks").and_then(Value::as_object) {
            for (relative, target_value) in symlinks {
                let target: &str = target_value.as_str().expect("symlink target is text");
                let path: PathBuf = root.join(relative);
                if let Some(parent) = path.parent() {
                    fs::create_dir_all(parent).expect("symlink parent");
                }
                symlink(target, path.as_path()).expect("fixture symlink");
            }
        }
        if let Some(files) = setup.get("files").and_then(Value::as_object) {
            for (relative, text_value) in files {
                let text: &str = text_value.as_str().expect("file content is text");
                let path: PathBuf = root.join(relative);
                if let Some(parent) = path.parent() {
                    fs::create_dir_all(parent).expect("file parent");
                }
                fs::write(path.as_path(), text.as_bytes()).expect("fixture file");
            }
        }
        let system_proc: PathBuf = root.join("system-proc");
        let system_cgroup: PathBuf = root.join("system-cgroup");
        let mut errors: BTreeMap<String, SystemError> = BTreeMap::<String, SystemError>::new();
        if let Some(entries) = setup.get("fsErrors").and_then(Value::as_object) {
            for (token_path, error_value) in entries {
                let expanded: String = expand_text_tokens(token_path, root.as_path());
                let code: String = error_value
                    .get("code")
                    .and_then(Value::as_str)
                    .unwrap_or_default()
                    .to_string();
                let message: String = error_value
                    .get("message")
                    .and_then(Value::as_str)
                    .expect("injected error message is text")
                    .to_string();
                errors.insert(expanded, SystemError::new(code, message));
            }
        }
        return Self {
            _temp: temp,
            root,
            system_proc,
            system_cgroup,
            files: FixtureProcFiles {
                errors,
            },
        };
    }

    /// Returns the disposable case root.
    pub fn root(&self) -> &Path {
        return self.root.as_path();
    }

    /// Returns the fake system process root.
    pub fn system_proc(&self) -> &Path {
        return self.system_proc.as_path();
    }

    /// Returns the fake system control group root as text.
    pub fn system_cgroup_text(&self) -> String {
        return self.system_cgroup.to_string_lossy().into_owned();
    }

    /// Returns the default boot id path under the fake system process root.
    pub fn boot_id_path(&self) -> PathBuf {
        return self
            .system_proc
            .join("sys")
            .join("kernel")
            .join("random")
            .join("boot_id");
    }

    /// Returns the reader with controlled failures.
    pub fn files(&self) -> &dyn ProcFiles {
        return &self.files;
    }
}

/// What:
///  Replaces fixture tokens with one case's disposable paths.
/// Why:
///  Inputs and expected values name fake roots through stable tokens.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// text.replaceAll('<root>', root);
/// ```
pub fn expand_text_tokens(
    text: &str,
    root: &Path,
) -> String {
    let root_text: String = root.to_string_lossy().into_owned();
    let proc_text: String = root.join("system-proc").to_string_lossy().into_owned();
    let cgroup_text: String = root.join("system-cgroup").to_string_lossy().into_owned();
    return text
        .replace("<root>", root_text.as_str())
        .replace("<system-proc-root>", proc_text.as_str())
        .replace("<cgroup-root>", cgroup_text.as_str());
}

/// What:
///  Replaces fixture tokens in every string of a JSON value.
/// Why:
///  Fixture inputs and expected objects are walked as one value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// walk(value, (text) => expandTextTokens(text, root));
/// ```
pub fn expand_value_tokens(
    value: &Value,
    root: &Path,
) -> Value {
    return match value {
        Value::String(text) => Value::String(expand_text_tokens(text.as_str(), root)),
        Value::Array(items) => Value::Array(
            items
                .iter()
                .map(|item| return expand_value_tokens(item, root))
                .collect(),
        ),
        Value::Object(entries) => {
            let mut result: serde_json::Map<String, Value> = serde_json::Map::new();
            for (key, item) in entries {
                result.insert(key.clone(), expand_value_tokens(item, root));
            }
            Value::Object(result)
        }
        _ => value.clone(),
    };
}

/// What:
///  Reads one committed fixture file by name.
/// Why:
///  Tests name the captured corpus rather than building expected values by hand.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.parse(await readFile(join(fixtureDir, name), 'utf8'));
/// ```
pub fn load_fixture(name: &str) -> Value {
    let fixture_dir: String = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/fixtures/mutation-process-identity"
    )
    .to_string();
    let path: PathBuf = Path::new(fixture_dir.as_str()).join(name);
    let text: String = fs::read_to_string(path.as_path()).expect("committed fixture is readable");
    return serde_json::from_str(text.as_str()).expect("committed fixture is valid JSON");
}

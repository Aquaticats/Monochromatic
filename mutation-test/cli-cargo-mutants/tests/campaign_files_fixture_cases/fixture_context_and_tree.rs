//! What:
//!  Fixture tokens,
//!  disposable setup materialization and filesystem state collection.
//! Why:
//!  Captured cases name this process and one disposable root by tokens,
//!  and every replay compares the complete files,
//!  directories,
//!  FIFOs and requested modes.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // const root = await mkdtempDisposable(...); materialize(setup); collect(root);
//! ```

/// Import the existing process identity reader and default paths.
use monochromatic_mutation_test_cli_cargo_mutants::claim_identity_process_identity::{
    DEFAULT_BOOT_ID_PATH,
    DEFAULT_PROC_ROOT,
    current_process_identity,
    read_boot_id,
};
/// Import serde JSON values for fixture setup and input expansion.
use serde_json::Value;
/// Import ordered maps for expected and observed file state.
use std::collections::BTreeMap;
/// Import filesystem calls and metadata permissions.
use std::fs;
use std::os::unix::fs::{
    FileTypeExt,
    PermissionsExt,
};
/// Import path types.
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  `CaseContext` holds one disposable root and this process's identity tokens.
/// Why:
///  Inputs expand to real paths and identity values,
///  and observed results normalize back to stable tokens.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const context = { root, selfPid, selfBirth, selfNamespace, unusedPid, bootId };
/// ```
pub struct CaseContext {
    /// Disposable case root.
    pub root: PathBuf,
    /// This process id.
    pub self_pid: u64,
    /// This process birth text.
    pub self_birth: String,
    /// This process PID namespace link text,
    /// empty when unknown.
    pub self_namespace: String,
    /// First process id the kernel never hands out.
    pub unused_pid: u64,
    /// Current boot id.
    pub boot_id: String,
}

/// What:
///  `TreeState` holds the normalized files,
///  directories and FIFOs under one case root.
/// Why:
///  Captured expected outcomes compare all three kinds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { files: Map<string, string>; dirs: string[]; fifos: string[] };
/// ```
pub struct TreeState {
    /// Normalized path to UTF-8 file content.
    pub files: BTreeMap<String, String>,
    /// Sorted normalized directory paths.
    pub dirs: Vec<String>,
    /// Sorted normalized FIFO paths.
    pub fifos: Vec<String>,
    /// Normalized path to its actual disposable path for mode checks.
    pub paths: BTreeMap<String, PathBuf>,
}

impl CaseContext {
    /// What:
    ///  `new(root)` reads this process's identity and host limits for one case.
    /// Why:
    ///  Tokens expand and normalize to the same values the production code reads from `/proc`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const own = await currentProcessIdentity();
    /// ```
    pub fn new(root: &Path) -> Self {
        let self_pid: u64 = u64::from(std::process::id());
        let identity = current_process_identity(
            self_pid,
            Path::new(DEFAULT_PROC_ROOT),
            Path::new(DEFAULT_BOOT_ID_PATH),
        )
        .expect("current process identity is readable");
        let unused_text: String =
            fs::read_to_string("/proc/sys/kernel/pid_max").expect("pid_max is readable");
        let unused_pid: u64 = unused_text.trim().parse().expect("pid_max is a number");
        let boot_id: String =
            read_boot_id(Path::new(DEFAULT_BOOT_ID_PATH)).expect("boot id is readable");
        return Self {
            root: root.to_path_buf(),
            self_pid,
            self_birth: identity.birth,
            self_namespace: identity.namespace.unwrap_or_default(),
            unused_pid,
            boot_id,
        };
    }

    /// What:
    ///  `expand_text(text)` replaces every fixture token in one string.
    /// Why:
    ///  Setup and inputs name stable tokens while operations need real paths and identities.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// text.replaceAll('<root>', root).replaceAll('<self-pid>', String(pid))...
    /// ```
    pub fn expand_text(
        &self,
        text: &str,
    ) -> String {
        let root_text: String = self.root.to_string_lossy().into_owned();
        return text
            .replace("<root>", root_text.as_str())
            .replace("<self-pid>", self.self_pid.to_string().as_str())
            .replace("<self-birth>", self.self_birth.as_str())
            .replace("<self-namespace>", self.self_namespace.as_str())
            .replace("<unused-pid>", self.unused_pid.to_string().as_str())
            .replace("<boot-id>", self.boot_id.as_str());
    }

    /// What:
    ///  `expand_value(value)` replaces tokens in every string leaf of a JSON value.
    /// Why:
    ///  Case inputs and setup are stored tokenized in the committed corpus.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// walkStrings(value, (s) => expandText(s));
    /// ```
    pub fn expand_value(
        &self,
        value: &Value,
    ) -> Value {
        return match value {
            Value::String(text) => Value::String(self.expand_text(text.as_str())),
            Value::Array(items) => {
                let mut expanded: Vec<Value> = Vec::new();
                for item in items {
                    expanded.push(self.expand_value(item));
                }
                Value::Array(expanded)
            }
            Value::Object(entries) => {
                let mut expanded: serde_json::Map<String, Value> = serde_json::Map::new();
                for (key, item) in entries {
                    expanded.insert(self.expand_text(key.as_str()), self.expand_value(item));
                }
                Value::Object(expanded)
            }
            _other => value.clone(),
        };
    }

    /// What:
    ///  `normalize_temp_names(text)` replaces every private claim temp name by one token.
    /// Why:
    ///  Tempfile suffixes differ on every run while the path shape is part of the behavior.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// text.replace(/(\.owner-claim\.tmp\.)[^/\s'")]+/g, '$1<self-pid>.<random>');
    /// ```
    pub fn normalize_temp_names(
        &self,
        text: &str,
    ) -> String {
        let needle: &str = ".owner-claim.tmp.";
        let mut output = String::new();
        let mut rest: &str = text;
        while let Some(index) = rest.find(needle) {
            output.push_str(&rest[..index]);
            output.push_str(".owner-claim.tmp.<self-pid>.<random>");
            let after: &str = &rest[index + needle.len()..];
            let end: usize = after
                .find(|character: char| {
                    return character == '/'
                        || character.is_whitespace()
                        || character == '\''
                        || character == '"'
                        || character == ')'
                        || character == ']';
                })
                .unwrap_or(after.len());
            rest = &after[end..];
        }
        output.push_str(rest);
        return output;
    }

    /// What:
    ///  `normalize_text(text)` replaces the disposable root and process identity by tokens.
    /// Why:
    ///  Captured file contents,
    ///  paths and tooling messages compare after only these replacements.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// normalize(text);
    /// ```
    pub fn normalize_text(
        &self,
        text: &str,
    ) -> String {
        let root_text: String = self.root.to_string_lossy().into_owned();
        let mut output: String = text.replace(root_text.as_str(), "<root>");
        if !self.self_namespace.is_empty() {
            output = output.replace(self.self_namespace.as_str(), "<self-namespace>");
        }
        output = output.replace(self.self_birth.as_str(), "<self-birth>");
        output = output.replace(self.boot_id.as_str(), "<boot-id>");
        output = self.normalize_temp_names(output.as_str());
        output = output.replace(self.unused_pid.to_string().as_str(), "<unused-pid>");
        output = output.replace(self.self_pid.to_string().as_str(), "<self-pid>");
        return output;
    }

    /// What:
    ///  `materialize_setup(setup)` creates the directories,
    ///  symlinks,
    ///  files,
    ///  FIFOs and modes a case names.
    /// Why:
    ///  Every case starts from a declarative disposable tree.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// for (const dir of setup.dirs) await mkdir(join(root, dir), { recursive: true });
    /// ```
    pub fn materialize_setup(
        &self,
        setup: &Value,
    ) {
        let expanded: Value = self.expand_value(setup);
        if let Some(dirs) = expanded.get("dirs").and_then(Value::as_array) {
            for relative in dirs {
                let name: &str = relative.as_str().expect("setup dir is text");
                fs::create_dir_all(self.root.join(name)).expect("setup directory");
            }
        }
        if let Some(symlinks) = expanded.get("symlinks").and_then(Value::as_object) {
            for (relative, target_value) in symlinks {
                let target: &str = target_value.as_str().expect("symlink target is text");
                let path: PathBuf = self.root.join(relative);
                if let Some(parent) = path.parent() {
                    fs::create_dir_all(parent).expect("symlink parent");
                }
                std::os::unix::fs::symlink(target, path.as_path()).expect("setup symlink");
            }
        }
        if let Some(files) = expanded.get("files").and_then(Value::as_object) {
            for (relative, content_value) in files {
                let content: &str = content_value.as_str().expect("setup file is text");
                let path: PathBuf = self.root.join(relative);
                if let Some(parent) = path.parent() {
                    fs::create_dir_all(parent).expect("setup file parent");
                }
                fs::write(path.as_path(), content.as_bytes()).expect("setup file");
            }
        }
        if let Some(fifos) = expanded.get("fifos").and_then(Value::as_array) {
            for relative in fifos {
                let name: &str = relative.as_str().expect("setup fifo is text");
                let path: PathBuf = self.root.join(name);
                if let Some(parent) = path.parent() {
                    fs::create_dir_all(parent).expect("setup fifo parent");
                }
                let path_text: String = path.to_string_lossy().into_owned();
                rustix::fs::mkfifoat(
                    rustix::fs::CWD,
                    path_text.as_str(),
                    rustix::fs::Mode::from_raw_mode(0o600),
                )
                .expect("setup fifo");
            }
        }
        if let Some(modes) = expanded.get("modes").and_then(Value::as_object) {
            for (relative, mode_value) in modes {
                let mode: u64 = mode_value.as_u64().expect("setup mode is a number");
                let permissions = fs::Permissions::from_mode(mode as u32);
                fs::set_permissions(self.root.join(relative), permissions).expect("setup mode");
            }
        }
    }

    /// What:
    ///  `collect_tree()` walks the disposable root into files,
    ///  directories and FIFOs.
    /// Why:
    ///  Each replay compares the complete post-operation filesystem state.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// walk(root); return { files, dirs, fifos };
    /// ```
    pub fn collect_tree(&self) -> TreeState {
        let mut state = TreeState {
            files: BTreeMap::new(),
            dirs: Vec::new(),
            fifos: Vec::new(),
            paths: BTreeMap::new(),
        };
        self.walk_tree(self.root.as_path(), "", &mut state);
        state.dirs.sort();
        state.fifos.sort();
        return state;
    }

    /// What:
    ///  `walk_tree(current, relative, state)` records one directory's entries recursively.
    /// Why:
    ///  Observed paths normalize relative to the disposable root.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// for (const entry of await readdir(dir)) { ... }
    /// ```
    fn walk_tree(
        &self,
        current: &Path,
        relative: &str,
        state: &mut TreeState,
    ) {
        let mut entries: Vec<PathBuf> = Vec::new();
        for item in fs::read_dir(current).expect("observed directory is readable") {
            let entry = item.expect("observed entry is readable");
            entries.push(entry.path());
        }
        entries.sort();
        for path in entries {
            let name: String = path
                .file_name()
                .expect("entry has a name")
                .to_string_lossy()
                .into_owned();
            let relative_path: String = if relative.is_empty() {
                name
            } else {
                format!("{relative}/{name}")
            };
            let normalized: String =
                self.normalize_text(format!("<root>/{relative_path}").as_str());
            state.paths.insert(normalized.clone(), path.clone());
            let file_type = fs::symlink_metadata(path.as_path())
                .expect("observed entry metadata")
                .file_type();
            if file_type.is_dir() {
                state.dirs.push(normalized);
                self.walk_tree(path.as_path(), relative_path.as_str(), state);
            } else if file_type.is_file() {
                let bytes: Vec<u8> = fs::read(path.as_path()).expect("observed file is readable");
                let text: String = String::from_utf8_lossy(bytes.as_slice()).into_owned();
                state
                    .files
                    .insert(normalized, self.normalize_text(text.as_str()));
            } else if file_type.is_fifo() {
                state.fifos.push(normalized);
            }
        }
    }
}

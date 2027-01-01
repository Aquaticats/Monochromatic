//! What:
//!  Shared readers and fixture hooks for the committed gate container run reference cases.
//! Why:
//!  Each replay test reads the same JSON corpus and injects the captured naming and
//!  memory hook values without copying the concurrent modules they stand for.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const fixture = JSON.parse(await readFile(path, 'utf8'));
//! ```

/// Import the memory meter trait.
use git_policy_cli_container_tests::gate_child_memory_hook::GateChildMemoryMeter;
/// Import the memory watch trait.
use git_policy_cli_container_tests::gate_child_memory_hook::GateChildMemoryWatch;
/// Import the naming hook trait the fixture provider implements.
use git_policy_cli_container_tests::gate_child_naming_hook::GateChildContainerNaming;
/// Import the identity type.
use git_policy_cli_container_tests::gate_child_types::GateChildContainerIdentity;
/// Import the role type.
use git_policy_cli_container_tests::gate_child_types::GateChildContainerRole;
/// Import JSON values.
use serde_json::Value;
/// Import interior mutability for recorded hook calls.
use std::cell::Cell;
use std::cell::RefCell;
/// Import filesystem fixture reading.
use std::fs;
/// Import path types.
use std::path::Path;
use std::path::PathBuf;
/// Import reference-counted hook state.
use std::rc::Rc;

/// The committed fixture directory.
pub fn fixture_dir() -> PathBuf {
    return Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/gate-container-run");
}

/// Read one committed fixture file as JSON.
pub fn read_fixture(name: &str) -> Value {
    let path: PathBuf = fixture_dir().join(name);
    let text: String = fs::read_to_string(path).expect("fixture file is readable");
    return serde_json::from_str(text.as_str()).expect("fixture file is JSON");
}

/// Make a disposable directory under the package build directory.
pub fn scratch_dir(prefix: &str) -> tempfile::TempDir {
    let base: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR")).join("target/gate-child-tests");
    fs::create_dir_all(base.as_path()).expect("gate child scratch base exists");
    return tempfile::Builder::new()
        .prefix(prefix)
        .tempdir_in(base.as_path())
        .expect("gate child scratch directory is made");
}

/// Read an array of strings from a JSON value.
pub fn strings(value: &Value) -> Vec<String> {
    return value
        .as_array()
        .expect("string array")
        .iter()
        .map(|item| return item.as_str().expect("string item").to_owned())
        .collect();
}

/// Replace the fixture root token in text with a real disposable path.
pub fn materialize_root(
    text: &str,
    root: &Path,
) -> String {
    let root_text: String = root.to_string_lossy().into_owned();
    return text.replace("<root>", root_text.as_str());
}

/// Replace a real disposable path in text with the fixture root token.
pub fn normalize_root(
    text: &str,
    root: &Path,
) -> String {
    let root_text: String = root.to_string_lossy().into_owned();
    return text.replace(root_text.as_str(), "<root>");
}

/// Check a message against a captured prefix with `<runtime-error>` as its tail.
pub fn assert_runtime_tail(
    actual: &str,
    expected: &str,
) {
    match expected.split_once("<runtime-error>") {
        Some((prefix, suffix)) => {
            assert!(
                actual.starts_with(prefix),
                "message {actual:?} must start with {prefix:?}"
            );
            let rest: &str = &actual[prefix.len()..];
            assert!(
                !rest.trim().is_empty(),
                "message {actual:?} must carry runtime error text after {prefix:?}"
            );
            if !suffix.is_empty() {
                assert!(
                    rest.ends_with(suffix),
                    "message {actual:?} must end with {suffix:?}"
                );
            }
        }
        None => assert_eq!(actual, expected),
    }
}

/// The executable path of the native test helper program.
pub fn helper_program() -> PathBuf {
    return PathBuf::from(env!("CARGO_BIN_EXE_gate_child_test_program"));
}

/// Parse one role word of a fixture identity.
pub fn role_of(value: &Value) -> GateChildContainerRole {
    return match value.as_str().expect("role string") {
        "suite" => GateChildContainerRole::Suite,
        "clippy" => GateChildContainerRole::Clippy,
        other => panic!("unknown role {other}"),
    };
}

/// Parse one fixture identity object.
pub fn identity_of(value: &Value) -> GateChildContainerIdentity {
    return GateChildContainerIdentity {
        role: role_of(&value["role"]),
        name: value["name"].as_str().expect("identity name").to_owned(),
        label: value["label"].as_str().expect("identity label").to_owned(),
    };
}

/// The naming hook fed with values the fixture captured from the identity module.
pub struct FixtureNaming {
    /// The run id the fixture recorded,
    /// or empty when the case does not ask for one.
    pub run_id: String,
    /// The suite identity.
    pub identity: GateChildContainerIdentity,
    /// The Clippy identity.
    pub clippy: GateChildContainerIdentity,
    /// The captured podman identity options.
    pub container_arguments: Vec<String>,
    /// The captured line printed before a container starts.
    pub container_line: String,
    /// The captured line printed once an ID is written.
    pub id_line: String,
    /// The captured line printed when the client ended before an ID.
    pub not_created_line: String,
    /// The captured line printed when no ID arrived before the deadline.
    pub no_id_line: String,
}

/// Construct one naming hook from a captured fixture naming object.
pub fn naming_from_fixture(value: &Value) -> FixtureNaming {
    let identity: GateChildContainerIdentity = match value.get("identity") {
        Some(single) => identity_of(single),
        None => identity_of(&value["suite"]),
    };
    let clippy: GateChildContainerIdentity = match value.get("clippy") {
        Some(found) => identity_of(found),
        None => identity.clone(),
    };
    let run_id: String = match value.get("runId").and_then(Value::as_str) {
        Some(found) => found.to_owned(),
        None => String::new(),
    };
    let container_arguments: Vec<String> = match value.get("containerArguments") {
        Some(found) => strings(found),
        None => Vec::new(),
    };
    let text_or_empty = |key: &str| -> String {
        return value
            .get(key)
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_owned();
    };
    return FixtureNaming {
        run_id,
        identity,
        clippy,
        container_arguments,
        container_line: text_or_empty("containerLine"),
        id_line: text_or_empty("idLine"),
        not_created_line: text_or_empty("notCreatedLine"),
        no_id_line: text_or_empty("noIdLine"),
    };
}

/// Implement the naming hook by returning the captured fixture values.
impl GateChildContainerNaming for FixtureNaming {
    /// Return the captured run id.
    fn run_id_of(
        &self,
        _evidence_directory: &str,
    ) -> String {
        return self.run_id.clone();
    }

    /// Return the captured identity for the asked role.
    fn identity_of(
        &self,
        _run_id: &str,
        role: GateChildContainerRole,
    ) -> GateChildContainerIdentity {
        return match role {
            GateChildContainerRole::Suite => self.identity.clone(),
            GateChildContainerRole::Clippy => self.clippy.clone(),
        };
    }

    /// Return the captured podman identity options.
    fn container_arguments(
        &self,
        _identity: &GateChildContainerIdentity,
    ) -> Vec<String> {
        return self.container_arguments.clone();
    }

    /// Return the captured container start line.
    fn container_line(
        &self,
        _identity: &GateChildContainerIdentity,
        _cid_file: &str,
    ) -> String {
        return self.container_line.clone();
    }

    /// Return the captured container ID line.
    fn id_line(
        &self,
        _identity: &GateChildContainerIdentity,
        _id: &str,
    ) -> String {
        return self.id_line.clone();
    }

    /// Return the captured client-ended line.
    fn not_created_line(
        &self,
        _identity: &GateChildContainerIdentity,
        _cid_file: &str,
    ) -> String {
        return self.not_created_line.clone();
    }

    /// Return the captured no-ID deadline line.
    fn no_id_line(
        &self,
        _identity: &GateChildContainerIdentity,
        _cid_file: &str,
        _waited_milliseconds: u64,
    ) -> String {
        return self.no_id_line.clone();
    }
}

/// One watch the fixture memory hook hands back.
pub struct FixtureMemoryWatch {
    /// The captured kill line,
    /// or none for a survived container.
    killed_line: Option<String>,
    /// Shared record of whether stop was called.
    stopped: Rc<Cell<bool>>,
}

/// Stop records that the runner stopped the watch.
impl GateChildMemoryWatch for FixtureMemoryWatch {
    /// Mark the watch stopped.
    fn stop(&self) -> std::io::Result<()> {
        self.stopped.set(true);
        return Ok(());
    }

    /// Return the captured kill line.
    fn killed_line(
        &self,
        _role: GateChildContainerRole,
    ) -> Option<String> {
        return self.killed_line.clone();
    }
}

/// The memory meter that records watched container IDs and hands out fixture watches.
pub struct FixtureMemory {
    /// Container IDs passed to `watch`.
    pub watched: Rc<RefCell<Vec<String>>>,
    /// Whether a handed-out watch was stopped.
    pub stopped: Rc<Cell<bool>>,
    /// The captured kill line,
    /// or none for a survived container.
    pub killed_line: Option<String>,
}

/// Build one fixture memory meter from a case's captured kill line.
pub fn memory_from_fixture(killed_line: Option<String>) -> FixtureMemory {
    return FixtureMemory {
        watched: Rc::new(RefCell::new(Vec::new())),
        stopped: Rc::new(Cell::new(false)),
        killed_line,
    };
}

/// Start one fixture watch and record the container ID.
impl GateChildMemoryMeter for FixtureMemory {
    /// Record the ID and return a watch carrying the captured line.
    fn watch(
        &self,
        container_id: &str,
    ) -> Box<dyn GateChildMemoryWatch> {
        self.watched.borrow_mut().push(container_id.to_owned());
        return Box::new(FixtureMemoryWatch {
            killed_line: self.killed_line.clone(),
            stopped: Rc::clone(&self.stopped),
        });
    }
}

/// Build one JSON object from ordered key-value pairs.
pub fn object_value(entries: Vec<(&str, Value)>) -> Value {
    let mut map = serde_json::Map::new();
    for (key, value) in entries {
        map.insert(key.to_owned(), value);
    }
    return Value::Object(map);
}

/// The captured error-code name of an operating-system error.
pub fn error_code_name(error: &std::io::Error) -> Option<&'static str> {
    return git_policy_cli_container_tests::scope_accounting_file_error_codes::error_code_name(
        error,
    );
}

//! What:
//!  Replay the captured step 22 guest driver reference corpus against the
//!  Rust module with an inert recording runner and disposable case folders.
//! Why:
//!  Every captured command line,
//!  argument array,
//!  log file,
//!  failure line and rejection path stays pinned while the port runs no
//!  guest,
//!  container or ZFS tool.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! await describe({ name: 'measure_guest_zfs_step_22', children: [...] });
//! ```

use git_policy_cli_container_tests::fuzz_options_snapshot::CRATE_ENTRIES;
use git_policy_cli_container_tests::guest_execution_program_runner::{
    GuestHostCommandOutcome,
    ProgramRunner,
};
use git_policy_cli_container_tests::guest_execution_whole_run::GuestRunReporter;
use git_policy_cli_container_tests::guest_options_backend::GuestBackend;
use git_policy_cli_container_tests::guest_options_backend_resolution::resolve_guest_backend;
use git_policy_cli_container_tests::guest_options_recipe_step::guest_recipe_path;
use git_policy_cli_container_tests::guest_script_chosen_run::GuestChosen;
use git_policy_cli_container_tests::guest_script_refusal::GuestScriptRefusal;
use git_policy_cli_container_tests::guest_script_step_ending::{
    GuestHostCommandRequest,
    GuestQuietCommandRequest,
    GuestStepCommandRequest,
};
use git_policy_cli_e2e::measure_guest_zfs_step_22::{
    Step22DriverConfig,
    parse_driver_options,
    run_driver,
};
use git_policy_cli_e2e::measure_guest_zfs_step_22_constants::{
    ARM_LOG,
    ARM_TIMEOUT_MILLISECONDS,
    ARM_STEP_LOG,
    BUILD_LOG,
    CHECKOUT,
    CRATE_BUILD_TIMEOUT_MILLISECONDS,
    CRATE_DIRECTORY,
    EXPECTED_MARKERS,
    FINISH_MARGIN_MILLISECONDS,
    FIXTURE_ROOT,
    GUEST_VARIABLE,
    HOLDER_SCAN_LOG,
    HOLDER_SCAN_MEASUREMENT,
    HOLDER_SCAN_STEP_LOG,
    LONG_FINISH_MARGIN_MILLISECONDS,
    OPEN_ZFS_PATH,
    OPEN_ZFS_PATH_WITH_CARGO,
    OPEN_ZFS_SBIN,
    POOL,
    POOL_LOG,
    POOL_TIMEOUT_MILLISECONDS,
    SCAN_CHECKOUT,
    SCAN_POOL,
};
use git_policy_cli_e2e::measure_guest_zfs_step_22_detached_step::readers_of_one_run;
use git_policy_cli_e2e::measure_guest_zfs_step_22_host_shared_log::{
    discard_shared_log,
    last_line_with_text,
    pull_shared_log,
    shared_file,
};
use serde_json::{
    Map,
    Value,
};
use std::collections::BTreeMap;
use std::fs;
use std::os::unix::fs::{
    OpenOptionsExt,
    PermissionsExt,
};
use std::path::{
    Path,
    PathBuf,
};

/// Build one JSON object from ordered fields.
fn object_of(fields: Vec<(&str, Value)>) -> Value {
    let mut map: Map<String, Value> = Map::new();
    for (name, value) in fields {
        map.insert(name.to_owned(), value);
    }
    return Value::Object(map);
}

/// Read one fixture file as JSON.
fn fixture(name: &str) -> Value {
    let path: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("fixtures/guest-step-22")
        .join(name);
    let text: String = fs::read_to_string(path.as_path()).expect("fixture file is readable");
    return serde_json::from_str(text.as_str()).expect("fixture file is valid JSON");
}

/// Create one disposable folder under this crate's target directory.
fn fresh_case(prefix: &str) -> tempfile::TempDir {
    let parent: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR")).join("target");
    fs::create_dir_all(parent.as_path()).expect("target folder exists");
    let _prefix: &str = prefix;
    return tempfile::tempdir_in(parent.as_path()).expect("case folder is created");
}

/// Replace every occurrence of a placeholder in a JSON value.
fn replace_value(
    value: &Value,
    from: &str,
    to: &str,
) -> Value {
    return match value {
        Value::String(text) => Value::String(text.replace(from, to)),
        Value::Array(items) => {
            let mut replaced: Vec<Value> = Vec::new();
            for item in items {
                replaced.push(replace_value(item, from, to));
            }
            Value::Array(replaced)
        }
        Value::Object(members) => {
            let mut replaced: Map<String, Value> = Map::new();
            for (key, inner) in members {
                replaced.insert(key.clone(), replace_value(inner, from, to));
            }
            Value::Object(replaced)
        }
        other => other.clone(),
    };
}

/// Materialize the `<case>` placeholder of one input value.
fn materialize(
    value: &Value,
    case_root: &Path,
) -> Value {
    return replace_value(value, "<case>", case_root.to_string_lossy().as_ref());
}

/// Replace this case's absolute root with the `<case>` placeholder in text.
fn normalize_text(
    text: &str,
    case_root: &Path,
) -> String {
    let replaced: String = text.replace(case_root.to_string_lossy().as_ref(), "<case>");
    let recipe_path: String = guest_recipe_path().to_string_lossy().into_owned();
    return replaced.replace(recipe_path.as_str(), "/step-22-capture-inert/run-fixture.ts");
}

/// Read one string list from a JSON array.
fn string_list(value: &Value) -> Vec<String> {
    let mut words: Vec<String> = Vec::new();
    for item in value.as_array().expect("a string list") {
        words.push(item.as_str().expect("a string item").to_owned());
    }
    return words;
}

/// Parse the effective launch log table of one case.
fn launch_table(input: &Value) -> BTreeMap<String, LaunchSpec> {
    let mut table: BTreeMap<String, LaunchSpec> = BTreeMap::new();
    let arm_log_content: String = format!("{}\n", EXPECTED_MARKERS.join("\n"));
    table.insert(
        String::from(BUILD_LOG),
        LaunchSpec {
            log: String::from("DONE=0\n"),
            files: BTreeMap::new(),
        },
    );
    table.insert(
        String::from(POOL_LOG),
        LaunchSpec {
            log: String::from("DONE=0\n"),
            files: BTreeMap::new(),
        },
    );
    let mut arm_files: BTreeMap<String, String> = BTreeMap::new();
    arm_files.insert(String::from(ARM_LOG), arm_log_content);
    table.insert(
        String::from(ARM_STEP_LOG),
        LaunchSpec {
            log: String::from("DONE=0\n"),
            files: arm_files,
        },
    );
    let mut scan_files: BTreeMap<String, String> = BTreeMap::new();
    scan_files.insert(
        String::from(HOLDER_SCAN_LOG),
        String::from("MEASUREMENT holder-scan-ms=12\n"),
    );
    table.insert(
        String::from(HOLDER_SCAN_STEP_LOG),
        LaunchSpec {
            log: String::from("DONE=0\n"),
            files: scan_files,
        },
    );
    if let Some(launch) = input["launch"].as_object() {
        for (name, spec) in launch {
            let log: String = spec["log"]
                .as_str()
                .unwrap_or("DONE=0\n")
                .to_owned();
            let mut files: BTreeMap<String, String> = BTreeMap::new();
            if let Some(file_map) = spec["files"].as_object() {
                for (file_name, content) in file_map {
                    files.insert(
                        file_name.clone(),
                        content.as_str().unwrap_or("").to_owned(),
                    );
                }
            }
            table.insert(name.clone(), LaunchSpec { log, files });
        }
    }
    return table;
}

/// One scripted detached launch log and its extra files.
#[derive(Clone, Debug, Eq, PartialEq)]
struct LaunchSpec {
    log: String,
    files: BTreeMap<String, String>,
}

/// One case's scripted inert responses.
#[derive(Clone, Debug, Default)]
struct Scenario {
    recipe_failures: BTreeMap<String, i32>,
    push_statuses: Vec<i32>,
    push_stderr: Option<String>,
    launch_statuses: BTreeMap<String, i32>,
    launch: BTreeMap<String, LaunchSpec>,
    ensure_folder_status: i32,
    ensure_folder_stderr: Option<String>,
    tar_status: i32,
    push_count: usize,
}

/// Parse the captured recipe failures and scenario fields.
fn scenario_of(input: &Value) -> Scenario {
    let mut scenario: Scenario = Scenario::default();
    if let Some(map) = input["recipeFailures"].as_object() {
        for (key, status) in map {
            scenario
                .recipe_failures
                .insert(key.clone(), status.as_i64().expect("a status") as i32);
        }
    }
    if let Some(case_scenario) = input["scenario"].as_object() {
        if let Some(statuses) = case_scenario.get("pushStatuses").and_then(Value::as_array) {
            for status in statuses {
                scenario
                    .push_statuses
                    .push(status.as_i64().expect("a push status") as i32);
            }
        }
        scenario.push_stderr = case_scenario
            .get("pushStderr")
            .and_then(Value::as_str)
            .map(String::from);
        scenario.ensure_folder_status = case_scenario
            .get("ensureFolderStatus")
            .and_then(Value::as_i64)
            .unwrap_or(0) as i32;
        scenario.ensure_folder_stderr = case_scenario
            .get("ensureFolderStderr")
            .and_then(Value::as_str)
            .map(String::from);
        if let Some(launch_statuses) = case_scenario.get("launchStatus").and_then(Value::as_object) {
            for (name, status) in launch_statuses {
                scenario
                    .launch_statuses
                    .insert(name.clone(), status.as_i64().expect("a launch status") as i32);
            }
        }
    }
    scenario.launch = launch_table(input);
    return scenario;
}

/// The inert runner that records intended calls and materializes fixture files.
struct RecordingRunner {
    case_root: PathBuf,
    guest_home: PathBuf,
    scenario: Scenario,
    calls: Vec<Value>,
}

impl RecordingRunner {
    /// Build a runner for one materialized case.
    fn new(
        case_root: PathBuf,
        guest_home: PathBuf,
        scenario: Scenario,
    ) -> Self {
        return Self {
            case_root,
            guest_home,
            scenario,
            calls: Vec::new(),
        };
    }

    /// Record one intended program call after normalizing its paths.
    fn record(
        &mut self,
        program: &str,
        argument_words: &[String],
    ) {
        let mut normalized_args: Vec<Value> = Vec::new();
        for word in argument_words {
            normalized_args.push(Value::String(normalize_text(word, self.case_root.as_path())));
        }
        self.calls.push(object_of(vec![
            ("program", Value::String(program.to_owned())),
            ("args", Value::Array(normalized_args)),
        ]));
    }

    /// Create one empty step log with the captured owner-only mode.
    fn open_step_log(
        &self,
        request: &GuestStepCommandRequest,
        content: Option<&str>,
    ) {
        let folder: PathBuf = PathBuf::from(request.log_directory.as_str());
        fs::create_dir_all(folder.as_path()).expect("log folder exists");
        let path: PathBuf = folder.join(request.log.as_str());
        let mut file = fs::OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(true)
            .mode(0o600)
            .open(path.as_path())
            .expect("step log opens");
        if let Some(text) = content {
            use std::io::Write;
            file.write_all(text.as_bytes()).expect("step log writes");
        }
    }

    /// The backend kind a command names or the case's environment names.
    fn backend_kind_of(
        &self,
        argument_words: &[String],
    ) -> String {
        let position: Option<usize> = argument_words
            .iter()
            .position(|word| return word == "--backend");
        if let Some(at) = position
            && let Some(found) = argument_words.get(at + 1)
        {
            return found.clone();
        }
        return self.scenario.launch.keys().next().cloned().unwrap_or_default();
    }

    /// The guest name one `mvm` command names.
    fn guest_name_of(argument_words: &[String]) -> String {
        let verbs: [&str; 6] = ["list", "push", "exec", "create", "destroy", "pull"];
        for (at, word) in argument_words.iter().enumerate() {
            if verbs.contains(&word.as_str()) {
                return argument_words
                    .get(at + 1)
                    .cloned()
                    .unwrap_or_default();
            }
        }
        return String::new();
    }

    /// The storage folder a detached launch writes its logs into.
    fn storage_folder_of(
        &self,
        backend_kind: &str,
        guest_name: &str,
    ) -> PathBuf {
        if backend_kind == "libvirt" {
            return self
                .guest_home
                .join(".local/share/mvm/vms")
                .join(guest_name)
                .join("shared");
        }
        return self.case_root.join("machine-files");
    }

    /// Write one detached step's log and extra files.
    fn write_launch_output(
        &mut self,
        step_log: &str,
        backend_kind: &str,
        guest_name: &str,
    ) {
        if let Some(status) = self.scenario.launch_statuses.get(step_log).copied()
            && status != 0
        {
            return;
        }
        let default_spec: LaunchSpec = LaunchSpec {
            log: String::from("DONE=0\n"),
            files: BTreeMap::new(),
        };
        let spec: LaunchSpec = self
            .scenario
            .launch
            .get(step_log)
            .cloned()
            .unwrap_or(default_spec);
        let folder: PathBuf = self.storage_folder_of(backend_kind, guest_name);
        fs::create_dir_all(folder.as_path()).expect("shared folder exists");
        fs::write(folder.join(step_log), spec.log.as_bytes()).expect("step log is written");
        for (name, content) in spec.files {
            fs::write(folder.join(name), content.as_bytes()).expect("extra log is written");
        }
    }

    /// The machine file path for a guest path.
    fn machine_file_of(&self, guest_path: &str) -> PathBuf {
        let name: String = match Path::new(guest_path).file_name() {
            Some(found) => found.to_string_lossy().into_owned(),
            None => String::new(),
        };
        return self.case_root.join("machine-files").join(name);
    }
}

impl ProgramRunner for RecordingRunner {
    /// Record and answer one logged step command.
    fn run_step(
        &mut self,
        request: &GuestStepCommandRequest,
    ) -> Result<i32, GuestScriptRefusal> {
        self.record(request.program.as_str(), request.argument_words.as_slice());
        if request.program == "mvm" {
            let verb: &str = request
                .argument_words
                .get(2)
                .map(String::as_str)
                .unwrap_or("");
            if verb == "push" {
                let index: usize = self.scenario.push_count;
                self.scenario.push_count = self.scenario.push_count.saturating_add(1);
                let status: i32 = self
                    .scenario
                    .push_statuses
                    .get(index.min(self.scenario.push_statuses.len().saturating_sub(1)))
                    .copied()
                    .unwrap_or(0);
                if status != 0 {
                    let stderr_text: String = self.scenario.push_stderr.clone().unwrap_or_default();
                    self.open_step_log(request, Some(stderr_text.as_str()));
                } else {
                    self.open_step_log(request, None);
                }
                return Ok(status);
            }
            if verb == "exec"
                && request
                    .argument_words
                    .iter()
                    .any(|word| return word == "install")
            {
                let status: i32 = self.scenario.ensure_folder_status;
                if status != 0 {
                    let stderr_text: String = self
                        .scenario
                        .ensure_folder_stderr
                        .clone()
                        .unwrap_or_default();
                    self.open_step_log(request, Some(stderr_text.as_str()));
                } else {
                    self.open_step_log(request, None);
                }
                return Ok(status);
            }
            if verb == "pull" {
                self.open_step_log(request, None);
                let source: String = request
                    .argument_words
                    .get(request.argument_words.len().saturating_sub(2))
                    .cloned()
                    .unwrap_or_default();
                let destination: String = request
                    .argument_words
                    .last()
                    .cloned()
                    .unwrap_or_default();
                let machine_file: PathBuf = self.machine_file_of(source.as_str());
                if !machine_file.exists() {
                    let mut file = fs::OpenOptions::new()
                        .write(true)
                        .create(true)
                        .truncate(true)
                        .mode(0o600)
                        .open(
                            PathBuf::from(request.log_directory.as_str())
                                .join(request.log.as_str()),
                        )
                        .expect("pull log opens");
                    use std::io::Write;
                    file.write_all(b"cat: no such file\n").expect("pull log writes");
                    return Ok(1);
                }
                let content: Vec<u8> = fs::read(machine_file.as_path()).expect("machine file reads");
                let dest_path: PathBuf = PathBuf::from(destination.as_str());
                if let Some(parent) = dest_path.parent() {
                    fs::create_dir_all(parent).expect("pull destination folder exists");
                }
                let mut dest_file = fs::OpenOptions::new()
                    .write(true)
                    .create(true)
                    .truncate(true)
                    .mode(0o600)
                    .open(dest_path.as_path())
                    .expect("pull destination opens");
                use std::io::Write;
                dest_file.write_all(content.as_slice()).expect("pull destination writes");
                fs::set_permissions(dest_path.as_path(), fs::Permissions::from_mode(0o600))
                    .expect("pull destination mode is set");
                return Ok(0);
            }
        }
        self.open_step_log(request, None);
        if request.program == "tar" {
            return Ok(self.scenario.tar_status);
        }
        return Ok(0);
    }

    /// Record and answer one quiet step command.
    fn run_quiet(
        &mut self,
        request: &GuestQuietCommandRequest,
    ) -> Result<i32, GuestScriptRefusal> {
        self.record(request.program.as_str(), request.argument_words.as_slice());
        if request.program == "mvm" {
            let verb: &str = request
                .argument_words
                .get(2)
                .map(String::as_str)
                .unwrap_or("");
            if verb == "exec" {
                let after_dash: Vec<String> = match request
                    .argument_words
                    .iter()
                    .position(|word| return word == "--")
                {
                    Some(at) => request.argument_words[at + 1..].to_vec(),
                    None => Vec::new(),
                };
                let action: &[String] = if after_dash.len() >= 3
                    && after_dash[0] == "sudo"
                    && after_dash[1] == "--non-interactive"
                    && after_dash[2] == "--"
                {
                    &after_dash[3..]
                } else {
                    &after_dash
                };
                let first: &str = action
                    .first()
                    .map(String::as_str)
                    .unwrap_or("");
                if first == "sh"
                    && let Some(script_path) = action.get(1)
                    && script_path.ends_with(".launch.sh")
                {
                    let base: String = match Path::new(script_path.as_str()).file_name() {
                        Some(found) => found.to_string_lossy().into_owned(),
                        None => String::new(),
                    };
                    let step_log: String = base
                        .strip_suffix(".launch.sh")
                        .unwrap_or("")
                        .to_owned();
                    let backend_kind: String =
                        self.backend_kind_of(request.argument_words.as_slice());
                    let guest_name: String =
                        RecordingRunner::guest_name_of(request.argument_words.as_slice());
                    if let Some(status) = self
                        .scenario
                        .launch_statuses
                        .get(step_log.as_str())
                        .copied()
                        && status != 0
                    {
                        return Ok(status);
                    }
                    self.write_launch_output(
                        step_log.as_str(),
                        backend_kind.as_str(),
                        guest_name.as_str(),
                    );
                    return Ok(0);
                }
                if first == "test" {
                    let target: String = action.last().cloned().unwrap_or_default();
                    return Ok(if self.machine_file_of(target.as_str()).exists() {
                        0
                    } else {
                        1
                    });
                }
            }
        }
        return Ok(0);
    }

    /// Record and answer one visible step command.
    fn run_visible(
        &mut self,
        request: &GuestQuietCommandRequest,
    ) -> Result<i32, GuestScriptRefusal> {
        self.record(request.program.as_str(), request.argument_words.as_slice());
        let step: String = request
            .argument_words
            .get(1)
            .cloned()
            .unwrap_or_default();
        let name_position: Option<usize> = request
            .argument_words
            .iter()
            .position(|word| return word == "--name");
        let name: String = match name_position {
            Some(at) => request
                .argument_words
                .get(at + 1)
                .cloned()
                .unwrap_or_default(),
            None => String::new(),
        };
        let key: String = format!("{step} {name}");
        return Ok(self
            .scenario
            .recipe_failures
            .get(key.as_str())
            .copied()
            .unwrap_or(0));
    }

    /// Record and answer one host query command.
    fn run_host(
        &mut self,
        request: &GuestHostCommandRequest,
    ) -> Result<GuestHostCommandOutcome, GuestScriptRefusal> {
        self.record(request.program.as_str(), request.args.as_slice());
        if request.program == "mvm" && request.args.iter().any(|word| return word == "tail") {
            let target: String = request.args.last().cloned().unwrap_or_default();
            let file: PathBuf = self.machine_file_of(target.as_str());
            if !file.exists() {
                return Ok(GuestHostCommandOutcome {
                    status: 1,
                    stdout: String::new(),
                    stderr: String::from("tail: cannot open target\n"),
                    timed_out: false,
                    problem: None,
                });
            }
            let content: String = fs::read_to_string(file.as_path()).expect("machine log reads");
            let mut lines: Vec<&str> = content.split('\n').collect();
            if lines.last() == Some(&"") {
                lines.pop();
            }
            let last: String = lines.last().copied().unwrap_or("").to_owned();
            let stdout_text: String = format!("{last}\n");
            return Ok(GuestHostCommandOutcome {
                status: 0,
                stdout: stdout_text,
                stderr: String::new(),
                timed_out: false,
                problem: None,
            });
        }
        return Ok(GuestHostCommandOutcome {
            status: 0,
            stdout: String::new(),
            stderr: String::new(),
            timed_out: false,
            problem: None,
        });
    }
}

/// The reporter that records the lines the terminal reporter prints.
struct RecordingReporter {
    stdout_lines: Vec<String>,
    stderr_lines: Vec<String>,
}

impl GuestRunReporter for RecordingReporter {
    fn kept_guest(
        &mut self,
        label: &str,
        chosen: &GuestChosen,
    ) {
        self.stdout_lines.push(format!(
            "{label}: --keep-guest kept '{}' to inspect and destroy",
            chosen.name
        ));
    }

    fn no_guest_destroyed(
        &mut self,
        label: &str,
        chosen: &GuestChosen,
    ) {
        self.stderr_lines.push(format!(
            "{label}: no guest was destroyed, because this run did not create '{}'",
            chosen.name
        ));
    }

    fn destroy_also_failed(
        &mut self,
        chosen: &GuestChosen,
        destruction: &GuestScriptRefusal,
    ) {
        self.stderr_lines.push(format!(
            "git-policy guest run: destroying '{}' also failed: {}: {}",
            chosen.name,
            destruction.name(),
            destruction.message()
        ));
    }
}

/// The text of one directory listing with the captured fields.
fn directory_value(
    directory: &Path,
    case_root: &Path,
    include_text: bool,
    include_mode: bool,
    include_path: bool,
) -> Value {
    if !directory.exists() {
        let mut fields: Vec<(&str, Value)> = vec![("exists", Value::Bool(false))];
        if include_path {
            fields.push((
                "path",
                Value::String(normalize_text(
                    directory.to_string_lossy().as_ref(),
                    case_root,
                )),
            ));
        }
        fields.push(("entries", Value::Array(Vec::new())));
        return object_of(fields);
    }
    let mut names: Vec<String> = Vec::new();
    for item in fs::read_dir(directory).expect("directory listing") {
        let entry = item.expect("directory entry");
        names.push(entry.file_name().to_string_lossy().into_owned());
    }
    names.sort();
    let mut entries: Vec<Value> = Vec::new();
    for name in names {
        let full: PathBuf = directory.join(name.as_str());
        let metadata = fs::symlink_metadata(full.as_path()).expect("entry metadata");
        let mode_text: String = format!("{:04o}", metadata.permissions().mode() & 0o777);
        let kind: &str = if metadata.is_dir() {
            "dir"
        } else if metadata.is_file() {
            "file"
        } else {
            "other"
        };
        let mut fields: Vec<(&str, Value)> = vec![
            ("name", Value::String(name.clone())),
            ("kind", Value::String(kind.to_owned())),
        ];
        if include_mode {
            fields.push(("mode", Value::String(mode_text)));
        }
        if include_text && kind == "file" {
            let bytes: Vec<u8> = fs::read(full.as_path()).expect("entry text reads");
            fields.push((
                "text",
                Value::String(normalize_text(
                    String::from_utf8_lossy(bytes.as_slice()).as_ref(),
                    case_root,
                )),
            ));
        }
        entries.push(object_of(fields));
    }
    let mut fields: Vec<(&str, Value)> = vec![("exists", Value::Bool(true))];
    if include_mode {
        fields.push((
            "mode",
            Value::String(format!(
                "{:04o}",
                fs::metadata(directory).expect("directory metadata").permissions().mode() & 0o777
            )),
        ));
    }
    if include_path {
        fields.push((
            "path",
            Value::String(normalize_text(
                directory.to_string_lossy().as_ref(),
                case_root,
            )),
        ));
    }
    fields.push(("entries", Value::Array(entries)));
    return object_of(fields);
}

/// Walk one check-home tree and report folder names and runtime mode.
fn check_home_value(
    folder: &Path,
) -> Value {
    if !folder.exists() {
        return object_of(vec![
            ("exists", Value::Bool(false)),
            ("folders", Value::Array(Vec::new())),
        ]);
    }
    let mut folders: Vec<Value> = Vec::new();
    collect_check_home(folder, folder, &mut folders);
    return object_of(vec![
        ("exists", Value::Bool(true)),
        ("folders", Value::Array(folders)),
    ]);
}

/// Append one folder's children in sorted order to the check-home record.
fn collect_check_home(
    root: &Path,
    current: &Path,
    folders: &mut Vec<Value>,
) {
    let mut names: Vec<String> = Vec::new();
    for item in fs::read_dir(current).expect("check home listing") {
        let entry = item.expect("check home entry");
        names.push(entry.file_name().to_string_lossy().into_owned());
    }
    names.sort();
    for name in names {
        let full: PathBuf = current.join(name.as_str());
        let metadata = fs::symlink_metadata(full.as_path()).expect("check home metadata");
        let relative: String = full
            .strip_prefix(root)
            .expect("relative path")
            .to_string_lossy()
            .into_owned();
        if metadata.is_dir() {
            let mut fields: Vec<(&str, Value)> = vec![("path", Value::String(relative.clone()))];
            if relative == "runtime" {
                fields.push((
                    "mode",
                    Value::String(format!("{:04o}", metadata.permissions().mode() & 0o777)),
                ));
            }
            folders.push(object_of(fields));
            collect_check_home(root, full.as_path(), folders);
        } else {
            folders.push(object_of(vec![
                ("path", Value::String(relative)),
                ("kind", Value::String(String::from("file"))),
            ]));
        }
    }
}

/// Write one small placeholder tree for every wrapper snapshot entry.
fn tiny_package_root(case_root: &Path) -> PathBuf {
    let root: PathBuf = case_root.join("package-source");
    for crate_entries in CRATE_ENTRIES {
        for name in crate_entries.names {
            let entry_path: PathBuf = root.join(crate_entries.crate_folder).join(name);
            let is_file: bool = name.contains('.') || *name == "build.rs";
            if let Some(parent) = entry_path.parent() {
                fs::create_dir_all(parent).expect("snapshot parent folder");
            }
            if is_file {
                fs::write(entry_path.as_path(), b"source\n").expect("snapshot file");
            } else {
                fs::create_dir_all(entry_path.as_path()).expect("snapshot folder");
                fs::write(entry_path.join("snapshot-placeholder.txt"), b"source\n")
                    .expect("snapshot placeholder file");
            }
        }
    }
    return root;
}

/// Run one captured CLI case against the Rust driver.
fn run_cli_case(case: &Value) {
    let name: String = case["name"].as_str().expect("case name").to_owned();
    let input: &Value = &case["input"];
    let expected: &Value = &case["expected"];
    let scratch: tempfile::TempDir = fresh_case(name.as_str());
    let case_root: PathBuf = scratch.path().to_path_buf();
    let check_home: bool = input["checkHome"].as_bool().expect("checkHome flag");
    let guest_home_path: PathBuf = if check_home {
        case_root.join("check-home/home")
    } else {
        case_root.join("home")
    };
    fs::create_dir_all(case_root.join("home").as_path()).expect("home folder exists");
    let materialized_input: Value = materialize(input, case_root.as_path());
    let argv: Vec<String> = string_list(&materialized_input["argv"]);
    if let Some(setup) = materialized_input["setup"].as_object()
        && let Some(files) = setup.get("driverHomeFiles").and_then(Value::as_object)
    {
        let driver_home: PathBuf = if check_home {
            case_root.join("check-home/home")
        } else {
            case_root.join("home")
        };
        for (relative, content) in files {
            let destination: PathBuf = driver_home.join(relative);
            if let Some(parent) = destination.parent() {
                fs::create_dir_all(parent).expect("setup parent folder");
            }
            fs::write(
                destination.as_path(),
                content.as_str().unwrap_or("").as_bytes(),
            )
            .expect("setup file is written");
        }
    }
    let scenario: Scenario = scenario_of(input);
    let package_root: PathBuf = tiny_package_root(case_root.as_path());
    let mut runner: RecordingRunner = RecordingRunner::new(
        case_root.clone(),
        guest_home_path,
        scenario,
    );
    let mut reporter: RecordingReporter = RecordingReporter {
        stdout_lines: Vec::new(),
        stderr_lines: Vec::new(),
    };
    let mut environment: BTreeMap<String, String> = BTreeMap::new();
    environment.insert(
        String::from("HOME"),
        case_root.join("home").to_string_lossy().into_owned(),
    );
    if check_home {
        environment.insert(
            String::from("CHECK_HOME"),
            case_root.join("check-home").to_string_lossy().into_owned(),
        );
    }
    if let Some(backend) = input["backend"].as_str() {
        environment.insert(String::from("MVM_BACKEND"), backend.to_owned());
    }
    let default_log_dir: String = materialize(
        &Value::String(String::from(
            "<case>/package/git-policy/cli/target/step-22-guest-logs",
        )),
        case_root.as_path(),
    )
    .as_str()
    .expect("default log dir")
    .to_owned();
    let config: Step22DriverConfig = Step22DriverConfig {
        default_name: String::from("zfs-step-22-measurements"),
        default_log_dir: default_log_dir.clone(),
        package_root,
        process_home: case_root.join("home").to_string_lossy().into_owned(),
        environment,
    };
    let outcome: Result<(), GuestScriptRefusal> =
        run_driver(argv.as_slice(), &config, &mut runner, &mut reporter);
    let actual_result: Value = match &outcome {
        Ok(()) => object_of(vec![("ok", Value::Bool(true))]),
        Err(error) => object_of(vec![
            ("ok", Value::Bool(false)),
            (
                "error",
                object_of(vec![
                    ("name", Value::String(error.name().to_owned())),
                    (
                        "message",
                        Value::String(normalize_text(error.message(), case_root.as_path())),
                    ),
                ]),
            ),
        ]),
    };
    assert_eq!(actual_result, expected["result"], "{name} result");
    assert_eq!(
        Value::Array(runner.calls.clone()),
        expected["calls"],
        "{name} calls"
    );
    let actual_stdout: String = if reporter.stdout_lines.is_empty() {
        String::new()
    } else {
        format!("{}\n", reporter.stdout_lines.join("\n"))
    };
    let actual_stderr: String = if reporter.stderr_lines.is_empty() {
        String::new()
    } else {
        format!("{}\n", reporter.stderr_lines.join("\n"))
    };
    assert_eq!(
        Value::String(actual_stdout),
        expected["stdout"],
        "{name} stdout"
    );
    assert_eq!(
        Value::String(actual_stderr),
        expected["stderr"],
        "{name} stderr"
    );
    let chosen: git_policy_cli_e2e::measure_guest_zfs_step_22::Step22Options =
        parse_driver_options(
            argv.as_slice(),
            "zfs-step-22-measurements",
            default_log_dir.as_str(),
        );
    let log_dir_path: PathBuf = PathBuf::from(chosen.log_dir.as_str());
    let actual_log_dir: Value = directory_value(
        log_dir_path.as_path(),
        case_root.as_path(),
        true,
        true,
        true,
    );
    assert_eq!(actual_log_dir, expected["logDir"], "{name} logDir");
    let host_shared_dir: PathBuf = if check_home {
        case_root
            .join("check-home/home")
            .join(".local/share/mvm/vms")
            .join(chosen.name.as_str())
            .join("shared")
    } else {
        case_root
            .join("home")
            .join(".local/share/mvm/vms")
            .join(chosen.name.as_str())
            .join("shared")
    };
    assert_eq!(
        directory_value(
            host_shared_dir.as_path(),
            case_root.as_path(),
            true,
            false,
            false,
        ),
        expected["hostSharedFiles"],
        "{name} hostSharedFiles"
    );
    assert_eq!(
        directory_value(
            case_root.join("machine-files").as_path(),
            case_root.as_path(),
            true,
            false,
            false,
        ),
        expected["machineFiles"],
        "{name} machineFiles"
    );
    if check_home {
        assert_eq!(
            check_home_value(case_root.join("check-home").as_path()),
            expected["checkHome"],
            "{name} checkHome"
        );
    }
}

#[test]
fn captured_constants_match_the_rust_module() {
    let document: Value = fixture("constants.json");
    assert_eq!(document["crateDirectory"], Value::String(CRATE_DIRECTORY.to_owned()));
    assert_eq!(document["pool"], Value::String(POOL.to_owned()));
    assert_eq!(document["fixtureRoot"], Value::String(FIXTURE_ROOT.to_owned()));
    assert_eq!(document["scanPool"], Value::String(SCAN_POOL.to_owned()));
    assert_eq!(document["scanCheckout"], Value::String(SCAN_CHECKOUT.to_owned()));
    assert_eq!(document["checkout"], Value::String(CHECKOUT.to_owned()));
    assert_eq!(document["openZfsSbin"], Value::String(OPEN_ZFS_SBIN.to_owned()));
    assert_eq!(document["openZfsPath"], Value::String(OPEN_ZFS_PATH.to_owned()));
    assert_eq!(
        document["openZfsPathWithCargo"],
        Value::String(OPEN_ZFS_PATH_WITH_CARGO.to_owned())
    );
    assert_eq!(document["guestVariable"], Value::String(GUEST_VARIABLE.to_owned()));
    assert_eq!(document["armLog"], Value::String(ARM_LOG.to_owned()));
    assert_eq!(document["holderScanLog"], Value::String(HOLDER_SCAN_LOG.to_owned()));
    assert_eq!(
        document["holderScanMeasurement"],
        Value::String(HOLDER_SCAN_MEASUREMENT.to_owned())
    );
    assert_eq!(
        document["expectedMarkers"],
        Value::Array(
            EXPECTED_MARKERS
                .iter()
                .map(|marker| return Value::String((*marker).to_owned()))
                .collect()
        )
    );
    assert_eq!(
        document["crateBuildTimeoutMilliseconds"].as_i64(),
        Some(CRATE_BUILD_TIMEOUT_MILLISECONDS)
    );
    assert_eq!(
        document["armTimeoutMilliseconds"].as_i64(),
        Some(ARM_TIMEOUT_MILLISECONDS)
    );
    assert_eq!(
        document["poolTimeoutMilliseconds"].as_i64(),
        Some(POOL_TIMEOUT_MILLISECONDS)
    );
    assert_eq!(
        document["finishMarginMilliseconds"].as_i64(),
        Some(FINISH_MARGIN_MILLISECONDS)
    );
    assert_eq!(
        document["longFinishMarginMilliseconds"].as_i64(),
        Some(LONG_FINISH_MARGIN_MILLISECONDS)
    );
}

#[test]
fn captured_host_shared_log_cases_match() {
    let document: Value = fixture("host_shared_log.json");
    let results: &Vec<Value> = document[0]["results"].as_array().expect("results list");
    let scratch: tempfile::TempDir = fresh_case("host-shared-log");
    let work: PathBuf = scratch.path().to_path_buf();
    for entry in results {
        let name: &str = entry["name"].as_str().expect("result name");
        match name {
            "sharedFile" => {
                assert_eq!(
                    entry["value"],
                    Value::String(shared_file("/a/home", "guest-a", "arm.log"))
                );
            }
            "sharedFile-trailing-slash" => {
                assert_eq!(
                    entry["value"],
                    Value::String(shared_file("/a/home/", "guest-a", "arm.log"))
                );
            }
            "sharedFile-dot-segments" => {
                assert_eq!(
                    entry["value"],
                    Value::String(shared_file("/a/./home/../home", "guest-a", "./arm.log"))
                );
            }
            "lastLineWithText-missing" => {
                let path: PathBuf = work.join("missing.log");
                assert_eq!(
                    entry["value"],
                    Value::String(last_line_with_text(path.to_string_lossy().as_ref()))
                );
            }
            "lastLineWithText-empty" => {
                let path: PathBuf = work.join("empty.log");
                fs::write(path.as_path(), b"").expect("empty file");
                assert_eq!(
                    entry["value"],
                    Value::String(last_line_with_text(path.to_string_lossy().as_ref()))
                );
            }
            "lastLineWithText-newlines-only" => {
                let path: PathBuf = work.join("newlines.log");
                fs::write(path.as_path(), b"\n\n").expect("newlines file");
                assert_eq!(
                    entry["value"],
                    Value::String(last_line_with_text(path.to_string_lossy().as_ref()))
                );
            }
            "lastLineWithText-trailing-newline" => {
                let path: PathBuf = work.join("trailing.log");
                fs::write(path.as_path(), b"one\ntwo\n").expect("trailing file");
                assert_eq!(
                    entry["value"],
                    Value::String(last_line_with_text(path.to_string_lossy().as_ref()))
                );
            }
            "lastLineWithText-no-trailing-newline" => {
                let path: PathBuf = work.join("no-trailing.log");
                fs::write(path.as_path(), b"one\ntwo").expect("no trailing file");
                assert_eq!(
                    entry["value"],
                    Value::String(last_line_with_text(path.to_string_lossy().as_ref()))
                );
            }
            "lastLineWithText-trimmed-lines" => {
                let path: PathBuf = work.join("trimmed.log");
                fs::write(path.as_path(), b"  first  \r\n\n  second \t\n  \n")
                    .expect("trimmed file");
                assert_eq!(
                    entry["value"],
                    Value::String(last_line_with_text(path.to_string_lossy().as_ref()))
                );
            }
            "pullSharedLog-existing" | "pullSharedLog-missing" => {
                let existing: bool = name == "pullSharedLog-existing";
                let home: PathBuf = work.join(format!("{name}-home"));
                let guest: &str = if existing { "guest-pull" } else { "guest-missing" };
                let file_name: &str = if existing { "pulled.log" } else { "missing.log" };
                if existing {
                    let shared_dir: PathBuf = home.join(".local/share/mvm/vms").join(guest).join("shared");
                    fs::create_dir_all(shared_dir.as_path()).expect("shared dir");
                    fs::write(shared_dir.join(file_name), b"line one\nDONE=0\n")
                        .expect("shared log");
                }
                let log_dir: PathBuf = work.join(format!("{name}-logs"));
                fs::create_dir_all(log_dir.as_path()).expect("log dir");
                let pulled: String = pull_shared_log(
                    home.to_string_lossy().as_ref(),
                    guest,
                    file_name,
                    log_dir.to_string_lossy().as_ref(),
                )
                .expect("pull succeeds");
                assert_eq!(Value::String(pulled), entry["value"], "{name} value");
                let copied: PathBuf = log_dir.join(file_name);
                let written: String = fs::read_to_string(copied.as_path()).expect("pulled file");
                assert_eq!(Value::String(written), entry["written"], "{name} written");
                let mode: u32 = fs::metadata(copied.as_path())
                    .expect("pulled metadata")
                    .permissions()
                    .mode()
                    & 0o777;
                assert_eq!(mode, entry["mode"].as_u64().expect("mode") as u32, "{name} mode");
            }
            "discardSharedLog-existing" | "discardSharedLog-missing" => {
                let home: PathBuf = work.join(format!("{name}-home"));
                let guest: &str = "guest-discard";
                let file_name: &str = "old.log";
                let shared_dir: PathBuf = home.join(".local/share/mvm/vms").join(guest).join("shared");
                fs::create_dir_all(shared_dir.as_path()).expect("shared dir");
                if name == "discardSharedLog-existing" {
                    fs::write(shared_dir.join(file_name), b"old\n").expect("old log");
                }
                discard_shared_log(
                    home.to_string_lossy().as_ref(),
                    guest,
                    file_name,
                )
                .expect("discard succeeds");
                assert_eq!(
                    Value::Bool(shared_dir.join(file_name).exists()),
                    entry["exists"],
                    "{name} exists"
                );
            }
            other => panic!("unknown host shared log result {other}"),
        }
    }
}

#[test]
fn captured_reader_cases_match() {
    let document: Value = fixture("readers.json");
    for case in document["cases"].as_array().expect("reader cases") {
        let name: String = case["name"].as_str().expect("case name").to_owned();
        let input: &Value = &case["input"];
        let expected: &Value = &case["expected"];
        let scratch: tempfile::TempDir = fresh_case(name.as_str());
        let case_root: PathBuf = scratch.path().to_path_buf();
        let materialized: Value = materialize(input, case_root.as_path());
        let backend_word: String = materialized["backendWord"].as_str().unwrap().to_owned();
        let guest: String = materialized["guest"].as_str().unwrap().to_owned();
        let file_name: String = materialized["file"].as_str().unwrap().to_owned();
        let host_log: String = materialized["hostLog"].as_str().unwrap().to_owned();
        let home: PathBuf = PathBuf::from(materialized["home"].as_str().unwrap());
        let log_dir: PathBuf = PathBuf::from(materialized["logDir"].as_str().unwrap());
        fs::create_dir_all(log_dir.as_path()).expect("log dir");
        let message: &[u8] = b"STEP22 the arm ran\nDONE=0\n";
        let backend: GuestBackend =
            resolve_guest_backend(Some(backend_word.as_str()), None).expect("known backend");
        let shared_path: PathBuf = if backend_word == "libvirt" {
            let shared_dir: PathBuf = home
                .join(".local/share/mvm/vms")
                .join(guest.as_str())
                .join("shared");
            fs::create_dir_all(shared_dir.as_path()).expect("shared dir");
            let path: PathBuf = shared_dir.join(file_name.as_str());
            fs::write(path.as_path(), message).expect("shared log");
            path
        } else {
            let machine_dir: PathBuf = case_root.join("machine-files");
            fs::create_dir_all(machine_dir.as_path()).expect("machine dir");
            let path: PathBuf = machine_dir.join(file_name.as_str());
            fs::write(path.as_path(), message).expect("machine log");
            path
        };
        let scenario: Scenario = Scenario::default();
        let mut runner: RecordingRunner = RecordingRunner::new(
            case_root.clone(),
            home.clone(),
            scenario,
        );
        let chosen: GuestChosen = GuestChosen {
            name: guest,
            log_dir: log_dir.to_string_lossy().into_owned(),
        };
        let readers = readers_of_one_run(home.to_string_lossy().as_ref(), &backend);
        let last_line: String = readers
            .last_line(&mut runner, &chosen, file_name.as_str())
            .expect("last line answers");
        let pulled: String = readers
            .pull(&mut runner, &chosen, file_name.as_str(), host_log.as_str())
            .expect("pull answers");
        readers
            .discard(&mut runner, &chosen, file_name.as_str())
            .expect("discard answers");
        assert_eq!(Value::String(last_line), expected["lastLine"], "{name} lastLine");
        assert_eq!(Value::String(pulled), expected["pulled"], "{name} pulled");
        assert_eq!(Value::Array(runner.calls.clone()), expected["calls"], "{name} calls");
        let pulled_path: PathBuf = log_dir.join(file_name.as_str());
        let pulled_value: Value = if pulled_path.exists() {
            Value::String(
                String::from_utf8_lossy(fs::read(pulled_path.as_path()).expect("pulled reads").as_slice())
                    .into_owned(),
            )
        } else {
            Value::Null
        };
        assert_eq!(pulled_value, expected["pulledFile"], "{name} pulledFile");
        let pull_step_log: PathBuf = log_dir.join(host_log.as_str());
        let pull_step_value: Value = if pull_step_log.exists() {
            Value::String(
                fs::read_to_string(pull_step_log.as_path()).expect("step log reads"),
            )
        } else {
            Value::Null
        };
        assert_eq!(pull_step_value, expected["pullStepLog"], "{name} pullStepLog");
        assert_eq!(
            Value::Bool(shared_path.exists()),
            expected["sharedFileExistsAfterDiscard"],
            "{name} sharedFileExistsAfterDiscard"
        );
    }
}

#[test]
fn captured_cli_cases_match_calls_files_lines_and_refusals() {
    let document: Value = fixture("cli_cases.json");
    for case in document["cases"].as_array().expect("cli cases") {
        run_cli_case(case);
    }
}

#[test]
fn arm_readers_select_the_host_share_or_the_guest_by_backend() {
    let libvirt: GuestBackend = resolve_guest_backend(Some("libvirt"), None).expect("libvirt");
    let ovh: GuestBackend = resolve_guest_backend(Some("ovh"), None).expect("ovh");
    assert!(matches!(
        readers_of_one_run("/home/a", &libvirt),
        git_policy_cli_e2e::measure_guest_zfs_step_22_detached_step::Step22LogReaders::HostShare { .. }
    ));
    assert!(matches!(
        readers_of_one_run("/home/a", &ovh),
        git_policy_cli_e2e::measure_guest_zfs_step_22_detached_step::Step22LogReaders::GuestAsking { .. }
    ));
}

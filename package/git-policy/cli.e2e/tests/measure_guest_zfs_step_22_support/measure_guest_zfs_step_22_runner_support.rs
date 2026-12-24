//! What:
//!  The state and helper methods of the inert recording runner.
//! Why:
//!  The trait implementation and caller tests share one recorded call list and fixture tree.

use super::fixture_support::{
    normalize_text,
    object_of,
};
use super::scenario_support::{
    LaunchSpec,
    Scenario,
};
use git_policy_cli_container_tests::guest_script_step_ending::GuestStepCommandRequest;
use serde_json::Value;
use std::collections::BTreeMap;
use std::fs;
use std::os::unix::fs::OpenOptionsExt;
use std::path::{
    Path,
    PathBuf,
};

/// The inert runner that records intended calls and materializes fixture files.
pub struct RecordingRunner {
    pub case_root: PathBuf,
    pub guest_home: PathBuf,
    pub scenario: Scenario,
    pub calls: Vec<Value>,
}

impl RecordingRunner {
    /// Build a runner for one materialized case.
    pub fn new(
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
    pub fn record(
        &mut self,
        program: &str,
        argument_words: &[String],
    ) {
        let mut normalized_args: Vec<Value> = Vec::new();
        for word in argument_words {
            normalized_args.push(Value::String(normalize_text(
                word,
                self.case_root.as_path(),
            )));
        }
        self.calls.push(object_of(vec![
            ("program", Value::String(program.to_owned())),
            ("args", Value::Array(normalized_args)),
        ]));
    }

    /// Create one empty step log with the captured owner-only mode.
    pub fn open_step_log(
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
    pub fn backend_kind_of(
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
        return self
            .scenario
            .launch
            .keys()
            .next()
            .cloned()
            .unwrap_or_default();
    }

    /// The guest name one `mvm` command names.
    pub fn guest_name_of(argument_words: &[String]) -> String {
        let verbs: [&str; 6] = ["list", "push", "exec", "create", "destroy", "pull"];
        for (at, word) in argument_words.iter().enumerate() {
            if verbs.contains(&word.as_str()) {
                return argument_words.get(at + 1).cloned().unwrap_or_default();
            }
        }
        return String::new();
    }

    /// The storage folder a detached launch writes its logs into.
    pub fn storage_folder_of(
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
    pub fn write_launch_output(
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
    pub fn machine_file_of(
        &self,
        guest_path: &str,
    ) -> PathBuf {
        let name: String = match Path::new(guest_path).file_name() {
            Some(found) => found.to_string_lossy().into_owned(),
            None => String::new(),
        };
        return self.case_root.join("machine-files").join(name);
    }
}

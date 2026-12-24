//! What:
//!  The inert recording runner's state and file helpers.
//! Why:
//!  The reference cases compare ordered calls,
//!  log files and guest-shared entries without starting Node,
//!  mvm or tar.

use super::check_guest_checkout_boot_fixture_support::{
    normalize_text,
    object_of,
};
use git_policy_cli_container_tests::guest_script_step_ending::GuestStepCommandRequest;
use serde_json::Value;
use std::collections::BTreeMap;
use std::fs;
use std::io::Write;
use std::os::unix::fs::{
    OpenOptionsExt,
    PermissionsExt,
};
use std::path::{
    Path,
    PathBuf,
};

/// The inert runner that records intended calls and materializes files.
pub struct RecordingRunner {
    /// The disposable case root.
    pub case_root: PathBuf,
    /// The case environment switches.
    pub environment: BTreeMap<String, String>,
    /// The recorded calls,
    /// already normalized.
    pub calls: Vec<Value>,
    /// The visible child's captured standard output.
    pub visible_stdout: String,
    /// The visible child's captured standard error.
    pub visible_stderr: String,
    /// How many recipe node calls were made.
    pub node_calls: usize,
}

impl RecordingRunner {
    /// Build a runner for one materialized case.
    pub fn new(
        case_root: PathBuf,
        environment: BTreeMap<String, String>,
    ) -> Self {
        return Self {
            case_root,
            environment,
            calls: Vec::new(),
            visible_stdout: String::new(),
            visible_stderr: String::new(),
            node_calls: 0,
        };
    }

    /// One environment switch,
    /// when set.
    pub fn env_value(
        &self,
        name: &str,
    ) -> Option<&str> {
        return self.environment.get(name).map(String::as_str);
    }

    /// Record one intended program call with normalized argument words.
    pub fn record(
        &mut self,
        program: &str,
        argument_words: &[String],
    ) {
        let normalized_args: Vec<Value> = argument_words
            .iter()
            .map(|word| {
                return Value::String(normalize_text(word.as_str(), self.case_root.as_path()));
            })
            .collect();
        self.calls.push(object_of(vec![
            ("program", Value::String(program.to_owned())),
            ("args", Value::Array(normalized_args)),
        ]));
    }

    /// The fake guest shared folder.
    pub fn shared_dir(&self) -> PathBuf {
        return self.case_root.join("guest-state/shared");
    }

    /// The fake boot-count file.
    pub fn boot_count_path(&self) -> PathBuf {
        return self.case_root.join("guest-state/boot-count");
    }

    /// Read the current boot count.
    pub fn boot_count(&self) -> u64 {
        let text: String = match fs::read_to_string(self.boot_count_path()) {
            Ok(found) => found,
            Err(_) => return 0,
        };
        return text.trim().parse::<u64>().unwrap_or(0);
    }

    /// Write the next boot count.
    pub fn set_boot_count(
        &self,
        count: u64,
    ) {
        let path: PathBuf = self.boot_count_path();
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).expect("guest state folder");
        }
        fs::write(path, count.to_string().as_bytes()).expect("boot count writes");
    }

    /// Make one directory for a recipe's `--log-dir`.
    pub fn ensure_log_dir(
        &self,
        path: &str,
    ) {
        let directory: PathBuf = PathBuf::from(path);
        let existed: bool = directory.exists();
        fs::create_dir_all(directory.as_path()).expect("log folder exists");
        if !existed {
            fs::set_permissions(directory.as_path(), fs::Permissions::from_mode(0o700))
                .expect("log folder mode");
        }
    }

    /// Create one step log with owner-only mode and optional content.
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
            file.write_all(text.as_bytes()).expect("step log writes");
        }
        fs::set_permissions(path.as_path(), fs::Permissions::from_mode(0o600))
            .expect("step log mode");
    }

    /// Write one shared-folder file with an explicit mode.
    pub fn write_shared(
        &self,
        name: &str,
        content: &[u8],
        mode: u32,
    ) {
        let folder: PathBuf = self.shared_dir();
        fs::create_dir_all(folder.as_path()).expect("shared folder exists");
        let path: PathBuf = folder.join(name);
        fs::write(path.as_path(), content).expect("shared file writes");
        fs::set_permissions(path.as_path(), fs::Permissions::from_mode(mode))
            .expect("shared file mode");
    }

    /// Copy one host file into the fake guest shared folder.
    pub fn copy_to_shared(
        &self,
        source: &Path,
    ) {
        let name: String = match source.file_name() {
            Some(found) => found.to_string_lossy().into_owned(),
            None => String::new(),
        };
        let bytes: Vec<u8> = fs::read(source).expect("push source reads");
        let mode: u32 = fs::metadata(source)
            .map(|metadata| return metadata.permissions().mode() & 0o777)
            .unwrap_or(0o600);
        self.write_shared(name.as_str(), bytes.as_slice(), mode);
    }

    /// Remove one shared-folder file,
    /// ignoring absence.
    pub fn remove_shared(
        &self,
        name: &str,
    ) {
        let _ = fs::remove_file(self.shared_dir().join(name));
    }

    /// Write the detached launcher's shared log.
    pub fn write_launch_log(
        &self,
        log: &str,
    ) {
        let content: String = self
            .env_value("CAPTURE_DETACHED_LOG")
            .unwrap_or("step19 detached log\nDONE=0\n")
            .to_owned();
        self.write_shared(log, content.as_bytes(), 0o644);
    }
}

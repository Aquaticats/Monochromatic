//! Shared fixture loading,
//! scratch folders and owned children for the process termination bound controls.

/// Import filesystem reads for fixtures and process records.
use std::fs;
/// Import executable mode checks for the node program.
use std::os::unix::fs::PermissionsExt;
/// Import owned path values for fixture and process files.
use std::path::{
    Path,
    PathBuf,
};
/// Import the temporary folder guard under the package target directory.
use tempfile::TempDir;

/// Import rustix process signals for ending an escaped child.
use rustix::process::{
    Pid,
    Signal,
    kill_process,
};
/// Import JSON values for fixture cases.
use serde_json::Value;
/// Import ordered environment maps for explicit child environments.
use std::collections::BTreeMap;
/// Import the system clock for bounded cleanup waits.
use std::time::{
    Duration,
    Instant,
};

/// Root folder of the committed process termination bound fixtures.
pub fn fixture_root() -> PathBuf {
    return Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("fixtures/assert-process-termination-bounds");
}

/// Read the committed fixture JSON.
pub fn load_fixture() -> Value {
    let path: PathBuf = fixture_root().join("cases.json");
    let text: String = fs::read_to_string(path.as_path()).expect("fixture is readable");
    return serde_json::from_str(text.as_str()).expect("fixture is JSON");
}

/// Find one named case in the fixture.
pub fn fixture_case<'fixture>(
    fixture: &'fixture Value,
    id: &str,
) -> &'fixture Value {
    let cases: &Vec<Value> = fixture["cases"].as_array().expect("fixture cases list");
    for case in cases {
        if case["id"].as_str() == Some(id) {
            return case;
        }
    }
    panic!("fixture case {id} is present");
}

/// Make one disposable folder under the package target directory.
pub fn scratch_dir(prefix: &str) -> TempDir {
    let base: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("target/assert-process-termination-bounds-tests");
    fs::create_dir_all(base.as_path()).expect("scratch base exists");
    return tempfile::Builder::new()
        .prefix(prefix)
        .tempdir_in(base.as_path())
        .expect("scratch folder is made");
}

/// Find the node executable on the search path.
pub fn node_program() -> PathBuf {
    let search_path: std::ffi::OsString =
        std::env::var_os("PATH").expect("the control environment names PATH");
    for directory in std::env::split_paths(search_path.as_os_str()) {
        let candidate: PathBuf = directory.join("node");
        if let Ok(metadata) = fs::metadata(candidate.as_path())
            && metadata.is_file()
            && metadata.permissions().mode() & 0o111 != 0
        {
            return candidate;
        }
    }
    panic!("node is executable on PATH");
}

/// Copy one fixture argument array.
pub fn fixture_args(case: &Value) -> Vec<String> {
    let entries: &Vec<Value> = case["args"].as_array().expect("args list");
    let mut arguments: Vec<String> = Vec::new();
    for entry in entries {
        arguments.push(entry.as_str().expect("argument text").to_owned());
    }
    return arguments;
}

/// Clone this process's environment and add one variable for a child.
pub fn inherited_environment_with(
    name: &str,
    value: &str,
) -> BTreeMap<String, String> {
    let mut environment: BTreeMap<String, String> = std::env::vars().collect();
    environment.insert(name.to_owned(), value.to_owned());
    return environment;
}

/// Read the process group number of one live process from `/proc`.
pub fn process_group_of(pid: u32) -> u32 {
    let path: String = format!("/proc/{pid}/stat");
    let text: String = fs::read_to_string(path.as_str()).expect("process stat is readable");
    let after_name: &str = match text.rfind(')') {
        Some(close) => text
            .get(close + 2..)
            .expect("stat holds fields after the name"),
        None => panic!("process stat holds a closing parenthesis"),
    };
    let fields: Vec<&str> = after_name.split(' ').collect();
    let group_field: &str = fields.get(2).expect("stat holds the process group field");
    return group_field
        .parse::<u32>()
        .expect("process group is a number");
}

/// Replace the node executable path in a refusal sentence with the fixture token.
pub fn normalize_node_message(
    program: &Path,
    message: &str,
) -> String {
    let program_text: String = program.to_string_lossy().into_owned();
    return message.replace(program_text.as_str(), "<node>");
}

/// A detached child that holds its command's output and is ended by this control.
pub struct EscapedChild {
    /// File the escaped child writes its process number to.
    pid_file: PathBuf,
    /// Whether this owner already ended the child.
    ended: bool,
}

impl EscapedChild {
    /// Own the escaped child named by one pid file.
    pub fn new(pid_file: PathBuf) -> EscapedChild {
        return EscapedChild {
            pid_file,
            ended: false,
        };
    }

    /// Read the escaped child's process number from its file.
    pub fn read_pid(&self) -> u32 {
        let text: String =
            fs::read_to_string(self.pid_file.as_path()).expect("escaped pid file is readable");
        return text.trim().parse::<u32>().expect("escaped pid is a number");
    }

    /// Whether one process number names a live non-zombie process.
    pub fn is_running(pid: u32) -> bool {
        let path: String = format!("/proc/{pid}/stat");
        let text: String = match fs::read_to_string(path.as_str()) {
            Ok(found) => found,
            Err(_error) => return false,
        };
        let after_name: &str = match text.rfind(')') {
            Some(close) => match text.get(close + 2..) {
                Some(rest) => rest,
                None => return false,
            },
            None => return false,
        };
        let state: &str = match after_name.split(' ').next() {
            Some(word) => word,
            None => return false,
        };
        return state != "Z";
    }

    /// End the escaped child and wait a bounded time for it to stop running.
    pub fn end(&mut self) {
        if self.ended {
            return;
        }
        self.ended = true;
        let text: String = match fs::read_to_string(self.pid_file.as_path()) {
            Ok(found) => found,
            Err(_error) => return,
        };
        let pid: u32 = match text.trim().parse::<u32>() {
            Ok(number) => number,
            Err(_error) => return,
        };
        if Self::is_running(pid) {
            let raw: i32 = match i32::try_from(pid) {
                Ok(value) => value,
                Err(_error) => return,
            };
            if let Some(process) = Pid::from_raw(raw) {
                let _sent: Result<(), rustix::io::Errno> = kill_process(process, Signal::KILL);
            }
        }
        let deadline: Instant = Instant::now() + Duration::from_secs(5);
        while Self::is_running(pid) && Instant::now() < deadline {
            std::thread::sleep(Duration::from_millis(10));
        }
    }
}

impl Drop for EscapedChild {
    fn drop(&mut self) {
        self.end();
    }
}

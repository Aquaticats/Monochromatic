//! Disposable case support for the settling-command CLI caller tests.
//!
//! Each case gets its own home,
//! runtime,
//! temporary folder and stand-in bin folder;
//! child environments are cleared before the fixed PATH and case variables are passed.

use monochromatic_starting_and_watching_programs::starting_programs_catching_signals_and_keeping_their_output::captured_child_run_to_its_end::output_of_within_bound;
use serde_json::Value;
use std::fs::{
    self,
    OpenOptions,
};
use std::io::Write;
use std::os::unix::fs::{
    OpenOptionsExt,
    PermissionsExt,
    symlink,
};
use std::path::{
    Path,
    PathBuf,
};
use std::process::{
    Command,
    Output,
};
use std::time::Duration;

/// One disposable CLI case folder and its stand-in links.
pub struct CliCase {
    /// The disposable directory,
    /// removed when the case ends.
    temp: tempfile::TempDir,
    /// The fixed PATH folder holding `node`,
    /// `mvm` and `tar`.
    bin: PathBuf,
}

impl CliCase {
    /// Create one fresh case folder with isolated subfolders and links.
    pub fn new(prefix: &str) -> CliCase {
        let base: PathBuf =
            Path::new(env!("CARGO_MANIFEST_DIR")).join("target/check-guest-settling-cli");
        fs::create_dir_all(base.as_path()).expect("the CLI case scratch root is made");
        let temp: tempfile::TempDir = tempfile::Builder::new()
            .prefix(prefix)
            .tempdir_in(base.as_path())
            .expect("the CLI case directory is made");
        for sub in ["home", "runtime", "tmp", "bin"] {
            let path: PathBuf = temp.path().join(sub);
            fs::create_dir_all(path.as_path()).expect("the case subfolder is made");
            fs::set_permissions(path.as_path(), fs::Permissions::from_mode(0o700))
                .expect("the case subfolder mode is set");
        }
        let bin: PathBuf = temp.path().join("bin");
        let target: PathBuf = PathBuf::from(env!("CARGO_BIN_EXE_check_guest_settling_stand_in"));
        for name in ["node", "mvm", "tar"] {
            symlink(target.as_path(), bin.join(name)).expect("the stand-in link is made");
        }
        return CliCase {
            temp,
            bin,
        };
    }

    /// The log folder this case names on its command line.
    pub fn log_dir(&self) -> PathBuf {
        return self.temp.path().join("logs");
    }

    /// Write the scripted stand-in answers.
    pub fn write_answers(
        &self,
        answers: &str,
    ) {
        let path: PathBuf = self.temp.path().join("answers.json");
        let mut file: fs::File = OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(true)
            .mode(0o600)
            .open(path.as_path())
            .expect("the answers file opens");
        file.write_all(answers.as_bytes())
            .expect("the answers file is written");
    }

    /// Run the CLI binary with isolated environment and bounded wait.
    pub fn run(
        &self,
        arguments: &[&str],
        environment: &[(&str, &str)],
    ) -> Output {
        let mut command: Command = Command::new(env!("CARGO_BIN_EXE_check_guest_settling"));
        command.args(arguments);
        command.current_dir(self.temp.path());
        command.env_clear();
        command.env("PATH", self.bin.as_os_str());
        command.env("HOME", self.temp.path().join("home"));
        command.env("XDG_RUNTIME_DIR", self.temp.path().join("runtime"));
        command.env("TMPDIR", self.temp.path().join("tmp"));
        command.env("LANG", "C");
        command.env("LC_ALL", "C");
        command.env("CHECK_GUEST_SETTLING_CASE", self.temp.path());
        for (name, value) in environment {
            command.env(name, value);
        }
        return output_of_within_bound(&mut command, Duration::from_secs(10))
            .expect("the CLI binary starts and ends inside its bound");
    }

    /// Read the recorded stand-in calls.
    pub fn calls(&self) -> Vec<Value> {
        let path: PathBuf = self.temp.path().join("calls.jsonl");
        let text: String = match fs::read_to_string(path.as_path()) {
            Ok(found) => found,
            Err(_) => return Vec::new(),
        };
        let mut calls: Vec<Value> = Vec::new();
        for line in text.split('\n') {
            if line.is_empty() {
                continue;
            }
            calls.push(serde_json::from_str::<Value>(line).expect("a call line is JSON"));
        }
        return calls;
    }
}

/// Convert one output's bytes to text for assertions.
pub fn output_text(bytes: &[u8]) -> String {
    return String::from_utf8_lossy(bytes).into_owned();
}

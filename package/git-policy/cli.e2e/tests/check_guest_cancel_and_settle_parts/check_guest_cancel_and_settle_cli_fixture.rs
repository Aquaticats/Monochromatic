//! What:
//!  One disposable fixture for spawning the real guest cancel-and-settle binary.
//! Why:
//!  CLI caller tests need a clean environment,
//!  a fixed inert stand-in PATH,
//!  and a disposable case folder whose calls and logs can be inspected.
use crate::support::{
    disposable_scratch,
    install_stand_ins,
    object_of,
    read_calls,
    write_answers,
};
use serde_json::Value;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{
    Path,
    PathBuf,
};
use std::process::{
    Command,
    Output,
};

/// One disposable CLI caller fixture with its own stand-in PATH and folders.
pub struct CliFixture {
    /// The unique scratch root owned by this fixture.
    _scratch: tempfile::TempDir,
    /// The disposable guest case folder shared by the driver and stand-ins.
    pub case_dir: PathBuf,
    /// The fixed PATH folder holding inert `node`,
    /// `mvm` and `tar` links.
    bin_dir: PathBuf,
    /// The disposable HOME folder.
    home_dir: PathBuf,
    /// The disposable runtime folder.
    runtime_dir: PathBuf,
    /// The disposable temporary folder.
    tmp_dir: PathBuf,
}

impl CliFixture {
    /// Create a fresh caller fixture with empty scripted answers.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const fixture = createFixture();
    /// ```
    pub fn new() -> CliFixture {
        // Make the scratch root, case folder, stand-in PATH and environment folders.
        let scratch: tempfile::TempDir = disposable_scratch();
        let root: &Path = scratch.path();
        let case_dir: PathBuf = root.join("case");
        let bin_dir: PathBuf = root.join("bin");
        let home_dir: PathBuf = root.join("home");
        let runtime_dir: PathBuf = root.join("runtime");
        let tmp_dir: PathBuf = root.join("tmp");
        for folder in [
            case_dir.as_path(),
            home_dir.as_path(),
            runtime_dir.as_path(),
            tmp_dir.as_path(),
        ] {
            fs::create_dir_all(folder).expect("fixture folder is created");
        }
        fs::set_permissions(case_dir.as_path(), fs::Permissions::from_mode(0o700))
            .expect("case folder mode is set");
        install_stand_ins(bin_dir.as_path());
        let fixture: CliFixture = CliFixture {
            _scratch: scratch,
            case_dir,
            bin_dir,
            home_dir,
            runtime_dir,
            tmp_dir,
        };
        fixture.write_answers(object_of(vec![
            ("node", Value::Array(Vec::new())),
            ("tar", Value::Array(Vec::new())),
            ("mvm", Value::Array(Vec::new())),
        ]));
        return fixture;
    }

    /// Replace this fixture's scripted stand-in answers.
    pub fn write_answers(
        &self,
        answers: Value,
    ) {
        // Write the answers into the case folder for the stand-ins to read.
        write_answers(self.case_dir.as_path(), &answers);
    }

    /// Run the real driver binary with a clean environment.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// spawnSync(driver, args, { env: cleanEnv });
    /// ```
    pub fn run(
        &self,
        args: &[String],
        extra_env: &[(&str, &str)],
    ) -> Output {
        // Build a clean child environment carrying only the fixture's folders and extra inputs.
        let mut command: Command =
            Command::new(env!("CARGO_BIN_EXE_check_guest_cancel_and_settle"));
        command.args(args);
        command.current_dir(self.case_dir.as_path());
        command.env_clear();
        command.env("PATH", self.bin_dir.as_path());
        command.env("HOME", self.home_dir.as_path());
        command.env("XDG_RUNTIME_DIR", self.runtime_dir.as_path());
        command.env("TMPDIR", self.tmp_dir.as_path());
        command.env("LANG", "C");
        command.env("LC_ALL", "C");
        command.env("GUEST_CANCEL_SETTLE_CASE", self.case_dir.as_path());
        for (name, value) in extra_env {
            command.env(name, value);
        }
        // Capture both streams and the exit status.
        return command.output().expect("driver binary starts");
    }

    /// The fixture's log folder path.
    pub fn log_dir(&self) -> PathBuf {
        // Keep driver logs under the disposable case folder.
        return self.case_dir.join("logs");
    }

    /// Read the stand-in calls recorded by this fixture.
    pub fn calls(&self) -> Vec<Value> {
        // Read and parse the fixture's calls file.
        return read_calls(self.case_dir.as_path());
    }
}

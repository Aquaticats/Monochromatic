//! What:
//!  The ProgramRunner implementation of the inert recording runner.
//! Why:
//!  Every step command the driver issues goes through this recorded boundary.

use super::runner_support::RecordingRunner;
use git_policy_cli_container_tests::guest_execution_program_runner::{
    GuestHostCommandOutcome,
    ProgramRunner,
};
use git_policy_cli_container_tests::guest_script_refusal::GuestScriptRefusal;
use git_policy_cli_container_tests::guest_script_step_ending::{
    GuestHostCommandRequest,
    GuestQuietCommandRequest,
    GuestStepCommandRequest,
};
use std::fs;
use std::os::unix::fs::{
    OpenOptionsExt,
    PermissionsExt,
};
use std::path::{
    Path,
    PathBuf,
};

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

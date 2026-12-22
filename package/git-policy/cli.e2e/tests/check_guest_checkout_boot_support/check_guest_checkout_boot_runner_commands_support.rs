//! What:
//!  The inert command bodies of the recording runner.
//! Why:
//!  The trait implementation only delegates so each file stays under the
//!  repository line bound.

use super::check_guest_checkout_boot_runner_support::RecordingRunner;
use super::check_guest_checkout_boot_scenario_support::BROAD_GUEST_OUTPUT;
use git_policy_cli_container_tests::guest_script_host_paths::basename_posix;
use git_policy_cli_container_tests::guest_script_refusal::GuestScriptRefusal;
use git_policy_cli_container_tests::guest_script_step_ending::{
    GuestQuietCommandRequest,
    GuestStepCommandRequest,
};
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;

/// Read one numeric environment switch with a default.
pub fn env_status(
    runner: &RecordingRunner,
    name: &str,
    default: i32,
) -> i32 {
    return runner
        .env_value(name)
        .and_then(|value| return value.parse::<i32>().ok())
        .unwrap_or(default);
}

/// Keep the words after the first `--`.
pub fn after_dash(words: &[String]) -> Vec<String> {
    return match words.iter().position(|word| return word == "--") {
        Some(at) => words[at + 1..].to_vec(),
        None => Vec::new(),
    };
}

fn word_after<'a>(
    words: &'a [String],
    name: &str,
) -> Option<&'a String> {
    let at: usize = words.iter().position(|word| return word == name)?;
    return words.get(at + 1);
}

impl RecordingRunner {
    /// Record and answer one logged step command.
    pub fn step_command(
        &mut self,
        request: &GuestStepCommandRequest,
    ) -> Result<i32, GuestScriptRefusal> {
        self.record(request.program.as_str(), request.argument_words.as_slice());
        if request.program == "tar" {
            let status: i32 = env_status(self, "CAPTURE_TAR_STATUS", 0);
            if status != 0 {
                self.open_step_log(request, Some("tar failed\n"));
                return Ok(status);
            }
            if let Some(path) = word_after(request.argument_words.as_slice(), "--file") {
                fs::write(Path::new(path.as_str()), b"inert snapshot archive\n")
                    .expect("tar archive writes");
                fs::set_permissions(Path::new(path.as_str()), fs::Permissions::from_mode(0o644))
                    .expect("tar archive mode");
            }
            self.open_step_log(request, None);
            return Ok(0);
        }
        if request.program != "mvm" {
            self.open_step_log(request, None);
            return Ok(0);
        }
        let verb: &str = request
            .argument_words
            .get(2)
            .map(String::as_str)
            .unwrap_or("");
        if verb == "push" {
            if let Some(from) = request.argument_words.get(4) {
                self.copy_to_shared(Path::new(from.as_str()));
            }
            self.open_step_log(request, None);
            return Ok(0);
        }
        if verb == "pull" {
            let source: String = request
                .argument_words
                .get(4)
                .map(|word| return basename_posix(word.as_str()))
                .unwrap_or_default();
            let destination: String = request
                .argument_words
                .get(5)
                .cloned()
                .unwrap_or_default();
            let shared: std::path::PathBuf = self.shared_dir().join(source.as_str());
            if !shared.exists() {
                self.open_step_log(request, Some("mvm pull failed\n"));
                return Ok(1);
            }
            let bytes: Vec<u8> = fs::read(shared.as_path()).expect("shared log reads");
            if let Some(parent) = Path::new(destination.as_str()).parent() {
                fs::create_dir_all(parent).expect("pull destination folder");
            }
            fs::write(Path::new(destination.as_str()), bytes).expect("pull writes");
            fs::set_permissions(
                Path::new(destination.as_str()),
                fs::Permissions::from_mode(0o600),
            )
            .expect("pull mode");
            self.open_step_log(request, None);
            return Ok(0);
        }
        if verb == "exec" {
            let tail: Vec<String> = after_dash(request.argument_words.as_slice());
            if tail.iter().any(|word| return word == "install")
                && tail.iter().any(|word| return word == "/mnt/shared")
            {
                let status: i32 = env_status(self, "CAPTURE_SHARED_FOLDER_STATUS", 0);
                if status != 0 {
                    let text: &str = self
                        .env_value("CAPTURE_SHARED_FOLDER_STDERR")
                        .unwrap_or("provider read failed\n");
                    self.open_step_log(request, Some(text));
                } else {
                    self.open_step_log(request, None);
                }
                return Ok(status);
            }
            if tail.len() == 1
                && tail[0].starts_with("test \"$(hostname)\" =")
                && tail[0].ends_with("sh -ec 'systemctl reboot'")
            {
                let next: u64 = self.boot_count().saturating_add(1);
                self.set_boot_count(next);
                self.open_step_log(request, None);
                return Ok(0);
            }
            let status: i32 = env_status(self, "CAPTURE_EXEC_STATUS", 0);
            if status != 0 {
                let text: &str = self
                    .env_value("CAPTURE_EXEC_STDERR")
                    .unwrap_or("mvm exec failed\n");
                self.open_step_log(request, Some(text));
                return Ok(status);
            }
            let output: &str = self
                .env_value("CAPTURE_GUEST_OUTPUT")
                .unwrap_or(BROAD_GUEST_OUTPUT);
            self.open_step_log(request, Some(output));
            return Ok(0);
        }
        self.open_step_log(request, None);
        return Ok(0);
    }

    /// Record and answer one quiet step command.
    pub fn quiet_command(
        &mut self,
        request: &GuestQuietCommandRequest,
    ) -> Result<i32, GuestScriptRefusal> {
        self.record(request.program.as_str(), request.argument_words.as_slice());
        if request.program != "mvm"
            || request.argument_words.get(2).map(String::as_str) != Some("exec")
        {
            return Ok(0);
        }
        let tail: Vec<String> = after_dash(request.argument_words.as_slice());
        if let Some(last) = tail.last()
            && last.ends_with(".launch.sh")
            && tail.iter().any(|word| return word == "sh")
        {
            let status: i32 = env_status(self, "CAPTURE_LAUNCH_STATUS", 0);
            if status != 0 {
                return Ok(status);
            }
            let base: String = basename_posix(last.as_str());
            let log: String = base
                .strip_suffix(".launch.sh")
                .unwrap_or(base.as_str())
                .to_owned();
            self.write_launch_log(log.as_str());
            return Ok(0);
        }
        if let Some(at) = tail.iter().position(|word| return word == "test")
            && tail.get(at + 1).map(String::as_str) == Some("-e")
            && let Some(path) = tail.get(at + 2)
        {
            let name: String = basename_posix(path.as_str());
            return Ok(if self.shared_dir().join(name).exists() {
                0
            } else {
                1
            });
        }
        if let Some(at) = tail.iter().position(|word| return word == "rm")
            && tail.get(at + 1).map(String::as_str) == Some("--force")
            && let Some(path) = tail.get(at + 2)
        {
            self.remove_shared(basename_posix(path.as_str()).as_str());
            return Ok(0);
        }
        return Ok(0);
    }

    /// Record and answer one visible recipe command.
    pub fn visible_command(
        &mut self,
        request: &GuestQuietCommandRequest,
    ) -> Result<i32, GuestScriptRefusal> {
        self.record(request.program.as_str(), request.argument_words.as_slice());
        if request.program != "node" {
            return Ok(0);
        }
        if let Some(folder) = word_after(request.argument_words.as_slice(), "--log-dir") {
            self.ensure_log_dir(folder.as_str());
        }
        let index: usize = self.node_calls;
        self.node_calls = self.node_calls.saturating_add(1);
        let status: i32 = match self.env_value("CAPTURE_NODE_STATUSES") {
            Some(list) => {
                let statuses: Vec<i32> = list
                    .split(',')
                    .filter_map(|word| return word.parse::<i32>().ok())
                    .collect();
                if statuses.is_empty() {
                    0
                } else {
                    statuses[index.min(statuses.len().saturating_sub(1))]
                }
            }
            None => env_status(self, "CAPTURE_NODE_STATUS", 0),
        };
        if status != 0 {
            self.visible_stderr.push_str("node recipe failed\n");
        }
        return Ok(status);
    }
}

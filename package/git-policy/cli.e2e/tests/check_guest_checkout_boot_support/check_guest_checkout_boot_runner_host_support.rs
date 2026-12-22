//! What:
//!  The inert host-query body of the recording runner.
//! Why:
//!  Boot,
//!  clone,
//!  module and tail queries replay the captured answers.

use super::check_guest_checkout_boot_runner_commands_support::{
    after_dash,
    env_status,
};
use super::check_guest_checkout_boot_runner_support::RecordingRunner;
use git_policy_cli_container_tests::guest_execution_program_runner::GuestHostCommandOutcome;
use git_policy_cli_container_tests::guest_script_host_paths::basename_posix;
use git_policy_cli_container_tests::guest_script_refusal::GuestScriptRefusal;
use git_policy_cli_container_tests::guest_script_step_ending::GuestHostCommandRequest;
use std::fs;

fn outcome(
    status: i32,
    stdout: &str,
    stderr: &str,
) -> GuestHostCommandOutcome {
    return GuestHostCommandOutcome {
        status,
        stdout: stdout.to_owned(),
        stderr: stderr.to_owned(),
        timed_out: false,
        problem: None,
    };
}

impl RecordingRunner {
    /// Record and answer one host query.
    pub fn host_command(
        &mut self,
        request: &GuestHostCommandRequest,
    ) -> Result<GuestHostCommandOutcome, GuestScriptRefusal> {
        self.record(request.program.as_str(), request.args.as_slice());
        if request.program != "mvm" {
            return Ok(outcome(0, "", ""));
        }
        let tail: Vec<String> = after_dash(request.args.as_slice());
        if tail.len() == 1 && tail[0].starts_with("test \"$(hostname)\" =") {
            let line: &str = tail[0].as_str();
            if line.ends_with("sh -ec 'cat /proc/sys/kernel/random/boot_id'") {
                let status: i32 = env_status(self, "CAPTURE_BOOT_QUERY_STATUS", 0);
                if status != 0 {
                    let text: &str = self
                        .env_value("CAPTURE_BOOT_QUERY_STDERR")
                        .unwrap_or("boot id query failed\n");
                    return Ok(outcome(status, "", text));
                }
                let id: String = format!(
                    "{:08}-0000-0000-0000-000000000000\n",
                    self.boot_count()
                );
                return Ok(outcome(0, id.as_str(), ""));
            }
            if line.ends_with("sh -ec 'systemctl reboot'") {
                let next: u64 = self.boot_count().saturating_add(1);
                self.set_boot_count(next);
                return Ok(outcome(0, "", ""));
            }
            if line.contains("step19-modules zfs-version=$(cat /sys/module/zfs/version") {
                let status: i32 = env_status(self, "CAPTURE_CLONE_QUERY_STATUS", 0);
                if status != 0 {
                    let text: &str = self
                        .env_value("CAPTURE_CLONE_QUERY_STDERR")
                        .unwrap_or("clone query failed\n");
                    return Ok(outcome(status, "", text));
                }
                let modules: String = String::from(
                    "step19-modules zfs-version=2.4.4 zfs-file=/lib/modules/6.8.0/updates/zfs.ko spl-file=/lib/modules/6.8.0/updates/spl.ko\n",
                );
                let stdout: String = if line.contains("zfs list -H -o name") {
                    format!("step19-clone=stands\n{modules}")
                } else {
                    modules
                };
                return Ok(outcome(0, stdout.as_str(), ""));
            }
        }
        if tail.first().map(String::as_str) == Some("tail")
            && tail.get(1).map(String::as_str) == Some("--lines=1")
        {
            if let Some(override_text) = self.env_value("CAPTURE_TAIL_OVERRIDE") {
                return Ok(outcome(0, override_text, ""));
            }
            if let Some(path) = tail.get(2) {
                let file: std::path::PathBuf = self
                    .shared_dir()
                    .join(basename_posix(path.as_str()));
                if !file.exists() {
                    return Ok(outcome(1, "", ""));
                }
                let text: String = fs::read_to_string(file.as_path()).expect("tail file reads");
                let mut lines: Vec<&str> = text.split('\n').collect();
                if lines.last() == Some(&"") {
                    lines.pop();
                }
                let last: String = match lines.last() {
                    Some(line) => format!("{line}\n"),
                    None => String::new(),
                };
                return Ok(outcome(0, last.as_str(), ""));
            }
        }
        return Ok(outcome(0, "", ""));
    }
}

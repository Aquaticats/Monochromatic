//! The inert planted guard host used by operation fixture replay.

/// Import the shared captured command outcome.
use git_policy_cli_container_tests::base_image_command_process::CommandOutcome;
/// Import the planted-evidence refusal type.
use git_policy_cli_mutation::planted_evidence_error::PlantedEvidenceError;
/// Import one control record.
use git_policy_cli_mutation::planted_evidence_record::PlantedControl;
/// Import the planted guard host trait.
use git_policy_cli_mutation::planted_guards_host::PlantedGuardHost;
/// Import sorted maps for container indexes and call records.
use std::collections::BTreeMap;
/// Import filesystem calls for recorded copies and planted sources.
use std::fs;
/// Import stream writing for console lines.
use std::io::Write;
/// Import path types.
use std::path::{
    Path,
    PathBuf,
};
/// Import JSON values for the recorded scenario.
use serde_json::Value;
/// Import recorded answer readers.
use crate::planted_controls_command_fixture::recorded_stream;

/// Container package prefix in a copy source.
const CONTAINER_PACKAGE_PREFIX: &str = "/work/package/git-policy/cli/";

/// Inert guard host over the recorded control scenario.
pub struct TestGuardHost<'state> {
    /// Recorded scenario.
    pub scenario: &'state Value,
    /// Complete control table.
    pub controls: &'state [PlantedControl],
    /// Next container index.
    pub next_container: &'state mut usize,
    /// Container identifier to control index.
    pub containers: &'state mut BTreeMap<String, usize>,
    /// Recorded Podman calls.
    pub calls: &'state mut Vec<Vec<String>>,
    /// Console output sink.
    pub stdout: &'state mut dyn Write,
}

/// Helpers for answering one recorded guard Podman call.
impl TestGuardHost<'_> {
    /// Answer one Podman call from the scenario and record it.
    fn answer_podman(
        &mut self,
        args: &[String],
        allow_failure: bool,
    ) -> Result<CommandOutcome, PlantedEvidenceError> {
        self.calls.push(args.to_vec());
        let action: &str = match args.first() {
            Some(word) => word.as_str(),
            None => "",
        };
        let mode: &str = self.scenario
            .get("controls")
            .and_then(Value::as_str)
            .unwrap_or_default();
        if action == "create" {
            if mode == "noticed-all" {
                let index: usize = *self.next_container;
                *self.next_container += 1;
                let identifier: String = format!("standin-{index}");
                self.containers.insert(identifier.clone(), index);
                return Ok(CommandOutcome {
                    status: Some(0),
                    signal: None,
                    stdout: format!("{identifier}\n"),
                    stderr: String::new(),
                });
            }
            if mode == "create-failure" {
                return self.answer_create_failure(allow_failure);
            }
        }
        if action == "cp" && args.len() >= 3 {
            self.answer_copy(args)?;
            return Ok(CommandOutcome {
                status: Some(0),
                signal: None,
                stdout: String::new(),
                stderr: String::new(),
            });
        }
        if action == "start" && args.len() >= 3 {
            let identifier: &str = args[2].as_str();
            let index: usize = match self.containers.get(identifier) {
                Some(found) => *found,
                None => 0,
            };
            let control: &PlantedControl = &self.controls[index];
            let stdout_text: String =
                format!("FAIL [ 0.001s] (1/1) planted {}\n", control.failing);
            return Ok(CommandOutcome {
                status: Some(100),
                signal: None,
                stdout: stdout_text,
                stderr: String::new(),
            });
        }
        if action == "rm" {
            if let Some(identifier) = args.last() {
                self.containers.remove(identifier.as_str());
            }
            return Ok(CommandOutcome {
                status: Some(0),
                signal: None,
                stdout: String::new(),
                stderr: String::new(),
            });
        }
        let stderr_text: String = format!("unexpected podman {action}\n");
        if !allow_failure {
            return Err(PlantedEvidenceError::verification(format!(
                "podman {action} failed (status 99, signal none). {stderr_text}"
            )));
        }
        return Ok(CommandOutcome {
            status: Some(99),
            signal: None,
            stdout: String::new(),
            stderr: stderr_text,
        });
    }

    /// Answer a recorded create refusal.
    fn answer_create_failure(
        &self,
        allow_failure: bool,
    ) -> Result<CommandOutcome, PlantedEvidenceError> {
        let configured: Option<&Value> = self.scenario.get("createFailure");
        let status: i32 = match configured {
            Some(found) => match found.get("status").and_then(Value::as_i64) {
                Some(value) => value as i32,
                None => 1,
            },
            None => 1,
        };
        let stdout: String = match configured {
            Some(found) => recorded_stream(found, "stdout"),
            None => String::new(),
        };
        let stderr: String = match configured {
            Some(found) => recorded_stream(found, "stderr"),
            None => String::from("container create refused\n"),
        };
        if !allow_failure && status != 0 {
            return Err(PlantedEvidenceError::verification(format!(
                "podman create failed (status {status}, signal none). {stderr}"
            )));
        }
        return Ok(CommandOutcome {
            status: Some(status),
            signal: None,
            stdout,
            stderr,
        });
    }

    /// Answer one recorded copy call,
    /// writing the fixture source on copy-out.
    fn answer_copy(
        &mut self,
        args: &[String],
    ) -> Result<(), PlantedEvidenceError> {
        let source: &str = args[1].as_str();
        let colon: usize = match source.find(':') {
            Some(found) => found,
            None => return Ok(()),
        };
        let identifier: &str = &source[..colon];
        let inside: &str = &source[colon + 1..];
        let index: usize = match self.containers.get(identifier) {
            Some(found) => *found,
            None => return Ok(()),
        };
        if !inside.starts_with(CONTAINER_PACKAGE_PREFIX) {
            return Ok(());
        }
        let control: &PlantedControl = &self.controls[index];
        let destination: PathBuf = PathBuf::from(args[2].as_str());
        if let Some(parent) = destination.parent()
            && let Err(error) = fs::create_dir_all(parent)
        {
            return Err(PlantedEvidenceError::from_io(&error));
        }
        let source_text: String =
            format!("// fixture source for {index}\n{}\n", control.from);
        if let Err(error) = fs::write(destination.as_path(), source_text.as_bytes()) {
            return Err(PlantedEvidenceError::from_io(&error));
        }
        return Ok(());
    }
}

/// Implement the guard host over the inert scenario.
impl PlantedGuardHost for TestGuardHost<'_> {
    /// Answer one guard Podman call.
    fn run_podman(
        &mut self,
        args: &[String],
        allow_failure: bool,
    ) -> Result<CommandOutcome, PlantedEvidenceError> {
        return self.answer_podman(args, allow_failure);
    }

    /// Read one host text file lossily as UTF-8.
    fn read_text(
        &mut self,
        path: &Path,
    ) -> Result<String, PlantedEvidenceError> {
        return match fs::read(path) {
            Ok(bytes) => Ok(String::from_utf8_lossy(bytes.as_slice()).into_owned()),
            Err(error) => Err(PlantedEvidenceError::from_io(&error)),
        };
    }

    /// Write one host text file.
    fn write_text(
        &mut self,
        path: &Path,
        text: &str,
    ) -> Result<(), PlantedEvidenceError> {
        return match fs::write(path, text.as_bytes()) {
            Ok(()) => Ok(()),
            Err(error) => Err(PlantedEvidenceError::from_io(&error)),
        };
    }

    /// Write one console line to the output sink.
    fn log_line(
        &mut self,
        line: &str,
    ) {
        let _written: std::io::Result<()> = writeln!(self.stdout, "{line}");
    }
}

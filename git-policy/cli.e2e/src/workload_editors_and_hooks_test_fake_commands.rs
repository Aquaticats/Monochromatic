//! What:
//!  Captured stand-in command behavior for the workload fake process.
//! Why:
//!  Real-Git queries,
//!  wrapper commits and work records follow the recorded inert Node stand-in behavior.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // inert Node stand-in command handling
//! ```

/// Import the parent fake state and process record.
/// What:
///     `FakeState` holds HEAD and commit mappings,
/// and `WorkloadFakeProcess` holds the configuration and root.
/// Why:
///     The behavior methods extend the fake process without adding another process boundary.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // methods of the inert stand-in
/// ```
use super::WorkloadFakeProcess;
/// Import the process outcome record.
/// What:
///     `ProcessOutcome` carries exit code,
///     signal,
///     streams and duration.
/// Why:
///     Every stand-in answer is a settled or held process outcome.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { exitCode, stdout, stderr }
/// ```
use crate::concurrent_report_ledger_model::ProcessOutcome;
/// Import the push record id builder.
/// What:
///     `push_record_id` computes the branch-suffixed push work item id.
/// Why:
///     The stand-in writes the same push record name as the captured Node stand-in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// pushRecordId({ branch, commit })
/// ```
use crate::concurrent_report_work_record::push_record_id;
/// Import the command specification.
/// What:
///     `ProcessSpec` carries executable,
///     arguments,
///     working directory and environment.
/// Why:
///     The behavior reads the arguments and environment of each start.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { command, args, cwd, env }
/// ```
use crate::concurrent_worker_process::ProcessSpec;
/// Import filesystem operations for work records.
/// What:
///     `std::fs` creates record folders and writes record text.
/// Why:
///     The push wait observes the durable record file on disk.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdirSync, writeFileSync } from 'node:fs';
/// ```
use std::{
    fs,
    path::PathBuf,
};
/// What:
/// `OID_PREFIX` is a forty-character all-`a` object id prefix the fake Git answers name commits with.
/// Why:
/// tampering and seed commands answer with a fixed object id the captured expectations can compare.
const OID_PREFIX: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";

/// What:
///  Warning stderr line the configured hooks stand-in prints.
/// Why:
///  The captured hooks-config expectations require the external-hooks warning event.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// '{"schemaVersion":1,"sequence":0,"type":"configuration-warning","code":"external-hooks-unsupported"}\n'
/// ```
const HOOK_WARNING_LINE: &str = "{\"schemaVersion\":1,\"sequence\":0,\"type\":\"configuration-warning\",\"code\":\"external-hooks-unsupported\"}\n";

/// What:
///  This `impl` block gives `WorkloadFakeProcess` its command answers:
///  it answers each real-Git query with the captured outcome and each wrapper commit with the
///  captured refusal or exit.
/// Why:
///  the editor and hook scenarios run against these inert answers instead of a real repository.
impl WorkloadFakeProcess {
    ///  Answer one real-Git command with the captured outcomes.
    /// Why:
    ///  Seed blob reads,
    ///  head reads,
    ///  token logs and tampering commands are all inert answers.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// if (args === ['rev-parse', 'HEAD:a.txt']) ...
    /// ```
    pub(super) fn real_git_outcome(
        &self,
        spec: &ProcessSpec,
    ) -> ProcessOutcome {
        let words: Vec<&str> = spec.args.iter().map(String::as_str).collect();
        let mut exit_code: f64 = 0.0;
        let mut stdout: String = String::new();
        let mut stderr: String = String::new();
        if words.as_slice() == ["rev-parse", "HEAD:a.txt"] {
            if self.config.fail_seed_rev_parse == Some(true) {
                exit_code = 1.0;
                stderr = String::from("seed head failed\n");
                stdout = String::from("partial");
            } else {
                stdout = format!("{}\n", self.config.seed_blob);
            }
        } else if words.as_slice() == ["rev-parse", "HEAD"] {
            let state = self.state.lock().expect("the state lock is healthy");
            stdout = format!("{}\n", state.head);
        } else if words.first() == Some(&"log") {
            let token = words
                .iter()
                .find(|word| return word.starts_with("--grep=["))
                .map(|word| return &word["--grep=[".len()..word.len().saturating_sub(1)]);
            let state = self.state.lock().expect("the state lock is healthy");
            if let Some(found) = token
                && let Some(oid) = state.commits.get(found)
            {
                stdout = format!("{oid}\n");
            }
        } else if matches!(words.first(), Some(&"commit") | Some(&"update-index")) {
        } else {
            exit_code = 1.0;
            stderr = format!("unknown realgit {}\n", words.join(" "));
        }
        return ProcessOutcome {
            exit_code,
            signal: None,
            stdout,
            stderr,
            duration_ms: 0.0,
        };
    }

    /// What:
    ///  Write the push work record of one successful commit.
    /// Why:
    ///  The push wait and settlement reads observe this durable file.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// writeFileSync(join(work, 'done', 'push-' + oid + suffix), '{}\n');
    /// ```
    fn write_push_record(
        &self,
        oid: &str,
    ) {
        let name: String = push_record_id(self.branch.as_str(), oid);
        let directory: PathBuf = self
            .root
            .join("repo")
            .join(".git")
            .join("monochromatic-git-policy-cli")
            .join("work")
            .join("done");
        let _created = fs::create_dir_all(&directory);
        let _written = fs::write(directory.join(name), "{}\n");
    }

    /// What:
    ///  Answer one wrapper commit or status command.
    /// Why:
    ///  Commits advance the fake history,
    ///  may fail,
    ///  warn,
    ///  write push records and hold.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// if (failCommitOnLabel === label) fail(...);
    /// ```
    pub(super) fn wrapper_outcome_or_hold(
        &self,
        spec: &ProcessSpec,
    ) -> (ProcessOutcome, bool) {
        let words: Vec<&str> = spec.args.iter().map(String::as_str).collect();
        if words.first() == Some(&"status") {
            return (
                ProcessOutcome {
                    exit_code: 0.0,
                    signal: None,
                    stdout: String::new(),
                    stderr: String::new(),
                    duration_ms: 0.0,
                },
                false,
            );
        }
        let message: &str = words
            .windows(2)
            .find(|pair| return pair[0] == "--message")
            .map(|pair| return pair[1])
            .unwrap_or("");
        let token: &str = match message.split_once('[') {
            Some((_, rest)) => rest.split_once(']').map(|pair| return pair.0).unwrap_or(""),
            None => "",
        };
        let label: &str = token.strip_prefix("E2E-TOKEN-").unwrap_or(token);
        if self.config.fail_commit_on_label.as_deref() == Some(label)
            || self.config.fail_all_commits == Some(true)
        {
            return (
                ProcessOutcome {
                    exit_code: f64::from(self.config.fail_exit_code.unwrap_or(1)),
                    signal: None,
                    stdout: self.config.fail_stdout.clone().unwrap_or_default(),
                    stderr: self.config.fail_stderr.clone().unwrap_or_default(),
                    duration_ms: 0.0,
                },
                false,
            );
        }
        let oid: String = {
            let mut state = self.state.lock().expect("the state lock is healthy");
            state.counter += 1;
            let created: String = format!("{OID_PREFIX}{:04x}", state.counter);
            state.head = created.clone();
            state.commits.insert(token.to_owned(), created.clone());
            created
        };
        if self.config.writes_push_record {
            self.write_push_record(oid.as_str());
        }
        let stderr: String = if self.config.warn_hooks {
            HOOK_WARNING_LINE.to_owned()
        } else {
            String::new()
        };
        let hold: bool = self.config.hold_on_label.as_deref() == Some(label);
        return (
            ProcessOutcome {
                exit_code: 0.0,
                signal: None,
                stdout: String::new(),
                stderr,
                duration_ms: 0.0,
            },
            hold,
        );
    }
}

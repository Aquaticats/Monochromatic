//! What:
//! Refuses `podman system migrate` and `podman system reset` for an agent while any container runs,
//! asking the real podman which containers run first.
//! Why:
//! Both commands stop every running container of the account,
//! and on 2026-12-17 an agent's `podman system migrate` sent stop signals into another agent's container
//! (`doc/troubleshooting/podman-cannot-see-a-zfs-worktree-mounted-after-its-pause-process-started.md`).
//! The refusal happens before the real command runs and names why.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function refusalForSystemCommand(words: string[], scanned: ScannedCommand, real: string, agent: boolean): string | undefined
//! ```

/// Import the borrowed operating-system text type.
use std::ffi::OsStr;
/// Import the borrowed path type.
use std::path::Path;
/// Import the span-of-time type for the podman `ps` question.
use std::time::Duration;

/// Import the bounded program runner.
use crate::bounded_program::{
    RunAnswer,
    output_of,
};
/// Import the scan types.
use crate::podman_words::{
    CommandKind,
    ScannedCommand,
};

/// The longest the `podman ps --quiet` question may take before it is killed.
/// Why:
/// A bound is needed so nothing waits without end;
/// one `podman ps --quiet` answers in well under this on a loaded computer,
/// and the refusal only needs to tell
/// zero containers from some.
const LIST_LIMIT: Duration = Duration::from_secs(120);

/// The command words for a system command as a person would type them after `podman`.
fn command_name(kind: CommandKind) -> &'static str {
    return match kind {
        CommandKind::SystemMigrate => "system migrate",
        CommandKind::SystemReset => "system reset",
        _ => "system",
    };
}

/// What:
/// `pub fn refusal_for_system_command(...) -> Result<Option<String>, String>` answers one refusal line when an agent
/// ran one of the two account-wide system commands while a container runs,
/// and `None` when the command may go on.
/// Why:
/// The global options before the command are handed to the same real podman for the `ps` question,
/// so `--root`,
/// `--runroot` and `--url` reach the same container store the system command would act on.
pub fn refusal_for_system_command(
    words: &[&str],
    scanned: &ScannedCommand,
    real: &Path,
    agent: bool,
) -> Result<Option<String>, String> {
    if !agent
        || !matches!(
            scanned.kind,
            CommandKind::SystemMigrate | CommandKind::SystemReset
        )
    {
        return Ok(None);
    }
    let mut query_words: Vec<String> = Vec::new();
    for (index, word) in words.iter().enumerate().take(scanned.options_start) {
        if !scanned.command_word_indices.contains(&index) {
            query_words.push((*word).to_string());
        }
    }
    query_words.push("ps".to_string());
    query_words.push("--quiet".to_string());
    let mut arguments: Vec<&OsStr> = Vec::new();
    for word in &query_words {
        arguments.push(OsStr::new(word));
    }
    let answer: RunAnswer = output_of(real, &arguments, LIST_LIMIT)?;
    if answer.status != Some(0) {
        let stderr: String = String::from_utf8_lossy(&answer.stderr).trim().to_string();
        return Err(format!(
            "podman ps --quiet ended with status {:?}: {}",
            answer.status, stderr
        ));
    }
    let running: usize = String::from_utf8_lossy(&answer.stdout)
        .lines()
        .filter(|line| return !line.trim().is_empty())
        .count();
    if running == 0 {
        return Ok(None);
    }
    let name: &str = command_name(scanned.kind);
    return Ok(Some(format!(
        "refused podman {name} for an agent while {running} container(s) run; it would stop every running container of this account"
    )));
}

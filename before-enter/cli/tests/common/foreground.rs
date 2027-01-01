//! A foreground command can create a file before it finishes.
//! Observe its prompt marker first,
//! then check its effect.
//! Keep timings local to the input that triggered the wait and never log the input itself.

use super::{
    PROMPT_READY,
    SHELL_RESPONSE_LIMIT,
    Session,
    find_bytes,
};
use before_enter::answering_the_shell_and_the_person::hook_text_for_each_shell::hook_text;
use before_enter::reading_shell_text::shell_names::Shell;
use std::path::Path;
use std::time::{
    Duration,
    Instant,
};

/// Suffix of the question's terminal cleanup in asking_on_the_terminal.rs.
const CLEANUP: &[u8] = b"\x1b[J\x1b8\x1b[?7h\x1b[?25h";

/// Only a test's copy of the hook prints this,
/// after saving the pipeline status.
const RECEIVED: &str = "\x1b]99;reply\x07";

/// Times when the driver observed events,
/// measured from just before writing input.
/// A single PTY chunk can contain several events with the same timestamp.
#[derive(Debug, Default)]
pub struct Progress {
    pub input_written: Option<Duration>,
    pub terminal_cleanup: Option<Duration>,
    pub hook_received: Option<Duration>,
    pub prompt_ready: Option<Duration>,
    pub file_checked: Option<Duration>,
}

impl Progress {
    /// A marker may straddle reads.
    /// Only search new bytes and an overlap for that marker.
    fn observe(
        &mut self,
        fresh: &[u8],
        previous_len: usize,
        elapsed: Duration,
    ) {
        for (marker, observed) in [
            (CLEANUP, &mut self.terminal_cleanup),
            (RECEIVED.as_bytes(), &mut self.hook_received),
            (PROMPT_READY.as_bytes(), &mut self.prompt_ready),
        ] {
            let from = previous_len.saturating_sub(marker.len() - 1);
            if observed.is_none() && find_bytes(&fresh[from..], marker).is_some() {
                *observed = Some(elapsed);
            }
        }
    }
}

impl Session {
    /// Mark receipt in the hook the program generates for this test alone.
    /// Keep the saved status intact and the marker out of the answer pipe.
    pub fn start_observed(
        shell: Shell,
        rules: &[(&str, &str)],
        extra_lines: &[String],
    ) -> Self {
        let hook = hook_text(shell);
        let saved = match shell {
            Shell::Bash => r#"  mapfile -t lines <<< "$out""#,
            Shell::Zsh => r#"  lines=("${(@f)out}")"#,
            Shell::Fish => "  set -l code $pipestatus[2]",
            Shell::Pwsh => "      $reply = __before_enter_run_checker $text $cursor $early_keys",
        };
        assert_eq!(hook.matches(saved).count(), 1, "locate {shell:?} reply");
        let marker = match shell {
            Shell::Pwsh => {
                format!("{saved}\n      [Console]::Error.Write(\"$([char]27)]99;reply$([char]7)\")")
            }
            _ => format!("{saved}\n  printf '{RECEIVED}' >&2"),
        };
        let marked = hook.replace(saved, &marker);
        return Self::start_with_hook(shell, rules, extra_lines, Some(&marked), |_| {});
    }

    /// Submit a new command,
    /// including one typed after dropping a held line.
    pub fn type_line_until_file(
        &mut self,
        line: &str,
        path: &Path,
    ) -> Result<Progress, String> {
        return self.submit(&format!("{line}\r"), Some(path), SHELL_RESPONSE_LIMIT);
    }

    /// The same with a bound of its own,
    /// for the test whose command never finishes.
    pub fn type_line_until_file_within(
        &mut self,
        line: &str,
        path: &Path,
        limit: Duration,
    ) -> Result<Progress, String> {
        return self.submit(&format!("{line}\r"), Some(path), limit);
    }

    /// Only the final key that runs a command can cause a fresh prompt.
    pub fn answer_until_file(
        &mut self,
        key: &str,
        path: &Path,
    ) -> Result<Progress, String> {
        self.wait_for_question();
        return self.submit(key, Some(path), SHELL_RESPONSE_LIMIT);
    }

    /// Drop and edit return to the line editor without completing a command.
    /// Wait for the observed hook to receive the reply before typing more input.
    pub fn answer_at_editor(
        &mut self,
        key: &str,
    ) -> Result<Progress, String> {
        self.wait_for_question();
        return self.submit(key, None, SHELL_RESPONSE_LIMIT);
    }

    /// A missing file after completion and a shell that never finished need different evidence.
    fn submit(
        &mut self,
        input: &str,
        file: Option<&Path>,
        limit: Duration,
    ) -> Result<Progress, String> {
        let mut events = Progress::default();
        let offset = self.raw.len();
        self.answered_until = offset;
        let start = Instant::now();
        if let Err(error) = self.write_input(input) {
            return Err(self.failure(
                &format!("input write failed: {error}"),
                file,
                start,
                &events,
            ));
        }
        events.input_written = Some(start.elapsed());
        let problem = loop {
            let previous_len = self.raw.len() - offset;
            let remaining = limit.saturating_sub(start.elapsed());
            if remaining.is_zero() || !self.poll_once(remaining) {
                if self.reader_stopped.is_some() {
                    break String::from("terminal reader stopped before completion");
                }
                break match file {
                    Some(_) => String::from("timed out waiting for a fresh prompt"),
                    None => String::from("timed out waiting for the hook to receive the answer"),
                };
            }
            events.observe(&self.raw[offset..], previous_len, start.elapsed());
            if let Some(expected) = file {
                if events.prompt_ready.is_none() {
                    continue;
                }
                let found = expected.try_exists();
                events.file_checked = Some(start.elapsed());
                match found {
                    Ok(true) => return Ok(events),
                    Ok(false) => {
                        break String::from("command completed but the expected file is missing");
                    }
                    Err(error) => {
                        break format!("command completed but the file check failed: {error}");
                    }
                }
            } else if events.hook_received.is_some() {
                return Ok(events);
            }
        };
        return Err(self.failure(&problem, file, start, &events));
    }

    /// Report only the event times and the expected effect,
    /// without the submitted text.
    fn failure(
        &mut self,
        problem: &str,
        file: Option<&Path>,
        start: Instant,
        events: &Progress,
    ) -> String {
        let child = match self.child.as_mut().map(|child| return child.try_wait()) {
            Some(Ok(Some(status))) => format!("exited ({status:?})"),
            Some(Ok(None)) => String::from("running"),
            Some(Err(error)) => format!("status unavailable ({error})"),
            None => String::from("stopped"),
        };
        let reader = self.reader_stopped.as_deref().unwrap_or("connected");
        let name = file.and_then(Path::file_name);
        return format!(
            "{:?}: {problem}. Expected file {name:?}. Elapsed {:?}. Shell {child}. PTY reader {reader}. {events:?}",
            self.shell,
            start.elapsed()
        );
    }
}

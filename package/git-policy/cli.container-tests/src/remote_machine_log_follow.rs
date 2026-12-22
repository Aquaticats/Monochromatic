//! Reading complete log pages and waiting for a detached script's status line.

use crate::guest_options_backend::GuestBackend;
use crate::guest_options_bounds::HOST_COMMAND_TIMEOUT_MS;
use crate::guest_options_guest_facts::GuestFacts;
use crate::guest_script_script_text::{
    DoneStatus, done_status_of, ended_line_holds,
};
use crate::remote_machine_error::RentedMachineError;
use crate::remote_machine_log_pages::tail_line_of;
use crate::remote_machine_program_runner::RemoteMachineProgramRunner;
use crate::rented_options_not_run_controls::{
    CONTROL_NOT_RUN_MARK, not_run_control_lines_from_lines_of,
};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

/// How long the follower waits between two asks,
/// in milliseconds.
pub const FOLLOW_INTERVAL_MS: i64 = 2_000;

/// Whether a page ended the script and the status it named.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum PageEnd {
    NotFound,
    Ended(String),
}

/// One page of a log as a follower reads it.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LogPage {
    pub text: String,
    pub lines: u64,
    pub ended: PageEnd,
}

/// Read the whole lines of one page,
/// its status line and printable text.
pub fn log_page_of(chunk: &str) -> LogPage {
    let Some(end) = chunk.rfind('\n') else {
        return LogPage {
            text: String::new(),
            lines: 0,
            ended: PageEnd::NotFound,
        };
    };
    let complete: &str = &chunk[..=end];
    let mut lines: Vec<&str> = complete.split('\n').collect();
    lines.pop();
    let status_at: Option<usize> = lines
        .iter()
        .position(|line| return ended_line_holds(line));
    let Some(status_index) = status_at else {
        return LogPage {
            text: complete.to_owned(),
            lines: lines.len() as u64,
            ended: PageEnd::NotFound,
        };
    };
    let status_line: &str = lines.get(status_index).copied().unwrap_or("");
    match done_status_of(status_line) {
        DoneStatus::WithoutStatus => {
            return LogPage {
                text: complete.to_owned(),
                lines: lines.len() as u64,
                ended: PageEnd::NotFound,
            };
        }
        DoneStatus::Ended(status) => {
            let printable: &[&str] = &lines[..status_index];
            let text: String = if printable.is_empty() {
                String::new()
            } else {
                format!("{}\n", printable.join("\n"))
            };
            return LogPage {
                text,
                lines: (printable.len() + 1) as u64,
                ended: PageEnd::Ended(status),
            };
        }
    }
}

/// Follow one log with injected page reader,
/// clock and wait.
pub fn follow_guest_log_with(
    log: &str,
    finish_timeout_milliseconds: i64,
    write: &mut dyn FnMut(&str),
    summarize_not_run_controls: bool,
    read_page: &mut dyn FnMut(u64) -> String,
    now: &mut dyn FnMut() -> i64,
    wait: &mut dyn FnMut(i64),
) -> Result<i32, RentedMachineError> {
    let deadline: i64 = now().saturating_add(finish_timeout_milliseconds);
    let mut from_line: u64 = 1;
    let mut not_run_lines: Vec<String> = Vec::new();
    loop {
        if now() >= deadline {
            return Err(RentedMachineError::new(format!(
                "{log}: the action wrote no status line inside the bound this call gave it, so this call stopped following it and the machine keeps it; read {log} in the machine's shared folder, or delete the machine"
            )));
        }
        let chunk: String = read_page(from_line);
        let page: LogPage = log_page_of(chunk.as_str());
        let mut collected: Vec<String> = not_run_lines.clone();
        if summarize_not_run_controls {
            for line in page.text.split('\n') {
                if line.contains(CONTROL_NOT_RUN_MARK) {
                    collected.push(line.to_owned());
                }
            }
        }
        if !page.text.is_empty() {
            write(page.text.as_str());
        }
        match page.ended {
            PageEnd::Ended(status) => {
                if summarize_not_run_controls {
                    let summary: Vec<String> =
                        not_run_control_lines_from_lines_of(collected.as_slice());
                    if !summary.is_empty() {
                        write(format!("{}\n", summary.join("\n")).as_str());
                    }
                }
                let number: i32 = status.parse::<i32>().unwrap_or(1);
                return Ok(number);
            }
            PageEnd::NotFound => {
                wait(FOLLOW_INTERVAL_MS);
                from_line = from_line.saturating_add(page.lines);
                not_run_lines = collected;
            }
        }
    }
}

/// Follow one log using the injected program runner for page reads.
pub fn follow_guest_log<R: RemoteMachineProgramRunner>(
    runner: &mut R,
    chosen: &GuestFacts,
    log: &str,
    finish_timeout_milliseconds: i64,
    write: &mut dyn FnMut(&str),
    backend: &GuestBackend,
    summarize_not_run_controls: bool,
) -> Result<i32, RentedMachineError> {
    let log_path: String = format!("{}/{log}", backend.guest_shared_folder);
    let mut read_page = |from_line: u64| -> String {
        let mut args: Vec<String> = backend.mvm_argument_words.clone();
        args.push(String::from("exec"));
        args.push(chosen.name.clone());
        args.push(String::from("--"));
        args.push(tail_line_of(log_path.as_str(), from_line));
        let outcome = runner.run_command("mvm", args.as_slice(), HOST_COMMAND_TIMEOUT_MS);
        return outcome.stdout;
    };
    let mut now = || -> i64 {
        return match SystemTime::now().duration_since(UNIX_EPOCH) {
            Ok(elapsed) => i64::try_from(elapsed.as_millis()).unwrap_or(i64::MAX),
            Err(_) => 0,
        };
    };
    let mut wait = |milliseconds: i64| {
        std::thread::sleep(Duration::from_millis(
            u64::try_from(milliseconds.max(0)).unwrap_or(0),
        ));
    };
    return follow_guest_log_with(
        log,
        finish_timeout_milliseconds,
        write,
        summarize_not_run_controls,
        &mut read_page,
        &mut now,
        &mut wait,
    );
}

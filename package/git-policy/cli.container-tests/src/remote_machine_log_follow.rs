//! Reading complete log pages and waiting for a detached script's status line.

/// Import the guest backend record that spells the log commands.
use git_policy_rented_try::guest_options_backend::GuestBackend;
/// Import the host command bound each page read and log pull runs under.
use crate::guest_options_bounds::HOST_COMMAND_TIMEOUT_MS;
/// Import the guest facts record naming the guest that a log follower watches.
use crate::guest_options_guest_facts::GuestFacts;
/// Import the two-look missing-machine check and the sentence a wait ends with.
use crate::guest_script_machine_gone::{
    MachineAnswer,
    ask_machine_twice,
    machine_command_no_machine_words,
    machine_gone_sentence,
};
/// Import the `DONE=` status reader and the ended-line predicate that decide whether a page ended the script.
use git_policy_rented_try::guest_script_script_text::{
    DoneStatus,
    done_status_of,
    ended_line_holds,
};
/// Import the rented machine refusal type the follower answers when a log cannot be read.
use crate::remote_machine_error::RentedMachineError;
/// Import the helper that reads the last line of a page's text.
use crate::remote_machine_log_pages::{
    FOLLOW_PAGE_BYTES,
    tail_line_of,
};
/// Import the injectable program runner trait the log commands run through.
use git_policy_rented_try::remote_machine_program_runner::RemoteMachineProgramRunner;
/// Import the not-run marker and its line sorter that the follower keeps out of summary lines.
use crate::rented_options_not_run_controls::{
    CONTROL_NOT_RUN_MARK,
    not_run_control_lines_from_lines_of,
};
/// Import the clock pieces:
/// the follower compares the current time against the epoch to bound its wait.
use std::time::{
    Duration,
    SystemTime,
    UNIX_EPOCH,
};

/// How long the follower waits between two asks,
/// in milliseconds.
pub const FOLLOW_INTERVAL_MS: i64 = 2_000;

/// How long reads of a log may fail one after another before the follower gives the machine up,
/// in milliseconds.
///
/// `mvm` waits up to 120 seconds for one connection (`GCLOUD_SSH_READY_TIMEOUT_MS` in its Google Cloud backend),
/// about four times the slowest it measured.
/// This is five such waits,
/// so a network that comes back is waited for,
/// while a machine `mvm` says no longer stands ends the wait at its second look instead of this bound.
pub const UNREADABLE_LOG_BOUND_MS: i64 = 600_000;

/// What:
///  One answer to the question for a log's next page.
/// Why:
///  A machine that is gone answers with no text,
///  as a log with nothing new does,
///  so the text alone cannot tell the two apart.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PageRead = { text: string; failure?: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PageRead {
    /// What the log held from the asked line on.
    pub text: String,
    /// What the command that read it said when it failed.
    pub failure: Option<String>,
    /// What `mvm` wrote when it said no machine of that name stands.
    pub missing_machine_words: Option<String>,
}

/// Builds a page that was read,
/// with no failure.
impl PageRead {
    /// A page that was read.
    pub fn of_text(text: String) -> Self {
        return Self {
            text,
            failure: None,
            missing_machine_words: None,
        };
    }
}

/// Whether a page ended the script and the status it named.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum PageEnd {
    /// The page carried no `DONE=` status line,
    /// so the script has not reported its end.
    NotFound,
    /// The page carried a `DONE=` line and the status the script wrote.
    Ended(
        /// The status digits the script wrote after its `DONE=` line.
        String,
    ),
}

/// One page of a log as a follower reads it.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LogPage {
    /// The complete lines of the page before the status line,
    /// or the whole page when no status line was found.
    pub text: String,
    /// How many whole lines this page covers,
    /// counting the status line when it was found.
    pub lines: u64,
    /// Whether the page ended the script and the status it named.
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
    let status_at: Option<usize> = lines.iter().position(|line| return ended_line_holds(line));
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
    machine_name: &str,
    log: &str,
    finish_timeout_milliseconds: i64,
    write: &mut dyn FnMut(&str),
    summarize_not_run_controls: bool,
    read_page: &mut dyn FnMut(u64) -> PageRead,
    now: &mut dyn FnMut() -> i64,
    wait: &mut dyn FnMut(i64),
) -> Result<i32, RentedMachineError> {
    let deadline: i64 = now().saturating_add(finish_timeout_milliseconds);
    let mut from_line: u64 = 1;
    let mut not_run_lines: Vec<String> = Vec::new();
    // What: when the reads began to fail,
    //  or `None` while they get through.
    // Why:  one read that gets through ends the count,
    //  so only a machine nobody reaches for the whole bound is given up.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let failingSince: number | undefined;
    // ```
    let mut failing_since: Option<i64> = None;
    loop {
        if now() >= deadline {
            return Err(RentedMachineError::new(format!(
                "{log}: the action wrote no status line inside the bound this call gave it, so this call stopped following it and the machine keeps it; read {log} in the machine's shared folder, or delete the machine"
            )));
        }
        let look: MachineAnswer<PageRead> = ask_machine_twice(
            || return Ok(read_page(from_line)),
            now,
            |page: &PageRead| return page.missing_machine_words.clone(),
        )
        .map_err(|refusal| return RentedMachineError::new(refusal.message().to_owned()))?;
        let read: PageRead = match look {
            MachineAnswer::Answered(page) => page,
            MachineAnswer::Gone {
                since_unix_milliseconds,
                mvm_words,
            } => {
                return Err(RentedMachineError::new(machine_gone_sentence(
                    machine_name,
                    log,
                    since_unix_milliseconds,
                    mvm_words.as_str(),
                )));
            }
        };
        if let Some(failure) = &read.failure {
            let since: i64 = *failing_since.get_or_insert_with(&mut *now);
            if now().saturating_sub(since) >= UNREADABLE_LOG_BOUND_MS {
                return Err(RentedMachineError::new(format!(
                    "{log}: no read of it got through for {} minutes, so this call stopped following it. The last read said: {failure}. A provider can take a cheap machine back at any time; when this one still stands, {log} is in its shared folder",
                    UNREADABLE_LOG_BOUND_MS / 60_000
                )));
            }
        } else {
            failing_since = None;
        }
        let page: LogPage = log_page_of(read.text.as_str());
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
                // A read that filled its page left more behind it,
                // so the next one has nothing to wait for.
                // `len` counts bytes,
                // and `as` widens that count to the constant's type.
                if (read.text.len() as u64) < FOLLOW_PAGE_BYTES {
                    wait(FOLLOW_INTERVAL_MS);
                }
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
    let mut read_page = |from_line: u64| -> PageRead {
        let mut args: Vec<String> = backend.mvm_argument_words.clone();
        args.push(String::from("exec"));
        args.push(chosen.name.clone());
        args.push(String::from("--"));
        args.push(tail_line_of(log_path.as_str(), from_line));
        let outcome = runner.run_command("mvm", args.as_slice(), HOST_COMMAND_TIMEOUT_MS);
        let missing_machine_words: Option<String> = machine_command_no_machine_words(&outcome);
        let failure: Option<String> = if outcome.timed_out {
            Some(String::from("mvm did not answer in time"))
        } else if outcome.status == 0 {
            None
        } else {
            Some(outcome.stderr.trim().to_owned())
        };
        return PageRead {
            text: outcome.stdout,
            failure,
            missing_machine_words,
        };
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
        chosen.name.as_str(),
        log,
        finish_timeout_milliseconds,
        write,
        summarize_not_run_controls,
        &mut read_page,
        &mut now,
        &mut wait,
    );
}

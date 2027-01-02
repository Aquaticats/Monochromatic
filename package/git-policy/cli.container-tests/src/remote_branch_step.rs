//! What:
//!  One step of a wrapper branch check:
//!  run one rented action,
//!  wait while the account is full,
//!  keep its masked log and print the scratch line.
//! Why:
//!  Every lint and test filter runs through this one flow,
//!  and a red step becomes the run's NOT LANDED sentence.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const result = await runRentedStep({ request, settings, createLogPath, logDirectory, runTask, print, now, sleep });
//! ```

/// Import the shared log mode.
use crate::guest_options_bounds::LOG_FILE_MODE;
/// Import the branch command seam and task request.
use crate::remote_branch_commands::{
    RemoteBranchCommands,
    RentedTaskRequest,
};
/// Import the branch refusal type.
use crate::remote_branch_error::RemoteBranchError;
/// Import printed line helpers.
use crate::remote_branch_lines::{
    RedStep,
    StepLine,
    error_excerpt_of,
    step_line_of,
    time_text_of_milliseconds,
};
/// Import masking and failure readers.
use crate::remote_branch_mask::{
    failed_test_names_of,
    mask_machine_text,
    new_failed_test_names_of,
    step_is_bad,
    summary_lines_of,
};
/// Import the settings record.
use crate::remote_branch_settings::BranchSettings;
/// Import task helpers.
use crate::remote_branch_task::{
    account_is_full_of_file,
    step_log_name_of,
};
/// Import the backend kind spelling.
use git_policy_rented_try::guest_options_backend::kind_word;
/// Import filesystem helpers.
use std::fs;
/// Import `OpenOptions` to create the step's masked log file under the log directory.
use std::fs::OpenOptions;
/// Import the `Write` trait:
/// the masked step output is written through its `write_all` method.
use std::io::Write;
/// Import the Unix extension that sets the masked log file's shared log mode when it is created.
use std::os::unix::fs::OpenOptionsExt;
/// Import the borrowed path type the log directory and step log path are built from.
use std::path::Path;

/// How long the account-full wait may last,
/// in milliseconds.
pub const ROOM_WAIT_DEADLINE_MS: i64 = 10_800_000;
/// How long the wait sleeps between two tries at a full account,
/// in milliseconds.
pub const ROOM_WAIT_INTERVAL_MS: u64 = 60_000;
/// Milliseconds in one second.
const MILLISECONDS_PER_SECOND: i64 = 1_000;

/// What one step produced:
/// green or the red step record.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum StepResult {
    /// The step ended green.
    Green,
    /// The step made the run red.
    Red(
        /// The red step record naming the action and filter words that failed.
        RedStep,
    ),
}

/// Run one rented action with the account-full wait and print its line.
pub fn run_rented_step(
    commands: &dyn RemoteBranchCommands,
    request: &RentedTaskRequest,
    settings: &BranchSettings,
    create_log_path: &str,
    log_directory: &str,
    print: &dyn Fn(String),
    now: &mut dyn FnMut() -> i64,
    sleep: &mut dyn FnMut(u64),
) -> Result<StepResult, RemoteBranchError> {
    // What: `started_at` is the moment this step started.
    // Why:  the printed duration is endedAt minus startedAt.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const startedAt = now();
    // ```
    let started_at: i64 = now();
    // What: `answer` is the latest task outcome.
    // Why:  the account-full wait may replace it with another attempt.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let answer = await runTask(request);
    // ```
    let mut answer = commands.rented_task(request)?;
    // What: `told` records whether the wait line was already printed.
    // Why:  the check prints the wait line once per step.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let told = false;
    // ```
    let mut told: bool = false;
    loop {
        if answer.status == 0 {
            break;
        }
        // What: `combined` is the answer's streams with a newline between them.
        // Why:  the account-full test reads both streams together.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const combined = `${answer.stdout}\n${answer.stderr}`;
        // ```
        let combined: String = format!("{}\n{}", answer.stdout, answer.stderr);
        let full: bool = account_is_full_of_file(combined.as_str(), create_log_path)?;
        if !full || now() - started_at >= ROOM_WAIT_DEADLINE_MS {
            break;
        }
        if !told {
            // What: `time_text` stamps the wait line with the current local time.
            // Why:  every printed line of the check starts with time.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // timeTextOf({ date: new Date(now()) });
            // ```
            let time_text: String = time_text_of_milliseconds(now());
            // What: `fields` builds the wait line in the scratch spacing.
            // Why:  the fixture asserts one wait line per waiting step.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // [time, request.slot, request.action, ...request.filterWords, '| waits for a machine: the account is full'].join(' ');
            // ```
            let mut fields: Vec<String> = vec![
                time_text,
                String::from(request.slot.word()),
                request.action.clone(),
            ];
            for word in &request.filter_words {
                fields.push(word.clone());
            }
            fields.push(String::from("| waits for a machine: the account is full"));
            print(fields.join(" "));
            told = true;
        }
        sleep(ROOM_WAIT_INTERVAL_MS);
        answer = commands.rented_task(request)?;
    }
    // What: `combined` is the final attempt's streams joined by one newline.
    // Why:  the kept log and all readers use this combined text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const combined = `${answer.stdout}\n${answer.stderr}`;
    // ```
    let combined: String = format!("{}\n{}", answer.stdout, answer.stderr);
    // What: `masked` removes machine names, addresses and identifiers.
    // Why:  the kept log must not hold those values.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const masked = maskMachineText({ text: combined, letters: settings.letters, testLetters: settings.lettersForTests });
    // ```
    let masked: String = mask_machine_text(
        combined.as_str(),
        settings.letters.as_str(),
        settings.letters_for_tests.as_str(),
    );
    // What: `log_path` is the masked log file under the log directory.
    // Why:  the log name carries the backend, letters, slot, action and filters.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const logPath = join(logDirectory, stepLogNameOf({ backendKind: backend.kind, letters: settings.letters, slot: request.slot, action: request.action, filterWords: request.filterWords }));
    // ```
    let log_name: String = step_log_name_of(
        kind_word(request.backend.kind),
        settings.letters.as_str(),
        request.slot.word(),
        request.action.as_str(),
        request.filter_words.as_slice(),
    );
    let log_path: String = Path::new(log_directory)
        .join(log_name)
        .to_string_lossy()
        .into_owned();
    if let Err(error) = fs::create_dir_all(log_directory) {
        return Err(RemoteBranchError::plain(error.to_string()));
    }
    // What: `file` creates or truncates the kept log with the private mode.
    // Why:  the TypeScript wrote the masked text with LOG_FILE_MODE.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await mkdir(logDirectory, { recursive: true });
    // await writeFile(logPath, masked, { mode: LOG_FILE_MODE });
    // ```
    let mut file = match OpenOptions::new()
        .create(true)
        .write(true)
        .truncate(true)
        .mode(LOG_FILE_MODE)
        .open(log_path.as_str())
    {
        Ok(opened) => opened,
        Err(error) => return Err(RemoteBranchError::plain(error.to_string())),
    };
    if let Err(error) = file.write_all(masked.as_bytes()) {
        return Err(RemoteBranchError::plain(error.to_string()));
    }
    // What: `failed` are the failed test names the masked output named.
    // Why:  known and new failure counts come from these names.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const failed = failedTestNamesOf({ text: masked });
    // ```
    let failed: Vec<String> = failed_test_names_of(masked.as_str());
    // What: `new_failed` are names no known pattern excused.
    // Why:  a new failure makes the step red.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const newFailed = newFailedTestNamesOf({ failed, known: settings.known });
    // ```
    let new_failed: Vec<String> =
        new_failed_test_names_of(failed.as_slice(), settings.known.as_slice());
    // What: `summary_lines` are nextest summary sentences in the output.
    // Why:  the printed line shows the last one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const summaryLines = summaryLinesOf({ text: masked });
    // ```
    let summary_lines: Vec<String> = summary_lines_of(masked.as_str());
    // What: `bad` decides whether this step makes the run red.
    // Why:  a test action that ran no test is red even at exit zero.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const bad = stepIsBad({ what: request.action, status: answer.status, failed, newFailed, text: masked });
    // ```
    let bad: bool = step_is_bad(
        request.action.as_str(),
        answer.status,
        failed.as_slice(),
        new_failed.as_slice(),
        masked.as_str(),
    );
    // What: `ended_at` is the moment the printed line is stamped.
    // Why:  its difference from startedAt is the duration.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const endedAt = now();
    // ```
    let ended_at: i64 = now();
    // What: `seconds` rounds the duration to whole seconds.
    // Why:  the scratch line printed `after N s`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // Math.round((endedAt - startedAt) / 1000);
    // ```
    let seconds: i64 =
        ((ended_at - started_at) as f64 / MILLISECONDS_PER_SECOND as f64).round() as i64;
    // What: `line` is the one printed step line.
    // Why:  it carries time, slot, action, filters, exit, duration, summary and failures.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // print(stepLineOf({ ... }));
    // ```
    let line = StepLine {
        time: time_text_of_milliseconds(ended_at),
        machine: request.slot.word().to_owned(),
        what: request.action.clone(),
        filter_words: request.filter_words.clone(),
        status: answer.status,
        seconds,
        summary_lines,
        failed,
        new_failed: new_failed.clone(),
    };
    print(step_line_of(&line));
    if !bad {
        return Ok(StepResult::Green);
    }
    // What: `excerpt` is the short error and refusal excerpt of a red step.
    // Why:  a reader sees the failing lines without the whole log.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // print(errorExcerptOf({ text: masked }));
    // ```
    print(error_excerpt_of(masked.as_str()));
    return Ok(StepResult::Red(RedStep {
        what: request.action.clone(),
        words: request.filter_words.clone(),
    }));
}

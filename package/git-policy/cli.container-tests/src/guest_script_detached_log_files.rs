//! What:
//!  The detached-script guest log commands:
//!  pushing a file into the shared folder,
//!  reading a log's last line,
//!  asking whether the guest holds a log,
//!  pulling one and discarding one.
//! Why:
//!  A pull that failed because the guest never wrote the log reads as empty text with no refusal,
//!  while a failed copy of a log the guest holds stays a refusal.
//!  Captured from `package/git-policy/cli/bin/mvm-guest-detached-script-the-guest-log-files.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { lastLineFromTheGuest, pullGuestLog, discardGuestLog } from './mvm-guest-detached-script-the-guest-log-files.ts';
//! ```

/// Import the full host command outcome so the last-line reader can tell a missing machine from an empty log.
use crate::guest_execution_program_runner::GuestHostCommandOutcome;
/// Import the backend words record that spells the guest's push destination and the shared folder.
use git_policy_rented_try::guest_script_backend_words::GuestScriptBackendWords;
/// Import the chosen guest record naming the guest and host log folder every log command addresses.
use crate::guest_script_chosen_run::GuestChosen;
/// Import the POSIX base-name helper so the pushed file's destination keeps the captured name.
use git_policy_rented_try::guest_script_host_paths::basename_posix;
/// Import the POSIX join helper so the host-side log path is built the captured way.
use git_policy_rented_try::guest_script_host_paths::join_posix;
/// Import the two-look check and sentence for a machine `mvm` says no longer stands.
use crate::guest_script_machine_gone::{
    MachineAnswer,
    ask_machine_twice,
    guest_host_no_machine_words,
    machine_gone_sentence,
};
/// Import the guest driver refusal type returned when a guest log call fails.
use git_policy_rented_try::guest_script_refusal::GuestScriptRefusal;
/// Import the host command request record the last-line reader runs through the runner.
use git_policy_rented_try::guest_script_step_ending::GuestHostCommandRequest;
/// Import the quiet command request record the push and discard steps run through the runner.
use git_policy_rented_try::guest_script_step_ending::GuestQuietCommandRequest;
/// Import the logged step command request the pull step runs through the runner.
use git_policy_rented_try::guest_script_step_ending::GuestStepCommandRequest;
/// Import the host command bound the guest log commands run under.
use git_policy_rented_try::guest_script_time_bounds::HOST_COMMAND_TIMEOUT_MS;

/// What the guest's own `test -e` answer says about holding a file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type GuestHoldsTheFile = 'held' | 'absent' | 'unknown';
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GuestHoldsTheFile {
    /// The guest's own `test` found the file.
    Held,
    /// The guest's own `test` found nothing there.
    Absent,
    /// The guest could not be asked.
    Unknown,
}

/// Map one probe status to the three file answers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if (status === 0) return 'held';
/// if (status === 1) return 'absent';
/// return 'unknown';
/// ```
pub fn guest_holds_the_file(status: i32) -> GuestHoldsTheFile {
    if status == 0 {
        return GuestHoldsTheFile::Held;
    }
    if status == 1 {
        return GuestHoldsTheFile::Absent;
    }
    return GuestHoldsTheFile::Unknown;
}

/// The `mvm push` argument words for one host file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// [...backend.mvmArgumentWords, 'push', chosen.name, from, backend.pushDestinationOf(basename(from))];
/// ```
pub fn push_into_shared_folder_argument_words(
    backend: &GuestScriptBackendWords,
    name: &str,
    from: &str,
) -> Vec<String> {
    let mut words: Vec<String> = backend.mvm_argument_words.clone();
    words.push(String::from("push"));
    words.push(name.to_owned());
    words.push(from.to_owned());
    words.push(backend.push_destination_of(basename_posix(from).as_str()));
    return words;
}

/// The `mvm exec` argument words that read one guest log's last line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// [...backend.mvmArgumentWords, 'exec', chosen.name, '--', 'tail', '--lines=1', `${shared}/${file}`];
/// ```
pub fn last_line_argument_words(
    backend: &GuestScriptBackendWords,
    name: &str,
    file: &str,
) -> Vec<String> {
    let mut words: Vec<String> = backend.mvm_argument_words.clone();
    words.push(String::from("exec"));
    words.push(name.to_owned());
    words.push(String::from("--"));
    words.push(String::from("tail"));
    words.push(String::from("--lines=1"));
    words.push(backend.shared_file_path(file));
    return words;
}

/// The `mvm exec` argument words that ask whether the guest holds one file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// [...backend.mvmArgumentWords, 'exec', chosen.name, '--', ...backend.rootWords, 'test', '-e', `${shared}/${file}`];
/// ```
pub fn guest_holds_file_argument_words(
    backend: &GuestScriptBackendWords,
    name: &str,
    file: &str,
) -> Vec<String> {
    let mut words: Vec<String> = backend.mvm_argument_words.clone();
    words.push(String::from("exec"));
    words.push(name.to_owned());
    words.push(String::from("--"));
    words.extend(backend.root_words.iter().cloned());
    words.push(String::from("test"));
    words.push(String::from("-e"));
    words.push(backend.shared_file_path(file));
    return words;
}

/// The `mvm pull` argument words for one guest log.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// [...backend.mvmArgumentWords, 'pull', chosen.name, `${shared}/${file}`, pulledPath];
/// ```
pub fn pull_argument_words(
    backend: &GuestScriptBackendWords,
    name: &str,
    file: &str,
    pulled_path: &str,
) -> Vec<String> {
    let mut words: Vec<String> = backend.mvm_argument_words.clone();
    words.push(String::from("pull"));
    words.push(name.to_owned());
    words.push(backend.shared_file_path(file));
    words.push(pulled_path.to_owned());
    return words;
}

/// The `mvm exec` argument words that remove one guest log.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// [...backend.mvmArgumentWords, 'exec', chosen.name, '--', ...backend.rootWords, 'rm', '--force', `${shared}/${file}`];
/// ```
pub fn discard_argument_words(
    backend: &GuestScriptBackendWords,
    name: &str,
    file: &str,
) -> Vec<String> {
    let mut words: Vec<String> = backend.mvm_argument_words.clone();
    words.push(String::from("exec"));
    words.push(name.to_owned());
    words.push(String::from("--"));
    words.extend(backend.root_words.iter().cloned());
    words.push(String::from("rm"));
    words.push(String::from("--force"));
    words.push(backend.shared_file_path(file));
    return words;
}

/// Read the last line of one guest log through the guest agent.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function lastLineFromTheGuest({ chosen, file, backend }): Promise<string> {
///   const answer = await runGateCommand({ program: 'mvm', args: [...], deadlineMilliseconds: HOST_COMMAND_TIMEOUT_MS });
///   return answer.stdout;
/// }
/// ```
pub fn last_line_from_the_guest<RunGate>(
    chosen: &GuestChosen,
    file: &str,
    backend: &GuestScriptBackendWords,
    mut run_gate: RunGate,
    now: &mut dyn FnMut() -> i64,
) -> Result<String, GuestScriptRefusal>
where
    RunGate: FnMut(&GuestHostCommandRequest) -> Result<GuestHostCommandOutcome, GuestScriptRefusal>,
{
    let request: GuestHostCommandRequest = GuestHostCommandRequest {
        program: String::from("mvm"),
        args: last_line_argument_words(backend, chosen.name.as_str(), file),
        timeout_milliseconds: HOST_COMMAND_TIMEOUT_MS,
    };
    let answer: MachineAnswer<GuestHostCommandOutcome> = ask_machine_twice(
        || return run_gate(&request),
        now,
        guest_host_no_machine_words,
    )?;
    return match answer {
        MachineAnswer::Answered(outcome) => Ok(outcome.stdout),
        MachineAnswer::Gone {
            since_unix_milliseconds,
            mvm_words,
        } => Err(GuestScriptRefusal::guest_driver(machine_gone_sentence(
            chosen.name.as_str(),
            file,
            since_unix_milliseconds,
            mvm_words.as_str(),
        ))),
    };
}

/// Pull one guest log into the run's own log folder and read it back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function pullGuestLog({ chosen, file, log, backend }): Promise<string> {
///   const pulledPath = join(chosen.logDir, file);
///   const status = await runStepCommand({ ..., argumentWords: [...backend.mvmArgumentWords, 'pull', ...], log, timeoutMilliseconds: HOST_COMMAND_TIMEOUT_MS });
///   if (status !== 0) {
///     const held = await guestHoldsTheFile(...);
///     if (held === 'absent') return '';
///     throw new GuestDriverError(...);
///   }
///   return await readLog(pulledPath);
/// }
/// ```
pub fn pull_guest_log<RunStep, RunQuiet>(
    chosen: &GuestChosen,
    file: &str,
    log: &str,
    backend: &GuestScriptBackendWords,
    mut run_step: RunStep,
    mut run_quiet: RunQuiet,
) -> Result<String, GuestScriptRefusal>
where
    RunStep: FnMut(&GuestStepCommandRequest) -> Result<i32, GuestScriptRefusal>,
    RunQuiet: FnMut(&GuestQuietCommandRequest) -> Result<i32, GuestScriptRefusal>,
{
    let pulled_path: String = join_posix(&[chosen.log_dir.clone(), file.to_owned()]);
    let pull_request: GuestStepCommandRequest = GuestStepCommandRequest {
        log_directory: chosen.log_dir.clone(),
        program: String::from("mvm"),
        argument_words: pull_argument_words(
            backend,
            chosen.name.as_str(),
            file,
            pulled_path.as_str(),
        ),
        log: log.to_owned(),
        timeout_milliseconds: HOST_COMMAND_TIMEOUT_MS,
    };
    let status: i32 = run_step(&pull_request)?;
    if status != 0 {
        let backend_words: String = backend.mvm_argument_words.join(" ");
        let shared_file: String = backend.shared_file_path(file);
        let refused: String = format!(
            "mvm {backend_words} pull {} {shared_file} {pulled_path}",
            chosen.name
        );
        let probe_request: GuestQuietCommandRequest = GuestQuietCommandRequest {
            program: String::from("mvm"),
            argument_words: guest_holds_file_argument_words(backend, chosen.name.as_str(), file),
            timeout_milliseconds: HOST_COMMAND_TIMEOUT_MS,
        };
        let probe_status: i32 = run_quiet(&probe_request)?;
        match guest_holds_the_file(probe_status) {
            GuestHoldsTheFile::Absent => return Ok(String::new()),
            GuestHoldsTheFile::Held => {
                return Err(GuestScriptRefusal::guest_driver(format!(
                    "{refused} exited {status} although the guest holds {shared_file}, so the copy itself failed; see {log}"
                )));
            }
            GuestHoldsTheFile::Unknown => {
                return Err(GuestScriptRefusal::guest_driver(format!(
                    "{refused} exited {status} and the guest could not be asked whether it holds {shared_file}; see {log}"
                )));
            }
        }
    }
    let bytes: Vec<u8> = std::fs::read(&pulled_path)
        .map_err(|error| return GuestScriptRefusal::plain(error.to_string()))?;
    return Ok(String::from_utf8_lossy(&bytes).into_owned());
}

/// Take one guest log away so an earlier attempt's status line is not read again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function discardGuestLog({ chosen, file, backend }): Promise<void> {
///   const status = await runQuietStepCommand(...);
///   if (status !== 0) throw new GuestDriverError(`mvm ${backendWords} exec ${chosen.name} -- rm --force ${shared}/${file} exited ${String(status)}: the previous attempt's log still ends with its own status line, so this wait could read it as this script's end`);
/// }
/// ```
pub fn discard_guest_log<RunQuiet>(
    chosen: &GuestChosen,
    file: &str,
    backend: &GuestScriptBackendWords,
    mut run_quiet: RunQuiet,
) -> Result<(), GuestScriptRefusal>
where
    RunQuiet: FnMut(&GuestQuietCommandRequest) -> Result<i32, GuestScriptRefusal>,
{
    let request: GuestQuietCommandRequest = GuestQuietCommandRequest {
        program: String::from("mvm"),
        argument_words: discard_argument_words(backend, chosen.name.as_str(), file),
        timeout_milliseconds: HOST_COMMAND_TIMEOUT_MS,
    };
    let status: i32 = run_quiet(&request)?;
    if status == 0 {
        return Ok(());
    }
    let backend_words: String = backend.mvm_argument_words.join(" ");
    let shared_file: String = backend.shared_file_path(file);
    return Err(GuestScriptRefusal::guest_driver(format!(
        "mvm {backend_words} exec {} -- rm --force {shared_file} exited {status}: the previous attempt's log still ends with its own status line, so this wait could read it as this script's end",
        chosen.name
    )));
}

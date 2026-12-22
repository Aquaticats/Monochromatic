//! Per-step orchestration of a rented machine call.

use crate::guest_options_backend::GuestBackend;
use crate::guest_options_guest_facts::GuestFacts;
use crate::remote_machine_action_words::{RentedAction, cargo_words_of};
use crate::remote_machine_detached::start_detached_machine_script;
use crate::remote_machine_error::{
    RemoteMachineFailure, RentedMachineError,
};
use crate::remote_machine_interrupt_notice::delete_request_of;
use crate::remote_machine_log_follow::follow_guest_log;
use crate::remote_machine_log_names::{
    action_log_of, call_token_of, fetch_log_of, prepare_log_of,
};
use crate::remote_machine_options::{ACTION_TIMEOUT_MS, as_the_account};
use crate::remote_machine_pins::{PinsFailure, RentedMachinePins, rented_machine_pins};
use crate::remote_machine_program_runner::RemoteMachineProgramRunner;
use crate::remote_machine_script::action_script_of;
use crate::remote_machine_layout::{RENTED_REPOSITORY_DIR, SNAPSHOT_ARCHIVE};
use crate::rented_commit_checkout::commit_fetch_script_of;
use crate::rented_commit_git_query::GIT_DEADLINE_MILLISECONDS;
use crate::rented_commit_source::RentedFetchedCommit;

const FOLLOW_FINISH_MARGIN_MS: i64 = 120_000;
const PREPARE_TIMEOUT_MS: i64 = 1_800_000;

fn failure_of_pins(failure: PinsFailure) -> RemoteMachineFailure {
    return match failure {
        PinsFailure::Io(message) => RemoteMachineFailure::Plain(message),
        PinsFailure::Refusal(error) => RemoteMachineFailure::Refusal(error),
    };
}

/// Run one script inside the machine,
/// streamed through the follower.
pub fn run_in_the_machine<R: RemoteMachineProgramRunner>(
    runner: &mut R,
    chosen: &GuestFacts,
    script: &str,
    log: &str,
    timeout_milliseconds: i64,
    backend: &GuestBackend,
    summarize_not_run_controls: bool,
    write: &mut dyn FnMut(&str),
) -> Result<i32, RemoteMachineFailure> {
    start_detached_machine_script(
        runner,
        chosen,
        script,
        log,
        timeout_milliseconds,
        backend,
    )?;
    return follow_guest_log(
        runner,
        chosen,
        log,
        timeout_milliseconds.saturating_add(FOLLOW_FINISH_MARGIN_MS),
        write,
        backend,
        summarize_not_run_controls,
    )
    .map_err(RemoteMachineFailure::Refusal);
}

/// Check out one exact commit in the machine and answer whether it did.
pub fn fetch_the_commit_in_the_machine<R: RemoteMachineProgramRunner>(
    runner: &mut R,
    chosen: &GuestFacts,
    backend: &GuestBackend,
    fetched: &RentedFetchedCommit,
    call_token: Option<&str>,
    write: &mut dyn FnMut(&str),
) -> Result<bool, RemoteMachineFailure> {
    let token: String = match call_token {
        Some(given) => given.to_owned(),
        None => call_token_of(),
    };
    let account: GuestBackend = as_the_account(backend);
    let script: String = commit_fetch_script_of(
        RENTED_REPOSITORY_DIR,
        fetched.remote_url.as_str(),
        fetched.commit.as_str(),
    );
    let log: String = fetch_log_of(token.as_str());
    let timeout: i64 = i64::try_from(GIT_DEADLINE_MILLISECONDS).unwrap_or(i64::MAX);
    let status: i32 = run_in_the_machine(
        runner,
        chosen,
        script.as_str(),
        log.as_str(),
        timeout,
        &account,
        false,
        write,
    )?;
    return Ok(status == 0);
}

/// Prepare the machine from one already supplied script.
pub fn prepare_the_machine_with_script<R: RemoteMachineProgramRunner>(
    runner: &mut R,
    chosen: &GuestFacts,
    backend: &GuestBackend,
    call_token: &str,
    script: &str,
    write: &mut dyn FnMut(&str),
) -> Result<(), RemoteMachineFailure> {
    let log: String = prepare_log_of(call_token);
    let status: i32 = run_in_the_machine(
        runner,
        chosen,
        script,
        log.as_str(),
        PREPARE_TIMEOUT_MS,
        backend,
        false,
        write,
    )?;
    if status != 0 {
        return Err(RemoteMachineFailure::Refusal(RentedMachineError::new(
            format!(
                "preparing '{}' exited {status}; see {log} in the machine's shared folder, or delete the machine with {}",
                chosen.name,
                delete_request_of(chosen.name.as_str(), backend.mvm_argument_words.as_slice())
            ),
        )));
    }
    return Ok(());
}

/// Prepare the machine from the pinned releases and an injected script builder.
pub fn prepare_the_machine<R: RemoteMachineProgramRunner, PrepareScript>(
    runner: &mut R,
    chosen: &GuestFacts,
    backend: &GuestBackend,
    call_token: Option<&str>,
    lock_path: Option<&str>,
    prepare_script: PrepareScript,
    write: &mut dyn FnMut(&str),
) -> Result<(), RemoteMachineFailure>
where
    PrepareScript: FnOnce(&RentedMachinePins) -> String,
{
    let pins: RentedMachinePins =
        rented_machine_pins(lock_path).map_err(failure_of_pins)?;
    let token: String = match call_token {
        Some(given) => given.to_owned(),
        None => call_token_of(),
    };
    let script: String = prepare_script(&pins);
    return prepare_the_machine_with_script(
        runner,
        chosen,
        backend,
        token.as_str(),
        script.as_str(),
        write,
    );
}

/// Run one action in the machine and answer the status its cargo line exited with.
pub fn run_the_action<R: RemoteMachineProgramRunner>(
    runner: &mut R,
    chosen: &GuestFacts,
    action: RentedAction,
    backend: &GuestBackend,
    filter_words: &[String],
    call_token: Option<&str>,
    fetched_commit: Option<&RentedFetchedCommit>,
    write: &mut dyn FnMut(&str),
) -> Result<i32, RemoteMachineFailure> {
    let token: String = match call_token {
        Some(given) => given.to_owned(),
        None => call_token_of(),
    };
    let account: GuestBackend = as_the_account(backend);
    let words: Vec<String> = cargo_words_of(action, filter_words);
    let archive_path: String = format!(
        "{}/{SNAPSHOT_ARCHIVE}",
        backend.guest_shared_folder
    );
    let script: String = action_script_of(
        words.as_slice(),
        archive_path.as_str(),
        action,
        fetched_commit,
    );
    let log: String = action_log_of(action, token.as_str());
    return run_in_the_machine(
        runner,
        chosen,
        script.as_str(),
        log.as_str(),
        ACTION_TIMEOUT_MS,
        &account,
        action.is_test_action(),
        write,
    );
}

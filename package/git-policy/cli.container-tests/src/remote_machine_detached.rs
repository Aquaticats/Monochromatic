//! Starting a detached guest script through the injected runner.

use crate::guest_options_backend::{GuestBackend, GuestBackendKind};
use crate::guest_options_error::GuestDriverError;
use crate::guest_options_guest_facts::GuestFacts;
use crate::guest_script_backend_words::{GuestHostnameRule, GuestScriptBackendWords};
use crate::guest_script_chosen_run::GuestChosen;
use crate::guest_script_detached_start::start_detached_guest_script;
use crate::guest_script_refusal::{GuestScriptRefusal, GuestScriptRefusalKind};
use crate::guest_script_script_text::GuestNameCheck;
use crate::guest_script_shared_folder::{
    PreparedGuests, ensure_the_guest_shared_folder, shared_folder_answer,
    shared_folder_command_argument_words,
};
use crate::guest_script_step_ending::{
    GuestQuietCommandRequest, GuestStepCommandRequest, run_required_step_command, step_text_of,
    timeout_refusal,
};
use crate::guest_script_time_bounds::HOST_COMMAND_TIMEOUT_MS;
use crate::remote_machine_error::RemoteMachineFailure;
use crate::remote_machine_program_runner::{
    RemoteMachineProgramRunner, run_step_command_with_runner,
};
use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::rc::Rc;

fn backend_words_of(backend: &GuestBackend, name: &str) -> GuestScriptBackendWords {
    let hostname_rule: GuestHostnameRule = match backend.kind {
        GuestBackendKind::Libvirt => GuestHostnameRule::TheNameItself,
        GuestBackendKind::LocalBeamGcloud => {
            let home: PathBuf = match std::env::var_os("HOME") {
                Some(value) => PathBuf::from(value),
                None => PathBuf::from("/"),
            };
            let override_value: Option<String> = std::env::var("MVM_PROVIDER_RECORDS_DIR").ok();
            let folder: PathBuf = crate::guest_options_backend::provider_records_folder(
                home.as_path(),
                override_value.as_deref(),
            );
            let provider: String =
                crate::guest_options_backend::recorded_provider_of(name, folder.as_path());
            GuestHostnameRule::FromProvider(provider)
        }
        _ => GuestHostnameRule::PrefixedWithMvm,
    };
    return GuestScriptBackendWords {
        mvm_argument_words: backend.mvm_argument_words.clone(),
        root_words: backend.root_words.clone(),
        action_words: backend.action_words.clone(),
        guest_shared_folder: backend.guest_shared_folder.clone(),
        push_destination_prefix: backend.push_destination_of(""),
        makes_the_shared_folder: backend.makes_the_shared_folder.clone(),
        hostname_rule,
    };
}

fn chosen_of(chosen: &GuestFacts) -> GuestChosen {
    return GuestChosen {
        name: chosen.name.clone(),
        log_dir: chosen.log_dir.clone(),
    };
}

fn refusal_of_guest_script(refusal: GuestScriptRefusal) -> RemoteMachineFailure {
    return match refusal.kind() {
        GuestScriptRefusalKind::GuestDriverError => {
            RemoteMachineFailure::GuestDriver(GuestDriverError::new(refusal.message().to_owned()))
        }
        GuestScriptRefusalKind::PlainError => {
            RemoteMachineFailure::Plain(refusal.message().to_owned())
        }
    };
}

fn quiet_step_refusal(
    request: &GuestQuietCommandRequest,
    outcome: &crate::release_smoke_running_a_command::CommandOutcome,
) -> Option<GuestScriptRefusal> {
    let step: String = step_text_of(request.program.as_str(), request.argument_words.as_slice());
    if outcome.timed_out {
        return Some(GuestScriptRefusal::guest_driver(timeout_refusal(
            step.as_str(),
            request.timeout_milliseconds,
        )));
    }
    if outcome.status == -1
        && let Some(problem) = outcome.problem.as_deref()
    {
        return Some(GuestScriptRefusal::guest_driver(format!(
            "{step} could not be run: {problem}"
        )));
    }
    return None;
}

/// Start one script detached in the machine and return after the launcher runs.
pub fn start_detached_machine_script<R: RemoteMachineProgramRunner>(
    runner: &mut R,
    chosen: &GuestFacts,
    script: &str,
    log: &str,
    timeout_milliseconds: i64,
    backend: &GuestBackend,
) -> Result<(), RemoteMachineFailure> {
    let chosen_script: GuestChosen = chosen_of(chosen);
    let words: GuestScriptBackendWords = backend_words_of(backend, chosen.name.as_str());
    let cell: Rc<RefCell<&mut R>> = Rc::new(RefCell::new(runner));
    let mut prepared: PreparedGuests = PreparedGuests::new();
    let ensure_cell = Rc::clone(&cell);
    let mut ensure = |guest: &GuestChosen, backend_words: &GuestScriptBackendWords| {
        let mut guard = ensure_cell.borrow_mut();
        let runner_ref: &mut R = &mut **guard;
        return ensure_the_guest_shared_folder(
            &mut prepared,
            backend_words,
            guest.name.as_str(),
            |command| {
                let args: Vec<String> = shared_folder_command_argument_words(
                    backend_words,
                    guest.name.as_str(),
                    command,
                );
                let outcome =
                    runner_ref.run_command("mvm", args.as_slice(), HOST_COMMAND_TIMEOUT_MS);
                return outcome.status;
            },
            || return shared_folder_answer(guest),
        );
    };
    let required_cell = Rc::clone(&cell);
    let mut run_required = |request: &GuestStepCommandRequest| {
        let mut guard = required_cell.borrow_mut();
        let runner_ref: &mut R = &mut **guard;
        return run_required_step_command(
            request.log_directory.as_str(),
            request.program.as_str(),
            request.argument_words.as_slice(),
            request.log.as_str(),
            request.timeout_milliseconds,
            |step_request| return run_step_command_with_runner(runner_ref, step_request),
        );
    };
    let quiet_cell = Rc::clone(&cell);
    let mut run_quiet = |request: &GuestQuietCommandRequest| {
        let mut guard = quiet_cell.borrow_mut();
        let runner_ref: &mut R = &mut **guard;
        let outcome = runner_ref.run_command(
            request.program.as_str(),
            request.argument_words.as_slice(),
            request.timeout_milliseconds,
        );
        if let Some(refusal) = quiet_step_refusal(request, &outcome) {
            return Err(refusal);
        }
        return Ok(outcome.status);
    };
    return start_detached_guest_script(
        &chosen_script,
        script,
        log,
        timeout_milliseconds,
        GuestNameCheck::Launcher,
        &words,
        &mut ensure,
        &mut run_required,
        &mut run_quiet,
    )
    .map_err(refusal_of_guest_script);
}

/// Whether a host log folder exists.
pub fn log_folder_exists(directory: &str) -> bool {
    return Path::new(directory).is_dir();
}

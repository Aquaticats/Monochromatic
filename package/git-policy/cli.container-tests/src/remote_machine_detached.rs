//! Starting a detached guest script through the injected runner.

/// Import the guest driver error the detached start answers when the guest script refuses.
use crate::guest_options_error::GuestDriverError;
/// Import the guest facts record naming the guest and log folder the detached script runs for.
use crate::guest_options_guest_facts::GuestFacts;
/// Import the chosen guest record the start helpers take as the guest and log folder.
use crate::guest_script_chosen_run::GuestChosen;
/// Import the detached start seam that writes and pushes the two script files and starts the launcher.
use crate::guest_script_detached_start::start_detached_guest_script;
/// Import the shared-folder preparation and its answer readers,
/// so the folder is made once per guest before a push.
use crate::guest_script_shared_folder::{
    PreparedGuests,
    ensure_the_guest_shared_folder,
    shared_folder_answer,
    shared_folder_command_argument_words,
};
/// Import the rented machine failure type this seam answers with.
use crate::remote_machine_error::RemoteMachineFailure;
/// Import the guest backend record and its kind,
/// which decide the backend words and hostname rule of the detached start.
use git_policy_rented_try::guest_options_backend::{
    GuestBackend,
    GuestBackendKind,
};
/// Import the guest script backend words record and its hostname rule,
/// which the start helpers take.
use git_policy_rented_try::guest_script_backend_words::{
    GuestHostnameRule,
    GuestScriptBackendWords,
};
/// Import the guest script refusal and its kind,
/// so a refusal keeps the class name it was built with.
use git_policy_rented_try::guest_script_refusal::{
    GuestScriptRefusal,
    GuestScriptRefusalKind,
};
/// Import the enum naming which of the two script files carries the guest-name check.
use git_policy_rented_try::guest_script_script_text::GuestNameCheck;
/// Import the step request records and step-ending helpers that build the refusal sentences.
use git_policy_rented_try::guest_script_step_ending::{
    GuestQuietCommandRequest,
    GuestStepCommandRequest,
    run_required_step_command,
    step_text_of,
    timeout_refusal,
};
/// Import the host command bound the detached start's host commands run under.
use git_policy_rented_try::guest_script_time_bounds::HOST_COMMAND_TIMEOUT_MS;
/// Import the injectable program runner and the step runner that runs one command through it.
use git_policy_rented_try::remote_machine_program_runner::{
    RemoteMachineProgramRunner,
    run_step_command_with_runner,
};
/// Import interior mutability for the runner shared by the start helpers' closures.
use std::cell::RefCell;
/// Import the path types:
/// `Path` lends a path while `PathBuf` owns the home and provider records folder paths.
use std::path::{
    Path,
    PathBuf,
};
/// Import the reference-counted pointer that two closures share the runner through.
use std::rc::Rc;

/// What:
///  `fn backend_words_of` builds the guest script backend words for one backend and guest name,
///  choosing the hostname rule from the backend kind and reading the recorded provider for a local Beam or gcloud backend.
/// Why:
///  the detached start helpers take the smaller backend-words record and learn the guest's hostname rule from it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function backendWordsOf(backend: GuestBackend, name: string): GuestScriptBackendWords { ... }
/// ```
fn backend_words_of(
    backend: &GuestBackend,
    name: &str,
) -> GuestScriptBackendWords {
    let hostname_rule: GuestHostnameRule = match backend.kind {
        GuestBackendKind::Libvirt => GuestHostnameRule::TheNameItself,
        GuestBackendKind::AsksEachPlaceInTurn => {
            let home: PathBuf = match std::env::var_os("HOME") {
                Some(value) => PathBuf::from(value),
                None => PathBuf::from("/"),
            };
            let override_value: Option<String> = std::env::var("MVM_PROVIDER_RECORDS_DIR").ok();
            let folder: PathBuf =
                git_policy_rented_try::guest_options_backend::provider_records_folder(
                    home.as_path(),
                    override_value.as_deref(),
                );
            let provider: String =
                git_policy_rented_try::guest_options_backend::recorded_provider_of(
                    name,
                    folder.as_path(),
                );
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

/// What:
///  `fn chosen_of` copies the guest's name and log folder out of the guest facts into the chosen guest record.
/// Why:
///  the detached start helpers take `GuestChosen` rather than the wider facts record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function chosenOf(chosen: GuestFacts): GuestChosen { return { name: chosen.name, logDir: chosen.logDir }; }
/// ```
fn chosen_of(chosen: &GuestFacts) -> GuestChosen {
    return GuestChosen {
        name: chosen.name.clone(),
        log_dir: chosen.log_dir.clone(),
    };
}

/// What:
///  `fn refusal_of_guest_script` converts a guest script refusal into the rented machine failure of the matching class,
///  keeping the refusal sentence.
/// Why:
///  the detached start seam reports every failure as one rented-machine failure type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function refusalOfGuestScript(refusal: GuestScriptRefusal): RemoteMachineFailure { ... }
/// ```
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

/// What:
///  `fn quiet_step_refusal` turns a quiet step that timed out or could not start into its guest driver refusal,
///  and answers nothing when the step ended by itself.
/// Why:
///  the shared folder preparation reads only a nonzero status,
///  so the refusal is captured here to name its cause.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function quietStepRefusal(request: GuestQuietCommandRequest, outcome: CommandOutcome): GuestScriptRefusal | undefined { ... }
/// ```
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

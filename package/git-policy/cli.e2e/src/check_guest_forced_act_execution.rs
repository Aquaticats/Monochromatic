//! Runner adapters shared by the forced-act guest driver operations.
//!
//! What:
//!  Resolves backend words with a recorded virtual provider,
//!  runs one guest
//!  script through the injectable program runner and pulls one guest log.
//! Why:
//!  The forced-act driver uses the existing guest script,
//!  step command and
//!  log helpers while keeping the provider hostname and the runner seam.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! guest({ chosen, script, log, timeoutMilliseconds });
//! pullGuestLog({ chosen, file, log, backend });
//! ```

use crate::check_guest_forced_act_error::CheckGuestForcedActError;
use git_policy_cli_container_tests::guest_execution_guest_cli_hooks::{
    execution_backend_words_of,
    execution_backend_words_with_provider,
    guest_cli_chosen_of,
};
use git_policy_cli_container_tests::guest_execution_program_runner::ProgramRunner;
use git_policy_cli_container_tests::guest_execution_step_commands::read_log;
use git_policy_cli_container_tests::guest_options_backend::{
    GuestBackend,
    GuestBackendKind,
    provider_records_folder,
    recorded_provider_of,
};
use git_policy_cli_container_tests::guest_options_guest_facts::GuestFacts;
use git_policy_cli_container_tests::guest_options_options::GuestDriverOptions;
use git_policy_cli_container_tests::guest_script_backend_words::GuestScriptBackendWords;
use git_policy_cli_container_tests::guest_script_chosen_run::GuestChosen;
use git_policy_cli_container_tests::guest_script_detached_log_files::pull_guest_log;
use git_policy_cli_container_tests::guest_script_host_paths::join_posix;
use git_policy_cli_container_tests::guest_script_script_text::guest_command_line;
use git_policy_cli_container_tests::guest_script_single_command::{
    guest_exit_status,
    guest_step_argument_words,
};
use git_policy_cli_container_tests::guest_script_step_ending::{
    GuestQuietCommandRequest,
    GuestStepCommandRequest,
};
use std::cell::RefCell;
use std::path::{
    Path,
    PathBuf,
};

/// Resolve the backend words a resolved backend gives one guest name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// backend.hostnameOf(name);
/// ```
pub fn backend_words_of(
    backend: &GuestBackend,
    name: &str,
) -> GuestScriptBackendWords {
    // Only the virtual provider reads a record to decide its concrete hostname.
    if backend.kind == GuestBackendKind::LocalBeamGcloud {
        let home: PathBuf = match std::env::var_os("HOME") {
            Some(value) => PathBuf::from(value),
            None => PathBuf::from("/"),
        };
        let override_value: Option<String> = std::env::var("MVM_PROVIDER_RECORDS_DIR").ok();
        let folder: PathBuf =
            provider_records_folder(home.as_path(), override_value.as_deref());
        let provider: String = recorded_provider_of(name, folder.as_path());
        return execution_backend_words_with_provider(backend, provider.as_str());
    }
    return execution_backend_words_of(backend);
}

/// Convert the driver options into the chosen guest record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const chosen = { name: options.name, logDir: options.logDir };
/// ```
pub fn chosen_of(options: &GuestDriverOptions) -> GuestChosen {
    return guest_cli_chosen_of(options);
}

/// Convert the driver options into the smaller guest facts record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const chosen = { name: options.name, logDir: options.logDir };
/// ```
pub fn facts_of(options: &GuestDriverOptions) -> GuestFacts {
    return GuestFacts {
        name: options.name.clone(),
        log_dir: options.log_dir.clone(),
    };
}

/// Run one guest script through `mvm exec` and answer its log text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await guest({ chosen, script, log, timeoutMilliseconds });
/// ```
pub fn run_guest_script_with_words<Runner: ProgramRunner>(
    runner: &mut Runner,
    words: &GuestScriptBackendWords,
    chosen: &GuestChosen,
    script: &str,
    log: &str,
    timeout_milliseconds: i64,
) -> Result<String, CheckGuestForcedActError> {
    // Build the hostname check, timeout and quoted script as one guest command.
    let line: String =
        guest_command_line(chosen.name.as_str(), timeout_milliseconds, script, words);
    let argument_words: Vec<String> =
        guest_step_argument_words(words, chosen.name.as_str(), line.as_str());
    let request: GuestStepCommandRequest = GuestStepCommandRequest {
        log_directory: chosen.log_dir.clone(),
        program: String::from("mvm"),
        argument_words,
        log: log.to_owned(),
        timeout_milliseconds,
    };
    let status: i32 = runner.run_step(&request)?;
    guest_exit_status(status, log)?;
    let log_path: String = join_posix(&[chosen.log_dir.clone(), log.to_owned()]);
    let text: String = read_log(log_path.as_str())?;
    return Ok(text);
}

/// Pull one guest log through the runner and answer its text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await pullGuestLog({ chosen, file, log, backend });
/// ```
pub fn pull_log_with_runner<Runner: ProgramRunner>(
    runner: &mut Runner,
    words: &GuestScriptBackendWords,
    chosen: &GuestChosen,
    file: &str,
    log: &str,
) -> Result<String, CheckGuestForcedActError> {
    // Share one mutable runner between the step and quiet probe closures.
    let cell: RefCell<&mut Runner> = RefCell::new(runner);
    let mut run_step = |request: &GuestStepCommandRequest| {
        let mut guard = cell.borrow_mut();
        let runner_ref: &mut Runner = &mut **guard;
        return runner_ref.run_step(request);
    };
    let mut run_quiet = |request: &GuestQuietCommandRequest| {
        let mut guard = cell.borrow_mut();
        let runner_ref: &mut Runner = &mut **guard;
        return runner_ref.run_quiet(request);
    };
    let pulled: String =
        pull_guest_log(chosen, file, log, words, &mut run_step, &mut run_quiet)?;
    return Ok(pulled);
}

/// Check that one pulled log holds every marker in order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const marker of markers) if (!pulled.includes(marker)) throw new Error(`... lacks ${marker}; ...`);
/// ```
pub fn require_log_markers(
    pulled: &str,
    markers: &[&str],
    subject: &str,
    because: &str,
) -> Result<(), CheckGuestForcedActError> {
    for marker in markers {
        if !pulled.contains(marker) {
            return Err(CheckGuestForcedActError::plain(format!(
                "{subject} lacks {marker}; {because}"
            )));
        }
    }
    return Ok(());
}

/// Check that one path exists,
/// naming the absent path in the failure.
pub fn metadata_or_plain_error(
    path: &Path,
) -> Result<std::fs::Metadata, CheckGuestForcedActError> {
    return match std::fs::metadata(path) {
        Ok(metadata) => Ok(metadata),
        Err(error) => Err(CheckGuestForcedActError::plain(error.to_string())),
    };
}

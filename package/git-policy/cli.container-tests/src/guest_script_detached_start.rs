//! What:
//!  Starting one guest script detached:
//!  writing its step and launcher files,
//!  pushing both into the guest's shared folder,
//!  starting the launcher and refusing a launcher status a person must read.
//! Why:
//!  A start that refused,
//!  and one whose step file never recorded its own shell,
//!  are reported at once rather than waiting out a log's bound.
//!  Captured from `package/git-policy/cli/bin/mvm-guest-detached-script-the-guest-log-files.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { startDetachedGuestScript } from './mvm-guest-detached-script-the-guest-log-files.ts';
//! ```

/// Import the backend words record that spells the guest's shared folder and push destination for the two pushed files.
use git_policy_rented_try::guest_script_backend_words::GuestScriptBackendWords;
/// Import the chosen guest record naming the guest and the host log folder the step-start record lands in.
use crate::guest_script_chosen_run::GuestChosen;
/// Import the argument-word builder that pushes one host file into the guest's shared folder.
use crate::guest_script_detached_log_files::push_into_shared_folder_argument_words;
/// Import the POSIX join helper so the host-side file paths are built the captured way.
use git_policy_rented_try::guest_script_host_paths::join_posix;
/// Import the guest driver refusal type the start answers when a file write or a launcher status fails.
use git_policy_rented_try::guest_script_refusal::GuestScriptRefusal;
/// Import the enum saying which of the two script files carries the guest-name check.
use git_policy_rented_try::guest_script_script_text::GuestNameCheck;
/// Import the builder of the launcher and step file texts that the start writes and pushes.
use git_policy_rented_try::guest_script_script_text::detached_script_files;
/// Import the path builder of the step-start record file that tells whether the step's shell started.
use git_policy_rented_try::guest_script_script_text::step_start_record_path_of;
/// Import the quiet command request record the launcher start runs through the runner.
use git_policy_rented_try::guest_script_step_ending::GuestQuietCommandRequest;
/// Import the logged step command request the file push runs through the runner.
use git_policy_rented_try::guest_script_step_ending::GuestStepCommandRequest;
/// Import the host command bound the push and the launcher start run under.
use git_policy_rented_try::guest_script_time_bounds::HOST_COMMAND_TIMEOUT_MS;
/// Import the status standing for a step whose shell never wrote its start record.
use git_policy_rented_try::guest_script_time_bounds::STEP_START_NEVER_RECORDED_STATUS;
/// Import `OpenOptions` to create each script and step-start file with the mode stated below.
use std::fs::OpenOptions;
/// Import the `Write` trait:
/// the script file and start record bytes are written through its `write_all` method.
use std::io::Write;
/// Import the Unix extension that sets the script file's owner-only mode when it is created.
use std::os::unix::fs::OpenOptionsExt;

/// The owner-only mode a detached script file has.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LOG_FILE_MODE = 0o600;
/// ```
const SCRIPT_FILE_MODE: u32 = 0o600;

/// Write one detached script file with owner-only permissions.
fn write_script_file(
    path: &str,
    text: &str,
) -> Result<(), GuestScriptRefusal> {
    let mut file = OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .mode(SCRIPT_FILE_MODE)
        .open(path)
        .map_err(|error| return GuestScriptRefusal::plain(error.to_string()))?;
    file.write_all(text.as_bytes())
        .map_err(|error| return GuestScriptRefusal::plain(error.to_string()))?;
    return Ok(());
}

/// The `mvm exec` argument words that start a detached launcher.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// [...backend.mvmArgumentWords, 'exec', chosen.name, '--', ...backend.rootWords, 'sh', `${shared}/${log}.launch.sh`];
/// ```
pub fn detached_launcher_argument_words(
    backend: &GuestScriptBackendWords,
    name: &str,
    log: &str,
) -> Vec<String> {
    let mut words: Vec<String> = backend.mvm_argument_words.clone();
    words.push(String::from("exec"));
    words.push(name.to_owned());
    words.push(String::from("--"));
    words.extend(backend.root_words.iter().cloned());
    words.push(String::from("sh"));
    words.push(backend.shared_file_path(&format!("{log}.launch.sh")));
    return words;
}

/// The refusal one nonzero launcher status earns.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if (status === 3) return `${refused} exited ${status}: the launcher returned, but ${startRecord} never appeared, so '${name}' started none of ${log}.step.sh and nothing will write ${log}`;
/// return `${refused} exited ${status}: the launcher was refused, so '${name}' started none of ${log}.step.sh`;
/// ```
pub fn launcher_refusal(
    backend: &GuestScriptBackendWords,
    name: &str,
    log: &str,
    status: i32,
) -> String {
    let backend_words: String = backend.mvm_argument_words.join(" ");
    let refused: String = format!(
        "mvm {backend_words} exec {name} -- sh {}",
        backend.shared_file_path(&format!("{log}.launch.sh"))
    );
    if status == STEP_START_NEVER_RECORDED_STATUS {
        let start_record: String = step_start_record_path_of(log, backend);
        return format!(
            "{refused} exited {status}: the launcher returned, but {start_record} never appeared, so '{name}' started none of {log}.step.sh and nothing will write {log}"
        );
    }
    return format!(
        "{refused} exited {status}: the launcher was refused, so '{name}' started none of {log}.step.sh"
    );
}

/// Start one guest script detached from the command that starts it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function startDetachedGuestScript({ chosen, script, log, timeoutMilliseconds, nameCheck, backend }): Promise<void>
/// ```
pub fn start_detached_guest_script<Ensure, RunRequired, RunQuiet>(
    chosen: &GuestChosen,
    script: &str,
    log: &str,
    timeout_milliseconds: i64,
    name_check: GuestNameCheck,
    backend: &GuestScriptBackendWords,
    mut ensure: Ensure,
    mut run_required: RunRequired,
    mut run_quiet: RunQuiet,
) -> Result<(), GuestScriptRefusal>
where
    Ensure: FnMut(&GuestChosen, &GuestScriptBackendWords) -> Result<(), GuestScriptRefusal>,
    RunRequired: FnMut(&GuestStepCommandRequest) -> Result<(), GuestScriptRefusal>,
    RunQuiet: FnMut(&GuestQuietCommandRequest) -> Result<i32, GuestScriptRefusal>,
{
    let files = detached_script_files(
        chosen.name.as_str(),
        script,
        log,
        timeout_milliseconds,
        name_check,
        backend,
    );
    let step_path: String = join_posix(&[chosen.log_dir.clone(), format!("{log}.step.sh")]);
    write_script_file(step_path.as_str(), files.step.as_str())?;
    let launch_path: String = join_posix(&[chosen.log_dir.clone(), format!("{log}.launch.sh")]);
    write_script_file(launch_path.as_str(), files.launch.as_str())?;
    let push_log: String = format!("guest-push-{log}.log");
    for from in [step_path.as_str(), launch_path.as_str()] {
        ensure(chosen, backend)?;
        let request: GuestStepCommandRequest = GuestStepCommandRequest {
            log_directory: chosen.log_dir.clone(),
            program: String::from("mvm"),
            argument_words: push_into_shared_folder_argument_words(
                backend,
                chosen.name.as_str(),
                from,
            ),
            log: push_log.clone(),
            timeout_milliseconds: HOST_COMMAND_TIMEOUT_MS,
        };
        run_required(&request)?;
    }
    let launcher_request: GuestQuietCommandRequest = GuestQuietCommandRequest {
        program: String::from("mvm"),
        argument_words: detached_launcher_argument_words(backend, chosen.name.as_str(), log),
        timeout_milliseconds: HOST_COMMAND_TIMEOUT_MS,
    };
    let launcher_status: i32 = run_quiet(&launcher_request)?;
    if launcher_status != 0 {
        return Err(GuestScriptRefusal::guest_driver(launcher_refusal(
            backend,
            chosen.name.as_str(),
            log,
            launcher_status,
        )));
    }
    return Ok(());
}

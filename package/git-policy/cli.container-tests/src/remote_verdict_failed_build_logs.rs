//! Copying a rented gate's files off its machine:
//! one log at a time,
//! and the whole output of each build the gate log says failed.

/// Import the guest facts record naming the guest and the log folder written into.
use crate::guest_options_guest_facts::GuestFacts;
/// Import the names of the files a failed image build keeps on the machine.
use crate::remote_prepare_gate_images_failed_build::FAILED_BUILD_LOGS;
/// Import the gate's refusal type a pull answers with.
use crate::remote_verdict_error::RemoteVerdictError;
/// Import the machine operations trait the pull goes through.
use crate::remote_verdict_machine_operations::RemoteGateMachineOperations;
/// Import the log file pull that tries twice.
use crate::remote_verdict_run::pull_machine_log_file;
/// Import the folder on the machine where the gate's own logs stand.
use crate::remote_verdict_script_constants::RENTED_MACHINE_ROOT;
/// Import the guest backend record that spells the machine's words for reaching it.
use git_policy_rented_try::guest_options_backend::GuestBackend;
/// Import the POSIX path helper that joins a machine path and a host path.
use git_policy_rented_try::guest_script_host_paths::join_posix;

/// Which promised log could not be copied off the machine,
/// and why.
pub(crate) struct CallLogsFailure {
    /// The machine path of the log whose pull failed.
    pub(crate) path: String,
    /// The sentence about the failed pull or its missing host copy.
    pub(crate) detail: String,
}

/// Pull one log off the machine,
/// and name it when both tries fail.
pub(crate) fn read_one_log<Machine: RemoteGateMachineOperations + ?Sized>(
    machine: &Machine,
    chosen: &GuestFacts,
    backend: &GuestBackend,
    path: &str,
) -> Result<String, CallLogsFailure> {
    let pulled: Result<Option<String>, RemoteVerdictError> =
        pull_machine_log_file(machine, chosen, path, backend);
    return match pulled {
        Ok(Some(text)) => Ok(text),
        Ok(None) => Err(CallLogsFailure {
            path: path.to_owned(),
            detail: String::from("the pull command exited nonzero"),
        }),
        Err(error) => Err(CallLogsFailure {
            path: path.to_owned(),
            detail: String::from(error.message()),
        }),
    };
}

/// Copy into the call's log folder the whole output of each build the gate log says failed,
/// and answer where each stands on this computer.
///
/// The paths asked for are built from fixed names:
/// a gate log holds whatever a build printed,
/// so no path is read out of it.
pub(crate) fn keep_failed_builds<Machine: RemoteGateMachineOperations + ?Sized>(
    machine: &Machine,
    chosen: &GuestFacts,
    backend: &GuestBackend,
    gate_log: &str,
) -> Result<Vec<String>, CallLogsFailure> {
    let mut kept: Vec<String> = Vec::new();
    for name in FAILED_BUILD_LOGS {
        let path: String = join_posix(&[RENTED_MACHINE_ROOT.to_owned(), name.to_owned()]);
        // A build that did not fail wrote no file, and the gate log does not name it.
        if !gate_log.contains(path.as_str()) {
            continue;
        }
        let text: String = read_one_log(machine, chosen, backend, path.as_str())?;
        // The copy token keeps one call's file from writing over another's in the same folder.
        let local_path: String = join_posix(&[
            chosen.log_dir.clone(),
            format!("{}-{name}", machine.new_copy_token()),
        ]);
        if let Err(error) = std::fs::write(&local_path, text) {
            return Err(CallLogsFailure {
                path,
                detail: error.to_string(),
            });
        }
        kept.push(local_path);
    }
    return Ok(kept);
}

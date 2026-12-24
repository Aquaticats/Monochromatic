//! The steps one rented gate's call makes on the machine:
//! gate preparation,
//! the gate or checks script,
//! and copying one machine file onto the host.

/// Import the guest backend record that spells the machine's `mvm` words and shared folder.
use crate::guest_options_backend::GuestBackend;
/// Import the host command bound the machine file pull runs under.
use crate::guest_options_bounds::HOST_COMMAND_TIMEOUT_MS;
/// Import the guest facts record naming the guest and log folder each step works for.
use crate::guest_options_guest_facts::GuestFacts;
/// Import the POSIX path helpers that take a log file's base name and join its host path.
use crate::guest_script_host_paths::{
    basename_posix,
    join_posix,
};
/// Import the gate's refusal type the steps answer with.
use crate::remote_verdict_error::RemoteVerdictError;
/// Import the machine operations trait and its request and answer records every step calls.
use crate::remote_verdict_machine_operations::{
    GateScriptRequest,
    HostCommandAnswer,
    HostCommandRequest,
    RemoteGateMachineOperations,
    RunInMachineRequest,
};
/// Import the action,
/// preparation and snapshot timeouts and archive name the steps run under.
use crate::remote_verdict_script_constants::{
    CHECKS_ACTION_TIMEOUT_MS,
    GATE_ACTION_TIMEOUT_MS,
    GATE_PREPARE_TIMEOUT_MS,
    GATE_SNAPSHOT_ARCHIVE,
};
/// Import the fetched commit record that the gate or checks script checks out inside the machine.
use crate::rented_commit_source::RentedFetchedCommit;

/// The log name the gate preparation writes inside the shared folder.
pub const GATE_PREPARE_LOG: &str = "rented-gate-prepare.log";

/// The delete command a person types to end one machine.
pub fn delete_request_of(
    name: &str,
    remove_words: &[String],
) -> String {
    return format!("mvm {} destroy {name}", remove_words.join(" "));
}

/// The stream log name one call's token carries.
pub fn gate_stream_log_of(call_token: &str) -> String {
    return format!("rented-gate-stream-{call_token}.log");
}

/// Install what a gate needs on top of the shared preparation.
pub fn prepare_the_gate<Machine: RemoteGateMachineOperations + ?Sized>(
    machine: &Machine,
    chosen: &GuestFacts,
    backend: &GuestBackend,
) -> Result<(), RemoteVerdictError> {
    let script: String = machine.gate_preparation_script()?;
    let status: i32 = machine.run_in_the_machine(&RunInMachineRequest {
        chosen,
        backend,
        script: script.as_str(),
        log: GATE_PREPARE_LOG,
        timeout_milliseconds: GATE_PREPARE_TIMEOUT_MS,
    })?;
    if status != 0 {
        return Err(RemoteVerdictError::rented_machine(format!(
            "preparing a gate on '{}' exited {status}; see {GATE_PREPARE_LOG} in the machine's shared folder, or delete the machine with {}",
            chosen.name,
            delete_request_of(chosen.name.as_str(), backend.mvm_argument_words.as_slice())
        )));
    }
    return Ok(());
}

/// Run the whole gate without the package's checks,
/// which run on a machine of their own.
pub fn run_the_gate_without_checks<Machine: RemoteGateMachineOperations + ?Sized>(
    machine: &Machine,
    chosen: &GuestFacts,
    checks_deadline_seconds: f64,
    backend: &GuestBackend,
    fetched_commit: Option<&RentedFetchedCommit>,
    ready_program: Option<&str>,
) -> Result<i32, RemoteVerdictError> {
    // `format!` builds an owned `String`,
    // as a TS template string does.
    let archive_path: String = format!("{}/{}", backend.guest_shared_folder, GATE_SNAPSHOT_ARCHIVE);
    // `?` returns the error at once;
    // `&` lends each value for the call.
    let script: String = machine.gate_script_without_checks(&GateScriptRequest {
        archive_path: archive_path.as_str(),
        checks_deadline_seconds,
        fetched_commit,
        ready_program,
    })?;
    let log: String = gate_stream_log_of(machine.new_call_token().as_str());
    return machine.run_in_the_machine(&RunInMachineRequest {
        chosen,
        backend,
        script: script.as_str(),
        log: log.as_str(),
        timeout_milliseconds: GATE_ACTION_TIMEOUT_MS,
    });
}

/// Run the checks of a call that runs beside a gate.
pub fn run_the_checks_beside_a_gate<Machine: RemoteGateMachineOperations + ?Sized>(
    machine: &Machine,
    chosen: &GuestFacts,
    checks_deadline_seconds: f64,
    backend: &GuestBackend,
    fetched_commit: Option<&RentedFetchedCommit>,
) -> Result<i32, RemoteVerdictError> {
    let archive_path: String = format!("{}/{}", backend.guest_shared_folder, GATE_SNAPSHOT_ARCHIVE);
    let script: String = machine.checks_script_beside_a_gate(&GateScriptRequest {
        archive_path: archive_path.as_str(),
        checks_deadline_seconds,
        fetched_commit,
        ready_program: None,
    })?;
    let log: String = gate_stream_log_of(machine.new_call_token().as_str());
    return machine.run_in_the_machine(&RunInMachineRequest {
        chosen,
        backend,
        script: script.as_str(),
        log: log.as_str(),
        timeout_milliseconds: CHECKS_ACTION_TIMEOUT_MS,
    });
}

/// Run one whole gate in the machine and answer the status it ended with.
pub fn run_the_gate<Machine: RemoteGateMachineOperations + ?Sized>(
    machine: &Machine,
    chosen: &GuestFacts,
    checks_deadline_seconds: f64,
    backend: &GuestBackend,
    call_token: Option<&str>,
    fetched_commit: Option<&RentedFetchedCommit>,
    ready_program: Option<&str>,
) -> Result<i32, RemoteVerdictError> {
    let token: String = match call_token {
        Some(given) => given.to_string(),
        None => machine.new_call_token(),
    };
    let archive_path: String = format!(
        "{}/{}",
        backend.guest_shared_folder, GATE_SNAPSHOT_ARCHIVE
    );
    let script: String = machine.gate_script(&GateScriptRequest {
        archive_path: archive_path.as_str(),
        checks_deadline_seconds,
        fetched_commit,
        ready_program,
    })?;
    let log: String = gate_stream_log_of(token.as_str());
    return machine.run_in_the_machine(&RunInMachineRequest {
        chosen,
        backend,
        script: script.as_str(),
        log: log.as_str(),
        timeout_milliseconds: GATE_ACTION_TIMEOUT_MS,
    });
}

/// Run only the Rust checks in the machine.
pub fn run_the_checks<Machine: RemoteGateMachineOperations + ?Sized>(
    machine: &Machine,
    chosen: &GuestFacts,
    checks_deadline_seconds: f64,
    backend: &GuestBackend,
    call_token: Option<&str>,
    fetched_commit: Option<&RentedFetchedCommit>,
) -> Result<i32, RemoteVerdictError> {
    let token: String = match call_token {
        Some(given) => given.to_string(),
        None => machine.new_call_token(),
    };
    let archive_path: String = format!(
        "{}/{}",
        backend.guest_shared_folder, GATE_SNAPSHOT_ARCHIVE
    );
    let script: String = machine.checks_script(&GateScriptRequest {
        archive_path: archive_path.as_str(),
        checks_deadline_seconds,
        fetched_commit,
        ready_program: None,
    })?;
    let log: String = gate_stream_log_of(token.as_str());
    return machine.run_in_the_machine(&RunInMachineRequest {
        chosen,
        backend,
        script: script.as_str(),
        log: log.as_str(),
        timeout_milliseconds: CHECKS_ACTION_TIMEOUT_MS,
    });
}

/// Copy one file out of the machine into a unique host path and read it once.
/// Answer `None` when the pull command itself failed.
pub fn pull_machine_file_once<Machine: RemoteGateMachineOperations + ?Sized>(
    machine: &Machine,
    chosen: &GuestFacts,
    path: &str,
    backend: &GuestBackend,
) -> Result<Option<String>, RemoteVerdictError> {
    let host_path: String = join_posix(&[
        chosen.log_dir.clone(),
        format!(
            "pulled-{}-{}",
            machine.new_copy_token(),
            basename_posix(path)
        ),
    ]);
    let mut args: Vec<String> = backend.mvm_argument_words.clone();
    args.push(String::from("pull"));
    args.push(chosen.name.clone());
    args.push(path.to_string());
    args.push(host_path.clone());
    let answer: HostCommandAnswer = machine.host_command(&HostCommandRequest {
        command: String::from("mvm"),
        args,
        timeout_milliseconds: HOST_COMMAND_TIMEOUT_MS,
    });
    if answer.status != 0 {
        let _removed = std::fs::remove_file(&host_path);
        return Ok(None);
    }
    let read: Result<Vec<u8>, std::io::Error> = std::fs::read(&host_path);
    let removed: Result<(), std::io::Error> = std::fs::remove_file(&host_path);
    let bytes: Vec<u8> = match read {
        Ok(found) => found,
        Err(error) => return Err(RemoteVerdictError::plain(error.to_string())),
    };
    if let Err(error) = removed {
        return Err(RemoteVerdictError::plain(error.to_string()));
    }
    return Ok(Some(String::from_utf8_lossy(bytes.as_slice()).into_owned()));
}

/// Copy one file out of the machine into a unique host path,
/// read it,
/// and remove the copy.
pub fn read_machine_file<Machine: RemoteGateMachineOperations + ?Sized>(
    machine: &Machine,
    chosen: &GuestFacts,
    path: &str,
    backend: &GuestBackend,
) -> Result<String, RemoteVerdictError> {
    let pulled: Option<String> = pull_machine_file_once(machine, chosen, path, backend)?;
    return Ok(pulled.unwrap_or_default());
}

/// Copy one log out of the machine,
/// trying its pull once more when the first fails.
pub fn pull_machine_log_file<Machine: RemoteGateMachineOperations + ?Sized>(
    machine: &Machine,
    chosen: &GuestFacts,
    path: &str,
    backend: &GuestBackend,
) -> Result<Option<String>, RemoteVerdictError> {
    let first: Option<String> = pull_machine_file_once(machine, chosen, path, backend)?;
    if first.is_some() {
        return Ok(first);
    }
    return pull_machine_file_once(machine, chosen, path, backend);
}

//! What:
//! Starts the automatic cleaning as a transient service unit of the account's user manager.
//! Why:
//! Nothing is installed:
//! a call of podman asks the manager for a transient unit and goes on without waiting for it.
//! The unit carries the limits measured for the old installed unit,
//! `KillMode=process`,
//! and only the manager's own environment.

/// Import the process-environment module for the user id and the command runner.
use std::env;
/// Import the owned operating-system text type.
use std::ffi::OsString;
/// Import the file-system call that asks whether the manager's socket exists.
use std::fs;
/// Import the socket-kind check of the manager's private socket.
use std::os::unix::fs::FileTypeExt;
/// Import the borrowed and owned path types.
use std::path::{
    Path,
    PathBuf,
};
/// Import the child standard-stream targets.
use std::process::Stdio;
/// Import the builder of a child process.
use std::process::Command;
/// Import the wall clock that names one transient unit.
use std::time::{
    SystemTime,
    UNIX_EPOCH,
};

/// Import this account's effective user id.
use crate::this_account::own_uid;

/// Import the claim type and the state steps of the start protocol.
use super::service_state::{
    ClaimOutcome,
    automatic_cleaning_is_off,
    note_a_use_and_claim_the_start,
};
/// Import the measured limits of the old installed service unit.
use crate::lean::service_units::{
    DISK_WEIGHT,
    KILL_MODE,
    MEMORY_MAXIMUM_BYTES,
    NICE_LEVEL,
    PROCESSOR_QUOTA_PERCENT,
    TASKS_MAXIMUM,
};

/// The real Podman a pass of the service runs.
/// The plan says a pass calls `/usr/bin/podman` and never the shadow in front.
pub const REAL_PODMAN_PROGRAM: &str = "/usr/bin/podman";

/// The unit name prefix every transient service unit carries.
/// The suffix separates one start from the next after the service ended,
/// because the manager refuses a second unit with the name of one it still holds.
pub const UNIT_NAME_PREFIX: &str = "podman-shadow-lean-";

/// The hidden subcommand that runs the service loop.
pub const SERVICE_SUBCOMMAND: &str = "service-run";

/// The description the manager shows for the transient service unit.
pub const UNIT_DESCRIPTION: &str =
    "Remove what Podman leaves behind while podman is used (podman-shadow automatic cleaning)";

/// What:
/// `manager_socket` is the private socket of this account's user manager.
/// Why:
/// The call checks that it exists before it asks for a transient unit,
/// so on a computer with no user manager it starts no program and says nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const managerSocket = (uid: number): string => `/run/user/${uid}/systemd/private`;
/// ```
pub fn manager_socket(uid: u32) -> PathBuf {
    return PathBuf::from(format!("/run/user/{uid}/systemd/private"));
}

/// What:
/// `manager_is_there` says whether the private socket of this account's manager is a socket.
/// Why:
/// Without a manager the call goes on without a word and without waiting.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const managerIsThere = (uid: number): boolean => { try { return statSync(managerSocket(uid)).isSocket(); } catch { return false; } };
/// ```
pub fn manager_is_there(uid: u32) -> bool {
    return fs::metadata(manager_socket(uid))
        .map(|metadata| return metadata.file_type().is_socket())
        .unwrap_or(false);
}

/// What:
/// `unit_name_of` builds the transient unit name of one start.
/// Why:
/// A start right after the service ended needs a name the manager no longer holds,
/// and the prefix stays the same so a person can stop or read all of them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const unitNameOf = (pid: number, now: SystemTime): string => `podman-shadow-lean-${pid}-${nowNs}.service`;
/// ```
pub fn unit_name_of(
    pid: u32,
    now: SystemTime,
) -> String {
    let nanos: u128 = now
        .duration_since(UNIX_EPOCH)
        .map(|since| return since.as_nanos())
        .unwrap_or(0);
    return format!("{UNIT_NAME_PREFIX}{pid}-{nanos}.service");
}

/// What:
/// `systemd_run_arguments` builds the manager request for one transient service unit.
/// Why:
/// The properties are the limits of the old installed unit beside their measurements,
/// `KillMode=process` leaves Podman's pause process alone,
/// no `--setenv` is given so the unit runs with only the manager's own environment,
/// and the pass program is named whole so a caller's environment never changes it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const systemdRunArguments = (program: string, unit: string): string[] => ['--user', '--no-ask-password', '--no-block', '--quiet', '--collect', `--unit=${unit}`, `--description=${description}`, ...properties, '--expand-environment=no', '--', program, 'lean', 'service-run'];
/// ```
pub fn systemd_run_arguments(
    program: &Path,
    unit: &str,
) -> Result<Vec<OsString>, String> {
    let program_text: &str = program
        .to_str()
        .ok_or_else(|| return format!("{} is not valid UTF-8", program.display()))?;
    let mut arguments: Vec<OsString> = vec![
        OsString::from("--user"),
        OsString::from("--no-ask-password"),
        OsString::from("--no-block"),
        OsString::from("--quiet"),
        OsString::from("--collect"),
        OsString::from(format!("--unit={unit}")),
        OsString::from(format!("--description={UNIT_DESCRIPTION}")),
        OsString::from(format!("--property=KillMode={KILL_MODE}")),
        OsString::from(format!("--property=MemoryMax={MEMORY_MAXIMUM_BYTES}")),
        OsString::from(format!("--property=TasksMax={TASKS_MAXIMUM}")),
        OsString::from(format!(
            "--property=CPUQuota={PROCESSOR_QUOTA_PERCENT}%"
        )),
        OsString::from(format!("--property=IOWeight={DISK_WEIGHT}")),
        OsString::from(format!("--property=Nice={NICE_LEVEL}")),
        OsString::from("--property=IOSchedulingClass=idle"),
        OsString::from("--expand-environment=no"),
        OsString::from("--"),
        OsString::from(program_text),
        OsString::from("lean"),
        OsString::from(SERVICE_SUBCOMMAND),
    ];
    arguments.shrink_to_fit();
    return Ok(arguments);
}

/// What:
/// `spawn_the_service` starts `systemd-run` and does not wait for it.
/// Why:
/// The start of the unit never stands between a person and podman;
/// standard streams go to nowhere so the call prints nothing of the manager's answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function spawnTheService(arguments: string[]): void { spawn('systemd-run', arguments, { stdio: 'ignore', detached: false }).unref(); }
/// ```
pub fn spawn_the_service(arguments: &[OsString]) -> Result<(), String> {
    let mut command: Command = Command::new("systemd-run");
    command.args(arguments);
    command
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    let _child: std::process::Child = command
        .spawn()
        .map_err(|error| return format!("systemd-run: {error}"))?;
    return Ok(());
}

/// What:
/// `start_the_service_for` starts the transient service for `program` when this call claimed the start and a manager
/// answers,
/// and answers the unit name it asked for.
/// Why:
/// Every failure is silent:
/// without a manager or when `systemd-run` cannot start,
/// the call goes on to podman without a word and without waiting.
/// The tests of a real manager call it with the built program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function startTheServiceFor(program: string, claim: ClaimOutcome): string | undefined { if (claim !== 'start' || !managerIsThere(ownUid())) return undefined; const unit = unitNameOf(process.pid, new Date()); spawnTheService(systemdRunArguments(program, unit)); return unit; }
/// ```
pub fn start_the_service_for(
    program: &Path,
    claim: ClaimOutcome,
) -> Option<String> {
    if claim != ClaimOutcome::Start || !manager_is_there(own_uid()) {
        return None;
    }
    let unit: String = unit_name_of(std::process::id(), SystemTime::now());
    let arguments: Vec<OsString> = systemd_run_arguments(program, unit.as_str()).ok()?;
    spawn_the_service(arguments.as_slice()).ok()?;
    return Some(unit);
}

/// What:
/// `start_the_service_when_needed` starts the transient service of this program when this call claimed the start.
/// Why:
/// A shadow call starts the service without knowing its unit name and ignores every failure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function startTheServiceWhenNeeded(claim: ClaimOutcome): void { if (claim !== 'start') return; const program = process.execPath; startTheServiceFor(program, claim); }
/// ```
pub fn start_the_service_when_needed(claim: ClaimOutcome) {
    if claim != ClaimOutcome::Start {
        return;
    }
    let Ok(program) = env::current_exe() else {
        return;
    };
    let _unit: Option<String> = start_the_service_for(program.as_path(), claim);
}

/// What:
/// `after_a_call_that_leaves_things` records the call's use and starts the service when the call is on the person's own
/// storage and the off file is not there.
/// Why:
/// One function carries the whole call-side step after the storage question,
/// so a test inside a real user manager drives the same code the shadow runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function afterACallThatLeavesThings(state: string, ownStorage: boolean, program: string, now: Date): string | undefined { if (!ownStorage || automaticCleaningIsOff(state)) return undefined; const claim = noteAUseAndClaimTheStart(state, now, noStop); return startTheServiceFor(program, claim); }
/// ```
pub fn after_a_call_that_leaves_things(
    state: &Path,
    own_storage: bool,
    program: &Path,
    now: SystemTime,
) -> Option<String> {
    if !own_storage || automatic_cleaning_is_off(state) {
        return None;
    }
    let claim: ClaimOutcome =
        note_a_use_and_claim_the_start(state, now, &mut |_| return false).ok()?;
    return start_the_service_for(program, claim);
}

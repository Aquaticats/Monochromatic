//! What:
//!  One poll of the gate container peak reader:
//!  its log's new evidence,
//!  each role's container ID and sample,
//!  and the JSON line each sample becomes.
//! Why:
//!  The gate containers are removed when they end,
//!  so their figures are read while they run,
//!  and a reading that lost a part of the one before it never becomes a line.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! pollOnce({ state, recording, roles });
//! ```

/// Import the operating system's absent-file answer.
use crate::scope_accounting_file_error_codes::is_missing;
/// Import the container scope path builder.
use crate::gate_measurements_cgroup_path::container_cgroup_path_of;
/// Import the cgroup memory reader and its read type.
use crate::gate_measurements_cgroup_memory::read_container_memory;
/// Import the evidence directory,
/// appended log text and container ID readers.
use crate::gate_measurements_evidence::{
    appended_log_text,
    evidence_directory_of,
    read_container_id,
};
/// Import the memory poll interval.
use crate::gate_measurements_memory::GATE_MEMORY_POLL_MILLISECONDS;
/// Import the process reader,
/// its record and its poll interval.
use crate::gate_measurements_processes::{
    ContainerProcess,
    GATE_PROCESS_POLL_MILLISECONDS,
    container_processes,
};
/// Import the recording,
/// state and peak line records.
use crate::gate_measurements_peaks_types::{
    CARRIED_LINE_LIMIT,
    GatePeakRecording,
    NAMED_PROCESSES_PER_SAMPLE,
    PeakLine,
    PeakState,
};
/// Import the memory sample,
/// reading and role types.
use crate::gate_measurements_types::{
    ContainerMemoryRead,
    ContainerMemorySample,
    GateContainerRole,
};
/// Import filesystem opening for appending one JSON line.
use std::fs::OpenOptions;
/// Import input/output error and writing.
use std::io::{
    self,
    Write,
};
/// Import path type for the scope a role's processes are read from.
use std::path::Path;
/// Import the sleep duration used between polls.
use std::time::Duration;

/// Read the wall clock in milliseconds since the Unix epoch.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Date.now()
/// ```
pub fn now_milliseconds() -> u64 {
    let read = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH);
    return match read {
        Ok(duration) => u64::try_from(duration.as_millis()).unwrap_or(u64::MAX),
        Err(_) => 0,
    };
}

/// The heaviest processes of one running container,
/// read at most once per process interval.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function processesOfRole({ state, role, recording })
/// ```
fn processes_of_role(
    state: &mut PeakState,
    role: GateContainerRole,
    recording: &GatePeakRecording,
    now_ms: u64,
    read_processes: &mut dyn FnMut(&Path, usize) -> io::Result<Vec<ContainerProcess>>,
) -> io::Result<Vec<ContainerProcess>> {
    let interval: u64 = recording
        .process_interval_milliseconds
        .unwrap_or(GATE_PROCESS_POLL_MILLISECONDS);
    let last_read_at: u64 = state.processes_read_at.get(&role).copied().unwrap_or(0);
    let elapsed: i128 = i128::from(now_ms) - i128::from(last_read_at);
    if elapsed < i128::from(interval) {
        return Ok(Vec::new());
    }
    state.processes_read_at.insert(role, now_ms);
    let container_id: &str = match state.ids.get(&role) {
        Some(found) => found.as_str(),
        None => "",
    };
    let cgroup_path = container_cgroup_path_of(
        container_id,
        recording.root.as_deref(),
        recording.user_id,
    );
    let found: Vec<ContainerProcess> = match read_processes(
        &cgroup_path,
        NAMED_PROCESSES_PER_SAMPLE,
    ) {
        Ok(found) => found,
        Err(error) => {
            if is_missing(&error) {
                return Ok(Vec::new());
            }
            return Err(error);
        }
    };
    return Ok(found);
}

/// Append one JSON line for one role's sample.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function writeLine({ state, recording, role, sample, end })
/// ```
fn write_peak_line(
    state: &mut PeakState,
    recording: &GatePeakRecording,
    role: GateContainerRole,
    sample: &ContainerMemorySample,
    end: bool,
    now_ms: u64,
    read_processes: &mut dyn FnMut(&Path, usize) -> io::Result<Vec<ContainerProcess>>,
) -> io::Result<()> {
    let processes: Vec<ContainerProcess> = if end {
        Vec::new()
    } else {
        processes_of_role(state, role, recording, now_ms, read_processes)?
    };
    let cgroup_text: String = sample.cgroup_path.to_string_lossy().into_owned();
    let line = PeakLine {
        role: role.as_str(),
        end,
        cgroup_path: cgroup_text.as_str(),
        read_at: sample.read_at.as_str(),
        stat: &sample.stat,
        events: &sample.events,
        current_bytes: sample.current_bytes,
        peak_bytes: sample.peak_bytes,
        max_bytes: sample.max_bytes,
        swap_current_bytes: sample.swap_current_bytes,
        swap_max_bytes: sample.swap_max_bytes,
        pids_current: sample.pids_current,
        pids_peak: sample.pids_peak,
        processes: processes.as_slice(),
    };
    let json: String = match serde_json::to_string(&line) {
        Ok(found) => found,
        Err(error) => return Err(io::Error::other(error)),
    };
    let mut file = OpenOptions::new()
        .create(true)
        .append(true)
        .open(&recording.out_path)?;
    file.write_all(json.as_bytes())?;
    file.write_all(b"\n")?;
    return Ok(());
}

/// Read one role's container once and write the line this sample becomes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function readRoleOnce({ state, recording, role })
/// ```
fn read_role_once(
    state: &mut PeakState,
    recording: &GatePeakRecording,
    role: GateContainerRole,
    now_ms: u64,
    read_processes: &mut dyn FnMut(&Path, usize) -> io::Result<Vec<ContainerProcess>>,
) -> io::Result<()> {
    if state.ended.contains(&role) {
        return Ok(());
    }
    let read_id: Option<String> = read_container_id(state.evidence.as_deref(), role)?;
    if let Some(found) = read_id {
        state.ids.insert(role, found);
    }
    let container_id: String = match state.ids.get(&role) {
        Some(found) => found.clone(),
        None => return Ok(()),
    };
    let cgroup_path = container_cgroup_path_of(
        container_id.as_str(),
        recording.root.as_deref(),
        recording.user_id,
    );
    let replaces: ContainerMemoryRead = match state.last_samples.get(&role) {
        Some(previous) => ContainerMemoryRead::Sample(Box::new(previous.clone())),
        None => ContainerMemoryRead::CgroupNotThere,
    };
    let sample: ContainerMemoryRead = read_container_memory(&cgroup_path, &replaces)?;
    match sample {
        ContainerMemoryRead::Sample(found) => {
            let sample_value: ContainerMemorySample = *found;
            state.last_samples.insert(role, sample_value.clone());
            write_peak_line(
                state,
                recording,
                role,
                &sample_value,
                false,
                now_ms,
                read_processes,
            )?;
            state.samples += 1;
            return Ok(());
        }
        ContainerMemoryRead::ReadingNotWhole => {
            return Ok(());
        }
        ContainerMemoryRead::CgroupNotThere => {
            let last_sample: ContainerMemorySample = match state.last_samples.get(&role) {
                Some(previous) => previous.clone(),
                None => return Ok(()),
            };
            write_peak_line(
                state,
                recording,
                role,
                &last_sample,
                true,
                now_ms,
                read_processes,
            )?;
            state.ended.insert(role);
            return Ok(());
        }
    }
}

/// Read every role's container once,
/// with the clock,
/// process reader and pause supplied by the caller.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function pollOnce({ state, recording, roles })
/// ```
pub fn poll_once_with(
    state: &mut PeakState,
    recording: &GatePeakRecording,
    roles: &[GateContainerRole],
    now_ms: &mut dyn FnMut() -> u64,
    read_processes: &mut dyn FnMut(&Path, usize) -> io::Result<Vec<ContainerProcess>>,
    pause: &mut dyn FnMut(u64),
) -> io::Result<()> {
    if state.evidence.is_none() {
        let appended = appended_log_text(&recording.log_path, state.log_read)?;
        state.log_read = appended.from_byte;
        let searched: String = format!("{}{}", state.carried, appended.text);
        state.evidence = evidence_directory_of(&searched);
        let carried_start: usize = match searched.rfind('\n') {
            Some(index) => index + 1,
            None => 0,
        };
        let next_carried: String = searched[carried_start..].to_string();
        let carried_length: usize = next_carried.encode_utf16().count();
        if carried_length > CARRIED_LINE_LIMIT {
            state.carried = String::new();
        } else {
            state.carried = next_carried;
        }
    }
    let poll_now: u64 = now_ms();
    for role in roles {
        read_role_once(state, recording, *role, poll_now, read_processes)?;
    }
    let interval: u64 = recording
        .interval_milliseconds
        .unwrap_or(GATE_MEMORY_POLL_MILLISECONDS);
    pause(interval);
    return Ok(());
}

/// Read every role's container once and wait one interval.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await pollOnce({ state, recording, roles });
/// ```
pub fn poll_once(
    state: &mut PeakState,
    recording: &GatePeakRecording,
    roles: &[GateContainerRole],
) -> io::Result<()> {
    let mut now = || return now_milliseconds();
    let mut read_processes = |cgroup_path: &Path, count: usize| {
        return container_processes(cgroup_path, count);
    };
    let mut pause = |milliseconds: u64| {
        return std::thread::sleep(Duration::from_millis(milliseconds));
    };
    return poll_once_with(
        state,
        recording,
        roles,
        &mut now,
        &mut read_processes,
        &mut pause,
    );
}

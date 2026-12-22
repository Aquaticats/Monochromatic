//! What:
//!  Record one gate run's containers while they run,
//!  until every watched role's scope has gone or the deadline comes.
//! Why:
//!  The gate containers are removed when they end,
//!  so a measurement of the gate's own containers polls their scopes while they run
//!  and reports which roles answered and which were still running at the deadline.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! await recordGateContainerPeaks({ logPath, outPath, deadlineMilliseconds });
//! ```

/// Import the evidence roles list.
use crate::gate_measurements_evidence::GATE_PEAK_ROLES;
/// Import the process reader and its record.
use crate::gate_measurements_processes::{
    ContainerProcess,
    container_processes,
};
/// Import the peak state,
/// recording and outcome records.
use crate::gate_measurements_peaks_types::{
    GatePeakOutcome,
    GatePeakRecording,
    PeakState,
};
/// Import the poll step and wall clock.
use crate::gate_measurements_peaks_reading::{
    now_milliseconds,
    poll_once_with,
};
/// Import the container role type.
use crate::gate_measurements_types::GateContainerRole;
/// Import input/output error and path type for the injected process reader.
use std::io;
/// Import path type for the scope a role's processes are read from.
use std::path::Path;
/// Import the interval sleep duration.
use std::time::Duration;

/// Record one gate run's containers,
/// with the clock,
/// process reader and pause supplied by the caller.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await recordGateContainerPeaks(recording);
/// ```
pub fn record_gate_container_peaks_with(
    recording: &GatePeakRecording,
    now_ms: &mut dyn FnMut() -> u64,
    read_processes: &mut dyn FnMut(&Path, usize) -> io::Result<Vec<ContainerProcess>>,
    pause: &mut dyn FnMut(u64),
) -> io::Result<GatePeakOutcome> {
    let deadline: u64 = now_ms().saturating_add(recording.deadline_milliseconds);
    let roles: Vec<GateContainerRole> = match &recording.roles {
        Some(found) => found.clone(),
        None => GATE_PEAK_ROLES.to_vec(),
    };
    let mut state: PeakState = PeakState::new();
    loop {
        poll_once_with(
            &mut state,
            recording,
            roles.as_slice(),
            now_ms,
            read_processes,
            pause,
        )?;
        if state.ended.len() >= roles.len() {
            break;
        }
        if now_ms() > deadline {
            break;
        }
    }
    let mut roles_read: Vec<GateContainerRole> = Vec::new();
    let mut roles_still_running: Vec<GateContainerRole> = Vec::new();
    for role in &roles {
        if state.last_samples.contains_key(role) {
            roles_read.push(*role);
        }
        if !state.ended.contains(role) {
            roles_still_running.push(*role);
        }
    }
    return Ok(GatePeakOutcome {
        samples: state.samples,
        roles_read,
        roles_still_running,
    });
}

/// Record one gate run's containers while they run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await recordGateContainerPeaks(recording);
/// ```
pub fn record_gate_container_peaks(
    recording: &GatePeakRecording
) -> io::Result<GatePeakOutcome> {
    let mut now = || return now_milliseconds();
    let mut read_processes = |cgroup_path: &Path, count: usize| {
        return container_processes(cgroup_path, count);
    };
    let mut pause = |milliseconds: u64| {
        return std::thread::sleep(Duration::from_millis(milliseconds));
    };
    return record_gate_container_peaks_with(
        recording,
        &mut now,
        &mut read_processes,
        &mut pause,
    );
}

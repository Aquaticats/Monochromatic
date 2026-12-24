//! What:
//!  The records one gate peak recording keeps between polls and prints as JSON lines.
//! Why:
//!  The peak reader follows both gate containers,
//!  remembers each role's ID and last whole sample,
//!  and writes one typed line per sample.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type PeakState = { logRead: number; evidence: string | typeof NO_EVIDENCE_DIRECTORY; ... };
//! type GatePeakRecording = { logPath: string; outPath: string; ... };
//! type GatePeakOutcome = { samples: number; rolesRead: ...; rolesStillRunning: ... };
//! ```

/// Import the process record written beside a sample.
use crate::gate_measurements_processes::ContainerProcess;
/// Import the container role and memory sample types.
use crate::gate_measurements_types::{
    ContainerMemorySample,
    GateContainerRole,
    NamedCounters,
};
/// Import the ordered maps and set used by the recording state.
use std::collections::{
    BTreeMap,
    BTreeSet,
};
/// Import path types naming the log,
/// output and cgroup root.
use std::path::PathBuf;

/// How many of a container's heaviest processes one sample names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const namedProcessesPerSample = 8;
/// ```
pub const NAMED_PROCESSES_PER_SAMPLE: usize = 8;
/// Longest partial log line carried from one read to the next,
/// in UTF-16 code units.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const carriedLineLimit = 4_096;
/// ```
pub const CARRIED_LINE_LIMIT: usize = 4_096;

/// Everything one run of the peak reader keeps between two polls.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PeakState = { logRead: number; evidence: string | typeof NO_EVIDENCE_DIRECTORY; carried: string; ids: Map; lastSamples: Map; ended: Set; processesReadAt: Map; samples: number };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PeakState {
    /// Where the log has been read up to.
    pub log_read: u64,
    /// The evidence directory the log named,
    /// or nothing yet.
    pub evidence: Option<String>,
    /// The last line the log held that no newline ended yet.
    pub carried: String,
    /// The ID of each role's container.
    pub ids: BTreeMap<GateContainerRole, String>,
    /// The last whole figures each role's scope gave.
    pub last_samples: BTreeMap<GateContainerRole, ContainerMemorySample>,
    /// The roles whose scope was read and has gone since.
    pub ended: BTreeSet<GateContainerRole>,
    /// The last moment each role's processes were read.
    pub processes_read_at: BTreeMap<GateContainerRole, u64>,
    /// How many sample lines were written.
    pub samples: u64,
}

/// Methods starting one empty state per run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const state: PeakState = { logRead: 0, evidence: NO_EVIDENCE_DIRECTORY, carried: '', ids: new Map(), lastSamples: new Map(), ended: new Set(), processesReadAt: new Map(), samples: 0 };
/// ```
impl PeakState {
    /// Build the empty state one recording starts from.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { logRead: 0, evidence: NO_EVIDENCE_DIRECTORY, ... }
    /// ```
    pub fn new() -> PeakState {
        return PeakState {
            log_read: 0,
            evidence: None,
            carried: String::new(),
            ids: BTreeMap::new(),
            last_samples: BTreeMap::new(),
            ended: BTreeSet::new(),
            processes_read_at: BTreeMap::new(),
            samples: 0,
        };
    }
}

/// Build the empty state a default caller starts from.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// PeakState.new()
/// ```
impl Default for PeakState {
    /// Build the same empty state `PeakState::new` builds.
    fn default() -> PeakState {
        return PeakState::new();
    }
}

/// What one run of the peak reader is told.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type GatePeakRecording = { logPath: string; outPath: string; root?: string; userId?: number; intervalMilliseconds?: number; processIntervalMilliseconds?: number; deadlineMilliseconds: number; roles?: GateContainerRole[] };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GatePeakRecording {
    /// The gate's log,
    /// where the run's evidence directory is named.
    pub log_path: PathBuf,
    /// The file one JSON line per sample is appended to.
    pub out_path: PathBuf,
    /// The cgroup hierarchy's root.
    pub root: Option<PathBuf>,
    /// The account whose user manager runs the containers.
    pub user_id: Option<u32>,
    /// How long between two samples of one container.
    pub interval_milliseconds: Option<u64>,
    /// How long between two reads of a container's processes.
    pub process_interval_milliseconds: Option<u64>,
    /// When this stops even if a container is still running.
    pub deadline_milliseconds: u64,
    /// The containers to watch.
    pub roles: Option<Vec<GateContainerRole>>,
}

/// What one run of this reader found.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type GatePeakOutcome = { samples: number; rolesRead: GateContainerRole[]; rolesStillRunning: GateContainerRole[] };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GatePeakOutcome {
    /// How many sample lines it wrote.
    pub samples: u64,
    /// The roles whose scope gave at least one sample.
    pub roles_read: Vec<GateContainerRole>,
    /// The roles it was still watching when its deadline came.
    pub roles_still_running: Vec<GateContainerRole>,
}

/// One JSON line written for a role's sample.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.stringify({ role, end, ...sample, processes })
/// ```
#[derive(serde::Serialize)]
pub struct PeakLine<'sample> {
    /// The role the line is about.
    pub role: &'static str,
    /// Whether this is the last line that role's scope gives.
    pub end: bool,
    /// The scope the figures came from.
    #[serde(rename = "cgroupPath")]
    pub cgroup_path: &'sample str,
    /// When the figures were read,
    /// in ISO 8601.
    #[serde(rename = "readAt")]
    pub read_at: &'sample str,
    /// The counters of `memory.stat`.
    pub stat: &'sample NamedCounters,
    /// The counters of `memory.events`.
    pub events: &'sample NamedCounters,
    /// Memory charged now,
    /// when the kernel wrote the figure.
    #[serde(rename = "currentBytes", skip_serializing_if = "Option::is_none")]
    pub current_bytes: Option<u64>,
    /// The highest charge,
    /// when the kernel wrote the figure.
    #[serde(rename = "peakBytes", skip_serializing_if = "Option::is_none")]
    pub peak_bytes: Option<u64>,
    /// The memory bound,
    /// when the kernel wrote the figure.
    #[serde(rename = "maxBytes", skip_serializing_if = "Option::is_none")]
    pub max_bytes: Option<u64>,
    /// Swap charged now,
    /// when the kernel wrote the figure.
    #[serde(rename = "swapCurrentBytes", skip_serializing_if = "Option::is_none")]
    pub swap_current_bytes: Option<u64>,
    /// The swap bound,
    /// when the kernel wrote the figure.
    #[serde(rename = "swapMaxBytes", skip_serializing_if = "Option::is_none")]
    pub swap_max_bytes: Option<u64>,
    /// Processes in the group now,
    /// when the kernel wrote the figure.
    #[serde(rename = "pidsCurrent", skip_serializing_if = "Option::is_none")]
    pub pids_current: Option<u64>,
    /// The most processes the group held,
    /// when the kernel wrote the figure.
    #[serde(rename = "pidsPeak", skip_serializing_if = "Option::is_none")]
    pub pids_peak: Option<u64>,
    /// The heaviest processes named beside the figures.
    pub processes: &'sample [ContainerProcess],
}

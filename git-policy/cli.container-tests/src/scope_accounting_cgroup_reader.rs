//! What:
//!  One check scope's figures,
//!  bounds and counters read from its control group.
//! Why:
//!  The counters say whether the task bound refused a fork,
//!  whether the memory bound killed something and how long the CPU quota held the run back.
//!  The control group goes with its scope,
//!  so figures are read while it runs and a reading that lost a part of its predecessor is refused.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! readScopeAccounting({ cgroupPath, replaces })
//! ```

/// Import the shared rule deciding whether a reading answers every part of the one it replaces.
use crate::scope_accounting_whole_readings::{
    CgroupReading,
    answers_every_part_of,
};
/// Import the operating-system answers treated as absent or removed files.
use crate::scope_accounting_file_error_codes::{
    is_missing,
    is_removed,
};
/// Import the wrapper's JavaScript-compatible UTC timestamp formatter.
use git_policy_cli::waits_logs_names_and_checksums_used_everywhere::text_time_and_records_written_like_javascript::utc_time_stamps_like_javascript::now_iso;
/// Import the ordered maps holding named counters and figures.
use std::collections::BTreeMap;
/// Import filesystem reading for the control-group files.
use std::fs;
/// Import the input/output error type of a reading that cannot be accounted for.
use std::io;
/// Import path types naming the control group and its files.
use std::path::{
    Path,
    PathBuf,
};

/// One check scope's figures as the kernel held them when they were read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ScopeAccountingSample = { cgroupPath: string; readAt: string; pidsCurrent?: number; ... }
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ScopeAccountingSample {
    /// The control group the figures came from.
    pub cgroup_path: PathBuf,
    /// When the figures were read,
    /// in ISO 8601.
    pub read_at: String,
    /// Tasks in the control group now.
    pub pids_current: Option<u64>,
    /// The most tasks the control group held since it started.
    pub pids_peak: Option<u64>,
    /// The task bound the control group carries.
    pub pids_max: Option<u64>,
    /// Every counter of the scope's own task bound,
    /// by name.
    pub pids_events: BTreeMap<String, u64>,
    /// Memory charged to the scope and its children now,
    /// in bytes.
    pub memory_current_bytes: Option<u64>,
    /// The highest memory charge since the scope started,
    /// in bytes.
    pub memory_peak_bytes: Option<u64>,
    /// The memory bound the control group carries,
    /// in bytes.
    pub memory_max_bytes: Option<u64>,
    /// Every counter of the scope's own memory bound,
    /// by name.
    pub memory_events: BTreeMap<String, u64>,
    /// The CPU quota in microseconds per period,
    /// absent when unlimited.
    pub cpu_quota_microseconds: Option<u64>,
    /// The period the CPU quota is counted over,
    /// in microseconds.
    pub cpu_period_microseconds: Option<u64>,
    /// Every counter of `cpu.stat`,
    /// by name.
    pub cpu_stat: BTreeMap<String, u64>,
}

/// One check scope's own accounting or the statement that no whole reading was available.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ScopeAccountingRead = ScopeAccountingSample | typeof SCOPE_NOT_READ
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ScopeAccountingRead {
    /// The control group was absent,
    /// held no figure or counter,
    /// or the reading lost a part of the one it would replace.
    NotRead,
    /// The figures held at the moment of the reading,
    /// on the heap because the record is many fields wide and the enum is returned by value.
    Sample(
        /// What:
        ///     `Box<ScopeAccountingSample>` is a uniquely owned pointer to the reading's figures on the heap.
        ///     Its siblings `Rc<ScopeAccountingSample>` and `Arc<ScopeAccountingSample>` are shared pointers and would allow several owners.
        /// Why:
        ///     the sample is the enum's only large variant,
        ///     so boxing it keeps every `ScopeAccountingRead` value one pointer wide while the figures have one owner.
        ///
        /// In TS you'd write (pseudocode):
        /// ```ts
        /// { kind: 'sample'; sample: ScopeAccountingSample }
        /// ```
        Box<ScopeAccountingSample>,
    ),
}

/// Whether text is a non-empty run of decimal digits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isWholeNumberText(text: string): boolean
/// ```
fn is_whole_number_text(text: &str) -> bool {
    if text.is_empty() {
        return false;
    }
    for character in text.chars() {
        if !character.is_ascii_digit() {
            return false;
        }
    }
    return true;
}

/// Split one cgroup line into its non-empty fields,
/// treating tabs and spaces as separators.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function fieldsOf(line: string): string[]
/// ```
fn fields_of(line: &str) -> Vec<String> {
    let normalized: String = line.trim().replace('\t', " ");
    let mut fields: Vec<String> = Vec::new();
    for field in normalized.split(' ') {
        if !field.is_empty() {
            fields.push(field.to_string());
        }
    }
    return fields;
}

/// Read one control-group file as trimmed text,
/// answering nothing for an absent or removed file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function fileText(path: string): Promise<string | typeof FIGURE_NOT_WRITTEN>
/// ```
fn file_text(path: &Path) -> io::Result<Option<String>> {
    let text: String = match fs::read_to_string(path) {
        Ok(found) => found,
        Err(error) => {
            if is_missing(&error) || is_removed(&error) {
                return Ok(None);
            }
            return Err(error);
        }
    };
    return Ok(Some(text.trim().to_string()));
}

/// Read one control-group file as a whole number,
/// answering nothing for an absent file or text that is not a whole number.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function figureOf(path: string): Promise<number | typeof FIGURE_NOT_WRITTEN>
/// ```
fn figure_of(path: &Path) -> io::Result<Option<u64>> {
    let text: Option<String> = file_text(path)?;
    let present: String = match text {
        Some(found) => found,
        None => return Ok(None),
    };
    if !is_whole_number_text(&present) {
        return Ok(None);
    }
    let parsed: u64 = match present.parse::<u64>() {
        Ok(number) => number,
        Err(_) => return Ok(None),
    };
    return Ok(Some(parsed));
}

/// Read one counter file as named whole numbers,
/// keeping the last value of a repeated name and skipping malformed lines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function countersOf(path: string): Promise<Record<string, number>>
/// ```
fn counters_of(path: &Path) -> io::Result<BTreeMap<String, u64>> {
    let mut counters: BTreeMap<String, u64> = BTreeMap::new();
    let text: Option<String> = file_text(path)?;
    let present: String = match text {
        Some(found) => found,
        None => return Ok(counters),
    };
    for line in present.split('\n') {
        let fields: Vec<String> = fields_of(line);
        if fields.len() != 2 {
            continue;
        }
        let name: &String = match fields.first() {
            Some(found) => found,
            None => continue,
        };
        let value_text: &String = match fields.get(1) {
            Some(found) => found,
            None => continue,
        };
        if !is_whole_number_text(value_text) {
            continue;
        }
        let parsed: u64 = match value_text.parse::<u64>() {
            Ok(number) => number,
            Err(_) => continue,
        };
        counters.insert(name.clone(), parsed);
    }
    return Ok(counters);
}

/// Read `cpu.max` as the quota and period it holds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function cpuMaxOf(path: string): Promise<{ quota?: number; period?: number }>
/// ```
fn cpu_max_of(path: &Path) -> io::Result<(Option<u64>, Option<u64>)> {
    let text: Option<String> = file_text(path)?;
    let present: String = match text {
        Some(found) => found,
        None => return Ok((None, None)),
    };
    let fields: Vec<String> = fields_of(&present);
    if fields.len() != 2 {
        return Ok((None, None));
    }
    let quota_text: &String = match fields.first() {
        Some(found) => found,
        None => return Ok((None, None)),
    };
    let period_text: &String = match fields.get(1) {
        Some(found) => found,
        None => return Ok((None, None)),
    };
    if !is_whole_number_text(period_text) {
        return Ok((None, None));
    }
    let period: u64 = match period_text.parse::<u64>() {
        Ok(number) => number,
        Err(_) => return Ok((None, None)),
    };
    if !is_whole_number_text(quota_text) {
        return Ok((None, Some(period)));
    }
    let quota: u64 = match quota_text.parse::<u64>() {
        Ok(number) => number,
        Err(_) => return Ok((None, Some(period))),
    };
    return Ok((Some(quota), Some(period)));
}

/// Read the counters of one bound,
/// preferring the `.local` file that counts only this control group.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function boundEventsOf({ cgroupPath, name }): Promise<Record<string, number>>
/// ```
fn bound_events_of(
    cgroup_path: &Path,
    name: &str,
) -> io::Result<BTreeMap<String, u64>> {
    let local_name: String = format!("{name}.local");
    let local_counters: BTreeMap<String, u64> = counters_of(&cgroup_path.join(local_name))?;
    if !local_counters.is_empty() {
        return Ok(local_counters);
    }
    return counters_of(&cgroup_path.join(name));
}

/// Whether a control-group directory is there to read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function cgroupIsThere(cgroupPath: string): Promise<boolean>
/// ```
fn cgroup_is_there(cgroup_path: &Path) -> io::Result<bool> {
    match fs::metadata(cgroup_path) {
        Ok(_metadata) => return Ok(true),
        Err(error) => {
            if is_missing(&error) {
                return Ok(false);
            }
            return Err(error);
        }
    }
}

/// Convert one assembled sample into the named parts the whole-reading rule compares.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readingOfSample(sample: ScopeAccountingSample): CgroupReading
/// ```
fn reading_of_sample(sample: &ScopeAccountingSample) -> CgroupReading {
    let mut figures: BTreeMap<String, u64> = BTreeMap::new();
    let figure_fields: [(&str, Option<u64>); 8] = [
        ("pidsCurrent", sample.pids_current),
        ("pidsPeak", sample.pids_peak),
        ("pidsMax", sample.pids_max),
        ("memoryCurrentBytes", sample.memory_current_bytes),
        ("memoryPeakBytes", sample.memory_peak_bytes),
        ("memoryMaxBytes", sample.memory_max_bytes),
        ("cpuQuotaMicroseconds", sample.cpu_quota_microseconds),
        ("cpuPeriodMicroseconds", sample.cpu_period_microseconds),
    ];
    for (field_name, maybe_value) in figure_fields {
        if let Some(number) = maybe_value {
            figures.insert(field_name.to_string(), number);
        }
    }
    let mut counters: BTreeMap<String, BTreeMap<String, u64>> = BTreeMap::new();
    counters.insert(String::from("pidsEvents"), sample.pids_events.clone());
    counters.insert(String::from("memoryEvents"), sample.memory_events.clone());
    counters.insert(String::from("cpuStat"), sample.cpu_stat.clone());
    return CgroupReading {
        figures,
        counters,
    };
}

/// Read one check scope's own accounting,
/// refusing a reading that lost a part of the reading it would replace.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function readScopeAccounting({ cgroupPath, replaces = SCOPE_NOT_READ }): Promise<ScopeAccountingRead>
/// ```
pub fn read_scope_accounting(
    cgroup_path: &Path,
    replaces: &ScopeAccountingRead,
) -> io::Result<ScopeAccountingRead> {
    let there: bool = cgroup_is_there(cgroup_path)?;
    if !there {
        return Ok(ScopeAccountingRead::NotRead);
    }
    let read_at: String = now_iso();
    let pids_current: Option<u64> = figure_of(&cgroup_path.join("pids.current"))?;
    let pids_peak: Option<u64> = figure_of(&cgroup_path.join("pids.peak"))?;
    let pids_max: Option<u64> = figure_of(&cgroup_path.join("pids.max"))?;
    let pids_events: BTreeMap<String, u64> = bound_events_of(cgroup_path, "pids.events")?;
    let memory_current: Option<u64> = figure_of(&cgroup_path.join("memory.current"))?;
    let memory_peak: Option<u64> = figure_of(&cgroup_path.join("memory.peak"))?;
    let memory_max: Option<u64> = figure_of(&cgroup_path.join("memory.max"))?;
    let memory_events: BTreeMap<String, u64> = bound_events_of(cgroup_path, "memory.events")?;
    let (cpu_quota, cpu_period): (Option<u64>, Option<u64>) =
        cpu_max_of(&cgroup_path.join("cpu.max"))?;
    let cpu_stat: BTreeMap<String, u64> = counters_of(&cgroup_path.join("cpu.stat"))?;
    let wrote_a_figure: bool = pids_current.is_some()
        || pids_peak.is_some()
        || pids_max.is_some()
        || memory_current.is_some()
        || memory_peak.is_some()
        || memory_max.is_some()
        || cpu_quota.is_some()
        || cpu_period.is_some();
    let wrote_a_counter: bool =
        !pids_events.is_empty() || !memory_events.is_empty() || !cpu_stat.is_empty();
    if !wrote_a_figure && !wrote_a_counter {
        return Ok(ScopeAccountingRead::NotRead);
    }
    let sample: ScopeAccountingSample = ScopeAccountingSample {
        cgroup_path: cgroup_path.to_path_buf(),
        read_at,
        pids_current,
        pids_peak,
        pids_max,
        pids_events,
        memory_current_bytes: memory_current,
        memory_peak_bytes: memory_peak,
        memory_max_bytes: memory_max,
        memory_events,
        cpu_quota_microseconds: cpu_quota,
        cpu_period_microseconds: cpu_period,
        cpu_stat,
    };
    let new_reading: CgroupReading = reading_of_sample(&sample);
    let kept_reading: Option<CgroupReading> = match replaces {
        ScopeAccountingRead::NotRead => None,
        ScopeAccountingRead::Sample(previous) => Some(reading_of_sample(previous.as_ref())),
    };
    if !answers_every_part_of(Some(&new_reading), kept_reading.as_ref()) {
        return Ok(ScopeAccountingRead::NotRead);
    }
    return Ok(ScopeAccountingRead::Sample(Box::new(sample)));
}

/// Sidecar tests for paths,
/// figures and whole readings.
#[cfg(test)]
#[path = "scope_accounting_cgroup_reader_tests.rs"]
mod tests;

/// Sidecar tests named from the TypeScript accounting unit tests.
#[cfg(test)]
#[path = "scope_accounting_cgroup_reader_named_tests.rs"]
mod named_tests;

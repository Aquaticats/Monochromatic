//! What:
//!  The kernel's own memory accounting of one gate container,
//!  read from that container's own control group.
//! Why:
//!  A container's scope exists only while the container does,
//!  and it gives its files up one at a time as it goes,
//!  so a reading that lost a part of its predecessor is refused and the last whole reading is what a gate reports.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! readContainerMemory({ cgroupPath, replaces });
//! ```

/// Import the shared rule deciding whether a reading answers every kept part.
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
/// Import the shared whole-number text predicate.
use crate::gate_verdict_arguments::is_whole_number_text;
/// Import JavaScript-compatible whitespace trimming.
use monochromatic_javascript_text::trim_javascript as javascript_trimmed;
/// Import the typed reading,
/// sample and ordered counters.
use crate::gate_measurements_types::{
    ContainerMemoryRead,
    ContainerMemorySample,
    NamedCounters,
};
/// Import the ordered map the whole-reading rule compares.
use std::collections::BTreeMap;
/// Import filesystem reading for the control-group files.
use std::fs;
/// Import the input/output error type of a reading that cannot be accounted for.
use std::io;
/// Import path types naming the scope and its files.
use std::path::Path;

/// Split one kernel line into its non-empty fields,
/// treating tabs and runs of spaces as separators.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// line.trim().replaceAll('\t', ' ').split(' ').filter((field) => field !== '')
/// ```
pub fn fields_of(line: &str) -> Vec<String> {
    let trimmed: &str = javascript_trimmed(line);
    let normalized: String = trimmed.replace('\t', " ");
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
/// async function fileText(path): Promise<string | typeof FIGURE_NOT_WRITTEN>
/// ```
fn file_text(path: &Path) -> io::Result<Option<String>> {
    let bytes: Vec<u8> = match fs::read(path) {
        Ok(found) => found,
        Err(error) => {
            if is_missing(&error) || is_removed(&error) {
                return Ok(None);
            }
            return Err(error);
        }
    };
    let decoded: String = String::from_utf8_lossy(&bytes).into_owned();
    let trimmed: &str = javascript_trimmed(&decoded);
    return Ok(Some(trimmed.to_string()));
}

/// Read one control-group file as a whole number,
/// answering nothing for absent or malformed text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function figureOf(path): Promise<number | typeof FIGURE_NOT_WRITTEN>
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
    let parsed: Option<u64> = match present.parse::<u64>() {
        Ok(number) => Some(number),
        Err(_) => None,
    };
    return Ok(parsed);
}

/// Read one counter file as named whole numbers in line order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function countersOf(path): Promise<Record<string, number>>
/// ```
fn counters_of(path: &Path) -> io::Result<NamedCounters> {
    let mut counters: NamedCounters = NamedCounters::new();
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
        let name: &String = &fields[0];
        let value_text: &String = &fields[1];
        if !is_whole_number_text(value_text) {
            continue;
        }
        let parsed: Option<u64> = match value_text.parse::<u64>() {
            Ok(number) => Some(number),
            Err(_) => None,
        };
        if let Some(number) = parsed {
            counters.insert(name.clone(), number);
        }
    }
    return Ok(counters);
}

/// Whether a control-group directory is there to read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function cgroupIsThere(cgroupPath): Promise<boolean>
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
/// partsOf({ sample })
/// ```
fn reading_of_sample(sample: &ContainerMemorySample) -> CgroupReading {
    let mut figures: BTreeMap<String, u64> = BTreeMap::new();
    let figure_fields: [(&str, Option<u64>); 7] = [
        ("currentBytes", sample.current_bytes),
        ("peakBytes", sample.peak_bytes),
        ("maxBytes", sample.max_bytes),
        ("swapCurrentBytes", sample.swap_current_bytes),
        ("swapMaxBytes", sample.swap_max_bytes),
        ("pidsCurrent", sample.pids_current),
        ("pidsPeak", sample.pids_peak),
    ];
    for (field_name, maybe_value) in figure_fields {
        if let Some(number) = maybe_value {
            figures.insert(field_name.to_string(), number);
        }
    }
    let mut counters: BTreeMap<String, BTreeMap<String, u64>> = BTreeMap::new();
    counters.insert(String::from("stat"), sample.stat.to_ordered_map());
    counters.insert(String::from("events"), sample.events.to_ordered_map());
    return CgroupReading {
        figures,
        counters,
    };
}

/// Read one container's own memory accounting,
/// refusing a reading that lost a part of the one it replaces.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function readContainerMemory({ cgroupPath, replaces = CGROUP_NOT_THERE }): Promise<ContainerMemoryRead>
/// ```
pub fn read_container_memory(
    cgroup_path: &Path,
    replaces: &ContainerMemoryRead,
) -> io::Result<ContainerMemoryRead> {
    let there: bool = cgroup_is_there(cgroup_path)?;
    if !there {
        return Ok(ContainerMemoryRead::CgroupNotThere);
    }
    let read_at: String = now_iso();
    let current: Option<u64> = figure_of(&cgroup_path.join("memory.current"))?;
    let peak: Option<u64> = figure_of(&cgroup_path.join("memory.peak"))?;
    let maximum: Option<u64> = figure_of(&cgroup_path.join("memory.max"))?;
    let swap_current: Option<u64> = figure_of(&cgroup_path.join("memory.swap.current"))?;
    let swap_max: Option<u64> = figure_of(&cgroup_path.join("memory.swap.max"))?;
    let pids_current: Option<u64> = figure_of(&cgroup_path.join("pids.current"))?;
    let pids_peak: Option<u64> = figure_of(&cgroup_path.join("pids.peak"))?;
    let stat_counters: NamedCounters = counters_of(&cgroup_path.join("memory.stat"))?;
    let events: NamedCounters = counters_of(&cgroup_path.join("memory.events"))?;
    let wrote_a_figure: bool = current.is_some()
        || peak.is_some()
        || maximum.is_some()
        || swap_current.is_some()
        || swap_max.is_some()
        || pids_current.is_some()
        || pids_peak.is_some();
    let wrote_a_counter: bool = !stat_counters.is_empty() || !events.is_empty();
    if !wrote_a_figure && !wrote_a_counter {
        return Ok(ContainerMemoryRead::ReadingNotWhole);
    }
    let sample: ContainerMemorySample = ContainerMemorySample {
        cgroup_path: cgroup_path.to_path_buf(),
        read_at,
        current_bytes: current,
        peak_bytes: peak,
        max_bytes: maximum,
        swap_current_bytes: swap_current,
        swap_max_bytes: swap_max,
        pids_current,
        pids_peak,
        stat: stat_counters,
        events,
    };
    let new_reading: CgroupReading = reading_of_sample(&sample);
    let kept_reading: Option<CgroupReading> = replaces
        .as_sample()
        .map(|previous| return reading_of_sample(previous));
    if !answers_every_part_of(Some(&new_reading), kept_reading.as_ref()) {
        return Ok(ContainerMemoryRead::ReadingNotWhole);
    }
    return Ok(ContainerMemoryRead::Sample(Box::new(sample)));
}

/// Sidecar tests for the counter parser and whole-reading mapping.
#[cfg(test)]
#[path = "gate_measurements_cgroup_memory_tests.rs"]
mod tests;

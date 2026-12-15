//! Applies ceilings to Linux CPUFreq policies and records which ceilings must be released.

/// What
/// Imports the filesystem types and an ordered map from the standard library.
/// Why
/// Keep the last successful request for each policy and retry writes that failed.
/// TypeScript pseudocode
/// ```ts
/// import * as fs from "node:fs";
/// type Requests = Map<string, number>;
/// ```
use std::{
    collections::{
        BTreeMap,
        BTreeSet,
    },
    fs::{
        self,
        OpenOptions,
    },
    io::{
        self,
        Write,
    },
    path::{
        Path,
        PathBuf,
    },
};

/// Import the interval a ceiling is kept in.
use crate::feedback::FrequencyRange;

/// Runtime subdirectory of policies that may still carry one of our requests.
const LIMITED: &str = "limited";

/// CPUFreq attribute for the live userspace ceiling.
const CEILING: &str = "scaling_max_freq";

/// CPUFreq attribute for the hardware maximum,
/// in kHz.
const HARDWARE_MAX: &str = "cpuinfo_max_freq";

/// CPUFreq attribute for the frequency the policy runs at,
/// in kHz,
/// which may be only the last requested P-state.
const RUNNING: &str = "scaling_cur_freq";

/// CPUFreq attribute for the average frequency the policy's CPUs ran at,
/// from hardware feedback,
/// in kHz.
const AVERAGE: &str = "cpuinfo_avg_freq";

/// CPUFreq attribute for the live floor.
const FLOOR: &str = "scaling_min_freq";

/// CPUFreq attribute listing the processors a policy controls.
const AFFECTED_CPUS: &str = "affected_cpus";

/// Recognize kernel CPUFreq policy names before using them to join trusted directories.
fn is_policy(name: &str) -> bool {
    // What
    // `let Some` takes the suffix out of an optional value.
    // Why
    // The kernel's root directory includes files such as `boost` alongside the policies.
    // TypeScript pseudocode
    // const number = stripPrefix(name, "policy"); if (number === undefined) return false;
    let Some(number) = name.strip_prefix("policy") else {
        return false;
    };
    // Require decimal digits so a journal filename can only name a policy.
    return !number.is_empty() && number.as_bytes().iter().all(u8::is_ascii_digit);
}

/// Read a nonnegative frequency in kHz with the source path in any diagnostic.
fn read_frequency(path: &Path) -> io::Result<u64> {
    // What
    // `map_err` modifies the failure case and `?` returns that error early.
    // Why
    // Operators need the policy and attribute that failed.
    // TypeScript pseudocode
    // const text = readTextOrThrowWithPath(path);
    let text = fs::read_to_string(path).map_err(|error| {
        // Attach context while preserving the original operating-system error kind.
        return io::Error::new(error.kind(), format!("read {}: {error}", path.display()));
    })?;
    // What
    // `u64` holds an unsigned 64-bit integer. `u32` is narrower, `i64` is signed,
    // and `usize` follows the machine's pointer width.
    // Why
    // Frequencies have a fixed nonnegative range in kilohertz.
    // TypeScript pseudocode
    // return parseNonnegativeInteger(text.trim());
    return text.trim().parse::<u64>().map_err(|error| {
        // Report a malformed kernel value with its source.
        return io::Error::new(
            io::ErrorKind::InvalidData,
            format!("parse {}: {error}", path.display()),
        );
    });
}

/// Write an existing ceiling attribute,
/// preserving write failures for the caller.
fn write_ceiling(
    policy: &Path,
    ceiling: u64,
) -> io::Result<()> {
    // Borrow the computed path when opening it so it can also appear in the diagnostic.
    let path = policy.join(CEILING);
    // Open the existing attribute. A disappeared policy cannot be recreated from here.
    let mut file = OpenOptions::new()
        .write(true)
        .truncate(true)
        .open(&path)
        .map_err(|error| {
            // Keep the operating-system error and identify the policy.
            return io::Error::new(error.kind(), format!("open {}: {error}", path.display()));
        })?;
    // What
    // `write!` writes formatted text to the existing file and returns its I/O result.
    // Why
    // The kernel expects a single numeric CPUFreq request.
    // TypeScript pseudocode
    // writeToOpenFile(file, String(ceiling));
    return write!(file, "{ceiling}").map_err(|error| {
        // Keep the diagnostic stable across passes while the ceiling changes.
        return io::Error::new(
            error.kind(),
            format!("write to {}: {error}", path.display()),
        );
    });
}

/// What
/// One CPUFreq policy's identity and bounds,
/// read once per pass.
/// Why
/// The law needs the interval before it can clamp,
/// and one read per attribute per pass keeps a rescan cheap.
/// TypeScript pseudocode
/// ```ts
/// type Policy = { name: string; directory: string; floor: number; maximum: number };
/// ```
pub struct Policy {
    /// Kernel policy name such as `policy0`,
    /// which also names its release marker.
    pub name: String,
    /// Directory holding the policy's attributes.
    pub directory: PathBuf,
    /// Lowest frequency this policy accepts,
    /// in kilohertz.
    pub floor: u64,
    /// Highest frequency this policy reports,
    /// in kilohertz.
    pub maximum: u64,
}

/// What
/// Every policy visible in one scan,
/// with the interval their ceilings share.
/// Why
/// Read the policies before moving the ceiling,
/// so a policy that appears mid-run joins on the next pass with its own bounds.
/// TypeScript pseudocode
/// ```ts
/// type Survey = { policies: Policy[]; range: FrequencyRange; running?: number; errors: string[] };
/// ```
pub struct Survey {
    /// Policies this pass can control,
    /// in kernel directory order.
    pub policies: Vec<Policy>,
    /// Lowest floor and highest hardware maximum over those policies.
    pub range: FrequencyRange,
    /// Highest frequency reported by a policy with a busy processor in kilohertz,
    /// or none when no processor was busy.
    pub running: Option<u64>,
    /// Failures from policies that could not be read,
    /// which the caller reports without abandoning the rest.
    pub errors: Vec<String>,
}

/// Finish a policy scan with all of its diagnostics.
fn finish(errors: &[String]) -> io::Result<()> {
    if errors.is_empty() {
        // Every policy in the scan accepted its operation.
        return Ok(());
    }
    // Combine errors so one failing policy cannot hide another.
    return Err(io::Error::other(errors.join("\n")));
}

/// Read the processor numbers listed in one policy's `affected_cpus` attribute.
fn read_affected_cpus(path: &Path) -> io::Result<Vec<u32>> {
    // Read and contextualize any filesystem failure.
    let text = fs::read_to_string(path).map_err(|error| {
        return io::Error::new(error.kind(), format!("read {}: {error}", path.display()));
    })?;
    // Collect every whitespace-separated processor number.
    let mut cpus = Vec::new();
    for field in text.split_whitespace() {
        let number = field.parse::<u32>().map_err(|error| {
            return io::Error::new(
                io::ErrorKind::InvalidData,
                format!("parse {}: {error}", path.display()),
            );
        })?;
        cpus.push(number);
    }
    return Ok(cpus);
}

/// Read every policy's bounds and busy-processor frequency once.
pub fn survey(
    root: &Path,
    busy: &BTreeSet<u32>,
) -> io::Result<Survey> {
    // Accumulate policies while keeping the failures of the others.
    let mut policies = Vec::new();
    let mut errors = Vec::new();
    let mut running = None;
    // Rescan so newly online policies join the running controller.
    for entry_result in fs::read_dir(root)? {
        // Propagate a failed directory entry read.
        let entry = entry_result?;
        // Preserve the owned filename while interpreting its text.
        let name = entry.file_name();
        // Linux policy names are ASCII.
        let Some(name_text) = name.to_str() else {
            continue;
        };
        if !is_policy(name_text) {
            continue;
        }
        let directory = entry.path();
        // Read one policy's bounds, reporting the whole policy when either fails.
        let bounds = match (
            read_frequency(&directory.join(FLOOR)),
            read_frequency(&directory.join(HARDWARE_MAX)),
        ) {
            (Ok(floor), Ok(maximum)) => (floor, maximum),
            (Err(error), _) | (_, Err(error)) => {
                // Leave the policy out of this pass and keep the reason.
                errors.push(format!("{name_text}: {error}"));
                continue;
            }
        };
        let (floor, maximum) = bounds;
        if floor > maximum {
            // Refuse inconsistent bounds in this policy and let others proceed.
            errors.push(format!(
                "{name_text} has a frequency floor above its hardware maximum"
            ));
            continue;
        }
        // What
        // Prefer the average frequency hardware feedback reports and fall back
        // to the policy's own reported frequency.
        // Why
        // The kernel documents the average as the frequency the hardware ran at
        // and the policy's current frequency as possibly only the last requested
        // P-state. A missing or unreadable hint costs a gentler first cut and
        // must never stop this pass from applying the ceiling it computes.
        let reported = read_frequency(&directory.join(AVERAGE)).or_else(|_| {
            // Fall back to the frequency the policy itself reports.
            return read_frequency(&directory.join(RUNNING));
        });
        // What
        // A policy contributes its frequency only when at least one processor
        // it lists in `affected_cpus` was busy between the last two passes.
        // Why
        // An idle processor keeps the sample of its last brief activity, which
        // is a boost burst rather than the frequency busy cores run at. A missing
        // list costs only this hint, so the policy stays controlled.
        let busy_policy = match read_affected_cpus(&directory.join(AFFECTED_CPUS)) {
            Ok(cpus) => cpus.iter().any(|cpu| return busy.contains(cpu)),
            Err(_) => false,
        };
        // What
        // Only a reading above this policy's own floor is a frequency a core ran at.
        // Why
        // An idle core rests at the floor, and starting a cut from that reading
        // would cross this policy's whole range in one step.
        if busy_policy
            && let Ok(current) = reported
            && current > floor
        {
            // Keep the highest frequency any busy policy reports.
            running = Some(running.map_or(current, |highest: u64| {
                return highest.max(current);
            }));
        }
        policies.push(Policy {
            name: name_text.to_owned(),
            directory,
            floor,
            maximum,
        });
    }
    if policies.is_empty() {
        if errors.is_empty() {
            // A successful command must have at least one policy it can control.
            return Err(io::Error::new(
                io::ErrorKind::NotFound,
                format!("no CPUFreq policies found in {}", root.display()),
            ));
        }
        // Report why every visible policy was unusable.
        return Err(io::Error::other(errors.join("\n")));
    }
    // Start from the widest interval and narrow it to the policies in hand.
    let mut range = FrequencyRange {
        floor: u64::MAX,
        maximum: 0,
    };
    for policy in &policies {
        range.floor = range.floor.min(policy.floor);
        range.maximum = range.maximum.max(policy.maximum);
    }
    // Transfer the policies, their shared interval and its hint to the service.
    return Ok(Survey {
        policies,
        range,
        running,
        errors,
    });
}

/// Apply one policy's share of the ceiling,
/// journaling before the sysfs write.
fn limit_policy(
    policy: &Policy,
    journal: &Path,
    ceiling: u64,
    requested: &mut BTreeMap<PathBuf, u64>,
) -> io::Result<()> {
    // Keep each policy's own bounds on mixed-core systems.
    let bounded = ceiling.max(policy.floor).min(policy.maximum);
    let path = policy.directory.join(CEILING);
    // What
    // `Some(&bounded)` means the saved request exists and equals this ceiling.
    // Why
    // Unchanged requests need no write. Check the effective maximum for a recreated policy.
    // TypeScript pseudocode
    // if (requested.get(policy) === bounded && readFrequency(join(policy, CEILING)) <= bounded) return;
    if requested.get(&policy.directory) == Some(&bounded) && read_frequency(&path)? <= bounded {
        // The prior request still keeps this policy within the desired range.
        return Ok(());
    }
    // A marker created before the write survives termination between these operations.
    OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(false)
        .open(journal.join(&policy.name))?;
    // Keep the marker even if sysfs accepts only part of the multi-policy operation.
    write_ceiling(&policy.directory, bounded)?;
    // What
    // `clone` makes an owned copy for the map, and `insert` replaces the old value.
    // Why
    // A failed write must not count as a successful request on the next sample.
    // TypeScript pseudocode
    // requested.set(policy, bounded);
    requested.insert(policy.directory.clone(), bounded);
    // The policy accepted its ceiling.
    return Ok(());
}

/// Limit every policy in a survey,
/// continuing after individual failures.
pub fn limit_all(
    survey: &Survey,
    runtime: &Path,
    ceiling: u64,
    requested: &mut BTreeMap<PathBuf, u64>,
) -> io::Result<()> {
    // Keep recovery data separate from the desired target token.
    let journal = runtime.join(LIMITED);
    // The root-only directory already exists on subsequent samples.
    fs::create_dir_all(&journal)?;
    // Report policies the scan could not read beside the ones that refused a write.
    let mut errors = survey.errors.clone();
    for policy in &survey.policies {
        // Report the failure and move on to the next policy.
        if let Err(error) = limit_policy(policy, &journal, ceiling, requested) {
            // Include the policy even if the failure occurred in the marker directory.
            errors.push(format!("limit {}: {error}", policy.name));
        }
    }
    // Propagate all failed policy operations to the daemon's diagnostics.
    return finish(&errors);
}

/// Release the userspace request for one policy and retire its marker on success.
fn release_policy(
    policy: &Path,
    marker: &Path,
) -> io::Result<()> {
    // What
    // `try_exists` distinguishes absence from a filesystem error.
    // Why
    // A removed kernel policy has lost its request. Other failures need a retry.
    // TypeScript pseudocode
    // if (existsOrThrow(policy)) restoreCeiling(policy);
    if policy.try_exists()? {
        // The hardware maximum releases this writer's contribution to the effective cap.
        let maximum = read_frequency(&policy.join(HARDWARE_MAX))?;
        // Keep the marker until the release write succeeds.
        write_ceiling(policy, maximum)?;
    }
    // Only retire a marker after release or policy removal.
    return fs::remove_file(marker);
}

/// Release only journaled policies,
/// leaving failed releases pending for a retry.
pub fn release_all(
    root: &Path,
    runtime: &Path,
) -> io::Result<()> {
    // An untouched runtime has no policy markers to release.
    let entries = match fs::read_dir(runtime.join(LIMITED)) {
        Ok(value) => value,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(error),
    };
    // Keep processing markers after the first failure.
    let mut errors = Vec::new();
    for entry_result in entries {
        // Read policy names from the root-owned journal.
        let entry = entry_result?;
        // Keep the filename available to build the sysfs path.
        let name = entry.file_name();
        // Reject malformed marker names without using them as paths.
        let Some(name_text) = name.to_str() else {
            errors.push("invalid filename in the CPUFreq release journal".to_owned());
            continue;
        };
        if !is_policy(name_text) {
            // Leave the unexpected entry visible for inspection.
            errors.push(format!("invalid CPUFreq policy marker: {name_text}"));
            continue;
        }
        // Retain failed markers, which the next pass or the stop action can retry.
        if let Err(error) = release_policy(&root.join(&name), &entry.path()) {
            // Identify the policy whose request is still present.
            errors.push(format!("release {name_text}: {error}"));
        }
    }
    // Report whether every journaled restriction was released.
    return finish(&errors);
}

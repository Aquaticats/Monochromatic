//! What:
//!  This boot's identifier,
//!  the start probe's record for it,
//!  the verdict the record carries,
//!  the step a blocked record says did not run and the reason word beside it,
//!  and the fingerprint lines a record must agree with before any run makes a raw request:
//!  the kernel release,
//!  the module's version,
//!  its source version and its build identity.
//! Why:
//!  Every process that makes a raw request reads the start probe's record first,
//!  because an arm that could not run keeps the managed route blocked
//!  (`doc/decision/cli-git-zfs-start-probe.md`,
//!  Q4),
//!  and the SPEC's own rule is that a record whose fingerprint differs from the running kernel,
//!  module or boot is stale
//!  (`package/git-policy/cli/SPEC.md`,
//!  "The start probe").
//!  The readiness record is a cache and not authority,
//!  so the verdict and the fingerprint are read from the record each run.
//!  The record and the refusals it answers with are files of their own so what a
//!  run knows about the pool and the checkout stays short enough to read whole
//!  (rule `MXL`).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const standing = readProbeStanding(probeRecordPath()); // passed | blocked | another boot
//! ```

use super::sweep_probe_refusals::{
    BOOT_ID_PATH,
    ProbeRefusal,
};
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_start_probe::probe_arms::ProbeStep;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_start_probe::probe_fingerprint::{
    FingerprintPaths,
    ProbeFingerprint,
};
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_start_probe::probe_record::{
    ABSENT,
    RECORD_KIND,
    RECORD_VERSION,
};
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_start_probe::{
    RECORD_DIRECTORY,
    RESULT_NAME,
};
use crate::the_programs_a_machine_start_runs_and_the_dataset_it_reads::the_errno_and_reason_words_a_status_line_carries::probe_errno_names::known_reason_word;
use std::path::{
    Path,
    PathBuf,
};

/// The start probe's record,
/// which every run that makes a raw request reads first.
pub fn probe_record_path() -> PathBuf {
    return Path::new(RECORD_DIRECTORY).join(RESULT_NAME);
}

/// What:
///  The record's verdict about the managed route,
///  as the record itself words it.
/// Why:
///   Only a passed probe enables a managed attach,
///  and a record that names another boot or another verdict is a reason to
///  attach nothing rather than a reason to guess.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ProbeStanding = { kind: 'passed' } | { kind: 'blocked'; verdict; step };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ProbeStanding {
    /// The probe passed for this boot.
    Passed,
    /// The record says the managed route is blocked,
    /// and names the verdict and the step it stopped at.
    Blocked {
        /// The verdict word the record carries.
        verdict: String,
        /// The step the verdict names,
        /// or the earliest step the record says did not run,
        /// or nothing where the record names no step at all.
        step: String,
    },
}

/// What:
///  This boot's identifier,
///  as the kernel's own file spells it.
/// Why:
///  The readiness record and the probe's record are both compared with this boot,
///  so a record another boot wrote is stale rather than ready.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const boot = readFileSync('/proc/sys/kernel/random/boot_id').trim();
/// ```
///
/// # Errors
/// The kernel file could not be read.
pub fn boot_identifier() -> Result<String, ProbeRefusal> {
    let text: String = std::fs::read_to_string(BOOT_ID_PATH).map_err(|error| {
        return ProbeRefusal::BootId {
            reason: error.to_string(),
        };
    })?;
    return Ok(text.trim().to_string());
}

/// What:
///  One line of a record,
///  by its first word.
/// Why:
///  Both records this step reads are `key value` lines,
///  and reading one field rather than parsing the whole file keeps a record
///  another step owns from being decoded twice.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const field = lineOf(record, 'verdict'); // 'passed' | ...
/// ```
fn line_of(
    record: &str,
    key: &str,
) -> Option<String> {
    let prefix: String = format!("{key} ");
    return record
        .lines()
        .find(|line| return line.starts_with(prefix.as_str()))
        .map(|line| return String::from(line[prefix.len()..].trim()));
}

/// What:
///  The answer word and the reason word one named step's line of a record carries.
/// Why:
///  A record whose verdict names no step still proves which step stopped the probe:
///  the step's own line says it did not run,
///  and the word after `reason` says why,
///  so neither is guessed from the verdict.
///  A record that holds no line for that step answers nothing,
///  which is no claim about the step at all.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const answer = stepAnswer(record, 'checkout-root'); // ['not-exercised', 'several-mounted-checkouts'] | undefined
/// ```
fn step_answer<'a>(
    record: &'a str,
    step: &str,
) -> Option<(&'a str, Option<&'a str>)> {
    let prefix: String = format!("step {step} ");
    let Some(line) = record
        .lines()
        .find(|line| return line.starts_with(prefix.as_str()))
    else {
        return None;
    };
    let mut answer: Option<&'a str> = None;
    let mut reason: Option<&'a str> = None;
    let mut reason_follows: bool = false;
    for word in line[prefix.len()..].split(' ') {
        if reason_follows {
            reason = Some(word);
            reason_follows = false;
            continue;
        }
        if answer.is_none() {
            answer = Some(word);
            continue;
        }
        if word == "reason" {
            reason_follows = true;
        }
    }
    let Some(answer) = answer else {
        return None;
    };
    return Some((answer, reason));
}

/// What:
///  The first step of the probe whose record line says it did not run,
///  with the reason word that line carries where this build reads the word.
/// Why:
///  The probe's own step order is what makes one step earlier than another
///  (`the_root_start_probe/probe_arms.rs`,
///  `ProbeStep::ALL`),
///  so a record whose lines stand in another order names the same step.
///  A word this build does not read names the step alone,
///  because a reader that guessed a cause reports one the record never did.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const first = firstStepNotExercised(record); // { step: 'checkout-root', reason: 'several-mounted-checkouts' }
/// ```
fn first_step_not_exercised(record: &str) -> Option<(&'static str, Option<&'static str>)> {
    for step in ProbeStep::ALL {
        let Some((answer, reason)) = step_answer(record, step.name()) else {
            continue;
        };
        if answer != "not-exercised" {
            continue;
        }
        return Some((step.name(), reason.and_then(known_reason_word)));
    }
    return None;
}

/// What:
///  Whether the start probe's record enables a managed attach for this boot.
/// Why:
///  The record is the only evidence that this boot's kernel passed the probe's arms,
///  and its verdict is written by the mode itself rather than inferred.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const standing = probeStanding(record, boot); // passed | blocked | another boot
/// ```
///
/// # Errors
/// The record names another boot,
/// holds no verdict,
/// or blocks the route.
pub fn probe_standing(
    record: &str,
    boot: &str,
    path: &Path,
) -> Result<ProbeStanding, ProbeRefusal> {
    let named: Option<String> = line_of(record, "boot");
    if named.as_deref() != Some(boot) {
        return Err(ProbeRefusal::AnotherBoot {
            path: path.to_path_buf(),
            named,
            boot: String::from(boot),
        });
    }
    let verdict: String = line_of(record, "verdict").ok_or_else(|| {
        return ProbeRefusal::Unreadable {
            path: path.to_path_buf(),
            reason: String::from("the record holds no verdict line"),
        };
    })?;
    if verdict == "passed" {
        return Ok(ProbeStanding::Passed);
    }
    if verdict == "timed-out" {
        // Only a failed step fills verdict-step. A timeout reports its progress separately.
        let progress = |key: &str| {
            return line_of(record, key).filter(|word| return !word.is_empty() && word != "none");
        };
        return Err(ProbeRefusal::TimedOut {
            path: path.to_path_buf(),
            in_flight: progress("in-flight"),
            last_finished: progress("last-finished"),
        });
    }
    let named: Option<String> =
        line_of(record, "verdict-step").filter(|word| return !word.is_empty() && word != "none");
    if let Some(step) = named {
        // A step the record names carries its reason only where its own line says it did not run.
        let reason: Option<&'static str> = step_answer(record, step.as_str())
            .filter(|(answer, _)| return *answer == "not-exercised")
            .and_then(|(_, reason)| return reason.and_then(known_reason_word));
        return Err(ProbeRefusal::Blocked {
            path: path.to_path_buf(),
            verdict,
            step,
            reason,
        });
    }
    // Only a failed step fills verdict-step. A blocked record still names the step it stopped at
    // on that step's own line, and names no step at all where it holds none.
    let (step, reason): (&str, Option<&'static str>) =
        first_step_not_exercised(record).unwrap_or(("", None));
    return Err(ProbeRefusal::Blocked {
        path: path.to_path_buf(),
        verdict,
        step: String::from(step),
        reason,
    });
}

/// What:
///  Read the start probe's record and its standing for this boot.
/// Why:
///  Every run that makes a raw request reads it first,
///  so one function is the read and the decision.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const standing = readProbeStanding(path, boot);
/// ```
///
/// # Errors
/// The record is absent or unreadable,
/// names another boot,
/// or blocks the route.
pub fn read_probe_standing(path: &Path) -> Result<ProbeStanding, ProbeRefusal> {
    let boot: String = boot_identifier()?;
    let record: String = std::fs::read_to_string(path).map_err(|error| {
        return match error.kind() {
            std::io::ErrorKind::NotFound => ProbeRefusal::Missing {
                path: path.to_path_buf(),
            },
            _ => ProbeRefusal::Unreadable {
                path: path.to_path_buf(),
                reason: error.to_string(),
            },
        };
    })?;
    let running: ProbeFingerprint =
        ProbeFingerprint::read(&FingerprintPaths::live()).map_err(|refusal| {
            return ProbeRefusal::Running {
                reason: refusal.message(),
            };
        })?;
    let standing: ProbeStanding = probe_standing(record.as_str(), boot.as_str(), path)?;
    probe_fingerprint_standing(record.as_str(), &running, path)?;
    return Ok(standing);
}

/// What:
///  Whether the record is this build's `v1` `probe-result` and pins the running kernel,
///  module and boot.
/// Why:
///  The SPEC's own rule is that "a record whose fingerprint differs from the running kernel,
///  module or boot is stale" and that "`passed` enables managed attaches for this boot and module identity" (`package/git-policy/cli/SPEC.md`,
///  "The start probe").
///  Comparing the boot and the verdict alone would accept a record written
///  before a module reload within one boot,
///  so the four fingerprint lines are compared with the live values and the
///  file's version and kind are required as well.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// probeFingerprintStanding(record, runningFingerprint, path);
/// ```
///
/// # Errors
/// The file is no `v1` `probe-result`,
/// or one fingerprint line names another value than the running one.
pub fn probe_fingerprint_standing(
    record: &str,
    running: &ProbeFingerprint,
    path: &Path,
) -> Result<(), ProbeRefusal> {
    let first: Option<&str> = record.lines().next();
    if first != Some(RECORD_VERSION) {
        return Err(ProbeRefusal::NotARecord {
            path: path.to_path_buf(),
            said: format!(
                "its first line is `{}` rather than `{RECORD_VERSION}`",
                first.unwrap_or("nothing")
            ),
        });
    }
    let kind: Option<String> = line_of(record, "kind");
    if kind.as_deref() != Some(RECORD_KIND) {
        return Err(ProbeRefusal::NotARecord {
            path: path.to_path_buf(),
            said: format!(
                "its kind is `{}` rather than `{RECORD_KIND}`",
                kind.as_deref().unwrap_or("nothing")
            ),
        });
    }
    for (line, running_value) in [
        ("kernel", running.kernel_release.as_str()),
        (
            "module",
            running.module_version.as_deref().unwrap_or(ABSENT),
        ),
        (
            "srcversion",
            running.module_srcversion.as_deref().unwrap_or(ABSENT),
        ),
        (
            "build-id",
            running.module_build_id.as_deref().unwrap_or(ABSENT),
        ),
    ] {
        let named: String = line_of(record, line).ok_or_else(|| {
            return ProbeRefusal::NotARecord {
                path: path.to_path_buf(),
                said: format!("it holds no `{line}` line"),
            };
        })?;
        if named != running_value {
            return Err(ProbeRefusal::Stale {
                path: path.to_path_buf(),
                line,
                named,
                running: String::from(running_value),
            });
        }
    }
    return Ok(());
}

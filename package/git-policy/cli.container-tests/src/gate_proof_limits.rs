//! Extracting and comparing the container limits recorded in gate evidence.
//!
//! What:
//!  Reads the Podman argument list a gate manifest records,
//!  accepts only the forms the runners write,
//!  and compares a campaign's memory and process bounds against the recorded gate's bounds.
//! Why:
//!  A record written by another command or under smaller limits cannot prove a campaign's baseline,
//!  because its failures may come from the bounds alone.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/git-policy/cli/bin/native-gate-proof.ts: containerLimitsOf, limitsAtLeast
//! ```

/// What:
///  `parse_javascript_number` and `trim_javascript` read JavaScript number text and trim ECMAScript whitespace.
/// Why:
///  The recorded process limit follows JavaScript `Number` and `trim` rules.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Number(text);
/// text.trim();
/// ```
use monochromatic_javascript_text::{
    parse_javascript_number,
    trim_javascript,
};

/// What:
///  `use std::io::Write` imports the trait whose methods write diagnostics into an output sink.
/// Why:
///  The reader reports refusals on standard error,
///  and tests capture the same lines in a buffer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // process.stderr.write(text) / console.error(text)
/// ```
use std::io::Write;

/// What:
///  `use serde_json::Value` imports the parsed JSON value type.
/// Why:
///  The manifest's `limits` field has no declared Rust type before it is validated.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // parsed JSON is `unknown`; record fields are `unknown`
/// ```
use serde_json::Value;

/// What:
///  `use monochromatic_mutation_test_cli_cargo_mutants::container_options_errors::CargoMutantsToolingError`
///  and the shared `memory_bytes` import the memory size conversion and its error type.
/// Why:
///  Both the recorded bound and the campaign bound are compared in bytes and refuse bad text the same way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { memoryBytes, CargoMutantsToolingError } from './container-limits.ts';
/// ```
use monochromatic_mutation_test_cli_cargo_mutants::container_options_errors::CargoMutantsToolingError;
/// What:
///  `memory_bytes` converts a Podman memory size to bytes or refuses it.
/// Why:
///  The gate proof compares memory bounds with the one reader the container runners use.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// memoryBytes(size);
/// ```
use monochromatic_mutation_test_cli_cargo_mutants::container_options_limits::memory_bytes;

/// What:
///  `struct ExecutionLimits` holds the memory text and process bound a container ran under.
/// Why:
///  The proof compares both bounds,
///  and the diagnostic prints the original memory text with the number.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ExecutionLimits = { readonly memory: string; readonly pidsLimit: number };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExecutionLimits {
    /// What:
    ///  `memory: String` is the podman memory text,
    ///  such as `4g`,
    ///  kept exactly as recorded.
    /// Why:
    ///  Its sibling `&str` would borrow the parsed JSON map,
    ///  which the caller may drop first.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readonly memory: string;
    /// ```
    pub memory: String,
    /// What:
    ///  `pids_limit: u64` is the whole process bound at least one;
    ///  its siblings `u32` and `i64` are narrower or signed process counts.
    /// Why:
    ///  The reader rejects zero,
    ///  negative and fractional bounds before building this value.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readonly pidsLimit: number;
    /// ```
    pub pids_limit: u64,
}

/// What:
///  Argument texts the verification runners write exactly,
///  once or more.
/// Why:
///  The reference accepts the removal,
///  init,
///  network off and the captured host's two disk-weight options,
///  and rejects any other option it does not write.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const writtenExactArguments = new Set(['--rm', '--init', '--network=none', '--blkio-weight=10', '--cgroup-conf=io.weight=10']);
/// ```
const WRITTEN_EXACT_ARGUMENTS: [&str; 5] = [
    "--rm",
    "--init",
    "--network=none",
    "--blkio-weight=10",
    "--cgroup-conf=io.weight=10",
];

/// What:
///  `json_text(value)` renders a parsed JSON value the compact way `JSON.stringify` does.
/// Why:
///  The refusal line quotes an unwritten argument or the whole non-text list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.stringify(value);
/// ```
fn json_text(value: &Value) -> String {
    match serde_json::to_string(value) {
        Ok(text) => return text,
        Err(error) => return format!("<unrenderable JSON: {error}>"),
    }
}

/// What:
///  `is_written_argument(argument)` reports an argument that a runner writes.
/// Why:
///  Anything else means the limits cannot be established from this record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// writtenExactArguments.has(argument) || argument.startsWith('--memory=') || argument.startsWith('--cpus=') || argument.startsWith('--pids-limit=');
/// ```
fn is_written_argument(argument: &str) -> bool {
    if WRITTEN_EXACT_ARGUMENTS.contains(&argument) {
        return true;
    }
    if argument.starts_with("--memory=") {
        return true;
    }
    if argument.starts_with("--cpus=") {
        return true;
    }
    if argument.starts_with("--pids-limit=") {
        return true;
    }
    return false;
}

/// What:
///  `write_diagnostic(writer, message)` writes one diagnostic line to a sink.
/// Why:
///  Standard error and test buffers both receive the same exact line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// console.error(message);
/// ```
fn write_diagnostic(
    writer: &mut dyn Write,
    message: &str,
) {
    let _written: std::io::Result<()> = writeln!(writer, "{message}");
    return;
}

/// What:
///  `js_number(text)` converts text the way JavaScript `Number(text)` does.
/// Why:
///  The reference reads the process bound through `Number`,
///  accepting spaces,
///  exponent forms and radix prefixes while refusing words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Number(text);
/// ```
pub(crate) fn js_number(text: &str) -> f64 {
    return parse_javascript_number(text);
}

/// What:
///  `is_js_integer(number)` reports the values JavaScript `Number.isInteger` accepts.
/// Why:
///  Unlimited (`-1`),
///  zero,
///  fractional and `NaN` process bounds are refused.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Number.isInteger(number);
/// ```
fn is_js_integer(number: f64) -> bool {
    return number.is_finite() && number.trunc() == number;
}

/// What:
///  `pids_number_to_u64(number)` turns an accepted whole process bound into the stored count.
/// Why:
///  The public limit type holds an unsigned whole process count.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// number; // already checked integral and >= 1
/// ```
fn pids_number_to_u64(number: f64) -> Option<u64> {
    if !number.is_finite() || number < 0.0 || number > (u64::MAX as f64) {
        return None;
    }
    // What: `Some(number as u64)` is the present variant holding the converted count.
    // Why:  The bound was already checked to fit the unsigned type.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return number;
    // ```
    return Some(number as u64);
}

/// What:
///  `container_limits_of(limits)` reads a manifest's `limits` field and writes refusals to standard error.
/// Why:
///  Gate evidence and planted-control records store their Podman arguments here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// containerLimitsOf(manifest.limits);
/// ```
pub fn container_limits_of(limits: &Value) -> Option<ExecutionLimits> {
    let stderr_handle = std::io::stderr();
    let mut stderr = stderr_handle.lock();
    return container_limits_of_into(limits, &mut stderr);
}

/// What:
///  `container_limits_of_into(limits, stderr)` is the reader with a chosen diagnostic sink.
/// Why:
///  The same implementation serves production and the captured fixture comparisons.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// containerLimitsOf(limits: unknown): readonly ExecutionLimits[]
/// ```
pub(crate) fn container_limits_of_into(
    limits: &Value,
    stderr: &mut dyn Write,
) -> Option<ExecutionLimits> {
    let entries: &Vec<Value> = match limits {
        // What: `Value::Array(entries)` matches the array form with its elements.
        // Why:  Any other JSON kind is not an argument list and gives no record or diagnostic.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!Array.isArray(limits)) return [];
        // ```
        Value::Array(entries) => entries,
        _ => return None,
    };
    for entry in entries.iter() {
        if !entry.is_string() {
            let rendered: String = json_text(limits);
            let message: String = format!(
                "The recorded container arguments hold {rendered}, which the runners do not write, so the effective limits cannot be established."
            );
            write_diagnostic(stderr, message.as_str());
            return None;
        }
    }
    for entry in entries.iter() {
        let text: &str = entry.as_str()?;
        if !is_written_argument(text) {
            let rendered: String = json_text(entry);
            let message: String = format!(
                "The recorded container arguments hold {rendered}, which the runners do not write, so the effective limits cannot be established."
            );
            write_diagnostic(stderr, message.as_str());
            return None;
        }
    }
    let mut memories: Vec<&str> = Vec::new();
    let mut pids_limits: Vec<&str> = Vec::new();
    for entry in entries.iter() {
        let text: &str = entry.as_str()?;
        if let Some(value) = text.strip_prefix("--memory=") {
            memories.push(value);
        }
        if let Some(value) = text.strip_prefix("--pids-limit=") {
            pids_limits.push(value);
        }
    }
    if memories.len() != 1 || pids_limits.len() != 1 {
        write_diagnostic(
            stderr,
            "The recorded container arguments do not hold exactly one --memory= and one --pids-limit=, so the effective limits cannot be established.",
        );
        return None;
    }
    let memory: &str = memories[0];
    let pids: &str = pids_limits[0];
    let pids_number: f64 = js_number(pids);
    if !is_js_integer(pids_number) || trim_javascript(pids).is_empty() {
        return None;
    }
    if pids_number < 1.0 {
        let message: String = format!(
            "The recorded process limit {pids} is not a finite bound, so it cannot be compared."
        );
        write_diagnostic(stderr, message.as_str());
        return None;
    }
    let pids_limit: u64 = pids_number_to_u64(pids_number)?;
    match memory_bytes(memory) {
        Ok(bytes) => {
            if bytes == 0 {
                write_diagnostic(
                    stderr,
                    &format!(
                        "The recorded memory limit {memory} cannot be compared: Error: a memory limit of 0 means unlimited"
                    ),
                );
                return None;
            }
            // What: `Some(ExecutionLimits { ... })` is the present variant with the accepted bounds.
            // Why:  The record is now proven to state its limits in the runners' own forms.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return [{ memory, pidsLimit: Number(pids) }];
            // ```
            return Some(ExecutionLimits {
                memory: memory.to_string(),
                pids_limit,
            });
        }
        Err(error) => {
            let message: String = format!(
                "The recorded memory limit {memory} cannot be compared: {}: {error}",
                error.name()
            );
            write_diagnostic(stderr, message.as_str());
            return None;
        }
    }
}

/// What:
///  `limits_at_least(campaign, recorded)` decides whether a campaign has at least the gate's bounds.
/// Why:
///  A campaign running with less memory or fewer processes cannot use the gate's pass as proof.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// memoryBytes(campaign.memory) >= memoryBytes(recorded.memory) && campaign.pidsLimit >= recorded.pidsLimit;
/// ```
pub fn limits_at_least(
    campaign: &ExecutionLimits,
    recorded: &ExecutionLimits,
) -> Result<bool, CargoMutantsToolingError> {
    let campaign_bytes: u64 = memory_bytes(campaign.memory.as_str())?;
    let recorded_bytes: u64 = memory_bytes(recorded.memory.as_str())?;
    return Ok(campaign_bytes >= recorded_bytes && campaign.pids_limit >= recorded.pids_limit);
}

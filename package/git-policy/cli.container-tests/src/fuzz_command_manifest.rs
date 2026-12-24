//! What:
//!  The campaign manifest written beside the evidence of one fuzz run.
//! Why:
//!  The manifest records the base image,
//!  compiler version,
//!  target list,
//!  sanitizer,
//!  input bound,
//!  time limit and container bounds in the captured field order.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! await writeFile(join(evidence, 'manifest.json'), `${JSON.stringify({ baseImage, baseImageId, compilerVersion, targets, sanitizer, maxInputBytes, secondsPerTarget, memory, buildMemory, cpus, pids, compilerMount }, null, 2)}\n`);
//! ```

/// Import the typed refusal.
use crate::fuzz_command_error::FuzzCommandError;
/// Import the fuzz package bounds and constants.
use crate::fuzz_options_images::{
    BUILD_MEMORY,
    MAX_INPUT_BYTES,
};
/// Import the registered target table.
use crate::fuzz_options_targets::TARGETS;
/// Import the default container limits record.
use monochromatic_mutation_test_cli_cargo_mutants::container_options_limits::default_container_limits;
/// Import serialization.
use serde::Serialize;

/// What:
///  The manifest document in captured field order.
/// Why:
///  Readers compare the exact fields and their values while both implementations exist.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Manifest = { baseImage: string; baseImageId: string; compilerVersion: string; targets: string[]; sanitizer: string; maxInputBytes: number; secondsPerTarget: number; memory: string; buildMemory: string; cpus: number; pids: number; compilerMount: string };
/// ```
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct CampaignManifest {
    /// Resolved CachyOS image reference.
    base_image: String,
    /// Inspected local copy ID without the `sha256:` prefix.
    base_image_id: String,
    /// Trimmed `rustc --version` output.
    compiler_version: String,
    /// Every registered target name in registration order.
    targets: Vec<&'static str>,
    /// Sanitizer named by the capture:
    /// address.
    sanitizer: &'static str,
    /// Largest generated input in bytes.
    max_input_bytes: u32,
    /// Seconds each selected target fuzzes.
    seconds_per_target: u32,
    /// Default run-container memory text.
    memory: String,
    /// Compile-container memory text.
    build_memory: String,
    /// Default CPU count.
    cpus: serde_json::Value,
    /// Default process cap.
    pids: u64,
    /// Description of the compiler mount lifetime.
    compiler_mount: &'static str,
}

/// What:
///  Convert a number to JSON the way JavaScript serializes ordinary counts.
/// Why:
///  The shared limit record stores CPUs as a float,
///  while the captured manifest writes `2` and not `2.0`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.stringify(2) === '2';
/// ```
fn count_json(number: f64) -> serde_json::Value {
    if number.fract() == 0.0 && number >= 0.0 && number <= (u64::MAX as f64) {
        return serde_json::Value::from(number as u64);
    }
    return match serde_json::Number::from_f64(number) {
        Some(serialized) => serde_json::Value::Number(serialized),
        None => serde_json::Value::Null,
    };
}

/// What:
///  Render the manifest text with two-space indentation and a trailing newline.
/// Why:
///  The captured evidence compares the manifest bytes exactly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// `${JSON.stringify(manifest, null, 2)}\n`;
/// ```
pub fn manifest_json_text(
    base_image: &str,
    base_image_id: &str,
    compiler_version: &str,
    seconds_per_target: u32,
) -> Result<String, FuzzCommandError> {
    let defaults = default_container_limits();
    let mut targets: Vec<&'static str> = Vec::<&'static str>::new();
    for target in TARGETS {
        targets.push(target.name);
    }
    let manifest = CampaignManifest {
        base_image: String::from(base_image),
        base_image_id: String::from(base_image_id),
        compiler_version: String::from(compiler_version),
        targets,
        sanitizer: "address",
        max_input_bytes: MAX_INPUT_BYTES,
        seconds_per_target,
        memory: defaults.memory.clone(),
        build_memory: String::from(BUILD_MEMORY),
        cpus: count_json(defaults.cpus),
        pids: defaults.pids_limit,
        compiler_mount: "read-only during compilation with container label isolation disabled; absent during fuzzing",
    };
    return match serde_json::to_string_pretty(&manifest) {
        Ok(text) => Ok(format!("{text}\n")),
        Err(error) => Err(FuzzCommandError::Named {
            name: String::from("Error"),
            message: error.to_string(),
        }),
    };
}

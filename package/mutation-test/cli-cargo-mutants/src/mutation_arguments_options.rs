//! What:
//!  The fallible launcher command-line parser and its validation rules.
//! Why:
//!  One launch needs required flags,
//!  defaults,
//!  environment fallbacks and every value checked before any unit starts.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { parseLauncherOptions } from './options.ts';
//! ```

/// Import the campaign option helpers shared with the launcher.
use crate::mutation_arguments_campaign_options::{
    examine_pattern_of,
    passes_of,
};
/// Import the options defaults,
/// flags and environment variable names.
use crate::mutation_arguments_constants::{
    DEFAULT_ATTEMPTS,
    DEFAULT_NAME_PREFIX,
    DEFAULT_RETRY_MARKER,
    DEFAULT_SCOPE_FLAG,
    DEFAULT_TAG_TEMPLATE,
    DEFAULT_TIMEOUT_SECONDS,
    DEFAULT_UNIT_CPU_QUOTA,
    DEFAULT_UNIT_MEMORY_MAX,
    DEFAULT_UNIT_TASKS_MAX,
    LOCK_DIRECTORY_ENVIRONMENT_VARIABLE,
    ROOT_ENVIRONMENT_VARIABLE,
    SCRATCH_SEGMENT_AGENT,
    SCRATCH_SEGMENT_TEMP,
    SLOT_COUNT_ENVIRONMENT_VARIABLE,
    UNIT_TEMPORARY_SEGMENT,
};
/// Import the validator functions for every option value.
use crate::mutation_arguments_validate::{
    environment_entry,
    image_repository_name,
    image_tag_name,
    non_empty_text,
    plain_name,
    positive_whole_number,
    systemd_value,
};
/// Import the clap reader of typed raw launcher fields.
use crate::mutation_arguments_launcher_flags::{
    LauncherFlags,
    parse_launcher_flags,
};
/// Import the flag fallback and usage-suffix helpers.
use crate::mutation_arguments_option_fallbacks::{
    flag_or_environment,
    with_usage,
};
/// Import the typed error and options record this parser produces.
use crate::mutation_arguments_launcher_options::{
    LauncherOptions,
    LauncherOptionsError,
    LauncherParseInput,
};
/// Import the pure POSIX join and resolve helpers.
use crate::mutation_arguments_paths::{
    join_posix,
    resolve_posix,
};

/// What:
///  Read the launcher command line,
///  apply defaults and environment fallbacks and validate every value.
/// Why:
///  Nothing starts or is created here;
///  the returned record feeds unit planning and image checks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// parseLauncherOptions({ argv, environment, home, packageDirectory })
/// ```
pub fn parse_launcher_options(
    input: &LauncherParseInput<'_>,
) -> Result<LauncherOptions, LauncherOptionsError> {
    // What: Ask clap for the raw fields and convert its rejection into the parser variant.
    // Why: Unknown flags and flag values missing at the end are parser errors, not tooling errors.
    let raw: LauncherFlags = match parse_launcher_flags(input.argv) {
        Ok(parsed) => parsed,
        Err(error) => {
            return Err(LauncherOptionsError::Parser {
                message: error.to_string(),
            });
        }
    };
    // What: Check that a label and at least one file were given.
    // Why: These positionals are required before any option value is validated.
    let label_text: &str = match raw.label.as_deref() {
        Some(label) if !raw.files.is_empty() => label,
        _ => {
            return Err(LauncherOptionsError::Tooling(
                crate::mutation_arguments_error::CargoMutantsToolingError::new(with_usage(
                    "A label and at least one file are required.",
                )),
            ));
        }
    };
    // What: Both `--task` and `--tag-env` must be present as option strings.
    // Why: The error names both and appends usage.
    if raw.task.is_none() || raw.tag_env.is_none() {
        return Err(LauncherOptionsError::Tooling(
            crate::mutation_arguments_error::CargoMutantsToolingError::new(with_usage(
                "--task and --tag-env are required.",
            )),
        ));
    }
    // What: `--image-repository` must be present.
    // Why: Without it the launcher cannot make or check unit tags.
    if raw.image_repository.is_none() {
        return Err(LauncherOptionsError::Tooling(
            crate::mutation_arguments_error::CargoMutantsToolingError::new(with_usage(
                "--image-repository is required: the repository of the image each unit runs, so the launcher can make or check the unit tags before it starts anything.",
            )),
        ));
    }
    // What: Build the scratch directory under home.
    // Why: Default log and temporary directories live below it.
    let scratch: String = join_posix(&[
        input.home,
        SCRATCH_SEGMENT_TEMP,
        SCRATCH_SEGMENT_AGENT,
    ]);
    // What: Read the slot count from the flag or environment fallback.
    // Why: The units do not inherit the environment, so the launcher forwards this value.
    let slot_count: Option<&str> = flag_or_environment(
        raw.slot_count.as_ref(),
        input.environment,
        SLOT_COUNT_ENVIRONMENT_VARIABLE,
    );
    // What: Read the lock directory from the flag or environment fallback.
    // Why: The slot claim directory must be shared by all launchers on the host.
    let lock_directory: Option<&str> = flag_or_environment(
        raw.lock_dir.as_ref(),
        input.environment,
        LOCK_DIRECTORY_ENVIRONMENT_VARIABLE,
    );
    // What: Build the limiter arguments that were named, in slot-count then lock-dir order.
    // Why: Unnamed values stay absent so the limiter's own defaults apply.
    let mut gate_slot_arguments: Vec<String> = Vec::new();
    if let Some(value) = slot_count {
        let count: u64 = positive_whole_number("--slot-count", value)?;
        gate_slot_arguments.push(String::from("--slot-count"));
        gate_slot_arguments.push(count.to_string());
    }
    if let Some(value) = lock_directory {
        gate_slot_arguments.push(String::from("--lock-dir"));
        // What: Resolve the lock directory against the injected working directory.
        // Why: The limiter receives an absolute claim directory.
        let resolved: String = resolve_posix(input.working_directory, value);
        gate_slot_arguments.push(resolved);
    }
    // What: Keep `PATH` exactly when the environment holds it, including empty text.
    // Why: Every unit starts with a bare environment and needs the launcher's search path.
    let path: Option<String> = input.environment.get("PATH").cloned();
    // What: Validate the label positional.
    // Why: It becomes part of unit and log names.
    let label: String = plain_name("label", label_text)?;
    // What: Validate every file positional in argument order.
    // Why: A file name reaches a shell body and must be non-empty text without NUL.
    let mut files: Vec<String> = Vec::new();
    for file in &raw.files {
        files.push(non_empty_text("file", file.as_str())?);
    }
    // What: Validate the required task and tag variable.
    // Why: Both were checked present above; their text must also be non-empty without NUL.
    let task_value: &str = raw.task.as_deref().unwrap_or_default();
    let task: String = non_empty_text("--task", task_value)?;
    let tag_env_value: &str = raw.tag_env.as_deref().unwrap_or_default();
    let tag_environment_variable: String = non_empty_text("--tag-env", tag_env_value)?;
    // What: Validate the image repository text.
    // Why: It forms the repository half of every unit image reference.
    let repository_value: &str = raw.image_repository.as_deref().unwrap_or_default();
    let image_repository: String = image_repository_name("--image-repository", repository_value)?;
    // What: Validate the source tag only when it was given.
    // Why: Its absence means unit tags must already exist.
    let from_tag: Option<String> = match raw.from_tag.as_deref() {
        Some(value) => Some(image_tag_name("--from-tag", value)?),
        None => None,
    };
    // What: Read the tag template or its default.
    // Why: An explicitly empty template is rejected by the non-empty check.
    let tag_template_value: &str = match raw.tag_template.as_deref() {
        Some(value) => value,
        None => DEFAULT_TAG_TEMPLATE,
    };
    let tag_template: String = non_empty_text("--tag-template", tag_template_value)?;
    // What: Validate every `--setenv` entry and refuse launcher-owned names.
    // Why: `TMPDIR`,
    //  `PATH` and `HOME` are set by the launcher for every unit.
    let mut extra_environment: Vec<String> = Vec::new();
    for entry in &raw.setenv {
        let accepted: String = environment_entry(entry.as_str())?;
        // What: Find the equals byte that ends the variable name.
        // Why: Only the name decides whether the launcher owns the variable.
        let separator: usize = accepted.find('=').unwrap_or_default();
        let name: &str = &accepted[..separator];
        if name == "TMPDIR" {
            return Err(LauncherOptionsError::Tooling(
                crate::mutation_arguments_error::CargoMutantsToolingError::new(format!(
                    "--setenv cannot set {name}; the launcher sets TMPDIR for every unit and --tmp-dir chooses it, got {}.",
                    crate::mutation_arguments_json_text::javascript_json_string(accepted.as_str())
                )),
            ));
        }
        if name == "PATH" {
            return Err(LauncherOptionsError::Tooling(
                crate::mutation_arguments_error::CargoMutantsToolingError::new(format!(
                    "--setenv cannot set {name}; the launcher forwards its own PATH to every unit, got {}.",
                    crate::mutation_arguments_json_text::javascript_json_string(accepted.as_str())
                )),
            ));
        }
        if name == "HOME" {
            return Err(LauncherOptionsError::Tooling(
                crate::mutation_arguments_error::CargoMutantsToolingError::new(format!(
                    "--setenv cannot set {name}; the launcher sets HOME for every unit, got {}.",
                    crate::mutation_arguments_json_text::javascript_json_string(accepted.as_str())
                )),
            ));
        }
        extra_environment.push(accepted);
    }
    // What: Take the scope prefix unchanged or empty when absent.
    // Why: The prefix is a path piece rather than a validated name.
    let scope_prefix: String = match raw.scope_prefix.as_deref() {
        Some(value) => String::from(value),
        None => String::new(),
    };
    // What: Validate the scope flag or use the default.
    // Why: It is inserted into task arguments and must be non-empty.
    let scope_flag_value: &str = match raw.scope_flag.as_deref() {
        Some(value) => value,
        None => DEFAULT_SCOPE_FLAG,
    };
    let scope_flag: String = non_empty_text("--scope-flag", scope_flag_value)?;
    // What: Derive the default root path from the package directory.
    // Why: The package directory is three levels below the checkout root.
    let default_root_joined: String = join_posix(&[
        input.package_directory,
        "..",
        "..",
        "..",
    ]);
    let root_source: String = match raw.root.as_deref() {
        Some(value) => String::from(value),
        None => match input.environment.get(ROOT_ENVIRONMENT_VARIABLE) {
            Some(value) => String::from(value.as_str()),
            None => default_root_joined,
        },
    };
    let root: String = resolve_posix(input.working_directory, root_source.as_str());
    // What: Resolve the log directory from its flag or the scratch base.
    // Why: Logs default under `<home>/temp/agent`.
    let log_source: String = match raw.log_dir.as_deref() {
        Some(value) => String::from(value),
        None => scratch.clone(),
    };
    let log_directory: String = resolve_posix(input.working_directory, log_source.as_str());
    // What: Resolve the temporary directory from its flag or `<scratch>/tmp`.
    // Why: Each unit's `TMPDIR` never uses the system temporary directory.
    let default_tmp: String = join_posix(&[scratch.as_str(), UNIT_TEMPORARY_SEGMENT]);
    let tmp_source: String = match raw.tmp_dir.as_deref() {
        Some(value) => String::from(value),
        None => default_tmp,
    };
    let temporary_directory: String = resolve_posix(input.working_directory, tmp_source.as_str());
    // What: Validate the unit and log prefixes or use the default name.
    // Why: Both become parts of file names.
    let unit_prefix_value: &str = match raw.unit_prefix.as_deref() {
        Some(value) => value,
        None => DEFAULT_NAME_PREFIX,
    };
    let unit_prefix: String = plain_name("--unit-prefix", unit_prefix_value)?;
    let log_prefix_value: &str = match raw.log_prefix.as_deref() {
        Some(value) => value,
        None => DEFAULT_NAME_PREFIX,
    };
    let log_prefix: String = plain_name("--log-prefix", log_prefix_value)?;
    // What: Resolve the limiter script path or default to this package's script.
    // Why: The units run the limiter through this absolute path.
    let default_gate_slot: String = join_posix(&[
        input.package_directory,
        "bin",
        "gate-slot.ts",
    ]);
    let gate_slot_source: String = match raw.gate_slot.as_deref() {
        Some(value) => String::from(value),
        None => default_gate_slot,
    };
    let gate_slot_path: String = resolve_posix(input.working_directory, gate_slot_source.as_str());
    // What: Validate the systemd memory cap or use the default.
    // Why: The unit property accepts plain systemd text only.
    let unit_memory_value: &str = match raw.unit_memory_max.as_deref() {
        Some(value) => value,
        None => DEFAULT_UNIT_MEMORY_MAX,
    };
    let unit_memory_max: String = systemd_value("--unit-memory-max", unit_memory_value)?;
    // What: Validate the systemd CPU quota or use the default.
    // Why: It is placed into a unit property and must contain no blanks.
    let unit_cpu_value: &str = match raw.unit_cpu_quota.as_deref() {
        Some(value) => value,
        None => DEFAULT_UNIT_CPU_QUOTA,
    };
    let unit_cpu_quota: String = systemd_value("--unit-cpu-quota", unit_cpu_value)?;
    // What: Read the unit task limit as a typed positive whole number.
    // Why: It defaults to the measured power of two when absent.
    let unit_tasks_max: u64 = match raw.unit_tasks_max.as_deref() {
        Some(value) => positive_whole_number("--unit-tasks-max", value)?,
        None => DEFAULT_UNIT_TASKS_MAX,
    };
    // What: Read the test timeout as a typed positive whole number.
    // Why: It defaults to the shared per-mutant timeout when absent.
    let timeout_seconds: u64 = match raw.timeout.as_deref() {
        Some(value) => positive_whole_number("--timeout", value)?,
        None => DEFAULT_TIMEOUT_SECONDS,
    };
    // What: Validate the optional build timeout as a positive whole number.
    // Why: The task enforces its own maximum, so the launcher only checks the number grammar.
    let build_timeout_seconds: Option<u64> = match raw.build_timeout.as_deref() {
        Some(value) => Some(positive_whole_number("--build-timeout", value)?),
        None => None,
    };
    // What: Validate every examine pattern in argument order.
    // Why: The task receives one repeated flag per pattern.
    let mut examine: Vec<String> = Vec::new();
    for pattern in &raw.examine {
        examine.push(examine_pattern_of(Some(pattern.as_str()))?);
    }
    // What: Read the attempt count or use the default.
    // Why: It controls how many times a failed baseline reruns.
    let attempts: u64 = match raw.attempts.as_deref() {
        Some(value) => positive_whole_number("--attempts", value)?,
        None => DEFAULT_ATTEMPTS,
    };
    // What: Validate the retry marker or use the default.
    // Why: The marker is searched literally in each attempt log.
    let retry_marker_value: &str = match raw.retry_marker.as_deref() {
        Some(value) => value,
        None => DEFAULT_RETRY_MARKER,
    };
    let retry_marker: String = non_empty_text("--retry-marker", retry_marker_value)?;
    // What: Validate the optional container memory limit.
    // Why: Empty text means the flag was given without a usable value.
    let memory: Option<String> = match raw.memory.as_deref() {
        Some(value) => Some(non_empty_text("--memory", value)?),
        None => None,
    };
    // What: Validate the optional container CPU count.
    // Why: The task validates the value further but empty text is already rejected here.
    let cpus: Option<String> = match raw.cpus.as_deref() {
        Some(value) => Some(non_empty_text("--cpus", value)?),
        None => None,
    };
    // What: Validate the optional pass count.
    // Why: Absence leaves the task's default while any present value must be 1 or 2.
    let passes = match raw.passes.as_deref() {
        Some(value) => Some(passes_of(Some(value))?),
        None => None,
    };
    return Ok(LauncherOptions {
        label,
        files,
        task,
        tag_environment_variable,
        image_repository,
        from_tag,
        tag_template,
        extra_environment,
        scope_prefix,
        scope_flag,
        root,
        log_directory,
        temporary_directory,
        unit_prefix,
        log_prefix,
        gate_slot_path,
        gate_slot_arguments,
        unit_memory_max,
        unit_cpu_quota,
        unit_tasks_max,
        timeout_seconds,
        build_timeout_seconds,
        examine,
        attempts,
        retry_marker,
        memory,
        cpus,
        passes,
        home: String::from(input.home),
        path,
    });
}

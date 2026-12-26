//! What:
//!  Fixed defaults,
//!  option flags,
//!  limits and accepted character sets of the shared mutation arguments.
//! Why:
//!  Every command-line option has one named default,
//!  and validation messages and parsing share these constants.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { defaultTimeoutSeconds, timeoutFlag, ... } from './constants.ts';
//! ```

/// Memory cap of one campaign systemd unit unless overridden.
pub const DEFAULT_UNIT_MEMORY_MAX: &str = "12G";
/// CPU quota of one campaign systemd unit unless overridden.
pub const DEFAULT_UNIT_CPU_QUOTA: &str = "500%";
/// Task limit of one campaign systemd unit unless overridden.
pub const DEFAULT_UNIT_TASKS_MAX: u64 = 256;
/// Per-mutant test timeout in seconds unless overridden.
pub const DEFAULT_TIMEOUT_SECONDS: u64 = 900;
/// Per-mutant build timeout in seconds unless a product overrides it.
pub const DEFAULT_BUILD_TIMEOUT_SECONDS: u64 = 300;
/// Largest build timeout in seconds unless a product overrides it.
pub const MAXIMUM_BUILD_TIMEOUT_SECONDS: u64 = 3_600;
/// Runs per file while the baseline fails unless overridden.
pub const DEFAULT_ATTEMPTS: u64 = 3;
/// Text cargo-mutants prints when the unmutated baseline fails.
pub const DEFAULT_RETRY_MARKER: &str = "FAILED   Unmutated baseline";
/// Flag the campaign task takes once per source-file scope.
pub const DEFAULT_SCOPE_FLAG: &str = "--file";
/// Flag the campaign task takes for the per-mutant timeout.
pub const TIMEOUT_FLAG: &str = "--timeout";
/// Flag the campaign task takes for the per-mutant build timeout.
pub const BUILD_TIMEOUT_FLAG: &str = "--build-timeout";
/// Flag the campaign task takes per mutant-name pattern.
pub const EXAMINE_FLAG: &str = "--examine";
/// Flag the campaign task takes for the container memory limit.
pub const MEMORY_FLAG: &str = "--memory";
/// Flag the campaign task takes for the container CPU count.
pub const CPUS_FLAG: &str = "--cpus";
/// Flag the campaign task takes for the pass count.
pub const PASSES_FLAG: &str = "--passes";
/// Template placeholder standing for the campaign label.
pub const TAG_LABEL_PLACEHOLDER: &str = "{label}";
/// Template placeholder standing for the zero-based file index.
pub const TAG_INDEX_PLACEHOLDER: &str = "{index}";
/// Default image-tag template:
/// label followed by index.
pub const DEFAULT_TAG_TEMPLATE: &str = "{label}{index}";
/// Default prefix of systemd unit and log file names.
pub const DEFAULT_NAME_PREFIX: &str = "mutpar";
/// Environment variable naming the working tree when `--root` is absent.
pub const ROOT_ENVIRONMENT_VARIABLE: &str = "MUT_ROOT";
/// First scratch path segment under the home directory.
pub const SCRATCH_SEGMENT_TEMP: &str = "temp";
/// Second scratch path segment under the home directory.
pub const SCRATCH_SEGMENT_AGENT: &str = "agent";
/// Directory under scratch that each unit uses as `TMPDIR`.
pub const UNIT_TEMPORARY_SEGMENT: &str = "tmp";
/// Longest systemd unit name the launcher builds.
pub const MAXIMUM_UNIT_NAME_LENGTH: usize = 200;
/// Longest image tag Podman accepts.
pub const MAXIMUM_IMAGE_TAG_LENGTH: usize = 128;
/// Environment variable naming the slot count when the flag is absent.
pub const SLOT_COUNT_ENVIRONMENT_VARIABLE: &str = "GATE_SLOT_COUNT";
/// Environment variable naming the slot directory when the flag is absent.
pub const LOCK_DIRECTORY_ENVIRONMENT_VARIABLE: &str = "GATE_SLOT_DIRECTORY";
/// Longest whole-number text accepted by launcher options.
pub const MAXIMUM_WHOLE_NUMBER_DIGITS: usize = 10;
/// Characters kept in a systemd unit name part.
pub const UNIT_NAME_CHARACTERS: &str =
    "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-";
/// Characters kept in a log file name part.
pub const LOG_NAME_CHARACTERS: &str =
    "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789_.-";
/// Characters allowed after the first character of a label or prefix.
pub const PLAIN_NAME_CHARACTERS: &str =
    "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789_-";
/// Characters allowed in a systemd resource value.
pub const SYSTEMD_VALUE_CHARACTERS: &str =
    "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789.%";
/// Characters allowed after the first character of an image tag.
pub const IMAGE_TAG_CHARACTERS: &str =
    "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789_.-";
/// Characters allowed in an image repository after its first character.
pub const IMAGE_REPOSITORY_CHARACTERS: &str =
    "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789_.-/:";
/// Characters allowed after the first character of an environment variable name.
pub const ENVIRONMENT_NAME_CHARACTERS: &str =
    "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789_";
/// Decimal digits accepted by whole-number checks.
pub const DECIMAL_DIGITS: &str = "0123456789";
/// Letters and digits accepted as a first character of a plain name.
pub const ALPHANUMERIC_CHARACTERS: &str =
    "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789";
/// Letters and underscore accepted as a first character of an environment variable.
pub const WORD_START_CHARACTERS: &str = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz_";
/// First characters allowed in an image tag:
/// letters,
/// digits and underscore.
pub const IMAGE_TAG_FIRST_CHARACTERS: &str =
    "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789_";

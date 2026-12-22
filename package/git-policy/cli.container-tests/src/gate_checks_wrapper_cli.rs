//! What:
//!  The clap command line types of the gate checks wrapper.
//! Why:
//!  One parsed subcommand selects each ported operation with typed options,
//!  and clap owns help and mistyped option refusals.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // parse argv into a subcommand record.
//! ```

/// Import clap's parser and subcommand derives.
use clap::{
    Parser,
    Subcommand,
};

/// Import the caps type and default caps builder.
use crate::gate_checks_caps::{
    ScopeCaps,
    default_checks_unit_caps,
};
/// Import the recorded pair bounds as option defaults.
use crate::gate_checks_pair::{
    GATE_CHECK_DEADLINE_MILLISECONDS,
    GATE_STOP_GRACE_MILLISECONDS,
};
/// Import the container limits type for ensure subcommands.
use monochromatic_mutation_test_cli_cargo_mutants::container_options_limits::ContainerLimits;

/// One parsed command line of the gate checks wrapper.
#[derive(Debug, Parser)]
#[command(
    name = "check_wrapper",
    about = "Dispatch the ported gate checks operations to injected run layers"
)]
pub struct CheckWrapperCli {
    /// The selected operation.
    #[command(subcommand)]
    pub command: CheckWrapperCommand,
}

/// The ported operation one wrapper invocation selects.
#[derive(Debug, Subcommand)]
pub enum CheckWrapperCommand {
    /// Start and judge the gate's test and Clippy checks together.
    Pair {
        /// Bound each check is told,
        /// in milliseconds.
        #[arg(long, default_value_t = GATE_CHECK_DEADLINE_MILLISECONDS)]
        deadline_milliseconds: u64,
        /// Wait past the bound for a check that never settles,
        /// in milliseconds.
        #[arg(long, default_value_t = GATE_STOP_GRACE_MILLISECONDS)]
        stop_grace_milliseconds: u64,
        /// Gate task options after `--`:
        /// `--memory`,
        /// `--cpus`,
        /// `--pids-limit` and `--test-filter`.
        #[arg(last = true, allow_hyphen_values = true, num_args = 0..)]
        gate_arguments: Vec<String>,
    },
    /// Start the package's TypeScript checks beside a gate.
    StartChecks {
        /// Gate unit name without `.service`.
        #[arg(long)]
        gate_unit: String,
        /// Gate log path.
        #[arg(long)]
        gate_log: String,
        /// Commit the gate worktree is at.
        #[arg(long)]
        commit: String,
        /// Gate worktree path.
        #[arg(long)]
        worktree_path: String,
        /// Optional CPU quota override.
        #[arg(long)]
        unit_cpu_quota: Option<String>,
        /// Optional memory bound override.
        #[arg(long)]
        unit_memory_max: Option<String>,
        /// Optional task bound override.
        #[arg(long)]
        unit_tasks_max: Option<f64>,
        /// Optional disk weight override.
        #[arg(long)]
        unit_io_weight: Option<f64>,
    },
    /// Compute pass one of a two-pass mutation campaign.
    PassOne {
        /// Directory of the crate under test.
        #[arg(long)]
        crate_directory: String,
        /// Literal `--file` scope path,
        /// repeatable.
        #[arg(long = "scope", required = true)]
        scopes: Vec<String>,
        /// Campaign command words after `--`.
        #[arg(last = true, required = true)]
        command: Vec<String>,
    },
    /// Ensure and name the gate base image.
    EnsureTestBase {
        /// Memory bound text.
        #[arg(long, default_value = "2g")]
        memory: String,
        /// CPU count.
        #[arg(long, default_value_t = 2.0)]
        cpus: f64,
        /// Process bound.
        #[arg(long, default_value_t = 512)]
        pids_limit: u64,
    },
    /// Ensure and name the end-to-end base image.
    EnsureEndToEndBase {
        /// Memory bound text.
        #[arg(long, default_value = "2g")]
        memory: String,
        /// CPU count.
        #[arg(long, default_value_t = 2.0)]
        cpus: f64,
        /// Process bound.
        #[arg(long, default_value_t = 512)]
        pids_limit: u64,
    },
    /// Run the gate base download-step control.
    DownloadControl {
        /// Arguments after the script path,
        /// passed after `--`.
        #[arg(last = true, allow_hyphen_values = true, num_args = 0..)]
        arguments: Vec<String>,
    },
}

/// Build one caps record from defaults and optional command line overrides.
pub(crate) fn start_caps_from_cli(command: &CheckWrapperCommand) -> Option<ScopeCaps> {
    if let CheckWrapperCommand::StartChecks {
        unit_cpu_quota,
        unit_memory_max,
        unit_tasks_max,
        unit_io_weight,
        ..
    } = command
    {
        if unit_cpu_quota.is_none()
            && unit_memory_max.is_none()
            && unit_tasks_max.is_none()
            && unit_io_weight.is_none()
        {
            return None;
        }
        let mut caps: ScopeCaps = default_checks_unit_caps();
        if let Some(value) = unit_cpu_quota {
            caps.unit_cpu_quota = value.clone();
        }
        if let Some(value) = unit_memory_max {
            caps.unit_memory_max = value.clone();
        }
        if let Some(value) = unit_tasks_max {
            caps.unit_tasks_max = *value;
        }
        if let Some(value) = unit_io_weight {
            caps.unit_io_weight = *value;
        }
        return Some(caps);
    }
    return None;
}

/// Build one container limits record from one ensure subcommand's options.
pub(crate) fn ensure_limits_from_cli(
    memory: &str,
    cpus: f64,
    pids_limit: u64,
) -> ContainerLimits {
    return ContainerLimits {
        memory: String::from(memory),
        cpus,
        pids_limit,
    };
}

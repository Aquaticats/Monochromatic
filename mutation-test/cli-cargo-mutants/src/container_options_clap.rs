//! What:
//!  Reusable clap command-line options for the container memory,
//!  CPU and process bounds.
//! Why:
//!  A Rust program that owns these flags gets clap's generated usage text and exit status,
//!  while the pure task-argument parser still strips flags forwarded through another command.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // A program using optique would declare --memory, --cpus and --pids-limit as options.
//! ```

/// Import the typed tooling failure for rejected values.
use crate::container_options_errors::CargoMutantsToolingError;
/// Import the option-value validator shared with the pure parser.
use crate::container_options_limit_options::apply_limit;
/// Import the limit flag variants used to apply each parsed option.
use crate::container_options_limits::{
    ContainerLimitFlag,
    ContainerLimits,
    default_container_limits,
};
/// Import the clap argument-derive macro.
use clap::Args;

/// What:
///  `ContainerOptionOverrides` holds repeated clap values for the three limit flags.
/// Why:
///  A Rust command flattens this type and then validates the last value of each option with the same rules.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ContainerOptionOverrides = { memory?: string[]; cpus?: string[]; pidsLimit?: string[] };
/// ```
#[derive(Debug, Clone, Default, PartialEq, Eq, Args)]
pub struct ContainerOptionOverrides {
    /// What:
    ///  `memory: Vec<String>` collects every `--memory` value in order.
    ///  Its sibling `Option<String>` would reject a repeated flag instead of letting the last one win.
    /// Why:
    ///  The shared parser lets the last repeat of a limit option win.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// --memory <SIZE>
    /// ```
    #[arg(long = "memory", value_name = "SIZE")]
    pub memory: Vec<String>,
    /// What:
    ///  `cpus: Vec<String>` collects every `--cpus` value in order.
    ///  Its sibling `Option<String>` would reject a repeated flag instead of letting the last one win.
    /// Why:
    ///  The shared parser lets the last repeat of a limit option win.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// --cpus <COUNT>
    /// ```
    #[arg(long = "cpus", value_name = "COUNT")]
    pub cpus: Vec<String>,
    /// What:
    ///  `pids_limit: Vec<String>` collects every `--pids-limit` value in order.
    ///  Its sibling `Option<String>` would reject a repeated flag instead of letting the last one win.
    /// Why:
    ///  The shared parser lets the last repeat of a limit option win.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// --pids-limit <COUNT>
    /// ```
    #[arg(long = "pids-limit", value_name = "COUNT")]
    pub pids_limit: Vec<String>,
}

/// What:
///  `ContainerOptionOverrides::to_limits` validates the last value of each given option.
/// Why:
///  A clap command gets the same accepted forms and exact diagnostics as the TypeScript parser.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function toLimits(flags, acceptPidsLimit, base = defaultContainerLimits): ContainerLimits;
/// ```
impl ContainerOptionOverrides {
    /// What:
    ///  Applies the last memory,
    ///  CPU and process values onto the base limits.
    /// Why:
    ///  Callers can layer repeated command-line options over a product's own defaults.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const limits = flags.toLimits({ acceptPidsLimit: true, base: defaultContainerLimits });
    /// ```
    pub fn to_limits(
        &self,
        accept_pids_limit: bool,
        base: &ContainerLimits,
    ) -> Result<ContainerLimits, CargoMutantsToolingError> {
        let mut limits: ContainerLimits = base.clone();
        if let Some(value) = self.memory.last() {
            limits = apply_limit(&limits, ContainerLimitFlag::Memory, value.as_str())?;
        }
        if let Some(value) = self.cpus.last() {
            limits = apply_limit(&limits, ContainerLimitFlag::Cpus, value.as_str())?;
        }
        if let Some(value) = self.pids_limit.last() {
            if !accept_pids_limit {
                return Err(CargoMutantsToolingError::PidsLimitNotAccepted);
            }
            limits = apply_limit(&limits, ContainerLimitFlag::PidsLimit, value.as_str())?;
        }
        return Ok(limits);
    }

    /// What:
    ///  Validates these options over the shared default container limits.
    /// Why:
    ///  A command with no product-specific default starts from two gibibytes and two CPUs.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// flags.toLimits({ acceptPidsLimit: true, base: defaultContainerLimits });
    /// ```
    pub fn to_default_limits(
        &self,
        accept_pids_limit: bool,
    ) -> Result<ContainerLimits, CargoMutantsToolingError> {
        let base: ContainerLimits = default_container_limits();
        return self.to_limits(accept_pids_limit, &base);
    }
}

/// Sidecar unit controls for this module.
#[cfg(test)]
#[path = "container_options_clap_tests.rs"]
mod tests;

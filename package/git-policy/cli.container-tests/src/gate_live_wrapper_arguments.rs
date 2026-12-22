//! What:
//!  The gate task's options,
//!  limits and test filter parsed exactly as
//!  `test-native-container.ts` parses them.
//! Why:
//!  The live pair starts only after the limits and the optional filter are read,
//!  and each refusal keeps the shared tooling or verification class and sentence.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const parsed = parseContainerLimitOptions({ options: [...gateContainerLimitOptions, ...process.argv.slice(2)], acceptPidsLimit: true });
//! const filter = gateTestFilterOf({ options: parsed.rest });
//! ```

use monochromatic_mutation_test_cli_cargo_mutants::container_options_limit_options::{
    ParseContainerLimitOptionsInput,
    parse_container_limit_options,
};

use crate::container_image_gate_limits::{
    GATE_CONTAINER_LIMIT_OPTIONS,
    GateLimits,
    gate_limits_from,
};
use crate::gate_arguments_test_filter::{
    gate_test_filter_of,
    unknown_option_refusal,
};
use crate::gate_checks_error::NativeVerificationError;
use crate::gate_live_wrapper_error::GateLiveWrapperError;

/// What one gate run reads from its task options.
pub struct GateRunArguments {
    /// The suite,
    /// Clippy and build limits after the process floor and memory rules.
    pub limits: GateLimits,
    /// The optional nextest name filter for the suite container.
    pub filter: Option<String>,
}

/// Parse the gate task's arguments and apply the gate's own defaults.
pub fn parse_gate_run_arguments(
    arguments: &[String]
) -> Result<GateRunArguments, GateLiveWrapperError> {
    let mut options: Vec<String> = Vec::new();
    for word in GATE_CONTAINER_LIMIT_OPTIONS {
        options.push(String::from(word));
    }
    options.extend(arguments.iter().cloned());
    let empty: Vec<String> = Vec::new();
    let input: ParseContainerLimitOptionsInput<'_> = ParseContainerLimitOptionsInput {
        options: options.as_slice(),
        accept_pids_limit: true,
        valueless_flags: empty.as_slice(),
    };
    let parsed = parse_container_limit_options(&input)?;
    let filter = match gate_test_filter_of(parsed.rest.as_slice()) {
        Ok(found) => found,
        Err(error) => {
            return Err(GateLiveWrapperError::Verification(
                NativeVerificationError::new(error.message().to_string()),
            ));
        }
    };
    if !filter.unknown.is_empty() {
        return Err(GateLiveWrapperError::Verification(
            NativeVerificationError::new(unknown_option_refusal(filter.unknown.as_slice())),
        ));
    }
    let limits: GateLimits = gate_limits_from(&parsed.limits, parsed.given_flags.as_slice());
    return Ok(GateRunArguments {
        limits,
        filter: filter.filter,
    });
}

//! What:
//!  The gate task's options,
//!  limits and test filter parsed exactly as `test-native-container.ts` parses them.
//! Why:
//!  The live pair starts only after the limits and the optional filter are read,
//!  and each refusal keeps the shared tooling or verification class and sentence.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const parsed = parseContainerLimitOptions({ options: [...gateContainerLimitOptions, ...process.argv.slice(2)], acceptPidsLimit: true });
//! const filter = gateTestFilterOf({ options: parsed.rest });
//! ```

/// Import the shared container limit parser and its input type.
///
/// What:
///     `parse_container_limit_options` reads the limit flags into `ContainerLimits` and answers the leftover words,
///     and `ParseContainerLimitOptionsInput` is what it takes (the words,
///     whether `--pids-limit` is accepted
///     and the valueless flags);
///     their sibling `ContainerLimits` is its answer's limit field.
/// Why:
///     `parse_gate_run_arguments` reads the gate task's arguments through it so the refusals match the captured ones.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// parseContainerLimitOptions({ options: [...gateContainerLimitOptions, ...process.argv.slice(2)], acceptPidsLimit: true });
/// ```
use monochromatic_mutation_test_cli_cargo_mutants::container_options_limit_options::{
    ParseContainerLimitOptionsInput,
    parse_container_limit_options,
};

/// Import the gate's own default option words and the limits they derive.
///
/// What:
///     `GATE_CONTAINER_LIMIT_OPTIONS` is the gate's default option pair (`--cpus 4`) written before the person's arguments,
///     `GateLimits` is the checked suite,
///     Clippy and build limit records,
///     and `gate_limits_from` derives them from the parsed limits and the flags the person set;
///     their sibling is the bounds type holding complete argument arrays.
/// Why:
///     the gate task's arguments start from the gate's own defaults and end as checked limits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// gateLimitsFrom({ given, givenFlags });
/// ```
use crate::container_image_gate_limits::{
    GATE_CONTAINER_LIMIT_OPTIONS,
    GateLimits,
    gate_limits_from,
};
/// Import the test filter reader and the refusal sentence for an unknown word.
///
/// What:
///     `gate_test_filter_of` reads the optional nextest name filter from the words the limit parser left over,
///     and `unknown_option_refusal` writes the sentence for a word the filter does not accept;
///     their sibling is the parsed filter record.
/// Why:
///     `parse_gate_run_arguments` turns the leftover words into the filter or a refusal naming the unknown word.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// gateTestFilterOf({ options: parsed.rest });
/// ```
use crate::gate_arguments_test_filter::{
    gate_test_filter_of,
    unknown_option_refusal,
};
/// Import the verification refusal type.
///
/// What:
///     `NativeVerificationError` is one refusal with its recorded class name and sentence;
///     its sibling `CargoMutantsToolingError` is the mutation engine's refusal class.
/// Why:
///     an unknown filter word is wrapped in one and handed to the wrapper error's `Verification` branch.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// throw new NativeVerificationError(message);
/// ```
use crate::gate_checks_error::NativeVerificationError;
/// Import the gate live wrapper's refusal type.
///
/// What:
///     `GateLiveWrapperError` keeps each step's own failure type apart:
///     a verification refusal,
///     a tooling refusal,
///     a snapshot refusal and the others the live gate reports;
///     its sibling `NativeVerificationError` is the verification refusal it wraps.
/// Why:
///     `parse_gate_run_arguments` answers this error so a refused flag keeps its class name and sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { GateLiveWrapperError } from './gate-live-wrapper-error.ts';
/// ```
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

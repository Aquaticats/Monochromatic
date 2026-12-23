//! What:
//!  The command-line decisions of the gate test-container workflow,
//!  read before any sidecar check,
//!  context or image work starts.
//! Why:
//!  The TypeScript parses the gate's own CPU default and the person's limit and test-filter options,
//!  refuses unknown options early,
//!  then prints the raised process bound and memory line that the rest of the log depends on.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // parseContainerLimitOptions -> gateTestFilterOf -> gateLimitsFrom -> console.log(buildMemoryLine(...))
//! ```

/// Import the shared container limit parser and its input record.
use monochromatic_mutation_test_cli_cargo_mutants::container_options_limit_options::{
    ParseContainerLimitOptionsInput,
    parse_container_limit_options,
};
/// Import the checked gate limits builder,
/// record and memory line.
use crate::container_image_gate_limits::{
    GATE_CONTAINER_LIMIT_OPTIONS,
    GateLimits,
    build_memory_line,
    gate_limits_from,
};
/// Import the gate test filter reader and unknown option refusal.
use crate::gate_arguments_error::NativeVerificationError;
/// Import the two readers of the task's own leftover options.
///
/// What:
///     `gate_test_filter_of` reads the test filter out of the leftover options,
///     and `unknown_option_refusal` builds the refusal for an option the task does not know;
///     their sibling a bare scan here would accept an option the gate refuses.
/// Why:
///     the workflow refuses unknown options before any sidecar check or image work.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { gateTestFilterOf, unknownOptionRefusal } from './gate-arguments-test-filter.ts';
/// ```
use crate::gate_arguments_test_filter::{
    gate_test_filter_of,
    unknown_option_refusal,
};
/// Import the workflow error type.
use crate::test_container_workflow_error::TestContainerWorkflowError;

/// What:
///  The limits,
///  test filter and initial printed lines of one gate invocation.
/// Why:
///  The workflow needs the parsed decisions before it can build any image or print the first memory lines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ParsedGate = { limits: GateLimits; filter?: string; initialLines: string[] };
/// ```
#[derive(Debug, Clone, PartialEq)]
pub struct TestContainerWorkflowArguments {
    /// The suite,
    /// Clippy and build limits after the person's options.
    pub limits: GateLimits,
    /// The nextest name filter,
    /// absent when no option was given.
    pub filter: Option<String>,
    /// The raised process bound line and the memory bound line,
    /// in print order.
    pub printed_lines: Vec<String>,
}

/// Parse one gate invocation's arguments into typed decisions.
///
/// What:
///  Prepends the gate's own `--cpus 4` defaults,
///  parses the limit options,
///  reads `--test-filter` from the leftovers,
///  refuses unknown words,
///  and builds the limits and initial printed lines.
/// Why:
///  Every option decision and refusal sentence must equal the TypeScript before
///  the workflow touches a sidecar or image.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parseGate(argv): { limits: GateLimits; filter?: string; printed: string[] }
/// ```
pub fn parse_test_container_workflow_arguments(
    arguments: &[String],
) -> Result<TestContainerWorkflowArguments, TestContainerWorkflowError> {
    // The gate's own bounds come first so a person's repeat wins.
    let mut options: Vec<String> = Vec::new();
    for word in GATE_CONTAINER_LIMIT_OPTIONS {
        options.push(word.to_string());
    }
    options.extend(arguments.iter().cloned());
    // The gate task declares no valueless flags of its own.
    let valueless_flags: Vec<String> = Vec::new();
    let parser_input = ParseContainerLimitOptionsInput {
        options: options.as_slice(),
        accept_pids_limit: true,
        valueless_flags: valueless_flags.as_slice(),
    };
    let parsed = parse_container_limit_options(&parser_input)?;
    let test_filter = gate_test_filter_of(parsed.rest.as_slice())?;
    if !test_filter.unknown.is_empty() {
        let sentence: String = unknown_option_refusal(test_filter.unknown.as_slice());
        return Err(TestContainerWorkflowError::Arguments(
            NativeVerificationError::new(sentence),
        ));
    }
    let limits: GateLimits = gate_limits_from(&parsed.limits, &parsed.given_flags);
    let mut printed_lines: Vec<String> = Vec::new();
    if let Some(raised) = limits.raised.as_ref() {
        printed_lines.push(raised.clone());
    }
    printed_lines.push(build_memory_line(
        &limits.limits,
        &limits.clippy_limits,
        &limits.build_limits,
    ));
    return Ok(TestContainerWorkflowArguments {
        limits,
        filter: test_filter.filter,
        printed_lines,
    });
}

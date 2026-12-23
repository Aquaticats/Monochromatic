//! What:
//!  The unbound layer record that refuses every wrapper operation.
//! Why:
//!  The standalone wrapper binary has no production run layers until the integration session binds them,
//!  and no fallback may accept an operation without running its layer.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // A layer that throws "no run layers are bound" on every call.
//! ```

/// Import future and pin types for boxed check futures.
use std::future::Future;
/// Import the pinned reference type of a boxed future.
///
/// What:
///  `Pin` guarantees a value stays at one address while a reference to it exists;
///  its sibling `Box` may move its contents freely.
/// Why:
///  `UnboundLayers` answers `Pin<Box<dyn Future<...>>>` from its two check layer methods,
///  which refuse before a future is built.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // no move semantics; addresses are stable
/// ```
use std::pin::Pin;

/// Import the shared tooling error type for selection refusals.
use monochromatic_mutation_test_cli_cargo_mutants::mutation_arguments_error::CargoMutantsToolingError;

/// Import the command layer trait and outcome.
use crate::gate_checks_command::{
    GateCommandLayer,
    GateCommandOutcome,
    GateCommandRequest,
};
/// Import the verification refusal type.
use crate::gate_checks_error::NativeVerificationError;
/// Import pair layer types.
use crate::gate_checks_pair::{
    CaughtCheckValue,
    CommandOutcome,
    GateCheckRunLayers,
};
/// Import the selection adapter trait.
use crate::gate_checks_pass_one::TestSelectionArguments;
/// Import the test base layer trait and types.
use crate::gate_checks_test_base_layers::{
    BuildContext,
    TestBaseCommandOutcome,
    TestBaseCommandRequest,
    TestBaseLayers,
};

/// The refusal sentence every unbound layer answers with.
///
/// What:
///  `UNBOUND_LAYER_MESSAGE` names the missing binding and how to supply it.
/// Why:
///  a person reads why the standalone binary ran nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const UNBOUND_LAYER_MESSAGE = 'no run layers are bound ...';
/// ```
pub const UNBOUND_LAYER_MESSAGE: &str = "no run layers are bound to check_wrapper; pass the actual run layers through dispatch_check_wrapper";

/// The layer record whose every operation refuses.
///
/// What:
///  `UnboundLayers` implements every layer trait by returning `UNBOUND_LAYER_MESSAGE`;
///  its sibling a silent success would accept without running.
/// Why:
///  the executable must fail closed until the actual layers are bound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const unboundLayers: CheckWrapperLayers = { /* every call throws */ };
/// ```
#[derive(Debug, Clone, Copy)]
pub struct UnboundLayers;

/// Refuse every test-suite call because no layer is bound.
impl GateCheckRunLayers for UnboundLayers {
    /// Answer a failed future naming the missing binding.
    fn test_run<'a>(
        &'a self,
        _deadline_milliseconds: u64,
    ) -> Pin<Box<dyn Future<Output = Result<(), CaughtCheckValue>> + 'a>> {
        return Box::pin(async move {
            return Err(CaughtCheckValue::error(UNBOUND_LAYER_MESSAGE));
        });
    }

    /// Answer a failed future naming the missing binding.
    fn clippy_run<'a>(
        &'a self,
        _deadline_milliseconds: u64,
    ) -> Pin<Box<dyn Future<Output = Result<CommandOutcome, CaughtCheckValue>> + 'a>> {
        return Box::pin(async move {
            return Err(CaughtCheckValue::error(UNBOUND_LAYER_MESSAGE));
        });
    }
}

/// Refuse every command run because no layer is bound.
impl GateCommandLayer for UnboundLayers {
    /// Answer an outcome carrying the missing-binding problem.
    fn run(
        &self,
        _request: &GateCommandRequest<'_>,
    ) -> GateCommandOutcome {
        return GateCommandOutcome {
            status: -1,
            stdout: String::new(),
            stderr: String::new(),
            timed_out: false,
            problem: Some(String::from(UNBOUND_LAYER_MESSAGE)),
        };
    }
}

/// Refuse every test-selection request because no layer is bound.
impl TestSelectionArguments for UnboundLayers {
    /// Answer the tooling refusal naming the missing binding.
    fn select_tests_arguments(
        &self,
        _command: &[String],
        _filterset: &str,
    ) -> Result<Vec<String>, CargoMutantsToolingError> {
        return Err(CargoMutantsToolingError::new(UNBOUND_LAYER_MESSAGE));
    }
}

/// Refuse every test base command and context creation because no layer is bound.
impl TestBaseLayers for UnboundLayers {
    /// Answer the verification refusal naming the missing binding.
    fn run_command(
        &self,
        _request: &TestBaseCommandRequest,
    ) -> Result<TestBaseCommandOutcome, NativeVerificationError> {
        return Err(NativeVerificationError::new(UNBOUND_LAYER_MESSAGE));
    }

    /// Answer the verification refusal naming the missing binding.
    fn create_build_context(
        &self,
        _prefix: &str,
    ) -> Result<BuildContext, NativeVerificationError> {
        return Err(NativeVerificationError::new(UNBOUND_LAYER_MESSAGE));
    }
}

//! What:
//!  The live implementation of the gate checks wrapper layers.
//! Why:
//!  The standalone `check_wrapper` executable binds these layers instead of refusing every operation,
//!  so its pair command drives the assembled gate entry point and its other commands drive the real base,
//!  command and selection implementations.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const layers = { ...baseLayers, runGateChecks: runGateLivePair };
//! ```

/// Import the map ordered by key:
/// the process environment reaches the configuration as a sorted name-to-value map.
use std::collections::BTreeMap;
/// Import the `Future` trait:
/// the layer methods return boxed futures that the wrapper binary awaits.
use std::future::Future;
/// Import the `Pin` pointer wrapper that keeps a boxed future in place while it is awaited.
use std::pin::Pin;

/// Import the shared tooling refusal that the test selection rewrite can return.
use monochromatic_mutation_test_cli_cargo_mutants::mutation_arguments_error::CargoMutantsToolingError;

/// Import the gate command layer trait,
/// its outcome and its request record that this wrapper implements.
use crate::gate_checks_command::{
    GateCommandLayer,
    GateCommandOutcome,
    GateCommandRequest,
};
/// Import the verification refusal the base command and build context methods answer on failure.
use crate::gate_checks_error::NativeVerificationError;
/// Import the pair's caught value,
/// command outcome and the layer trait whose single-check methods this wrapper refuses.
use crate::gate_checks_pair::{
    CaughtCheckValue,
    CommandOutcome,
    GateCheckRunLayers,
};
/// Import the test selection trait whose argument rewrite the live base layer implements.
use crate::gate_checks_pass_one::TestSelectionArguments;
/// Import the base layer trait,
/// its request and outcome records,
/// the build context record and the locations record this wrapper delegates and exposes.
use crate::gate_checks_test_base_layers::{
    BuildContext,
    TestBaseCommandOutcome,
    TestBaseCommandRequest,
    TestBaseLayers,
    TestBaseLocations,
};
/// Import the wrapper layer trait,
/// its refusal type and the pair request record that the standalone binary calls.
use crate::gate_checks_wrapper::{
    CheckWrapperError,
    CheckWrapperLayers,
    PairRunRequest,
};
/// Import the live base layer that runs the base image command and the build context creation.
use crate::gate_live_base::LiveBase;
/// Import the gate run's configuration record that the wrapper stores and lends to callers.
use crate::gate_live_wrapper_configuration::LiveWrapperConfiguration;
/// Import the gate's refusal type that construction and the pair run answer.
use crate::gate_live_wrapper_error::GateLiveWrapperError;
/// Import the assembled live pair runner that the wrapper's pair method awaits.
use crate::gate_live_wrapper_run_pair::run_live_gate_pair;

/// The refusal sentence for a direct check-layer call on the live wrapper.
pub const LIVE_PAIR_DIRECT_CALL_MESSAGE: &str = "the live wrapper runs both gate checks through its assembled pair command, not one check layer alone";

/// The production layer record the standalone wrapper binary binds.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LiveWrapper {
    /// The live test base,
    /// selection and gate command layers.
    base: LiveBase,
    /// The paths,
    /// environment and programs of this gate run.
    configuration: LiveWrapperConfiguration,
}

/// Builds the live wrapper from the process environment or a given configuration and lends that configuration to callers.
impl LiveWrapper {
    /// Build the live wrapper for the process's working directory and environment.
    pub fn from_process(
        environment: BTreeMap<String, String>
    ) -> Result<Self, GateLiveWrapperError> {
        let configuration: LiveWrapperConfiguration =
            LiveWrapperConfiguration::from_process(environment)?;
        return Ok(Self::with_configuration(configuration));
    }

    /// Build the live wrapper for one explicit configuration.
    pub fn with_configuration(configuration: LiveWrapperConfiguration) -> Self {
        let base: LiveBase = LiveBase::with_context_base(configuration.context_base());
        return Self {
            base,
            configuration,
        };
    }

    /// Lend the configuration this wrapper was built with.
    pub fn configuration(&self) -> &LiveWrapperConfiguration {
        return &self.configuration;
    }
}

/// Delegates the base image command and build context creation to the live base,
/// running the command off the runtime thread when a runtime is current.
impl TestBaseLayers for LiveWrapper {
    /// Delegate one base image command to the live base layer.
    ///
    /// What:
    ///  runs the synchronous base command on a plain thread when the caller is inside a tokio runtime,
    ///  because the shared base runner builds its own current-thread runtime;
    ///  its sibling calling the base directly would panic under a runtime context.
    /// Why:
    ///  the wrapper binary awaits dispatch inside its tokio runtime.
    fn run_command(
        &self,
        request: &TestBaseCommandRequest,
    ) -> Result<TestBaseCommandOutcome, NativeVerificationError> {
        if tokio::runtime::Handle::try_current().is_ok() {
            return std::thread::scope(|scope| {
                let handle = scope.spawn(|| return self.base.run_command(request));
                return match handle.join() {
                    Ok(result) => result,
                    Err(_panic) => Err(NativeVerificationError::new(
                        "the base image command thread panicked",
                    )),
                };
            });
        }
        return self.base.run_command(request);
    }

    /// Delegate one build context creation to the live base layer.
    fn create_build_context(
        &self,
        prefix: &str,
    ) -> Result<BuildContext, NativeVerificationError> {
        return self.base.create_build_context(prefix);
    }
}

/// Delegates the shared test selection rewrite to the live base layer.
impl TestSelectionArguments for LiveWrapper {
    /// Delegate the shared test selection rewrite to the live base layer.
    fn select_tests_arguments(
        &self,
        command: &[String],
        filterset: &str,
    ) -> Result<Vec<String>, CargoMutantsToolingError> {
        return self.base.select_tests_arguments(command, filterset);
    }
}

/// Delegates one gate command to the live base layer.
impl GateCommandLayer for LiveWrapper {
    /// Delegate one gate command to the live base layer.
    fn run(
        &self,
        request: &GateCommandRequest<'_>,
    ) -> GateCommandOutcome {
        return self.base.run(request);
    }
}

/// Refuses direct suite and Clippy layer calls because the live wrapper runs both only through its assembled pair.
impl GateCheckRunLayers for LiveWrapper {
    /// Refuse a direct suite layer call that bypassed the assembled pair.
    fn test_run<'a>(
        &'a self,
        _deadline_milliseconds: u64,
    ) -> Pin<Box<dyn Future<Output = Result<(), CaughtCheckValue>> + 'a>> {
        return Box::pin(async move {
            return Err(CaughtCheckValue::error(LIVE_PAIR_DIRECT_CALL_MESSAGE));
        });
    }

    /// Refuse a direct Clippy layer call that bypassed the assembled pair.
    fn clippy_run<'a>(
        &'a self,
        _deadline_milliseconds: u64,
    ) -> Pin<Box<dyn Future<Output = Result<CommandOutcome, CaughtCheckValue>> + 'a>> {
        return Box::pin(async move {
            return Err(CaughtCheckValue::error(LIVE_PAIR_DIRECT_CALL_MESSAGE));
        });
    }
}

/// Runs the assembled live gate pair and reports its refusal as the wrapper's typed error,
/// and exposes the base image locations.
impl CheckWrapperLayers for LiveWrapper {
    /// Run the assembled live gate pair and keep its typed refusal.
    fn run_pair<'a>(
        &'a self,
        request: &'a PairRunRequest<'a>,
        print_out: &'a mut dyn FnMut(&str),
        print_error: &'a mut dyn FnMut(&str),
    ) -> Pin<Box<dyn Future<Output = Result<(), CheckWrapperError>> + 'a>> {
        return Box::pin(async move {
            match run_live_gate_pair(&self.configuration, request, print_out, print_error).await {
                Ok(()) => return Ok(()),
                Err(error) => {
                    return Err(CheckWrapperError::Live {
                        name: error.name().to_string(),
                        message: error.message(),
                    });
                }
            }
        });
    }

    /// Use the configuration's repository paths for the base image commands.
    fn test_base_locations(&self) -> TestBaseLocations {
        return self.configuration.locations.clone();
    }
}

/// Sidecar controls for the live wrapper layer record.
#[cfg(test)]
#[path = "gate_live_wrapper_tests.rs"]
mod tests;

//! What:
//!  The `GateCheckRunLayers` implementation that starts the actual gate container clients for the suite and Clippy.
//! Why:
//!  The gate check pair must supervise both containers under its deadline and grace,
//!  record each Started ID in the run manifest and judge the captured Clippy outcome.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! await runGateChecks({
//!   testRun: (deadlineMilliseconds) => runGateContainer({ /* suite */ }),
//!   clippyRun: (deadlineMilliseconds) => runGateContainer({ /* clippy */ }),
//! });
//! ```

/// Import `Future` for the boxed check layer futures.
use std::future::Future;
/// Import `Pin` for the boxed futures returned by the layer trait.
use std::pin::Pin;
/// Import `Mutex` for the shared printed-line buffer.
use std::sync::Mutex;

/// Import the complete suite and Clippy bounds record.
///
/// What:
///  `GateContainerBounds` holds the shared flags plus each container's limit arguments;
///  its sibling `GateLimits` holds the parsed limits before argument building.
/// Why:
///  Each container request receives its complete bounds array.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // bounds.suite and bounds.clippy from gateContainerBounds
/// ```
use crate::container_image_gate_limits::GateContainerBounds;
/// Import the suite command builder for an optional test filter.
///
/// What:
///  `suite_command_of` returns the nextest command words plus the filter when present;
///  its sibling `SuiteCommandChoice` holds the optional filter input.
/// Why:
///  The suite container must run the same image CMD as the gate.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { suiteCommandOf } from './native-gate-test-filter.ts';
/// ```
use crate::gate_arguments_test_filter::{
    SuiteCommandChoice,
    suite_command_of,
};
/// Import the check pair types and runner.
///
/// What:
///  `GateCheckRunLayers` is the boxed-future check seam,
///  `run_gate_checks` starts and judges both checks,
///  `CaughtCheckValue` and `CommandOutcome` are its result records;
///  its siblings are the gate command and test base layers.
/// Why:
///  This module implements the pair seam with real container runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runGateChecks } from './native-gate-checks.ts';
/// ```
use crate::gate_checks_pair::{
    CaughtCheckValue,
    CommandOutcome,
    GateCheckRunLayers,
};
/// Import the actual gate container runner and its request record.
///
/// What:
///  `run_gate_container` starts one Podman client under identity,
///  limits and deadline and removes its container however it ends;
///  `GateChildRunContainerRequest` carries the request fields and callbacks.
/// Why:
///  These layers must call the real runner rather than a stub.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runGateContainer } from './native-gate-container.ts';
/// ```
use crate::gate_child_container::{
    GateChildRunContainerRequest,
    run_gate_container,
};
/// Import the child container role type.
///
/// What:
///  `GateChildContainerRole` selects suite or Clippy for one run container;
///  its sibling `GateContainerRole` names the same roles in manifest records.
/// Why:
///  Each Started callback records its ID under the matching manifest role.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GateContainerRole } from './native-gate-container-identity.ts';
/// ```
use crate::gate_child_types::GateChildContainerRole;
/// Import the public live pair input record.
///
/// What:
///  `GateLivePairInputs` holds the checked limits,
///  run containers,
///  manifest,
///  toolchain,
///  image,
///  filter and hooks;
///  its sibling the layers record adds the complete bounds and line buffer.
/// Why:
///  Both layer futures read one typed input record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GateLivePairInputs } from './gate-live-pair.ts';
/// ```
use crate::gate_live_pair_inputs::GateLivePairInputs;
/// Import the manifest role type.
///
/// What:
///  `GateContainerRole` labels a container record in the run manifest;
///  its sibling `GateChildContainerRole` lives on the container runner types.
/// Why:
///  The manifest recording callback accepts this role.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GateContainerRole } from './native-gate-manifest.ts';
/// ```
use crate::gate_manifest::GateContainerRole;
/// Import the sibling fixture root argument builder.
///
/// What:
///  `fixture_root_arguments` returns the tmpfs mount and environment arguments;
///  its sibling the fixture root constants hold their measured values.
/// Why:
///  The suite container gets the same fixture root arguments as the gate.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { fixtureRootArguments } from './native-gate-fixture-root.ts';
/// ```
use crate::gate_manifest_fixture_root::fixture_root_arguments;
/// Import the sibling Clippy toolchain mount arguments.
///
/// What:
///  `clippy_toolchain_arguments` returns the security option,
///  volume mount and environment arguments for the mounted sysroot;
///  its sibling this module appends the image and cargo clippy command tail.
/// Why:
///  The Clippy container must mount the locked toolchain exactly as the gate does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // The --security-opt, --volume and --env words of test-native-container.ts.
/// ```
use crate::remote_verdict_program_bounds::clippy_toolchain_arguments;
/// Import the suite's PowerShell mount arguments resolved from the host search path.
use crate::remote_verdict_program_bounds::host_pwsh_suite_arguments;

/// The fixed command tail of the Clippy container after the image name.
///
/// What:
///  `CLIPPY_COMMAND_ARGUMENTS` holds the cargo path,
///  the `clippy` subcommand and its offline locked all-targets warning policy;
///  its sibling the suite command builder produces the nextest command.
/// Why:
///  The captured cases and the real gate pass these words after the image.
const CLIPPY_COMMAND_ARGUMENTS: [&str; 8] = [
    "/toolchain/bin/cargo",
    "clippy",
    "--offline",
    "--locked",
    "--all-targets",
    "--",
    "-D",
    "warnings",
];

/// Convert one child role into the manifest record role.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// role; // 'suite' or 'clippy'
/// ```
fn manifest_role(role: GateChildContainerRole) -> GateContainerRole {
    return match role {
        GateChildContainerRole::Suite => GateContainerRole::Suite,
        GateChildContainerRole::Clippy => GateContainerRole::Clippy,
    };
}

/// Record one Started ID in the child run and the manifest.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// run.recorded(role)(id); await evidenceManifest.recorded(role)(id);
/// ```
fn record_started(
    inputs: &GateLivePairInputs<'_>,
    role: GateChildContainerRole,
    id: &str,
    record_error: &mut Option<String>,
) {
    inputs.run.record(role, id.to_string());
    match inputs.manifest.record_container(manifest_role(role), id) {
        Ok(()) => {}
        Err(error) => {
            *record_error = Some(error.message());
        }
    }
}

/// The `GateCheckRunLayers` implementation that runs both real containers.
///
/// What:
///  `GateLivePairLayers` holds the input record,
///  the complete container bounds and the shared printed-line buffer;
///  its sibling a fake layer record would not start any container.
/// Why:
///  `run_gate_checks` starts both futures before awaiting either and judges both.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const layers: GateChecks = { testRun, clippyRun };
/// ```
pub(crate) struct GateLivePairLayers<'inputs, 'content, 'printer> {
    /// The real inputs of this pair run.
    inputs: &'inputs GateLivePairInputs<'content>,
    /// The complete suite and Clippy argument arrays from the shared bounds builder.
    bounds: GateContainerBounds,
    /// The caller's line printer shared by both concurrent checks.
    printer: Mutex<&'printer mut dyn FnMut(&str)>,
}

/// Build and read one layers record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const layers = new GateLivePairLayers(inputs, bounds, console.log);
/// ```
impl<'inputs, 'content, 'printer> GateLivePairLayers<'inputs, 'content, 'printer> {
    /// Construct layers from one input record,
    /// complete bounds and line printer.
    pub(crate) fn new(
        inputs: &'inputs GateLivePairInputs<'content>,
        bounds: GateContainerBounds,
        printer: &'printer mut dyn FnMut(&str),
    ) -> Self {
        return Self {
            inputs,
            bounds,
            printer: Mutex::new(printer),
        };
    }

    /// Print one line now,
    /// even after a poisoned lock.
    pub(crate) fn push_printed_line(
        &self,
        line: &str,
    ) {
        let mut guard = match self.printer.lock() {
            Ok(held) => held,
            Err(poisoned) => poisoned.into_inner(),
        };
        let callback: &mut &mut dyn FnMut(&str) = &mut guard;
        callback(line);
    }
}

/// Start the actual suite and Clippy container clients for the check pair.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// testRun: (deadlineMilliseconds) => runGateContainer({ ...suite });
/// clippyRun: (deadlineMilliseconds) => runGateContainer({ ...clippy });
/// ```
impl<'inputs, 'content, 'printer> GateCheckRunLayers
    for GateLivePairLayers<'inputs, 'content, 'printer>
{
    /// Start the suite container under the bound and record its reported ID.
    fn test_run<'b>(
        &'b self,
        deadline_milliseconds: u64,
    ) -> Pin<Box<dyn Future<Output = Result<(), CaughtCheckValue>> + 'b>> {
        return Box::pin(async move {
            let run = &self.inputs.run.suite;
            let mut arguments: Vec<String> = fixture_root_arguments();
            arguments.extend(host_pwsh_suite_arguments(self.inputs.environment));
            arguments.push(self.inputs.image.to_string());
            arguments.extend(suite_command_of(&SuiteCommandChoice {
                filter: self.inputs.filter,
            }));
            let mut record_error: Option<String> = None;
            let mut on_started = |id: &str| {
                record_started(
                    self.inputs,
                    GateChildContainerRole::Suite,
                    id,
                    &mut record_error,
                );
            };
            let mut on_lines = |line: &str| {
                self.push_printed_line(line);
            };
            let answer = run_gate_container(GateChildRunContainerRequest {
                cid_file: run.cid_file.as_str(),
                identity: &run.identity,
                limits: self.bounds.suite.as_slice(),
                args: arguments.as_slice(),
                capture: false,
                allow_failure: false,
                deadline_milliseconds,
                environment: self.inputs.environment,
                on_started: Some(&mut on_started),
                naming: self.inputs.naming,
                memory: self.inputs.memory,
                lines: &mut on_lines,
            })
            .await;
            if let Some(message) = record_error {
                return Err(CaughtCheckValue::error(message));
            }
            return match answer {
                Ok(_) => Ok(()),
                Err(error) => Err(CaughtCheckValue::error(error.message().to_string())),
            };
        });
    }

    /// Start the Clippy container under the bound,
    /// capture its output and record its ID.
    fn clippy_run<'b>(
        &'b self,
        deadline_milliseconds: u64,
    ) -> Pin<Box<dyn Future<Output = Result<CommandOutcome, CaughtCheckValue>> + 'b>> {
        return Box::pin(async move {
            let run = &self.inputs.run.clippy;
            let mut arguments: Vec<String> =
                clippy_toolchain_arguments(self.inputs.toolchain.sysroot.as_str());
            arguments.push(self.inputs.image.to_string());
            for word in CLIPPY_COMMAND_ARGUMENTS {
                arguments.push(word.to_string());
            }
            let mut record_error: Option<String> = None;
            let mut on_started = |id: &str| {
                record_started(
                    self.inputs,
                    GateChildContainerRole::Clippy,
                    id,
                    &mut record_error,
                );
            };
            let mut on_lines = |line: &str| {
                self.push_printed_line(line);
            };
            let answer = run_gate_container(GateChildRunContainerRequest {
                cid_file: run.cid_file.as_str(),
                identity: &run.identity,
                limits: self.bounds.clippy.as_slice(),
                args: arguments.as_slice(),
                capture: true,
                allow_failure: true,
                deadline_milliseconds,
                environment: self.inputs.environment,
                on_started: Some(&mut on_started),
                naming: self.inputs.naming,
                memory: self.inputs.memory,
                lines: &mut on_lines,
            })
            .await;
            if let Some(message) = record_error {
                return Err(CaughtCheckValue::error(message));
            }
            return match answer {
                Ok(outcome) => Ok(CommandOutcome {
                    status: outcome.status,
                    stdout: outcome.stdout,
                    stderr: outcome.stderr,
                }),
                Err(error) => Err(CaughtCheckValue::error(error.message().to_string())),
            };
        });
    }
}

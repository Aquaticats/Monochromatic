//! What:
//!  Starting a created campaign container attached and stopping it on termination signals.
//! Why:
//!  A rootless container runs outside the unit that started it,
//!  so the campaign process must send `podman stop` when told to end.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import { startAttached } from './campaign-signals.ts';
//! ```

/// Import the shared Podman call helper.
use crate::campaign_runtime_environment::run_podman_with;
/// Import the runtime adapters.
use crate::campaign_runtime_environment::{
    CampaignRuntime,
    DiagnosticSink,
    InstalledToolPathSource,
    ProgramRunner,
    SharedProgramRunner,
    StandardErrorDiagnostics,
    TerminationSignalListener,
    TerminationSignals,
};
/// Import the runtime failure wrapper.
use crate::campaign_runtime_error::CampaignRuntimeError;
/// Import the production process signal adapter.
use crate::campaign_runtime_process_signals::SystemTerminationSignals;
/// Import the captured result shape.
use crate::mutation_units_command::CapturedResult;
/// Import shared references for the production runtime values.
use std::sync::Arc;

/// What:
///  `STOP_GRACE_SECONDS` is the time a stopped campaign container gets before it is killed.
/// Why:
///  The captured Podman stop call passes `--time 10`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const stopGraceSeconds = 10;
/// ```
const STOP_GRACE_SECONDS: u64 = 10;

/// What:
///  `START_ATTACHED_ARGS` names the Podman call that runs the created container attached.
/// Why:
///  The recorded call carries `start` and `--attach` before the container id.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// ['start', '--attach', containerId]
/// ```
const START_ATTACHED_COMMAND: [&str; 2] = ["start", "--attach"];

/// What:
///  `start_attached_with` starts one container attached while listening for termination signals.
///       The listener is installed before the start call and dropped when it returns.
/// Why:
///  A termination signal sends one `podman stop` without ending the attached wait,
///  and the captured start result still decides the campaign outcome.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// using stopOnSignal = stopContainerOnTermination(containerId);
/// return await runPodman({ args: ['start', '--attach', containerId], capture: false, allowFailure: true });
/// ```
pub async fn start_attached_with(
    container_id: &str,
    runtime: &CampaignRuntime,
) -> Result<CapturedResult, CampaignRuntimeError> {
    // What: Install the signal handlers before starting Podman.
    // Why:  A signal between the create and start must still stop the container.
    let mut listener: Box<dyn TerminationSignalListener> = runtime.termination_signals.listen()?;
    // What: Build the exact attached-start arguments.
    // Why:  Arguments pass one by one without a shell.
    let start_arguments: Vec<String> = vec![
        String::from(START_ATTACHED_COMMAND[0]),
        String::from(START_ATTACHED_COMMAND[1]),
        String::from(container_id),
    ];
    // What: Start awaiting the attached call without judging its nonzero status.
    // Why:  A nonzero container exit can mean missed mutants rather than a runner failure.
    let start_future = run_podman_with(runtime, start_arguments.as_slice(), false, true);
    // What: Pin the start future so another branch can be polled beside it.
    // Why:  The future borrows the runtime and argument vector for the loop.
    tokio::pin!(start_future);
    // What: Track whether the listener still yields signals.
    // Why:  A scripted listener may close while the start call continues.
    let mut signals_open: bool = true;
    loop {
        // What: Race the attached start against the next termination signal.
        // Why:  Either the container ends first or one signal asks to stop it.
        tokio::select! {
            result = &mut start_future => {
                // What: Return how the attached start ended.
                // Why:  Its status and signal decide the campaign outcome.
                return result;
            }
            signal = listener.next(), if signals_open => {
                match signal {
                    None => {
                        // What: Stop polling a closed scripted listener.
                        // Why:  The start call must still be awaited to completion.
                        signals_open = false;
                    }
                    Some(received) => {
                        // What: Announce the received signal before calling stop.
                        // Why:  The exact line tells a person that the next run resumes.
                        runtime.diagnostics.write_text(format!(
                            "Received {}: stopping container {container_id}; the next run of this campaign resumes it.\n",
                            received.name()
                        ).as_str());
                        // What: Send the stop call while the attached start remains active.
                        // Why:  Stopping the container is what makes its start return.
                        let stop_arguments: Vec<String> = vec![
                            String::from("stop"),
                            String::from("--time"),
                            STOP_GRACE_SECONDS.to_string(),
                            String::from(container_id),
                        ];
                        let stop_result =
                            run_podman_with(runtime, stop_arguments.as_slice(), true, true).await;
                        // What: Report a stop call that failed to start or returned an error.
                        // Why:  The original signal no longer ends the process, so the failure is logged.
                        if let Err(error) = stop_result {
                            runtime.diagnostics.write_text(format!(
                                "Stopping the container after {} failed: {}\n",
                                received.name(),
                                error.js_string()
                            ).as_str());
                        }
                    }
                }
            }
        }
    }
}

/// What:
///  `start_attached(container_id)` runs the production attached start with real signal handlers.
/// Why:
///  Callers that are not tests use the shared program runner and writes standard error notices.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await startAttached(containerId);
/// ```
pub async fn start_attached(container_id: &str) -> Result<CapturedResult, CampaignRuntimeError> {
    // What: Build the production runtime adapters.
    // Why:  Only this wrapper reads the process signal table and standard error.
    let runtime: CampaignRuntime = CampaignRuntime::new(
        Arc::new(SharedProgramRunner) as Arc<dyn ProgramRunner>,
        Arc::new(SystemTerminationSignals) as Arc<dyn TerminationSignals>,
        InstalledToolPathSource::Process,
        Arc::new(StandardErrorDiagnostics) as Arc<dyn DiagnosticSink>,
    );
    // What: Delegate to the injectable attached start.
    // Why:  Production and tests share one implementation.
    return start_attached_with(container_id, &runtime).await;
}

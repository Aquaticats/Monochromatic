//! What:
//!  The typed adapters and injected inputs shared by the campaign runtime modules:
//!  program execution,
//!  termination signals,
//!  installed tool location and diagnostics.
//! Why:
//!  Production code starts real programs and installs real signal handlers,
//!  while tests replay inert recording stand-ins through the same traits.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { runPodman } from './podman.ts';
//! // process.once('SIGTERM', handler)
//! // process.stderr.write(text)
//! ```

/// Import the boxed future type used by the object-safe adapters.
use std::future::Future;
/// Import the write trait used for standard error diagnostics.
use std::io::Write;
/// Import the pinned box for trait object futures.
use std::pin::Pin;
/// Import the shared reference count used to own runtime adapters.
use std::sync::Arc;

/// Import the runtime failure wrapper.
use crate::campaign_runtime_error::CampaignRuntimeError;
/// Import the captured program result and command record.
use crate::mutation_units_command::{
    CapturedResult,
    CommandCall,
    CommandRunner,
    SharedCommandRunner,
};
/// Import the shared Podman wrapper and its failure carrier.
use crate::mutation_units_failure::MutationUnitsError;
/// Import the Podman command wrapper with its exact failure rule.
use crate::mutation_units_podman::run_podman;

/// What:
///  `ProgramRunner` starts one program call without a shell and returns its captured result.
///       The future owns the call and is `'static` so a signal handler can start a second call while the
///  first is still running.
/// Why:
///  `startAttached` runs a stop call while the attached start call is still in flight.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ProgramRunner = (call: CommandCall) => Promise<CapturedResult>;
/// ```
pub trait ProgramRunner: Send + Sync {
    /// Start one call and await its captured result.
    fn run(
        &self,
        call: CommandCall,
    ) -> Pin<Box<dyn Future<Output = Result<CapturedResult, MutationUnitsError>> + Send>>;
}

/// What:
///  `SharedProgramRunner` runs calls through the shared program-watching library.
/// Why:
///  Production Podman calls use one audited runner with retry and pidfd waits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const runner = { run: runCaptured };
/// ```
#[derive(Debug, Clone, Copy, Default)]
pub struct SharedProgramRunner;

/// What:
///  `impl ProgramRunner for SharedProgramRunner` builds a fresh shared command runner per call.
/// Why:
///  Each concurrent call owns its runner value while the library owns the child process.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// runCaptured(call)
/// ```
impl ProgramRunner for SharedProgramRunner {
    /// What:
    ///  Starts one program and awaits both captured streams.
    /// Why:
    ///  This is the production host-program adapter.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return await runCaptured(call);
    /// ```
    fn run(
        &self,
        call: CommandCall,
    ) -> Pin<Box<dyn Future<Output = Result<CapturedResult, MutationUnitsError>> + Send>> {
        // What: Own the shared runner inside the returned future.
        // Why:  The future may outlive this borrowed call to `run`.
        return Box::pin(async move {
            let mut shared: SharedCommandRunner = SharedCommandRunner;
            return shared.run(call).await;
        });
    }
}

/// What:
///  `DiagnosticSink` receives exact diagnostic lines the runtime prints.
/// Why:
///  Production writes standard error while tests capture the stop notices byte for byte.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.stderr.write(text)
/// ```
pub trait DiagnosticSink: Send + Sync {
    /// Write one diagnostic text exactly as given.
    fn write_text(
        &self,
        text: &str,
    );
}

/// What:
///  `StandardErrorDiagnostics` writes diagnostics to this process's standard error.
/// Why:
///  Production stop notices must reach the terminal like `console.error`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.stderr.write(text)
/// ```
#[derive(Debug, Clone, Copy, Default)]
pub struct StandardErrorDiagnostics;

/// What:
///  `impl DiagnosticSink for StandardErrorDiagnostics` writes all bytes to standard error.
/// Why:
///  The runtime diagnostics stay plain and unbuffered across calls.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.stderr.write(text)
/// ```
impl DiagnosticSink for StandardErrorDiagnostics {
    /// What:
    ///  Writes one text to standard error and flushes.
    /// Why:
    ///  A stop notice must be visible before the attached wait ends.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// process.stderr.write(text)
    /// ```
    fn write_text(
        &self,
        text: &str,
    ) {
        // What: Borrow standard error and write the bytes.
        // Why:  A diagnostics failure cannot change the campaign result.
        let mut stream = std::io::stderr();
        let _written: Result<(), std::io::Error> = stream.write_all(text.as_bytes());
        let _flushed: Result<(), std::io::Error> = stream.flush();
    }
}

/// What:
///  `TerminationSignal` names one signal that ends a campaign container.
/// Why:
///  The runtime installs one handler per signal and prints the exact signal name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// 'SIGTERM' | 'SIGINT' | 'SIGHUP'
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TerminationSignal {
    /// Terminal or service termination.
    Term,
    /// Interrupt from the keyboard.
    Int,
    /// Closed terminal.
    Hup,
}

/// What:
///  `TerminationSignal::name` returns the Node signal spelling.
/// Why:
///  The stop notice names `SIGTERM`,
///  `SIGINT` or `SIGHUP` exactly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// signal
/// ```
impl TerminationSignal {
    /// What:
    ///  Returns the signal name printed in diagnostics.
    /// Why:
    ///  The captured cancellation texts compare this spelling.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return 'SIGTERM';
    /// ```
    pub fn name(self) -> &'static str {
        // What: Match the three termination signals to their names.
        // Why:  Each name is fixed and needs no allocation.
        return match self {
            TerminationSignal::Term => "SIGTERM",
            TerminationSignal::Int => "SIGINT",
            TerminationSignal::Hup => "SIGHUP",
        };
    }
}

/// What:
///  `TerminationSignalListener` yields each termination signal received once.
/// Why:
///  `startAttached` waits for a start call and a signal at the same time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.once(signal, handler)
/// ```
pub trait TerminationSignalListener: Send {
    /// Await the next termination signal,
    /// or `None` when the listener is closed.
    fn next<'future>(
        &'future mut self
    ) -> Pin<Box<dyn Future<Output = Option<TerminationSignal>> + Send + 'future>>;
}

/// What:
///  `TerminationSignals` installs one listener for a campaign start.
/// Why:
///  Production installs process handlers while tests supply scripted signals.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// using handlers = stopContainerOnTermination(containerId);
/// ```
pub trait TerminationSignals: Send + Sync {
    /// Install the handlers and return the listener whose drop removes them.
    fn listen(&self) -> Result<Box<dyn TerminationSignalListener>, CampaignRuntimeError>;
}

/// What:
///  `InstalledToolPathSource` chooses where `executePass` reads cargo-mutants from.
/// Why:
///  Production reads the process environment while tests point at a disposable fixture tool.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// installedToolPath()
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InstalledToolPathSource {
    /// Read `CARGO_HOME` or the home directory from this process's environment.
    Process,
    /// Use one fixed tool path supplied by the caller.
    Fixed {
        /// One complete executable path.
        path: String,
    },
}

/// What:
///  `CampaignRuntime` bundles the injected adapters one runtime operation uses.
/// Why:
///  Runner,
///  container and signal code share one typed value instead of process globals.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CampaignRuntime = { runner, signals, toolPath, diagnostics };
/// ```
pub struct CampaignRuntime {
    /// Host program runner for Podman calls.
    pub program_runner: Arc<dyn ProgramRunner>,
    /// Process or scripted termination signal source.
    pub termination_signals: Arc<dyn TerminationSignals>,
    /// Installed cargo-mutants executable location.
    pub installed_tool_path: InstalledToolPathSource,
    /// Standard error or captured diagnostics sink.
    pub diagnostics: Arc<dyn DiagnosticSink>,
}

/// What:
///  `CampaignRuntime::new` builds one runtime from its four adapters.
/// Why:
///  Production and tests construct the same struct with different stand-ins.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { programRunner, terminationSignals, installedToolPath, diagnostics }
/// ```
impl CampaignRuntime {
    /// What:
    ///  Builds a runtime from its adapter values.
    /// Why:
    ///  Callers choose production or inert adapters without a builder chain.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// new CampaignRuntime(...)
    /// ```
    pub fn new(
        program_runner: Arc<dyn ProgramRunner>,
        termination_signals: Arc<dyn TerminationSignals>,
        installed_tool_path: InstalledToolPathSource,
        diagnostics: Arc<dyn DiagnosticSink>,
    ) -> Self {
        // What: Store each borrowed adapter behind its shared pointer.
        // Why:  The runtime outlives the construction call.
        return Self {
            program_runner,
            termination_signals,
            installed_tool_path,
            diagnostics,
        };
    }
}

/// What:
///  `ForwardingRunner` adapts one `ProgramRunner` to the existing `CommandRunner` trait.
/// Why:
///  `run_podman` keeps the exact failure sentence while the runtime supplies concurrent calls.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { run: (call) => programRunner.run(call) }
/// ```
struct ForwardingRunner<'runtime> {
    /// Borrowed runtime program runner.
    program_runner: &'runtime dyn ProgramRunner,
}

/// What:
///  `impl CommandRunner for ForwardingRunner` forwards each call to the runtime runner.
/// Why:
///  Existing Podman helpers stay the one source of their refusal text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// run: programRunner.run
/// ```
impl CommandRunner for ForwardingRunner<'_> {
    /// What:
    ///  Forwards one call and returns its owned future.
    /// Why:
    ///  The runtime runner's future is independent of this temporary adapter.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return programRunner.run(call);
    /// ```
    fn run<'call>(
        &'call mut self,
        call: CommandCall,
    ) -> Pin<Box<dyn Future<Output = Result<CapturedResult, MutationUnitsError>> + Send + 'call>>
    {
        // What: Start the runtime runner's owned future before boxing it.
        // Why:  The borrowed adapter ends when this method returns.
        let future = self.program_runner.run(call);
        // What: Await that future inside a borrowed box.
        // Why:  The trait signature allows the future to borrow this adapter.
        return Box::pin(async move {
            return future.await;
        });
    }
}

/// What:
///  `run_podman_with(runtime, args, capture, allow_failure)` runs one Podman call.
/// Why:
///  Every campaign step shares the exact program,
///  argument,
///  capture and failure rules while tests inject inert results.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await runPodman({ args, capture, allowFailure });
/// ```
pub async fn run_podman_with(
    runtime: &CampaignRuntime,
    args: &[String],
    capture: bool,
    allow_failure: bool,
) -> Result<CapturedResult, CampaignRuntimeError> {
    // What: Build the temporary bridge to the shared CommandRunner trait.
    // Why:  `run_podman` already owns the exact Podman failure sentence.
    let mut bridge = ForwardingRunner {
        program_runner: runtime.program_runner.as_ref(),
    };
    // What: Await the Podman call through the shared wrapper.
    // Why:  Nonzero failure either returns or throws as configured.
    let outcome = run_podman(args, capture, allow_failure, &mut bridge).await;
    // What: Map a runner failure into the runtime failure type.
    // Why:  Callers compare its name and message unchanged.
    return match outcome {
        Ok(result) => Ok(result),
        Err(error) => Err(CampaignRuntimeError::Program(error)),
    };
}

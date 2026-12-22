//! What:
//!  Recording diagnostics and scripted termination adapters for campaign runtime controls.
//! Why:
//!  Tests capture exact stop notices and coordinate a stop call while an attached start waits
//!  without touching real host signals or starting real containers.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const diagnostics = { text: '' }; const signals = scriptedSignal;
//! ```

use monochromatic_mutation_test_cli_cargo_mutants::campaign_runtime_environment::{
    DiagnosticSink,
    ProgramRunner,
    TerminationSignal,
    TerminationSignalListener,
    TerminationSignals,
};
use monochromatic_mutation_test_cli_cargo_mutants::campaign_runtime_error::CampaignRuntimeError;
use monochromatic_mutation_test_cli_cargo_mutants::mutation_units_command::{
    CapturedResult,
    CommandCall,
};
use monochromatic_mutation_test_cli_cargo_mutants::mutation_units_failure::MutationUnitsError;
/// Import the boxed future type of the listener and runner traits.
use std::future::Future;
/// Import the pinned box for object-safe futures.
use std::pin::Pin;
/// Import shared ownership and synchronization.
use std::sync::atomic::{
    AtomicBool,
    Ordering,
};
use std::sync::{
    Arc,
    Mutex,
};
use tokio::sync::Notify;

/// What:
///  `RecordingDiagnostics` collects every diagnostic text written by a runtime call.
/// Why:
///  The captured cancellation stderr line is compared byte for byte.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const chunks: string[] = [];
/// process.stderr.write = (text) => chunks.push(text);
/// ```
#[derive(Default)]
pub struct RecordingDiagnostics {
    /// All written text in call order.
    pub text: Mutex<String>,
}

/// What:
///  `impl DiagnosticSink for RecordingDiagnostics` appends text to the recorded string.
/// Why:
///  Stop notices become observable without writing process standard error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// chunks.push(text);
/// ```
impl DiagnosticSink for RecordingDiagnostics {
    /// What:
    ///  Appends one diagnostic text.
    /// Why:
    ///  Tests read the exact bytes after the runtime operation.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// RecordingDiagnostics.text += text;
    /// ```
    fn write_text(
        &self,
        text: &str,
    ) {
        // What: Lock the recorded text and append the new text.
        // Why:  One runtime call owns the sink during a test.
        let mut locked = self.text.lock().expect("diagnostics lock");
        locked.push_str(text);
    }
}

/// What:
///  `RecordingDiagnostics::contents` returns the recorded diagnostic text.
/// Why:
///  The signal replay compares it with the captured stderr field.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// return chunks.join('');
/// ```
impl RecordingDiagnostics {
    /// What:
    ///  Returns a clone of the recorded text.
    /// Why:
    ///  Tests compare it without holding the lock.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return chunks.join('');
    /// ```
    pub fn contents(&self) -> String {
        // What: Clone the string held under the mutex.
        // Why:  The caller compares an owned snapshot.
        return self.text.lock().expect("diagnostics lock").clone();
    }
}

/// What:
///  `SilentTerminationSignals` installs no handlers and never yields a signal.
/// Why:
///  Non-cancellation tests still pass through the typed signal adapter.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.once = () => {};
/// ```
#[derive(Debug, Clone, Copy, Default)]
pub struct SilentTerminationSignals;

/// What:
///  `SilentSignalListener` keeps its signal future pending forever.
/// Why:
///  The attached start is the only branch that can finish.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await new Promise(() => {});
/// ```
struct SilentSignalListener;

/// What:
///  `impl TerminationSignalListener for SilentSignalListener` never resolves.
/// Why:
///  A direct start test has no signal to deliver.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// return await new Promise(() => {});
/// ```
impl TerminationSignalListener for SilentSignalListener {
    /// What:
    ///  Returns a pending future.
    /// Why:
    ///  No termination signal arrives in this test.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return new Promise(() => {});
    /// ```
    fn next<'future>(
        &'future mut self
    ) -> Pin<Box<dyn Future<Output = Option<TerminationSignal>> + Send + 'future>> {
        // What: Return a future that never completes.
        // Why:  The attached start branch finishes the race.
        return Box::pin(std::future::pending());
    }
}

/// What:
///  `impl TerminationSignals for SilentTerminationSignals` returns the silent listener.
/// Why:
///  The runtime receives a valid listener without touching host signals.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// return { [Symbol.dispose]() {} };
/// ```
impl TerminationSignals for SilentTerminationSignals {
    /// What:
    ///  Installs the silent listener.
    /// Why:
    ///  Non-cancellation operations need no real signal registration.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return new SilentListener();
    /// ```
    fn listen(&self) -> Result<Box<dyn TerminationSignalListener>, CampaignRuntimeError> {
        // What: Return the silent listener.
        // Why:  No host signal handling is involved.
        return Ok(Box::new(SilentSignalListener));
    }
}

/// What:
///  `CancellationRunner` simulates an attached start that ends after a stop call.
/// Why:
///  It tests the stopped-container lifecycle and stop failure branch deterministically.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const calls = []; const start = new Promise((resolve) => { ... });
/// ```
pub struct CancellationRunner {
    /// Recorded argument lists in call order.
    pub calls: Mutex<Vec<Vec<String>>>,
    /// Fires when the attached start call is recorded.
    pub start_called: Arc<Notify>,
    /// Releases the waiting attached start when the stop call arrives.
    pub start_release: Arc<Notify>,
    /// Status the stop call returns.
    pub stop_status: i32,
    /// Configured spawn failure message for the stop call.
    pub stop_spawn_failure: Option<String>,
    /// Whether the attached start should ignore the stop and report a spawn failure.
    pub start_spawn_failure: Option<String>,
}

/// What:
///  `impl ProgramRunner for CancellationRunner` handles one start and one stop call.
/// Why:
///  The stop call runs while the start future is still pending.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// run: async (call) => call.args[0] === 'start' ? await start : stop();
/// ```
impl ProgramRunner for CancellationRunner {
    /// What:
    ///  Records the call and returns the matching pending or ready future.
    /// Why:
    ///  The start future completes only after a stop call arrives.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// if (call.args[0] === 'start') await start; else return stop;
    /// ```
    fn run(
        &self,
        call: CommandCall,
    ) -> Pin<Box<dyn Future<Output = Result<CapturedResult, MutationUnitsError>> + Send>> {
        // What: Record this call before choosing the simulated outcome.
        // Why:  The call order is part of the signal corpus.
        self.calls
            .lock()
            .expect("cancellation calls")
            .push(call.args.clone());
        let first: String = call.args.first().cloned().unwrap_or_default();
        if first == "start" {
            self.start_called.notify_one();
            if let Some(message) = self.start_spawn_failure.clone() {
                return Box::pin(async move {
                    return Err(MutationUnitsError::unexpected("Error", message));
                });
            }
            let release: Arc<Notify> = Arc::clone(&self.start_release);
            return Box::pin(async move {
                release.notified().await;
                return Ok(CapturedResult {
                    status: 137,
                    signal: String::new(),
                    stdout: String::new(),
                    stderr: String::new(),
                });
            });
        }
        if let Some(message) = self.stop_spawn_failure.clone() {
            self.start_release.notify_one();
            return Box::pin(async move {
                return Err(MutationUnitsError::unexpected("Error", message));
            });
        }
        let status: i32 = self.stop_status;
        self.start_release.notify_one();
        return Box::pin(async move {
            return Ok(CapturedResult {
                status,
                signal: String::new(),
                stdout: String::new(),
                stderr: String::new(),
            });
        });
    }
}

/// What:
///  `ScriptedTerminationSignals` delivers one signal after the start call is recorded.
/// Why:
///  The signal is delivered only while the attached start is waiting.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.once(signal, handler); handler(signal);
/// ```
pub struct ScriptedTerminationSignals {
    /// Fires when the runner records the start call.
    pub start_called: Arc<Notify>,
    /// Signal delivered by the listener.
    pub signal: TerminationSignal,
}

/// What:
///  `ScriptedSignalListener` waits for the recorded start before yielding its signal.
/// Why:
///  The stop call runs after the start call has been issued.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await startCalled; return signal;
/// ```
struct ScriptedSignalListener {
    /// Fires when the start call was recorded.
    start_called: Arc<Notify>,
    /// Signal delivered once.
    signal: TerminationSignal,
    /// Whether the signal was already delivered.
    delivered: Arc<AtomicBool>,
}

/// What:
///  `impl TerminationSignalListener for ScriptedSignalListener` yields the signal once.
/// Why:
///  The second signal poll stays pending until the start finishes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if (delivered) return new Promise(() => {}); return signal;
/// ```
impl TerminationSignalListener for ScriptedSignalListener {
    /// What:
    ///  Waits for the start call and returns the configured signal once.
    /// Why:
    ///  The stop branch then runs while the start future is still pending.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// await startCalled; return signal;
    /// ```
    fn next<'future>(
        &'future mut self
    ) -> Pin<Box<dyn Future<Output = Option<TerminationSignal>> + Send + 'future>> {
        // What: Clone the shared notification and delivery flag.
        // Why:  The returned future must not borrow this listener.
        let start_called: Arc<Notify> = Arc::clone(&self.start_called);
        let delivered: Arc<AtomicBool> = Arc::clone(&self.delivered);
        let signal: TerminationSignal = self.signal;
        return Box::pin(async move {
            start_called.notified().await;
            if delivered.swap(true, Ordering::SeqCst) {
                return std::future::pending::<Option<TerminationSignal>>().await;
            }
            return Some(signal);
        });
    }
}

/// What:
///  `impl TerminationSignals for ScriptedTerminationSignals` returns its scripted listener.
/// Why:
///  The cancellation test supplies the signal without host signal handling.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// return listener;
/// ```
impl TerminationSignals for ScriptedTerminationSignals {
    /// What:
    ///  Installs the scripted listener sharing the start notification.
    /// Why:
    ///  The listener fires only after the runner records the start call.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return new ScriptedListener(startCalled, signal);
    /// ```
    fn listen(&self) -> Result<Box<dyn TerminationSignalListener>, CampaignRuntimeError> {
        // What: Build the listener with its delivery flag.
        // Why:
        //  One runtime call needs one signal delivery.
        return Ok(Box::new(ScriptedSignalListener {
            start_called: Arc::clone(&self.start_called),
            signal: self.signal,
            delivered: Arc::new(AtomicBool::new(false)),
        }));
    }
}

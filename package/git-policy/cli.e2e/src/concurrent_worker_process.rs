//! What:
//!  The typed process boundary used by the concurrent worker fixtures.
//! Why:
//!  Worker behavior is captured and tested without a parallel scenario model:
//!  starting,
//!  settling,
//!  killing,
//!  reading bytes and reading checked text go through one typed trait,
//!  and production uses the shared process supervisor.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // from './process-fixture.ts': ProcessSpec, RunningProcess, startProcess, runBytes, runChecked
//! ```

/// What:
///  The imported names used below.
/// Why:
///  This module uses them through the shared workspace.
use crate::concurrent_report_ledger_model::ProcessOutcome;
/// What:
///  The imported names used below.
/// Why:
///  This module uses them through the shared workspace.
use std::collections::BTreeMap;
/// What:
///  The imported names used below.
/// Why:
///  This module uses them through the shared workspace.
use std::future::Future;
/// What:
///  The imported names used below.
/// Why:
///  This module uses them through the shared workspace.
use std::path::PathBuf;
/// What:
///  The imported names used below.
/// Why:
///  This module uses them through the shared workspace.
use std::pin::Pin;
/// What:
///  The imported names used below.
/// Why:
///  This module uses them through the shared workspace.
use std::time::Duration;

/// What:
///  The ceiling for one query through the worker process boundary.
/// Why:
///  Fixture Git queries finish in milliseconds and nextest's slow timeout is sixty seconds,
///  so a stuck query stops with a named error instead of waiting forever.
pub const DEFAULT_QUERY_CEILING: Duration = Duration::from_secs(30);

/// What:
///  A boxed future returned by the process boundary.
/// Why:
///  Boxed futures keep the process trait object-safe,
///  so callers can inject a recording stand-in beside the supervised implementation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WorkerFuture<T> = Promise<T>;
/// ```
pub type WorkerFuture<'a, T> = Pin<Box<dyn Future<Output = Result<T, String>> + Send + 'a>>;

/// What:
///  One command to start without a shell.
/// Why:
///  Arguments stay separate,
///  the working directory is explicit and the environment is the complete child map.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CommandSpec = { command: string; args: readonly string[]; cwd: string; env: NodeJS.ProcessEnv };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ProcessSpec {
    /// Executable path or PATH name.
    pub command: PathBuf,
    /// Argument vector.
    pub args: Vec<String>,
    /// Working directory.
    pub cwd: PathBuf,
    /// Complete child environment.
    pub env: BTreeMap<String, String>,
}

/// What:
///  A started process the caller can wait on and kill.
/// Why:
///  A commit attempt settles after its launch returns,
///  and a deliberate kill is checked against settlement before signalling.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface RunningProcess {
///   isSettled(): boolean;
///   outcome: Promise<ProcessOutcome>;
///   killGroup(): void;
/// }
/// ```
pub trait RunningWorkerProcess: Send + Sync {
    /// The socket reader needs an actual client process.
    /// A recorded attempt without a process cannot prove a live connection.
    fn process_id(&self) -> Option<u32> {
        return None;
    }

    /// Whether the process has already settled.
    fn is_settled(&self) -> bool;

    /// Wait for the process to settle and return its recorded outcome.
    fn settle(&self) -> WorkerFuture<'_, ProcessOutcome>;

    /// Signal the process tree to stop,
    /// as the TypeScript worker kills its group.
    fn kill(&self) -> WorkerFuture<'_, ()>;
}

/// What:
///  The typed process boundary the concurrent worker fixtures call.
/// Why:
///  The real implementation uses the shared supervisor,
///  while captured fixture tests inject a deterministic stand-in with no shell or Node program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface WorkerProcess {
///   start(spec: CommandSpec): Promise<RunningProcess>;
///   readBytes(spec: CommandSpec): Promise<Buffer>;
///   checkedOutput(spec: CommandSpec): Promise<string>;
/// }
/// ```
pub trait ConcurrentWorkerProcess: Send + Sync {
    /// Start one command and return its running handle.
    fn start<'a>(
        &'a self,
        spec: &'a ProcessSpec,
    ) -> WorkerFuture<'a, Box<dyn RunningWorkerProcess>>;

    /// Run one command to settlement and return its exact standard output bytes.
    fn read_bytes<'a>(
        &'a self,
        spec: &'a ProcessSpec,
    ) -> WorkerFuture<'a, Vec<u8>>;

    /// Run one command that must exit zero and return its standard output text.
    fn checked_output<'a>(
        &'a self,
        spec: &'a ProcessSpec,
    ) -> WorkerFuture<'a, String>;
}

//! What:
//!  Disposable worktrees and small helpers shared by the engine tests.
//! Why:
//!  Tests must never touch a real worktree,
//! and scratch must live under the build directory,
//! not `/tmp`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function scratchWorktree(files: Record<string, string>): { root: string }
//! ```

/// Imports `CollectingSink` from `crate::event`.
use crate::event::CollectingSink;
/// Imports `Event` from `crate::event`.
use crate::event::Event;
/// Imports `RuleRegistry` from `crate::registry`.
use crate::registry::RuleRegistry;
/// Imports `RunMode`,
/// `RunRequest`,
/// `run` from `crate::run`.
use crate::run::{
    RunMode,
    RunRequest,
    run,
};
/// Imports `fs` from `std`.
use std::fs;
/// Imports `Path`,
/// `PathBuf` from `std::path`.
use std::path::{
    Path,
    PathBuf,
};
/// Imports `Mutex` from `std::sync`.
/// What:
///     `Mutex` is a lock around one value that several threads share.
/// Why:
///     One test arms the hook and the watch thread consumes it,
/// so the slot needs a lock.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // TS runs one event loop; no lock is needed.
/// ```
use std::sync::Mutex;
/// Imports `Receiver`,
/// `Sender`,
/// `channel` from `std::sync::mpsc`.
/// What:
///     A channel is a one-way queue between threads,
///     with `Sender` the writing end and `Receiver` the reading end.
/// Why:
///     The hook tells the test it reached the gap and waits until the test releases it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // TS would use two promises or an EventEmitter.
/// ```
use std::sync::mpsc::{
    Receiver,
    Sender,
    channel,
};
/// Imports `Duration` from `std::time`.
/// What:
///     `Duration` is a span of time (TS:
/// a number of milliseconds).
/// Why:
///     A released test must not leave the watch thread blocked forever if the test panics first.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // const timeout = 10_000;
/// ```
use std::time::Duration;
/// Imports `TempDir` from `tempfile`.
use tempfile::TempDir;

/// What:
///  The parent directory of every scratch tree:
/// `target/test-scratch` under this package.
/// Why:
///  `clippy.toml` bans `std::env::temp_dir`;
/// the build directory is the sanctioned place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function scratchBase(): string
/// ```
pub fn scratch_base() -> PathBuf {
    let base = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("target")
        .join("test-scratch");
    fs::create_dir_all(&base).expect("the scratch base is creatable");
    return base;
}

/// What:
///  Create a scratch directory,
/// deleted when the returned guard drops.
/// Why:
///  Each test gets its own tree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function scratchDir(): TempDir
/// ```
pub fn scratch_dir() -> TempDir {
    return TempDir::new_in(scratch_base()).expect("a scratch directory is creatable");
}

/// What:
///  Write files (path to text) under a root,
/// creating directories.
/// Why:
///  Compact fixtures.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeFiles(root: string, files: [string, string][]): void
/// ```
pub fn write_files(
    root: &Path,
    files: &[(&str, &str)],
) {
    for (path, text) in files {
        let target = root.join(path);
        fs::create_dir_all(target.parent().expect("a file has a parent"))
            .expect("directories are creatable");
        fs::write(&target, text).expect("fixture files are writable");
    }
}

/// What:
///  Read a file under a root as text.
/// Why:
///  Assertions read published files back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readText(root: string, path: string): string
/// ```
pub fn read_text(
    root: &Path,
    path: &str,
) -> String {
    return fs::read_to_string(root.join(path)).expect("the fixture file is readable");
}

/// What:
///  Run a config text against a root in the given mode with the default registry;
/// return the exit code and events.
/// Why:
///  The tests drive the same entry point the server uses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runConfig(root: string, config: string, mode: RunMode): [number, Event[]]
/// ```
pub fn run_config(
    root: &Path,
    config: &str,
    mode: RunMode,
) -> (i32, Vec<Event>) {
    let config_path = root.join("file-enforcer.config.jsonc");
    fs::write(&config_path, config).expect("the config is writable");
    let request = RunRequest {
        root: root.to_path_buf(),
        config_path,
        scope: crate::config_decode::ConfigScope::Repository,
        mode,
        outputs: crate::output_scope::OutputScope::All,
    };
    let mut sink = CollectingSink::default();
    let code = run(&request, &RuleRegistry::with_defaults(), &mut sink);
    return (code, sink.events);
}

/// What:
///  Count events with a given code.
/// Why:
///  Assertions on drift and warnings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function countCode(events: Event[], code: string): number
/// ```
pub fn count_code(
    events: &[Event],
    code: &str,
) -> usize {
    return events
        .iter()
        .filter(|event| return event.code == code)
        .count();
}

/// What:
///  One armed hook that pauses the watch thread at a named step.
/// Why:
///  A test must order a file change against the watch loop's next step,
/// so the test controls the timing instead of racing the watch loop.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PendingWatchGap = { root: string; step: string; reached: Sender<void>; resume: Receiver<void> };
/// ```
struct PendingWatchGap {
    /// The worktree root whose watch reaches this hook.
    root: PathBuf,
    /// The named watch step that pauses.
    step: String,
    /// The signal the watch sends when it is paused.
    reached: Sender<()>,
    /// The signal that lets the watch continue.
    resume: Receiver<()>,
}

/// What:
///  The armed hooks a test expects the watch loop to reach.
/// Why:
///  A static list lets the watch loop reach the test without threading a test-only parameter through production code,
/// and one test can pause two different steps.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// let armedWatchGaps: PendingWatchGap[] = [];
/// ```
static WATCH_GAPS: Mutex<Vec<PendingWatchGap>> = Mutex::new(Vec::new());

/// What:
///  The test side of one armed watch-gap hook.
/// Why:
///  The test waits until the watch is paused,
/// performs the file change in the gap,
/// and releases the watch.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class WatchGapControl { waitReached(): void; release(): void }
/// ```
pub struct WatchGapControl {
    /// The signal the watch sends when it is paused.
    reached: Receiver<()>,
    /// The signal that lets the watch continue,
    /// kept until the control releases it or drops.
    resume: Option<Sender<()>>,
}

/// What:
///  The control's two moves and its panic-safe release.
/// Why:
///  A failed assertion before release must not leave the watch thread waiting for its deadline.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class WatchGapControl { waitReached(): void; release(): void; [Symbol.dispose](): void }
/// ```
impl WatchGapControl {
    /// What:
    ///  Wait for the watch thread to reach the gap.
    /// Why:
    ///  The test writes the source only once the watch has forgotten its registrations.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// waitReached(): void { await reached; }
    /// ```
    pub fn wait_reached(&self) {
        self.reached
            .recv_timeout(Duration::from_secs(10))
            .expect("the watch reaches the armed gap");
    }

    /// What:
    ///  Let the watch thread continue.
    /// Why:
    ///  The test changes the file while the watch is paused and then unblocks the loop.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// release(): void { resume.send(); }
    /// ```
    pub fn release(&mut self) {
        if let Some(resume) = self.resume.take() {
            let _ = resume.send(());
        }
    }
}

/// What:
///  Releasing the control when it drops.
/// Why:
///  A panicking test still lets the watch thread finish its loop.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// dispose(): void { this.release(); }
/// ```
impl Drop for WatchGapControl {
    /// Release the watch thread.
    fn drop(&mut self) {
        self.release();
    }
}

/// What:
///  Arm the watch-gap hook for the watch serving `root` at `step`.
/// Why:
///  The test calls this before the event that reaches the chosen step.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function armWatchGap(root: string, step: string): WatchGapControl
/// ```
pub fn arm_watch_gap(
    root: &Path,
    step: &str,
) -> WatchGapControl {
    let (reached_sender, reached) = channel();
    let (resume, resume_receiver) = channel();
    let mut slot = WATCH_GAPS
        .lock()
        .expect("the watch-gap list is not poisoned");
    slot.push(PendingWatchGap {
        root: root.to_path_buf(),
        step: step.to_string(),
        reached: reached_sender,
        resume: resume_receiver,
    });
    return WatchGapControl {
        reached,
        resume: Some(resume),
    };
}

/// What:
///  Pause the watch thread when it reaches the armed gap for `root` and `step`.
/// Why:
///  A test-only callback lets the control choose the order of a file change and the watch loop's next step.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function reachWatchGap(root: string, step: string): void {
///   const gap = takeArmedGap(root, step); if (!gap) return;
///   gap.reached.send(); gap.resume.receive(10_000);
/// }
/// ```
pub(crate) fn reach_watch_gap(
    root: &Path,
    step: &str,
) {
    let armed_gap = {
        let mut slot = match WATCH_GAPS.lock() {
            Ok(guard) => guard,
            Err(poisoned) => poisoned.into_inner(),
        };
        let index = slot
            .iter()
            .position(|pending| return pending.root == root && pending.step == step);
        match index {
            Some(index) => Some(slot.remove(index)),
            None => None,
        }
    };
    let Some(gap) = armed_gap else {
        return;
    };
    let _ = gap.reached.send(());
    let _ = gap.resume.recv_timeout(Duration::from_secs(10));
}

/// What:
///  Counts how often each named watch step ran in this test process,
/// so a planted delay can pick one occurrence.
/// Why:
///  The delay has to land on the exact round being studied
///  without making the computer busy or repeating the whole suite.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// let watchStepCounts: Map<string, number> = new Map();
/// ```
static WATCH_STEP_COUNTS: Mutex<Vec<(String, usize)>> = Mutex::new(Vec::new());

/// What:
///  Hold a named watch step for a test-only number of milliseconds.
/// Why:
///  A slow machine can be simulated by sleeping at one chosen step
///  instead of loading the machine;
///  with no delay variable set this returns at once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function delayWatchStep(step: string): void {
///   const delayMs = Number(process.env.FILE_ENFORCER_TEST_WATCH_DELAY_MS ?? 0);
///   if (!process.env.FILE_ENFORCER_TEST_WATCH_TRACE && !delayMs) return;
///   const occurrence = bump(pathCounts, step);
///   if (process.env.FILE_ENFORCER_TEST_WATCH_TRACE) console.error(`watch step ${step} occurrence ${occurrence}`);
///   if (step === process.env.FILE_ENFORCER_TEST_WATCH_DELAY_STEP
///       && occurrence === Number(process.env.FILE_ENFORCER_TEST_WATCH_DELAY_OCCURRENCE ?? 1)) {
///     Atomics.wait(new Int32Array(new SharedArrayBuffer(4)), 0, 0, delayMs);
///   }
/// }
/// ```
pub(crate) fn delay_watch_step(step: &str) {
    // What: Whether to print each watched step occurrence.
    // Why: The trace names the occurrence the delay must select.
    let trace = std::env::var_os("FILE_ENFORCER_TEST_WATCH_TRACE").is_some();
    // What: Read which step and how long to hold it.
    // Why: The command line hands the planted slow step to the test binary.
    let configured_step = std::env::var("FILE_ENFORCER_TEST_WATCH_DELAY_STEP").ok();
    let delay_ms = std::env::var("FILE_ENFORCER_TEST_WATCH_DELAY_MS")
        .ok()
        .and_then(|text| return text.parse::<u64>().ok())
        .unwrap_or(0);
    if !trace && (configured_step.is_none() || delay_ms == 0) {
        return;
    }
    // What: Count this call for this step name.
    // Why: One run can pass a step many times, and the delay belongs to one chosen pass.
    let occurrence = {
        let mut counts = match WATCH_STEP_COUNTS.lock() {
            Ok(guard) => guard,
            Err(poisoned) => poisoned.into_inner(),
        };
        let found = counts.iter_mut().find(|(name, _)| return name == step);
        match found {
            Some(entry) => {
                entry.1 += 1;
                entry.1
            }
            None => {
                counts.push((step.to_string(), 1));
                1
            }
        }
    };
    if trace {
        eprintln!("watch step {step} occurrence {occurrence}");
    }
    if configured_step.as_deref() == Some(step) && delay_ms > 0 {
        let configured_occurrence = std::env::var("FILE_ENFORCER_TEST_WATCH_DELAY_OCCURRENCE")
            .ok()
            .and_then(|text| return text.parse::<usize>().ok())
            .unwrap_or(1);
        if occurrence == configured_occurrence {
            eprintln!("watch step {step} occurrence {occurrence} sleeping {delay_ms} ms");
            std::thread::sleep(Duration::from_millis(delay_ms));
        }
    }
}

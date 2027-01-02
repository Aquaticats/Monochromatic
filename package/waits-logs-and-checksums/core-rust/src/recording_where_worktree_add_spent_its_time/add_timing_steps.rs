//! What:
//!  The recording one add runs:
//!  the recorder it holds,
//!  the notice that runs beside it,
//!  and the steps it publishes as it enters and leaves them.
//! Why:
//!  The steps may run on the calling thread,
//!  awaited together on one task,
//!  or on another thread,
//!  and each end names the step its begin entered,
//!  while the notice is printed on a thread of its own,
//!  so a step entered and left is published here for that notice to name.
//!  A step entered with no recording begun is left alone,
//!  so a caller that never began one pays nothing,
//!  and the work of worker threads is summed by name beside it.
//!  This file is one part of the module whose name it carries,
//!  split because that module was over the line limit:
//!  `add_timing_record.rs` holds the accounting and the JSON line,
//!  and `add_timing.rs` holds the clock,
//! the work of other threads and the file the line goes to.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! beginOnRoute(commonDir, quiet, plain);
//! const entered = beginStep('walkSource');
//! endStep(entered);
//! ```

/// The recorder that keeps the steps and notes of the add being run.
use crate::recording_where_worktree_add_spent_its_time::add_timing_record::Recorder;
/// The per-thread cell that holds this thread's notice and no-clone reason.
use std::cell::RefCell;
/// The operating-system strings that Git step words arrive as.
use std::ffi::{
    OsStr,
    OsString,
};
/// The repository common Git directory the recording belongs to.
use std::path::PathBuf;
/// The lock that guards the process's one active recording and worker work.
use std::sync::Mutex;
/// The counter that names each recording and the ordering that increments it.
use std::sync::atomic::{
    AtomicU64,
    Ordering,
};
/// The times a step is measured against and the clock that stamps the add's start.
use std::time::{
    Duration,
    Instant,
};

/// Module tag for diagnostics.
pub(crate) const TAG: &str = "addTiming";

/// The work of worker threads while an add is recorded:
/// none outside a recording,
/// so a stray call keeps nothing.
pub(crate) static WORK: Mutex<Option<Vec<(String, Duration)>>> = Mutex::new(None);

/// The add being recorded,
/// its wall of origin and the steps it keeps.
#[derive(Debug)]
struct ActiveRecording {
    /// Which recording this is,
    /// so a stale step never closes a frame of a later add.
    generation: u64,
    /// When the add began.
    began: Instant,
    /// The steps and notes of the add.
    recorder: Recorder,
}

/// What:
///  The recording of the add this process is running.
/// Why:
///   One process runs one add,
///  and steps awaited on one task or run on another thread find the same recording here.
///  The lock covers only entering,
///  leaving,
///  noting and taking the recording,
///  never the work between a step's begin and end.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// let recording: { generation: number; began: number; recorder: Recorder } | undefined;
/// ```
static RECORDING: Mutex<Option<ActiveRecording>> = Mutex::new(None);

/// The next recording's identity.
static NEXT_GENERATION: AtomicU64 = AtomicU64::new(1);

/// What:
///  The identity of the step a begin opened,
/// which its end passes back so it closes that step and no other.
/// Why:
///   Two steps may overlap on one task or across threads,
/// so a bare entered or not flag cannot say which begin an end closes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type EnteredStep = { recording: number; frame: number | undefined };
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct EnteredStep {
    /// The recording that took the step.
    recording: u64,
    /// The frame the begin opened,
    /// or nothing when no recording took it.
    frame: Option<u64>,
}

/// The query that reports whether a recording took this step.
impl EnteredStep {
    /// Whether a recording took this step.
    #[cfg(any(test, feature = "test-only-switches"))]
    pub fn is_recorded(self) -> bool {
        return self.frame.is_some();
    }
}

thread_local! {
    /// The notice this thread's add prints while it runs,
    /// which the recording's own end drops;
    /// none outside an add.
    pub(crate) static NOTICE: RefCell<Option<crate::recording_where_worktree_add_spent_its_time::add_standing_notice::StandingNotice>> = const { RefCell::new(None) };
    /// Why an earlier route of this add declined to clone it,
    /// awaiting the ordinary route's recorder.
    static PENDING_NO_CLONE_REASON: RefCell<Option<String>> = const { RefCell::new(None) };
}

/// What:
///  Keep the reason the clone route declined until the ordinary route starts recording.
/// Why:
///  A declined ZFS attempt ends its own recorder without writing a line,
///  and the ordinary add's line must carry why no clone was made.
pub fn set_no_clone_reason(reason: String) {
    PENDING_NO_CLONE_REASON.set(Some(reason));
}

/// What:
///  Take the pending no-clone reason,
///  if any.
/// Why:
///  The next recorder consumes it once,
///  so a later add never inherits it.
pub(crate) fn take_no_clone_reason() -> Option<String> {
    return PENDING_NO_CLONE_REASON.take();
}

/// Begin recording the add of the repository whose common Git directory is `common_dir`,
/// replacing any earlier recording of this process.
pub fn begin(
    common_dir: PathBuf,
    quiet: bool,
) {
    begin_on_route(common_dir, quiet, None, "main checkout");
}

/// What:
///  Begin recording an add,
///  saying why it runs as a plain checkout when the wrapper does not serve it.
/// Why:
///   An add the ladder does not serve still takes time a person waits through,
/// and it is the same add to the recording:
/// its whole wait is one step nothing of the ladder surrounds,
/// the note says which fact put it on the plain route,
/// and the notice says the same while it runs,
/// so a plain add is never silent and never leaves the record of an add that says nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// beginOnRoute(commonDir, quiet, plain); // plain: why the ladder refused, or undefined
/// ```
pub fn begin_on_route(
    common_dir: PathBuf,
    quiet: bool,
    plain: Option<String>,
    typed_from: &str,
) {
    let began: Instant = Instant::now();
    let generation: u64 = NEXT_GENERATION.fetch_add(1, Ordering::SeqCst);
    if let Ok(mut recording) = RECORDING.lock() {
        *recording = Some(ActiveRecording {
            generation,
            began,
            recorder: Recorder::new(common_dir),
        });
    }
    let pending_reason: Option<String> = take_no_clone_reason();
    note("typedFrom", typed_from);
    // An add that is still running after a few seconds says which step it is in,
    // on a thread of its own,
    // so the wait is never
    //  silent and the add never waits for the line (owner:
    // "nothing should ever wait forever or indefinitely").
    // The steps published below are what it
    //  names, so the recording is what starts and ends it.
    NOTICE.set(Some(
        crate::recording_where_worktree_add_spent_its_time::add_standing_notice::begin_for(quiet),
    ));
    if let Ok(mut work) = WORK.lock() {
        *work = Some(Vec::new());
    }
    if let Some(clause) = plain {
        // The route is noted so the record says why the ladder stepped aside, and the step is published
        //  once, because a plain add has one stretch of work from here to its answer.
        note("route", "plain");
        note("cloneMade", "no");
        note("whyPlain", clause.as_str());
        let why: &str = pending_reason.as_deref().unwrap_or(clause.as_str());
        note("whyNoClone", why);
        crate::recording_where_worktree_add_spent_its_time::add_standing_notice::the_plain_add_began(clause.as_str(), began);
    } else {
        note("cloneMade", "no");
        let why: String = match pending_reason {
            Some(reason) => reason,
            None => String::from("the clone route did not serve this add"),
        };
        note("whyNoClone", why.as_str());
    }
}

/// What:
///  Enter the step `name` and answer the identity its end passes back;
/// the first half of a timed step.
/// Why:
///   The body runs in place between `begin_step` and `end_step`,
/// so it reads the caller's variables without a closure to carry them.
/// The answer goes to `end_step` unchanged;
/// with no recording begun,
/// nothing is entered and `end_step` does nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const entered = beginStep('walkSource');
/// const value = walk();
/// endStep(entered);
/// ```
pub fn begin_step(name: &str) -> EnteredStep {
    let Ok(mut recording) = RECORDING.lock() else {
        return EnteredStep {
            recording: 0,
            frame: None,
        };
    };
    let Some(active) = recording.as_mut() else {
        return EnteredStep {
            recording: 0,
            frame: None,
        };
    };
    let frame: u64 = active.recorder.enter(name, active.began.elapsed());
    let standing: Option<(Instant, Option<String>)> =
        Some((active.began, innermost_step(&active.recorder)));
    let entered: EnteredStep = EnteredStep {
        recording: active.generation,
        frame: Some(frame),
    };
    drop(recording);
    // The step is published for the notice a long wait prints, so the add's own thread never holds a stream for it.
    if let Some((began, innermost)) = standing {
        crate::recording_where_worktree_add_spent_its_time::add_standing_notice::a_step_began(
            innermost.as_deref(),
            began,
        );
    }
    return entered;
}

/// What:
///  Leave the step that `begin_step` entered,
/// when it entered one.
/// Why:
///   The second half of a timed step:
/// it ends the step's clock at the moment the body is done,
/// whether the body succeeded or not,
/// and it closes the frame its own begin opened.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// endStep(entered);
/// ```
pub fn end_step(entered: EnteredStep) {
    let Some(frame) = entered.frame else { return };
    let Ok(mut recording) = RECORDING.lock() else {
        return;
    };
    let Some(active) = recording.as_mut() else {
        return;
    };
    if active.generation != entered.recording {
        return;
    }
    active.recorder.leave(frame, active.began.elapsed());
    let standing: Option<(Instant, Option<String>)> =
        Some((active.began, innermost_step(&active.recorder)));
    drop(recording);
    if let Some((began, innermost)) = standing {
        crate::recording_where_worktree_add_spent_its_time::add_standing_notice::a_step_began(
            innermost.as_deref(),
            began,
        );
    }
}

/// What:
///  The innermost step the recorder has entered and not left,
/// or nothing between two steps.
/// Why:
///   The step a long wait is in is read by the notice on another thread,
/// so the recorded stack is read through one function.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const innermostStep = (recorder) => recorder.open.at(-1)?.name;
/// ```
fn innermost_step(recorder: &Recorder) -> Option<String> {
    return recorder.innermost();
}

/// What:
///  Whether a global Git option is followed by its value as the next word.
/// Why:
///   The subcommand is the first word that is neither an option nor the value of one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// ['-C', '-c', '--git-dir', '--work-tree', '--namespace', '--exec-path'].includes(word)
/// ```
pub fn option_takes_value(word: &OsStr) -> bool {
    for known in [
        "-C",
        "-c",
        "--git-dir",
        "--work-tree",
        "--namespace",
        "--exec-path",
    ] {
        if word == OsStr::new(known) {
            return true;
        }
    }
    return false;
}

/// Note a fact about the add being recorded;
/// nothing outside a recording.
pub fn note(
    key: &str,
    value: &str,
) {
    if let Ok(mut recording) = RECORDING.lock()
        && let Some(active) = recording.as_mut()
    {
        active.recorder.note(key, value);
    }
}

/// Remove a fact noted earlier;
/// nothing outside a recording.
pub fn remove_note(key: &str) {
    if let Ok(mut recording) = RECORDING.lock()
        && let Some(active) = recording.as_mut()
    {
        active.recorder.remove_note(key);
    }
}

/// The value of a fact noted earlier;
/// nothing outside a recording.
pub fn note_value(key: &str) -> Option<String> {
    if let Ok(mut recording) = RECORDING.lock()
        && let Some(active) = recording.as_mut()
    {
        return active.recorder.note_value(key);
    }
    return None;
}

/// What:
///  Take the recording and when its add began,
/// for the append that writes its line.
/// Why:
///   The add's end takes the one recording the whole process holds,
/// so no step begun after it reaches the record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const taken = recording; recording = undefined; return taken && [taken.began, taken.recorder];
/// ```
pub(crate) fn take_recording() -> Option<(Instant, Recorder)> {
    let Ok(mut recording) = RECORDING.lock() else {
        return None;
    };
    return match recording.take() {
        Some(active) => Some((active.began, active.recorder)),
        None => None,
    };
}

/// What:
///  The step name of one Git run:
/// `git ` and the subcommand,
/// found past the global options that take a value (`-C`,
/// `-c`,
///  `--git-dir`,
/// `--work-tree`) and the flags that do not.
/// Why:
///   The record says how many Git processes an add started and how long each kind took,
/// which names the avoidable ones.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// git_step_label(['-C', dir, '--no-optional-locks', 'status']) // 'git status'
/// ```
pub fn git_step_label(arguments: &[OsString]) -> String {
    let mut words = arguments.iter().map(OsString::as_os_str);
    while let Some(word) = words.next() {
        if option_takes_value(word) {
            words.next();
            continue;
        }
        if word.to_string_lossy().starts_with('-') {
            continue;
        }
        return format!("git {}", word.to_string_lossy());
    }
    return String::from("git");
}

/// The controls of overlapping steps.
#[cfg(test)]
#[path = "add_timing_overlapping_steps_tests.rs"]
mod overlapping_steps_tests;

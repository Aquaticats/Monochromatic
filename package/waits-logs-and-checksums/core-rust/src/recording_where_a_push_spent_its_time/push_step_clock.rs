//! What:
//!     The clock of one push:
//!     which step the push is in,
//!     how long each step has taken so far,
//!     and what became of `git-lfs`.
//! Why:
//!     The commit service's line about a push held only the whole time,
//!     so a slow push could not be explained from the journal.
//!     The steps of one push are in several folders,
//!     none of which should carry an argument for a clock through every function between them,
//!     so the clock travels with the push's own task.
//!     A step only reads the monotonic clock and writes a few numbers in memory:
//!     nothing here starts a program or opens a file.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const clock = new PushStepClock();
//! await clockStore.run(clock, () => push()); // the steps call enter('git_push') and its like
//! log(clock.close().fields());
//! ```

/// What:
///     `Arc<T>` is a shared,
///     reference-counted pointer that threads may share (its sibling `Rc<T>` may not).
/// Why:
///     The caller keeps one handle while the push's future holds another,
///     so the times survive a push that stops unexpectedly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // any object reference
/// ```
use std::sync::Arc;
/// What:
///     `AtomicU64` is a whole number that can be written through a shared reference without a lock.
/// Why:
///     The clock is shared through an `Arc`,
///     which only hands out shared references.
///     A push is one task,
///     so there is one writer and no lock is needed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// let value = 0;
/// ```
use std::sync::atomic::AtomicU64;
/// What:
///     `AtomicUsize` is the same for the pointer-sized whole number.
/// Why:
///     It holds positions in the small arrays of this file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// let index = 0;
/// ```
use std::sync::atomic::AtomicUsize;
/// What:
///     `Ordering` says how a write to an atomic is seen by other threads;
///     `Relaxed` promises only the value itself.
/// Why:
///     The numbers are read after the push's future ended,
///     which already orders the threads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // no equivalent: one thread
/// ```
use std::sync::atomic::Ordering;
/// What:
///     `Instant` is a reading of the clock that never goes backwards
///     (its sibling `SystemTime` is the wall clock,
///     which can be set back).
/// Why:
///     A step's time is a difference of two readings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const now = performance.now();
/// ```
use std::time::Instant;

/// What:
///     The steps of one push,
///     in the order the line writes them.
///     The number of each variant is its position in `STEP_FIELDS`.
/// Why:
///     A closed list makes a step with no field impossible to name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// enum PushStep { Planning, TransferQuestions, LargeFileQuestions, PointerScan, LargeFileUpload, GitPush, AfterPush }
/// ```
#[derive(Clone, Copy)]
pub enum PushStep {
    /// Reading the settings and deciding what to send;
    /// every push starts here.
    Planning,
    /// Reading the worktree's layout and asking whether the push can run from a directory that stays.
    TransferQuestions,
    /// Looking for `git-lfs`,
    /// reading its settings and asking the destination for its branches.
    LargeFileQuestions,
    /// The wrapper's own search for large-file pointers.
    PointerScan,
    /// `git-lfs` itself,
    /// with the questions that fix its settings.
    LargeFileUpload,
    /// `git push`.
    GitPush,
    /// Whatever follows a returned `git push`:
    /// the tracking reference,
    /// a reconcile's fetch and merge,
    /// the pause before a repeat,
    /// and the questions about a failure.
    AfterPush,
}

/// The name of each step's field,
/// at the step's position.
const STEP_FIELDS: &[&str] = &[
    "plan_ms",
    "verified_ms",
    "lfs_query_ms",
    "pointer_scan_ms",
    "lfs_upload_ms",
    "git_push_ms",
    "after_push_ms",
];

/// The number of steps,
/// which is the length of every per-step array.
const STEPS: usize = STEP_FIELDS.len();

/// What:
///     Why `git-lfs` was or was not started,
///     as one closed list.
///     The number of each variant is its position in `GIT_LFS_WORDS`,
///     and every variant from `NoLayout` on is a reason the wrapper's own scan declined.
/// Why:
///     A push that starts `git-lfs` without need is the slow one,
///     and the reason says which part of the scan to look at.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type GitLfsWord = 'not_started' | 'found_objects' | 'no_layout' | /* ... */ 'object_not_stored';
/// ```
#[derive(Clone, Copy)]
pub enum GitLfsWord {
    /// No `git-lfs` ran.
    NotStarted,
    /// The scan answered and named objects to upload.
    FoundObjects,
    /// The layout of the worktree was not read.
    NoLayout,
    /// The object store could not be opened.
    NoObjectStore,
    /// The branches and tags could not be read from the files.
    UnreadableRefs,
    /// A ref being pushed could not be resolved to a commit from the files.
    UnreadableTip,
    /// The scan stopped earlier than its time:
    /// an object it could not read or decide,
    /// or more commits than it visits.
    ScanGaveUp,
    /// The scan found an object that is not in the local LFS storage.
    ObjectNotStored,
    /// The scan ran past its budget and went on to its end,
    /// naming the objects found.
    FoundObjectsPastBudget,
    /// This system has no readers for the scan.
    #[cfg(not(unix))]
    NoReaders,
}

/// The word of each `GitLfsWord`,
/// at its position.
const GIT_LFS_WORDS: &[&str] = &[
    "not_started",
    "found_objects",
    "no_layout",
    "no_object_store",
    "unreadable_refs",
    "unreadable_tip",
    "scan_gave_up",
    "object_not_stored",
    "found_objects_past_budget",
    "no_readers",
];

/// What:
///     The clock of one push.
///     Times are nanoseconds in `u64`
///     (not `u128`,
///     which has no atomic;
///     `u64` holds more than five hundred years of them).
/// Why:
///     Each change of step charges the time since the last change to the step that ran,
///     so the steps and the whole come from the same readings and cannot disagree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class PushStepClock { started; markedNs = 0; step = PushStep.Planning; spentNs = [0, 0, 0, 0, 0, 0, 0]; scan = 0; gitLfs = 0; }
/// ```
pub struct PushStepClock {
    /// When the push began.
    started: Instant,
    /// How far after `started` the current step began.
    marked_ns: AtomicU64,
    /// The position of the current step.
    step: AtomicUsize,
    /// The time each step has taken,
    /// without the current stretch.
    spent_ns: [AtomicU64; STEPS],
    /// The word the latest scan came to,
    /// which counts only once `git-lfs` starts.
    scan: AtomicUsize,
    /// The word the line writes.
    git_lfs: AtomicUsize,
    /// Which steps began,
    /// one bit per position:
    /// a control's way to see a step too short to reach a millisecond.
    #[cfg(any(test, feature = "test-only-switches"))]
    entered: AtomicUsize,
}

tokio::task_local! {
    // The clock of the push this task is running.
    // A task that runs no push of the service has none, and every function below then does nothing:
    // a push a person typed is timed by nobody.
    static CLOCK: Arc<PushStepClock>;
}

/// What:
///     What a closed clock holds:
///     the whole time,
///     each step's time and the word about `git-lfs`.
/// Why:
///     The line writes these,
///     and reading them must not move the clock again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PushTimes = { totalNs: number; spentNs: number[]; gitLfs: string };
/// ```
pub struct PushTimes {
    /// The whole push.
    total_ns: u64,
    /// Each step,
    /// at its position.
    spent_ns: [u64; STEPS],
    /// One word of `GIT_LFS_WORDS`.
    git_lfs: &'static str,
}

/// Turns each closed clock's times into the fields of the timing line.
impl PushTimes {
    /// What:
    ///     The fields of the line:
    ///     `push_ms`,
    ///     one field per step and `git_lfs`.
    ///     `format!` builds an owned `String`,
    ///     and `push_str` appends to it.
    /// Why:
    ///     Every line about a push writes them alike.
    ///     Each number is cut to whole milliseconds on its own,
    ///     so the steps can fall short of the whole by less than a millisecond each.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// fields(): string { return `push_ms=${ms(total)} ${names.map((n, i) => `${n}=${ms(spent[i])}`).join(' ')} git_lfs=${word}`; }
    /// ```
    pub fn fields(&self) -> String {
        // `mut` lets the loop append to the text.
        let mut text: String = format!("push_ms={}", whole_milliseconds(self.total_ns));
        // `.iter().zip(...)` walks the two arrays together, one name with its time.
        for (name, spent) in STEP_FIELDS.iter().zip(self.spent_ns.iter()) {
            // `*spent` reads the number behind the borrowed reference.
            text.push_str(format!(" {name}={}", whole_milliseconds(*spent)).as_str());
        }
        text.push_str(format!(" git_lfs={}", self.git_lfs).as_str());
        return text;
    }
}

/// What:
///     An atomic number holding 0.
///     `_at` is the position in the array,
///     which the leading underscore says is not used.
/// Why:
///     `std::array::from_fn` hands each position to the function that fills it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const noTime = (_at: number) => 0;
/// ```
fn no_time(_at: usize) -> AtomicU64 {
    return AtomicU64::new(0);
}

/// What:
///     Nanoseconds cut to whole milliseconds.
///     `1_000_000` is a number literal with a separator.
/// Why:
///     The journal's times are whole milliseconds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const wholeMilliseconds = (ns: number) => Math.floor(ns / 1e6);
/// ```
fn whole_milliseconds(nanoseconds: u64) -> u64 {
    return nanoseconds / 1_000_000;
}

/// Starts the clock and records and closes the steps of the push.
impl PushStepClock {
    /// What:
    ///     A clock that starts now,
    ///     in the step of planning,
    ///     behind an `Arc`.
    ///     `std::array::from_fn` builds an array by calling a function once per position,
    ///     here the function `no_time`.
    /// Why:
    ///     An atomic cannot be copied,
    ///     so the array is built one element at a time.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const startPushClock = () => new PushStepClock(performance.now());
    /// ```
    pub fn starting() -> Arc<PushStepClock> {
        // `Arc::new` moves the clock to the heap and counts its owners.
        return Arc::new(PushStepClock {
            started: Instant::now(),
            marked_ns: AtomicU64::new(0),
            step: AtomicUsize::new(PushStep::Planning as usize),
            spent_ns: std::array::from_fn(no_time),
            scan: AtomicUsize::new(GitLfsWord::FoundObjects as usize),
            git_lfs: AtomicUsize::new(GitLfsWord::NotStarted as usize),
            #[cfg(any(test, feature = "test-only-switches"))]
            entered: AtomicUsize::new(0),
        });
    }

    /// What:
    ///     Runs `push` with this clock as the clock of its task,
    ///     and gives back what `push` answers.
    ///     `self: &Arc<Self>` borrows the shared pointer itself,
    ///     and `Arc::clone` makes another handle to the same clock.
    ///     `F: Future` is any future,
    ///     which is TS's `Promise`.
    /// Why:
    ///     `enter` and the functions beside it find the clock without being handed it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// time<T>(push: () => Promise<T>): Promise<T> { return clockStore.run(this, push); }
    /// ```
    pub async fn timing<F: std::future::Future>(
        self: &Arc<Self>,
        push: F,
    ) -> F::Output {
        return CLOCK.scope(Arc::clone(self), push).await;
    }

    /// What:
    ///     Charges the time since the last change to the step that ran and begins `next`.
    ///     `as_nanos` answers `u128`,
    ///     which `as u64` narrows;
    ///     `fetch_add` adds to an atomic in place.
    ///     `&self` borrows the clock.
    /// Why:
    ///     One function moves the marks,
    ///     so no stretch of time is charged twice or lost.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// change(next: PushStep) { const now = since(this.started); this.spentNs[this.step] += now - this.markedNs; this.markedNs = now; this.step = next; }
    /// ```
    fn change(
        &self,
        next: usize,
    ) -> u64 {
        let now: u64 = self.started.elapsed().as_nanos() as u64;
        let before: u64 = self.marked_ns.swap(now, Ordering::Relaxed);
        let ran: usize = self.step.swap(next, Ordering::Relaxed);
        self.spent_ns[ran].fetch_add(now.saturating_sub(before), Ordering::Relaxed);
        return now;
    }

    /// Whether the push began `step`.
    #[cfg(any(test, feature = "test-only-switches"))]
    pub fn entered(
        &self,
        step: PushStep,
    ) -> bool {
        // `&` between two numbers keeps the bits both have.
        return self.entered.load(Ordering::Relaxed) & (1 << step as usize) != 0;
    }

    /// What:
    ///     Ends the last stretch and reads the clock out.
    ///     `.load` reads an atomic.
    /// Why:
    ///     The line is written from one reading,
    ///     also for a push whose future stopped half way.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// close(): PushTimes
    /// ```
    pub fn close(&self) -> PushTimes {
        // The step that was running keeps being the current one; only its time is brought up to now.
        let total_ns: u64 = self.change(self.step.load(Ordering::Relaxed));
        let mut spent_ns: [u64; STEPS] = [0; STEPS];
        // `.zip` pairs each place to fill (`&mut` lends it for writing) with the atomic it is read from.
        for (filled, spent) in spent_ns.iter_mut().zip(self.spent_ns.iter()) {
            // `*filled =` writes through the lent place.
            *filled = spent.load(Ordering::Relaxed);
        }
        return PushTimes {
            total_ns,
            spent_ns,
            git_lfs: GIT_LFS_WORDS[self.git_lfs.load(Ordering::Relaxed)],
        };
    }
}

/// What:
///     The clock of the push this task is running,
///     if it runs one.
///     `Option<T>` is TS's `T | undefined`.
///     `try_with` hands the task's value to `Arc::clone` and answers `Err` where there is none,
///     and `.ok()` turns that answer into an `Option`.
/// Why:
///     A push with no clock is no failure,
///     so each mark below asks first.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const running = () => clockStore.getStore();
/// ```
fn running_clock() -> Option<Arc<PushStepClock>> {
    return CLOCK.try_with(Arc::clone).ok();
}

/// What:
///     Takes the clock of the push that is running now,
///     and answers the same job with that clock as its thread's clock.
/// Why:
///     A job of the blocking pool runs on a thread that belongs to no task,
///     and there the clock cannot be found any more:
///     it is taken here,
///     by the task that hands the job over,
///     so the word the scan sets for the push's line is kept.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const withThisPushsClock = <T>(job: () => T) => { const clock = running(); return () => (clock ? clock.syncScope(job) : job()); };
/// ```
pub fn with_this_pushs_clock<T>(job: impl FnOnce() -> T) -> impl FnOnce() -> T {
    let clock: Option<Arc<PushStepClock>> = running_clock();
    return move || {
        return match clock {
            Some(taken) => CLOCK.sync_scope(taken, job),
            None => job(),
        };
    };
}

/// What:
///     The push begins `step`.
///     `if let Some(clock) = ...` runs the block only where there is a clock.
/// Why:
///     The step's time starts here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const enter = (step) => running()?.change(step);
/// ```
pub fn enter(step: PushStep) {
    if let Some(clock) = running_clock() {
        // `as usize` turns the variant into its position.
        clock.change(step as usize);
        // `1 << n` is the number whose bit `n` is set, and `fetch_or` sets it in place.
        #[cfg(any(test, feature = "test-only-switches"))]
        clock
            .entered
            .fetch_or(1 << step as usize, Ordering::Relaxed);
    }
}

/// What:
///     The wrapper's scan came to `word`,
///     or is in the part that `word` names,
///     so a scan that returns early leaves that name behind.
/// Why:
///     The scan returns from many places with no reason of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const scanSaid = (word) => { const clock = running(); if (clock) clock.scan = word; };
/// ```
pub fn scan_said(word: GitLfsWord) {
    if let Some(clock) = running_clock() {
        clock.scan.store(word as usize, Ordering::Relaxed);
    }
}

/// What:
///     `git-lfs` was started,
///     on the strength of the latest scan's word.
///     A decline replaces "found objects",
///     and the first decline stays.
/// Why:
///     A push that uploads twice (a reconcile) still shows the run that a decline caused.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const gitLfsStarted = () => { if (clock.gitLfs <= FOUND_OBJECTS) clock.gitLfs = clock.scan; };
/// ```
pub fn git_lfs_started() {
    let Some(clock) = running_clock() else {
        return;
    };
    if clock.git_lfs.load(Ordering::Relaxed) <= GitLfsWord::FoundObjects as usize {
        clock
            .git_lfs
            .store(clock.scan.load(Ordering::Relaxed), Ordering::Relaxed);
    }
}

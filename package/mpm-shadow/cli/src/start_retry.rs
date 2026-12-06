//! What:
//! Starting a child process again when the operating system refuses it,
//! for each of the two causes such a refusal has,
//! and the line a start that needed tries says.
//! Why:
//! A refused start started nothing,
//! so starting it again is safe for either cause,
//! and each cause ends within a moment:
//! a host at its process or task limit (`EAGAIN`,
//! `ErrorKind::WouldBlock`) recovers when other work finishes,
//! and a file a start needs that another process holds open for writing
//! (`ETXTBSY`,
//! `ErrorKind::ExecutableFileBusy`) is let go when that write ends,
//! which a `fork` bounds at about 1 to 3 ms when the holder is a child that copied the write descriptor.
//! Either wait is bounded,
//! so the tool never stalls:
//! a refusal that outlasts its own cause's budget is reported to the caller,
//! which then prints the words for that cause.
//!
//! The two causes have a budget each,
//! because the two events differ in length by three orders of magnitude:
//! a shortage of processes is the host's whole workload,
//! and a write descriptor a child copied is gone in milliseconds.
//! One budget for both would either stall every real writer for seconds
//! or give up on a shortage of processes in milliseconds.
//!
//! The busy-file retry is the owner's choice of 2026-11-30,
//! "Retry,
//! then explain (Recommended)"
//! (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
//! "Whether `mpm-shadow` repeats a start the kernel refuses as busy"):
//! a start refused with "Text file busy" is tried again with short pauses inside a budget sized from the
//! measured 1 to 3 ms,
//! and today's message is printed when the budget runs out.
//! What that gives up is written beside that choice:
//! when something really holds the file,
//! the same message comes later by the length of the budget,
//! and the budget is sized from probes and tests alone.
//! The measurement,
//! the threaded arm and the two options are in
//! `doc/troubleshooting/mpm-shadow-a-start-refused-because-the-program-is-being-written.md`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! for (;;) {
//!   const outcome = start();
//!   if (outcome.ok) return [outcome, report];
//!   const cause = retriedCause(outcome.error);           // undefined: not retried
//!   const waiting = cause === undefined ? undefined : spending[cause];
//!   const delay = waiting === undefined ? undefined : waiting.refused();  // undefined: budget spent
//!   if (delay === undefined) return [outcome, report];
//!   pause(delay);
//! }
//! ```

/// Imports the error,
/// the error kinds a refusal is told apart by,
/// and the result type of a start.
use std::io::{
    Error,
    ErrorKind,
    Result,
};
/// Imports the borrowed path type,
/// which the line about a start that needed tries names.
use std::path::Path;
/// Imports the span of time,
/// which a budget,
/// a pause and a total are all measured in.
use std::time::Duration;

/// Imports the rule a path inside a printed sentence obeys,
/// which shows every character of it nobody can see.
use crate::a_path_in_a_printed_line::shown_in_a_sentence;

/// What:
/// How long refused starts may pause in total,
/// for the cause that is a host at its process or its task limit.
/// Why:
/// Neither a measurement nor an owner decision stands beside this figure:
/// no run here measured how long an honest start stays refused for lack of processes,
/// because producing that state means putting this host at its limit,
/// and a run may not add that load,
/// and no owner answer names five seconds.
/// It is the budget the released tool shipped,
/// kept unchanged while the busy file's cause was given terms of its own from the owner's answer of 2026-11-30,
/// and what does stand beside it is the owner's rule that nothing waits without end:
/// a budget is what keeps a refusal from becoming a wait with no end at all.
/// What it gives up:
/// a start refused by a host that stays at its limit for longer than this is explained at once,
/// and the message cannot tell that host from one that would have answered a moment later.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const START_RETRY_BUDGET = 5; // seconds
/// ```
pub const START_RETRY_BUDGET: Duration = Duration::from_secs(5);

/// What:
/// How long a start refused because a file it needs is open for writing may pause in total.
/// Why:
/// The one window this cause has,
/// and the one a retry can carry,
/// is a write descriptor a `fork` copies:
/// the child holds that copy from its `fork` to its own `execve`,
/// about 1 to 3 ms
/// (`doc/troubleshooting/mpm-shadow-a-start-refused-because-the-program-is-being-written.md`,
/// section "The window a single-threaded probe cannot see",
/// where the threaded arm was refused in 5 to 12 of 20 starts and in none of 20 with the forking thread off).
/// The pauses this budget holds put the last try 15 ms after the first,
/// five times the longest hold that record measured,
/// so a start that meets such a holder starts without a person seeing a wait;
/// the 20 ms leaves room past that 15 ms for a host that answers a pause late.
/// It is not larger because the budget is also what a real writer costs:
/// a person's `cp` over the program,
/// an editor or an installer that writes in place holds the file for as long as its own work takes,
/// and its message arrives later by exactly this budget.
/// The 1 to 3 ms comes from probes and test processes,
/// never from a production writer (the record's own limit),
/// which is why the budget is a few tens of milliseconds and not a share of `START_RETRY_BUDGET`.
/// The choice is the owner's of 2026-11-30,
/// "Retry,
/// then explain (Recommended)",
/// which sized it from that measured window
/// (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const BUSY_FILE_RETRY_BUDGET_MS = 20;
/// ```
pub const BUSY_FILE_RETRY_BUDGET: Duration = Duration::from_millis(20);

/// What:
/// The first pause after a refusal for lack of processes,
/// which the later pauses double from.
/// Why:
/// Neither a measurement nor an owner decision names ten milliseconds:
/// no run here caused a refusal for lack of processes,
/// and no owner answer names this figure.
/// What stands beside it is the pause's own measured cost and the series it begins:
/// a pause of ten milliseconds took 10.018 ms at the smallest and 10.055 ms at the median of 100
/// (`doc/the-bounds-on-a-wait-for-a-program-and-the-measurements-they-cite.md`,
/// section "The figures a later round took for the limits L-9 named"),
/// and the pauses then double to twenty,
/// forty,
/// eighty,
/// a hundred and sixty,
/// three hundred and twenty and five hundred milliseconds,
/// five hundred more for each later try,
/// all inside `START_RETRY_BUDGET`.
/// What it gives up:
/// a shortage that ended within a millisecond is still waited for around ten,
/// and a shortage that lasts is tried about ten times inside the five seconds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FIRST_PAUSE = 10; // ms
/// ```
const FIRST_PAUSE: Duration = Duration::from_millis(10);

/// What:
/// The longest single pause for lack of processes;
/// the pauses double until they reach it.
/// Why:
/// Neither a measurement nor an owner decision names half a second:
/// no run here measured how long a host stays at its process limit,
/// and no owner answer names this figure.
/// What stands beside it is the pause's own measured cost and the budget it sits in:
/// a pause of five hundred milliseconds took 500.061 ms at the median of 100
/// (`doc/the-bounds-on-a-wait-for-a-program-and-the-measurements-they-cite.md`,
/// section "The figures a later round took for the limits L-9 named"),
/// and `START_RETRY_BUDGET` is five seconds,
/// which is ten of these pauses.
/// What it gives up:
/// a host that stays full is asked about twice a second and no more,
/// so a start that could have gone through just after a pause waits for the next one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LONGEST_PAUSE = 500; // ms
/// ```
const LONGEST_PAUSE: Duration = Duration::from_millis(500);

/// What:
/// The first pause after a refusal because a file the start needs is open for writing.
/// Why:
/// A millisecond is far below the 1 to 3 ms the holder keeps the file,
/// so the first try after the refusal lands while many holders still hold it,
/// and a start that meets one needs no longer wait than that.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BUSY_FIRST_PAUSE_MS = 1;
/// ```
const BUSY_FIRST_PAUSE: Duration = Duration::from_millis(1);

/// What:
/// The longest single pause after a refusal because a file is open for writing;
/// the pauses double until they reach it.
/// Why:
/// Doubling from one millisecond would reach seconds,
/// and a pause that long would carry nothing here:
/// the holder's own window is over by then,
/// so the pauses stop growing at the point where the whole measured window fits between two tries.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BUSY_LONGEST_PAUSE_MS = 8;
/// ```
const BUSY_LONGEST_PAUSE: Duration = Duration::from_millis(8);

/// What:
/// The budget and the pauses one cause of a refused start is tried again inside.
/// Why:
/// The two causes differ in length,
/// so each is held to its own figures,
/// and a figure changes in one place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RetryTerms = { budget: number; firstPause: number; longestPause: number };
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct RetryTerms {
    /// How much pause this cause's tries may spend in total.
    pub budget: Duration,
    /// The first pause after a refusal of this cause.
    pub first_pause: Duration,
    /// The longest single pause of this cause;
    /// the pauses double until they reach it.
    pub longest_pause: Duration,
}

/// What:
/// The terms of a start the host refused for lack of processes:
/// the released five seconds and the pauses that double from ten milliseconds to half a second.
/// Why:
/// This cause's figures are the ones the released tool ships,
/// and they answer a different event from the busy file's,
/// so they are named here unchanged.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const PROCESS_LIMIT_TERMS: RetryTerms = { budget: 5000, firstPause: 10, longestPause: 500 };
/// ```
pub const PROCESS_LIMIT_TERMS: RetryTerms = RetryTerms {
    budget: START_RETRY_BUDGET,
    first_pause: FIRST_PAUSE,
    longest_pause: LONGEST_PAUSE,
};

/// What:
/// The terms of a start the kernel refused because a file it needs is open for writing:
/// a budget five times the measured hold and pauses that double from one to eight milliseconds.
/// Why:
/// This cause's whole window is a few milliseconds,
/// so its pauses are small enough to land inside it and its budget is far below the process limit's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const BUSY_FILE_TERMS: RetryTerms = { budget: 20, firstPause: 1, longestPause: 8 };
/// ```
pub const BUSY_FILE_TERMS: RetryTerms = RetryTerms {
    budget: BUSY_FILE_RETRY_BUDGET,
    first_pause: BUSY_FIRST_PAUSE,
    longest_pause: BUSY_LONGEST_PAUSE,
};

/// What:
/// One cause's refusals,
/// the pauses they asked for,
/// and the wait they really took,
/// as the retry counts them.
/// Why:
/// A message says how often the start was refused and how long it waited,
/// and it has to say that for the cause it is about and no other,
/// because one start can be refused for both causes in turn.
/// The two figures are kept apart because they are two different facts:
/// the pauses are what the budget rules on,
/// and each of them promises at least the time it asks for
/// (`std::thread::sleep`),
/// so their sum is a floor of the wait and never the wait itself.
/// A message that reported the sum as the wait claimed a figure it had not measured.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RetryTally = { refusals: number; paused: number; waited: number };
/// ```
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct RetryTally {
    /// How many starts this cause refused.
    pub refusals: u32,
    /// What:
    /// The total time the pauses this cause took asked for.
    /// Why:
    /// This is what the budget holds,
    /// so it is the figure the stopping rule is stated in.
    pub paused: Duration,
    /// What:
    /// How long it was from this cause's first refusal to the answer,
    /// measured with `Instant` as the tries and the pauses went by.
    /// Why:
    /// This is the wait a person had,
    /// and a sentence that gives the asked pauses as the wait would be
    /// understating it by however late each pause woke.
    pub waited: Duration,
}

/// What:
/// What the retrying did,
/// cause by cause,
/// for the lines and the message that follow a start.
/// Why:
/// A start that a later try started reports each cause it was refused for,
/// and a start that was given up on says what was tried before the words for its cause,
/// so the two counts must not be added into one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RetryReport = { processLimit: RetryTally; fileBusy: RetryTally };
/// ```
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct RetryReport {
    /// The starts the host refused for lack of processes,
    /// and the pauses those tries took.
    pub process_limit: RetryTally,
    /// The starts the kernel refused because a file one needed was open for writing,
    /// and the pauses those tries took.
    pub file_busy: RetryTally,
}

/// What:
/// One cause of a refused start:
/// the host at its process or task limit,
/// or a file the start needs held open for writing by another process.
/// Why:
/// Each cause has its own budget,
/// its own pauses and its own tally,
/// so the loop has to know which one a refusal is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// enum RefusalCause { NoProcess = 'no-process', FileBusy = 'file-busy' }
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RefusalCause {
    /// The host is at its process or task limit.
    NoProcess,
    /// Another process holds a file this start needs open for writing.
    FileBusy,
}

/// What:
/// Which causes a start is tried again for,
/// and the terms each one's tries are held to.
/// Why:
/// The shadow tries both causes again,
/// and a launcher replaces this process when the start works,
/// so it tries the busy file only and explains a shortage of processes at once,
/// while a test states exactly the causes it is about.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RetriedCauses = { noProcess?: RetryTerms; fileBusy?: RetryTerms };
/// ```
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct RetriedCauses {
    /// The terms for a start refused for lack of processes,
    /// or nothing when such a refusal is explained at once.
    pub no_process: Option<RetryTerms>,
    /// The terms for a start refused because a file is open for writing,
    /// or nothing when such a refusal is explained at once.
    pub file_busy: Option<RetryTerms>,
}

/// What:
/// Both causes,
/// with each one's own terms:
/// the retry the shadow makes,
/// which waits for a process shortage and for a busy file.
/// Why:
/// The shadow keeps the process after the start,
/// so a start that a later try started can be reported,
/// and both refusals are ones a person would otherwise have to read as a failure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const EVERY_CAUSE_RETRIED: RetriedCauses = { noProcess: PROCESS_LIMIT_TERMS, fileBusy: BUSY_FILE_TERMS };
/// ```
pub const EVERY_CAUSE_RETRIED: RetriedCauses = RetriedCauses {
    no_process: Some(PROCESS_LIMIT_TERMS),
    file_busy: Some(BUSY_FILE_TERMS),
};

/// What:
/// Only the busy-file cause,
/// with its own terms:
/// the retry a launcher makes,
/// which replaces this process when a start works and so cannot report one that did.
/// Why:
/// `exec` never returns on success,
/// so a launcher has nothing to say about a start that a later try started,
/// and a shortage of processes is left as the released launcher explained it:
/// this change is about the file that is being written.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const ONLY_BUSY_FILE_RETRIED: RetriedCauses = { fileBusy: BUSY_FILE_TERMS };
/// ```
pub const ONLY_BUSY_FILE_RETRIED: RetriedCauses = RetriedCauses {
    no_process: None,
    file_busy: Some(BUSY_FILE_TERMS),
};

/// What:
/// One cause's retry as the loop holds it:
/// its terms,
/// what it has spent so far,
/// and the pause it takes after the next refusal.
/// Why:
/// The pause doubles per cause,
/// so each cause needs its own next figure,
/// and the tally it builds is the report's own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SpendingTerms = { terms: RetryTerms; tally: RetryTally; nextPause: number };
/// ```
struct SpendingTerms {
    /// The budget and pauses this cause is held to.
    terms: RetryTerms,
    /// The refusals of this cause so far and the pause they took.
    tally: RetryTally,
    /// The pause to take after the next refusal of this cause.
    next_pause: Duration,
}

/// What:
/// One cause's retry as the state the loop keeps:
/// its terms,
/// the tally it builds,
/// and the pause it takes next.
/// Why:
/// Two causes are accounted side by side,
/// so each needs its own record of what it has spent.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // The type is declared above; this block is the one method's home.
/// ```
impl SpendingTerms {
    /// What:
    /// `fn new(terms) -> Self` starts one cause's accounting with the first pause its terms state.
    /// Why:
    /// The first pause is where the doubling starts,
    /// and a fresh tally is what the report answers when the start works at once.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function newSpendingTerms(terms: RetryTerms): SpendingTerms {
    ///   return { terms, tally: { refusals: 0, paused: 0 }, nextPause: terms.firstPause };
    /// }
    /// ```
    fn new(terms: RetryTerms) -> Self {
        return Self {
            terms,
            tally: RetryTally::default(),
            next_pause: terms.first_pause,
        };
    }

    /// What:
    /// `fn refused(&mut self) -> Option<Duration>` counts one refusal of this cause and answers the pause
    /// to take before the next try,
    /// or nothing when that pause would spend more than the budget has left.
    /// Why:
    /// The answer `None` is the give-up:
    /// the caller then reports the refusal and takes no pause it has no budget for.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function refused(self): number | undefined {
    ///   self.tally.refusals += 1;
    ///   if (self.tally.paused + self.nextPause > self.terms.budget) return undefined;
    ///   const taken = self.nextPause;
    ///   self.tally.paused += taken;
    ///   self.nextPause = Math.min(self.nextPause * 2, self.terms.longestPause);
    ///   return taken;
    /// }
    /// ```
    fn refused(&mut self) -> Option<Duration> {
        self.tally.refusals += 1;
        // What:     `self.tally.paused + self.next_pause > self.terms.budget` is the loop's own stopping rule:
        //           a pause that would take the total past the budget is never taken.
        // Why:      The budget is what a real holder costs, so it must not be overspent by one pause.
        if self.tally.paused + self.next_pause > self.terms.budget {
            return None;
        }
        // What:     `taken` is the pause this refusal takes, and `next_pause` doubles it for the refusal after,
        //           capped by `.min(self.terms.longest_pause)`.
        // Why:      Growing pauses spend a small budget on many quick tries and a large one on few long waits.
        let taken: Duration = self.next_pause;
        self.tally.paused += taken;
        self.next_pause = (self.next_pause * 2).min(self.terms.longest_pause);
        return Some(taken);
    }
}

/// What:
/// The report of a loop that stopped:
/// one tally per cause,
/// and zeroes for a cause the loop was not asked to retry.
/// Why:
/// The loop stops at four places,
/// and every one of them answers the same report of what was tried.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function reportOf(noProcess?: SpendingTerms, fileBusy?: SpendingTerms): RetryReport {
///   return { processLimit: noProcess?.tally ?? ZERO, fileBusy: fileBusy?.tally ?? ZERO };
/// }
/// ```
fn report_of(
    no_process: &Option<SpendingTerms>,
    file_busy: &Option<SpendingTerms>,
) -> RetryReport {
    // What:     `process_limit` is this cause's tally, or a zero tally when the loop was not asked to retry it.
    // Why:      The report then has two tallies always, so a reader never asks which cause a missing one meant.
    let process_limit: RetryTally = match no_process {
        Some(spending) => spending.tally,
        None => RetryTally::default(),
    };
    // What:     The same place for the busy-file cause.
    // Why:      Its tally is read on its own by that cause's message.
    let busy: RetryTally = match file_busy {
        Some(spending) => spending.tally,
        None => RetryTally::default(),
    };
    return RetryReport {
        process_limit,
        file_busy: busy,
    };
}

/// The methods of `RetryReport`.
impl RetryReport {
    /// What:
    /// `fn measure_the_waits(&mut self, first_refusal)` fills in each cause's measured wait
    /// from that cause's own first refusal to now.
    /// Why:
    /// The loop answers at four places and every one of them has to carry the same figures,
    /// so the reading is one method rather than four copies that could drift.
    /// A wait begins at the first refusal that caused it,
    /// and a cause that was never refused waits nothing.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// measureTheWaits(firstRefusal: (number | undefined)[]): void {
    ///   if (firstRefusal[0] !== undefined) this.processLimit.waited = now() - firstRefusal[0];
    ///   if (firstRefusal[1] !== undefined) this.fileBusy.waited = now() - firstRefusal[1];
    /// }
    /// ```
    fn measure_the_waits(
        &mut self,
        first_refusal: [Option<std::time::Instant>; 2],
    ) {
        // What:     the moment of this reading, taken once so both causes are measured against one clock.
        // Why:      Two readings could fall either side of a tick, and the two figures would then disagree about the same moment.
        let now: std::time::Instant = std::time::Instant::now();
        // What:     each cause's own wait, measured from its own first refusal.
        // Why:      The two causes are counted apart everywhere else, so their waits are too.
        if let Some(from) = first_refusal[0] {
            self.process_limit.waited = now.duration_since(from);
        }
        if let Some(from) = first_refusal[1] {
            self.file_busy.waited = now.duration_since(from);
        }
    }
}

/// What:
/// `fn cause_of(error: &Error) -> Option<RefusalCause>` answers which cause a refused start was refused for,
/// or nothing when this module does not try that refusal again.
/// Why:
/// Every cause is told apart by the kind the system reports,
/// and an error of any other kind is the caller's at once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function causeOf(error: NodeJS.ErrnoException): RefusalCause | undefined {
///   if (error.code === 'EAGAIN') return RefusalCause.NoProcess;
///   if (error.code === 'ETXTBSY') return RefusalCause.FileBusy;
///   return undefined;
/// }
/// ```
pub fn cause_of(error: &Error) -> Option<RefusalCause> {
    return match error.kind() {
        ErrorKind::WouldBlock => Some(RefusalCause::NoProcess),
        ErrorKind::ExecutableFileBusy => Some(RefusalCause::FileBusy),
        _ => None,
    };
}

/// What:
/// Runs `start` until it is not refused for one of the causes `causes` names,
/// pausing between tries so that each cause's pauses total at most that cause's budget,
/// and answers the outcome with the count of refusals and pauses per cause.
/// Why:
/// Only a refusal of a retried cause is tried again;
/// every other error is the caller's at once.
/// The pause is injected so a test drives a whole budget without waiting,
/// and `None` for a cause makes it the caller's at once,
/// which is what a launcher that replaces itself needs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function retryRefusedStartWith<T>(causes: RetriedCauses, pause: (ms: number) => void, start: () => T): [Result<T>, RetryReport]
/// ```
pub fn retry_refused_start_with<T>(
    causes: RetriedCauses,
    pause: &mut dyn FnMut(Duration),
    start: &mut dyn StartAttempt<T>,
) -> (Result<T>, RetryReport) {
    // What:     `causes.no_process.map(SpendingTerms::new)` makes the accounting of this cause, or `None`
    //           when it is not retried.
    // Why:      The `None` arm is how the caller says "explain this one at once".
    let mut no_process: Option<SpendingTerms> = causes.no_process.map(SpendingTerms::new);
    // What:     The same accounting for the busy-file cause.
    // Why:      Its own tally is what its message reports.
    let mut file_busy: Option<SpendingTerms> = causes.file_busy.map(SpendingTerms::new);
    // What:     the moment this cause was first refused, or nothing while it has not been.
    // Why:      A cause's own wait is counted from its own first refusal, so a wait for the other cause
    //           is never inside it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const firstRefusal: Record<string, Instant> = {};
    // ```
    let mut first_refusal: [Option<std::time::Instant>; 2] = [None, None];
    loop {
        // What:     `start.attempt()` is one try, and `Err(error)` keeps the system's answer to count and classify.
        // Why:      Every branch below needs the error, except the one that answers a started child.
        let error: Error = match start.attempt() {
            Ok(started) => {
                let mut report = report_of(&no_process, &file_busy);
                report.measure_the_waits(first_refusal);
                return (Ok(started), report);
            }
            Err(error) => error,
        };
        // What:     `let Some(cause) = cause_of(&error) else` leaves the loop with the error when this module
        //           does not retry that refusal (`else` is the branch a failed pattern match runs).
        // Why:      A refusal nobody retries is the caller's to explain, and no pause is owed to it.
        let Some(cause) = cause_of(&error) else {
            let mut report = report_of(&no_process, &file_busy);
            report.measure_the_waits(first_refusal);
            return (Err(error), report);
        };
        // What:     `chosen` is the place the cause this error belongs to is accounted in (a borrow, not a copy).
        // Why:      The pause and the tally are per cause, so the loop must write into the right one.
        let chosen: &mut Option<SpendingTerms> = match cause {
            RefusalCause::NoProcess => &mut no_process,
            RefusalCause::FileBusy => &mut file_busy,
        };
        // What:     `chosen.as_mut()` answers `Some(accounting)` for a retried cause and `None` for one
        //           the caller left out.
        // Why:      A cause the caller did not ask to retry gives up at once, with no pause and no count.
        let Some(accounting) = chosen.as_mut() else {
            let mut report = report_of(&no_process, &file_busy);
            report.measure_the_waits(first_refusal);
            return (Err(error), report);
        };
        // What:     `accounting.refused()` answers the pause owed after this refusal, or `None` when that pause
        //           does not fit in the budget.
        // Why:      `None` is the give-up, and the message for the cause follows.
        // What:     the place in `first_refusal` this cause's own first refusal is kept in,
        //           0 for a shortage of processes and 1 for a busy file.
        // Why:      The two causes are counted apart everywhere else, so their waits are too.
        // In TS you'd write (pseudocode):
        // ```ts
        // const slot = cause === RefusalCause::NoProcess ? 0 : 1;
        // ```
        let slot: usize = match cause {
            RefusalCause::NoProcess => 0,
            RefusalCause::FileBusy => 1,
        };
        if first_refusal[slot].is_none() {
            first_refusal[slot] = Some(std::time::Instant::now());
        }
        let Some(delay) = accounting.refused() else {
            let mut report = report_of(&no_process, &file_busy);
            report.measure_the_waits(first_refusal);
            return (Err(error), report);
        };
        // What:     The injected pause, then the next try.
        // Why:      A test records the pause instead of taking it, and the tool takes it for real.
        pause(delay);
    }
}

/// What:
/// The production entry of the shadow:
/// tries both causes again,
/// pausing for real.
/// Why:
/// The shadow starts the real `mpm` and waits for it,
/// so both refusals can reach a person as a failure the tool can avoid.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function retryRefusedStart<T>(start: () => T): [Result<T>, RetryReport] {
///   return retryRefusedStartWith({ noProcess: PROCESS_LIMIT_TERMS, fileBusy: BUSY_FILE_TERMS }, sleep, start);
/// }
/// ```
pub fn retry_refused_start<T>(start: &mut dyn StartAttempt<T>) -> (Result<T>, RetryReport) {
    return retry_refused_start_with(EVERY_CAUSE_RETRIED, &mut std::thread::sleep, start);
}

/// What:
/// The production entry of a launcher,
/// which replaces this process with the program it starts:
/// tries a start the kernel refused as busy again,
/// pauses for real,
/// and answers a start refused for lack of processes at once.
/// Why:
/// `exec` returns only when it failed,
/// so a launcher never learns that a later try worked and cannot say so;
/// a shortage of processes is not retried there because the released launcher did not,
/// and this change is about the busy file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function retryBusyRefusedStart<T>(start: () => T): [Result<T>, RetryReport] {
///   return retryRefusedStartWith({ fileBusy: BUSY_FILE_TERMS }, sleep, start);
/// }
/// ```
pub fn retry_busy_refused_start<T>(start: &mut dyn StartAttempt<T>) -> (Result<T>, RetryReport) {
    return retry_refused_start_with(ONLY_BUSY_FILE_RETRIED, &mut std::thread::sleep, start);
}

/// What:
/// The line a start that a later try started says about `cause`,
/// or nothing when the start was not refused for that cause.
/// Why:
/// A person who watched a command take a moment longer than usual learns why,
/// and the two figures are named for what they are:
/// the wait the retry measured from the first refusal,
/// and the pauses it asked for inside that wait,
/// which is the figure its budget holds and therefore a floor of the wait and not the wait.
/// Saying the sum of the pauses was "the waiting" claimed a measurement for a figure that was only the asking.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function retryLine(program: string, cause: RefusalCause, tally: RetryTally): string | undefined {
///   if (tally.refusals === 0) return undefined;
///   const why = cause === RefusalCause.NoProcess ? 'for lack of processes' : 'because a file it needs was open for writing by another process';
///   return `mpm-shadow: starting ${program} was refused ${tally.refusals} times ${why}; it started ${tally.waited} ms after the first refusal, of which ${tally.paused} ms were the pauses it asked for`;
/// }
/// ```
pub fn retry_line(
    program: &Path,
    cause: RefusalCause,
    tally: &RetryTally,
) -> Option<String> {
    if tally.refusals == 0 {
        return None;
    }
    // What:     `why` is the clause that names the cause in plain words.
    // Why:      Both lines have one shape, so a reader hears the cause change and nothing else.
    let why: &str = match cause {
        RefusalCause::NoProcess => "for lack of processes",
        RefusalCause::FileBusy => "because a file it needs was open for writing by another process",
    };
    return Some(format!(
        "mpm-shadow: starting {} was refused {} times {why}; it started {} ms after the first refusal, of which {} ms were the pauses it asked for",
        shown_in_a_sentence(program),
        tally.refusals,
        tally.waited.as_millis(),
        tally.paused.as_millis()
    ));
}

/// What:
/// One attempt to start a program,
/// which the retry repeats while a retried cause refuses it.
/// Why:
/// A struct implements it when the attempt needs state,
/// and any `FnMut() -> Result<T>` implements it as well.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type StartAttempt<T> = () => T;   // a function that throws when the start is refused
/// ```
pub trait StartAttempt<T> {
    /// Tries to start the program once.
    fn attempt(&mut self) -> Result<T>;
}

/// Lets a plain function or closure stand in for a start attempt.
impl<T, Attempt: FnMut() -> Result<T>> StartAttempt<T> for Attempt {
    /// Runs the function.
    fn attempt(&mut self) -> Result<T> {
        return self();
    }
}

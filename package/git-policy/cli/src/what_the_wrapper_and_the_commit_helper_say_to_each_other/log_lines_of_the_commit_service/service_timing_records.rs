//! What:
//!  What one request's timing is made of:
//!  when its connection was accepted and how long its request line took to arrive,
//!  the phases of its landing,
//!  how the reads a landing spent time on split,
//!  and everything the line for one answered request states.
//! Why:
//!   The figures are recorded by the landing and read by the line the service writes,
//!   so one file holds the shape both sides agree on.
//!  Every phase is a `Duration` of this process's own clock rather than a wall time,
//!  because a journal line states its own time separately (`service_timing_line_text.rs`)
//!  and a landing's phases must add up to what it measured.
//!  The line that writes these figures is `service_timing_answered_line.rs`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type LandTiming = { lockWait: number; objects: number; journal: number; refUpdate: number; indexUpdate: number; attempts: number; readsSplit: ReadSplit };
//! ```
/// Escaping of a name inside a JSON string.
use crate::waits_logs_names_and_checksums_used_everywhere::text_time_and_records_written_like_javascript::compact_json_records::quote;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_durable_syncs::SyncFigure;
use crate::waits_logs_names_and_checksums_used_everywhere::what_a_wait_for_the_index_lock_found_and_where_its_time_went::service_index_found::WaitNotes;
use crate::running_the_real_git_program::the_decisions_records_and_answer_of_one_git_step::transaction_step_durations::StepFigure;
use std::path::Path;
use std::time::{
    Duration,
    Instant,
};

/// One stretch of a preparation.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PreparePart {
    /// What the preparation was doing,
    /// as one of the names compiled into the wrapper.
    pub name: String,
    /// How long it did that without a Git child.
    pub took: Duration,
    /// How long the Git steps that began inside it ran,
    /// clipped to its end.
    pub children: Duration,
}

/// The stretches of one name added together,
/// with the number of times the name was marked and the time of their children,
/// in the order the names first appeared.
fn totals_of(parts: &[PreparePart]) -> Vec<(String, Duration, usize, Duration)> {
    let mut totals: Vec<(String, Duration, usize, Duration)> = Vec::new();
    for part in parts {
        let mut found: bool = false;
        for (name, sum, calls, children) in &mut totals {
            if *name != part.name {
                continue;
            }
            *sum += part.took;
            *calls += 1;
            *children += part.children;
            found = true;
            break;
        }
        if !found {
            totals.push((part.name.clone(), part.took, 1, part.children));
        }
    }
    return totals;
}

/// What:
///  The stretches as a JSON object,
/// `{"layout":{"ms":12,"calls":1,"childrenMs":0},...}`,
/// one member per name,
/// with the times of a name marked more than once added together.
/// Why:
///   A retry marks the same names again,
///  and a reading wants the whole of what the command spent in each.
///  `calls` says how many stretches a sum is made of,
///  so a name that was marked twice is not read as one long stretch.
///  `childrenMs` is what the Git steps that began inside those stretches took,
///  so a stretch whose child took all of it states the child's time beside its own rather than nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.stringify(Object.fromEntries(totals.map(([name, sum, calls, children]) => [name, { ms: sum, calls, childrenMs: children }])))
/// ```
pub fn prepare_parts_json(parts: &[PreparePart]) -> String {
    let mut members: Vec<String> = Vec::new();
    for (name, sum, calls, children) in totals_of(parts) {
        members.push(format!(
            "{}:{{\"ms\":{},\"calls\":{},\"childrenMs\":{}}}",
            quote(name.as_str()),
            sum.as_millis(),
            calls,
            children.as_millis()
        ));
    }
    return format!("{{{}}}", members.join(","));
}

/// The most programs one entry names.
/// A step runs Git and,
/// when the commit is signed,
/// one signing program,
/// so one or two names are the usual number;
/// the step runs with `core.hooksPath` at a directory that cannot exist and every commit event switched off
/// (`commit_preparation.rs`),
/// so no hook adds a name.
/// The list is bounded so a record never grows with the work,
/// and a step that starts more programs than this names the first ones only.
pub const MAX_BELOW_NAMES: usize = 8;

/// One program that ran below the step,
/// and how long the same process was seen.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SeenProgram {
    /// The kernel's name for it.
    pub name: String,
    /// The time it was seen below the step,
    /// measured at the notice's look interval,
    /// and only in the intervals in which the same process number and start time were there at both ends.
    /// Zero is a program the notice saw and could not credit with any interval.
    pub seen: Duration,
}

/// What the notice of one build of the scratch commit saw.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ScratchStepFacts {
    /// The ceiling the step ran under,
    /// and nothing when the commit may open the person's editor and has no ceiling.
    pub ceiling: Option<Duration>,
    /// Whether a notice thread ran to enforce the ceiling:
    /// false for a commit with an editor,
    /// and for one whose thread the system refused,
    /// which the wait that owns the step ends instead,
    /// and whose stop then says `true`.
    ///  A thread that ran but did not answer within the notice's bound is `true` with `looks` at zero,
    /// which no thread that ran can otherwise report:
    /// every one of them looks before it can end.
    pub armed: bool,
    /// How long the step had lasted when the notice ended it,
    /// and nothing when the step ended by itself.
    pub stopped_after: Option<Duration>,
    /// How long the step had lasted when its ceiling came for a step the kernel held in a disk wait,
    /// and nothing when no ceiling stood aside for it.
    ///  A step the kernel holds is slow and not stuck,
    ///  so its ceiling stands aside once and the step runs under `stall_ceiling` instead.
    pub held_after_ceiling: Option<Duration>,
    /// The bound the step ran under once its ceiling stood aside,
    /// either for a disk wait or for a step nothing could be learned about:
    /// `wait_ceilings::SCRATCH_COMMIT_STEP_STALL_CEILING`,
    /// and nothing when the ceiling never stood aside.
    /// A stand-aside with no `held_after_ceiling` beside it is one no look found a held process for.
    pub stall_ceiling: Option<Duration>,
    /// How long the notice's own join took after the step ended:
    /// its lines are written from its thread,
    /// so a writing that waits for its reader is this figure and not the step's.
    pub notice: Duration,
    /// How long the writer spent on the lines it finished.
    ///  A write still in progress when the commit ended is not in it,
    /// so this is a lower bound of the time a reader cost.
    pub wrote: Duration,
    /// How many lines were dropped because the writer still held the one before them,
    /// which is a reader that stopped taking them.
    pub lines_dropped: u32,
    /// How many looks the notice made for the step.
    pub looks: u32,
    /// How many of those found at least one process below the command.
    pub looks_found: u32,
    /// The programs other than Git seen below the step,
    /// in the order first seen.
    pub below: Vec<SeenProgram>,
    /// The processor time everything below the step had used at the last look.
    pub below_cpu: Duration,
    /// Whether the ceiling could not list the programs below the step when it ended it,
    /// so one of them may still be running.
    pub below_unlisted: bool,
    /// How many programs below the step were not ended:
    /// one the kernel refused a descriptor for,
    /// or one it refused the signal to.
    /// Such a program may still be running,
    /// which the stop's words say (round six of the review).
    pub below_unended: u32,
    /// How many looks could not be made at all,
    /// because `/proc` could not be read
    /// (a descriptor or memory limit,
    /// a `/proc` that is not there).
    pub blind_looks: u32,
    /// How many looks found a process below the step in uninterruptible sleep.
    pub blocked_looks: u32,
}

impl ScratchStepFacts {
    /// What:
    ///  The facts of a step whose ceiling no thread enforced.
    /// Why:
    ///   A commit that may open an editor keeps no ceiling;
    /// one whose thread could not be started keeps a ceiling that the wait owning the step enforces,
    /// and the stop it makes says so.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const unarmed = (ceiling?: number): ScratchStepFacts => ({ ceiling, armed: false, stoppedAfter: undefined, notice: 0, wrote: 0, looks: 0, looksFound: 0, below: [], belowCpu: 0, blockedLooks: 0 });
    /// ```
    pub fn unarmed(ceiling: Option<Duration>) -> Self {
        return Self {
            ceiling,
            armed: false,
            stopped_after: None,
            held_after_ceiling: None,
            stall_ceiling: None,
            notice: Duration::ZERO,
            wrote: Duration::ZERO,
            lines_dropped: 0,
            looks: 0,
            looks_found: 0,
            below: Vec::new(),
            below_cpu: Duration::ZERO,
            below_unlisted: false,
            below_unended: 0,
            blind_looks: 0,
            blocked_looks: 0,
        };
    }

    /// What:
    ///  Keep the time one program was seen below the step,
    /// adding to a name already there.
    /// Why:
    ///   The notice credits each look's interval to every program it saw at both ends of it,
    /// so one program that runs and ends and starts again is one entry.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const entry = facts.below.find((b) => b.name === name); if (entry) entry.seen += interval; else if (facts.below.length < MAX) facts.below.push({ name, seen: interval });
    /// ```
    pub fn credit(
        &mut self,
        name: &str,
        interval: Duration,
    ) {
        for program in &mut self.below {
            if program.name == name {
                program.seen = program.seen.saturating_add(interval);
                return;
            }
        }
        if self.below.len() >= MAX_BELOW_NAMES {
            return;
        }
        self.below.push(SeenProgram {
            name: name.to_string(),
            seen: interval,
        });
    }
}

/// One figure as the record states it:
/// a number of milliseconds,
/// or `null`.
fn millis(word: Option<Duration>) -> String {
    return match word {
        Some(span) => span.as_millis().to_string(),
        None => String::from("null"),
    };
}

/// What:
///  One program below the step as a JSON object:
/// `{"name":"ssh-keygen","seenMs":1200}`.
/// Why:
///   `scratch_steps_json` joins them into the entry's list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.stringify({ name, seenMs: seen })
/// ```
fn seen_json(program: &SeenProgram) -> String {
    return format!(
        "{{\"name\":{},\"seenMs\":{}}}",
        quote(program.name.as_str()),
        program.seen.as_millis()
    );
}

/// What:
///  One build's facts as a JSON object.
/// Why:
///   The client's timing record carries one entry per build under `scratchSteps`,
/// and an entry says of every figure what it is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.stringify({ ceilingMs, armed, stoppedAfterMs, heldAfterCeilingMs, stallCeilingMs, noticeMs, wroteMs, linesDropped, looks, looksFound, below, belowCpuMs, belowUnlisted, belowUnended, blindLooks, blockedLooks })
/// ```
fn facts_json(facts: &ScratchStepFacts) -> String {
    let names: Vec<String> = facts.below.iter().map(seen_json).collect();
    return format!(
        "{{\"ceilingMs\":{},\"armed\":{},\"stoppedAfterMs\":{},\"heldAfterCeilingMs\":{},\"stallCeilingMs\":{},\"noticeMs\":{},\"wroteMs\":{},\"linesDropped\":{},\"looks\":{},\"looksFound\":{},\"below\":[{}],\"belowCpuMs\":{},\"belowUnlisted\":{},\"belowUnended\":{},\"blindLooks\":{},\"blockedLooks\":{}}}",
        millis(facts.ceiling),
        facts.armed,
        millis(facts.stopped_after),
        millis(facts.held_after_ceiling),
        millis(facts.stall_ceiling),
        facts.notice.as_millis(),
        facts.wrote.as_millis(),
        facts.lines_dropped,
        facts.looks,
        facts.looks_found,
        names.join(","),
        facts.below_cpu.as_millis(),
        facts.below_unlisted,
        facts.below_unended,
        facts.blind_looks,
        facts.blocked_looks,
    );
}

/// What:
///  The entries as a JSON array,
/// in the order given.
/// Why:
///   The record carries it under `scratchSteps`,
/// which is empty for a commit that ran no scratch `git commit`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.stringify(entries)
/// ```
pub fn scratch_steps_json(entries: &[ScratchStepFacts]) -> String {
    let members: Vec<String> = entries.iter().map(facts_json).collect();
    return format!("[{}]", members.join(","));
}

/// The word written for a release a service did not announce (the services of the earliest releases sent no release).
pub const UNANNOUNCED: &str = "unannounced";

/// What:
///  What the client did to reach a service that speaks its protocol and was started from its release.
/// Why:
///   The 17-second commit began with a service of another release being asked to retire;
/// the tries,
/// the wait for a start,
/// the retires sent and the releases that answered tell that apart from a slow landing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ReachTrace = { tries: number; refused: number; startWaited: number; retiresSent: number; releasesSeen: string[]; answeredBy?: string };
/// ```
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct ReachTrace {
    /// Connection attempts made,
    /// each one a `connect` call.
    pub tries: usize,
    /// Attempts that found nothing listening or no greeting,
    /// which is the service being started by the manager.
    pub refused: usize,
    /// Time from the first attempt of a reach to the greeting,
    /// summed over the reaches that needed more than one attempt.
    pub start_waited: Duration,
    /// Retire messages sent to services of another release.
    pub retires_sent: usize,
    /// The release of every greeting,
    /// in the order received,
    /// without repeats.
    pub releases_seen: Vec<String>,
    /// The release of the service that finally took the request.
    pub answered_by: Option<String>,
    /// Time spent reaching,
    /// retire rounds included.
    pub elapsed: Duration,
}

impl ReachTrace {
    /// Notes the release a greeting named.
    pub fn saw_release(
        &mut self,
        release: Option<&str>,
    ) {
        let word: String = release.unwrap_or(UNANNOUNCED).to_string();
        if !self.releases_seen.contains(&word) {
            self.releases_seen.push(word);
        }
    }
}
/// When a connection was accepted and how long its request line took to arrive.
#[derive(Clone, Copy, Debug)]
pub struct Arrival {
    /// The moment the connection was accepted.
    pub accepted: Instant,
    /// Time from the acceptance to the whole request line being read;
    /// a client that is slow to send shows up here and not as a wait in the queue.
    pub read: Duration,
}

/// What:
///  The phases of one landing the service itself spent time in,
/// summed over the attempts a moving branch made it repeat.
/// Why:
///   The wait for another program's hold on the index,
/// the objects,
/// the journal write,
/// the branch move and the index update are the stretches a slow landing can lose time in;
/// whatever else a landing did is reported as the reads that remain.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type LandTiming = { lockWait: number; lockHolder?: string; objects: number; journal: number; refUpdate: number; indexUpdate: number; attempts: number };
/// ```
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct LandTiming {
    /// Time to take the index lock,
    /// which is the whole wait for a foreign holder.
    pub lock_wait: Duration,
    /// The holder the evidence named while the lock was waited for,
    /// when it named one.
    pub lock_holder: Option<String>,
    /// What the acquisition noted about its wait:
    /// what the first and the last look at the held lock found,
    /// how many looks there were,
    /// and how the time split between flushing the marker and waiting for the holder.
    pub lock_notes: WaitNotes,
    /// Time to make the commits:
    /// one import for the batch,
    /// or the checks of a commit Git built.
    pub objects: Duration,
    /// Time to write the intent to the journal.
    pub journal: Duration,
    /// Time of the compare-and-swap that moves the branch.
    pub ref_update: Duration,
    /// Time to remove the conclusion state and to build and install the new index.
    pub index_update: Duration,
    /// The parts of the index update,
    /// and the stat refresh made for it before the lock was taken.
    pub(crate) index: IndexSplit,
    /// How long the index lock was held,
    /// from its placement to its release:
    /// the branch move and the index build.
    /// Not a phase of its own (it overlaps `ref_update` and `index_update`),
    /// so it is not part of what `reads` subtracts.
    pub hold: Duration,
    /// Passes over the batch:
    /// one,
    /// and one more each time the branch moved under it.
    pub attempts: usize,
    /// Which of the residual reads spent the time,
    /// named one by one;
    /// their sum is never more than `reads`.
    pub reads_split: ReadSplit,
    /// Every sync this landing made or handed to the background,
    /// in the order it asked for them.
    pub syncs: Vec<SyncFigure>,
}

impl LandTiming {
    /// What `landing` spent outside the named phases:
    /// the branch reads,
    /// the comparisons with the branch,
    /// the check for removed content,
    /// and the rest of what `reads_split` names one by one.
    pub fn reads(
        &self,
        landing: Duration,
    ) -> Duration {
        return landing.saturating_sub(
            self.lock_wait
                + self.objects
                + self.journal
                + self.ref_update
                + self.index_update
                + self.index.before_lock,
        );
    }
}

/// What:
///  How an index update splits,
///  one named part each,
///  and the refresh made for it before the lock was taken.
/// Why:
///   `index_update` was one number,
///  and a landing that held the lock for 22 seconds there could not say what it did.
///  Every part but `before_lock` is a part of `index_update`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type IndexSplit = { beforeLock: number; cleanup: number; copy: number; reset: number; stat: number; carry: number; install: number; owed: number };
/// ```
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(crate) struct IndexSplit {
    /// Refreshing stat data on a copy of the index,
    /// before the lock is taken,
    /// so no other commit waits for it.
    pub(crate) before_lock: Duration,
    /// Removing the conclusion state a merge,
    /// a cherry-pick or a revert left.
    pub(crate) cleanup: Duration,
    /// Copying the live index.
    pub(crate) copy: Duration,
    /// Writing the commit's paths into the copy,
    /// in this process or through Git,
    /// with the stat data learned before the lock.
    pub(crate) reset: Duration,
    /// Having Git record stat data where this process could not write the copy.
    pub(crate) stat: Duration,
    /// Carrying the staged entries of an autostash into the copy.
    pub(crate) carry: Duration,
    /// Installing the copy as the live index and recording that it was.
    pub(crate) install: Duration,
    /// Removing the record of the index update the batch owed.
    pub(crate) owed: Duration,
}

impl IndexSplit {
    /// Each part under the name the service's line and the timing record give it,
    /// in the order the parts run.
    pub(crate) fn named(&self) -> [(&'static str, Duration); 8] {
        return [
            ("beforeLock", self.before_lock),
            ("cleanup", self.cleanup),
            ("copy", self.copy),
            ("reset", self.reset),
            ("stat", self.stat),
            ("carry", self.carry),
            ("install", self.install),
            ("owed", self.owed),
        ];
    }
}

/// What:
///  How the residual reads of a landing split,
///  one named stretch each.
/// Why:
///   `reads` was one number for the branch reads,
///  the comparisons with the branch,
///  the check for removed content,
///  the index witness,
///  the conclusion copy,
///  the records a batch owes and the head question under the lock;
///  a landing that spent a second there could not say which one did.
///  Every named stretch is a part of what `reads` subtracts,
///  so the sum of them never exceeds it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ReadSplit = { config: number; branch: number; parents: number; changed: number; content: number; witness: number; conclusion: number; owed: number; follow: number };
/// ```
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct ReadSplit {
    /// Reading the configuration snapshot and deciding whether the history is plain,
    /// once for the batch,
    /// before it starts.
    pub config: Duration,
    /// Reading the branch's commit and asking whether the worktree still has it checked out,
    /// before the index lock is asked for.
    pub branch: Duration,
    /// Listing the parents of the commit an amend replaces.
    pub parents: Duration,
    /// Comparing the requests with the branch since their base,
    /// one listing per distinct base.
    pub changed: Duration,
    /// Looking for the content of the batch in the object store before anything is imported.
    pub content: Duration,
    /// Recording the index file the landing saw.
    pub witness: Duration,
    /// Keeping the copy of the conclusion state a cleanup removes.
    pub conclusion: Duration,
    /// Taking the index update and the held push a batch owes before its branch moves.
    pub owed: Duration,
    /// Reading the worktree's head again after the branch moved.
    pub follow: Duration,
}

impl ReadSplit {
    /// Every named read added together.
    pub fn total(&self) -> Duration {
        return self.config
            + self.branch
            + self.parents
            + self.changed
            + self.content
            + self.witness
            + self.conclusion
            + self.owed
            + self.follow;
    }
}

/// Everything the line for one answered request states.
pub struct Answered<'record> {
    /// The request's identity.
    pub request: &'record str,
    /// The reference the request names.
    pub reference: &'record str,
    /// What became of it:
    /// a word such as `landed`,
    /// `already`,
    /// `retry-prepare`,
    /// `branch-moved` or `failed:<code>`.
    pub outcome: &'record str,
    /// The batch number,
    /// shared by every request landed together.
    pub batch: u64,
    /// The worktree root the batch landed in,
    /// which the line names:
    /// one journal covers every worktree of the machine.
    pub repository: &'record Path,
    /// How many requests the batch of this branch held.
    pub size: usize,
    /// This request's place among them,
    /// from one.
    pub position: usize,
    /// How many other commits were still waiting for their answer when this landing finished,
    /// which is how many commits queued behind it.
    pub queued_behind: usize,
    /// How the connection and its request line arrived.
    pub arrival: Arrival,
    /// Time from the request being read to its batch starting to land.
    pub queued: Duration,
    /// Time to settle the batches a killed service left open,
    /// which runs before each batch.
    pub settle: Duration,
    /// The phases of the landing.
    pub landing: &'record LandTiming,
    /// Time the landing took,
    /// from its start to its return.
    pub land_total: Duration,
    /// Time from the landing's end to this request being answered.
    pub answer: Duration,
    /// Time from the acceptance of the connection to the answer.
    pub total: Duration,
    /// The longest quiet gap of every Git step and tool the service ran since the previous answered line,
    /// by step name,
    /// taken from the ledger (`quiet_ledger.rs`).
    /// The landings of one service share the ledger,
    /// so the first answer of a batch holds what the batch's steps showed and the others of that batch hold nothing.
    pub quiet: &'record [(String, Duration)],
    /// Every Git step the service started since the previous answered line,
    /// as program and subcommand with the offset from the
    ///  connection's acceptance and the duration (`transaction_step_durations.rs`).
    /// Taken like `quiet`:
    /// the first answer of a batch holds the batch's steps.
    pub steps: &'record [StepFigure],
    /// How many steps came after the list reached its bound.
    pub steps_dropped: usize,
}

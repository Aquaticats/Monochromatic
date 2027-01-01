//! What:
//!  The signal stage:
//!  `SIGTERM` to every blocker,
//!  a wait for it to leave,
//!  then `SIGKILL` to the survivors,
//!  with the caller's own liveness checked before the kill.
//! Why:
//!  The owner chose "ask,
//!  wait,
//!  then kill",
//!  and the design places the wait in the signal stage,
//!  after every namespace's structural stage and before every unmount,
//!  sending each signal through the descriptor its pin was made with
//!  (`doc/decision/cli-git-zfs-forced-removal-authority-and-reach.md`,
//!  "The signal";
//!  `doc/planning/cli-git-zfs-forced-removal-holders-ended-and-caller-spared-design.md`,
//!  "The signal").
//!  Two rules are why this is code and not prose:
//!  a signal travels through a descriptor opened while the number still named the process,
//!  so a reused number cannot receive it,
//!  and a wrapper that died during the wait sends no `SIGKILL` at all,
//!  which the act files as `caller-gone`.
//!  The wait's length is the window the constants give,
//!  and a control hands a short window of its own,
//!  because a control must not spend the shipped wait.
//!  One request drives the stage for every kind the table ends this way,
//!  and the two kinds only another account's privilege reaches,
//!  a task of another account and a task of a unit,
//!  are what it carries:
//!  the request names each holder by its number,
//!  its start time and its kind,
//!  the pin is taken before any signal,
//!  and the authority is the pinned requester's,
//!  read before every signal and after the wait.
//!  and a two-force removal reaches it:
//!  the act's own caller asks the request for every holder the table ends by ending its blockers,
//!  so this stage's endings are a command's and a control's alike.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const endings = endTheBlockers(blockers, window, wait, () => callerStillLives());
//! endings.killed; endings.callerGone;
//! ```

use monochromatic_starting_and_watching_programs::watching_a_started_program_until_it_stops_making_progress::member_signalled_through_its_pidfd::{
    Delivered,
    Pinned,
    PinnedMember,
};
use monochromatic_starting_and_watching_programs::the_process_tree_the_device_and_inode_of_an_open_file_and_the_sockets::process_tree::{
    TreeMember,
    member_of,
};
use super::forced_arm_numbers::TimeoutWindow;
use super::holder_endings::{ending_of, ends_blockers};
use super::caller_chain_walk::{CallerStillLives, TheRequesterAlive};
use super::holder_preflight::AHolderProvedEndable;
use super::process_session_record::{ReadOutcome, read_process_record};

/// What:
///  How many holders one act ends,
///  which is one number for four counts:
///  the list the signal stage is handed,
///  the holders one request names,
///  the processes one namespace holds,
///  and the tasks a stopped unit's fallback ends.
/// Why:
///  One number makes one answer to a person whatever step found the list too long,
///  and every one of the four refuses the whole list rather than serving a prefix of it.
///  Two of the four are the holder scan's own reach:
///  a scan lists at most `the_parts_that_run_as_root_and_the_scans_they_make::scanning_for_holders_and_reading_the_answer_back::holder_scan::MAXIMUM_DETAIL_LINES` findings,
///  which is 1,024,
///  adopted with the project's veto open,
///  where a guest's results held at most four findings
///  (`package/git-policy/cli/doc/holder-scan-across-mount-namespaces-2026-11-22.md`,
///  the section on the bounds the scan ships).
///  The other two are the host's own state:
///  a namespace's processes were read on this workstation on 2026-11-30,
///  when this command's own namespace held 3,811 threads and a few hundred processes,
///  and again on 2026-12-01,
///  when the fullest of its four namespaces held 756 processes and 5,559 threads,
///  which is 0.74 of this number.
///  A stopped unit's tasks are that manager's processes,
///  and nothing measured them.
///  No measurement of how many holders one removal names exists,
///  and each holder namespace's weighing can name one holder per process it holds,
///  so two fully held namespaces can name more than this number and the request is then
///  refused whole with nothing sent.
///  Its size is the scan's adopted bound and not a workload's,
///  so moving it is the owner's choice.
pub const MOST_BLOCKERS_ONE_ACT_HOLDS: usize = 1024;

/// The signals the stage sends,
/// named rather than numbered so a reader does not have to know the numbers.
pub const ASK: i32 = 15;

/// The kill the stage sends to a survivor.
pub const KILL: i32 = 9;

/// What:
///  One task the act means to end:
///  its number and the start time that proves later that the number still names it.
/// Why:
///  A number alone is a number another process can take,
///  so the pair is what a pin proves before any signal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Blocker = { pid: number; started: number };
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Blocker {
    /// The task's number.
    pub pid: i32,
    /// The start time the kernel recorded for it,
    /// in clock ticks since boot.
    pub started: u64,
}

impl Blocker {
    /// A blocker from one member the crate's own tree read answered.
    pub fn from_member(member: &TreeMember) -> Blocker {
        return Blocker {
            pid: member.pid,
            started: member.started,
        };
    }

    /// What:
    ///  A blocker read from `/proc` now,
    ///  which is what a control and the handler's own scan-to-act hand-over do.
    /// Why:
    ///  The pair must come from one read of one record,
    ///  because two reads could describe two processes.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const blocker = Blocker.read(pid);   // undefined when the task has gone
    /// ```
    pub fn read(pid: i32) -> Option<Blocker> {
        let member: TreeMember = member_of(pid)?;
        return Some(Blocker {
            pid: member.pid,
            started: member.started,
        });
    }
}

/// What:
///  What became of one blocker.
/// Why:
///  "exited after `SIGTERM`" and "was killed" are two different words,
///  in the `blocker-ended` line and in the report,
///  and a blocker that went before the stage touched it costs nothing,
///  and is its own answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type EndResult = 'exited-after-ask' | 'killed' | 'gone' | 'unproven' | 'survived';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum EndResult {
    /// It left after `SIGTERM`,
    /// and no `SIGKILL` was sent.
    ExitedAfterTheAsk,
    /// It ignored `SIGTERM` and the kill was sent,
    /// and the kill was observed to end it.
    Killed,
    /// It ignored `SIGTERM`,
    /// the kill was sent,
    /// and it was still there when the stage's own wait ended.
    Survived,
    /// No process had its number when the stage pinned it.
    Gone,
    /// The stage could not prove it,
    /// so nothing was sent and nothing is concluded.
    Unproven,
}

impl EndResult {
    /// What:
    ///  The word a `blocker-ended` line carries for what became of one blocker.
    /// Why:
    ///  The record of who a removal ended is the lines the act's report prints,
    ///  so each answer needs one stable spelling a reader can search for.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const word = result; // 'exited-after-the-ask'
    /// ```
    pub fn word(self) -> &'static str {
        return match self {
            EndResult::ExitedAfterTheAsk => "exited-after-the-ask",
            EndResult::Killed => "killed",
            EndResult::Survived => "survived",
            EndResult::Gone => "gone",
            EndResult::Unproven => "unproven",
        };
    }
}

/// What:
///  What the stage came to.
/// Why:
///  A wrapper that died during the wait stops the stage with no `SIGKILL`,
///  and the receipt says so with its own word,
///  so the report has to keep the two apart from a stage that finished.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SignalStage = { endings: [Blocker, EndResult][]; callerGone: boolean };
/// ```
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct SignalStage {
    /// Each blocker and what became of it,
    /// in the order the stage was handed them.
    pub endings: Vec<(Blocker, EndResult)>,
    /// Whether the caller stopped during the wait,
    /// which is what makes the act file `caller-gone`.
    pub caller_gone: bool,
}

impl SignalStage {
    /// How many blockers were killed rather than asked out.
    pub fn killed(&self) -> usize {
        let mut total: usize = 0;
        for (_blocker, result) in &self.endings {
            if *result == EndResult::Killed {
                total += 1;
            }
        }
        return total;
    }

    /// How many could not be proven,
    /// which every caller reads as a blocker still there.
    pub fn unproven(&self) -> usize {
        let mut total: usize = 0;
        for (_blocker, result) in &self.endings {
            if *result == EndResult::Unproven {
                total += 1;
            }
        }
        return total;
    }
}

/// What:
///  End every blocker over one checked caller-liveness value.
/// Why:
///  The validated order lives here once,
///  and the public entry wraps a closure caller in one value.
pub(super) fn end_the_blockers_checked<Wait, CallerAlive>(
    blockers: &[Blocker],
    window: TimeoutWindow,
    mut wait: Wait,
    caller_alive: CallerAlive,
) -> SignalStage
where
    Wait: FnMut(std::time::Duration),
    CallerAlive: CallerStillLives,
{
    let mut stage: SignalStage = SignalStage::default();
    let kept: &[Blocker] = if blockers.len() > MOST_BLOCKERS_ONE_ACT_HOLDS {
        // A list this long was never one scan's answer, so the stage is refused whole rather than cut to a prefix that
        // would leave the rest unmentioned; the caller reports the refusal.
        return stage;
    } else {
        blockers
    };
    let mut pins: Vec<(Blocker, PinnedMember)> = Vec::new();
    for blocker in kept {
        if !caller_alive.still_lives() {
            // The authority lasts only while the command that asked lives, so not one more signal is sent.
            stage.endings.push((*blocker, EndResult::Unproven));
            stage.caller_gone = true;
            return stage;
        }
        let member: TreeMember = TreeMember {
            pid: blocker.pid,
            started: blocker.started,
        };
        match PinnedMember::open(&member) {
            Pinned::Held(pin) => match pin.signal(ASK) {
                Delivered::Sent => pins.push((*blocker, pin)),
                Delivered::Gone => {
                    stage.endings.push((*blocker, EndResult::Gone));
                }
                Delivered::Unproven => {
                    stage.endings.push((*blocker, EndResult::Unproven));
                }
            },
            Pinned::Gone => {
                stage.endings.push((*blocker, EndResult::Gone));
            }
            Pinned::Unproven => {
                stage.endings.push((*blocker, EndResult::Unproven));
            }
        }
    }
    wait(window.termination());
    if !caller_alive.still_lives() {
        // A wrapper that ended during the wait sends no kill at all; every pin is dropped with its descriptor.
        for (blocker, _pin) in pins {
            stage.endings.push((blocker, EndResult::Unproven));
        }
        stage.caller_gone = true;
        return stage;
    }
    let mut survivors: Vec<(Blocker, PinnedMember)> = Vec::new();
    for (blocker, pin) in pins {
        if pin.has_ended() {
            stage.endings.push((blocker, EndResult::ExitedAfterTheAsk));
        } else {
            survivors.push((blocker, pin));
        }
    }
    if survivors.is_empty() {
        return stage;
    }
    let mut killed: Vec<(Blocker, PinnedMember)> = Vec::new();
    for (blocker, pin) in survivors {
        if !caller_alive.still_lives() {
            stage.endings.push((blocker, EndResult::Unproven));
            stage.caller_gone = true;
            continue;
        }
        match pin.signal(KILL) {
            Delivered::Sent => killed.push((blocker, pin)),
            Delivered::Gone => {
                stage.endings.push((blocker, EndResult::ExitedAfterTheAsk));
            }
            Delivered::Unproven => {
                stage.endings.push((blocker, EndResult::Unproven));
            }
        }
    }
    wait(window.termination());
    for (blocker, pin) in killed {
        // A kill is recorded once the same descriptor shows it took effect; one still there is reported as survived.
        if pin.has_ended() {
            stage.endings.push((blocker, EndResult::Killed));
        } else {
            stage.endings.push((blocker, EndResult::Survived));
        }
    }
    return stage;
}

/// What:
///  End every blocker outside the protected set,
///  by the order the owner chose.
/// Why:
///  Every blocker is asked first and only the survivors are killed,
///  the caller's liveness is read after the wait and before the kill,
///  a blocker that went during the wait costs no signal,
///  and a blocker whose proof failed is reported and never signalled,
///  because a signal by number after a proof is still a signal to a number.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const blocker of blockers) pin(blocker)?.signal('TERM');
/// wait(window.termination());
/// if (!callerAlive()) return { callerGone: true };
/// for (const survivor of survivors) survivor.signal('KILL');
/// wait(window.termination());
/// ```
pub fn end_the_blockers<Wait, CallerAlive>(
    blockers: &[Blocker],
    window: TimeoutWindow,
    wait: Wait,
    caller_alive: CallerAlive,
) -> SignalStage
where
    Wait: FnMut(std::time::Duration),
    CallerAlive: Fn() -> bool,
{
    return end_the_blockers_checked(blockers, window, wait, caller_alive);
}

/// What:
///  One request a two-force removal makes of the signal stage:
///  the process that asked,
///  and the holders it asks to be ended,
///  each named by its number,
///  its start time and its kind.
/// Why:
///  One mechanism serves every kind the table ends by ending its blockers,
///  and three kinds take it:
///  a task of another account,
///  a task of a unit,
///  and every task of a mount namespace the kernel locked,
///  whose ending frees the copy no unmount reaches.
///  The requester is a number and a start time rather than a flag,
///  because the decision of 2026-11-22 keeps the authority only while the command that asked lives,
///  (`doc/decision/cli-git-zfs-forced-removal-authority-and-reach.md`,
///  "How long a forced request's authority lasts"),
///  and a pin is the one read that proves a number still names that process.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TheRequestThatEndsHolders = { requester: Blocker; holders: AHolderProvedEndable[] };
/// ```
pub struct TheRequestThatEndsHolders<'a> {
    /// The process that asked,
    /// with the start time that proves its number later.
    pub requester: Blocker,
    /// The holders the request names,
    /// each with the kind it was named by and the start time its record proved.
    pub holders: &'a [AHolderProvedEndable],
}

/// What:
///  Why the stage served no part of a request:
///  the sentence the act files and a person reads.
/// Why:
///  A request the stage may not serve is one where sending any signal would be an ending,
///  the table or the scan's bound or the request's own authority does not cover,
///  so nothing is sent and the whole request is refused whole,
///  rather than served in part.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class TheRequestThisCannotServe { constructor(readonly said: string) {} }
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TheRequestThisCannotServe {
    /// What the stage found and what it did instead.
    pub said: String,
}

/// What:
///  End every holder one request names,
///  by the one mechanism both kinds take:
///  the request,
///  the pin,
///  `SIGTERM`,
///  the wait,
///  and `SIGKILL` to a survivor.
/// Why:
///  The pin is the whole of it.
///  `pidfd_open(2)` makes a file descriptor that "refers to the task referenced by pid",
///  and `pidfd_send_signal(2)` sends the signal through that descriptor,
///  which its NOTES call "a stable reference to a specific process".
///  `kill(2)` names a number instead,
///  and a number is one "that may have been recycled for another process".
///  The same page answers `ESRCH` where "the target process" is one that "does not exist",
///  because it "has terminated and been waited on".
///  The number and its start time are proved either side of the open,
///  which is `PinnedMember::open`,
///  and the start time is the kernel's own field 22 of `/proc/<pid>/stat`,
///  whose page `proc_pid_stat(5)` calls it "the time the process started after system boot",
///  "expressed in clock ticks",
///  so a number the kernel gave to another process is never signalled.
///  The stage's own evidence is the pin's,
///  because a descriptor answers that a task ended without a signal,
///  which `pidfd_open(2)` words as "readable" when the task becomes a zombie,
///  and a "hangup event" once it is reaped,
///  and it reaches the process it was made for and no other.
///  A kind the table does not end by ending its blockers refuses the whole request here,
///  because a request naming one is a request this stage may not serve:
///  a locked namespace whose tasks are a service unit of this account's own manager takes that manager's stop,
///  a taskless namespace sends no signal and is entered instead,
///  and a refusal ends nothing.
///  The authority is the requester's,
///  read before every signal and after the wait,
///  so a request whose process has gone ends nothing.
///
/// # Throws
/// A holder past the scan's bound,
/// a kind the table does not end by ending its blockers,
/// or a requester the kernel refuses a descriptor for,
/// each carried as the sentence a person reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// endTheHoldersTheRequestNames({ requester, holders }, window, sleep); // { endings, callerGone }
/// ```
pub fn end_the_holders_the_request_names<Wait>(
    request: &TheRequestThatEndsHolders<'_>,
    window: TimeoutWindow,
    wait: Wait,
) -> Result<SignalStage, TheRequestThisCannotServe>
where
    Wait: FnMut(std::time::Duration),
{
    if request.holders.len() > MOST_BLOCKERS_ONE_ACT_HOLDS {
        // A request past the bound is one scan never answered, so the stage refuses it whole rather than cutting it to a
        // prefix the report would leave the rest of unmentioned.
        return Err(TheRequestThisCannotServe {
            said: format!(
                "the removal asked the signal stage to end {} holders, and one act holds at most {MOST_BLOCKERS_ONE_ACT_HOLDS}: nothing was sent to any of them and nothing is concluded",
                request.holders.len()
            ),
        });
    }
    let mut blockers: Vec<Blocker> = Vec::with_capacity(request.holders.len());
    for holder in request.holders {
        let row = match ending_of(holder.kind) {
            Ok(row) => row,
            Err(missing) => {
                return Err(TheRequestThisCannotServe {
                    said: missing.to_string(),
                });
            }
        };
        if !ends_blockers(row.ending) {
            // What: a kind the table ends some other way refuses the whole request.
            // Why: a locked namespace's own unit takes that manager's stop, a taskless namespace has no task to signal,
            //  and a request that named one would send a signal the table gives that kind no ending for.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (!endsBlockers(row.ending)) throw new TheRequestThisCannotServe(...);
            // ```
            return Err(TheRequestThisCannotServe {
                said: format!(
                    "the removal asked the signal stage to end a holder of kind {}, and the table gives that kind the ending {}, which is not the blockers' end: nothing was sent to any holder of the request",
                    holder.kind.word(),
                    row.ending.word()
                ),
            });
        }
        blockers.push(Blocker {
            pid: holder.pid,
            started: holder.started,
        });
    }
    let who: TreeMember = TreeMember {
        pid: request.requester.pid,
        started: request.requester.started,
    };
    let requester: PinnedMember = match PinnedMember::open(&who) {
        Pinned::Held(pin) => pin,
        // What: a number no task has is a proof the command that asked has gone, so every holder is left unmentioned by
        //       the report's endings and the act files the request as one whose caller went.
        // Why:  the authority lasts only while that command lives, and a proof of absence is not an unproven read.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (pinned === 'gone') return { endings: holders.map(() => ['unproven']), callerGone: true };
        // ```
        Pinned::Gone => {
            let mut stage: SignalStage = SignalStage::default();
            for blocker in blockers {
                stage.endings.push((blocker, EndResult::Unproven));
            }
            stage.caller_gone = true;
            return Ok(stage);
        }
        Pinned::Unproven => {
            return Err(TheRequestThisCannotServe {
                said: format!(
                    "the removal's own process {} could not be pinned, so nothing was sent: a request ends a holder only while the process that asked can be proved to live",
                    request.requester.pid
                ),
            });
        }
    };
    return Ok(end_the_blockers_checked(
        blockers.as_slice(),
        window,
        wait,
        TheRequesterAlive {
            requester: &requester,
        },
    ));
}

/// What:
///  The blockers one process record names as a path holder,
///  when the record's state says it is an ordinary task.
/// Why:
///  A task in `Z`,
///  `X`,
///  `D` or with a number the kernel holds as a thread is not a task this stage can end:
///  a zombie holds nothing,
///  and an uninterruptible task is reported rather than waited on forever.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const endable = state !== 'Z' && state !== 'X' && state !== 'D';
/// ```
pub fn endable_from(state: char) -> bool {
    return !matches!(state, 'Z' | 'X' | 'D');
}

/// What:
///  One record the endability read names,
///  with the answer this build gives before any signal.
/// Why:
///  The preflight refuses an unendable holder before anything is ended,
///  and this read is where "cannot be ended" is decided.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const read = endabilityOf(pid);   // { blocker } or { unendable }
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Endability {
    /// The task can be pinned and signalled.
    Endable(Blocker),
    /// It cannot,
    /// with the reason the refusal prints.
    Unendable(String),
    /// Its number names no task any more,
    /// which is not an unendable holder.
    Gone,
}

/// What:
///  Read one holder's endability from a `/proc` root,
///  in one record.
/// Why:
///  The state and the number's birth identity must come from the same read,
///  or a number that passed to another process between two reads would be ended as the holder;
///  and a read this act may not make is not a task that has gone
///  (`read_process_record` keeps the two apart).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const read = endabilityOf(procRoot, pid);
/// ```
pub fn endability_of(
    proc_root: &std::path::Path,
    pid: i32,
) -> Endability {
    return match read_process_record(proc_root, pid) {
        ReadOutcome::Found(record) if !endable_from(record.state) => {
            Endability::Unendable(format!(
                "task {pid} is in state `{}`, which this act does not end",
                record.state
            ))
        }
        ReadOutcome::Found(record) => Endability::Endable(Blocker {
            pid: record.pid,
            started: record.started,
        }),
        ReadOutcome::Gone => Endability::Gone,
        ReadOutcome::Blind {
            errno,
            ..
        } => Endability::Unendable(format!(
            "the record of task {pid} was refused with errno {errno}"
        )),
    };
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "blocker_end_tests.rs"]
mod tests;

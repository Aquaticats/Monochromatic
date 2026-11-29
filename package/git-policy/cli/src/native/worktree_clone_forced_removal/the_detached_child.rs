//! What:
//!  The child that takes a forced act out of the session of the command that asked for it:
//!  the one line it and its parent speak through a pipe,
//!  the fork,
//!  the session it starts,
//!  the directory outside the clone it changes to,
//!  the hang-up signal it ignores,
//!  the identity it records itself by,
//!  the plan it rereads,
//!  and the receipt and the progress file a person reads once the shell is gone.
//! Why:
//!  The project's fifth answer of 2026-11-28,
//!  "Detach first",
//!  says the removal "forks;
//!  the child starts its own session,
//!  changes to a directory outside the clone,
//!  ignores SIGHUP,
//!  records itself as the requester and makes the act;
//!  the parent exits"
//!  (`doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md`,
//!  "The removal detaches itself before it ends its own session").
//!  The two things the act ends may be the session it was started from and the processes
//!  above it,
//!  so the process that ends them must be in neither:
//!  `setsid(2)` makes the caller the leader of a new session and of a new process group,
//!  its session and group numbers both its own process number,
//!  and "the calling process will be the only process in the new process group and in the new
//!  session".
//!  The same page refuses the call from a process group leader ("EPERM ... Thus, in particular,
//!  setsid() fails if the calling process is already a process group leader")
//!  and gives the way that always works:
//!  "call fork(2) and have the parent _exit(3), while the child (which by definition can't be a
//!  process group leader) calls setsid()".
//!  A new session "has no controlling terminal" (`setsid(2)`),
//!  and a controlling terminal is established only "when the session leader first opens a
//!  terminal" (`credentials(7)`),
//!  so no terminal hang-up has a claim on the child;
//!  the ignored hang-up is the second wall for a call that opens one anyway,
//!  because `SIGHUP`'s default action is to terminate the process (`signal(7)`) and a child
//!  "inherits a copy of its parent's signal dispositions" (`signal(7)`).
//!  The fork itself is `fork(2)`'s:
//!  the child's parent is the command,
//!  its memory and its descriptor table are copies,
//!  its number is its own and names no process group and no session that existed before it.
//!  What travels with the request is `RecordedAncestry`:
//!  the session leader and every ancestor of the command,
//!  each by process number and start time,
//!  so the number the kernel gave that process once is never taken for it again
//!  (`/proc/<pid>/stat`'s field 22, which the record reader in this folder already parses).
//!  Gotcha:
//!  `fork(2)` says that after a fork in a multithreaded program "the child can safely call only
//!  async-signal-safe functions ... until such time as it calls execve(2)",
//!  and this child runs the act without an exec,
//!  exactly as this crate's other forked act does (`mount_namespace_child.rs`,
//!  which forks for `setns` and runs the act there).
//!  A round that can make the child an `execve` of the wrapper owes that change;
//!  until then the four calls below are the async-signal-safe ones the page allows and the act
//!  after them is the risk the crate already carries.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const child = detach(handed, rereadThePlan, (request) => makeTheAct(request));   // the parent's handle
//! ```

use crate::worktree_clone_forced_removal::caller_chain_walk::CallerChain;
use crate::worktree_clone_forced_removal::caller_property::{
    CallerIdentity,
    the_requester_of_this_process,
};
use crate::worktree_clone_forced_removal::forced_receipt::{
    FilingRefusal,
    TheActsAnswer,
    file_the_receipt,
};
use crate::worktree_clone_forced_removal::forced_removal_words::RefusalWord;
use crate::worktree_clone_forced_removal::process_session_record::{
    ProcessRecord,
    ReadOutcome,
};
use crate::worktree_clone_forced_removal::removal_progress_file::ProgressFile;
use crate::worktree_clone_forced_removal::the_childs_report::ChildRefusal;
use crate::worktree_clone_mount_protocol::clone_mount_receipt::ReceiptOutcome;
use crate::worktree_clone_mount_protocol::clone_mount_receipts_folder::ReceiptsFolder;
use crate::worktree_clone_mount_protocol::dataset_guid::DatasetGuid;
use std::os::fd::RawFd;
use std::path::{
    Path,
    PathBuf,
};

// What:     the directory the child changes to, and the one line it writes before it acts.
// Why:      each is a word this module's callers and controls read back, so each is written once.
//
// In TS you'd write (pseudocode):
// ```ts
// const THE_OUTSIDE_DIRECTORY = '/';
// const THE_SESSION_LINE = 'session';
// ```

/// The tree the kernel's process records are read under.
/// Why:
///  The child reads its own record through it,
///  and the command reads its own through the same value before it forks,
///  so one name says where both reads look.
pub(crate) const THE_RECORDS_ROOT: &str = "/proc";

/// The directory the detached child changes to,
/// which is outside every clone because it is the root of the file system.
/// Why:
///  The design asks for "a directory outside the clone" and names no path;
///  the round that measured the detach changed to `/` and kept working
///  (`keep/arm-session-death.log`,
///  `cwd=/`),
///  and no worktree clone can stand at a mount's own root,
///  so `/` is outside every clone this wrapper makes.
pub(crate) const THE_OUTSIDE_DIRECTORY: &str = "/";

/// The word the child's one line to its parent begins with when it started a session.
/// Why:
///  The parent must read the session the child started and no other news,
///  so the line is one word and four fields and a line that begins otherwise is refused.
pub(crate) const THE_SESSION_LINE: &str = "session";

/// The word the child's one line begins with when a call stopped it before it had a request to
/// answer.
/// Why:
///  The command that forked is still there at that instant and its own answer reaches a person,
///  so the failure is said back through the same pipe rather than filed as a receipt for a request
///  that never began.
pub(crate) const THE_FAILED_LINE: &str = "failed";

/// The most bytes the child's one line takes.
/// Why:
///  The parent reads it off a pipe before it returns,
///  and a line without a bound would let a child a test's own closure inherited read the parent
///  into memory.
pub(crate) const MAXIMUM_SESSION_LINE_BYTES: usize = 4096;

/// What:
///  One process as the request records it:
///  the number the kernel gave it and the start time the kernel records beside that number.
/// Why:
///  A number alone names a different process once the kernel gives it to another,
///  and both ending it and sparing it are decisions that must reach the process the command's
///  own walk read,
///  so the pair travels and the pair is what a later read is compared with.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RecordedProcess = { number: number; started: number };
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct RecordedProcess {
    /// The process number the kernel gave it.
    pub(crate) number: i32,
    /// Its start time, in clock ticks since boot.
    pub(crate) started: u64,
}

impl RecordedProcess {
    /// What:
    ///  One record as the request carries it.
    /// Why:
    ///  Every entry of the recorded set is made from a record the walk read,
    ///  so no caller can write a number without the start time the same read answered.
    pub(crate) fn of(record: &ProcessRecord) -> RecordedProcess {
        return RecordedProcess {
            number: record.pid,
            started: record.started,
        };
    }

    /// What:
    ///  Whether a record read now is this recorded process.
    /// Why:
    ///  The number alone is not the answer:
    ///  the kernel gives a gone process's number to another,
    ///  and a request that compared numbers would end a process nobody asked about.
    pub(crate) fn names(
        self,
        record: &ProcessRecord,
    ) -> bool {
        return record.pid == self.number && record.started == self.started;
    }
}

/// What:
///  Why the request could not record the session leader of the command that asked.
/// Why:
///  The child ends the session leader and must not end a process that number happens to name
///  now,
///  so a leader that has gone,
///  or whose number the kernel gave another process,
///  stops the detach rather than travelling as a number to signal later.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SessionLeaderRefusal = { kind: 'gone' | 'blind' | 'another-process'; pid };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) enum SessionLeaderRefusal {
    /// The session's leader has gone,
    /// so the session was named by a process no record answers for.
    Gone {
        /// The number the session is named by.
        pid: i32,
    },
    /// The record of the session's leader could not be read.
    Blind {
        /// The number the session is named by.
        pid: i32,
        /// The errno the read answered.
        errno: i32,
    },
    /// The number the session is named by belongs to a process of another session,
    /// which is a number the kernel gave another process after the leader ended.
    AnotherProcess {
        /// The number the session is named by.
        pid: i32,
        /// The session the process at that number is in.
        found: i32,
    },
}

impl std::fmt::Display for SessionLeaderRefusal {
    /// One sentence naming the number and what the read found.
    fn fmt(
        &self,
        formatter: &mut std::fmt::Formatter<'_>,
    ) -> std::fmt::Result {
        return match self {
            SessionLeaderRefusal::Gone {
                pid,
            } => write!(
                formatter,
                "the session {pid} names a leader the kernel no longer answers for, so nothing proves which process led it"
            ),
            SessionLeaderRefusal::Blind {
                pid,
                errno,
            } => write!(
                formatter,
                "the record of the session leader {pid} could not be read (errno {errno}), so nothing proves which process led it"
            ),
            SessionLeaderRefusal::AnotherProcess {
                pid,
                found,
            } => write!(
                formatter,
                "the number {pid} names a process in session {found}, so the kernel gave a gone session leader's number to another process and that process is not the leader"
            ),
        };
    }
}

/// What:
///  What the request records of the processes it may end:
///  the session the command was started in,
///  its leader,
///  and every ancestor of the command.
/// Why:
///  The child is beneath none of them once it has a session of its own,
///  so the set it may end travels with the request rather than being walked again after the
///  fork,
///  where the child's own ancestry is the dead command and the first process.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RecordedAncestry = { session: number; sessionLeader: RecordedProcess; ancestors: RecordedProcess[] };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct RecordedAncestry {
    /// The session the command that asked was started in.
    pub(crate) session: i32,
    /// The process that leads it.
    pub(crate) session_leader: RecordedProcess,
    /// Every ancestor of the command,
    /// nearest first.
    pub(crate) ancestors: Vec<RecordedProcess>,
}

impl RecordedAncestry {
    /// What:
    ///  The set one commanded walk's chain records,
    ///  with the session leader read here because a chain carries the session's number and not
    ///  its leader's record.
    /// Why:
    ///  The leader is one half of what the act may end and it is not always an ancestor,
    ///  so its own record is read before the fork and recorded with its start time;
    ///  a leader that has gone or whose number another process now holds refuses,
    ///  because the record is the only thing that would make a later signal lawful.
    ///
    /// # Errors
    /// The session's leader has gone,
    /// its record could not be read,
    /// or its number now belongs to a process of another session.
    pub(crate) fn of_the_caller<Read>(
        chain: &CallerChain,
        read: Read,
    ) -> Result<RecordedAncestry, SessionLeaderRefusal>
    where
        Read: Fn(i32) -> ReadOutcome,
    {
        let session: i32 = chain.caller.session;
        let session_leader: RecordedProcess = if session == chain.caller.pid {
            RecordedProcess::of(&chain.caller)
        } else {
            match read(session) {
                ReadOutcome::Found(record) if record.session == session => {
                    RecordedProcess::of(&record)
                }
                ReadOutcome::Found(record) => {
                    return Err(SessionLeaderRefusal::AnotherProcess {
                        pid: session,
                        found: record.session,
                    });
                }
                ReadOutcome::Gone => {
                    return Err(SessionLeaderRefusal::Gone {
                        pid: session,
                    });
                }
                ReadOutcome::Blind {
                    errno,
                    ..
                } => {
                    return Err(SessionLeaderRefusal::Blind {
                        pid: session,
                        errno,
                    });
                }
            }
        };
        return Ok(RecordedAncestry {
            session,
            session_leader,
            ancestors: chain
                .ancestors
                .iter()
                .map(|ancestor| return RecordedProcess::of(ancestor))
                .collect(),
        });
    }

    /// What:
    ///  Whether a record read now is one the request recorded.
    /// Why:
    ///  The question every signal asks before it is sent,
    ///  and the answer is a pair and never a number:
    ///  a number the kernel gave another process is not the recorded process,
    ///  and the process itself is,
    ///  even after it changed its session.
    pub(crate) fn names(
        &self,
        record: &ProcessRecord,
    ) -> bool {
        if self.session_leader.names(record) {
            return true;
        }
        return self
            .ancestors
            .iter()
            .any(|ancestor| return ancestor.names(record));
    }

    /// What:
    ///  Every process the request recorded,
    ///  the session leader first.
    /// Why:
    ///  The act ends the set and the report names it,
    ///  so one place lists what travels rather than each reader putting the halves together.
    pub(crate) fn processes(&self) -> Vec<RecordedProcess> {
        let mut all: Vec<RecordedProcess> = Vec::with_capacity(self.ancestors.len() + 1);
        all.push(self.session_leader);
        all.extend(self.ancestors.iter().copied());
        return all;
    }
}

/// What:
///  The plan the removal wrote before it forked,
///  named by the folder its file is in and the clone whose GUID names the file.
/// Why:
///  The child "rereads the plan it was handed"
///  (`doc/planning/cli-git-zfs-two-forces-holders-own-ancestors-service-manager-and-waits-design.md`,
///  "Round 7"),
///  because the parent's copy is a memory the fork copied and the file is what stands after the
///  parent is gone:
///  so the request carries where the file is and never its bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ThePlanToReread = { commonDir: string; dataset: { fileName(): string } };
/// ```
#[derive(Clone, Copy, Debug)]
pub(crate) struct ThePlanToReread<'a> {
    /// The checkout whose plans folder holds the file.
    pub(crate) common_dir: &'a Path,
    /// The clone whose GUID names the file.
    pub(crate) dataset: DatasetGuid,
}

/// What:
///  Everything the parent hands the child:
///  what it recorded of the caller's session and ancestors,
///  the plan to reread,
///  the two files a person reads afterwards,
///  the identity the command read of itself before it forked,
///  and the directory to change to.
/// Why:
///  The child is a copy of the parent's memory,
///  so the request is the one value that says what the act is about,
///  and a control builds the same value over fixture files to hold what the child does.
///  The command's own identity travels because the parent's record is the one read that stops
///  answering once the command exits:
///  the child records itself as the requester and the command as its parent,
///  and only the command's start time had to be read while the command still lived.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TheHandedRequest = { ancestry; plan; receipts; progress; command; outside: string };
/// ```
#[derive(Clone, Debug)]
pub(crate) struct TheHandedRequest<'a> {
    /// The session and ancestors the act may end.
    pub(crate) ancestry: &'a RecordedAncestry,
    /// The plan the child rereads.
    pub(crate) plan: ThePlanToReread<'a>,
    /// The folder the child files its answer in.
    pub(crate) receipts: &'a ReceiptsFolder,
    /// The progress file the child publishes its stages in.
    pub(crate) progress: &'a ProgressFile,
    /// The command's own identity, read before the fork,
    /// which carries the request's nonce and the boot the writing runs in.
    pub(crate) command: &'a CallerIdentity,
    /// The directory the child changes to.
    pub(crate) outside: &'a Path,
}

/// What:
///  What the child holds when it makes the act:
///  the request it was handed,
///  the identity it recorded itself by,
///  and the plan it reread.
/// Why:
///  The act's caller must not be able to act on the parent's copy of the plan,
///  and it must not be able to name a requester other than the process that will run until the
///  act's last step,
///  so both arrive as values the child made.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TheChildsRequest<Plan> = { handed; requester: CallerIdentity; plan: Plan };
/// ```
#[derive(Debug)]
pub(crate) struct TheChildsRequest<'a, Plan> {
    /// What the parent handed the child.
    pub(crate) handed: &'a TheHandedRequest<'a>,
    /// The child's own identity, which is what the request records.
    pub(crate) requester: CallerIdentity,
    /// The plan the child reread from its file.
    pub(crate) plan: Plan,
}

/// What:
///  The handle the parent keeps of the child that took the act:
///  its process number,
///  the session and the group it leads,
///  and the directory it changed to.
/// Why:
///  A person reads where the act went on,
///  and a control ends the child through the number the fork answered,
///  which is the one number that names it before and after it changed its session.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TheDetachedChild = { number; session; group; directory };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct TheDetachedChild {
    /// The child's process number,
    /// which is also the number of the session and of the group it leads.
    pub(crate) number: i32,
    /// The session the child started.
    pub(crate) session: i32,
    /// The process group the child leads.
    pub(crate) group: i32,
    /// The directory the child changed to before it acted.
    pub(crate) directory: PathBuf,
}

/// What:
///  Fork one child that takes the act out of this command's session and makes it.
/// Why:
///  The parent's own session may be one the act ends,
///  so the act runs in a process that is in neither the recorded session nor the recorded
///  ancestry,
///  and the parent returns as soon as it has read the session the child started.
///  The child rereads the plan from its file rather than reading the parent's copy,
///  records itself as the requester,
///  publishes the act's first stage and its heartbeat,
///  makes the act,
///  and files the receipt a person reads once the shell is gone.
///
/// # Errors
/// The pipe or the fork was refused,
/// the child wrote no line the parent can read as the session it started,
/// or the child ended before it said which session it started.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const child = detach(handed, rereadThePlan, (request) => act(request));
/// ```
pub(crate) fn detach<Plan, Reread, Act>(
    handed: &TheHandedRequest<'_>,
    reread: Reread,
    act: Act,
) -> Result<TheDetachedChild, ChildRefusal>
where
    Reread: FnOnce(&ThePlanToReread<'_>) -> Result<Plan, String>,
    Act: FnOnce(&TheChildsRequest<'_, Plan>) -> TheActsAnswer,
{
    let mut ends: [libc::c_int; 2] = [0; 2];
    // SAFETY: `ends` is a live two-element array the call fills with the two descriptors it makes.
    let piped: libc::c_int = unsafe { libc::pipe2(ends.as_mut_ptr(), libc::O_CLOEXEC) };
    if piped != 0 {
        return Err(ChildRefusal {
            calling: "pipe2",
            errno: std::io::Error::last_os_error().raw_os_error(),
            said: String::from("the pipe the child says which session it started through"),
        });
    }
    let read_end: RawFd = ends[0];
    let write_end: RawFd = ends[1];
    // SAFETY: `fork` takes no argument, and the child below runs its own copy of this process.
    let child: libc::pid_t = unsafe { libc::fork() };
    if child < 0 {
        close(read_end);
        close(write_end);
        return Err(ChildRefusal {
            calling: "fork",
            errno: std::io::Error::last_os_error().raw_os_error(),
            said: String::from("one child whose own session the act runs in"),
        });
    }
    if child == 0 {
        close(read_end);
        makes_its_own_session(handed, write_end, reread, act);
    }
    close(write_end);
    let said: Vec<u8> = read_one_line(read_end);
    close(read_end);
    let line: &str = match std::str::from_utf8(said.as_slice()) {
        Ok(line) => line,
        Err(_error) => {
            return Err(ChildRefusal {
                calling: "read",
                errno: None,
                said: String::from("the line the child wrote is not text"),
            });
        }
    };
    return read_the_session_line(child, line);
}

/// What:
///  The four calls the child makes before it acts,
///  the line it writes to its parent,
///  and then the act itself.
/// Why:
///  `setsid` is here and not in the parent because a process group leader cannot make a session,
///  and the three calls after it are what makes the child independent of the terminal that is
///  about to die.
/// Gotcha:
///  This function never returns:
///  a child that returned would run a second copy of the act's caller,
///  so every path ends in `_exit`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function makesItsOwnSession(handed, report, reread, act): never;
/// ```
fn makes_its_own_session<Plan, Reread, Act>(
    handed: &TheHandedRequest<'_>,
    report: RawFd,
    reread: Reread,
    act: Act,
) -> !
where
    Reread: FnOnce(&ThePlanToReread<'_>) -> Result<Plan, String>,
    Act: FnOnce(&TheChildsRequest<'_, Plan>) -> TheActsAnswer,
{
    // SAFETY: `setsid` takes no argument and touches no memory of this process.
    let session: libc::pid_t = unsafe { libc::setsid() };
    if session < 0 {
        says_what_stopped_it(
            report,
            "setsid",
            std::io::Error::last_os_error().raw_os_error(),
        );
        end_now(1);
    }
    let outside: std::ffi::CString =
        match std::ffi::CString::new(handed.outside.as_os_str().as_encoded_bytes()) {
            Ok(text) => text,
            Err(_error) => {
                says_what_stopped_it(report, "CString::new", Some(libc::EINVAL));
                end_now(1);
            }
        };
    // SAFETY: the bytes are this call's own NUL-terminated copy of the directory's name.
    if unsafe { libc::chdir(outside.as_ptr()) } != 0 {
        says_what_stopped_it(
            report,
            "chdir",
            std::io::Error::last_os_error().raw_os_error(),
        );
        end_now(1);
    }
    // SAFETY: `signal` takes a signal number and a disposition and touches no memory of ours.
    let _ignored: libc::sighandler_t = unsafe { libc::signal(libc::SIGHUP, libc::SIG_IGN) };
    writes_the_session_it_started(report);
    close(report);
    let answer: TheActsAnswer = makes_the_act(handed, reread, act);
    let _filed: Result<(), FilingRefusal> = file_the_receipt(handed.receipts, &answer);
    end_now(if answer.outcome == ReceiptOutcome::Done {
        0
    } else {
        1
    });
}

/// What:
///  Reread the plan,
///  record this child as the requester,
///  publish the act's first stage,
///  and make the act.
/// Why:
///  The order is the design's:
///  the plan is reread before anything acts on it,
///  the requester the property names is the process that will run until the act's last step,
///  and the first stage is published before the act reads anything so a person watching the
///  folder sees which stage it reached.
///  A step that refuses files the receipt with what stopped it and makes no act.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function makesTheAct(handed, reread, act): TheActsAnswer;   // refused steps answer 'failed'
/// ```
fn makes_the_act<Plan, Reread, Act>(
    handed: &TheHandedRequest<'_>,
    reread: Reread,
    act: Act,
) -> TheActsAnswer
where
    Reread: FnOnce(&ThePlanToReread<'_>) -> Result<Plan, String>,
    Act: FnOnce(&TheChildsRequest<'_, Plan>) -> TheActsAnswer,
{
    let plan: Plan = match reread(&handed.plan) {
        Ok(plan) => plan,
        // What: a plan the child could not reread is a read the act could not make, which is the design's
        //       `holder-blind`.
        // Why:  the receipt's grammar refuses a failed answer that names no step, and the act's own vocabulary is
        //       round 9's, so this takes the nearest word the design already gives rather than a new one.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return whatTheChildCouldNotDo(handed, RefusalWord.HolderBlind, None);
        // ```
        Err(_said) => {
            return what_the_child_could_not_do(handed, RefusalWord::HolderBlind, None);
        }
    };
    // SAFETY: `getpid` takes no argument and reads one number.
    let number: i32 = unsafe { libc::getpid() };
    let requester: CallerIdentity = match the_requester_of_this_process(
        handed.command.nonce.clone(),
        Path::new(THE_RECORDS_ROOT),
        number,
    ) {
        // What: the child's own number and start time, and the command as the parent the property records.
        // Why:  the child's own recorded parent stops answering the moment the command exits, and the start time that
        //  proves the number is the command's was read while the command lived.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // { pid: own.pid, started: own.started, parent: handed.command.pid, parentStarted: handed.command.started }
        // ```
        Ok(own) => CallerIdentity {
            nonce: handed.command.nonce.clone(),
            pid: own.pid,
            started: own.started,
            parent: handed.command.pid,
            parent_started: handed.command.started,
            boot: own.boot,
        },
        // What: a requester the kernel no longer answers for is the design's `caller-gone`.
        // Why:  the property must name a live process, and a removal whose requester cannot be proved is the state
        //       that word already describes.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return whatTheChildCouldNotDo(handed, RefusalWord.CallerGone, None);
        // ```
        Err(_refusal) => {
            return what_the_child_could_not_do(handed, RefusalWord::CallerGone, None);
        }
    };
    // What: the act's first stage and the heartbeat that keeps it moving, which ends with this value.
    // Why:  the wrapper that would have watched the file is gone, so the file is a person's and a later command's,
    //  and a stage that never moved again would read as an act that stopped.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const writing = handed.progress.answering(handed.command.nonce.clone()).begin();
    // ```
    let writing: Option<crate::worktree_clone_forced_removal::ProgressWriting> = match handed
        .progress
        .answering(handed.command.nonce.clone())
        .begin()
    {
        Ok(writing) => Some(writing),
        // What: a progress file that cannot be written leaves the receipt as the act's only trace, and the act goes
        //       on: the file is a watcher's and never the answer's authority.
        // Why:  the receipt lives in the same folder, so a folder that refused this write refuses that one too, and a
        //       child that stopped here would answer nothing at all.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // Err(_refusal) => None,
        // ```
        Err(_refusal) => None,
    };
    let answer: TheActsAnswer = act(&TheChildsRequest {
        handed,
        requester,
        plan,
    });
    if let Some(still_running) = writing {
        let _finished = still_running.finish();
    }
    return answer;
}

/// What:
///  Tell the parent which session and group this child leads,
///  and the directory it changed to.
/// Why:
///  A process number is the same before and after a change of session,
///  so the parent's handle is the fork's answer,
///  and the session's number and the group's number are what the parent could not know without
///  being told.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// write(report, `session ${getpid()} group ${getpgrp()} cwd ${escape(cwd())}\n`);
/// ```
fn writes_the_session_it_started(report: RawFd) {
    // SAFETY: `getpid` and `getpgrp` take no argument and read one number each.
    let number: i32 = unsafe { libc::getpid() };
    // SAFETY: `getpgrp` reads this process's group, which `setsid` has already made its own number.
    let group: i32 = unsafe { libc::getpgrp() };
    let mut here: [u8; MAXIMUM_SESSION_LINE_BYTES] = [0; MAXIMUM_SESSION_LINE_BYTES];
    // SAFETY: the buffer is this call's own and its length is the length the call may write into it.
    let filled: *mut libc::c_char =
        unsafe { libc::getcwd(here.as_mut_ptr().cast::<libc::c_char>(), here.len()) };
    if filled.is_null() {
        says_what_stopped_it(
            report,
            "getcwd",
            std::io::Error::last_os_error().raw_os_error(),
        );
        end_now(1);
    }
    // SAFETY: a non-null answer is this call's own buffer, which the kernel ended with a NUL byte.
    let owned: &std::ffi::CStr = unsafe { std::ffi::CStr::from_ptr(filled) };
    let directory: &str = match owned.to_str() {
        Ok(directory) => directory,
        Err(_error) => {
            says_what_stopped_it(report, "getcwd", Some(libc::EINVAL));
            end_now(1);
        }
    };
    let line: String = format!(
        "{THE_SESSION_LINE} {number} group {group} cwd {}\n",
        escaped(directory)
    );
    write_all(report, line.as_bytes());
}

/// What:
///  Say through the pipe which call stopped the child and the errno it answered,
///  which ends the parent's read and its own answer.
/// Why:
///  At this instant the command that forked is still running and its sentence reaches a person on the
///  terminal,
///  so a receipt for a request that never began would be the wrong place and the parent is the right
///  one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// write(report, `failed ${step} ${errno}\n`);
/// ```
fn says_what_stopped_it(
    report: RawFd,
    step: &str,
    errno: Option<i32>,
) {
    let number: String = match errno {
        Some(answered) => answered.to_string(),
        None => String::from("none"),
    };
    let line: String = format!("{THE_FAILED_LINE} {step} {number}\n");
    write_all(report, line.as_bytes());
}

/// What:
///  One path with the two characters a reader could split the line on escaped.
/// Why:
///  The line is read back field by field,
///  and a directory whose name holds a line feed would otherwise put a field on a second line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function escaped(text: string): string { return text.replaceAll('\\', '\\\\').replaceAll('\n', '\\n'); }
/// ```
fn escaped(text: &str) -> String {
    let mut out: String = String::with_capacity(text.len());
    for character in text.chars() {
        if character == '\\' {
            out.push_str("\\\\");
        } else if character == '\n' {
            out.push_str("\\n");
        } else {
            out.push(character);
        }
    }
    return out;
}

/// What:
///  Read the one line the child writes before it acts,
///  bounded,
///  and answer the bytes it wrote.
/// Why:
///  The parent waits for this line and for nothing else,
///  so a child that wrote none answers an empty text and a child that wrote more than the bound
///  is cut off rather than read into memory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readOneLine(fd: number): Uint8Array;   // up to the newline, or to the bound
/// ```
fn read_one_line(read_end: RawFd) -> Vec<u8> {
    let mut read: Vec<u8> = Vec::new();
    let mut one: [u8; 1] = [0; 1];
    loop {
        if read.len() >= MAXIMUM_SESSION_LINE_BYTES {
            break;
        }
        // SAFETY: the buffer is this call's own one byte and the descriptor is the parent's read end.
        let taken: libc::ssize_t =
            unsafe { libc::read(read_end, one.as_mut_ptr().cast::<libc::c_void>(), one.len()) };
        if taken <= 0 {
            break;
        }
        if one[0] == b'\n' {
            break;
        }
        read.push(one[0]);
    }
    return read;
}

/// What:
///  Read the session and group the child leads out of the line it wrote,
///  and answer the handle the parent keeps.
/// Why:
///  The parent's own handle is the fork's answer,
///  and the session and the group are the child's news:
///  a line this build did not write is refused rather than read as a session,
///  because a parent that guessed would print a session nobody started.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readTheSessionLine(number: number, line: string): TheDetachedChild;   // throws ChildRefusal
/// ```
fn read_the_session_line(
    number: libc::pid_t,
    line: &str,
) -> Result<TheDetachedChild, ChildRefusal> {
    if let Some(rest) = line.strip_prefix(format!("{THE_FAILED_LINE} ").as_str()) {
        let mut fields = rest.split(' ');
        let step: &str = fields.next().unwrap_or("a call");
        let errno: Option<i32> = fields
            .next()
            .and_then(|word| return word.parse::<i32>().ok());
        return Err(ChildRefusal {
            calling: "the child before it acted",
            errno,
            said: format!("{step} stopped the child before it made the act"),
        });
    }
    let Some(rest) = line.strip_prefix(format!("{THE_SESSION_LINE} ").as_str()) else {
        return Err(ChildRefusal {
            calling: "read",
            errno: None,
            said: format!(
                "the child wrote no line beginning `{THE_SESSION_LINE} `, so nothing says which session it started"
            ),
        });
    };
    let Some((leader_field, after_group)) = rest.split_once(" group ") else {
        return Err(ChildRefusal {
            calling: "read",
            errno: None,
            said: String::from("the child's line names no group"),
        });
    };
    let Some((group_field, directory)) = after_group.split_once(" cwd ") else {
        return Err(ChildRefusal {
            calling: "read",
            errno: None,
            said: String::from("the child's line names no directory"),
        });
    };
    let Ok(session) = leader_field.parse::<i32>() else {
        return Err(ChildRefusal {
            calling: "read",
            errno: None,
            said: String::from("the session the child's line names is not a number"),
        });
    };
    let Ok(group) = group_field.parse::<i32>() else {
        return Err(ChildRefusal {
            calling: "read",
            errno: None,
            said: String::from("the group the child's line names is not a number"),
        });
    };
    return Ok(TheDetachedChild {
        number,
        session,
        group,
        directory: PathBuf::from(directory),
    });
}

/// What:
///  File the receipt for a step of the child that could not go on,
///  and answer what the child's own answer then is.
/// Why:
///  A child that stopped before the act has no other trace:
///  the parent has returned,
///  the terminal the command was started from may be gone,
///  and the receipt is the one file a person reads afterwards.
///  The receipt's grammar refuses a failed answer that names no step,
///  so each step names the word the design already gives it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function whatTheChildCouldNotDo(handed, word, errno): TheActsAnswer;   // filed here
/// ```
fn what_the_child_could_not_do(
    handed: &TheHandedRequest<'_>,
    word: RefusalWord,
    errno: Option<i32>,
) -> TheActsAnswer {
    let answer: TheActsAnswer = TheActsAnswer {
        dataset: handed.plan.dataset,
        nonce: handed.command.nonce.clone(),
        outcome: ReceiptOutcome::Failed,
        failed_step: Some(word),
        errno,
    };
    let _filed = file_the_receipt(handed.receipts, &answer);
    return answer;
}

/// What:
///  Close one descriptor this call owns.
/// Why:
///  Each end of the pipe is closed on the side that does not read or write it,
///  so the reader sees the writer's end of file and a descriptor is not left in a child that
///  outlives its parent.
fn close(descriptor: RawFd) {
    // SAFETY: the descriptor is this call's own and is closed exactly once.
    let _closed: libc::c_int = unsafe { libc::close(descriptor) };
}

/// What:
///  Write every byte of the child's line,
///  and say nothing when the parent has gone.
/// Why:
///  A parent that died closes its read end,
///  and the child's own end is then the one thing it must not wait on.
fn write_all(
    descriptor: RawFd,
    mut bytes: &[u8],
) {
    while !bytes.is_empty() {
        // SAFETY: the bytes are this call's own and the descriptor is the child's write end.
        let written: libc::ssize_t = unsafe {
            libc::write(
                descriptor,
                bytes.as_ptr().cast::<libc::c_void>(),
                bytes.len(),
            )
        };
        if written <= 0 {
            return;
        }
        bytes = &bytes[usize::try_from(written).unwrap_or(0)..];
    }
}

/// What:
///  End this child at once,
///  never through the parent's frames.
/// Why:
///  A child that returned would run a second copy of the command,
///  and `_exit` makes no call the child may not make after a fork.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.exit(status) // without running any cleanup of the parent's
/// ```
fn end_now(status: libc::c_int) -> ! {
    // SAFETY: `_exit` ends this process at once and takes no argument but its status.
    unsafe { libc::_exit(status) }
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "the_detached_child_tests.rs"]
mod tests;

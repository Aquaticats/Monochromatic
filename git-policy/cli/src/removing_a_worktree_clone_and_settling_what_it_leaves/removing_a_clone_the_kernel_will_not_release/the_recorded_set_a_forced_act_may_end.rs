//! What:
//!  What a forced removal's request records of the processes its child may end:
//!  one process by the number the kernel gave it and the start time the kernel records beside that number,
//!  the session the command was started in,
//!  its leader,
//!  and every ancestor of the command,
//!  with the refusals a record that cannot be proved answers.
//! Why:
//!  The child the act runs in is in neither the recorded session nor the recorded ancestry
//!  (`the_detached_child.rs`),
//!  so the set it may end travels with the request rather than being walked again after the fork,
//!  where the child's own ancestry is the exited command and the first process.
//!  A number alone is not a process:
//!  the kernel gives a gone process's number to another,
//!  and `/proc/<pid>/stat`'s twenty-second field is the start time that tells the two apart,
//!  which `process_session_record.rs` already parses for the walk the request reads.
//!  So every entry is a pair,
//!  and both ending a process and sparing it compare the pair.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const recorded = RecordedAncestry.ofTheCaller(chain, readProcessRecord);
//! recorded.names(aRecordReadNow); recorded.processes();
//! ```

/// What:
///  One process as the request records it:
///  the number the kernel gave it and the start time the kernel records beside that number.
/// Why:
///  A number alone names a different process once the kernel gives it to another,
///  and both ending it and sparing it are decisions that must reach the process the command's own walk read,
///  so the pair travels and the pair is what a later read is compared with.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RecordedProcess = { number: number; started: number };
/// ```
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::caller_chain_walk::{
    AProcessRecordRead,
    CallerChain,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::process_session_record::{
    ProcessRecord,
    ReadOutcome,
};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct RecordedProcess {
    /// The process number the kernel gave it.
    pub(crate) number: i32,
    /// Its start time,
    /// in clock ticks since boot.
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

    #[cfg(test)]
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
///  The child ends the session leader and must not end a process that number happens to name now,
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
///  so the set it may end travels with the request rather than being walked again after the fork,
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
    ///  with the session leader read here because a chain carries the session's number and not its leader's record.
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
        Read: AProcessRecordRead,
    {
        let session: i32 = chain.caller.session;
        let session_leader: RecordedProcess = if session == chain.caller.pid {
            RecordedProcess::of(&chain.caller)
        } else {
            match read.read(session) {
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
        let mut ancestors: Vec<RecordedProcess> = Vec::with_capacity(chain.ancestors.len());
        for ancestor in &chain.ancestors {
            ancestors.push(RecordedProcess::of(ancestor));
        }
        return Ok(RecordedAncestry {
            session,
            session_leader,
            ancestors,
        });
    }

    #[cfg(test)]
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

    #[cfg(test)]
    pub(crate) fn processes(&self) -> Vec<RecordedProcess> {
        let mut all: Vec<RecordedProcess> = Vec::with_capacity(self.ancestors.len() + 1);
        all.push(self.session_leader);
        all.extend(self.ancestors.iter().copied());
        return all;
    }
}

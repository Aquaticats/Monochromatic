//! What:
//!  The walk from the command that asked for a forced removal to the first process,
//!  the two checks every step makes,
//!  and the session leader and ancestors it proves.
//! Why:
//!  The walk answers what the request records of the processes a forced act may end:
//!  the session the command was started in,
//!  its leader and every ancestor of the command,
//!  each by number and start time
//!  (`the_recorded_set_a_forced_act_may_end.rs`,
//!  and the design's fifth decision,
//!  "A command that must end its own session or one of its own ancestors",
//!  `doc/planning/cli-git-zfs-two-forces-holders-own-ancestors-service-manager-and-waits-design.md`).
//!  It is no longer a half of the never-end set:
//!  the sixth decision replaces that half with the tasks of the requester's own unit,
//!  and that set is `the_never_end_set.rs`'s `TheNeverEndSet`,
//!  which `holder_preflight.rs` reads.
//!  A number can be reused between two reads,
//!  so each step re-reads the child's recorded parent after reading the
//!  parent's own record and compares the parent's start time with the child's,
//!  which is what the design's walk asks
//!  (`doc/planning/cli-git-zfs-forced-removal-holders-ended-and-caller-spared-design.md`,
//!  "The caller and its protected set").
//!  The walk stops at the first process because nothing above it is a process of this machine's lifetime,
//!  and it is bounded like the crate's own `chain_ancestors`,
//!  whose loop bound guards a tree that cannot be walked rather than a depth a real chain reaches.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const chain = walkTheCallerChain(readRecord, identity);   // throws a refusal
//! chain.ancestors;   // the set the request records for the detached child
//! ```

use monochromatic_starting_and_watching_programs::watching_a_started_program_until_it_stops_making_progress::member_signalled_through_its_pidfd::PinnedMember;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::caller_property::CallerIdentity;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::process_session_record::{
    ProcessRecord,
    ReadOutcome,
    read_process_record,
};

/// How many ancestors one walk asks for.
/// Why:
///  The crate's own chain walk uses the same bound for the same reason
///  (`waits_logs_names_and_checksums_used_everywhere/the_chain_of_starts_and_the_cached_git_version/started_as_git.rs`,
///  `MOST_ANCESTORS_ASKED_FOR_THE_RECORD`):
///  it guards a tree that cannot be walked,
///  and no chain of finishable depth reaches it.
pub const MOST_ANCESTORS_ASKED_FOR: usize = 4096;

/// What:
///  One reader of a process record by its number.
/// Why:
///  The walk and the act take a named reader value,
///  and a closure implementing this trait still answers for a control.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface AProcessRecordRead { read(pid): ReadOutcome }
/// ```
pub(crate) trait AProcessRecordRead {
    /// Read one process record by its number.
    fn read(
        &self,
        pid: i32,
    ) -> ReadOutcome;
}

impl<F: Fn(i32) -> ReadOutcome> AProcessRecordRead for F {
    fn read(
        &self,
        pid: i32,
    ) -> ReadOutcome {
        return self(pid);
    }
}

/// What:
///  One borrowed process record reader.
/// Why:
///  A function taking a reader by reference needs a value implementing the trait,
///  and this newtype carries the reference there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class ABorrowedProcessRecordRead { constructor(read) { this.read = read } }
/// ```
pub(crate) struct ABorrowedProcessRecordRead<'a, T: ?Sized> {
    /// The reader this value borrows.
    pub(crate) read: &'a T,
}

impl<T: AProcessRecordRead + ?Sized> AProcessRecordRead for ABorrowedProcessRecordRead<'_, T> {
    fn read(
        &self,
        pid: i32,
    ) -> ReadOutcome {
        return self.read.read(pid);
    }
}

/// What:
///  The process records under one kernel process table root.
/// Why:
///  The release act reads the tree its request names,
///  and the reader is one value rather than a closure over the root.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class AProcessRecordReader { constructor(recordsRoot) { this.recordsRoot = recordsRoot } read(pid) { return readProcessRecord(this.recordsRoot, pid) } }
/// ```
pub(crate) struct AProcessRecordReader<'a> {
    /// The process table root to read under.
    pub(crate) records_root: &'a std::path::Path,
}

impl AProcessRecordRead for AProcessRecordReader<'_> {
    fn read(
        &self,
        pid: i32,
    ) -> ReadOutcome {
        return read_process_record(self.records_root, pid);
    }
}

/// What:
///  Why the walk could not prove the session leader and the ancestors.
/// Why:
///  The request the act runs on records them,
///  so each cause is a refusal of the whole forced removal,
///  and the report has to name which proof failed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ChainRefusal = { kind: 'caller-gone' | 'parent-gone' | 'parent-changed' | 'start-order' | 'blind' | 'too-deep'; ... };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ChainRefusal {
    /// The wrapper's number does not name the process the property recorded.
    CallerGone,
    /// The recorded parent has gone,
    /// or its number now names another process.
    ParentGone,
    /// The wrapper's record names another parent than the property's,
    /// read again after the parent's own record was read.
    ParentChanged {
        /// The parent the property recorded.
        recorded: i32,
        /// The parent the wrapper's record names now.
        found: i32,
    },
    /// A parent's start time is later than its child's,
    /// which the kernel cannot record for a real parent.
    StartOrder {
        /// The child whose record was read.
        child: i32,
        /// The child's start time.
        child_started: u64,
        /// The parent's start time.
        parent_started: u64,
    },
    /// A read the walk needed was refused,
    /// so the set it would prove is unknown.
    Blind {
        /// The process whose record was refused.
        pid: i32,
    },
    /// The chain is longer than one walk asks for,
    /// or a record names itself as its own parent.
    TooDeep,
}

/// What:
///  The command's own record and the ancestors the walk proved,
///  which is what the request records of the processes a forced act may end.
/// Why:
///  The detached child is beneath none of these once it has a session of its own,
///  so the set travels with the request rather than being walked again after the fork
///  (`the_recorded_set_a_forced_act_may_end.rs`,
///  the design's fifth decision);
///  it is not the never-end set,
///  whose own half no count ends and whose other half the detached child ends,
///  and whose unit is the requester's own
///  (`the_never_end_set.rs`,
///  `TheNeverEndSet`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CallerChain = { caller; ancestors: { pid; started }[] };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CallerChain {
    /// The wrapper's own process.
    pub caller: ProcessRecord,
    /// Every ancestor from the wrapper's parent to the first process,
    /// nearest first.
    pub ancestors: Vec<ProcessRecord>,
}

/// What:
///  Walk from the recorded caller to the first process,
///  proving each step,
///  and answer the ancestors the walk read.
/// Why:
///  The handler proves the wrapper's own identity and its recorded parent before it walks,
///  and each step re-reads the child after reading the parent,
///  so a parent that ended and whose number passed to another process is caught rather than spared as an ancestor.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// let child = readTheCaller(identity); const ancestors = [];
/// while (child.parent > 1) { const parent = read(child.parent); reRead(child); ancestors.push(parent); child = parent; }
/// ```
/// What:
///  Walk the caller chain over one checked process reader.
/// Why:
///  The validated walk lives here once,
///  and the public entry wraps a closure reader in one value.
pub(crate) fn walk_the_caller_chain_checked<Read>(
    read: Read,
    identity: &CallerIdentity,
) -> Result<CallerChain, ChainRefusal>
where
    Read: AProcessRecordRead,
{
    let caller: ProcessRecord = match read.read(identity.pid) {
        ReadOutcome::Found(record) if record.started == identity.started => record,
        ReadOutcome::Found(_record) => return Err(ChainRefusal::CallerGone),
        ReadOutcome::Gone => return Err(ChainRefusal::CallerGone),
        ReadOutcome::Blind {
            ..
        } => {
            return Err(ChainRefusal::Blind {
                pid: identity.pid,
            });
        }
    };
    if caller.parent != identity.parent {
        return Err(ChainRefusal::ParentChanged {
            recorded: identity.parent,
            found: caller.parent,
        });
    }
    // What: `Some((pid, start))` is the present form of an optional pair: the parent the request recorded.
    // Why:  the steps that follow are the walk every caller of this file makes, and only this one has a recorded parent to prove.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const ancestors = walkTheAncestors(read, caller, [identity.parent, identity.parentStarted]);
    // ```
    let ancestors: Vec<ProcessRecord> = walk_the_ancestors_of(
        &read,
        &caller,
        Some((identity.parent, identity.parent_started)),
    )?;
    return Ok(CallerChain {
        caller,
        ancestors,
    });
}

/// What:
///  Every ancestor of `caller`,
///  nearest first,
///  up to and without the first process,
///  each step proved by reading the child's parent again after reading the parent's record.
///  `recorded` is a parent and its start written down earlier,
///  which the walk also proves when it meets it,
///  or `None` (no such record) when the caller has none.
/// Why:
///  A forced removal and a removal that asks which programs led to it follow parents the same way,
///  so the checks against a parent that ended and whose number passed to another process stand once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// walkTheAncestors(read, caller, recorded); // ProcessRecord[], or throws a ChainRefusal
/// ```
pub(crate) fn walk_the_ancestors_of<Read>(
    read: &Read,
    caller: &ProcessRecord,
    recorded: Option<(i32, u64)>,
) -> Result<Vec<ProcessRecord>, ChainRefusal>
where
    Read: AProcessRecordRead,
{
    let mut ancestors: Vec<ProcessRecord> = Vec::new();
    let mut child: ProcessRecord = caller.clone();
    let mut reached_the_first_process: bool = false;
    for _step in 0..MOST_ANCESTORS_ASKED_FOR {
        if child.parent <= 1 {
            reached_the_first_process = true;
            break;
        }
        let parent: ProcessRecord = match read.read(child.parent) {
            ReadOutcome::Found(record) => record,
            ReadOutcome::Gone => return Err(ChainRefusal::ParentGone),
            ReadOutcome::Blind {
                ..
            } => {
                return Err(ChainRefusal::Blind {
                    pid: child.parent,
                });
            }
        };
        if parent.started > child.started {
            return Err(ChainRefusal::StartOrder {
                child: child.pid,
                child_started: child.started,
                parent_started: parent.started,
            });
        }
        if let Some((recorded_parent, recorded_start)) = recorded {
            // The one hop the property records is proved against its own start time, so a number a later process took
            // is not read as the wrapper's parent.
            if parent.pid == recorded_parent && parent.started != recorded_start {
                return Err(ChainRefusal::ParentGone);
            }
        }
        let again: ProcessRecord = match read.read(child.pid) {
            ReadOutcome::Found(record) => record,
            ReadOutcome::Gone => return Err(ChainRefusal::ParentGone),
            ReadOutcome::Blind {
                ..
            } => {
                return Err(ChainRefusal::Blind {
                    pid: child.pid,
                });
            }
        };
        if again.parent != parent.pid || again.started != child.started {
            return Err(ChainRefusal::ParentChanged {
                recorded: child.parent,
                found: again.parent,
            });
        }
        let mut seen_before: bool = false;
        for seen in &ancestors {
            if seen.pid == parent.pid {
                seen_before = true;
                break;
            }
        }
        if seen_before {
            return Err(ChainRefusal::TooDeep);
        }
        ancestors.push(parent.clone());
        child = parent;
    }
    if !reached_the_first_process {
        return Err(ChainRefusal::TooDeep);
    }
    return Ok(ancestors);
}

/// What:
///  Walk from the command that asked to the first process.
/// Why:
///  The public entry takes any reader implementing `Fn`,
///  and the checked walk carries the trait bound.
pub fn walk_the_caller_chain<Read>(
    read: Read,
    identity: &CallerIdentity,
) -> Result<CallerChain, ChainRefusal>
where
    Read: Fn(i32) -> ReadOutcome,
{
    return walk_the_caller_chain_checked(read, identity);
}

/// What:
///  Whether the command that asked still lives,
///  as a value the signal stage reads.
pub(super) trait CallerStillLives {
    /// Whether the command that asked still lives.
    fn still_lives(&self) -> bool;
}

impl<F: Fn() -> bool> CallerStillLives for F {
    fn still_lives(&self) -> bool {
        return (self)();
    }
}

/// What:
///  The pinned process that asked,
///  read as the proof the command still lives.
pub(super) struct TheRequesterAlive<'a> {
    /// The pinned process that asked.
    pub(super) requester: &'a PinnedMember,
}

impl CallerStillLives for TheRequesterAlive<'_> {
    fn still_lives(&self) -> bool {
        return !self.requester.has_ended();
    }
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "caller_chain_walk_tests.rs"]
mod tests;

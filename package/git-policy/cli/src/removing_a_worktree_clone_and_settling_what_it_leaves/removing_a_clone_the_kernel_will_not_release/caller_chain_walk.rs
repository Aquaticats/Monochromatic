//! What:
//!  The walk from the command that asked for a forced removal to the first
//!  process,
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
//!  The walk stops at the first process because nothing above it is a process
//!  of this machine's lifetime,
//!  and it is bounded like the crate's own `chain_ancestors`,
//!  whose loop bound
//!  guards a tree that cannot be walked rather than a depth a real chain
//!  reaches.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const chain = walkTheCallerChain(readRecord, identity);   // throws a refusal
//! chain.ancestors;   // the set the request records for the detached child
//! ```

use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::caller_property::CallerIdentity;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::process_session_record::{
    ProcessRecord,
    ReadOutcome,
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
///  The handler proves the wrapper's own identity and its recorded parent before
///  it walks,
///  and each step re-reads the child after reading the parent,
///  so a parent that ended and whose number passed to another process is caught
///  rather than spared as an ancestor.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// let child = readTheCaller(identity); const ancestors = [];
/// while (child.parent > 1) { const parent = read(child.parent); reRead(child); ancestors.push(parent); child = parent; }
/// ```
pub fn walk_the_caller_chain<Read>(
    read: Read,
    identity: &CallerIdentity,
) -> Result<CallerChain, ChainRefusal>
where
    Read: Fn(i32) -> ReadOutcome,
{
    let caller: ProcessRecord = match read(identity.pid) {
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
    let mut ancestors: Vec<ProcessRecord> = Vec::new();
    let mut child: ProcessRecord = caller.clone();
    let mut reached_the_first_process: bool = false;
    for _step in 0..MOST_ANCESTORS_ASKED_FOR {
        if child.parent <= 1 {
            reached_the_first_process = true;
            break;
        }
        let parent: ProcessRecord = match read(child.parent) {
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
        if parent.pid == identity.parent {
            // The one hop the property records is proved against its own start time, so a number a later process took
            // is not read as the wrapper's parent.
            if parent.started != identity.parent_started {
                return Err(ChainRefusal::ParentGone);
            }
        }
        let again: ProcessRecord = match read(child.pid) {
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
        if ancestors.iter().any(|seen| return seen.pid == parent.pid) {
            return Err(ChainRefusal::TooDeep);
        }
        ancestors.push(parent.clone());
        child = parent;
    }
    if !reached_the_first_process {
        return Err(ChainRefusal::TooDeep);
    }
    return Ok(CallerChain {
        caller,
        ancestors,
    });
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "caller_chain_walk_tests.rs"]
mod tests;

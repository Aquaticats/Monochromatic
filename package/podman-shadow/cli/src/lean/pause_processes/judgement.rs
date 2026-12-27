//! What:
//! Which groups of pause processes are dead.
//! Why:
//! It reads no file,
//! so every condition is one line a test can take away.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function judge(env, table: Table, named: Set<number>, scope: Scope, target?: number): Group[]
//! ```

/// What a process is to this pass.
use super::identity::Kind;
/// What the table holds.
use super::table::{
    Process,
    Table,
};
/// The environment and the scope.
use super::{
    PauseEnvironment,
    Scope,
};
/// The bound of age.
use crate::lean::age_bars::PAUSE_PROCESS_MINIMUM_AGE_SECONDS;
/// What:
///     `HashMap` and `HashSet` are the map and the set of the standard library;
///     `BTreeMap` is a map that keeps its keys sorted.
/// Why:
///     The groups come out in one order in every run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `new Map()`, `new Set()`.
/// ```
use std::collections::{
    BTreeMap,
    HashMap,
    HashSet,
};

/// Why a group stays.
/// What:
///     `enum` is one of a closed set of names.
/// Why:
///     Every reason has one wording in the summary,
///     and they are listed from the one that is said first.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Keep = 'notJoined' | 'ownNamespace' | 'named' | 'notShown' | 'otherProcess' | 'young' | 'ageUnknown'
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Keep {
    /// A command of Podman of this account stands in this run's user namespace and may join any namespace.
    NotJoined,
    /// It stands in this run's own user or mount namespace.
    OwnNamespace,
    /// An existing `pause.pid` names one of the group.
    Named,
    /// No process of the group is shown to be a pause process.
    NotShown,
    /// Something else stands in one of the group's namespaces.
    OtherProcess,
    /// One of the group is younger than the bound.
    Young,
    /// The age of one of the group was not read.
    AgeUnknown,
}

/// Reading a reason.
impl Keep {
    /// The words of the summary,
    /// which follow a count.
    pub(super) fn text(self) -> &'static str {
        // What: `match` answers one text for each name of the enum, and the compiler refuses a missing one.
        // Why: a new reason cannot be left without words.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return WORDS[keep]
        // ```
        return match self {
            Keep::NotJoined => "while a podman command has joined no namespace yet",
            Keep::OwnNamespace => "in this run's own namespaces",
            Keep::Named => "named by a pause.pid, or sharing a namespace with one that is",
            Keep::NotShown => "not shown to be a pause process",
            Keep::OtherProcess => "sharing a namespace with a process that is not a pause process",
            Keep::Young => "younger than an hour, or sharing a namespace with one that is",
            Keep::AgeUnknown => "of an age that was not read",
        };
    }
}

/// One process of a group.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(super) struct Member {
    /// The process number.
    pub(super) pid: i32,
    /// When it started,
    /// in clock ticks since the computer started.
    pub(super) started: Option<u64>,
    /// Its age,
    /// `None` when it could not be computed.
    pub(super) age_seconds: Option<u64>,
}

/// The pause processes that share namespaces.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(super) struct Group {
    /// The processes named like pause processes in it.
    pub(super) members: Vec<Member>,
    /// The namespaces it spans.
    pub(super) namespaces: Vec<String>,
    /// Why it stays,
    /// or nothing for a dead one.
    pub(super) kept: Option<Keep>,
}

/// Reading a group.
impl Group {
    /// The members by number and start time.
    pub(super) fn identities(&self) -> Vec<(i32, Option<u64>)> {
        let mut identities: Vec<(i32, Option<u64>)> = Vec::new();
        for member in &self.members {
            identities.push((member.pid, member.started));
        }
        return identities;
    }
}

/// What:
///     `fn judge(..) -> Vec<Group>` ties the processes that share a namespace into groups
///     and gives each group that holds a process named like a pause process its answer.
///     In the scope of one folder only the group holding `target` is answered.
/// Why:
///     A namespace lives while anything stands in it,
///     so what one pause process is,
///     all that share with it are.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function judge(env, table: Table, named: Set<number>, scope: Scope, target?: number): Group[]
/// ```
pub(super) fn judge(
    environment: &PauseEnvironment<'_>,
    table: &Table,
    named: &HashSet<i32>,
    scope: &Scope,
    target: Option<i32>,
) -> Vec<Group> {
    let mut groups: Vec<Group> = Vec::new();
    for tied in tie(&table.processes) {
        // The members are the processes named like pause processes; a group without one is none of this pass's business.
        let mut members: Vec<Member> = Vec::new();
        let mut holds_the_target: bool = false;
        for process in &tied {
            if process.kind == Kind::Other {
                continue;
            }
            if Some(process.pid) == target {
                holds_the_target = true;
            }
            members.push(member_of(environment, table.uptime, process));
        }
        if members.is_empty() {
            continue;
        }
        if matches!(scope, Scope::OfARuntimeFolderBeingDeleted(_)) && !holds_the_target {
            continue;
        }
        let kept: Option<Keep> = why_kept(table, named, scope, &tied, &members);
        let mut namespaces: Vec<String> = Vec::new();
        for process in &tied {
            // What: `extend_from_slice` appends copies of every name.
            // Why: the group owns its list.
            namespaces.extend_from_slice(&process.namespaces);
        }
        namespaces.sort();
        // What: `dedup` drops a value equal to the one before it.
        // Why: after sorting that leaves each name once.
        namespaces.dedup();
        groups.push(Group {
            members,
            namespaces,
            kept,
        });
    }
    return groups;
}

/// What:
///     `fn why_kept(..) -> Option<Keep>` is the reason a group stays,
///     or `None` when every condition of a dead one holds.
/// Why:
///     One line for each condition,
///     in the order a reason is named when several hold.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function whyKept(table, named, scope, tied, members): Keep | undefined
/// ```
fn why_kept(
    table: &Table,
    named: &HashSet<i32>,
    scope: &Scope,
    tied: &[&Process],
    members: &[Member],
) -> Option<Keep> {
    if table.not_joined.is_some() {
        return Some(Keep::NotJoined);
    }
    // What: four flags, each set by any process of the group.
    // Why: one pass over the group answers every condition about its processes.
    let mut shares_own: bool = false;
    let mut is_named: bool = false;
    let mut has_pause: bool = false;
    let mut has_other: bool = false;
    for process in tied {
        shares_own |= process.shares_own;
        is_named |= named.contains(&process.pid);
        has_pause |= process.kind == Kind::Pause;
        has_other |= process.kind != Kind::Pause;
    }
    if shares_own {
        return Some(Keep::OwnNamespace);
    }
    if is_named {
        return Some(Keep::Named);
    }
    if !has_pause {
        return Some(Keep::NotShown);
    }
    if has_other {
        return Some(Keep::OtherProcess);
    }
    // The maker of a folder being deleted knows that nothing will come back for it, so its age says nothing.
    if matches!(scope, Scope::OfARuntimeFolderBeingDeleted(_)) {
        return None;
    }
    let mut young: bool = false;
    for member in members {
        // What: `let Some(age) = .. else` takes the age out, or runs the block, which leaves.
        // Why: an age that was not read proves nothing.
        let Some(age) = member.age_seconds else {
            return Some(Keep::AgeUnknown);
        };
        young |= age < PAUSE_PROCESS_MINIMUM_AGE_SECONDS;
    }
    if young {
        return Some(Keep::Young);
    }
    return None;
}

/// What:
///     `fn member_of(..) -> Member` is one process with its age:
///     the seconds since the computer started less the seconds it started at.
/// Why:
///     Both count from the same moment,
///     so setting the clock of the wall changes neither.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const memberOf = (env, uptime, process): Member => ...
/// ```
fn member_of(
    environment: &PauseEnvironment<'_>,
    uptime: Option<u64>,
    process: &Process,
) -> Member {
    // What: `if let` over a pair of values that may be absent; `checked_div` answers nothing for a division by zero,
    // and `saturating_sub` stops at zero instead of wrapping around.
    // Why: an age that cannot be computed keeps the process.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const age = uptime !== undefined && started !== undefined ? Math.max(0, uptime - started / ticks) : undefined
    // ```
    let mut age_seconds: Option<u64> = None;
    if let (Some(now), Some(started)) = (uptime, process.started)
        && let Some(at) = started.checked_div(environment.ticks_per_second)
    {
        age_seconds = Some(now.saturating_sub(at));
    }
    return Member {
        pid: process.pid,
        started: process.started,
        age_seconds,
    };
}

/// What:
///     `fn tie(processes: &[Process]) -> Vec<Vec<&Process>>` puts processes that share a namespace,
///     directly or through others,
///     into one list.
///     A process with no namespace of its own (only this run's) is a list by itself.
/// Why:
///     The members of a list are judged together.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function tie(processes: Process[]): Process[][]  // union-find
/// ```
fn tie(processes: &[Process]) -> Vec<Vec<&Process>> {
    // What: `(0..len).collect()` is the list 0, 1, 2 and so on: each process starts as its own group.
    // Why: `parent[i]` names the process that `i` was put under.
    let mut parent: Vec<usize> = (0..processes.len()).collect();
    // The first process seen with each namespace.
    let mut first_with: HashMap<&str, usize> = HashMap::new();
    for (index, process) in processes.iter().enumerate() {
        for namespace in &process.namespaces {
            // What: `*entry(..).or_insert(index)` is the first index recorded for this name, recording this one when none was.
            // Why: the two processes belong together.
            let other: usize = *first_with.entry(namespace.as_str()).or_insert(index);
            let one: usize = root_of(&mut parent, index);
            let two: usize = root_of(&mut parent, other);
            parent[one] = two;
        }
    }
    let mut lists: BTreeMap<usize, Vec<&Process>> = BTreeMap::new();
    for (index, process) in processes.iter().enumerate() {
        let root: usize = root_of(&mut parent, index);
        lists.entry(root).or_default().push(process);
    }
    return lists.into_values().collect();
}

/// What:
///     `fn root_of(parent: &mut [usize], index: usize) -> usize` follows `parent` until a process that is under itself,
///     shortening the way as it goes.
/// Why:
///     Two processes are in one group when this answers the same for both.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function rootOf(parent: number[], index: number): number
/// ```
fn root_of(
    parent: &mut [usize],
    index: usize,
) -> usize {
    let mut at: usize = index;
    // A loop, so that a long chain needs no deeper call stack.
    while parent[at] != at {
        parent[at] = parent[parent[at]];
        at = parent[at];
    }
    return at;
}

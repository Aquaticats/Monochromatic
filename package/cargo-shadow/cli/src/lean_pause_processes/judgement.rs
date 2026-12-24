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

/// The environment and the scope.
use super::{
    PauseEnvironment,
    Scope,
};
/// What the table holds.
use super::table::Table;
/// The numbers that are named.
use std::collections::HashSet;

/// Why a group stays.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Keep {
    /// Not judged yet.
    NotJudged,
}

/// Reading a reason.
impl Keep {
    /// The words of the summary.
    pub(super) fn text(self) -> &'static str {
        return "not judged yet";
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
    /// Its age.
    pub(super) age_seconds: u64,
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
        return self
            .members
            .iter()
            .map(|member| return (member.pid, member.started))
            .collect();
    }
}

/// Judges nothing yet.
pub(super) fn judge(
    _environment: &PauseEnvironment<'_>,
    _table: &Table,
    _named: &HashSet<i32>,
    _scope: &Scope,
    _target: Option<i32>,
) -> Vec<Group> {
    return Vec::new();
}

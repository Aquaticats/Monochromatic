//! What:
//! The two shapes a cleanup of older copies is made of:
//! `LoserCopy`,
//! one older version of a tool in a root,
//! with the directory it sits in and the bins it really holds,
//! and `LoserPlan`,
//! what the cleanup decided for the older copies of one tool in one root:
//! the winner,
//! the copies,
//! the links to move,
//! why the copies stay or nothing when they go,
//! the `current` link that would forward to the winner's,
//! and whether the tool is a release archive.
//! Why:
//! The planning reads and the applying write pass the same record between them,
//! so what the plan decided is written once and read by both,
//! and a link's move and a copy's removal cannot disagree about the winner.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // the-shapes-a-plan-is-made-of.ts
//! export type LoserCopy = { version: string; directory: string; bins: [string, string][] };
//! export type LoserPlan = {
//!   toolId: string; root: string; winnerRoot: string; winnerVersion: string;
//!   copies: LoserCopy[]; repoints: Repoint[]; kept?: string;
//!   forward?: [string, string]; archive: boolean;
//! };
//! ```

/// Imports `PathBuf` from `std::path`,
/// the owned path type the two shapes hold,
/// whose sibling `Path` only borrows a path and could not outlive the plan.
use std::path::PathBuf;

/// Imports `Repoint` from the older copies module,
/// the record of one link and the target it should have.
use super::super::old_copies::Repoint;

/// One older version of a tool in a root that does not hold the newest copy.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LoserCopy {
    /// The version.
    pub version: String,
    /// The version's directory in the root.
    pub directory: PathBuf,
    /// Each declared bin that exists in the version,
    /// with its file.
    pub bins: Vec<(String, PathBuf)>,
}

/// What the cleanup decided for the older managed copies of one tool in one root.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LoserPlan {
    /// The id of the plan entry.
    pub tool_id: String,
    /// The toolchain root that holds the older copies.
    pub root: PathBuf,
    /// The toolchain root that holds the newest copy.
    pub winner_root: PathBuf,
    /// The newest version,
    /// the one that runs.
    pub winner_version: String,
    /// The older versions,
    /// newest first.
    pub copies: Vec<LoserCopy>,
    /// The links to move,
    /// sorted.
    pub repoints: Vec<Repoint>,
    /// Why the older copies stay,
    /// or `None` when they are removed once the links moved.
    pub kept: Option<String>,
    /// The `current` link of the root and the winner's `current` link it will forward to,
    /// used when no finished version outside the planned older copies remains,
    /// whether those copies are removed now or kept only for a running process
    /// (`emptied_by` asks again when the plan is applied).
    pub forward: Option<(PathBuf, PathBuf)>,
    /// Whether the tool is a release archive (its downloads go with its versions).
    pub archive: bool,
}

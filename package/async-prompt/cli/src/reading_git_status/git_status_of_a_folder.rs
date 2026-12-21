//! What:
//! The values the `git-status` segment needs from one `git status` call:
//! the branch head,
//! its upstream with ahead and behind counts,
//! the stash count,
//! and counts of staged,
//! changed,
//! renamed,
//! deleted,
//! conflicted and untracked entries.
//! Why:
//! The parser builds these values and later layout code reads them;
//! this file writes no prompt text,
//! because the design leaves symbols and colours undecided.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // reading_git_status/git_status_of_a_folder.ts
//! type GitStatus = {
//!   branch: GitBranchStatus;
//!   stashCount: number;
//!   staged: number;
//!   changed: number;
//!   renamed: number;
//!   deleted: number;
//!   conflicted: number;
//!   untracked: number;
//! };
//! type GitBranchStatus = { head: GitBranchHead; upstream?: GitUpstream };
//! type GitBranchHead =
//!   | { kind: 'on-branch'; name: string }
//!   | { kind: 'detached' }
//!   | { kind: 'unknown' };
//! type GitUpstream = { name: string; aheadBehind?: GitAheadAndBehind };
//! type GitAheadAndBehind = { ahead: number; behind: number };
//! ```

/// What:
/// What `git status --porcelain=v2 --branch` reports for the current branch.
/// Why:
/// The status segment's branch line replaces what reading `HEAD` gave,
/// and a repository that keeps its references in reftable has no branch name in `HEAD`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type GitBranchStatus = { head: GitBranchHead; upstream?: GitUpstream };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GitBranchStatus {
    /// What:
    /// The branch name from `# branch.head`,
    /// or the detached or unknown marker.
    /// Why:
    /// `git-branch` shows the branch name and later code compares this line with `HEAD`'s answer.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const head: GitBranchHead = { kind: 'on-branch', name: 'main' };
    /// ```
    pub head: GitBranchHead,

    /// What:
    /// The upstream branch's name and its ahead and behind counts,
    /// when one is set.
    /// Why:
    /// the segment shows the branch's relation to the branch it tracks,
    /// and Git omits both headers on a branch with no present upstream.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const upstream: GitUpstream | undefined = undefined;
    /// ```
    pub upstream: Option<GitUpstream>,
}

/// What:
/// What the branch head header names:
/// a branch,
/// a detached head,
/// or an unknown head.
/// Why:
/// Git prints `(detached)` and `(unknown)` as literal words in the branch name's place,
/// and a branch itself may hold neither of those texts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type GitBranchHead =
///   | { kind: 'on-branch'; name: string }
///   | { kind: 'detached' }
///   | { kind: 'unknown' };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum GitBranchHead {
    /// A branch name after `refs/heads/`,
    /// printed raw without quoting.
    OnBranch(
        /// The branch name as Git printed it after the header's space.
        String,
    ),
    /// The literal `(detached)` Git prints when `HEAD` names no branch.
    Detached,
    /// The literal `(unknown)` Git prints when it cannot name the branch.
    Unknown,
}

/// What:
/// One upstream branch with the ahead and behind counts Git printed for it.
/// Why:
/// `# branch.upstream` carries the name and,
/// when the commit is present,
/// `# branch.ab` carries how many commits lie on each side.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type GitUpstream = { name: string; aheadBehind?: GitAheadAndBehind };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GitUpstream {
    /// What:
    /// The upstream branch name from `# branch.upstream`.
    /// `String` owns the text because the parsed status outlives the output buffer;
    /// its sibling `&str` would borrow from bytes that are dropped after parsing.
    /// Why:
    /// The prompt shows which branch the current branch tracks.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const name: string = 'origin/main';
    /// ```
    pub name: String,

    /// What:
    /// How many commits are ahead of and behind the upstream branch.
    /// `None` when Git printed `+? -?` or omitted `# branch.ab`.
    /// Why:
    /// Git omits counts when it did not compute them or the upstream commit is absent.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const aheadBehind: GitAheadAndBehind | undefined = undefined;
    /// ```
    pub ahead_behind: Option<GitAheadAndBehind>,
}

/// What:
/// The two commit counts from `# branch.ab +<ahead> -<behind>`.
/// Why:
/// The prompt shows how far the branch is ahead of and behind its upstream.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type GitAheadAndBehind = { ahead: number; behind: number };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GitAheadAndBehind {
    /// What:
    /// How many commits the branch holds that its upstream does not.
    /// `usize` is the whole number type `parse` and collection lengths use on this platform;
    /// its siblings `u32`,
    /// `u64` and `i32` would need conversions at those boundaries.
    /// Why:
    /// The prompt needs the count for the branch's ahead marker.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const ahead: number = 1;
    /// ```
    pub ahead: usize,

    /// What:
    /// How many commits the upstream holds that the branch does not.
    /// `usize` is used for the same reason as `ahead`.
    /// Why:
    /// The prompt needs the count for the branch's behind marker.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const behind: number = 0;
    /// ```
    pub behind: usize,
}

/// What:
/// Everything the `git-status` segment takes from one completed status call.
/// Why:
/// The worker passes this one record to the segment instead of text,
/// since symbols and colours are not chosen.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type GitStatus = {
///   branch: GitBranchStatus;
///   stashCount: number;
///   staged: number;
///   changed: number;
///   renamed: number;
///   deleted: number;
///   conflicted: number;
///   untracked: number;
/// };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GitStatus {
    /// What:
    /// The branch head and upstream headers of the call.
    /// Why:
    /// The branch segment's status line carries the branch and tracking information.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const branch: GitBranchStatus = { head: { kind: 'on-branch', name: 'main' } };
    /// ```
    pub branch: GitBranchStatus,

    /// What:
    /// How many stash entries Git's reflog for `refs/stash` holds;
    /// zero when Git omitted the `# stash` header.
    /// `usize` counts reflog entries and matches the other counts here;
    /// its siblings `u32`,
    /// `u64` and `i32` would only add conversions.
    /// Why:
    /// The segment shows a stash marker when entries exist.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const stashCount: number = 0;
    /// ```
    pub stash_count: usize,

    /// What:
    /// How many entries have an index-side status other than unchanged,
    /// including additions,
    /// modifications,
    /// type changes,
    /// renames,
    /// copies and deletions.
    /// `usize` counts entries and matches the parser's collection counts.
    /// Why:
    /// The segment shows a staged marker when the index holds changes,
    /// while renamed and deleted entries also have their own counts.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const staged: number = 0;
    /// ```
    pub staged: usize,

    /// What:
    /// How many entries have a working-tree-side status other than unchanged,
    /// including additions,
    /// modifications,
    /// type changes,
    /// renames,
    /// copies and deletions.
    /// `usize` is used for the same reason as `staged`.
    /// Why:
    /// The segment shows a changed marker when the working tree holds changes,
    /// while renamed and deleted entries also have their own counts.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const changed: number = 0;
    /// ```
    pub changed: usize,

    /// What:
    /// How many rename or copy entries Git printed,
    /// on either side.
    /// `usize` is used for the same reason as `staged`.
    /// Why:
    /// The segment shows a rename marker when Git detected a rename or copy.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const renamed: number = 0;
    /// ```
    pub renamed: usize,

    /// What:
    /// How many entries hold a deletion on either the index or working-tree side.
    /// `usize` is used for the same reason as `staged`.
    /// Why:
    /// The segment shows a deleted marker when tracked files are gone.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const deleted: number = 0;
    /// ```
    pub deleted: usize,

    /// What:
    /// How many unmerged entries Git printed as `u` lines.
    /// `usize` is used for the same reason as `staged`.
    /// Why:
    /// The segment shows a conflict marker when a merge or other operation is unmerged.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const conflicted: number = 0;
    /// ```
    pub conflicted: usize,

    /// What:
    /// How many untracked entries Git printed as `?` lines.
    /// `usize` is used for the same reason as `staged`.
    /// Why:
    /// The segment shows an untracked marker when files are neither tracked nor ignored.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const untracked: number = 0;
    /// ```
    pub untracked: usize,
}

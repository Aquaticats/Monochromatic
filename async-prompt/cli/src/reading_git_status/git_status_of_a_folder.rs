//! What:
//! The values the `git-status` segment needs from one `git status` call:
//! the branch head,
//! its upstream with ahead and behind counts,
//! the stash count,
//! and counts of staged,
//! modified,
//! renamed,
//! deleted,
//! conflicted,
//! untracked and type-changed entries,
//! counted the way Starship 1.28.0's `git_status` module counts them.
//! Why:
//! The parser builds these values and later result text code reads them;
//! this file writes no prompt text,
//! because the segment's symbols live in the result text and rendering steps.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // reading_git_status/git_status_of_a_folder.ts
//! type GitStatus = {
//!   branch: GitBranchStatus;
//!   stashCount: number;
//!   staged: number;
//!   modified: number;
//!   renamed: number;
//!   deleted: number;
//!   conflicted: number;
//!   untracked: number;
//!   typeChanged: number;
//! };
//! type GitBranchStatus = { head: GitBranchHead; commitId?: string; upstream?: GitUpstream };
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
/// type GitBranchStatus = { head: GitBranchHead; commitId?: string; upstream?: GitUpstream };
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
    /// The full id of the commit from `# branch.oid`,
    /// or `None` in a repository with no commit yet.
    /// Why:
    /// A detached head has no branch name,
    /// so `git-branch` shows the start of this id.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const commitId: string | undefined = '9c1185a5c5e9fc54612808977ee8f548b2258d31';
    /// ```
    pub commit_id: Option<String>,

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
/// so result text code can map each count to Starship's default symbol.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type GitStatus = {
///   branch: GitBranchStatus;
///   stashCount: number;
///   staged: number;
///   modified: number;
///   renamed: number;
///   deleted: number;
///   conflicted: number;
///   untracked: number;
///   typeChanged: number;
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
    /// How many entries Starship 1.28.0 counts as staged:
    /// index-side additions,
    /// modifications and type changes.
    /// Deleted,
    /// renamed and copied index entries are not counted here,
    /// matching `RepoStatus::parse_normal_status` at `src/modules/git_status.rs:741-744`.
    /// `usize` counts entries and matches the parser's collection counts.
    /// Why:
    /// Starship's default `staged` symbol `+` shows for these entries only,
    /// while a staged deletion shows only `✘` and a staged rename shows only `»`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const staged: number = 0;
    /// ```
    pub staged: usize,

    /// What:
    /// How many entries Starship 1.28.0 counts as modified:
    /// working-tree modifications and additions.
    /// Working-tree deletions are counted under `deleted` and working-tree type changes under `type_changed`,
    /// matching `src/modules/git_status.rs:741-744`.
    /// `usize` is used for the same reason as `staged`.
    /// Why:
    /// Starship's default `modified` symbol `!` shows for these entries only.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const modified: number = 0;
    /// ```
    pub modified: usize,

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
    /// How many deletion sides appear in the index or working tree together,
    /// matching Starship 1.28.0's `worktree_deleted + index_deleted`.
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

    /// What:
    /// How many entries have a working-tree type change,
    /// Starship 1.28.0's `typechanged` count,
    /// from working-tree `T` statuses only.
    /// `usize` is used for the same reason as `staged`.
    /// Why:
    /// Starship's default `typechanged` symbol is empty,
    /// so a type change alone draws nothing while an index-side type change counts as staged.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const typeChanged: number = 0;
    /// ```
    pub type_changed: usize,
}

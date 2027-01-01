//! What:
//! Turns a slow segment's finished value into the result text its rewrites leave.
//! Why:
//! The results folder holds one text for each segment,
//! after every rewrite has run,
//! so no raw Google Cloud account is ever written there.
//! The `git-status` result text uses Starship 1.28.0's default status marks and order,
//! and the Google Cloud result joins its account and region with one space.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function branchTextFromStatus(status: GitStatus): string | undefined;
//! function gitStatusText(status: GitStatus): string;
//! function gcloudText(configuration: Configuration, values: GoogleCloudAccountAndRegion): string | undefined;
//! function textAfterRewrite(rewrite: CompiledRewrite | undefined, text: string): string;
//! ```

/// Import the parsed Git status values.
/// What:
/// `GitStatus` is the record the porcelain v2 parser returns,
/// and `GitBranchHead` says whether its branch has a name,
/// is a detached head or is unknown.
/// Why:
/// The `git-status` result text maps its counts and upstream relation to Starship's default symbols,
/// and the `git-branch` result text is the branch the same answer names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GitBranchHead, GitStatus } from '../reading_git_status/git_status_of_a_folder.ts';
/// ```
use crate::reading_git_status::git_status_of_a_folder::{
    GitBranchHead,
    GitStatus,
};

/// Import what `HEAD` says and how long a shown commit id is.
/// What:
/// `BranchFromHead` is the branch name or short commit id read from the `HEAD` file,
/// and `SHORT_OBJECT_ID_LENGTH` is how many characters of a commit id are shown.
/// Why:
/// A detached head must read the same whether the `HEAD` file or `git status` gave it,
/// and the two answers are compared as the text a person sees.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type BranchFromHead, SHORT_OBJECT_ID_LENGTH } from '../reading_what_is_known_at_once/reading_the_branch_from_head.ts';
/// ```
use crate::reading_what_is_known_at_once::reading_the_branch_from_head::{
    BranchFromHead,
    SHORT_OBJECT_ID_LENGTH,
};

/// Import the prepared configuration's types.
/// What:
/// `CompiledRewrite` is one compiled rewrite,
/// `Configuration` holds every prepared segment and the account masking,
/// and `GCLOUD_REGION_VALUE` is the name a rewrite uses for `gcloud`'s region.
/// Why:
/// The account is masked through the configuration,
/// the region uses its own rewrite when one targets it,
/// and other segments apply their single rewrite.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CompiledRewrite, Configuration, GCLOUD_REGION_VALUE } from '../reading_the_configuration/configuration_ready_to_use.ts';
/// ```
use crate::reading_the_configuration::configuration_ready_to_use::{
    CompiledRewrite,
    Configuration,
    GCLOUD_REGION_VALUE,
};

/// Import the resolved Google Cloud values.
/// What:
/// `GoogleCloudAccountAndRegion` holds the optional account and region texts `gcloud` resolves.
/// Why:
/// The `gcloud` result text is made from whichever of the two values is known.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GoogleCloudAccountAndRegion } from '../reading_the_google_cloud_account_and_region/account_and_region.ts';
/// ```
use crate::reading_the_google_cloud_account_and_region::account_and_region::GoogleCloudAccountAndRegion;

/// Import the function that replaces hidden characters with visible names.
/// What:
/// `visible` returns a copy of a text where control and hidden characters show as names instead.
/// Why:
/// A branch name and a Google Cloud value are text nobody vetted,
/// and the design puts visible names in place before layout.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { visible } from '../making_text_safe_for_a_shell_and_a_terminal/visible_text_for_a_terminal.ts';
/// ```
use crate::making_text_safe_for_a_shell_and_a_terminal::visible_text_for_a_terminal::visible;

/// What:
/// Starship 1.28.0's default `git_status.conflicted` mark `=`,
/// from `src/configs/git_status.rs:50` at tag `v1.28.0`.
/// Why:
/// The result text uses this mark when the parser counted an unmerged entry.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CONFLICTED_MARK = '=';
/// ```
const STARSHIP_CONFLICTED_MARK: &str = "=";

/// What:
/// The mark Starship 1.28.0's default `git_status.stashed` value draws,
/// from `src/configs/git_status.rs:45` at tag `v1.28.0` where `"\\$"` escapes the dollar for the formatter.
/// Why:
/// The result text uses this mark when the parser read at least one stash entry.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const STASHED_MARK = '$';
/// ```
const STARSHIP_STASHED_MARK: &str = "$";

/// What:
/// Starship 1.28.0's default `git_status.deleted` mark `✘`,
/// from `src/configs/git_status.rs:51` at tag `v1.28.0`.
/// Why:
/// The result text uses this mark when the parser counted a deleted side.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DELETED_MARK = '✘';
/// ```
const STARSHIP_DELETED_MARK: &str = "✘";

/// What:
/// Starship 1.28.0's default `git_status.renamed` mark `»`,
/// from `src/configs/git_status.rs:52` at tag `v1.28.0`.
/// Why:
/// The result text uses this mark when the parser counted a rename or copy.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RENAMED_MARK = '»';
/// ```
const STARSHIP_RENAMED_MARK: &str = "»";

/// What:
/// Starship 1.28.0's default `git_status.modified` mark `!`,
/// from `src/configs/git_status.rs:53` at tag `v1.28.0`.
/// Why:
/// The result text uses this mark when the parser counted a modified working-tree entry.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MODIFIED_MARK = '!';
/// ```
const STARSHIP_MODIFIED_MARK: &str = "!";

/// What:
/// Starship 1.28.0's default `git_status.staged` mark `+`,
/// from `src/configs/git_status.rs:54` at tag `v1.28.0`.
/// Why:
/// The result text uses this mark when the parser counted a staged index entry.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const STAGED_MARK = '+';
/// ```
const STARSHIP_STAGED_MARK: &str = "+";

/// What:
/// Starship 1.28.0's default `git_status.untracked` mark `?`,
/// from `src/configs/git_status.rs:55` at tag `v1.28.0`.
/// Why:
/// The result text uses this mark when the parser counted an untracked entry.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const UNTRACKED_MARK = '?';
/// ```
const STARSHIP_UNTRACKED_MARK: &str = "?";

/// What:
/// Starship 1.28.0's default `git_status.ahead` mark `⇡`,
/// from `src/configs/git_status.rs:46` at tag `v1.28.0`.
/// Why:
/// The result text uses this mark when the branch is ahead of its upstream only.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const AHEAD_MARK = '⇡';
/// ```
const STARSHIP_AHEAD_MARK: &str = "⇡";

/// What:
/// Starship 1.28.0's default `git_status.behind` mark `⇣`,
/// from `src/configs/git_status.rs:47` at tag `v1.28.0`.
/// Why:
/// The result text uses this mark when the branch is behind its upstream only.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BEHIND_MARK = '⇣';
/// ```
const STARSHIP_BEHIND_MARK: &str = "⇣";

/// What:
/// Starship 1.28.0's default `git_status.diverged` mark `⇕`,
/// from `src/configs/git_status.rs:49` at tag `v1.28.0`.
/// Why:
/// The result text uses this mark when the branch has commits both ahead of and behind its upstream.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DIVERGED_MARK = '⇕';
/// ```
const STARSHIP_DIVERGED_MARK: &str = "⇕";

/// What:
/// Builds the result text for one completed `git status` answer in Starship 1.28.0's default look.
/// Why:
/// The result folder stores the marks inside Starship's brackets,
/// using its default `git_status` symbols in its `ALL_STATUS_FORMAT` order
/// (`src/modules/git_status.rs:14-15` at tag `v1.28.0`),
/// so the owner's prompt reads as Starship draws it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function gitStatusText(status: GitStatus): string {
///   let text = '';
///   if (status.conflicted !== 0) text += '=';
///   if (status.stashCount !== 0) text += '$';
///   if (status.deleted !== 0) text += '✘';
///   if (status.renamed !== 0) text += '»';
///   if (status.modified !== 0) text += '!';
///   // Starship's default typechanged symbol is empty.
///   if (status.staged !== 0) text += '+';
///   if (status.untracked !== 0) text += '?';
///   const counts = status.branch.upstream?.aheadBehind;
///   if (counts !== undefined) {
///     if (counts.ahead > 0 && counts.behind > 0) text += '⇕';
///     else if (counts.ahead > 0) text += '⇡';
///     else if (counts.behind > 0) text += '⇣';
///   }
///   return text;
/// }
/// ```
pub fn git_status_text(status: &GitStatus) -> String {
    // What:
    // `String::new()` makes an empty growable text buffer that this function owns.
    // Its sibling `&str` cannot grow, while `Vec<String>` would need a final join.
    // Why:
    // Starship appends every nonzero status mark and the upstream mark into one short text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let text = '';
    // ```
    let mut text: String = String::new();
    // What:
    // `status.conflicted != 0` tests whether the parser counted an unmerged entry.
    // Why:
    // Starship's `ALL_STATUS_FORMAT` starts with `$conflicted`, drawn as `=`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (status.conflicted !== 0) text += '=';
    // ```
    if status.conflicted != 0 {
        // What:
        // `text.push_str(STARSHIP_CONFLICTED_MARK)` appends the borrowed literal mark to the owned text.
        // Why:
        // The mark joins the result text in Starship's status order.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // text += '=';
        // ```
        text.push_str(STARSHIP_CONFLICTED_MARK);
    }
    // What:
    // `status.stash_count != 0` tests whether the repository holds at least one stash entry.
    // Why:
    // Starship draws `$` next after `$conflicted` when stashes exist.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (status.stashCount !== 0) text += '$';
    // ```
    if status.stash_count != 0 {
        // `push_str` appends the stashed mark to the result text.
        text.push_str(STARSHIP_STASHED_MARK);
    }
    // What:
    // `status.deleted != 0` tests whether the parser counted any deleted side.
    // Why:
    // Starship draws `✘` next after `$stashed` when files are deleted.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (status.deleted !== 0) text += '✘';
    // ```
    if status.deleted != 0 {
        // `push_str` appends the deleted mark to the result text.
        text.push_str(STARSHIP_DELETED_MARK);
    }
    // What:
    // `status.renamed != 0` tests whether the parser counted a rename or copy.
    // Why:
    // Starship draws `»` next after `$deleted` when entries were renamed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (status.renamed !== 0) text += '»';
    // ```
    if status.renamed != 0 {
        // `push_str` appends the renamed mark to the result text.
        text.push_str(STARSHIP_RENAMED_MARK);
    }
    // What:
    // `status.modified != 0` tests whether the parser counted a modified working-tree entry.
    // Why:
    // Starship draws `!` next after `$renamed` when the working tree holds modifications.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (status.modified !== 0) text += '!';
    // ```
    if status.modified != 0 {
        // `push_str` appends the modified mark to the result text.
        text.push_str(STARSHIP_MODIFIED_MARK);
    }
    // What:
    // The parser's `type_changed` count has no mark here because Starship 1.28.0's default
    // `git_status.typechanged` value is empty (`src/configs/git_status.rs:56` at tag `v1.28.0`).
    // Why:
    // A working-tree type change alone draws nothing in Starship's default look.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // // typechanged is '' by default, so it appends nothing.
    // ```
    // What:
    // `status.staged != 0` tests whether the parser counted a staged index entry.
    // Why:
    // Starship draws `+` next after `$typechanged` when the index holds additions, modifications or type changes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (status.staged !== 0) text += '+';
    // ```
    if status.staged != 0 {
        // `push_str` appends the staged mark to the result text.
        text.push_str(STARSHIP_STAGED_MARK);
    }
    // What:
    // `status.untracked != 0` tests whether the parser counted an untracked entry.
    // Why:
    // Starship draws `?` last among the file-status marks when untracked files exist.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (status.untracked !== 0) text += '?';
    // ```
    if status.untracked != 0 {
        // `push_str` appends the untracked mark to the result text.
        text.push_str(STARSHIP_UNTRACKED_MARK);
    }
    // What:
    // `if let Some(upstream) = &status.branch.upstream` borrows the optional upstream record;
    // `if let Some(ahead_behind) = &upstream.ahead_behind` then borrows its optional counts.
    // Why:
    // Starship draws an ahead, behind or diverged mark only when both counts were computed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (status.branch.upstream?.aheadBehind !== undefined) { ... }
    // ```
    if let Some(upstream) = &status.branch.upstream {
        // What:
        // `if let Some(ahead_behind) = &upstream.ahead_behind` borrows the optional count pair.
        // Why:
        // Git omits the counts when it could not compute them, and then Starship draws no branch mark.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (upstream.aheadBehind !== undefined) { ... }
        // ```
        if let Some(ahead_behind) = &upstream.ahead_behind {
            // What:
            // `ahead_behind.ahead > 0 && ahead_behind.behind > 0` tests whether both sides hold commits.
            // Why:
            // Starship's first branch case draws the diverged mark for that state.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (counts.ahead > 0 && counts.behind > 0) text += '⇕';
            // ```
            if ahead_behind.ahead > 0 && ahead_behind.behind > 0 {
                // `push_str` appends the diverged mark to the result text.
                text.push_str(STARSHIP_DIVERGED_MARK);
            }
            // What:
            // `else if ahead_behind.ahead > 0` takes the ahead-only case because the both-positive branch failed.
            // Why:
            // Here behind is zero, so Starship draws `⇡` for a branch ahead of its upstream only.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // else if (counts.ahead > 0) text += '⇡';
            // ```
            else if ahead_behind.ahead > 0 {
                // `push_str` appends the ahead mark to the result text.
                text.push_str(STARSHIP_AHEAD_MARK);
            }
            // What:
            // `else if ahead_behind.behind > 0` takes the behind-only case when ahead is zero.
            // Why:
            // Starship draws `⇣` for a branch behind its upstream only.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // else if (counts.behind > 0) text += '⇣';
            // ```
            else if ahead_behind.behind > 0 {
                // `push_str` appends the behind mark to the result text.
                text.push_str(STARSHIP_BEHIND_MARK);
            }
            // What:
            // When both counts are zero, Starship's default `up_to_date` value is empty,
            // so this level branch adds no mark.
            // Why:
            // A clean tree level with its upstream draws no segment at all.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // // up_to_date is '' by default.
            // ```
        }
    }
    // What:
    // `return text;` hands the owned result text back to the caller.
    // Why:
    // The caller stores or rewrites this one result text for `git-status`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return text;
    // ```
    return text;
}

/// What:
/// Gives the text `git-branch` shows for the branch a finished `git status` names,
/// when that differs from what the `HEAD` file gave.
/// `status` is the finished answer;
/// `from_head` is what the prompt already shows,
/// or `None` when `HEAD` named no branch.
/// `None` means the prompt already shows the right text,
/// or that Git could not name the branch either.
/// Why:
/// A repository that keeps its references in reftable holds only a placeholder in `HEAD`,
/// so Git's own answer is the first to name the branch there.
/// Where both agree no result is written,
/// so an ordinary repository gets no extra repaint.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function branchTextWhereStatusDiffersFromHead(status: GitStatus, fromHead: BranchFromHead | undefined): string | undefined {
///   const named = status.branch.head.kind === 'on-branch' ? status.branch.head.name
///     : status.branch.head.kind === 'detached' ? status.branch.commitId?.slice(0, 7)
///     : undefined;
///   const shown = fromHead?.kind === 'on-branch' ? fromHead.name : fromHead?.shortObjectId;
///   return named === shown ? undefined : named;
/// }
/// ```
pub fn branch_text_where_status_differs_from_head(
    status: &GitStatus,
    from_head: Option<&BranchFromHead>,
) -> Option<String> {
    // What:
    // `match` picks the name of a branch, or the first characters of a detached head's commit id.
    // `.as_deref()` borrows the optional id, `.and_then` goes on only when there is one,
    // and `.get(..n)` borrows its first characters, or nothing when the id is shorter than that.
    // Why:
    // Those are the two texts `git-branch` can show.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const named = head.kind === 'on-branch' ? head.name : head.kind === 'detached' ? commitId?.slice(0, 7) : undefined;
    // ```
    let named_by_status: Option<&str> = match &status.branch.head {
        GitBranchHead::OnBranch(name) => Some(name.as_str()),
        GitBranchHead::Detached => status
            .branch
            .commit_id
            .as_deref()
            .and_then(|id| return id.get(..SHORT_OBJECT_ID_LENGTH)),
        GitBranchHead::Unknown => None,
    };
    // `.map` turns either variant of what `HEAD` gave into the text the prompt shows for it.
    let shown_from_head: Option<&str> = from_head.map(|branch| match branch {
        BranchFromHead::OnBranch(name) => return name.as_str(),
        BranchFromHead::DetachedAtShortObjectId(id) => return id.as_str(),
    });
    // The same text on both sides leaves the prompt as it is.
    if named_by_status == shown_from_head {
        return None;
    }
    // `visible` copies the name with every control or hidden character spelled out.
    return named_by_status.map(visible);
}

/// What:
/// Builds the result text for `gcloud` after the account is masked and the region rewrite runs.
/// `Option<String>` is either an owned text or nothing when neither value is known;
/// its sibling `String` alone could not tell no value from an empty result,
/// and `Result<String, Error>` would call an absent value a failure.
/// Why:
/// The design says the segment shows only the value that is known,
/// and the raw account must never reach the result folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function gcloudText(configuration: Configuration, values: GoogleCloudAccountAndRegion): string | undefined {
///   const pieces: string[] = [];
///   if (values.account !== undefined) pieces.push(visible(configuration.maskAccount(values.account)));
///   if (values.region !== undefined) {
///     const rewrite = configuration.segments.get('gcloud')?.rewrite;
///     const text = rewrite?.value === GCLOUD_REGION_VALUE ? rewrite.apply(values.region) : values.region;
///     pieces.push(visible(text));
///   }
///   return pieces.length === 0 ? undefined : pieces.join(' ');
/// }
/// ```
pub fn gcloud_text(
    configuration: &Configuration,
    values: &GoogleCloudAccountAndRegion,
) -> Option<String> {
    // What:
    // `Vec::new()` starts the list of value texts this segment will show.
    // Why:
    // An account, a region or both may be known and appear in order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const pieces: string[] = [];
    // ```
    let mut pieces: Vec<String> = Vec::new();
    // What:
    // `if let Some(account) = &values.account` borrows the account text when one is known.
    // Why:
    // An unset account contributes nothing, and a set one is masked before anything is written.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (values.account !== undefined) { ... }
    // ```
    if let Some(account) = &values.account {
        // `configuration.mask_account(account)` returns the owned masked text,
        // honoring an explicit unmasking or failing closed to stars of the same length.
        let masked_account: String = configuration.mask_account(account);
        // `visible(&masked_account)` borrows the masked text and returns an owned safe copy.
        pieces.push(visible(&masked_account));
    }
    // What:
    // `if let Some(region) = &values.region` borrows the region text when one is known.
    // Why:
    // An unset region contributes nothing, and a region rewrite applies only to the region.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (values.region !== undefined) { ... }
    // ```
    if let Some(region) = &values.region {
        // What:
        // `.get("gcloud")` finds the gcloud settings and `.and_then(...)` borrows the optional rewrite.
        // The closure's `return` hands back the borrowed rewrite or `None`.
        // Why:
        // The compiled rewrite on `gcloud` targets either the account or the region,
        // and only a rewrite naming the region applies to it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const rewrite = configuration.segments.get('gcloud')?.rewrite;
        // ```
        let region_rewrite: Option<&CompiledRewrite> = configuration
            .segments
            .get("gcloud")
            .and_then(|settings| return settings.rewrite.as_ref());
        // What:
        // `let region_text: String` holds the owned region text after its rewrite, if one applies.
        // Why:
        // Both branches give one text to make visible next.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let regionText: string;
        // ```
        let region_text: String = match region_rewrite {
            // What:
            // `Some(rewrite)` borrows a compiled rewrite; `.value.as_deref() == Some(GCLOUD_REGION_VALUE)` checks it names the region.
            // Why:
            // An account rewrite must never be applied a second time to the region.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (rewrite.value === GCLOUD_REGION_VALUE) regionText = rewrite.apply(region);
            // ```
            Some(rewrite) if rewrite.value.as_deref() == Some(GCLOUD_REGION_VALUE) => {
                rewrite.apply(region)
            }
            // What:
            // Any other case, including no rewrite, keeps the region as it was resolved.
            // `.clone()` copies the borrowed region into an owned text.
            // Why:
            // Only a rewrite whose `value` is `region` changes it.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // else regionText = region;
            // ```
            _other_case => region.clone(),
        };
        // `visible(&region_text)` borrows the region result and returns an owned safe copy.
        pieces.push(visible(&region_text));
    }
    // What:
    // `if pieces.is_empty()` checks whether neither value was known.
    // Why:
    // The design says the segment shows only known values, so with none there is no result.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (pieces.length === 0) return undefined;
    // ```
    if pieces.is_empty() {
        // What:
        // `None` is the absent case of `Option`, here meaning no result text.
        // Why:
        // The worker writes no result file for a segment with no value.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return undefined;
        // ```
        return None;
    }
    // What:
    // `Some(pieces.join(" "))` joins the known value texts and wraps the owned result as present.
    // Why:
    // The result folder needs the one text this segment shows.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return pieces.join(' ');
    // ```
    return Some(pieces.join(" "));
}

/// What:
/// Applies one segment's optional rewrite to its result text.
/// `Option<&CompiledRewrite>` borrows the compiled rewrite when present;
/// its sibling `Option<CompiledRewrite>` would move the rewrite out of the settings.
/// Why:
/// A tool version and a Git status text become the result after their configured rewrite.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function textAfterRewrite(rewrite: CompiledRewrite | undefined, text: string): string {
///   return rewrite === undefined ? text : rewrite.apply(text);
/// }
/// ```
pub fn text_after_rewrite(
    rewrite: Option<&CompiledRewrite>,
    text: String,
) -> String {
    // What:
    // `match rewrite` reads the optional borrowed rewrite.
    // Why:
    // A segment without a rewrite keeps its text unchanged.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // switch (rewrite) { ... }
    // ```
    match rewrite {
        // What:
        // `Some(compiled)` borrows the compiled rewrite; `&text` lends the text to `apply`.
        // Why:
        // The rewrite returns a new owned text with every match replaced.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return compiled.apply(text);
        // ```
        Some(compiled) => return compiled.apply(&text),
        // What:
        // `None` means the segment configured no rewrite.
        // Why:
        // The owned text moves straight to the caller.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return text;
        // ```
        None => return text,
    }
}

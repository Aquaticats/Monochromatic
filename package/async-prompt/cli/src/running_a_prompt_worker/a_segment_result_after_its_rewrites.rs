//! What:
//! Turns a slow segment's finished value into the result text its rewrites leave.
//! Why:
//! The results folder holds one text for each segment,
//! after every rewrite has run,
//! so no raw Google Cloud account is ever written there.
//! The design leaves symbols and the text between a segment's values undecided,
//! so the Git status text and the separator between the Google Cloud account and region
//! are plain choices named here until the layout and segment text piece settles them.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function gitStatusText(status: GitStatus): string;
//! function gcloudText(configuration: Configuration, values: GoogleCloudAccountAndRegion): string | undefined;
//! function textAfterRewrite(rewrite: CompiledRewrite | undefined, text: string): string;
//! ```

/// Import the parsed Git status values.
/// What:
/// `GitStatus` and `GitBranchHead` are the records
/// the porcelain v2 parser returns.
/// Why:
/// The `git-status` result text shows these values,
/// and the design leaves colours and symbols out until later.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GitStatus, GitBranchHead } from '../reading_git_status/git_status_of_a_folder.ts';
/// ```
use crate::reading_git_status::git_status_of_a_folder::{
    GitBranchHead,
    GitStatus,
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
/// Adds one count to the list of result pieces when the count is not zero.
/// What in detail:
/// `pieces` is borrowed for change because the caller keeps the list,
/// `label` is the borrowed field name,
/// and `count` is the copied whole number the parser gave; `usize` is used for counts
/// (its siblings `u32` and `u64` would need conversions from the parser's `usize`).
/// Why:
/// A clean repository leaves no count word in the result,
/// while a changed repository lists every count that is not zero.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function addCount(pieces: string[], label: string, count: number): void {
///   if (count !== 0) pieces.push(`${label} ${count}`);
/// }
/// ```
fn add_count(
    pieces: &mut Vec<String>,
    label: &str,
    count: usize,
) {
    // What:
    // `count != 0` tests whether this field has anything to report.
    // Why:
    // A zero count takes no room in the segment text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (count !== 0) {
    // ```
    if count != 0 {
        // What:
        // `format!("{label} {count}")` builds one owned text piece with the field name and number.
        // Why:
        // The joined result needs an owned piece per reported field.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // pieces.push(`${label} ${count}`);
        // ```
        pieces.push(format!("{label} {count}"));
    }
}

/// What:
/// Builds the plain result text for one completed `git status` answer.
/// Why:
/// The result folder needs one text to store for `git-status`,
/// and the design leaves colours and symbols undecided,
/// so this is a plain space-separated list with the branch first.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function gitStatusText(status: GitStatus): string {
///   const pieces: string[] = [];
///   switch (status.branch.head.kind) {
///     case 'on-branch': pieces.push(visible(status.branch.head.name)); break;
///     case 'detached': pieces.push('(detached)'); break;
///     case 'unknown': pieces.push('(unknown)'); break;
///   }
///   if (status.branch.upstream) {
///     pieces.push(visible(status.branch.upstream.name));
///     if (status.branch.upstream.aheadBehind) {
///       pieces.push(`ahead ${status.branch.upstream.aheadBehind.ahead}`);
///       pieces.push(`behind ${status.branch.upstream.aheadBehind.behind}`);
///     }
///   }
///   addCount(pieces, 'stash', status.stashCount);
///   addCount(pieces, 'staged', status.staged);
///   addCount(pieces, 'changed', status.changed);
///   addCount(pieces, 'renamed', status.renamed);
///   addCount(pieces, 'deleted', status.deleted);
///   addCount(pieces, 'conflicted', status.conflicted);
///   addCount(pieces, 'untracked', status.untracked);
///   return pieces.join(' ');
/// }
/// ```
pub fn git_status_text(status: &GitStatus) -> String {
    // What:
    // `Vec::new()` makes an empty growable list of result pieces.
    // Its sibling `&[String]` could not grow and `[String; N]` cannot hold a count known at run time.
    // Why:
    // Every field present in the answer becomes one piece before the final join.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const pieces: string[] = [];
    // ```
    let mut pieces: Vec<String> = Vec::new();
    // What:
    // `match` on the borrowed branch head reads which of its three variants this repository has.
    // Why:
    // A branch name, a detached head and an unknown head each become their own text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // switch (status.branch.head.kind) { ... }
    // ```
    match &status.branch.head {
        // What:
        // `GitBranchHead::OnBranch(name)` borrows the branch name while `visible(name)` returns an owned safe copy.
        // Why:
        // A branch name is text nobody vetted, so it is made visible before it reaches the result folder.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // pieces.push(visible(status.branch.head.name));
        // ```
        GitBranchHead::OnBranch(name) => pieces.push(visible(name)),
        // What:
        // `GitBranchHead::Detached` is the variant Git prints as the literal word `(detached)`.
        // `String::from` copies that literal into an owned text piece.
        // Why:
        // The result keeps Git's own word for a detached head.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // pieces.push('(detached)');
        // ```
        GitBranchHead::Detached => pieces.push(String::from("(detached)")),
        // What:
        // `GitBranchHead::Unknown` is the variant Git prints as `(unknown)`.
        // `String::from` copies that literal into an owned text piece.
        // Why:
        // The result keeps Git's own word when Git could not name the branch.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // pieces.push('(unknown)');
        // ```
        GitBranchHead::Unknown => pieces.push(String::from("(unknown)")),
    }
    // What:
    // `if let Some(upstream) = &status.branch.upstream` borrows the optional upstream record.
    // Why:
    // Only a branch that tracks another branch has an upstream name and counts.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (status.branch.upstream !== undefined) { ... }
    // ```
    if let Some(upstream) = &status.branch.upstream {
        // `.push(visible(&upstream.name))` appends the visible upstream name.
        // `&upstream.name` lends the name to `visible` without moving it out of the record.
        pieces.push(visible(&upstream.name));
        // What:
        // `if let Some(ahead_behind) = &upstream.ahead_behind` borrows the optional counts record.
        // Why:
        // Git omits the ahead and behind counts when it could not compute them.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (upstream.aheadBehind !== undefined) {
        // ```
        if let Some(ahead_behind) = &upstream.ahead_behind {
            // What:
            // The next two lines borrow both counts and format each as a word with its number.
            // Why:
            // The result shows how far the branch is from its upstream without symbols.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // pieces.push(`ahead ${ahead_behind.ahead}`);
            // pieces.push(`behind ${ahead_behind.behind}`);
            // ```
            pieces.push(format!("ahead {}", ahead_behind.ahead));
            pieces.push(format!("behind {}", ahead_behind.behind));
        }
    }
    // What:
    // Each `add_count` call hands the list and one field name and value.
    // Why:
    // Every nonzero count becomes one piece, while zero counts take no room.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // addCount(pieces, 'stash', status.stashCount);
    // addCount(pieces, 'staged', status.staged);
    // addCount(pieces, 'changed', status.changed);
    // addCount(pieces, 'renamed', status.renamed);
    // addCount(pieces, 'deleted', status.deleted);
    // addCount(pieces, 'conflicted', status.conflicted);
    // addCount(pieces, 'untracked', status.untracked);
    // ```
    add_count(&mut pieces, "stash", status.stash_count);
    add_count(&mut pieces, "staged", status.staged);
    add_count(&mut pieces, "changed", status.changed);
    add_count(&mut pieces, "renamed", status.renamed);
    add_count(&mut pieces, "deleted", status.deleted);
    add_count(&mut pieces, "conflicted", status.conflicted);
    add_count(&mut pieces, "untracked", status.untracked);
    // What:
    // `pieces.join(" ")` borrows each piece and returns one owned text with single spaces between.
    // Why:
    // The result folder stores one text for the segment.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return pieces.join(' ');
    // ```
    return pieces.join(" ");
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

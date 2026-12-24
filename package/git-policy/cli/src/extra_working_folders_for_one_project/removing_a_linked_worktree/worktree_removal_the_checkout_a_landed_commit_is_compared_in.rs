//! What:
//!  Which checkout the ignored files of a landed worktree are compared with,
//!  and the words that name it.
//! Why:
//!  The branch the work landed on can lose its checkout after it went on into another branch,
//!  and a worktree compared with nothing then stays for good.
//!  The rule,
//!  in the order it is asked,
//!  so it has one answer:
//!  the checkout of the branch the work landed on;
//!  else the main checkout,
//!  when its branch holds the landed commit;
//!  else,
//!  among the other checkouts whose branch holds that commit and has gone past it,
//!  the first one whose branch holds the whole branch landed on,
//!  and failing that the first one,
//!  in Git's order of paths;
//!  else none.
//!  A checkout whose `HEAD` is the landed commit itself is passed over,
//!  so two worktrees landed at one commit are never each compared with the other and both removed.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const place = comparedCheckout(context, commonDir, { branch: 'feature', tip }, worktree);
//! ```

/// What:
///  `run_git` starts real Git once and answers with its exit code and output.
/// Why:
///  Git says which branches hold a commit,
///  however it stores references.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runGit } from './transaction_git';
/// ```
use crate::running_the_real_git_program::the_word_a_typed_line_names_and_running_git_for_it::transaction_git::run_git;
/// What:
///  `GitContext` is how to start real Git,
///  `GitRequest` one command for it,
///  and `GitOutput` what it answered.
/// Why:
///  `run_git` takes the first two and returns the third.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GitContext, GitRequest, GitOutput } from './request_and_reply_types';
/// ```
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::{
    GitContext,
    GitOutput,
    GitRequest,
};
/// What:
///  `Checkout` is one checkout with files,
///  and `standing_checkouts` lists them.
/// Why:
///  Every rule here picks from that list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type Checkout, standingCheckouts } from './worktree_removal_the_checkout_of_a_branch';
/// ```
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_the_checkout_of_a_branch::{
    Checkout,
    standing_checkouts,
};
/// What:
///  `HashSet` is a set with constant-time membership,
///  the sibling of the ordered `BTreeSet`.
/// Why:
///  Each checkout asks whether its branch is among those Git answered.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: new Set<string>()
/// ```
use std::collections::HashSet;
/// What:
///  `OsString` is a program argument,
///  which need not be UTF-8.
/// Why:
///  Git's arguments are passed as that.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: an argument is a string.
/// ```
use std::ffi::OsString;
/// What:
///  `Path` is a borrowed filesystem path and `PathBuf` the owned one.
/// Why:
///  The caller lends the folders and keeps the answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a path is a string.
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  What a landing left:
///  the short name of the branch landed on and the commit that landed.
///  `&'a str` is text borrowed for as long as the record that holds it lives;
///  `String` would be an owned copy.
/// Why:
///  The rule asks about both.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Landed = { branch: string; tip: string };
/// ```
#[derive(Clone, Copy)]
pub(crate) struct Landed<'a> {
    /// The branch the work landed on,
    /// such as `main`.
    pub(crate) branch: &'a str,
    /// The commit that landed.
    pub(crate) tip: &'a str,
}

/// Turn the borrowed pair into one that owns its text.
impl Landed<'_> {
    /// What:
    ///  Copy both texts.
    ///  `self` is the pair itself,
    ///  which is cheap to hand over.
    /// Why:
    ///  A check that runs later outlives the record the pair was borrowed from.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const owned = (landed) => ({ ...landed });
    /// ```
    pub(crate) fn owned(self) -> OwnedLanding {
        // What: `OwnedLanding { .. }` builds the record; `to_owned` makes a text of its own.
        // Why:  hand it to the caller.
        return OwnedLanding {
            branch: self.branch.to_owned(),
            tip: self.tip.to_owned(),
        };
    }
}

/// What:
///  `Landed` with its own text:
///  `String` is owned,
///  the sibling of the borrowed `&str`.
/// Why:
///  A record read from a file is gone when the reading returns.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type OwnedLanding = Landed;
/// ```
pub(crate) struct OwnedLanding {
    /// The branch the work landed on.
    pub(crate) branch: String,
    /// The commit that landed.
    pub(crate) tip: String,
}

/// Lend the owned pair to the rule.
impl OwnedLanding {
    /// What:
    ///  Borrow both texts.
    ///  `Landed<'_>` lives no longer than `&self`.
    /// Why:
    ///  The look takes borrowed text.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const borrowed = (owned) => owned;
    /// ```
    pub(crate) fn borrowed(&self) -> Landed<'_> {
        // What: `as_str` views an owned text as borrowed text.
        // Why:  nothing is copied.
        return Landed {
            branch: self.branch.as_str(),
            tip: self.tip.as_str(),
        };
    }
}

/// What:
///  The folder to compare with,
///  or nothing,
///  and the words that name it and say why.
/// Why:
///  A reason a person reads names the place that was compared.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Compared = { folder: string | undefined; named: string };
/// ```
pub(crate) struct Compared {
    /// The folder to compare with,
    /// or nothing when no checkout holds the work.
    pub(crate) folder: Option<PathBuf>,
    /// The words that follow "that" or "and" in the reason,
    /// ending in a comma.
    pub(crate) named: String,
}

/// What:
///  Apply the rule of this file to the checkouts other than `leaving_out`.
///  `Result<Compared, String>` is the answer or the words of a failure.
/// Why:
///  A failure to ask keeps the worktree,
///  with its own reason.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function comparedCheckout(context, commonDir, landed, leavingOut): Compared // throws
/// ```
pub(crate) fn compared_checkout(
    context: &GitContext,
    common_dir: &Path,
    landed: Landed<'_>,
    leaving_out: &Path,
) -> Result<Compared, String> {
    let branch: &str = landed.branch;
    // What: `?` returns the failure to the caller at once.
    // Why:  without the list there is no answer.
    let checkouts: Vec<Checkout> = standing_checkouts(context, common_dir, leaving_out)?;
    for checkout in &checkouts {
        // What: `as_deref` views the owned name, if there is one, as borrowed text.
        // Why:  the branch's own checkout answers, and nothing else is asked of Git.
        if checkout.branch.as_deref() == Some(branch) {
            let named: String = format!("{}, the checkout of {branch},", checkout.folder.display());
            return Ok(compared(checkout, named));
        }
    }
    let holders: Vec<&Checkout> =
        checkouts_holding(context, common_dir, landed.tip, checkouts.iter().collect())?;
    // What: `&holders` lends the list; `main` is true for the one Git lists first.
    // Why:  the main checkout is where work ends up, and no sweep removes it.
    for checkout in &holders {
        if !checkout.main {
            continue;
        }
        // What: `unwrap_or_default` takes the name out; every holder has one.
        // Why:  the sentence names the branch.
        let held: &str = checkout.branch.as_deref().unwrap_or_default();
        let named: String = format!(
            "{}, the main checkout, taken because no checkout has {branch}, the branch it landed on, and {held} holds that work too,",
            checkout.folder.display()
        );
        return Ok(compared(checkout, named));
    }
    let mut past: Vec<&Checkout> = Vec::new();
    for checkout in holders {
        // A branch that still is the landed commit has not gone on from it.
        if checkout.head != landed.tip {
            past.push(checkout);
        }
    }
    if past.is_empty() {
        // What: `None` is the absent folder, paired with the words that say what was looked for.
        // Why:  only a file that would be lost keeps the worktree then.
        return Ok(Compared {
            folder: None,
            named: format!(
                "no checkout has {branch}, the branch it landed on, and no other checkout's branch has gone on from its last commit,"
            ),
        });
    }
    let destination: String = format!("refs/heads/{branch}");
    // What: `clone` copies the list of borrowed checkouts, not the checkouts.
    // Why:  the first one is still needed when none holds the whole branch.
    let onward: Vec<&Checkout> =
        checkouts_holding(context, common_dir, destination.as_str(), past.clone())?;
    // What: `first` answers the first element, or nothing for an empty list.
    // Why:  the order of the list decides between several.
    let (chosen, why): (&Checkout, String) = match onward.first() {
        Some(found) => (
            found,
            format!(
                "{} holds {branch} and so that work",
                found.branch.as_deref().unwrap_or_default()
            ),
        ),
        // What: `past[0]` is the first element; the list is not empty here.
        // Why:  a branch that holds the commit is better than none.
        None => (
            past[0],
            format!(
                "{} holds that work too",
                past[0].branch.as_deref().unwrap_or_default()
            ),
        ),
    };
    let named: String = format!(
        "{}, the checkout of {}, taken because no checkout has {branch}, the branch it landed on, and {why},",
        chosen.folder.display(),
        chosen.branch.as_deref().unwrap_or_default()
    );
    return Ok(compared(chosen, named));
}

/// What:
///  The answer for one chosen checkout.
/// Why:
///  Every rule that finds one answers alike.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const compared = (checkout, named) => ({ folder: checkout.folder, named });
/// ```
fn compared(
    checkout: &Checkout,
    named: String,
) -> Compared {
    // What: `Some(..)` is the present folder; `clone` copies the path out of the borrowed checkout.
    // Why:  the answer outlives the list.
    return Compared {
        folder: Some(checkout.folder.clone()),
        named,
    };
}

/// What:
///  Those of `candidates` whose branch holds `commit`,
///  in the order given,
///  from one start of Git.
///  A detached checkout has no branch and is left out.
/// Why:
///  Only the branches that have a checkout are named,
///  so the thousands without one are never walked,
///  and no start is made when there is none to ask about:
///  `for-each-ref` without a name would list every reference.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function checkoutsHolding(context, commonDir, commit, candidates): Checkout[] // throws
/// ```
fn checkouts_holding<'a>(
    context: &GitContext,
    common_dir: &Path,
    commit: &str,
    candidates: Vec<&'a Checkout>,
) -> Result<Vec<&'a Checkout>, String> {
    let mut arguments: Vec<OsString> = [
        "for-each-ref",
        "--format=%(refname)",
        "--contains",
        commit,
    ]
    .map(OsString::from)
    .to_vec();
    // What: `len` is how many words stand before the names.
    // Why:  a list no longer than that names no branch.
    let fixed: usize = arguments.len();
    for checkout in &candidates {
        // What: `if let Some(name)` runs only for a checkout on a branch.
        // Why:  its full name is what Git is asked about.
        if let Some(name) = checkout.branch.as_deref() {
            arguments.push(OsString::from(format!("refs/heads/{name}")));
        }
    }
    if arguments.len() == fixed {
        return Ok(Vec::new());
    }
    // What: `match` takes the `Ok` answer apart from the `Err` failure.
    // Why:  a failed question proves nothing.
    let output: GitOutput =
        match run_git(context, &GitRequest::new(common_dir, arguments.as_slice())) {
            Ok(finished) => finished,
            Err(error) => {
                return Err(format!(
                    "Git cannot say which branches hold {commit} ({error})"
                ));
            }
        };
    if output.code != Some(0) {
        return Err(format!(
            "Git cannot say which branches hold {commit}: {}",
            String::from_utf8_lossy(output.stderr.as_slice()).trim()
        ));
    }
    // What: `lines` cuts the text into lines and `collect` gathers them into the set.
    // Why:  each line is one full branch name that holds the commit.
    let text = String::from_utf8_lossy(output.stdout.as_slice());
    let holding: HashSet<&str> = text.lines().collect();
    let mut found: Vec<&'a Checkout> = Vec::new();
    for checkout in candidates {
        if let Some(name) = checkout.branch.as_deref()
            && holding.contains(format!("refs/heads/{name}").as_str())
        {
            found.push(checkout);
        }
    }
    return Ok(found);
}

/// Controls of the rule stay out of the release executable.
#[cfg(test)]
#[path = "worktree_removal_the_checkout_a_landed_commit_is_compared_in_tests.rs"]
mod tests;

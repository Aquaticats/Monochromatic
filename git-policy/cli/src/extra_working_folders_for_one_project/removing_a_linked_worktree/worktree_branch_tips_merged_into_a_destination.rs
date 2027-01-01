//! What:
//!  The branches still contained in a destination and the exact tip a kept worktree must retain.
//! Why:
//!  Both an initial sweep and a service retry need this query.
//!  Neither can treat an unchanged branch tip as proof that a merge still stands.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const tips = await branchesMergedInto(context, cwd, destination);
//! ```

use crate::running_the_real_git_program::the_word_a_typed_line_names_and_running_git_for_it::transaction_git::run_git;
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::{
    GitContext,
    GitOutput,
    GitRequest,
};
use std::ffi::OsString;
use std::path::{
    Path,
    PathBuf,
};

/// One branch a Git query named,
/// with the commit it points at.
/// Why:
///   Which worktrees a merge landed is decided from the branches its new head contains and the commit each one holds:
///  a branch's own commits are what says it landed,
///  and a name alone cannot answer that.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct Landing {
    /// The full reference name.
    pub(crate) reference: String,
    /// The commit it points at now.
    pub(crate) tip: String,
}

/// What:
///  The branches that are fully contained in `commit`,
///  each with the commit it points at.
/// Why:
///   A branch has landed when every commit it holds is in the branch that received the merge,
///  which one Git start answers for every branch,
///  and the commit each one points at is what says whether it holds a commit of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const merged = branchesMergedInto(context, commit); // throws the reason
/// ```
pub(crate) fn branches_merged_into(
    context: &GitContext,
    cwd: &Path,
    commit: &str,
) -> Result<Vec<Landing>, String> {
    let arguments: Vec<OsString> = [
        "for-each-ref",
        "--merged",
        commit,
        "--format=%(refname)%09%(objectname)",
        "refs/heads",
    ]
    .map(OsString::from)
    .to_vec();
    let output: GitOutput = match run_git(context, &GitRequest::new(cwd, arguments.as_slice())) {
        Ok(finished) => finished,
        Err(error) => {
            return Err(format!(
                "Git cannot list the branches merged into {commit} ({error})"
            ));
        }
    };
    if output.code != Some(0) {
        return Err(format!(
            "Git cannot list the branches merged into {commit}: {}",
            String::from_utf8_lossy(output.stderr.as_slice()).trim()
        ));
    }
    let mut found: Vec<Landing> = Vec::new();
    for line in String::from_utf8_lossy(output.stdout.as_slice()).lines() {
        let (reference, tip) = line.split_once('\t').unwrap_or((line, ""));
        found.push(Landing {
            reference: reference.to_owned(),
            tip: tip.to_owned(),
        });
    }
    return Ok(found);
}

/// What:
///  The branches that contain `commit`,
///  each with the commit it points at.
/// Why:
///  A branch that was built on a commit and went on past it is no branch merged into `commit`,
///  so a question about another branch's history passed through needs this list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const containing = branchesThatContain(context, commit); // throws the reason
/// ```
pub(crate) fn branches_that_contain(
    context: &GitContext,
    cwd: &Path,
    commit: &str,
) -> Result<Vec<Landing>, String> {
    let arguments: Vec<OsString> = [
        "for-each-ref",
        "--contains",
        commit,
        "--format=%(refname)%09%(objectname)",
        "refs/heads",
    ]
    .map(OsString::from)
    .to_vec();
    let output: GitOutput = match run_git(context, &GitRequest::new(cwd, arguments.as_slice())) {
        Ok(finished) => finished,
        Err(error) => {
            return Err(format!(
                "Git cannot list the branches that contain {commit} ({error})"
            ));
        }
    };
    if output.code != Some(0) {
        return Err(format!(
            "Git cannot list the branches that contain {commit}: {}",
            String::from_utf8_lossy(output.stderr.as_slice()).trim()
        ));
    }
    let mut found: Vec<Landing> = Vec::new();
    for line in String::from_utf8_lossy(output.stdout.as_slice()).lines() {
        let (reference, tip) = line.split_once('\t').unwrap_or((line, ""));
        found.push(Landing {
            reference: reference.to_owned(),
            tip: tip.to_owned(),
        });
    }
    return Ok(found);
}

/// What:
///  The last kept-worktree notice one worktree had,
///  and whether a command already claimed it to show a person.
/// Why:
///  A kept worktree is named once for one reason,
///  and the state lives in the worktree's own retry record so it goes when the record goes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type KeptNoticeRecord = { branch: string; reason: string; meaning: string; printed: boolean };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct KeptNoticeRecord {
    /// The branch the notice named.
    pub(crate) branch: String,
    /// The full reason the notice printed,
    /// for doctor.
    pub(crate) reason: String,
    /// The reason with its changing parts left out.
    pub(crate) meaning: String,
    /// Whether a command already claimed the notice to show it.
    pub(crate) printed: bool,
}

/// What:
///  One landed worktree a sweep kept,
///  with the facts a later sweep revalidates before it examines the worktree again.
/// Why:
///  The path names the worktree a person expects,
///  the identity tells the same directories from a replacement added at that path,
///  the branch and landed tip say whether somebody began to work there again,
///  the source root is the worktree the ignored files were compared with,
///  and the notice is the last kept-worktree line this worktree had.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RememberedKept = { worktree: string; registration: string; identity: string; branch: string; tip: string; sourceRoot?: string; notice?: KeptNoticeRecord };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct RememberedKept {
    /// The worktree root the sweep kept.
    pub(crate) worktree: PathBuf,
    /// The administrative directory beside it.
    pub(crate) registration: PathBuf,
    /// The filesystem,
    /// inode and available birth time of each directory,
    /// as `identity_standing_there` wrote them.
    pub(crate) identity: String,
    /// The branch the worktree had checked out when it was kept.
    pub(crate) branch: String,
    /// The original receiving branch,
    /// independent of the one a later sweep lands into.
    pub(crate) destination: String,
    /// The commit the branch held when the merge landed it.
    pub(crate) tip: String,
    /// The commit the destination branch held when the work landed,
    /// when the record names it;
    /// an earlier release's record names none.
    pub(crate) landed_commit: Option<String>,
    /// The worktree the ignored files were compared with,
    /// or nothing for a repository whose merge ran in a bare directory.
    pub(crate) source_root: Option<PathBuf>,
    /// The last kept-worktree notice of this worktree,
    /// or nothing for a record written before this release kept it.
    pub(crate) notice: Option<KeptNoticeRecord>,
    /// Why its tip's maker could not be proven,
    /// naming the other branch,
    /// or nothing when it was kept for another reason.
    pub(crate) tip_kept_reason: Option<String>,
}

/// What:
///  A kept branch still has to belong to its original destination.
/// Why:
///  Rewinding that branch leaves the kept worktree clean and its own tip unchanged.
///  Neither fact means the merge still stands.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const landed = (await branchesMergedInto(target)).some(row => row.reference === branch && row.tip === tip);
/// ```
pub(crate) fn landing_still_stands(
    context: &GitContext,
    common_dir: &Path,
    record: &RememberedKept,
) -> Result<bool, String> {
    let destination: String = format!("refs/heads/{}", record.destination);
    let contained = branches_merged_into(context, common_dir, destination.as_str())?;
    for candidate in contained {
        if candidate.reference == record.branch && candidate.tip == record.tip {
            return Ok(true);
        }
    }
    return Ok(false);
}

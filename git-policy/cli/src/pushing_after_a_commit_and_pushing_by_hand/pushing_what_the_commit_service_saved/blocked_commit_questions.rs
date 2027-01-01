//! What:
//!  The questions about a repository's history that decide where the automatic push stops,
//! in the two faces that ask them:
//! a synchronous Git,
//! and a command's own Git context,
//! and the lines a command prints from the answers.
//! Why:
//!  The queue asks its questions of the Git it pushes with,
//! and a command asks its own of the context it holds,
//! while the decision
//!  and the wording live beside them in one place,
//! so the push that stops and the line that explains it cannot disagree.
//!  A reference or a commit this repository does not name is the answer "it holds nothing":
//! only a question Git could not put,
//! or one it read a side as unknown,
//! leaves the answer open.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const history = { git }; const lines = heldBackLines(gitDir, context, cwd);
//! ```

/// The verdicts the post-commit gates kept.
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_holding_the_verdicts_and_the_promotion::BlockedVerdict;
/// The unchanged ancestry question a reconcile asks the same Git.
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::words_and_limits_of_a_reconcile::{
    argv,
    is_ancestor,
};
/// The Git of the queue and the error type its questions answer in.
use crate::starting_our_own_push_and_clearing_the_locks_before_it::running_one_push_at_a_time::{
    PushGit,
    run_query,
};
/// The destination a branch's push takes,
/// and the settings that decide it.
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::auto_push_destination_by_push_default::tracking_ref_of_push;
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::auto_push_destination_settings::{
    PushSettings,
    default_branch_of_remote_head,
    names_a_remote,
    push_settings_from_listing_bytes,
};
/// The decision the answers feed,
/// and the lines a command prints from it.
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::blocked_commit_lines::{
    held_back_line,
    unanswered_line,
};
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::push_held_back_by_a_blocked_commit::{
    BranchHistory,
    WhereThePushStops,
    where_the_push_stops,
};
use crate::running_the_real_git_program::the_word_a_typed_line_names_and_running_git_for_it::transaction_git::run_git;
/// The repository-wide questions a command asks with its own Git context.
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::{
    GitContext,
    GitOutput,
    GitRequest,
};

/// The questions the queue asks the synchronous Git it pushes with.
pub struct QueueHistory<'a> {
    /// The Git of the queue.
    pub git: &'a PushGit,
}

/// What:
///  Whether a reference names a commit Git can read,
/// and nothing when Git could not be asked.
/// Why:
///   `merge-base --is-ancestor` fails for a reference that does not exist,
/// and that failure is the answer "the reference holds nothing" rather than "Git could not tell".
///
/// In TS you'd write (pseudocode):
/// ```ts
/// revParseQuietly(git, ref) // true when the reference names a commit
/// ```
fn queue_names_a_commit(
    git: &PushGit,
    reference: &str,
) -> Option<bool> {
    let asked: String = format!("{reference}^{{commit}}");
    let output = run_query(
        git,
        &argv(&["rev-parse", "--verify", "--quiet", asked.as_str()]),
    )
    .ok()?;
    return Some(output.code == Some(0));
}

impl BranchHistory for QueueHistory<'_> {
    fn holds(
        &self,
        of: &str,
        commit: &str,
    ) -> Option<bool> {
        // A Git that could not put the question, or one that read a side as unknown, leaves the answer to the questions below.
        if let Ok(Some(answer)) = is_ancestor(self.git, commit, of) {
            return Some(answer);
        }
        if queue_names_a_commit(self.git, of) == Some(false) {
            // The reference names no commit at all, so it holds nothing.
            return Some(false);
        }
        // A commit this repository does not hold cannot be published by any push of it, so the reference does not hold it; both
        //  sides existing and Git still unable to relate them is the one question left unanswered.
        return match queue_names_a_commit(self.git, commit) {
            Some(false) => Some(false),
            Some(true) | None => None,
        };
    }

    fn first_parent(
        &self,
        commit: &str,
    ) -> Option<String> {
        let asked: String = format!("{commit}^1");
        let output = run_query(
            self.git,
            &argv(&["rev-parse", "--verify", "--quiet", asked.as_str()]),
        )
        .ok()?;
        if output.code != Some(0) {
            return None;
        }
        let parent: String = String::from_utf8_lossy(output.stdout.as_slice())
            .trim()
            .to_owned();
        return (!parent.is_empty()).then_some(parent);
    }

    fn merge_base(
        &self,
        commits: &[String],
    ) -> Option<String> {
        let mut arguments: Vec<&str> = vec!["merge-base", "--octopus"];
        for commit in commits {
            arguments.push(commit.as_str());
        }
        let output = run_query(self.git, &argv(arguments.as_slice())).ok()?;
        if output.code != Some(0) {
            return None;
        }
        let base: String = String::from_utf8_lossy(output.stdout.as_slice())
            .trim()
            .to_owned();
        return (!base.is_empty()).then_some(base);
    }
}

/// The same questions a command asks through the Git context it holds.
pub struct ContextHistory<'a> {
    /// The Git program and the environment every child receives.
    pub context: &'a GitContext,
    /// The directory the questions are asked in.
    pub cwd: &'a std::path::Path,
}

/// What:
///  The exit status of a question Git answered,
/// and nothing when it did not run at all.
/// Why:
///   The answer and the failure to ask it are one value to the questions below,
/// and naming the step keeps the closures the package's linter refuses out of them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const statusOf = (output) => output?.code;
/// ```
fn status_of(output: GitOutput) -> Option<i32> {
    return output.code;
}

impl ContextHistory<'_> {
    /// One question asked of the command's own Git,
    /// and what it answered when Git ran at all.
    fn ask(
        &self,
        arguments: &[&str],
    ) -> Option<GitOutput> {
        let request: GitRequest = GitRequest::new(self.cwd, arguments);
        return run_git(self.context, &request).ok();
    }

    /// Whether `reference` names a commit,
    /// and nothing when Git could not be asked.
    fn names_a_commit(
        &self,
        reference: &str,
    ) -> Option<bool> {
        let asked: String = format!("{reference}^{{commit}}");
        return match self
            .ask(&["rev-parse", "--verify", "--quiet", asked.as_str()])
            .and_then(status_of)
        {
            Some(0) => Some(true),
            Some(_no_commit) => Some(false),
            None => None,
        };
    }
}

impl BranchHistory for ContextHistory<'_> {
    fn holds(
        &self,
        of: &str,
        commit: &str,
    ) -> Option<bool> {
        match self
            .ask(&["merge-base", "--is-ancestor", commit, of])
            .and_then(status_of)
        {
            Some(0) => return Some(true),
            Some(1) => return Some(false),
            _unknown_or_unasked => {}
        }
        if self.names_a_commit(of) == Some(false) {
            // The reference names no commit at all, so it holds nothing.
            return Some(false);
        }
        // A commit this repository does not hold cannot be published by any push of it, so the reference does not hold it; both
        //  sides existing and Git still unable to relate them is the one question left unanswered.
        return match self.names_a_commit(commit) {
            Some(false) => Some(false),
            Some(true) | None => None,
        };
    }

    fn first_parent(
        &self,
        commit: &str,
    ) -> Option<String> {
        let asked: String = format!("{commit}^1");
        let output: GitOutput = self.ask(&["rev-parse", "--verify", "--quiet", asked.as_str()])?;
        if output.code != Some(0) {
            return None;
        }
        let parent: String = String::from_utf8_lossy(output.stdout.as_slice())
            .trim()
            .to_owned();
        return (!parent.is_empty()).then_some(parent);
    }

    fn merge_base(
        &self,
        commits: &[String],
    ) -> Option<String> {
        let mut arguments: Vec<&str> = vec!["merge-base", "--octopus"];
        for commit in commits {
            arguments.push(commit.as_str());
        }
        let output: GitOutput = self.ask(arguments.as_slice())?;
        if output.code != Some(0) {
            return None;
        }
        let base: String = String::from_utf8_lossy(output.stdout.as_slice())
            .trim()
            .to_owned();
        return (!base.is_empty()).then_some(base);
    }
}

/// What:
///  The remote-tracking reference of the branch's push destination,
/// asked of a command's own Git.
/// Why:
///  The settings the push plan reads name the branch the service sends to,
///  so a commit Git already holds there publishes nothing,
///  while a commit another branch's remote-tracking reference holds stays unpublished on this branch's destination.
///  A branch whose settings name no upstream has no such reference.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const destinationTrackingRef = (history, branchRef) => { const settings = settingsFromListingBytes(history.ask(['config', '--list', '-z', '--show-scope'])); return trackingRefOfPush(branchRef, settings); };
/// ```
pub fn upstream_of_a_branch(
    history: &ContextHistory<'_>,
    branch_ref: &str,
) -> Option<String> {
    let short: &str = branch_ref.strip_prefix("refs/heads/")?;
    let output: GitOutput = history.ask(&["config", "--list", "-z", "--show-scope"])?;
    if output.code != Some(0) {
        return None;
    }
    let mut settings: PushSettings =
        push_settings_from_listing_bytes(output.stdout.as_slice(), short)?;
    if names_a_remote(settings.push_remote.as_str()) {
        let reference: String = format!("refs/remotes/{}/HEAD", settings.push_remote);
        if let Some(answer) = history.ask(&["symbolic-ref", "--quiet", reference.as_str()]) {
            settings.remote_default_branch = default_branch_of_remote_head(
                answer.code,
                answer.stdout.as_slice(),
                settings.push_remote.as_str(),
            );
        }
    }
    return tracking_ref_of_push(branch_ref, &settings);
}

/// What:
///  The lines a command prints about the branches this worktree's verdicts hold back.
/// Why:
///   The record and the repository are the only places the state exists,
/// so the line cannot outlive the verdict and cannot disagree with `git status`:
/// a commit Git already holds in the branch's push destination is not named,
/// and a line stops once the commit is off the branch's way out.
/// One line per branch,
/// naming the commits that hold it back.
///   A branch whose verdict cannot be judged says the uncertainty instead,
/// because the automatic push of that branch sends nothing until it can.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// heldBackLines(gitDir, process.cwd()) // one line per branch that holds a verdict back
/// ```
pub fn held_back_lines(
    git_dir: &std::path::Path,
    history: &ContextHistory<'_>,
) -> Vec<String> {
    let verdicts: Vec<BlockedVerdict> = crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_holding::blocked_verdicts(
        crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::work_directory(git_dir).as_path(),
    );
    if verdicts.is_empty() {
        return Vec::new();
    }
    let mut branches: Vec<String> = Vec::new();
    for verdict in &verdicts {
        if !verdict.branch_ref.is_empty() && !branches.contains(&verdict.branch_ref) {
            branches.push(verdict.branch_ref.clone());
        }
    }
    let mut lines: Vec<String> = Vec::new();
    for branch_ref in branches {
        // The branch's destination tracking reference decides whether Git already holds a verdict's commit, so nothing is
        //  said about a commit the remote has there.
        let destination: Option<String> = upstream_of_a_branch(history, branch_ref.as_str());
        // A commit whose own checks still run is named by the held line of its record, which every command already prints, so
        //  nothing here is said about it: two lines for one wait would have to agree with each other as well as with the record.
        match where_the_push_stops(
            history,
            branch_ref.as_str(),
            destination.as_deref(),
            verdicts.as_slice(),
            &[],
        ) {
            WhereThePushStops::Nothing => {}
            WhereThePushStops::Before(stopped) => {
                lines.push(held_back_line(branch_ref.as_str(), &stopped))
            }
            WhereThePushStops::Undecided(_waiting) => {}
            WhereThePushStops::Unanswered(stopped) => {
                lines.push(unanswered_line(branch_ref.as_str(), &stopped))
            }
        }
    }
    return lines;
}

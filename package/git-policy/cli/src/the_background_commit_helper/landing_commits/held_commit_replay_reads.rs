//! What:
//!  The reads the replay of a held commit makes of Git objects:
//!  its parents,
//!  whether one commit is an ancestor of another,
//!  the raw commit object,
//!  and whether a held batch names a commit the settlement cannot carry.
//! Why:
//!  The change of a held commit carried onto a moved branch needs those readings,
//!  and the held answer needs to know when a batch cannot be carried,
//!  so the readings stand beside the replay that uses them.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const parents = parentsOf(git, repository, commit); const merge = isAncestor(git, held, prepared, head); const raw = rawCommit(git, repository, commit); const cannot = cannotBeCarried(git, held);
//! ```

use crate::asking_the_commit_service_to_save_a_commit::what_one_commit_is_made_of_and_the_record_of_its_attempt::service_amend_replayed::stored_commit_fields;
use crate::running_the_real_git_program::the_word_a_typed_line_names_and_running_git_for_it::transaction_git::run_git;
use crate::the_fields_of_a_commit_kept_off_its_branch::held_commit_fields::Held;
use crate::waits_logs_names_and_checksums_used_everywhere::the_checked_message_values_and_the_commands_a_failure_gives::service_protocol_messages_and_name_checks::is_zero_object;
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::{
    GitContext,
    GitOutput,
    GitRequest,
};
use std::path::Path;

/// What:
///  The parents of a commit,
///  as the object store names them.
/// Why:
///  A commit concluding a merge has two parents,
///  and an amend keeps the parents of the commit it replaces,
///  so the replay reads them before it decides how to carry it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const parents = runGit(git, repository, ['rev-list', '--parents', '--max-count=1', commit]).stdout.split(' ').slice(1)
/// ```
pub(crate) fn parents_of(
    git: &GitContext,
    repository: &Path,
    commit: &str,
) -> Option<Vec<String>> {
    let request: GitRequest = GitRequest::new(
        repository,
        &["rev-list", "--parents", "--max-count=1", commit],
    );
    let output: GitOutput = run_git(git, &request).ok()?;
    if !output.succeeded() {
        return None;
    }
    let text: String = String::from_utf8_lossy(output.stdout.as_slice()).into_owned();
    let mut words = text.split_whitespace();
    if words.next() != Some(commit) {
        return None;
    }
    return Some(words.map(str::to_string).collect());
}

/// What:
///  Whether `prepared` is `head` or one of its ancestors.
/// Why:
///  Only the very same commit lying in the branch makes a held commit truly there already;
///  another commit whose tree happens to hold the same bytes keeps this commit out of the history.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// git('merge-base', '--is-ancestor', prepared, head).succeeded
/// ```
pub(crate) fn is_ancestor(
    git: &GitContext,
    held: &Held,
    prepared: &str,
    head: &str,
) -> bool {
    let request: GitRequest = GitRequest::new(
        held.repository.as_path(),
        &["merge-base", "--is-ancestor", prepared, head],
    );
    let output: Option<GitOutput> = run_git(git, &request).ok();
    return match output {
        Some(answer) => answer.succeeded(),
        None => false,
    };
}

/// What:
///  The raw commit object `commit`,
///  as Git stored it.
/// Why:
///   The commit made again keeps every header line the prepared one carries,
///  and the object's bytes are the only record of them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// git('cat-file', 'commit', commit).stdout
/// ```
pub(crate) fn raw_commit(
    git: &GitContext,
    repository: &Path,
    commit: &str,
) -> Option<Vec<u8>> {
    let request: GitRequest = GitRequest::new(repository, &["cat-file", "commit", commit]);
    let output: GitOutput = run_git(git, &request).ok()?;
    return if output.succeeded() {
        Some(output.stdout)
    } else {
        None
    };
}

/// What:
///  Whether a held batch names a commit the settlement cannot carry onto a moved branch:
///  a commit concluding a merge,
///  or one whose signature it cannot write again.
/// Why:
///   The held answer must not promise a landing that does not come;
///  a merge conclusion stays kept with the command that lands it named.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// cannotBeCarried(git, held) // true when one of its commits is a merge conclusion or signed
/// ```
pub(crate) fn cannot_be_carried(
    git: &GitContext,
    held: &Held,
) -> bool {
    let old_is_a_commit: bool = !is_zero_object(held.old.as_str());
    let old_parents: Option<Vec<String>> = match old_is_a_commit {
        true => parents_of(git, held.repository.as_path(), held.old.as_str()),
        false => None,
    };
    for prepared in &held.commits {
        let Some(parents) = parents_of(git, held.repository.as_path(), prepared.as_str()) else {
            return true;
        };
        if concludes_a_merge_or_why_it_stays(
            held,
            prepared.as_str(),
            &parents,
            old_parents.as_deref(),
            held.old.as_str(),
        )
        .is_err()
        {
            return true;
        }
        let Some(raw) = raw_commit(git, held.repository.as_path(), prepared.as_str()) else {
            return true;
        };
        if let Some(fields) = stored_commit_fields(raw.as_slice())
            && fields.is_signed()
        {
            return true;
        }
    }
    return false;
}

/// What:
///  Whether the replay carries `prepared` as the conclusion of a merge,
///  or as a commit with one parent line,
///  or why its parents keep it where it is.
/// Why:
///  The replay decides it under the index lock and the look before the lock decides it without one,
///  so both read the rule here and cannot come to different answers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// concludesAMergeOrWhyItStays(held, prepared, parents, oldParents, base) // boolean, throws the reason
/// ```
pub(crate) fn concludes_a_merge_or_why_it_stays(
    held: &Held,
    prepared: &str,
    parents: &[String],
    old_parents: Option<&[String]>,
    base: &str,
) -> Result<bool, String> {
    let old_is_a_commit: bool = !is_zero_object(held.old.as_str());
    let is_amend: bool = old_parents == Some(parents);
    let is_merge_conclusion: bool = parents.len() == 2
        && !is_amend
        && old_is_a_commit
        && parents.first().map(String::as_str) == Some(held.old.as_str())
        && base == held.old.as_str();
    return match parents.len() {
        1 => Ok(false),
        0 if !old_is_a_commit || is_amend => Ok(false),
        0 => Err(format!(
            "the commit {prepared} has no parent, so the branch it was made on was created while the lock stood"
        )),
        _ if is_amend => Ok(false),
        _ if is_merge_conclusion => Ok(true),
        many => Err(format!(
            "the commit {prepared} has {many} parents, and a commit that concludes a merge cannot be carried onto another head"
        )),
    };
}

/// What:
///  Why a signed commit stays kept.
/// Why:
///  The replay and the look before the index lock give the person the same sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const whyASignedCommitStays = (prepared) => `the commit ${prepared} is signed, ...`;
/// ```
pub(crate) fn why_a_signed_commit_stays(prepared: &str) -> String {
    return format!(
        "the commit {prepared} is signed, and a commit made again would have to be signed again by a program that may ask for a key"
    );
}

/// What:
///  The reason the replay of `held` onto `current` refuses before it writes a commit,
///  or nothing when its first commit to carry could be written.
/// Why:
///  A settlement that can only refuse needs no index lock:
///  taking one while it reads keeps another command out and can fail that command after Git wrote part of its own merge.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const refusal = refusalBeforeACarry(git, held, current); // string | undefined
/// ```
pub(crate) fn refusal_before_a_carry(
    git: &GitContext,
    held: &Held,
    current: &str,
) -> Option<String> {
    let old_is_a_commit: bool = !is_zero_object(held.old.as_str());
    let old_parents: Option<Vec<String>> = match old_is_a_commit {
        true => parents_of(git, held.repository.as_path(), held.old.as_str()),
        false => None,
    };
    let mut base: &str = held.old.as_str();
    let head: String = current.to_string();
    for prepared in &held.commits {
        if is_ancestor(git, held, prepared.as_str(), head.as_str()) {
            base = prepared.as_str();
            continue;
        }
        let Some(parents) = parents_of(git, held.repository.as_path(), prepared.as_str()) else {
            return Some(format!("the commit {prepared} cannot be read"));
        };
        if let Err(because) = concludes_a_merge_or_why_it_stays(
            held,
            prepared,
            &parents,
            old_parents.as_deref(),
            base,
        ) {
            return Some(because);
        }
        let Some(raw) = raw_commit(git, held.repository.as_path(), prepared.as_str()) else {
            return Some(format!("the commit {prepared} cannot be read"));
        };
        let Some(fields) = stored_commit_fields(raw.as_slice()) else {
            return Some(format!("the commit {prepared} cannot be read as a commit"));
        };
        if fields.is_signed() {
            return Some(why_a_signed_commit_stays(prepared));
        }
        // This commit would be written, so only the lock holder may decide it.
        return None;
    }
    return None;
}

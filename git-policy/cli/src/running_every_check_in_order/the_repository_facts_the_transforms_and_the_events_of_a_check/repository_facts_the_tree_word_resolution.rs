//! What:
//!  The tree paths a forced form writes when its revision word is resolved the way its own Git command resolves it:
//!  `refs/heads/<name>` first where the form prefers the local branch,
//!  `rev-parse --verify` without a peel,
//!  the merge base for a symmetric range those forms accept,
//!  and a branch Git's remote guess would create.
//! Why:
//!  A branch and a tag of one name,
//!  a symmetric range and a name only a remote-tracking ref holds
//!  each reach a tree that the literal word handed to `git ls-tree` does not name;
//!  a word Git resolves to no tree it writes,
//!  or to a non-commit in front of a whole-tree form,
//!  writes nothing and is left to Git's own refusal.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // const paths = await pathsTheWordWrites(facts, 'work...other', form);
//! ```

/// Import the branch guess a checkout or switch would make from a remote-tracking ref.
use super::repository_facts_the_remote_branch_a_checkout_guesses::{
    guesses_are_left_on_in_this_repository,
    remote_branch_a_checkout_would_create_from,
};
/// Import the Git object questions the tree word resolution asks.
use super::repository_facts_the_tree_word_object_queries::{
    ObjectKind,
    listed_paths_of,
    merge_base_of_a_symmetric_range,
    object_kind,
    single_object,
    unknown_object_kind,
};
/// Import how one form resolves the word it carries.
use crate::rules_about_what_a_command_may_do::rules_about_where_a_command_may_run::rule_linked_worktree_target_tree::TreeWordForm;
/// Import the provider whose Git answers the questions.
use crate::names_kept_from_the_earlier_release::the_provider_that_asks_real_git_for_a_repository_fact::repository_facts_git_provider::GitFacts;
/// Import the reading of `-` as the previous branch of `checkout` and `switch`.
use crate::understanding_the_git_command_you_typed::what_each_git_command_accepts::command_discard::previous_branch_expression;
/// Import borrowed and owned operating-system text of raw bytes.
use std::ffi::{
    OsStr,
    OsString,
};

/// What:
///  The paths of the tree a forced form writes,
///  or nothing when Git's own command writes no path for the word.
///  `Option<Vec<Vec<u8>>>` is the paths or nothing;
///  an error is a question Git did not answer.
/// Why:
///  A symmetric range and a branch/tag name reach a tree that `git ls-tree <word>` does not name,
///  while a tree object in front of a whole-tree form,
///  an unknown word and a blob are forms Git refuses itself before writing anything,
///  so no entry in the way can be lost there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function pathsTheWordWrites(facts, word, form): Promise<Buffer[] | undefined>;
/// ```
pub(super) fn paths_the_word_writes(
    facts: &mut GitFacts,
    named: &OsStr,
    form: TreeWordForm,
) -> Result<Option<Vec<Vec<u8>>>, String> {
    // `-` is the previous branch only to `switch` and `checkout`, so it is read as the expression Git resolves.
    let mapped: OsString = match previous_branch_expression(named.as_encoded_bytes()) {
        Some(expression) => OsString::from(String::from_utf8_lossy(expression).into_owned()),
        None => named.to_os_string(),
    };
    // Resolve the word as the form's own Git command resolves it, or nothing when it names no object.
    let Some(object): Option<OsString> = object_of_the_word(facts, mapped.as_os_str(), form)?
    else {
        return guessed_remote_branch_paths(facts, mapped.as_os_str(), form);
    };
    // A form that moves HEAD or resets the worktree writes only a commit, and Git refuses another kind itself.
    if form.the_word_must_name_a_commit {
        match object_kind(facts, object.as_os_str())? {
            Some(ObjectKind::Commit) | Some(ObjectKind::Tag) => {}
            Some(_) => return Ok(None),
            None => return Err(unknown_object_kind(named)),
        }
    }
    // List the resolved object's tree; a list that fails is either a blob or an unreadable tree.
    return match listed_paths_of(facts, object.as_os_str()) {
        Ok(paths) => Ok(Some(paths)),
        Err(listing_error) => match object_kind(facts, object.as_os_str())? {
            Some(ObjectKind::Blob) => Ok(None),
            Some(_) => Err(listing_error),
            None => Err(unknown_object_kind(named)),
        },
    };
}

/// What:
///  The object id one form's revision word resolves to,
///  or nothing when Git resolves no single object.
///  `Option<OsString>` is the object id or nothing.
/// Why:
///  A form that prefers its local branch asks `refs/heads/<name>` first because `rev-parse <name>`
///  takes a tag of that name first;
///  a symmetric range names the merge base to the forms that accept it,
///  and every other word Git resolves to no single object is left to Git's own refusal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // objectOfTheWord(facts, 'other', form) === 'f27119e...';
/// ```
fn object_of_the_word(
    facts: &mut GitFacts,
    named: &OsStr,
    form: TreeWordForm,
) -> Result<Option<OsString>, String> {
    if form.prefers_a_local_branch {
        // Ask the local branch ref first, keeping the name's own bytes.
        let mut branch: Vec<u8> = b"refs/heads/".to_vec();
        branch.extend_from_slice(named.as_encoded_bytes());
        if let Some(object) = single_object(facts, branch.as_slice())? {
            return Ok(Some(object));
        }
    }
    if let Some(object) = single_object(facts, named.as_encoded_bytes())? {
        return Ok(Some(object));
    }
    if form.a_symmetric_range_names_the_merge_base {
        return merge_base_of_a_symmetric_range(facts, named);
    }
    return Ok(None);
}

/// What:
///  The tree paths of the remote-tracking branch Git's own guess would create,
///  or nothing when this form does not guess or resolves no such branch.
///  `Option<Vec<Vec<u8>>>` is the paths or nothing.
/// Why:
///  `git checkout -f topic` with only `origin/topic` writes that branch's tree,
///  so a guard that resolves no tree there loses an ignored file the tree tracks;
///  a repository that turned the guess off or holds no such remote branch resolves nothing,
///  and Git itself refuses the word without writing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // guessedRemoteBranchPaths(facts, 'topic', form) === ['b.txt', 'tracked.txt'];
/// ```
fn guessed_remote_branch_paths(
    facts: &mut GitFacts,
    named: &OsStr,
    form: TreeWordForm,
) -> Result<Option<Vec<Vec<u8>>>, String> {
    if !form.guesses_a_remote_branch || !guesses_are_left_on_in_this_repository(facts)? {
        return Ok(None);
    }
    let Some(remote): Option<OsString> = remote_branch_a_checkout_would_create_from(facts, named)?
    else {
        return Ok(None);
    };
    let Some(object): Option<OsString> = single_object(facts, remote.as_encoded_bytes())? else {
        return Ok(None);
    };
    return Ok(Some(listed_paths_of(facts, object.as_os_str())?));
}

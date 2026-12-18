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
/// Import the reading of one NUL-separated list of paths.
use crate::rules_about_what_a_command_may_do::rules_about_where_a_command_may_run::does_this_worktree_hold_uncommitted_state::nul_separated_paths;
/// Import how one form resolves the word it carries.
use crate::rules_about_what_a_command_may_do::rules_about_where_a_command_may_run::rule_linked_worktree_target_tree::TreeWordForm;
/// Import the provider whose Git answers the questions.
use crate::names_kept_from_the_earlier_release::the_provider_that_asks_real_git_for_a_repository_fact::repository_facts_git_provider::GitFacts;
/// Import the captured query output and its byte helpers.
use crate::running_the_real_git_program::the_decisions_records_and_answer_of_one_git_step::the_output_a_captured_query_gives::MetadataOutput;
/// Import the exact-bytes conversion for a ref or object name.
use crate::understanding_the_git_command_you_typed::what_each_git_command_accepts::command_discard_written_paths::argument_from;
/// Import the reading of `-` as the previous branch of `checkout` and `switch`.
use crate::understanding_the_git_command_you_typed::what_each_git_command_accepts::command_discard::previous_branch_expression;
/// Import borrowed and owned operating-system text of raw bytes.
use std::ffi::{
    OsStr,
    OsString,
};
/// Import the byte a line of Git output ends with.
use crate::waits_logs_names_and_checksums_used_everywhere::answering_the_byte_questions_a_scan_of_git_output_asks::the_bytes_that_separate_lines_paths_and_words::is_line_feed_byte;

/// What:
///  The kinds of object Git names in this reading.
///  An `enum` is a closed set of named alternatives.
/// Why:
///  A whole-tree form writes only a commit or an annotated tag's commit,
///  a tree-naming form accepts a tree or commit,
///  and a blob is no tree any form writes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ObjectKind = 'tree' | 'commit' | 'blob' | 'tag';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum ObjectKind {
    /// A tree object,
    /// which a path-naming form writes.
    Tree,
    /// A commit,
    /// which a whole-tree form writes.
    Commit,
    /// A blob,
    /// which is no tree.
    Blob,
    /// An annotated tag,
    /// which whole-tree forms peel to their commit.
    Tag,
}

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
///  The object id Git resolves one word to,
///  without peeling it,
///  or nothing when Git says the word names no single object.
///  `&[u8]` borrows the word's exact bytes.
/// Why:
///  `rev-parse --verify --quiet` answers an unknown name with exit 1 and no output,
///  while exit 1 with only object ids is Git's answer for a range;
///  every other failure is a question Git did not answer,
///  and reading that as "nothing to write" would let a command run unlooked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // const id = await git(['rev-parse', '--verify', '--quiet', '--end-of-options', word]);
/// ```
fn single_object(
    facts: &mut GitFacts,
    word: &[u8],
) -> Result<Option<OsString>, String> {
    // Build the argument list from the caller's global options and the word's exact bytes.
    let mut arguments: Vec<OsString> = query_arguments(
        facts,
        &[
            "--no-optional-locks",
            "rev-parse",
            "--verify",
            "--quiet",
            "--end-of-options",
        ],
    );
    arguments.push(argument_from(word));
    // Ask Git which one object the word names.
    let output: MetadataOutput = facts.query(arguments, "the object this command writes")?;
    // Take the first line of the answer as the object id.
    let mut resolved: Vec<u8> = Vec::new();
    for byte in output.stdout.iter().copied() {
        if byte == b'\n' {
            break;
        }
        resolved.push(byte);
    }
    let text: &[u8] = trimmed(resolved.as_slice());
    if output.success {
        // An answer that is no object id is a question the guard cannot trust.
        if text.is_empty() || !text.iter().all(u8::is_ascii_hexdigit) {
            return Err(format!(
                "Git answered `{}` when the guard asked which object this command writes, which is no object id, so the guard cannot tell what would be overwritten",
                String::from_utf8_lossy(resolved.as_slice())
            ));
        }
        return Ok(Some(argument_from(text)));
    }
    // Exit 1 with only object ids or nothing is Git's answer about the word; every other failure is unanswered.
    if output.code == Some(1) && mentions_only_object_ids(output.stdout.as_slice()) {
        return Ok(None);
    }
    let said: String = String::from_utf8_lossy(output.stderr.as_slice())
        .trim()
        .to_string();
    let ending: String = match output.code {
        Some(code) => format!("Git exited {code} and said `{said}`"),
        None => String::from("Git was ended by a signal before it answered"),
    };
    return Err(format!(
        "the guard could not find out which object the word `{}` of this command names: {ending}, so the guard cannot tell what would be overwritten",
        String::from_utf8_lossy(word),
    ));
}

/// What:
///  Whether Git's answer looks like a list of object ids,
///  each optionally prefixed with `^`,
///  or nothing.
///  `&[u8]` borrows the answer;
///  `bool` says whether every non-empty line is such an id.
/// Why:
///  `rev-parse --verify` refuses a range with exit 1 and prints its ends,
///  which is an answer about the word and not a failure of the question.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const mentionsOnlyIds = (answer) => answer.trim().split('\n').every((line) => /^\^?[0-9a-f]+$/.test(line.trim()));
/// ```
fn mentions_only_object_ids(answer: &[u8]) -> bool {
    for line in answer.split(is_line_feed_byte) {
        let entry: &[u8] = trimmed(line);
        if entry.is_empty() {
            continue;
        }
        let id: &[u8] = entry.strip_prefix(b"^").unwrap_or(entry);
        if id.is_empty() || !id.iter().all(u8::is_ascii_hexdigit) {
            return false;
        }
    }
    return true;
}

/// What:
///  The merge base of a word Git parses as the symmetric difference of two commits,
///  or nothing for every other word Git resolves to no single object.
///  `Option<OsString>` is the merge base's object id or nothing.
/// Why:
///  `git checkout -f A...B`,
///  `git switch -f --detach A...B` and `git restore --source=A...B` write the merge base while `rev-parse --verify`,
///  `ls-tree` and `cat-file -t` refuse that spelling;
///  every other multi-object shape (`A..B`,
///  `A^!`,
///  `A^@`) is one Git's own command rejects.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // mergeBaseOfASymmetricRange(facts, 'main...other') === the merge base's id;
/// ```
fn merge_base_of_a_symmetric_range(
    facts: &mut GitFacts,
    named: &OsStr,
) -> Result<Option<OsString>, String> {
    // Ask Git what the word parses into, before deciding whether it is a symmetric range.
    let mut arguments: Vec<OsString> = query_arguments(
        facts,
        &[
            "--no-optional-locks",
            "rev-parse",
            "--revs-only",
            "--end-of-options",
        ],
    );
    arguments.push(named.to_os_string());
    let output: MetadataOutput = facts.query(arguments, "what a word of this command parses as")?;
    if !output.success {
        let said: String = String::from_utf8_lossy(output.stderr.as_slice())
            .trim()
            .to_string();
        return Err(format!(
            "the guard could not find out what the word `{}` of this command names: Git exited {} and said `{said}`",
            named.to_string_lossy(),
            match output.code {
                Some(code) => code.to_string(),
                None => String::from("by a signal"),
            },
        ));
    }
    // Split the parsed entries into plain ids and caret-prefixed ones.
    let mut plain: Vec<Vec<u8>> = Vec::<Vec<u8>>::new();
    let mut merged: Vec<Vec<u8>> = Vec::<Vec<u8>>::new();
    for line in output.stdout.split(is_line_feed_byte) {
        let entry: &[u8] = trimmed(line);
        if entry.is_empty() {
            continue;
        }
        if let Some(id) = entry.strip_prefix(b"^") {
            merged.push(id.to_vec());
        } else {
            plain.push(entry.to_vec());
        }
    }
    // Only two plain commits can be the symmetric difference of two commits.
    if plain.len() != 2 {
        return Ok(None);
    }
    // A single excluded id that is neither end is the merge base Git already printed.
    if merged.len() == 1 && merged.first() != plain.first() && merged.first() != plain.get(1) {
        let mut argument: Option<OsString> = None;
        if let Some(found) = merged.first() {
            argument = Some(argument_from(found.as_slice()));
        }
        return Ok(argument);
    }
    if !merged.is_empty() {
        return Ok(None);
    }
    // Otherwise ask merge-base for the two commits.
    let mut merging: Vec<OsString> = query_arguments(facts, &["--no-optional-locks", "merge-base"]);
    merging.push(argument_from(
        plain.first().expect("two plain entries").as_slice(),
    ));
    merging.push(argument_from(
        plain.get(1).expect("two plain entries").as_slice(),
    ));
    let answer: MetadataOutput = facts.query(merging, "the merge base this command writes")?;
    if !answer.success {
        if answer.code == Some(1) && trimmed(answer.stdout.as_slice()).is_empty() {
            return Ok(None);
        }
        let said: String = String::from_utf8_lossy(answer.stderr.as_slice())
            .trim()
            .to_string();
        return Err(format!(
            "the guard could not find out which merge base the word `{}` of this command names: Git exited {} and said `{said}`",
            named.to_string_lossy(),
            match answer.code {
                Some(code) => code.to_string(),
                None => String::from("by a signal"),
            },
        ));
    }
    // Take the first line Git printed as the merge base's id.
    let found: &[u8] = answer
        .stdout
        .split(is_line_feed_byte)
        .next()
        .unwrap_or_default();
    let merge_base: &[u8] = trimmed(found);
    if merge_base.is_empty() {
        return Ok(None);
    }
    return Ok(Some(argument_from(merge_base)));
}

/// What:
///  What kind of object one id is by Git's own answer,
///  or nothing when Git did not say.
///  `Option<ObjectKind>` is the kind or nothing.
/// Why:
///  A resolved object that cannot be listed is either a blob no form writes as a tree
///  or a read that failed;
///  Git's own type is what tells them apart.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // objectKind(facts, id) === 'tree' | 'commit' | 'blob' | 'tag' | undefined;
/// ```
fn object_kind(
    facts: &mut GitFacts,
    object: &OsStr,
) -> Result<Option<ObjectKind>, String> {
    // Ask Git's own cat-file -t for the kind of the object.
    let mut arguments: Vec<OsString> =
        query_arguments(facts, &["--no-optional-locks", "cat-file", "-t"]);
    arguments.push(object.to_os_string());
    let output: MetadataOutput =
        facts.query(arguments, "what kind of object this command writes")?;
    if !output.success {
        if output.code.is_none() {
            return Err(String::from(
                "Git was ended by a signal while the guard asked what kind of object a word names, so it cannot tell what this command would write over",
            ));
        }
        return Ok(None);
    }
    return Ok(match trimmed(output.stdout.as_slice()) {
        b"tree" => Some(ObjectKind::Tree),
        b"commit" => Some(ObjectKind::Commit),
        b"blob" => Some(ObjectKind::Blob),
        b"tag" => Some(ObjectKind::Tag),
        _ => None,
    });
}

/// What:
///  Every path of the tree one object id names,
///  as Git printed them.
///  `&OsStr` borrows the object id;
///  `Result<Vec<Vec<u8>>, String>` is the paths or a failure.
/// Why:
///  `ls-tree -r -z --name-only --full-tree` names every path from the top of the worktree
///  with each path's exact bytes,
///  and a listing that failed is never read as an empty tree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // const paths = await git(['ls-tree', '-r', '-z', '--name-only', '--full-tree', id]);
/// ```
fn listed_paths_of(
    facts: &mut GitFacts,
    object: &OsStr,
) -> Result<Vec<Vec<u8>>, String> {
    // Ask Git to list the whole tree of the resolved object.
    let mut arguments: Vec<OsString> = query_arguments(
        facts,
        &[
            "--no-optional-locks",
            "ls-tree",
            "-r",
            "-z",
            "--name-only",
            "--full-tree",
        ],
    );
    arguments.push(object.to_os_string());
    let output: MetadataOutput = facts.query(arguments, "the tree of a revision")?;
    if !output.success {
        let said: String = String::from_utf8_lossy(output.stderr.as_slice())
            .lines()
            .next()
            .unwrap_or_default()
            .trim()
            .to_string();
        return Err(format!(
            "monochromatic-git-policy-cli: git ls-tree could not read the tree of `{}`: {said}. Nothing this command would write over was judged, so it did not run.",
            object.to_string_lossy()
        ));
    }
    return Ok(nul_separated_paths(output.stdout.as_slice()));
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

/// What:
///  The argument list of one query over the caller's global options and the given tokens.
///  `Vec<OsString>` owns each argument;
///  `&GitFacts` borrows the provider.
/// Why:
///  Every query starts from the same prefix,
///  and one builder keeps each call on one line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const queryArguments = (facts, tokens) => [...facts.global_prefix, ...tokens];
/// ```
fn query_arguments(
    facts: &GitFacts,
    tokens: &[&str],
) -> Vec<OsString> {
    // Copy the caller's global options and append each token as its own argument.
    let mut arguments: Vec<OsString> = facts.global_prefix.clone();
    for token in tokens {
        arguments.push(OsString::from(*token));
    }
    return arguments;
}

/// What:
///  The refusal sentence for a word whose object kind Git did not answer.
///  `&OsStr` borrows the word.
/// Why:
///  Two readings ask the same question and share this sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const unknownObjectKind = (word) => `the guard could not find out what kind of object the word \`${word}\` names, so it cannot tell what this command would write over`;
/// ```
fn unknown_object_kind(named: &OsStr) -> String {
    return format!(
        "the guard could not find out what kind of object the word `{}` names, so it cannot tell what this command would write over",
        named.to_string_lossy()
    );
}

/// What:
///  The same bytes without leading or trailing whitespace.
///  `&[u8]` borrows them;
///  `&[u8]` is the same slice without the whitespace.
/// Why:
///  `rev-parse` and `cat-file` end their answers with a line feed,
///  and a trailing one would make every comparison unequal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const trimmed = (bytes) => bytes.replace(/^\s+|\s+$/g, '');
/// ```
fn trimmed(bytes: &[u8]) -> &[u8] {
    // Move the start past leading whitespace and the end before trailing whitespace.
    let mut start: usize = 0;
    let mut end: usize = bytes.len();
    while start < end && bytes[start].is_ascii_whitespace() {
        start += 1;
    }
    while end > start && bytes[end - 1].is_ascii_whitespace() {
        end -= 1;
    }
    return &bytes[start..end];
}

//! What:
//!  The Git questions one tree-word resolution asks:
//!  the object a word names without peeling it,
//!  whether an answer looks like a list of object ids,
//!  the merge base of a symmetric range,
//!  an object's kind,
//!  the paths of an object's tree,
//!  and the small argument and byte helpers those questions share.
//! Why:
//!  The resolution of one form's revision word decides which command reads what,
//!  and every question it asks of Git is one kind of reading that belongs beside the others in
//!  `repository_facts_the_tree_word_resolution.rs`.
//!  Keeping those readings here lets that resolution stay focused on which word a form resolves.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const id = await singleObject(facts, word);
//! const kind = await objectKind(facts, id);
//! const paths = await listedPathsOf(facts, id);
//! ```

/// Import the reading of one NUL-separated list of paths.
use crate::rules_about_what_a_command_may_do::rules_about_where_a_command_may_run::does_this_worktree_hold_uncommitted_state::nul_separated_paths;
/// Import the provider whose Git answers the questions.
use crate::names_kept_from_the_earlier_release::the_provider_that_asks_real_git_for_a_repository_fact::repository_facts_git_provider::GitFacts;
/// Import the captured query output and its byte helpers.
use crate::running_the_real_git_program::the_decisions_records_and_answer_of_one_git_step::the_output_a_captured_query_gives::MetadataOutput;
/// Import the exact-bytes conversion for a ref or object name.
use crate::understanding_the_git_command_you_typed::what_each_git_command_accepts::command_discard_written_paths::argument_from;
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
pub(super) enum ObjectKind {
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
pub(super) fn single_object(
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
pub(super) fn merge_base_of_a_symmetric_range(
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
pub(super) fn object_kind(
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
pub(super) fn listed_paths_of(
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
pub(super) fn unknown_object_kind(named: &OsStr) -> String {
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

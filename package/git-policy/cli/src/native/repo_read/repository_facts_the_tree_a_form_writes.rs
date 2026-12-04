//! What:
//!  The tree a forced form writes,
//!  read from one real-Git `git ls-tree` answer:
//!  the revision the form names,
//!  or `HEAD`'s content,
//!  or the refusal that names the word Git did not read as a tree.
//! Why:
//!   The ignored files and the untracked files a form would write over are compared with this tree,
//!  and a word `git ls-tree` does not list is not `HEAD`'s tree:
//!  Git resolves some of those words by its own branch guess,
//!  so reading one as `HEAD`'s measured a tree Git does not write.
//!  The reading lives beside the two facts that share it,
//!  so each of them stays within its line bound.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // const paths = await treeTheFormWrites(facts, 'topic');
//! ```

/// The expression Git resolves for a shorthand only `switch` and `checkout` read.
use crate::command_discard::previous_branch_expression;
/// The opt-out every refusal of this guard prints.
use crate::escape_hatch::WORKTREE_ENFORCEMENT_ESCAPE_HATCH;
/// The captured-query runner's output type and its byte helpers.
use crate::git_metadata::MetadataOutput;
/// The provider whose Git,
///  global options and environment answer the queries.
use crate::repository_facts_git_provider::GitFacts;
/// The directory the command runs in,
///  which is where a word naming a path of the worktree is resolved.
use crate::repository_location::effective_directory;
/// The reading of one `git ls-tree` answer's NUL-separated paths.
use crate::rule_worktree_dirty::nul_separated_paths;
/// The worktree top of an identity.
use crate::worktree_identity::worktree_root;
/// `OsStr`/`OsString` are borrowed/owned operating-system text of raw bytes.
use std::ffi::{
    OsStr,
    OsString,
};
/// `PathBuf` is an owned filesystem path of raw bytes.
use std::path::PathBuf;

/// What:
///  One `git ls-tree` answer:
///  the paths Git listed,
///  or the words Git printed when it listed none.
///  An `enum` is a closed set of named alternatives.
/// Why:
///   A word no revision resolves,
///  a tree whose object cannot be read and a read a signal ended all list no path,
///  and the guard must never read any of them as `HEAD`'s tree;
///  keeping Git's own words is what tells a person which of them this was.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TreeReading = { kind: 'paths'; paths: Buffer[] } | { kind: 'not-listed'; words: string; endedByASignal: boolean };
/// ```
pub(super) enum TreeReading {
    /// Every path the tree holds,
    /// as Git printed them.
    Paths(Vec<Vec<u8>>),
    /// Git read the name and listed no tree.
    NotListed {
        /// The first line of what Git wrote about it,
        /// empty when it wrote nothing.
        words: String,
        /// The read ended without an exit status,
        /// so Git never answered at all.
        ended_by_a_signal: bool,
    },
}

/// What:
///  Every path the given revision's tree holds,
///  as Git printed them,
///  or the words Git printed when it listed none.
///  `Result<A, B>` is "either success `A` or failure `B`".
/// Why:
///   `-r` reads the whole tree and `-z` keeps every path's bytes exactly as they are;
///  a Git that cannot start or answer at all is a failure,
///  and a Git that answered with no tree says so in its own words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function treePaths(facts: GitFacts, revision: string): Promise<TreeReading>;
/// ```
pub(super) fn tree_paths(
    facts: &mut GitFacts,
    revision: &OsStr,
) -> Result<TreeReading, String> {
    // `-` is the previous branch only to `switch` and `checkout`, so it is read as the expression Git does
    //  resolve wherever an object name is read.
    let named: OsString = match previous_branch_expression(revision.as_encoded_bytes()) {
        Some(expression) => OsString::from(String::from_utf8_lossy(expression).into_owned()),
        None => revision.to_os_string(),
    };
    let mut arguments: Vec<OsString> = facts.global_prefix.clone();
    for token in ["ls-tree", "-r", "-z", "--name-only"] {
        arguments.push(OsString::from(token));
    }
    arguments.push(named);
    let output: MetadataOutput = facts.query(arguments, "the tree of a revision")?;
    // Git answered with no tree: its own line, and whether it answered at all.
    if !output.success {
        return Ok(TreeReading::NotListed {
            words: first_line(output.stderr.as_slice()),
            ended_by_a_signal: output.code.is_none(),
        });
    }
    return Ok(TreeReading::Paths(nul_separated_paths(
        output.stdout.as_slice(),
    )));
}

/// What:
///  The paths of the tree a forced form writes,
///  or the refusal that names the word Git did not read as a tree.
///  `&OsStr` borrows the revision the form names.
/// Why:
///   A name Git reads only by its own branch guess,
///  a tree whose object cannot be read,
///  and a read a signal ended are one answer from `git ls-tree`,
///  and reading any of them as `HEAD`'s tree measures a tree Git does not write:
///  the guard then lets a write replace the ignored file the tree Git writes tracks.
///  The crate's rule is that a question Git cannot read stops the command,
///  never that it reads as clean,
///  so the refusal names the revision,
///  the words Git printed,
///  and the opt-out that runs the form as real Git runs it.
///  A word that names an entry of the worktree is a path to Git and not a tree,
///  and the guard reads `HEAD`'s tree for it as it always did,
///  because `git checkout <path>` writes the index's entry at that path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function tree_the_form_writes(facts, 'topic'): Promise<string[]>; // throws
/// ```
pub(super) fn tree_the_form_writes(
    facts: &mut GitFacts,
    revision: &OsStr,
) -> Result<Vec<Vec<u8>>, String> {
    // `match` unpacks the two answers; `Ok`/`Err` are the success/failure variants.
    return match tree_paths(facts, revision)? {
        TreeReading::Paths(paths) => Ok(paths),
        // Git reads the word as a path, so the guard keeps the reading it has always had of that form.
        TreeReading::NotListed {
            ..
        } if names_a_path_of_the_worktree(facts, revision) => {
            return tree_the_head_writes(facts);
        }
        TreeReading::NotListed {
            words,
            ended_by_a_signal,
        } => Err(cannot_read_the_tree(
            revision,
            words.as_str(),
            ended_by_a_signal,
        )),
    };
}

/// What:
///  `HEAD`'s tree,
///  or the refusal that names it.
/// Why:
///   A form that names no tree writes `HEAD`'s content,
///  and a word Git reads as a path has that same tree read for it;
///  an unreadable `HEAD` is a failure and never an empty answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function tree_the_head_writes(facts): Promise<string[]>; // throws
/// ```
fn tree_the_head_writes(facts: &mut GitFacts) -> Result<Vec<Vec<u8>>, String> {
    // `match` unpacks the two answers of `HEAD`'s tree.
    return match tree_paths(facts, OsStr::new("HEAD"))? {
        TreeReading::Paths(paths) => Ok(paths),
        TreeReading::NotListed {
            words,
            ended_by_a_signal,
        } => Err(cannot_read_the_tree(
            OsStr::new("HEAD"),
            words.as_str(),
            ended_by_a_signal,
        )),
    };
}

/// What:
///  Whether Git would read this word as a path of the worktree rather than as a tree.
///  `bool` is true or false.
/// Why:
///   `git checkout <path>` writes the index's entry at that path and reads no tree,
///  so refusing such a word would refuse a command Git runs;
///  a word that names no entry of the worktree is the tree-ish Git either resolves or refuses.
///  The location is one query the invocation usually asked already,
///  so a cached answer costs no Git start.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function names_a_path_of_the_worktree(facts, 'a.txt'): Promise<boolean>;
/// ```
fn names_a_path_of_the_worktree(
    facts: &mut GitFacts,
    revision: &OsStr,
) -> bool {
    // `let Ok(x) = ... else { return false; }` unwraps the location or answers no.
    let Ok(location) = facts.location() else {
        return false;
    };
    // `let Some(x) = ... else { return false; }` unwraps the worktree top or answers no.
    let Some(root) = worktree_root(&location.identity) else {
        return false;
    };
    let mut named: PathBuf = effective_directory(root, location.prefix.as_slice());
    // `.push` appends the word unchanged, as the shell would have passed it to Git.
    named.push(revision);
    // `.is_ok()` is true when the entry stands there, a link included.
    return named.symlink_metadata().is_ok();
}

/// What:
///  The sentence for a form whose tree Git did not list:
///  the word Git was given,
///  what it said,
///  and the two ways forward.
/// Why:
///   A person reads which word was not read as a tree,
///  that nothing of their work is judged from it,
///  and how to have Git's own tree read instead;
///  a read that ended without an answer is told apart from Git's refusal of the name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const cannotReadTheTree = (revision: string, words: string, ended: boolean): string => `...`;
/// ```
fn cannot_read_the_tree(
    revision: &OsStr,
    words: &str,
    ended_by_a_signal: bool,
) -> String {
    let named: String = revision.to_string_lossy().into_owned();
    // Git answered with no tree, so its own line is what a person reads.
    let said: String = if ended_by_a_signal {
        String::from("the read ended without an exit status, so Git never answered")
    } else if words.is_empty() {
        String::from("Git printed no reason")
    } else {
        words.to_string()
    };
    return format!(
        "monochromatic-git-policy-cli: git ls-tree could not read the tree of `{named}`: {said}. A word only a \
         remote-tracking ref holds, a tree whose object cannot be read and a read a signal ended all reach here, and \
         none of them is read as HEAD's tree, because Git writes the tree its own branch guess resolves that word to. \
         Nothing this command would write over was judged, so it did not run. Name the ref Git would resolve \
         (`origin/{named}`), or pass {WORKTREE_ENFORCEMENT_ESCAPE_HATCH} directly after the subcommand if you mean it.",
    );
}

/// What:
///  The first line of a stream Git wrote,
///  without the whitespace around it.
///  `&[u8]` borrows the bytes of the stream.
/// Why:
///   Git's first line names the failure,
///  and a message that carried the whole stream would bury the name the person acts on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const firstLine = (stream: Buffer): string => stream.toString().split('\n')[0].trim();
/// ```
fn first_line(stream: &[u8]) -> String {
    return String::from_utf8_lossy(stream)
        .lines()
        .next()
        .unwrap_or_default()
        .trim()
        .to_string();
}

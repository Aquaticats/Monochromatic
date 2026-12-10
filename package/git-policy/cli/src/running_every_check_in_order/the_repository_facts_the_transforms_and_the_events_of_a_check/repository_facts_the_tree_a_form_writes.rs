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
use crate::understanding_the_git_command_you_typed::what_each_git_command_accepts::command_discard::previous_branch_expression;
/// The reading of one `git ls-tree` answer's NUL-separated paths.
use crate::rules_about_what_a_command_may_do::rules_about_where_a_command_may_run::does_this_worktree_hold_uncommitted_state::nul_separated_paths;
/// The opt-out every refusal of this guard prints.
use crate::understanding_the_git_command_you_typed::spellings_that_switch_the_wrapper_off::escape_hatch_spellings::WORKTREE_ENFORCEMENT_ESCAPE_HATCH;
/// The provider whose Git,
///  global options and environment answer the queries.
use crate::names_kept_from_the_earlier_release::the_provider_that_asks_real_git_for_a_repository_fact::repository_facts_git_provider::GitFacts;
/// The captured-query runner's output type and its byte helpers.
use crate::running_the_real_git_program::the_decisions_records_and_answer_of_one_git_step::the_output_a_captured_query_gives::MetadataOutput;
/// `OsStr`/`OsString` are borrowed/owned operating-system text of raw bytes.
use std::ffi::{
    OsStr,
    OsString,
};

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
///  `--full-tree` names every path from the top of the worktree,
///  whatever directory the command runs in,
///  because each name is then asked anchored at that top;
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
    // Without `--full-tree` Git lists the caller's subtree alone, named relative to it, and every name is then asked
    //  anchored at the top, where it names no path the tree holds.
    for token in ["ls-tree", "-r", "-z", "--name-only", "--full-tree"] {
        arguments.push(OsString::from(token));
    }
    arguments.push(named);
    let output: MetadataOutput = facts.query(arguments, "the tree of a revision")?;
    // Git answered with no tree: its own line, and whether it answered at all.
    if !output.success {
        // The first line is the one that names the failure; a whole stream would bury it.
        let words: String = String::from_utf8_lossy(output.stderr.as_slice())
            .lines()
            .next()
            .unwrap_or_default()
            .trim()
            .to_string();
        return Ok(TreeReading::NotListed {
            words,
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
        // Git reads the word as a path, so the guard keeps the reading it has always had of that form:
        // `HEAD`'s tree, or the refusal that names `HEAD`.
        TreeReading::NotListed {
            ..
        } if names_a_path_of_the_worktree(facts, revision) => {
            // `match` unpacks `HEAD`'s own answer; an unreadable `HEAD` is a failure, never an empty answer.
            match tree_paths(facts, OsStr::new("HEAD"))? {
                TreeReading::Paths(paths) => Ok(paths),
                TreeReading::NotListed {
                    words,
                    ended_by_a_signal,
                } => Err(cannot_read_the_tree(
                    OsStr::new("HEAD"),
                    words.as_str(),
                    ended_by_a_signal,
                )),
            }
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
///  Whether Git reads this word as a path of the worktree rather than as a revision.
///  `bool` is true or false.
/// Why:
///   `git checkout <path>` writes the index's entry at that path and reads no tree,
///  so refusing such a word would refuse a command Git runs;
///  a word that names no path is the tree-ish Git either resolves or refuses.
///  `git rev-parse` answers it in Git's own words:
///  it prints an object name for a revision,
///  and the word itself for a path of the working tree.
///  One query is asked,
///  and only where the listing already refused the word.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function names_a_path_of_the_worktree(facts, 'a.txt'): Promise<boolean>;
/// ```
fn names_a_path_of_the_worktree(
    facts: &mut GitFacts,
    revision: &OsStr,
) -> bool {
    let mut arguments: Vec<OsString> = facts.global_prefix.clone();
    arguments.push(OsString::from("rev-parse"));
    // `.to_os_string()` copies the word's bytes unchanged, so a name that is not UTF-8 reaches Git as it is.
    arguments.push(revision.to_os_string());
    // `let Ok(x) = ... else { return false; }` unwraps the answer or reads the word as no path.
    let Ok(output) = facts.query(arguments, "whether a word names a path") else {
        return false;
    };
    if !output.success {
        return false;
    }
    // `.trim_ascii()` drops the line feed Git ends its answer with, and the bytes are compared unchanged.
    return output.stdout.trim_ascii() == revision.as_encoded_bytes();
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

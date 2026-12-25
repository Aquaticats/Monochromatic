//! What:
//!  The two readings of `git reflog expire --dry-run`'s answer:
//!  the answer Git gave for the entries this program read,
//!  and whether that answer is about exactly those entries.
//! Why:
//!  Git's own expiry is what decides which of the repository's reflog entries a collection still keeps,
//!  and its answer is the only place that decision is written.
//!  The words of that answer are Git's,
//!  not this crate's,
//!  so the reading of them stands on its own and a control can hand it an answer of its own:
//!  an answer about other lines than this program read must count no entry at all,
//!  because counting a name the collection drops deletes the only thing that holds a commit.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const kept: boolean[] | undefined = theEntriesGitKeeps(context, commonDir, asked, messages);
//! const read: boolean[] | undefined = theAnswersGitGave('keep commit: c1\n', ['commit: c1']);
//! ```

// What:     `use crate::running_the_real_git_program::the_word_a_typed_line_names_and_running_git_for_it::transaction_git::{GitContext, GitOutput, GitRequest, run_git};` imports how a Git is started and
//           what it answers.
// Why:      Git's own expiry is asked rather than inferred, because the repository's `gc.reflogExpire` settings and
//           Git's defaults for them are Git's to apply and no number of them is written here.
//
// In TS you'd write (pseudocode):
// ```ts
// import { runGit, type GitContext, type GitOutput, type GitRequest } from '../transaction/transaction_git';
// ```
use crate::running_the_real_git_program::the_word_a_typed_line_names_and_running_git_for_it::transaction_git::run_git;
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::{
    GitContext,
    GitOutput,
    GitRequest,
};
// What:     `use std::ffi::OsString;` imports owned operating-system text.
// Why:      A Git argument is an `OsString`, because a path may hold bytes no `String` can.
//
// In TS you'd write (pseudocode):
// ```ts
// // No 1:1 equivalent — a string is text; a path is bytes that need not be text.
// ```
use std::ffi::OsString;
// What:     `use std::path::Path;` imports the borrowed path type (its owned sibling is `PathBuf`).
// Why:      The repository's common Git directory is lent to the question, never kept.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Path } from '../paths';
// ```
use std::path::Path;

/// What:
///  The most references one `git reflog expire --dry-run` is asked about.
/// Why:
///  Every reference was once put on one command line:
///  7,318 refs made 676,529 characters (issue 7320,
///  measured 2026-12-25 on the main checkout's commit service).
///  Asking in portions keeps each command line bounded,
///  in the same class of chunk size as `PATHSPEC_CHUNK_SIZE`
///  (splitting one command into several starts of the same command,
///  so only the number of starts changes).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const REFERENCES_PER_EXPIRY_CALL = PATHSPEC_CHUNK_SIZE;
/// ```
pub(super) const REFERENCES_PER_EXPIRY_CALL: usize =
    crate::reading_what_a_commit_would_save::reading_the_bytes_a_commit_would_save::paths_per_git_command::PATHSPEC_CHUNK_SIZE;

/// What:
///  The ranges of `asked` that one expiry question names.
/// Why:
///  Git's answer is read in the order the references were asked about,
///  so splitting the questions keeps the answers in the same order as the entries they judge.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function portionsOfReferences(asked: string[]): Range[]; // [{ start: 0, end: 2048 }, ...]
/// ```
pub(super) fn portions_of_references(asked: &[&str]) -> Vec<std::ops::Range<usize>> {
    let mut portions: Vec<std::ops::Range<usize>> = Vec::new();
    let mut start: usize = 0;
    while start < asked.len() {
        let end: usize = start
            .saturating_add(REFERENCES_PER_EXPIRY_CALL)
            .min(asked.len());
        portions.push(start..end);
        start = end;
    }
    return portions;
}

/// What:
///  The arguments of one `git reflog expire --dry-run --verbose` question about `references`.
/// Why:
///  A question whose references were limited says the same option words and only the bounded list,
///  so a control can read the words one call carries.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const args = expiryCallArguments('/repo/.git', ['HEAD', 'refs/heads/main']);
/// ```
pub(super) fn expiry_call_arguments(
    common_dir: &Path,
    references: &[&str],
) -> Vec<OsString> {
    let mut arguments: Vec<OsString> = [
        OsString::from("--git-dir"),
        common_dir.as_os_str().to_os_string(),
        OsString::from("reflog"),
        OsString::from("expire"),
        OsString::from("--dry-run"),
        OsString::from("--verbose"),
    ]
    .to_vec();
    for reference in references {
        arguments.push(OsString::from(*reference));
    }
    return arguments;
}

/// What:
///  For each entry of the references named,
///  in the order they are named,
///  whether Git's own expiry keeps it,
///  or nothing when Git read other lines than this program did.
/// Why:
///  `git reflog expire --dry-run` prunes nothing and says of every entry it reads whether it would keep or prune it,
///  so the repository's own settings answer:
///  its `gc.reflogExpire` and its `gc.reflogExpireUnreachable`,
///  the defaults Git gives them,
///  and a value a pattern of the repository gives one reference,
///  none of which is a number this file may hold.
///  The question is asked of the common Git directory,
///  because the logs read here are the repository's and a worktree's own die with it.
///  Each answer is read against the message of the entry it is about,
///  so an answer about other lines than this program read is told apart from one about these,
///  which Git's own reader makes when it skips a line whose time it cannot read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theEntriesGitKeeps(context, commonDir, asked, messages): boolean[] | undefined; // throws the reason
/// ```
pub(super) fn the_entries_git_keeps(
    context: &GitContext,
    common_dir: &Path,
    asked: &[&str],
    messages_per_reference: &[usize],
    messages: &[&str],
) -> Result<Option<Vec<bool>>, String> {
    let mut keeps: Vec<bool> = Vec::new();
    let mut message_start: usize = 0;
    for portion in portions_of_references(asked) {
        let references: &[&str] = &asked[portion.clone()];
        let count: usize = messages_per_reference[portion]
            .iter()
            .copied()
            .fold(0usize, usize::saturating_add);
        let message_end: usize = message_start.saturating_add(count);
        let request: GitRequest = GitRequest {
            cwd: common_dir.to_path_buf(),
            arguments: expiry_call_arguments(common_dir, references),
            without_prefix: true,
            ..GitRequest::default()
        };
        let output: GitOutput = match run_git(context, &request) {
            Ok(output) => output,
            Err(error) => {
                return Err(format!(
                    "nothing proves which reflog entries outlive the worktree ({error})"
                ));
            }
        };
        if output.code != Some(0) {
            return Err(format!(
                "nothing proves which reflog entries outlive the worktree ({})",
                String::from_utf8_lossy(output.stderr.as_slice()).trim()
            ));
        }
        let answer: String = String::from_utf8_lossy(output.stdout.as_slice()).into_owned();
        let Some(kept) = the_answers_git_gave(
            answer.as_str(),
            &messages[message_start.min(messages.len())..message_end.min(messages.len())],
        )?
        else {
            // An answer about other entries than this program read keeps every entry out of the count.
            return Ok(None);
        };
        keeps.extend(kept);
        message_start = message_end;
    }
    if message_start != messages.len() {
        // A reference list and the entries read from its logs disagreed, so no answer counts.
        return Ok(None);
    }
    return Ok(Some(keeps));
}

/// What:
///  The answers in one dry run's output,
///  one per entry of `messages`,
///  or nothing when the output is about other entries than those.
/// Why:
///  The reading is the whole of what ties an answer to an entry,
///  so it is one function a control can hand an answer of its own:
///  Git 2.56.1 writes `keep` for an entry it keeps,
///  `would prune` under `--all` and `prune` for a reference named on the command line for one it would prune,
///  and the message of the entry it judged after each of them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theAnswersGitGave('keep commit: c1\n', ['commit: c1']): boolean[] | undefined; // throws the reason
/// ```
pub(super) fn the_answers_git_gave(
    output: &str,
    messages: &[&str],
) -> Result<Option<Vec<bool>>, String> {
    let mut keeps: Vec<bool> = Vec::new();
    let mut said: Vec<&str> = Vec::new();
    for line in output.lines() {
        // What:     the entry a line of the answer is about, after the word that says what becomes of it.
        // Why:      both of Git's words for a prune are its dry run's own, and neither prunes anything here.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const judged = line.startsWith('keep ') ? [true, line.slice(5)] : ...;
        // ```
        let judged: Option<(bool, &str)> = if let Some(rest) = line.strip_prefix("keep ") {
            Some((true, rest))
        } else if let Some(rest) = line.strip_prefix("would prune ") {
            Some((false, rest))
        } else if let Some(rest) = line.strip_prefix("prune ") {
            Some((false, rest))
        } else {
            None
        };
        let Some((kept, after_the_word)) = judged else {
            return Err(String::from(
                "nothing proves which reflog entries outlive the worktree, because one line of Git's answer is neither \
                 keeping nor pruning an entry",
            ));
        };
        // Git 2.56.1 writes one space after `keep` and two after a prune word, so the spaces are read past before the
        // message is compared with the one the entry itself carries.
        let message: &str = after_the_word.trim_start_matches(' ');
        keeps.push(kept);
        said.push(message);
    }
    // What:     whether the answer is about exactly the entries this program read, message for message.
    // Why:      an answer about a different number of entries, or about other messages, belongs to lines this program
    //           did not read, so no entry can be paired with it and none of them may count as a name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (said.length !== messages.length) return undefined;
    // if (said.some((message, index) => message !== messages[index])) return undefined;
    // ```
    if said.len() != messages.len() {
        return Ok(None);
    }
    for (index, message) in said.iter().enumerate() {
        if *message != messages[index] {
            return Ok(None);
        }
    }
    return Ok(Some(keeps));
}

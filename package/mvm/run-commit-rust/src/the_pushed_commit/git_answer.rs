//! What one Git question answered,
//! the limits on asking it,
//! and the words a failed question gives a refusal.
//!
//! This file replaces `package/mvm/cli/src/backend/run-commit/commit-git-query.ts`.
//! It starts no program:
//! the caller hands in `ask_git`,
//! and the program that uses this crate runs Git with its own deadline runner.

/// Import the text cuts the failure words are made of.
/// What:
///     `js_trim` cuts JavaScript whitespace from both ends and
///     `excerpt_of_command_output` quotes a long output by its two ends.
///     Their siblings are the hash test and the word cuts in the same file,
///     which this file does not need.
/// Why:
///     A failed question's words quote Git's standard error trimmed,
///     and cut in the middle when it is long.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { excerptOfCommandOutput } from '../command-output-excerpt.ts';
/// // and String.prototype.trim for the trimming.
/// ```
use crate::the_pushed_commit::text_and_hashes::{
    excerpt_of_command_output,
    js_trim,
};

/// Longest one host Git query may take before the run treats it as unanswered.
/// What:
///     This is today's `GIT_QUERY_TIMEOUT_MS` value from
///     `package/mvm/cli/src/backend/run-commit/commit-git-query.ts:16`.
///     Its sibling {@link GIT_STATUS_TIMEOUT_MS} bounds the worktree status,
///     which reads every file and may take far longer.
/// Why:
///     A query that never answers must not hold the run,
///     and the caller hands this limit to its Git runner.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const GIT_QUERY_TIMEOUT_MS = 60_000;
/// ```
pub const GIT_QUERY_TIMEOUT_MS: u64 = 60_000;

/// Longest `git status` may take before the run treats it as never ending.
/// What:
///     This is today's `GIT_STATUS_TIMEOUT_MS` value from
///     `package/mvm/cli/src/backend/run-commit/commit-git-query.ts:27`.
///     Its sibling {@link GIT_QUERY_TIMEOUT_MS} bounds every other query.
/// Why:
///     A status looks at every file of the worktree,
///     so a slow disk costs time and not the run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const GIT_STATUS_TIMEOUT_MS = 1_800_000;
/// ```
pub const GIT_STATUS_TIMEOUT_MS: u64 = 1_800_000;

/// Milliseconds in a second,
/// for the words a person reads.
/// What:
///     This is today's `MILLISECONDS_PER_SECOND` value from
///     `package/mvm/cli/src/backend/run-commit/commit-git-query.ts:32`.
///     Its sibling is the millisecond limit itself,
///     which counts the runner's deadline.
/// Why:
///     The failure words name the limit in seconds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MILLISECONDS_PER_SECOND = 1_000;
/// ```
const MILLISECONDS_PER_SECOND: u64 = 1_000;

/// What one host Git query answered.
/// What:
///     `GitAnswer` holds the exit status,
/// both streams as text,
///     and the limit the query passed when its runner ended it.
///     Its siblings are a borrowed view of the same answers,
///     which the caller cannot keep past the runner's own buffers.
/// Why:
///     Every question of this folder reads an answer of this shape,
///     and the runner the program hands in fills it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type GitAnswer = { status: number; stdout: string; stderr: string; endedAfterMs?: number };
/// ```
pub struct GitAnswer {
    /// What:
    ///     `status` is the exit status the child reported,
    ///     or 1 when a signal ended it.
    ///     Its sibling is the signal name,
    ///     which today's answer does not keep.
    /// Why:
    ///     Zero alone means Git answered,
    ///     and every refusal names this status.
    pub status: i32,
    /// What:
    ///     `stdout` owns the standard output the child printed.
    ///     Its sibling is the borrowed `&str`,
    ///     which cannot outlive the runner's buffers.
    /// Why:
    ///     Hashes,
    ///     branch names and remote answers are read from it.
    pub stdout: String,
    /// What:
    ///     `stderr` owns the standard error the child printed.
    ///     Its sibling is `stdout` above,
    ///     which holds answers rather than complaints.
    /// Why:
    ///     A failed question quotes it in its refusal.
    pub stderr: String,
    /// What:
    ///     `ended_after_ms` is the limit the query passed,
    ///     or nothing when Git ended by itself.
    ///     Its sibling is the limit the caller asked for,
    ///     which the runner reports back only on a passed limit.
    /// Why:
    ///     A passed limit is answered differently from a failed exit:
    ///     the remote may simply not have answered in time.
    pub ended_after_ms: Option<u64>,
}

/// Asks Git one question and answers with both of its streams.
/// What:
///     `AskGit` is a borrowed function:
///     the worktree folder,
/// the Git words after it,
/// the text for standard
///     input or nothing,
/// and the time limit in milliseconds go in,
///     and the exit status with both streams comes out,
///     or a refusal text when no Git can be started.
///     Its sibling is a trait with a named method,
///     which would name the same call without adding a capability.
/// Why:
///     This folder only calculates,
///     so the program hands in the function that truly runs Git,
///     and tests hand in recorded answers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AskGit = (args: { root: string; args: readonly string[]; input?: string; longestMs: number }) => Promise<GitAnswer>;
/// ```
pub type AskGit<'a> =
    &'a dyn Fn(&str, &[String], Option<&str>, u64) -> Result<GitAnswer, String>;

/// Why a query gave no answer,
/// in words for a message.
/// What:
///     `fn git_failure_words_of(answer: &GitAnswer) -> String` answers
///     that the limit passed,
/// or the exit status with what Git said,
///     quoted by its two ends when it is long.
///     Its sibling is the answer itself,
///     which a refusal message cannot quote whole.
/// Why:
///     A refusal must say why Git gave no answer,
///     in the same words today's program uses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function gitFailureWordsOf(answer: GitAnswer): string { ... }
/// ```
pub fn git_failure_words_of(answer: &GitAnswer) -> String {
    // What: `match` reads the limit the runner reported, if it passed one.
    // Why:  a passed limit is named before Git's words,
    //       because Git said nothing that ended the question.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (answer.endedAfterMs !== undefined) { ... }
    // ```
    match answer.ended_after_ms {
        // What: `Some(passed_ms)` unwraps the limit the query passed.
        // Why:  the words name that limit in seconds, as today's do.
        Some(passed_ms) => {
            // What: `passed_ms as f64 / MILLISECONDS_PER_SECOND as f64` is the
            //       limit in seconds as a fractional number,
            //       and its `to_string()` spells it as JavaScript spells a number:
            //       a whole number with no decimal part, else its shortest digits.
            // Why:  the words must read `60`, `0.5` or `1800`
            //       exactly as today's program writes them.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // String(answer.endedAfterMs / MILLISECONDS_PER_SECOND)
            // ```
            let seconds: String =
                (passed_ms as f64 / MILLISECONDS_PER_SECOND as f64).to_string();
            // What: `format!(...)` builds the owned sentence with the seconds in it.
            // Why:  the caller puts it after its own refusal words.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return `Git had not answered after ${...} seconds and was ended`;
            // ```
            return format!(
                "Git had not answered after {seconds} seconds and was ended"
            );
        }
        // What: `None` is the arm where Git ended by itself.
        // Why:  its exit status and its own words then carry the reason.
        None => {}
    }
    // What: `js_trim(answer.stderr.as_str())` borrows Git's words without
    //       their surrounding whitespace.
    // Why:  today's words quote the trimmed standard error.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const said = answer.stderr.trim();
    // ```
    let said: &str = js_trim(answer.stderr.as_str());
    // What: `said.is_empty()` is true when Git said nothing after trimming.
    // Why:  the words then say so instead of quoting empty text.
    if said.is_empty() {
        // What: `format!(...)` builds the owned sentence with the status in it.
        // Why:  the status alone remains for the caller to quote.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return `Git exited ${answer.status} and said nothing`;
        // ```
        return format!("Git exited {} and said nothing", answer.status);
    }
    // What: `format!(...)` builds the owned sentence with the quoted words in it.
    // Why:  the caller puts Git's own last words after its refusal words,
    //       cut in the middle when they are long.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `Git exited ${answer.status}: ${excerptOfCommandOutput(said)}`;
    // ```
    return format!(
        "Git exited {}: {}",
        answer.status,
        excerpt_of_command_output(said)
    );
}

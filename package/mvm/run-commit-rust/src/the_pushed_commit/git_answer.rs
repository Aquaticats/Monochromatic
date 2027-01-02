//! One Git answer,
//! the two time limits,
//! `ask_git`,
//! and the failure words.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // commit-git-query.ts: GitAnswer, gitQueryOf, gitFailureWordsOf
//! ```

/// Import the text cuts the failure words quote through.
use crate::the_pushed_commit::text_and_hashes::excerpt_of_command_output;
/// Import the trim that removes what JavaScript `trim` removes.
use monochromatic_javascript_text::trim_javascript;

/// Longest one host Git query may take before the run treats it as unanswered.
pub const GIT_QUERY_TIMEOUT_MS: u64 = 60_000;
/// Longest the worktree status query may take.
pub const GIT_STATUS_TIMEOUT_MS: u64 = 1_800_000;
/// Milliseconds in a second,
/// for the words a person reads.
const MILLISECONDS_PER_SECOND: f64 = 1_000.0;

/// What one host Git query answered.
pub struct GitAnswer {
    /// Exit status the child reported,
    /// or 1 when a signal ended it.
    pub status: i32,
    /// Standard output the child printed.
    pub stdout: String,
    /// Standard error the child printed.
    pub stderr: String,
    /// Limit the query passed,
    /// absent when Git ended by itself.
    pub ended_after_ms: Option<u64>,
}

/// Owned copies of borrowed words,
/// for one Git question.
pub(super) fn words_of(words: &[&str]) -> Vec<String> {
    return words.iter().map(|word| return word.to_string()).collect();
}

/// Asks Git one question:
/// folder,
/// words and input in,
/// status and both streams out.
pub type AskGit<'a> = &'a dyn Fn(&str, &[String], Option<&str>, u64) -> Result<GitAnswer, String>;

/// Why a query gave no answer,
/// in words for a message.
pub fn git_failure_words_of(answer: &GitAnswer) -> String {
    if let Some(passed_ms) = answer.ended_after_ms {
        let seconds: f64 = passed_ms as f64 / MILLISECONDS_PER_SECOND;
        return format!("Git had not answered after {seconds} seconds and was ended");
    }
    let said: &str = trim_javascript(answer.stderr.as_str());
    if said.is_empty() {
        return format!("Git exited {} and said nothing", answer.status);
    }
    return format!(
        "Git exited {}: {}",
        answer.status,
        excerpt_of_command_output(said)
    );
}

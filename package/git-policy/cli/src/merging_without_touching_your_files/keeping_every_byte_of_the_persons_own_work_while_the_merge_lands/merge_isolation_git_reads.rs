//! What:
//!  The questions an isolated merge asks Git:
//! the merge settings,
//! the unsaved paths,
//! and the fetch head.
//! Why:
//!  These steps only read,
//! and the merge and its apply step both need them,
//! so they live in a file of their own that imports none of the files that use them.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const config = readConfig(session); const unsaved = unsavedPaths(session);
//! ```

// Whether one byte is the NUL byte that ends each entry of a `-z` listing.
// `&u8` borrows the byte,
// as `split` hands it over.
// The answer is the shared one: `is_nul_byte`.
use crate::waits_logs_names_and_checksums_used_everywhere::answering_the_byte_questions_a_scan_of_git_output_asks::the_bytes_that_separate_lines_paths_and_words::is_nul_byte;

/// The merge messages.
use crate::merging_without_touching_your_files::keeping_every_byte_of_the_persons_own_work_while_the_merge_lands::merge_isolation_message::fetch_head_merge_heads;
/// Owned operating-system text.
use crate::running_the_real_git_program::the_merge_command_line_its_values_and_the_record_of_a_persons_work::merge_isolation_run_types::{
    Bail,
    MergeConfig,
};
/// The reading of Git's boolean spellings,
/// which the finish of a stopped operation asks the same way.
use crate::combining_two_versions_of_the_same_file::rerunning_a_merge_word_by_word::merge_second_pass_finish::parse_maybe_bool;
/// Names and sets of unsaved work.
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::paths_a_dirty_worktree_holds::status_paths;
use crate::running_the_real_git_program::the_word_a_typed_line_names_and_running_git_for_it::transaction_git::run_git;
/// Real Git.
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::{
    GitContext,
    GitOutput,
    GitRequest,
};
/// `Path` and `PathBuf` are borrowed and owned filesystem paths.
use std::path::Path;

/// One session of queries against the invocation's repository.
pub struct Session {
    /// Real Git with the invocation's global options as a prefix.
    pub context: GitContext,
}

/// Queries.
impl Session {
    /// Run Git and return its output whatever the exit status.
    pub fn run(
        &self,
        arguments: &[&str],
    ) -> Result<GitOutput, String> {
        return match run_git(&self.context, &GitRequest::new(Path::new("."), arguments)) {
            Ok(output) => Ok(output),
            Err(error) => Err(format!(
                "git {} could not start: {error}",
                arguments.join(" ")
            )),
        };
    }

    /// Run Git with bytes on standard input.
    pub fn run_with_input(
        &self,
        arguments: &[&str],
        input: Vec<u8>,
    ) -> Result<GitOutput, String> {
        let mut request: GitRequest = GitRequest::new(Path::new("."), arguments);
        request.input = Some(input);
        return match run_git(&self.context, &request) {
            Ok(output) => Ok(output),
            Err(error) => Err(format!(
                "git {} could not start: {error}",
                arguments.join(" ")
            )),
        };
    }

    /// Run Git,
    /// require success,
    /// and return its trimmed standard output.
    pub fn text(
        &self,
        arguments: &[&str],
    ) -> Result<String, String> {
        let output: GitOutput = self.run(arguments)?;
        if !output.succeeded() {
            return Err(format!(
                "git {} failed: {}",
                arguments.join(" "),
                output.error_text()
            ));
        }
        return Ok(String::from_utf8_lossy(&output.stdout).trim().to_owned());
    }
}

/// What:
/// What:
///  Why a Git query of a merge stopped:
///  the process could not start,
///  or it started and refused.
/// Why:
///  A process that could not start can start at the next command,
///  so a saved merge waits for it,
/// while a refusal is a fact.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type GitAnswerFailure = { kind: 'could-not-start'; why: string } | { kind: 'refused'; why: string };
/// ```
#[derive(Debug)]
pub enum GitAnswerFailure {
    /// The Git process could not start.
    CouldNotStart(String),
    /// Git started and answered with a refusal.
    Refused(String),
}

impl GitAnswerFailure {
    /// The failure's words for a caller that only reports it.
    pub fn into_message(self) -> String {
        return match self {
            GitAnswerFailure::CouldNotStart(why) => why,
            GitAnswerFailure::Refused(why) => why,
        };
    }
}

///  Read the settings in one Git call.
/// Why:
///   The settings that change what a merge does but that this path does not reproduce defer the whole command to
///  native Git;
/// the others (`merge.ff`,
/// `merge.stat`,
/// `commit.gpgSign`) are honored.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function readMergeConfig(session): Promise<MergeConfig>;
/// ```
pub fn read_config(session: &Session) -> Result<MergeConfig, GitAnswerFailure> {
    let output: GitOutput = session
        .run(&[
            "config",
            "--null",
            "--get-regexp",
            "^(merge\\.(ff|stat|verifysignatures|autostash)|branch\\..*\\.mergeoptions|commit\\.gpgsign)$",
        ])
        .map_err(GitAnswerFailure::CouldNotStart)?;
    if output.code != Some(0) && output.code != Some(1) {
        return Err(GitAnswerFailure::Refused(format!(
            "git config failed: {}",
            output.error_text()
        )));
    }
    let mut config: MergeConfig = MergeConfig {
        stat: true,
        ..MergeConfig::default()
    };
    for entry in output.stdout.split(is_nul_byte) {
        if entry.is_empty() {
            continue;
        }
        let text: String = String::from_utf8_lossy(entry).into_owned();
        let (key, value) = text.split_once('\n').unwrap_or((text.as_str(), "true"));
        match key {
            "merge.ff" if value.eq_ignore_ascii_case("only") => config.fast_forward_only = true,
            "merge.ff" => config.fast_forward = parse_maybe_bool(value),
            "merge.stat" => config.stat = parse_maybe_bool(value).unwrap_or(true),
            "commit.gpgsign" => config.sign_commits = parse_maybe_bool(value).unwrap_or(false),
            "merge.verifysignatures" | "merge.autostash" => {
                config.deferred |= parse_maybe_bool(value).unwrap_or(true);
            }
            other if other.starts_with("branch.") => config.deferred = true,
            _ => {}
        }
    }
    return Ok(config);
}

/// What:
///  The object IDs on a Git output's lines.
/// Why:
///   `rev-parse` and `merge-base` print one ID per line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// output.stdout.toString().split('\n').filter(Boolean)
/// ```
pub fn lines_of(output: &GitOutput) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    for line in String::from_utf8_lossy(&output.stdout).lines() {
        let trimmed: &str = line.trim();
        if !trimmed.is_empty() {
            lines.push(String::from(trimmed));
        }
    }
    return lines;
}

/// What:
///  The result of the staged-work check:
/// the paths of everyone else's unsaved work,
/// or a reason to forward.
/// Why:
///   An unmerged path means a conflict is in progress,
/// which native Git reports itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function unsavedPaths(session): Promise<Uint8Array[]>;
/// ```
pub fn unsaved_paths(session: &Session) -> Result<Vec<Vec<u8>>, Bail> {
    let status: GitOutput = session.run(&[
        "--no-optional-locks",
        "status",
        "--porcelain=v1",
        "-z",
        "--untracked-files=no",
    ])?;
    if !status.succeeded() {
        return Err(Bail::from(format!(
            "git status failed: {}",
            status.error_text()
        )));
    }
    let mut entries = status.stdout.split(is_nul_byte);
    while let Some(entry) = entries.next() {
        if entry.len() >= 2
            && (entry[0] == b'U'
                || entry[1] == b'U'
                || entry[..2] == *b"AA"
                || entry[..2] == *b"DD")
        {
            return Err(Bail::Forward(None));
        }
        // A rename or copy is followed by its original path, which carries no status letters.
        if entry.len() >= 2 && (matches!(entry[0], b'R' | b'C') || matches!(entry[1], b'R' | b'C'))
        {
            entries.next();
        }
    }
    return Ok(status_paths(status.stdout.as_slice()));
}

/// What:
///  The head a pull's `FETCH_HEAD` lists for merging,
/// with the file's text that names it in the merge message.
/// Why:
///   `git merge FETCH_HEAD` merges the lines marked for merging and words the message from the whole file
///  (`handle_fetch_head`,
/// `builtin/merge.c`);
/// this completes the merge only for exactly one such head and leaves several,
/// or none,
/// to native Git,
/// which words that refusal itself.
///  The file is read as a plain one and to a bound:
/// a named pipe at `FETCH_HEAD` is a file native Git reports on,
///  not a read that waits for a writer that may never come,
/// and this repository's own `FETCH_HEAD` was 183,958 bytes on 2026-11-25 inside `SMALL_FILE_LIMIT`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readFetchHead(gitDir: string): { oid: string; text: string }; // throws Bail
/// ```
pub fn read_fetch_head(git_dir: &Path) -> Result<(String, String), Bail> {
    // A missing, unreadable or over-long file is native Git's to report.
    let Ok(text) = crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::read_plain_text_at(
        git_dir.join("FETCH_HEAD").as_path(),
        crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::SMALL_FILE_LIMIT,
    ) else {
        return Err(Bail::Forward(None));
    };
    let mut heads: Vec<String> = fetch_head_merge_heads(text.as_str());
    if heads.len() != 1 {
        return Err(Bail::Forward(None));
    }
    return Ok((heads.remove(0), text));
}

/// Controls for the fetched head these questions read stay out of the release executable.
#[cfg(test)]
#[path = "merge_isolation_git_reads_tests.rs"]
mod tests;

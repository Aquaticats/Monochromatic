//! What:
//!  What the steps of making a saved merge again share:
//!  where the merges are,
//!  what one attempt came to,
//!  and the small questions they ask.
//! Why:
//!  The attempt,
//!  its commit and its record are files of their own to stay inside the code-line limit.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export type Place = { ... }; export type Attempt = { ... }; export const isBehind = (older, newer) => boolean;
//! ```

/// Running Git in the worktree,
/// and its merge configuration.
use crate::merging_without_touching_your_files::keeping_every_byte_of_the_persons_own_work_while_the_merge_lands::merge_isolation_git_reads::{
    Session,
};
/// The endings a merge step can have,
/// and the way version corrections are staged.
use crate::running_the_real_git_program::the_merge_command_line_its_values_and_the_record_of_a_persons_work::merge_isolation_run_types::{
    Bail,
    IsolatedMerge,
    WriteTheCorrections,
};
/// A path as text for a message.
use crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::paths_as_exact_bytes::path_message_text;
/// Where Git is and what it answered.
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::{
    GitContext,
    GitOutput,
};
/// An owned operating system string.
use std::ffi::OsString;
/// Borrowed and owned filesystem paths.
use std::path::Path;

/// What:
///  Where the saved merges of one worktree are,
///  and what a merge made there needs.
/// Why:
///  These are the things a first merge is given by its command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Place = { git: GitContext; root: string; gitDir: string; commonDir: string; repository: string[]; environment: [string, string][]; writeCorrections: WriteTheCorrections };
/// ```
pub(crate) struct WhereTheSavedMergesAre<'a> {
    /// Where Git is and what it is started with.
    pub(crate) git: &'a GitContext,
    /// The worktree's top folder.
    pub(crate) root: &'a Path,
    /// The worktree's Git directory,
    /// which holds the records.
    pub(crate) git_dir: &'a Path,
    /// The Git directory every worktree shares.
    pub(crate) common_dir: &'a Path,
    /// The options that select the repository for a command run elsewhere.
    pub(crate) repository: &'a [OsString],
    /// The variables of the command.
    pub(crate) environment: &'a [(OsString, OsString)],
    /// How version corrections are staged into a private index.
    pub(crate) write_corrections: WriteTheCorrections<'a>,
    /// Whether the command moves or publishes the branch,
    /// so the wait line is said at every such command.
    pub(crate) say_wait_each_command: bool,
}

/// What:
///  A Git process that could not start,
///  carried as a value rather than read from a message.
/// Why:
///  A failure that can start at the next command leaves the record waiting,
///  and only the place it arose knows the kind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type GitStartFailure = { kind: 'could-not-start'; message: string };
/// ```
pub(super) struct GitStartFailure {
    /// The words the start failure carried.
    pub(super) why: String,
}

/// What:
///  Why one saved merge was left as it is,
///  or made again.
/// Why:
///  `Wait` leaves the record for a later command,
///  `Not` carries the words said to the person.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Attempt = { kind: 'made'; lines: string } | { kind: 'not'; why: string } | { kind: 'leave' };
/// ```
pub(super) enum Attempt {
    /// The record names the new merge,
    /// and these lines say so.
    Made(String),
    /// The merge waits for a cause that can go away,
    /// so the record stays and the next command tries again.
    Wait(String),
    /// The merge waits for a commit on either side:
    /// why,
    /// and the two commits it was tried with.
    WaitForACommit(String, String),
    /// The merge cannot be made again,
    /// for this reason.
    Not(String),
    /// This record is not one to make again now,
    /// and nothing is said.
    Leave,
}

/// What:
///  Why the merge of a saved record stopped while being made again.
/// Why:
///  A cause that can go away leaves the record for the next command,
///  and only a permanent reason takes the typed ref off the record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AgainStop = { kind: 'wait' | 'conflict' | 'not'; why: string };
/// ```
pub(crate) enum AgainStop {
    /// The merge waits for this cause to go away.
    Wait(String),
    /// The two sides conflict for this reason,
    /// which only another commit on either side can change.
    Conflict(String),
    /// The merge cannot be made again for this reason.
    Not(String),
}

/// What:
///  One Git answer as trimmed text,
///  or nothing unless the command ended with status 0.
/// Why:
///  Every read of this pass treats a failure as "not known".
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const answer = (session, args) => tryGit(session, args)?.stdout.trim();
/// ```
pub(super) fn answer(
    session: &Session,
    arguments: &[&str],
) -> Result<Option<String>, GitStartFailure> {
    // What: `?` hands a Git start failure to the caller; a nonzero answer is `Ok(None)`.
    // Why:  a Git that could not start leaves the record waiting, while a Git that answered no is a fact.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const output = session.run(args); if (!output.succeeded) return undefined;
    // ```
    let output: GitOutput = session.run(arguments).map_err(|why| {
        return GitStartFailure {
            why,
        };
    })?;
    if !output.succeeded() {
        return Ok(None);
    }
    return Ok(Some(
        String::from_utf8_lossy(output.stdout.as_slice())
            .trim()
            .to_owned(),
    ));
}

/// What:
///  What one lookup of a name by `rev-parse --verify --quiet` found.
/// Why:
///  Exit 1 means the name is not there,
///  exit 128 or another status means the question failed and the record must be left as it is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type NameLookup = { kind: 'here'; oid: string } | { kind: 'missing' } | { kind: 'unknown' };
/// ```
pub(super) enum NameLookup {
    /// The name stands and holds this object name.
    Here(String),
    /// Git exited 1:
    /// the name is not there.
    Missing,
    /// Any other status or signal:
    /// the question did not answer.
    Unknown,
}

/// What:
///  Read one name and say whether it is here,
///  missing or unknown.
/// Why:
///  Only exit 1 means the side ref was given up;
///  a failed question leaves the record alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const lookUpName = (session, name) => { const out = session.run(['rev-parse','--verify','--quiet',name]); if (out.code === 0) return {kind:'here', oid: out.stdout.trim()}; if (out.code === 1) return {kind:'missing'}; return {kind:'unknown'}; };
/// ```
pub(super) fn look_up_name(
    session: &Session,
    name: &str,
) -> Result<NameLookup, GitStartFailure> {
    let output: GitOutput = session
        .run(&["rev-parse", "--verify", "--quiet", name])
        .map_err(|why| {
            return GitStartFailure {
                why,
            };
        })?;
    return match output.code {
        Some(0) => Ok(NameLookup::Here(
            String::from_utf8_lossy(output.stdout.as_slice())
                .trim()
                .to_owned(),
        )),
        Some(1) => Ok(NameLookup::Missing),
        _ => Ok(NameLookup::Unknown),
    };
}

/// What:
///  Whether one Git step ended with status 0.
/// Why:
///  A deletion the next command must retry is an answer,
///  not a start failure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const stepSucceeded = (session, args) => session.run(args).code === 0;
/// ```
pub(super) fn step_succeeded(
    session: &Session,
    arguments: &[&str],
) -> Result<bool, GitStartFailure> {
    let output: GitOutput = session.run(arguments).map_err(|why| {
        return GitStartFailure {
            why,
        };
    })?;
    return Ok(output.succeeded());
}

/// What:
///  Whether one commit is an ancestor of another.
/// Why:
///  "Already landed",
///  "already contained" and "taken back" are each this question.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isBehind = (session, older, newer) => git(['merge-base', '--is-ancestor', older, newer]).succeeded;
/// ```
pub(super) fn is_behind(
    session: &Session,
    older: &str,
    newer: &str,
) -> Result<bool, GitStartFailure> {
    return Ok(answer(session, &["merge-base", "--is-ancestor", older, newer])?.is_some());
}

/// What:
///  A branch's name without `refs/heads/`.
/// Why:
///  People name branches that way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const short = (ref) => ref.replace(/^refs\/heads\//, '');
/// ```
pub(super) fn short(reference: &str) -> &str {
    return reference.strip_prefix("refs/heads/").unwrap_or(reference);
}

/// What:
///  Paths as one comma separated text.
/// Why:
///  A reason names them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const pathList = (paths) => paths.map(pathMessageText).join(', ');
/// ```
pub(super) fn path_list(paths: &[Vec<u8>]) -> String {
    let mut names: Vec<String> = Vec::with_capacity(paths.len());
    for path in paths {
        names.push(path_message_text(path.as_slice()));
    }
    return names.join(", ");
}

/// What:
///  The words of a merge step's refusal.
/// Why:
///  A refusal of a first merge is printed;
///  here it is the reason a saved one stays unmade.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const wordsOf = (stop) => stop.kind === 'done' ? stop.stderr.trim() : 'the merge could not be worked out';
/// ```
pub(super) fn the_words_of(stop: Bail) -> String {
    return match stop {
        Bail::Done(IsolatedMerge::Finished {
            stderr,
            ..
        }) => String::from(stderr.trim()),
        Bail::Again(reason) => reason,
        _ => String::from("the merge could not be worked out apart from the checkout"),
    };
}

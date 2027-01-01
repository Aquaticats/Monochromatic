//! What:
//!  The object questions a landing and its client ask Git when the in-process object reader declines the database:
//!  a commit's own bytes,
//!  whether the objects a request names are gone,
//!  and whether the trees it embeds are complete.
//! Why:
//!  The reader declines a store it cannot vouch for (a replace ref,
//!  a reftable ref store,
//!  a shallow or grafted history) rather than answer an object Git replaces,
//!  and every caller then asks Git,
//!  which reads the replacement itself or words the failure.
//!  A caller that took the decline as an answer lost what only the object holds:
//!  the message and parents a reflog row repeats,
//!  and content a prune removed was reported as present,
//!  so the import died on it and left a crash report.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const bytes = await commitBytes(git, repo, name); const gone = await objectsMissing(git, repo, names); const one = await objectMissing(git, repo, name);
//! ```

use crate::running_the_real_git_program::the_word_a_typed_line_names_and_running_git_for_it::transaction_git::run_git;
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::{
    GitContext,
    GitOutput,
    GitRequest,
};
use std::ffi::OsString;
use std::path::Path;

/// Tag used for diagnostics from this module.
const TAG: &str = "monochromatic-git-policy-cli-service";

/// What:
///  The bytes `git cat-file commit <name>` prints:
/// the commit Git reads,
///  the replacement a replace ref names included,
///  or `None` when Git reads no commit of that name.
/// Why:
///  The bytes carry the parents and the message,
/// and a reflog row repeats both,
/// so one start answers the whole question.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const commitBytes = (git, repo, name) => git(['cat-file', 'commit', name]).stdout;
/// ```
pub(crate) fn commit_bytes(
    git: &GitContext,
    repository: &Path,
    name: &str,
) -> Option<Vec<u8>> {
    // A landing reads one commit for its objects and again for the reflog row of a one-commit batch, and the bytes do not
    //  change between the two questions, so the second is answered from what the first read. A failed start is never
    //  remembered: the next question may start Git where this one could not.
    if let Some(read) =
        crate::waiting_your_turn_to_change_git_files::the_state_a_landing_carries_with_its_task::landing_state_carried_by_its_task::commit_bytes_already_read(name)
    {
        return Some(read);
    }
    let output: GitOutput = run(git, repository, &["cat-file", "commit", name])?;
    let bytes: Vec<u8> = output.succeeded().then_some(output.stdout)?;
    crate::waiting_your_turn_to_change_git_files::the_state_a_landing_carries_with_its_task::landing_state_carried_by_its_task::remember_commit_bytes(
        name,
        bytes.as_slice(),
    );
    return Some(bytes);
}

/// What:
///  The ask that answers whether one of the names is itself gone:
/// `cat-file --batch-check` prints one record per name it is given,
///  `<name> missing` for an object it cannot read and the object's own type for one it can.
/// Why:
///  It is the ask that costs nothing per object it reports gone,
///  so the request whose content a prune removed is answered here and never walked.
const PRESENCE_ARGUMENTS: &[&str] = &["cat-file", "--batch-check"];

/// What:
///  The ask that answers what is gone below the trees among the names:
/// `rev-list --objects --no-object-names --missing=print --stdin` prints `?<name>` for each object it cannot
/// read and exits zero.
/// Why:
///  Only a walk finds an object a present tree names and the store no longer holds.
const CLOSURE_ARGUMENTS: &[&str] = &[
    "rev-list",
    "--objects",
    "--no-object-names",
    "--missing=print",
    "--stdin",
];

/// What:
///  The variable that keeps a partial clone from fetching the object it is asked about.
/// Why:
///  `cat-file --batch-check` reads an object to name its type,
///  and on a partial clone Git fetches a promised-but-absent object from the promisor remote to answer:
/// a network write on a question about content that may have been removed,
///  and an answer of "present" where the walk answers "gone".
///  Measured 2026-11-28 in a partial clone whose blob the cone left out:
/// without the variable `cat-file --batch-check` printed the object as present,
///  and with it `<name> missing`,
///  which is what `rev-list --missing=print` printed with and without it.
///  The wrapper's early size read carries the same variable for the same reason and records which Git releases
///  honour it (`worktree_clone_conversion_size_read_git_read.rs`):
///  every release `MINIMUM_GIT_VERSION` allows does,
///  and an older one ignores it and can fetch.
const NO_LAZY_FETCH: &str = "GIT_NO_LAZY_FETCH";

/// What:
///  Whether any of these objects,
///  or anything below the trees among them,
///  is gone from the object store Git reads,
///  or `None` when the question could not be asked:
///  Git did not start,
///  or the file its names were written to could not be made or written whole.
/// Why:
///  The question is two asks,
///  because Git pays for every object it reports gone and one gone object answers the question whole:
///  `cat-file --batch-check` answers whether a name is itself gone,
///  and only a store that still holds every name raises what lies below the trees,
///  which `rev-list --objects --missing=print` walks.
///  Measured 2026-11-28 in the gate's own image held to four CPUs,
///  with the 2,097,191 bytes of names `a_request_too_large_for_one_command_line_reaches_git` asks about,
///  every one of them gone:
///  the walk took 10.3 s and the presence ask 0.47 s,
///  and the walk's cost grows with each name it reports gone
///  (`doc/object-database-and-a-reftable-ref-store.md`,
///  "The cost of asking Git which objects are gone").
///  A presence ask that could not be made is passed over and the walk answers the whole question,
///  so a store Git cannot answer the cheap way is still answered the other way.
///  Absence is read from a line and never from how Git ended:
/// a Git a signal ended prints no such line,
///  and an object it fails for another reason is not called gone.
///  A start that failed is not an answer either:
///  saying "not missing" would tell the caller the content is present when nothing was asked,
///  so the caller keeps its own answer and this one says the question failed.
///  A commit name is not one of these:
///  walking a commit also walks its history,
///  which no question here asks.
///
/// The names travel on standard input rather than the command line,
///  so a request whose trees and blobs would not fit one command line is still asked instead of failing to start,
///  in either ask.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const gone = (git, repo, dir, names) => namedGone(git, repo, dir, names) === true || belowGone(git, repo, dir, names);
/// ```
pub(crate) fn objects_missing(
    git: &GitContext,
    repository: &Path,
    input_directory: &Path,
    names: &[&str],
) -> Option<bool> {
    if names.is_empty() {
        return Some(false);
    }
    // The request's input file is made in the repository's own scratch directory, never the system temporary directory.
    let scoped: GitContext = GitContext {
        common_dir: Some(input_directory.to_path_buf()),
        ..git.clone()
    };
    if a_named_object_is_gone(&scoped, repository, names) {
        return Some(true);
    }
    let request: GitRequest = request_carrying_the_names(repository, CLOSURE_ARGUMENTS, names);
    let output: GitOutput = asked_or_logged(run_git(&scoped, &request))?;
    let mut found: bool = false;
    for line in output.stdout.split(byte_is_newline) {
        if line.starts_with(b"?") {
            found = true;
            break;
        }
    }
    return Some(found);
}

/// What:
///  Whether one of the names is itself gone.
/// Why:
///  A presence ask that could not be made says nothing,
///  and the walk that follows answers the question,
///  so a start that failed is not an answer here.
///  A record that does not cover every name is read the same way:
///  only a record that says `missing` answers this ask,
///  and nothing else does.
///  The variable keeps a partial clone from fetching the objects this ask is about (see `NO_LAZY_FETCH`);
///  the walk it falls back to reads no object to answer and never fetches.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const gone = (git, repo, dir, names) => { const records = git(['cat-file', '--batch-check'], dir, names.join('\n'), { GIT_NO_LAZY_FETCH: '1' }); return records.length === names.length && records.some((line) => line.endsWith(' missing')); };
/// ```
fn a_named_object_is_gone(
    scoped: &GitContext,
    repository: &Path,
    names: &[&str],
) -> bool {
    let request: GitRequest = the_presence_request(repository, names);
    let output: GitOutput = match run_git(scoped, &request) {
        Ok(output) => output,
        Err(error) => {
            crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::warn(
                TAG,
                format!(
                    "Git was not asked whether the request's own objects are gone ({error}), so the walk answers \
                     that question"
                )
                .as_str(),
            );
            return false;
        }
    };
    for line in output.stdout.split(byte_is_newline) {
        if line.ends_with(b" missing") {
            return true;
        }
    }
    return false;
}

/// What:
///  The ask that answers whether a name is itself gone,
///  carrying the variable that keeps a partial clone from fetching what it is asked about.
/// Why:
///  The variable belongs to this ask alone:
///  the walk that answers what is gone below a tree reads no object to answer and never fetches.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const request = { cwd: repo, args: ['cat-file', '--batch-check'], input: names.map((name) => `${name}\n`).join(''), env: { GIT_NO_LAZY_FETCH: '1' } };
/// ```
fn the_presence_request(
    repository: &Path,
    names: &[&str],
) -> GitRequest {
    let mut request: GitRequest = request_carrying_the_names(repository, PRESENCE_ARGUMENTS, names);
    request.environment = vec![(OsString::from(NO_LAZY_FETCH), OsString::from("1"))];
    return request;
}

/// What:
///  One ask carrying these names on standard input.
/// Why:
///   Both asks hand Git the same bytes the same way,
///  and a name on the command line would not fit for a large request.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const request = { cwd: repo, args, input: names.map((name) => `${name}\n`).join('') };
/// ```
fn request_carrying_the_names(
    repository: &Path,
    arguments: &[&str],
    names: &[&str],
) -> GitRequest {
    let mut length: usize = 0;
    for name in names {
        length += name.len() + 1;
    }
    let mut input: String = String::with_capacity(length);
    for name in names {
        input.push_str(name);
        input.push('\n');
    }
    let mut request: GitRequest = GitRequest::new(repository, arguments);
    request.input = Some(input.into_bytes());
    return request;
}

/// What:
///  Whether one byte is the line end Git's batch output writes.
/// Why:
///  `slice::split` asks a named function rather than a closure this crate cannot keep.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function byteIsNewline(byte: number): boolean {
///   return byte === 0x0a;
/// }
/// ```
fn byte_is_newline(byte: &u8) -> bool {
    return *byte == b'\n';
}

/// What:
///  Whether the one object `name` is gone from the object store Git reads.
/// Why:
///  `cat-file -e` answers 1 for an object it cannot find and 128 for a name it cannot read at all,
///  and a signal leaves no code:
/// only the 1 is absence,
///  so a commit is asked this way and its history is never walked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const gone = (git, repo, name) => git(['cat-file', '-e', name]).code === 1;
/// ```
pub(crate) fn object_missing(
    git: &GitContext,
    repository: &Path,
    name: &str,
) -> bool {
    return matches!(run(git, repository, &["cat-file", "-e", name]), Some(output) if output.code == Some(1));
}

/// What:
///  Whether any of the commits in `commits` is gone.
/// Why:
///  Presence alone is what the reader answered for a commit,
///  so the fallback asks presence alone,
///  one start each.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const gone = (git, repo, requests) => requests.some((r) => r.commit && objectMissing(git, repo, r.commit));
/// ```
pub(crate) fn built_commits_missing(
    git: &GitContext,
    repository: &Path,
    commits: &[&str],
) -> bool {
    for commit in commits {
        if object_missing(git, repository, commit) {
            return true;
        }
    }
    return false;
}

/// One Git start,
/// or `None` when Git could not be started:
/// the question is then unanswered rather than answered with a guess.
fn run(
    git: &GitContext,
    repository: &Path,
    arguments: &[&str],
) -> Option<GitOutput> {
    return run_git(git, &GitRequest::new(repository, arguments)).ok();
}

/// What:
///  The output of a question that was asked,
///  or `None` after saying why it could not be asked.
/// Why:
///  A caller that takes a failed start for "nothing is gone" reports content present that nothing looked at,
///  so the failure is said here and the caller keeps its own answer.
fn asked_or_logged(asked: std::io::Result<GitOutput>) -> Option<GitOutput> {
    return match asked {
        Ok(output) => Some(output),
        Err(error) => {
            crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::warn(TAG, format!("the objects Git cannot read were not asked about ({error}): nothing is said about whether any of them is gone").as_str());
            None
        }
    };
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "service_object_questions_left_to_git_tests.rs"]
mod tests;

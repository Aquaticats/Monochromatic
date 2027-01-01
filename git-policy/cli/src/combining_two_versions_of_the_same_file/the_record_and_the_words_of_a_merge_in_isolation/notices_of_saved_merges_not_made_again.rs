//! What:
//!  The line a worktree hears when a saved merge of its branch was not made again:
//!  written by the command that tried,
//!  read by the next command in the worktree that has that branch checked out,
//!  and by the next command in the worktree of its target when the branch is gone.
//! Why:
//!  The person whose branch it is took the saved merge for done,
//!  and the command that tried may be another session's
//!  (issue 7290).
//!  A notice is a file of its own in the Git directory every worktree shares,
//!  so the worktree may be made after the notice was written.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! leaveNotice(commonDir, id, { source, target, line }); tellNotices(git, worktreeRoot, commonDir, out);
//! ```

/// What:
///  Reading a file without following a link or waiting on a pipe,
///  and how much of one is read.
/// Why:
///  A named pipe at a notice's name must hold no command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readPlainFile, SMALL_FILE_LIMIT } from './plain_file';
/// ```
use crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::{
    SMALL_FILE_LIMIT,
    read_plain_file,
};
/// What:
///  Run one Git command and read its answer.
/// Why:
///  Which branch a worktree has and whether it landed are Git's to say.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runGit } from './transaction_git';
/// ```
use crate::running_the_real_git_program::the_word_a_typed_line_names_and_running_git_for_it::transaction_git::run_git;
/// What:
///  Where Git is,
///  what one command of it is given and what it answered.
/// Why:
///  These are the arguments and the result of `run_git`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GitContext, GitOutput, GitRequest } from './request_and_reply';
/// ```
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::{
    GitContext,
    GitOutput,
    GitRequest,
};
/// What:
///  `Write` is the trait of anything bytes can be written to.
/// Why:
///  The notices go to the command's standard error,
///  or to a test's buffer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Write = { write(bytes: Uint8Array): void };
/// ```
use std::io::Write;
/// What:
///  `Path` is a borrowed filesystem path and `PathBuf` an owned one.
/// Why:
///  A notice is a file under the shared Git directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import path from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  The folder of the notices,
///  under the shared Git directory.
/// Why:
///  Every worktree of the repository reads the same one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NOTICES = 'monochromatic-git-policy-cli/unmade-merge-notices';
/// ```
const NOTICE_DIRECTORY: &str = "monochromatic-git-policy-cli/unmade-merge-notices";

/// What:
///  One merge that did not land:
///  the branch that was merged,
///  the branch it was to land on,
///  and the line that says why.
/// Why:
///  The two names decide who hears the line and whether it is still true.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type UnmadeMerge = { source: string; target: string; line: string };
/// ```
pub(crate) struct UnmadeMerge<'a> {
    /// The merged branch as a full ref name.
    pub(crate) source: &'a str,
    /// The branch it was to land on,
    /// as a full ref name.
    pub(crate) target: &'a str,
    /// The whole line,
    /// ending in a line break.
    pub(crate) line: &'a str,
}

/// What:
///  Keep one notice for the worktree of the merged branch.
/// Why:
///  A second try of the same record replaces its notice,
///  so one merge is named once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function leaveNotice(commonDir: string, id: string, merge: UnmadeMerge): void;
/// ```
pub(crate) fn leave_the_notice(
    common_dir: &Path,
    id: &str,
    merge: &UnmadeMerge<'_>,
) -> std::io::Result<()> {
    // What: `join` appends to a path and `?` hands a failure to the caller.
    // Why:  the folder is made the first time a notice is left.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const directory = path.join(commonDir, NOTICES); mkdirSync(directory, { recursive: true });
    // ```
    let directory: PathBuf = common_dir.join(NOTICE_DIRECTORY);
    std::fs::create_dir_all(directory.as_path())?;
    // What: `format!` builds an owned `String`: the two ref names on a line each, then the line to print.
    // Why:  a ref name holds no line break, so the first two lines read back exactly.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // writeFileSync(path.join(directory, id), `${source}\n${target}\n${line}`);
    // ```
    let text: String = format!("{}\n{}\n{}", merge.source, merge.target, merge.line);
    return std::fs::write(directory.join(id), text.as_bytes());
}

/// What:
///  Print,
///  once,
///  the notices meant for the branch this worktree has checked out.
/// Why:
///  A notice whose branch has reached its target since is no longer true and goes unsaid.
///  A notice whose branch is gone is told to the worktree of its target and goes.
///  A notice that cannot be read or removed stays for a later command and stops nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function tellNotices(git: GitContext, worktreeRoot: string, commonDir: string, out: Write): void;
/// ```
pub(crate) fn tell_the_notices<W: Write + ?Sized>(
    context: &GitContext,
    worktree_root: &Path,
    common_dir: &Path,
    out: &mut W,
) {
    // What: `let Ok(..) = .. else` binds the listing or leaves the function when there is none.
    // Why:  a repository with no notice pays one failed look and starts no Git command.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!existsSync(directory)) return;
    // ```
    let Ok(listing) = std::fs::read_dir(common_dir.join(NOTICE_DIRECTORY)) else {
        return;
    };
    // What: `Option<String>` is the branch, or nothing until the first notice asks for it.
    // Why:  an empty folder starts no Git command either.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let checkedOut: string | undefined;
    // ```
    let mut checked_out: Option<String> = None;
    // What: `flatten` skips entries the listing could not read.
    // Why:  such an entry stays for a later command.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const entry of readdirSync(directory)) {
    // ```
    for entry in listing.flatten() {
        // What: the file's text, or `continue` to the next entry when it cannot be read.
        // Why:  another command may have just said and removed it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const text = tryRead(entry); if (text === undefined) continue;
        // ```
        let Some(text) = read_plain_file(entry.path().as_path(), SMALL_FILE_LIMIT)
            .ok()
            .and_then(|bytes| return String::from_utf8(bytes).ok())
        else {
            continue;
        };
        // What: `splitn(3, '\n')` cuts at the first two line breaks only; `next` takes one part.
        // Why:  the third part is the line, line break included.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const [source, target, line] = splitThree(text);
        // ```
        let mut parts = text.splitn(3, '\n');
        let (Some(source), Some(target), Some(line)) = (parts.next(), parts.next(), parts.next())
        else {
            continue;
        };
        // What: `get_or_insert_with` fills the empty `Option` once and hands back what it holds.
        // Why:  the branch is asked for once however many notices wait.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // checkedOut ??= currentBranch(worktreeRoot);
        // ```
        let here: &String = checked_out.get_or_insert_with(|| {
            return answer(context, worktree_root, &["symbolic-ref", "--quiet", "HEAD"])
                .map(|found| return String::from_utf8_lossy(&found.stdout).trim().to_owned())
                .unwrap_or_default();
        });
        // What: the merged branch's own worktree checks the notice and whether the merge landed since.
        // Why:  that is the worktree the notice was left for.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (here === source) { const landed = ...; if (tryUnlink(entry) && !landed) out.write(line); continue; }
        // ```
        if here.as_str() == source {
            // What: `is_some` is whether `merge-base` answered with status 0: the branch is in its target.
            // Why:  a merge made by hand since is not missing any more.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const landed = git(['merge-base', '--is-ancestor', source, target]).succeeded;
            // ```
            let landed: bool = answer(
                context,
                worktree_root,
                &["merge-base", "--is-ancestor", source, target],
            )
            .is_some();
            // What: `remove_file` first, and the line only when this command is the one that removed it.
            // Why:  two commands reading one notice say it once.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (tryUnlink(entry) && !landed) out.write(line);
            // ```
            if std::fs::remove_file(entry.path()).is_ok() && !landed {
                let _noted = out.write_all(line.as_bytes());
            }
            continue;
        }
        // What: the target's worktree hears the notice when the branch it names is gone.
        // Why:  no worktree can check out a branch that no longer exists.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (here !== target || branchExists(context, worktreeRoot, source) !== false) continue;
        // ```
        if here.as_str() != target || branch_exists(context, worktree_root, source) != Some(false) {
            continue;
        }
        // What: `remove_file` first, and the line and its ending only when this command removed it.
        // Why:  two commands reading one notice say it once, and a failed removal says nothing.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (tryUnlink(entry)) { out.write(line); out.write(goneLine(source, target)); }
        // ```
        if std::fs::remove_file(entry.path()).is_ok() {
            let typed: &str = source.strip_prefix("refs/heads/").unwrap_or(source);
            let branch: &str = target.strip_prefix("refs/heads/").unwrap_or(target);
            let _noted = out.write_all(line.as_bytes());
            let _ending = writeln!(
                out,
                "monochromatic-git-policy-cli: the branch {typed} no longer exists, so whether its change reached {branch} cannot be checked."
            );
        }
    }
}

/// What:
///  Whether a branch ref still exists,
///  or nothing when Git did not answer.
/// Why:
///  Only an answer that the branch is absent lets its notice go from the target's worktree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function branchExists(context, root, branch): boolean | undefined;
/// ```
fn branch_exists(
    context: &GitContext,
    worktree_root: &Path,
    branch: &str,
) -> Option<bool> {
    // What: `show-ref --verify --quiet` ends 0 for a branch that exists and 1 for one that does not.
    // Why:  any other ending is no answer, so the notice stays.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const found = tryRunGit(context, root, ['show-ref', '--verify', '--quiet', branch]);
    // return found?.code === 0 ? true : found?.code === 1 ? false : undefined;
    // ```
    let found: GitOutput = run_git(
        context,
        &GitRequest::new(worktree_root, &["show-ref", "--verify", "--quiet", branch]),
    )
    .ok()?;
    return match found.code {
        Some(0) => Some(true),
        Some(1) => Some(false),
        _ => None,
    };
}

/// What:
///  One Git command run in the worktree,
///  or nothing unless it ended with status 0.
/// Why:
///  Both reads here treat any failure as "no".
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function answer(context, root, args): GitOutput | undefined;
/// ```
fn answer(
    context: &GitContext,
    worktree_root: &Path,
    arguments: &[&str],
) -> Option<GitOutput> {
    // What: `.ok()?` turns a failed start into `None` and leaves the function.
    // Why:  no answer is no reason to stop a command over a notice.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const found = tryRunGit(context, root, args); return found?.succeeded ? found : undefined;
    // ```
    let found: GitOutput = run_git(context, &GitRequest::new(worktree_root, arguments)).ok()?;
    return found.succeeded().then_some(found);
}

/// The words before the two commits in the marker of a wait that only a commit can end.
const THE_COMMITS_IT_WAS_TRIED_WITH: &str = "\nthe commits it was tried with: ";

/// What:
///  Why a saved merge waits,
///  and the two commits it was tried with when only another commit can end the wait.
/// Why:
///  A conflict of two commits stays one while neither side moves,
///  so the next command need not work the merge out again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TheWait = { why: string; commits?: string };
/// ```
#[derive(Debug, Eq, PartialEq)]
pub(crate) struct TheWait {
    /// What it waits for.
    pub(crate) why: String,
    /// The head and the commit to merge it was tried with.
    pub(crate) commits: Option<String>,
}

impl TheWait {
    /// The bytes of the marker beside the record.
    pub(crate) fn as_text(&self) -> String {
        return match &self.commits {
            Some(commits) => format!("{}{THE_COMMITS_IT_WAS_TRIED_WITH}{commits}", self.why),
            None => self.why.clone(),
        };
    }
}

/// What:
///  The wait the marker beside a record names,
///  or nothing when there is no readable marker.
/// Why:
///  The command that tries again and `git policy doctor` read the same marker.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const [why, commits] = readFileSync(waitingMarker(record), 'utf8').split('\nthe commits it was tried with: ');
/// ```
pub(crate) fn the_wait_of(record: &Path) -> Option<TheWait> {
    let marker: PathBuf = crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_isolation_journal::waiting_marker(record);
    let bytes: Vec<u8> = read_plain_file(marker.as_path(), SMALL_FILE_LIMIT).ok()?;
    let text: String = String::from_utf8(bytes).ok()?;
    return Some(match text.rsplit_once(THE_COMMITS_IT_WAS_TRIED_WITH) {
        Some((why, commits)) => TheWait {
            why: String::from(why),
            commits: Some(String::from(commits)),
        },
        None => TheWait {
            why: text,
            commits: None,
        },
    });
}

/// What:
///  One waiting saved merge's line,
///  naming the merge,
///  what it waits for and how to land it by hand.
/// Why:
///  The same words reach the command that tried and `git policy doctor` while the record waits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const waitingLine = (intent, why) => `... still waits: ${why} ... git merge -- ${intent.newOid} ...`;
/// ```
pub(crate) fn waiting_saved_merge_line(
    intent: &crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_isolation_journal::MergeIntent,
    why: &str,
) -> String {
    let source: &str = intent.typed_ref.as_deref().unwrap_or_default();
    let target: &str = intent.target_ref.as_deref().unwrap_or_default();
    let typed: &str = source.strip_prefix("refs/heads/").unwrap_or(source);
    let branch: &str = target.strip_prefix("refs/heads/").unwrap_or(target);
    let side_ref: &str = intent.side_ref.as_deref().unwrap_or("its side ref");
    let saved: &str = intent.new_oid.as_str();
    let give_up: String = match intent.side_ref.as_deref() {
        Some(ref_name) => format!(
            " To give the saved merge up instead, run `git update-ref -d --no-deref -- {ref_name} {saved}` in this worktree."
        ),
        None => String::new(),
    };
    return format!(
        "monochromatic-git-policy-cli: the merge of {typed} into {branch}, saved for a later command on {side_ref}, still waits: \
         {why}. It is not in {branch}, its record stays, and the next git command in this worktree tries it again. To land the saved \
         commit by hand, run `git merge -- {saved}` in this worktree.{give_up}\n"
    );
}

/// What:
///  The lines of every saved merge record that waits,
///  for the doctor report.
/// Why:
///  A person asking the doctor learns a saved merge still waits and how to finish it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const waitingSavedMergeLines = (gitDir) => records(gitDir).filter(hasWaitMarker).map(waitingLine).join('');
/// ```
pub(crate) fn waiting_saved_merge_lines(git_dir: &Path) -> String {
    let Ok(records) = crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_isolation_journal::list_merge_intents(git_dir) else {
        return String::new();
    };
    let mut lines: String = String::new();
    for record in records {
        let Some(wait) = the_wait_of(record.as_path()) else {
            continue;
        };
        let Ok(bytes) = read_plain_file(record.as_path(), SMALL_FILE_LIMIT) else {
            continue;
        };
        let Some(intent) = crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_isolation_journal::parse_merge_intent(bytes.as_slice()) else {
            continue;
        };
        lines.push_str(waiting_saved_merge_line(&intent, wait.why.as_str()).as_str());
    }
    return lines;
}

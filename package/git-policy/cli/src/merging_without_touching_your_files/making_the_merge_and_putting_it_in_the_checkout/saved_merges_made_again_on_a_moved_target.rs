//! What:
//!  A merge saved for a later command whose target branch another commit moved since:
//!  made again from the name the person typed onto the target as it stands,
//!  before recovery reads the records.
//!  The record is rewritten to the new merge commit,
//!  and recovery then finishes it as it finishes any saved merge.
//!  Where it cannot be made again,
//!  the reason is said and left for the worktree of the merged branch.
//! Why:
//!  Where many sessions commit,
//!  a merge that waits for a lock mostly meets a moved target
//!  (issue 7290).
//!  It is made here and not in recovery because the checks of a first merge live in this folder:
//!  the word-level second pass,
//!  the version rises and the paths the merge may not write.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const made = makeSavedMergesAgain(place, out); await recoverInterruptedMerges(place, gitDir, out);
//! ```

/// What:
///  The line that says which saved merges may be tried,
///  the record,
///  its two ways to be written and the lock look.
/// Why:
///  The records are the only list of what waits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { listMergeIntents, parseMergeIntent, replaceMergeIntent, ownerLiveness } from './journal';
/// ```
use crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_isolation_journal::{
    MergeIntent,
    list_merge_intents,
    owner_liveness,
    parse_merge_intent,
    replace_merge_intent,
};
/// The mark of a merge that is installing in this worktree.
use crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_install_guard::{
    dead_install_guard_owner,
    install_guard_holder,
};
/// Whether recovery may write the index now.
use crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_isolation_recovery_index_lock::may_write;
/// The notice the worktree of the merged branch hears.
use crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::notices_of_saved_merges_not_made_again::{
    UnmadeMerge,
    leave_the_notice,
};
/// The block that names the files the word pass merged,
/// added to a message.
use crate::combining_two_versions_of_the_same_file::rerunning_a_merge_word_by_word::merge_second_pass_message::{
    message_with_the_block,
    part_lines_block,
};
/// The lines that name those files for the person.
use crate::combining_two_versions_of_the_same_file::rerunning_a_merge_word_by_word::merge_second_pass_tree::announce;
/// What the second pass did with one file.
use crate::combining_two_versions_of_the_same_file::rerunning_a_merge_word_by_word::merge_second_pass_verdicts::Merged;
/// Keeping one commit on a name of the wrapper's own.
use crate::merging_without_touching_your_files::finishing_or_saving_a_merge_another_command_left::merge_isolation_apply_save::keep_on_a_side_ref;
/// Running Git in the worktree,
/// and its merge configuration.
use crate::merging_without_touching_your_files::keeping_every_byte_of_the_persons_own_work_while_the_merge_lands::merge_isolation_git_reads::{
    Session,
    read_config,
};
/// The commit of a merge,
/// as a first merge makes it.
use crate::merging_without_touching_your_files::reading_the_checkout_where_a_merge_or_pull_would_write::merge_isolation_apply_commit::commit_merge;
/// The merge tree of a first merge,
/// built files and second pass included.
use crate::merging_without_touching_your_files::reading_the_checkout_where_a_merge_or_pull_would_write::merge_isolation_merge_tree::{
    TheCheckout,
    merge_tree_awaiting,
};
/// The checks a first merge's tree passes before it is committed.
use crate::merging_without_touching_your_files::making_the_merge_and_putting_it_in_the_checkout::merge_isolation_round_tree_checks_after_the_rises::{
    TheTreeChecks,
    TreeChecksAfterTheRises,
    tree_checks_after_the_rises,
};
/// Whether a merge another command left open stands in this checkout.
use crate::running_the_real_git_program::the_merge_command_line_its_values_and_the_record_of_a_persons_work::merge_isolation_a_merge_that_is_open::a_merge_is_open_in;
/// The endings a merge step can have,
/// and the way version corrections are staged.
use crate::running_the_real_git_program::the_merge_command_line_its_values_and_the_record_of_a_persons_work::merge_isolation_run_types::{
    Bail,
    IsolatedMerge,
    MergeConfig,
    WriteTheCorrections,
};
/// The options of a merge.
use crate::running_the_real_git_program::the_merge_command_line_its_values_and_the_record_of_a_persons_work::merge_options::{
    MergeShape,
    ParsedMerge,
    Signing,
    parse_merge_shape,
};
/// The rule that warns about a closing word before an issue reference.
use crate::rules_about_what_a_command_may_do::rules_about_what_a_commit_may_contain::rule_commit_message_closing_keyword::closing_keyword_warning_sentences;
/// Reading paths out of `diff-tree`.
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::paths_a_dirty_worktree_holds::diff_paths;
/// A path as text for a message.
use crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::paths_as_exact_bytes::path_message_text;
/// Reading a record without following a link,
/// and how much of one is read.
use crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::{
    SMALL_FILE_LIMIT,
    read_plain_file,
};
/// The debug line.
use crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::debug;
/// Where Git is and what it answered.
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::{
    GitContext,
    GitOutput,
};
/// Whether the owner of a record still runs.
use crate::waits_logs_names_and_checksums_used_everywhere::who_owns_a_transaction_folder::owner_record_of_a_folder::OwnerLiveness;
/// The number this command is known by in the journal.
use crate::waits_logs_names_and_checksums_used_everywhere::sending_log_entries_to_the_system_journal::writing_to_the_system_journal::CLIENT_IDENTIFIER;
/// An owned operating system string.
use std::ffi::OsString;
/// Writing the lines this prints.
use std::io::Write;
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
enum Attempt {
    /// The record names the new merge,
    /// and these lines say so.
    Made(String),
    /// The merge cannot be made again,
    /// for this reason.
    Not(String),
    /// This record is not one to make again now,
    /// and nothing is said.
    Leave,
}

/// What:
///  Make again every saved merge of this worktree whose target has moved,
///  and say whether any was.
/// Why:
///  The caller sweeps landed worktrees after recovery only when a merge was made.
///  A failure to read leaves the records to recovery,
///  which reports it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function makeSavedMergesAgain(place: Place, out: Write): boolean;
/// ```
pub(crate) fn make_saved_merges_again<W: Write + ?Sized>(
    place: &WhereTheSavedMergesAre<'_>,
    out: &mut W,
) -> bool {
    // What: `let Ok(..) = .. else` binds the records or answers `false`.
    // Why:  recovery reads the same folder next and reports what it cannot read.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const records = tryList(gitDir); if (!records) return false;
    // ```
    let Ok(records) = list_merge_intents(place.git_dir) else {
        return false;
    };
    if records.is_empty() || another_merge_installs(place.git_dir) {
        return false;
    }
    // What: a session whose Git always runs in this worktree, whatever folder the command was typed in.
    // Why:  `-C` names the folder to Git itself.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const session = { context: { ...git, globalPrefix: ['-C', root] } };
    // ```
    let session: Session = Session {
        context: GitContext {
            global_prefix: vec![OsString::from("-C"), place.root.as_os_str().to_owned()],
            ..place.git.clone()
        },
    };
    let mut any: bool = false;
    for record in records {
        let Some(intent) = read_record(record.as_path()) else {
            continue;
        };
        // What: `match` on what one record came to.
        // Why:  each ending says something else.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const attempt = tryAgain(place, session, record, intent, out);
        // ```
        match try_again(place, &session, record.as_path(), &intent, out) {
            Attempt::Made(lines) => {
                any = true;
                let _noted = out.write_all(lines.as_bytes());
            }
            Attempt::Not(why) => tell_that_it_was_not_made(place, &intent, why.as_str(), out),
            Attempt::Leave => {}
        }
    }
    return any;
}

/// What:
///  Whether a merge that still runs,
///  or a mark nothing can read,
///  is installing here.
/// Why:
///  Its records are its own until it ends;
///  recovery waits for it the same way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const anotherMergeInstalls = (gitDir) => holder(gitDir) !== undefined && deadHolder(gitDir) === undefined;
/// ```
fn another_merge_installs(git_dir: &Path) -> bool {
    // What: `matches!` is whether the pair has one of the two shapes: no mark, or a mark whose owner ended.
    // Why:  every other answer, an unreadable mark included, means hands off.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return !(noMark || deadMark);
    // ```
    return !matches!(
        (
            install_guard_holder(git_dir),
            dead_install_guard_owner(git_dir)
        ),
        (Ok(None), _) | (Ok(Some(_)), Ok(Some(_)))
    );
}

/// What:
///  The record at a path,
///  or nothing when it cannot be read or parsed.
/// Why:
///  Recovery reports such a record;
///  this pass only skips it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const readRecord = (path) => parseMergeIntent(tryReadFile(path));
/// ```
fn read_record(record: &Path) -> Option<MergeIntent> {
    let bytes: Vec<u8> = read_plain_file(record, SMALL_FILE_LIMIT).ok()?;
    return parse_merge_intent(bytes.as_slice());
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
fn answer(
    session: &Session,
    arguments: &[&str],
) -> Option<String> {
    // What: `.ok()?` turns a failed start into `None`.
    // Why:  no answer is no ground to make a merge on.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const output = session.run(args); if (!output.succeeded) return undefined;
    // ```
    let output: GitOutput = session.run(arguments).ok()?;
    if !output.succeeded() {
        return None;
    }
    return Some(
        String::from_utf8_lossy(output.stdout.as_slice())
            .trim()
            .to_owned(),
    );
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
fn is_behind(
    session: &Session,
    older: &str,
    newer: &str,
) -> bool {
    return answer(session, &["merge-base", "--is-ancestor", older, newer]).is_some();
}

/// What:
///  Make one record's merge again where it is a saved merge whose target only moved forward.
/// Why:
///  A record is left alone unless recovery would otherwise end it for the moved target,
///  and left waiting while the index is held or another merge is open.
///  Nothing of the checkout is written here:
///  the new merge is an object,
///  a side ref and the rewritten record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function tryAgain(place, session, record, intent, out): Attempt;
/// ```
fn try_again<W: Write + ?Sized>(
    place: &WhereTheSavedMergesAre<'_>,
    session: &Session,
    record: &Path,
    intent: &MergeIntent,
    out: &mut W,
) -> Attempt {
    // What: a tuple of the three fields a saved merge has, matched at once.
    // Why:  a record without all three, or a parked one, is recovery's alone.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!sideRef || !typedRef || !targetRef || conflictPaths) return { kind: 'leave' };
    // ```
    let (Some(side_ref), Some(typed), Some(target)) = (
        intent.side_ref.as_deref(),
        intent.typed_ref.as_deref(),
        intent.target_ref.as_deref(),
    ) else {
        return Attempt::Leave;
    };
    if intent.conflict_paths.is_some()
        || intent.repository_root.as_path() != place.root
        || !matches!(owner_liveness(intent, record), Ok(OwnerLiveness::Dead))
        || answer(session, &["symbolic-ref", "--quiet", "HEAD"]).as_deref() != Some(target)
    {
        return Attempt::Leave;
    }
    let Some(head) = answer(
        session,
        &["rev-parse", "--verify", "--quiet", "HEAD^{commit}"],
    ) else {
        return Attempt::Leave;
    };
    if head == intent.old_oid || is_behind(session, intent.new_oid.as_str(), head.as_str()) {
        return Attempt::Leave;
    }
    // What: a record holding the person's captured edits is never made again, and its owner is told so.
    // Why:  those bytes were taken against the target as it was; recovery puts them back and ends the record at once.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (carried) return isContained(typedRef, head) ? leave : not(...);
    // ```
    if intent.carried.is_some() {
        if is_behind(session, typed, head.as_str()) {
            return Attempt::Leave;
        }
        return Attempt::Not(String::from(
            "it was saved over uncommitted changes to files it writes, which only a merge run by hand carries",
        ));
    }
    if a_merge_is_open_in(place.git_dir) || !may_write(place.git_dir, false, out) {
        return Attempt::Leave;
    }
    let typed_commit: String = format!("{typed}^{{commit}}");
    let Some(tip) = answer(
        session,
        &["rev-parse", "--verify", "--quiet", typed_commit.as_str()],
    ) else {
        return Attempt::Not(format!("{} no longer exists", short(typed)));
    };
    // What: a target that already holds the branch gets no second merge.
    // Why:  the person made it by hand, and recovery ends the record as it does today.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (isBehind(tip, head)) return { kind: 'leave' };
    // ```
    if is_behind(session, tip.as_str(), head.as_str()) {
        return_to_recovery(place, intent);
        return Attempt::Leave;
    }
    if !is_behind(session, intent.old_oid.as_str(), head.as_str()) {
        return Attempt::Not(format!(
            "{} no longer holds the commit it was saved on",
            short(target)
        ));
    }
    if is_behind(session, head.as_str(), tip.as_str()) {
        return Attempt::Not(format!(
            "{} now holds all of {}, so merging is a fast-forward and no longer the merge commit that was saved",
            short(typed),
            short(target)
        ));
    }
    return match commit_the_merge(place, session, intent, (head.as_str(), tip.as_str(), typed)) {
        Ok((merged, report)) => {
            rewrite_the_record(session, place, intent, side_ref, (head, merged, report))
        }
        Err(why) => Attempt::Not(why),
    };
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
fn short(reference: &str) -> &str {
    return reference.strip_prefix("refs/heads/").unwrap_or(reference);
}

/// What:
///  The merge commit of `tip` onto `head` as a first merge would make it,
///  with the lines that report it,
///  or why there is none.
/// Why:
///  The tree goes through the same second pass,
///  built files and tree checks,
///  and the message is the saved commit's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function commitTheMerge(place, session, intent, ends): { merged: string; report: string };  // throws the reason
/// ```
fn commit_the_merge(
    place: &WhereTheSavedMergesAre<'_>,
    session: &Session,
    intent: &MergeIntent,
    ends: (&str, &str, &str),
) -> Result<(String, String), String> {
    let (head, tip, typed): (&str, &str, &str) = ends;
    // What: `map_err` turns the start failure into the reason text; `?` returns it.
    // Why:  the saved commit is where the message and the signature are.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const saved = git(['cat-file', 'commit', intent.newOid]);
    // ```
    let saved: GitOutput = session.run(&["cat-file", "commit", intent.new_oid.as_str()])?;
    if !saved.succeeded() {
        return Err(format!(
            "the saved merge commit {} cannot be read",
            intent.new_oid
        ));
    }
    // What: `windows(2)` is every pair of neighbouring bytes, `position` the first pair of line feeds.
    // Why:  a commit's message follows the first empty line.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const headerEnd = saved.indexOf('\n\n');
    // ```
    let Some(header_end) = saved
        .stdout
        .windows(2)
        .position(|pair| return pair == b"\n\n")
    else {
        return Err(format!(
            "the saved merge commit {} holds no message",
            intent.new_oid
        ));
    };
    if saved.stdout[..header_end]
        .split(|byte| return *byte == b'\n')
        .any(|line| return line.starts_with(b"gpgsig "))
    {
        return Err(String::from(
            "the saved merge commit is signed, and it is not signed again without you",
        ));
    }
    let mut message: Vec<u8> = saved.stdout[header_end + 2..].to_vec();
    let mut shape: MergeShape = match parse_merge_shape(&[OsString::from(typed)]) {
        ParsedMerge::Supported(found) => found,
        ParsedMerge::Unsupported(reason) => return Err(reason.to_string()),
    };
    // What: signing is switched off for this commit.
    // Why:  the saved commit was not signed, whatever `commit.gpgSign` says now.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // shape.signing = 'never';
    // ```
    shape.signing = Signing::Never;
    let (tree, second_pass): (String, Vec<Merged>) = the_tree(place, session, &shape, ends)?;
    let touched: Vec<Vec<u8>> = diff_paths(
        session
            .run(&[
                "diff-tree",
                "-r",
                "--name-only",
                "-z",
                "--no-renames",
                head,
                tip,
            ])?
            .stdout
            .as_slice(),
    );
    // What: the checks of the merged tree, whose refusal becomes the reason.
    // Why:  a merge made again passes what a first merge passes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const checks = treeChecksAfterTheRises({ session, head, tree, touched, ... });
    // ```
    let checks: TreeChecksAfterTheRises = tree_checks_after_the_rises(&TheTreeChecks {
        session,
        root: place.root,
        git_dir: place.git_dir,
        common_dir: place.common_dir,
        head,
        tree: tree.as_str(),
        touched: touched.as_slice(),
        reference: short(typed),
        write_corrections: place.write_corrections,
        repository: place.repository,
        open_merge: None,
    })
    .map_err(|stop| return the_words_of(stop))?;
    // What: paths the merge writes that hold uncommitted work of the person's.
    // Why:  nothing of theirs is written over, and carrying it is a choice their own merge makes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (checks.overlap.length > 0) throw ...;
    // ```
    if !checks.overlap.is_empty() {
        return Err(format!(
            "there are uncommitted changes to files it writes in the worktree of the target: {}",
            path_list(checks.overlap.as_slice())
        ));
    }
    if let Some(block) = part_lines_block(second_pass.as_slice())
        && !String::from_utf8_lossy(message.as_slice()).contains(block.as_str())
    {
        message = message_with_the_block(message.as_slice(), block.as_str());
    }
    let mut report: String = String::new();
    for sentence in closing_keyword_warning_sentences(message.as_slice()) {
        report.push_str(format!("monochromatic-git-policy-cli: warning: {sentence}\n").as_str());
    }
    if !second_pass.is_empty() {
        for line in announce(
            "monochromatic-git-policy-cli: ",
            (CLIENT_IDENTIFIER, "merge"),
            second_pass.as_slice(),
        ) {
            report.push_str(line.as_str());
            report.push('\n');
        }
    }
    let config: MergeConfig = read_config(session)?;
    let merged: String = commit_merge(
        session,
        &shape,
        &config,
        (head, tip, checks.raised_tree.as_str()),
        message,
    )?;
    return Ok((merged, report));
}

/// What:
///  The merged tree of the two commits,
///  or why there is none.
/// Why:
///  This is the tree step of a first merge,
///  asked for without its parking and without its stop in the checkout:
///  both would write for a person who is not at this command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theTree(place, session, shape, ends): { tree: string; secondPass: Merged[] };  // throws the reason
/// ```
fn the_tree(
    place: &WhereTheSavedMergesAre<'_>,
    session: &Session,
    shape: &MergeShape,
    ends: (&str, &str, &str),
) -> Result<(String, Vec<Merged>), String> {
    // What: `run_on_runtime` waits for an asynchronous step from this ordinary function.
    //       `main_checkout: true` makes a conflict come back with the conflicted paths.
    // Why:  the tree step is written for the runtime.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const computed = await mergeTree(session, shape, ends, places, repository, { mainCheckout: true });
    // ```
    let computed = monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::lazy_runtime::run_on_runtime(merge_tree_awaiting(
        session,
        shape,
        ends,
        (place.common_dir, place.root, place.environment),
        place.repository,
        &TheCheckout {
            clean_for_native: false,
            main_checkout: true,
            in_the_way: &[],
            open_merge: false,
        },
    ))
    .map_err(|error| return error.to_string())?;
    return match computed {
        Ok(found) => Ok(found),
        Err(Bail::Conflict(_tree, paths, _report)) => Err(format!(
            "it conflicts with what the target now holds, in {}",
            path_list(paths.as_slice())
        )),
        Err(stop) => Err(the_words_of(stop)),
    };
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
fn path_list(paths: &[Vec<u8>]) -> String {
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
fn the_words_of(stop: Bail) -> String {
    return match stop {
        Bail::Done(IsolatedMerge::Finished {
            stderr,
            ..
        }) => String::from(stderr.trim()),
        Bail::Again(reason) => reason,
        _ => String::from("the merge could not be worked out apart from the checkout"),
    };
}

/// What:
///  Keep the new merge commit on a side ref,
///  point the record at it,
///  and delete the old side ref.
/// Why:
///  In this order a kill leaves a record whose commit a ref keeps at every instruction.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function rewriteTheRecord(session, place, intent, oldSideRef, [head, merged, report]): Attempt;
/// ```
fn rewrite_the_record(
    session: &Session,
    place: &WhereTheSavedMergesAre<'_>,
    intent: &MergeIntent,
    old_side_ref: &str,
    made: (String, String, String),
) -> Attempt {
    let (head, merged, report): (String, String, String) = made;
    let Some(side_ref) = keep_on_a_side_ref(session, merged.as_str()) else {
        return Attempt::Not(String::from(
            "no side reference could keep the new merge commit",
        ));
    };
    let again: MergeIntent = MergeIntent {
        old_oid: head,
        new_oid: merged.clone(),
        side_ref: Some(side_ref.clone()),
        ..intent.clone()
    };
    if let Err(error) = replace_merge_intent(place.git_dir, &again) {
        return Attempt::Not(format!("its record could not be rewritten ({error})"));
    }
    // What: `update-ref -d` with the commit the ref is expected to hold.
    // Why:  a ref another command repointed is not deleted.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // git(['update-ref', '-d', '--no-deref', oldSideRef, intent.newOid]);
    // ```
    if answer(
        session,
        &[
            "update-ref",
            "-d",
            "--no-deref",
            old_side_ref,
            intent.new_oid.as_str(),
        ],
    )
    .is_none()
    {
        debug(
            "savedMergeMadeAgain",
            format!("the earlier side ref {old_side_ref} was not deleted").as_str(),
        );
    }
    let typed: &str = short(intent.typed_ref.as_deref().unwrap_or("the typed branch"));
    let target: &str = short(intent.target_ref.as_deref().unwrap_or("HEAD"));
    return Attempt::Made(format!(
        "monochromatic-git-policy-cli: the merge saved on {old_side_ref} was made again: {target} has moved since it was saved, \
         and {typed} merges cleanly into what {target} now holds. The new merge commit {merged} is kept on {side_ref}, and the \
         merge commit saved earlier ({saved}) is named by nothing any more, so a collection may drop it.\n{report}",
        saved = intent.new_oid
    ));
}

/// What:
///  Take the typed name off a record that is not going to be made again.
/// Why:
///  Recovery keeps a moved record that still names what was typed,
///  for this pass to make again,
///  because a target can move again between this pass and recovery.
///  A record without the name is one recovery ends,
///  as it ends a saved merge that cannot land.
///  A rewrite that fails leaves the name,
///  and the next command decides again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const returnToRecovery = (place, intent) => replaceMergeIntent(place.gitDir, { ...intent, typedRef: undefined });
/// ```
fn return_to_recovery(
    place: &WhereTheSavedMergesAre<'_>,
    intent: &MergeIntent,
) {
    // What: `..intent.clone()` copies every other field.
    // Why:  only the name changes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const ended = { ...intent, typedRef: undefined };
    // ```
    let ended: MergeIntent = MergeIntent {
        typed_ref: None,
        ..intent.clone()
    };
    if let Err(error) = replace_merge_intent(place.git_dir, &ended) {
        debug(
            "savedMergeMadeAgain",
            format!("the record could not be rewritten: {error}").as_str(),
        );
    }
}

/// What:
///  Say to this command that a saved merge was not made again,
///  and leave the same words for the merged branch.
/// Why:
///  The command that tried may belong to another session.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function tellThatItWasNotMade(place, intent, why, out): void;
/// ```
fn tell_that_it_was_not_made<W: Write + ?Sized>(
    place: &WhereTheSavedMergesAre<'_>,
    intent: &MergeIntent,
    why: &str,
    out: &mut W,
) {
    return_to_recovery(place, intent);
    let source: &str = intent.typed_ref.as_deref().unwrap_or_default();
    let target: &str = intent.target_ref.as_deref().unwrap_or_default();
    let line: String = format!(
        "monochromatic-git-policy-cli: the merge of {typed} into {branch}, saved for a later command, was not made again after \
         {branch} moved: {why}. It is not in {branch}. To land it, merge {branch} into {typed} in the worktree of {typed}, settle \
         what stands in the way, commit, and run `git merge -- {typed}` in the worktree of {branch} again.\n",
        typed = short(source),
        branch = short(target)
    );
    let _noted = out.write_all(line.as_bytes());
    let notice: UnmadeMerge<'_> = UnmadeMerge {
        source,
        target,
        line: line.as_str(),
    };
    // A source that is no local branch has no worktree that could ever read the notice.
    if !source.starts_with("refs/heads/") {
        return;
    }
    if let Err(error) = leave_the_notice(
        place.common_dir,
        intent.owner.transaction_id.as_str(),
        &notice,
    ) {
        let _warned = writeln!(
            out,
            "monochromatic-git-policy-cli: warning: that could not be left for the worktree of {} ({error}); tell its owner.",
            short(source)
        );
    }
}

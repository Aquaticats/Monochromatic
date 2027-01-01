//! What:
//!  What the commit service's one landing thread is doing,
//! shared with the threads that talk to waiting clients:
//! the write it is inside when that write is one the wrapper never ends,
//! the requests of the group it lands,
//! and the withdrawals of requests queued behind it that can be answered while it is stuck.
//! Why:
//!  The owner,
//! 2026-11-04:
//! "Never cut a branch write (Recommended)" (the option read:
//! "Con:
//! a truly hung write keeps the service busy,
//! and later commits fail at their own 20-minute ceiling with an error naming it").
//! With no ceiling on the branch write,
//! a write that never returns holds the one landing thread,
//! which also answers every withdrawal between two landings
//!  (`service_server.rs`);
//! a client queued behind it would reach its answer ceiling,
//! ask to be withdrawn,
//! hear nothing for the withdrawal ceiling and end with an error that names nothing.
//! This record lets the thread that reads each connection (a) tell the client what the service is stuck in,
//! and (b) answer the withdrawal of a request that has not begun to land.
//!  The record holds no lock (the owner:
//! "Use as few locks as possible.";
//! the lock inventory guard,
//!  `checking_the_source_tree_against_the_rules/service_lock_inventory_tests.rs`):
//! one owner per item and exclusive creation,
//! in a directory of the journal.
//!  Admission and cancellation are one decision per request,
//! made by publishing the file `<id>.decision` without replacing (`private_storage`:
//!  `renameat2` with `RENAME_NOREPLACE`,
//! or a hard link,
//! either of which fails when the name exists and shows the file whole;
//! on a filesystem with neither,
//! a checked rename,
//! which is atomic but not exclusive):
//! the landing thread tries to create it with the content `landing` before it lands the request,
//! a connection thread tries to create it with `withdrawn` before it answers a withdrawal,
//! and exactly one creation succeeds.
//! The loser reads what the winner wrote.
//! A request that is `landing` is the landing thread's to answer;
//! a request that is `withdrawn` is dropped whenever a copy of it reaches a group,
//! as often as it comes,
//! until the retention forgets it
//!  (the same bounded memory a normal withdrawal has;
//! only the landing thread forgets,
//! between two groups).
//! A `withdrawn` decision
//!  carries the token of its maker and counts as a cancellation for anyone else only when the file `<id>.<token>.cancelled` exists.
//! A `landing` file is removed when its group is done,
//! after the batch is in the journal,
//! so a withdrawal that wins afterwards asks the journal again before it answers,
//! and answers `landed` for a request the journal names.
//! Anything that cannot be established,
//! a file that cannot be made or read,
//! a journal that cannot be read,
//! is never evidence of a cancellation:
//! the withdrawal is left to the landing thread,
//! and a request that cannot be admitted is answered with a failure,
//! never dropped silently and never landed on a decision that was not made.
//!
//! What the refusal says,
//! and why the folder it is written in is not the repository's:
//!  The record is a file of the journal (`busy/<id>.decision`),
//!  and the unit starts the service with `--journal %S/monochromatic-git-policy-cli/service/%i`,
//!  where `%S` is the state folder `StateDirectory=` gives the unit
//!  (`$XDG_STATE_HOME` or `~/.local/state`),
//!  so the record lives on the file system that holds the person's state folder,
//!  which is not the file system of a repository that lives elsewhere.
//!  On 2026-11-12 that file system was full while the repository's had 559 GiB free,
//!  and the refusal said only that the record could not be written,
//!  so the person read the source and `df` to find out why.
//!  The folder can meet five different failures,
//!  and each is a different repair:
//!  a full file system (`ENOSPC`),
//!  a permission the account lacks (`EACCES`),
//!  a read-only mount (`EROFS`),
//!  a quota of the account (`EDQUOT`),
//!  and a folder that is not there (`ENOENT`).
//!  `begin_group` is the one place the decision write's `std::io::Error` is seen,
//!  so the refusal carries the file's path and the operating system's own answer
//!  (`AGENTS.md` rule LG2),
//!  and the landing's journal line prints them.
//!
//! The record itself,
//! its files and the decisions the landing thread makes are in this file;
//! the words a waiting client reads are `service_busy_words_of_a_stuck_write.rs`,
//! and a withdrawal answered off the landing thread is `service_busy_withdrawals_beside_a_stuck_write.rs`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const board = new LandingBoard(journal);
//! const admission = board.beginGroup(ids); landGroup(); board.endGroup(ids);    // the landing thread
//! const answer = board.withdrawEarly(id);                                      // a connection thread
//! ```

use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::saving_private_files::write_private_file_unsynced;
use crate::the_background_commit_helper::landing_commits::service_busy_answers_and_name_checks::GroupAdmission;
use crate::the_background_commit_helper::landing_commits::service_busy_answers_and_name_checks::{
    CANCELLED_EXTENSION,
    Decision,
    Naming,
    RefusedAdmission,
    is_confirmation,
    is_plain,
    modified_and_path,
    withdrawal_token,
};
use crate::the_background_commit_helper::landing_commits::service_journal_file_names::{
    DONE_EXTENSION,
    OPEN_EXTENSION,
};
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_note_of_the_held_commit_and_the_scratch_an_open_batch_keeps::service_journal_intent_text_and_parse::parse_intent;
use crate::the_background_commit_helper::landing_commits::service_journal_records_read_from_the_journal::DONE_RETAINED;
#[cfg(test)]
use std::cell::RefCell;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::{
    Duration,
    SystemTime,
};
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_log_entry::warn;

/// The directory of the record inside the journal.
const DIRECTORY: &str = "busy";

/// The extension of the decision file of a request.
const DECISION_EXTENSION: &str = "decision";

/// What the decision file says when the landing thread took the request.
const LANDING: &str = "landing";

/// How many withdrawals the record remembers:
/// the same as the journal's count of finished records (`DONE_RETAINED`),
/// and as the service's own memory of normal withdrawals (`service_server.rs`,
/// `WITHDRAWN_RETAINED`),
/// since a client that withdrew sends nothing more for its request.
/// The journal's own records are now removed by an age as well (`prune_done`),
/// so this count is not the journal's retention;
/// it is what a person's own two counts of requests are held to.
pub(crate) const WITHDRAWALS_RETAINED: usize = DONE_RETAINED;

/// What:
///  The shared record of the landing thread's work.
/// Why:
///   See the module comment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class LandingBoard { beginGroup(ids): GroupAdmission; endGroup(ids): void; describe(): string | undefined; withdrawEarly(id): EarlyAnswer }
/// ```
pub struct LandingBoard {
    /// How long a write runs before it counts as stuck (`wait_ceilings.rs`,
    /// `NEVER_ENDED_STEP_SLOW_AFTER`;
    /// shorter in a control).
    pub(crate) slow_after: Duration,
    /// The journal the finished and open batches are read from,
    /// for the answer to a withdrawal of a request that already landed.
    pub(crate) journal: PathBuf,
    /// The directory of the record.
    pub(crate) directory: PathBuf,
}

/// What:
///  One record of this board,
/// read as text,
///  and nothing when the name holds no regular file or the read fails.
/// Why:
///  These reads answer a waiting client's beat (`service_reply.rs`) and the connection that answers a withdrawal,
///  where an open that waited for a writer would hold back the proof of life and no timer could end it.
///  Nothing but this process writes these records,
///  so a pipe or a link at one of their names is another program's,
///  and it names no write or decision of this board.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const recordText = (path) => { try { return readFileSync(openRegularFile(path), 'utf8'); } catch { return undefined; } };
/// ```
pub(crate) fn record_text(path: &std::path::Path) -> Option<String> {
    let mut file: std::fs::File =
        crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::a_record_read_with_the_reason_it_was_refused::open_regular_file(path)
            .ok()?;
    let mut text: String = String::new();
    std::io::Read::read_to_string(&mut file, &mut text).ok()?;
    return Some(text);
}

/// A decision file that is not a regular file is a failure of the winner's publish,
/// and never an evidence of a cancellation.
fn decision_read_failure() -> std::io::Error {
    return std::io::Error::other("the decision another program published is not a regular file");
}

/// What:
///  The sentence a person reads for a record the landing board could not write,
///  built from the folder the write was tried in and the operating system's own answer.
/// Why:
///   The record sits under the wrapper's state folder,
///  which can be a file system of its own,
///  so on 2026-11-12 a commit was refused while the repository's own disk had 559 GiB free,
///  and the person read the source and `df` to find the cause.
///  The sentence names the folder and what the system answered there,
///  so they can repair it and run the same command (issue 6289).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const cause = `The record of this commit was to be written in ${folder}, and the operating system answered: ${plain}.`;
/// ```
pub(crate) fn the_record_that_could_not_be_written(
    folder: &std::path::Path,
    met: &std::io::Error,
) -> String {
    return format!(
        "The record of this commit was to be written in {}, and the operating system answered: {}.",
        folder.display(),
        the_answer_in_plain_words(met),
    );
}

/// What:
///  The operating system's own words for a failed write,
///  without the number the system adds after them.
/// Why:
///   The answer names what went wrong in words (`No space left on device`,
///  `Permission denied`),
///  and the number is a term the wrapper never shows a person:
///  the words every failure is held to refuse `os error`
///  (`service_messages_what_a_failure_gives_a_person.rs`).
///  The journal line keeps the number,
///  because a diagnosis needs it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const plain = String(error).replace(/ \(os error \d+\)$/, '');
/// ```
pub(crate) fn the_answer_in_plain_words(met: &std::io::Error) -> String {
    let said: String = met.to_string();
    // What: `rsplit_once` cuts the text at the last ` (os error ` it holds, giving what stands before it and the
    //       rest.
    // Why:  everything from that marker on is the system's number, which this sentence never shows.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const at = said.lastIndexOf(' (os error ');
    // return at === -1 ? said : said.slice(0, at);
    // ```
    return match said.rsplit_once(" (os error ") {
        Some((words, _number)) => String::from(words),
        None => said,
    };
}

impl LandingBoard {
    /// What:
    ///  The folder this board owns,
    ///  made if it is not there.
    /// Why:
    ///  Every file in it is this board's own,
    ///  so a folder that has gone is a state this board can mend rather than a reason to refuse a commit:
    ///  the folder is made for the write that needs it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// mkdirSync(board.directory, { recursive: true });
    /// ```
    fn make_the_directory(&self) -> std::io::Result<()> {
        return std::fs::create_dir_all(self.directory.as_path());
    }

    /// A board for the service whose journal is `journal`,
    /// where a write counts as stuck after `slow_after`.
    /// Whatever an earlier service left in the record's directory is removed,
    /// and the directory is made;
    /// none of what it held describes a running thread,
    /// and a normal withdrawal's memory does not outlive the service either.
    /// Both answers are read,
    /// so a folder this service could not clear or make says so when it starts
    /// instead of making every request of this service answer unavailable with nothing said.
    pub fn new(
        journal: PathBuf,
        slow_after: Duration,
    ) -> Arc<Self> {
        let directory: PathBuf = journal.join(DIRECTORY);
        // What: what an earlier service left is removed, and the answer is read rather than dropped.
        // Why:  `NotFound` is the ordinary first start; any other answer is a folder this service was told to clear and
        //       could not, and a person repairing the state folder needs that line (`AGENTS.md` rule LG2).
        match std::fs::remove_dir_all(directory.as_path()) {
            Ok(()) => {}
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(error) => warn(format!(
                "what an earlier service left in {} could not be removed: {error}; the folder is made again for each request that needs it",
                directory.display()
            ).as_str()),
        }
        // What: the folder is made, and the answer is read rather than dropped.
        // Why:  a make that fails here is tried again by the first request that needs the folder (`decide`), so this line
        //       says which answer this service's own start met and no request answers unavailable with nothing said.
        if let Err(error) = std::fs::create_dir_all(directory.as_path()) {
            warn(format!(
                "the record folder {} could not be made at this service's start: {error}; the first request that needs it makes it again",
                directory.display()
            ).as_str());
        }
        return Arc::new(Self {
            slow_after,
            journal,
            directory,
        });
    }

    /// The decision file of a request.
    pub(crate) fn decision_path(
        &self,
        id: &str,
    ) -> PathBuf {
        return self.directory.join(format!("{id}.{DECISION_EXTENSION}"));
    }

    /// The file that confirms the withdrawal of a request that carries `token`.
    pub(crate) fn cancelled_path(
        &self,
        id: &str,
        token: &str,
    ) -> PathBuf {
        return self
            .directory
            .join(format!("{id}.{token}.{CANCELLED_EXTENSION}"));
    }

    /// What:
    ///  Try to make the decision of `id` with the content `outcome`.
    /// Why:
    ///   The file is written whole beside its name and then published without replacing it,
    /// so it never shows partly written,
    /// and the publish fails when the name exists,
    /// so exactly one side makes the decision (on a filesystem that has neither an exclusive rename nor hard links,
    /// the checked rename is made one step to the threads of this service by an in-memory claim,
    ///  `name_held_while_one_thread_publishes_it.rs`,
    /// so the landing thread and a connection thread never both win;
    /// only another program could still overwrite the file there,
    /// as the owner was told when he kept that fallback,
    /// 2026-11-07).
    /// Any other failure is an error:
    /// nothing was decided.
    /// A record folder that is not there is made again for this one write,
    /// because no decision any request makes removes it,
    /// and a commit whose folder can be made is a commit that lands.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// try { publishWithoutReplacing(temporary, decisionPath); return 'won'; } catch (exists) { return { lost: read(decisionPath) }; }
    /// ```
    pub(crate) fn decide(
        &self,
        id: &str,
        outcome: &str,
    ) -> std::io::Result<Decision> {
        let decision: PathBuf = self.decision_path(id);
        return match self.publish_the_decision(decision.as_path(), outcome) {
            // What: the folder this board owns was not there when the decision was written.
            // Why:  no decision of any request removes that folder, so its absence is never something this request
            //       decided: the folder is made again and the one write follows it. A folder that cannot be made is
            //       answered with its own error, which `begin_group` carries to the person.
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                self.make_the_directory()?;
                self.publish_the_decision(decision.as_path(), outcome)
            }
            answered => answered,
        };
    }

    /// What:
    ///  Write `outcome` as the decision at `decision` without replacing anything there,
    ///  and read what the name holds when another writer took it.
    /// Why:
    ///   `decide` makes the same publish twice,
    ///   once as it is and once after the folder was made again,
    ///  and both must refuse a name another thread took rather than overwrite a decision.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// try { publishWithoutReplacing(decision, outcome); return 'won'; }
    /// catch (error) { if (error.kind !== 'AlreadyExists') throw error; return { lost: read(decision) }; }
    /// ```
    fn publish_the_decision(
        &self,
        decision: &std::path::Path,
        outcome: &str,
    ) -> std::io::Result<Decision> {
        return match write_private_file_unsynced(decision, outcome.as_bytes()) {
            Ok(()) => Ok(Decision::Won),
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => Ok(Decision::Lost(
                record_text(decision).ok_or_else(decision_read_failure)?,
            )),
            Err(error) => Err(error),
        };
    }

    /// What the journal says about `id`:
    /// read whole,
    /// and `Unknown` for anything that cannot be read or understood.
    pub(crate) fn naming(
        &self,
        id: &str,
    ) -> Naming {
        let Ok(entries) = std::fs::read_dir(self.journal.as_path()) else {
            return Naming::Unknown;
        };
        let mut open: bool = false;
        for entry in entries {
            let Ok(found) = entry else {
                return Naming::Unknown;
            };
            let path: PathBuf = found.path();
            let extension: Option<&str> = path.extension().and_then(std::ffi::OsStr::to_str);
            if extension != Some(OPEN_EXTENSION) && extension != Some(DONE_EXTENSION) {
                continue;
            }
            // A record that cannot be read or parsed leaves the answer unknown.
            let Some(record) = record_text(path.as_path()) else {
                return Naming::Unknown;
            };
            let Some(intent) = parse_intent(record.as_str()) else {
                return Naming::Unknown;
            };
            let mut found_at: Option<usize> = None;
            for (at, named) in intent.ids.iter().enumerate() {
                if named == id {
                    found_at = Some(at);
                    break;
                }
            }
            let Some(position) = found_at else { continue };
            if extension == Some(DONE_EXTENSION) {
                return match intent.commits.get(position) {
                    Some(commit) => Naming::Landed(commit.clone()),
                    None => Naming::Unknown,
                };
            }
            open = true;
        }
        return if open { Naming::Open } else { Naming::No };
    }

    /// What:
    ///  Take the requests of a group for landing:
    /// decide each as `landing`,
    /// learn which a withdrawal took,
    /// and which could not be decided,
    ///  with what its record met.
    /// Why:
    ///   A request a withdrawal took is dropped,
    /// however many copies of it come;
    /// one that cannot be decided is not landed on a decision that was not made,
    /// and the refusal carries the write's own answer,
    /// so the line a person reads says which of the repairs the record's folder needs:
    ///  a full file system,
    ///  a permission,
    ///  a read-only mount,
    ///  a quota,
    ///  or a folder that is not there.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// for (const id of ids) { const d = decide(id, 'landing'); if (d.error) unavailable.push({ id, why: refuse(id, d.error) }); else if (d.lost === 'withdrawn') dropped.push(id); }
    /// ```
    pub fn begin_group(
        &self,
        ids: &[String],
    ) -> GroupAdmission {
        let mut admission: GroupAdmission = GroupAdmission::default();
        for id in ids {
            if !is_plain(id.as_str()) {
                continue;
            }
            match self.decide(id.as_str(), LANDING) {
                Ok(Decision::Won) => {}
                Ok(Decision::Lost(content)) if content == LANDING => {}
                Ok(Decision::Lost(content)) if withdrawal_token(content.as_str()).is_some() => {
                    admission.dropped.push(id.clone())
                }
                // What: a decision file another program left holding neither a landing nor a withdrawal, so nothing was
                //       decided and the request is not landed.
                // Why:  the line names the file, because the words it holds are no write's error and cannot say what to
                //       repair.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // unavailable.push({ id, why: `the record of the landing thread at ${path(id)} holds something else than a landing or a withdrawal` });
                // ```
                Ok(Decision::Lost(_)) => admission.unavailable.push(RefusedAdmission {
                    id: id.clone(),
                    why: format!(
                        "the record of the landing thread at {} holds neither a landing nor a withdrawal",
                        self.decision_path(id.as_str()).display()
                    ),
                    // What: no sentence for the person, because the file it names is another program's and holds no
                    //       write's answer.
                    // Why:  the client prints the words its failure code always had rather than a cause nothing answered.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // cause: undefined,
                    // ```
                    cause: None,
                }),
                // What: the write of the decision file itself failed, and `error` is the `std::io::Error` it returned.
                // Why:  this is the one place that sees the operating system's answer (rule LG2: a caught error is logged
                //       or rethrown), so the answer travels with the refusal instead of being dropped here.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // unavailable.push({ id, why: `the record of the landing thread cannot be written at ${path(id)}: ${error}, whose kind is ${error.kind}` });
                // ```
                Err(error) => {
                    let mut cause: Option<String> = None;
                    if error.raw_os_error().is_some() {
                        cause = Some(the_record_that_could_not_be_written(
                            self.directory.as_path(),
                            &error,
                        ));
                    }
                    admission.unavailable.push(RefusedAdmission {
                        id: id.clone(),
                        why: format!(
                            "the record of the landing thread cannot be written at {}: {error}, whose kind is {:?}",
                            self.decision_path(id.as_str()).display(),
                            error.kind()
                        ),
                        // What: the sentence this request's client prints, and nothing when the write met no answer of the
                        //       operating system's own.
                        // Why:  only the operating system's own answer can name the folder's repair, and a refusal that met
                        //       another kind of failure keeps the words its code always had (issue 6289).
                        //
                        // In TS you'd write (pseudocode):
                        // ```ts
                        // cause: error.raw_os_error() === undefined ? undefined : theRecordThatCouldNotBeWritten(self.directory, error),
                        // ```
                        cause,
                    });
                }
            }
        }
        return admission;
    }

    /// The group is landed (or given up):
    /// its requests are the landing thread's no more,
    /// and each is in the journal if it landed.
    ///  A tombstone of a withdrawal stays.
    pub fn end_group(
        &self,
        ids: &[String],
    ) {
        self.prune_withdrawals();
        for id in ids {
            if !is_plain(id.as_str()) {
                continue;
            }
            if matches!(record_text(self.decision_path(id.as_str()).as_path()), Some(content) if content == LANDING)
            {
                let _removed = std::fs::remove_file(self.decision_path(id.as_str()));
            }
        }
    }

    /// Whether the request of this identity is in the group the landing thread is landing.
    pub fn is_in_flight(
        &self,
        id: &str,
    ) -> bool {
        return is_plain(id)
            && matches!(record_text(self.decision_path(id).as_path()), Some(content) if content == LANDING);
    }

    /// What:
    ///  Forget the oldest confirmed withdrawals once more than `WITHDRAWALS_RETAINED` are remembered.
    /// Why:
    ///   Only the landing thread calls this (from `end_group`),
    /// so there is one pruner and no two work from the same listing.
    /// A decision is removed only while it still carries the token of the confirmation being removed,
    /// and before that confirmation:
    /// a decision that replaced it has another token and stays,
    /// and a confirmation left standing without its decision
    ///  (a pause between the two removals) confirms nothing of any later decision,
    /// which has a token of its own.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// for (const [id, token] of oldestConfirmations(surplus)) { if (read(decision(id)) === `withdrawn:${token}`) rm(decision(id)); rm(confirmation(id, token)); }
    /// ```
    fn prune_withdrawals(&self) {
        let Ok(entries) = std::fs::read_dir(self.directory.as_path()) else {
            return;
        };
        let mut remembered: Vec<(SystemTime, PathBuf)> = entries
            .flatten()
            .filter(is_confirmation)
            .filter_map(modified_and_path)
            .collect();
        if remembered.len() <= WITHDRAWALS_RETAINED {
            return;
        }
        remembered.sort();
        let surplus: usize = remembered.len() - WITHDRAWALS_RETAINED;
        #[cfg(test)]
        AFTER_THE_LISTING.with(|hook| {
            if let Some(pause) = hook.borrow().as_ref() {
                pause();
            }
        });
        for (_, confirmation) in remembered.into_iter().take(surplus) {
            let Some(name) = confirmation.file_stem().and_then(std::ffi::OsStr::to_str) else {
                continue;
            };
            let Some((id, token)) = name.split_once('.') else {
                continue;
            };
            let decision: PathBuf = self.decision_path(id);
            let names_this_token: bool = match record_text(decision.as_path()) {
                Some(content) => withdrawal_token(content.as_str()) == Some(token),
                None => false,
            };
            if names_this_token {
                let _forgotten = std::fs::remove_file(decision);
            }
            let _also = std::fs::remove_file(confirmation);
        }
    }
}

#[cfg(test)]
thread_local! {
    /// A control may stop the retention on this thread between its listing and its removals,
    /// where another decision can replace one.
    pub(crate) static AFTER_THE_LISTING: RefCell<Option<Box<dyn Fn()>>> = const { RefCell::new(None) };
    /// A control may stop a withdrawal on this thread between the moment it wins the decision and the moment it asks the journal again,
    ///  which is where the reviews found the window.
    pub(crate) static AFTER_THE_DECISION_IS_WON: RefCell<Option<Box<dyn Fn()>>> = const { RefCell::new(None) };
}

/// The record's controls stay out of the release executable.
#[cfg(test)]
#[path = "service_busy_tests.rs"]
mod tests;

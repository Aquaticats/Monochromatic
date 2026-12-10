//! What:
//!  The attempts and the wait of an acquisition of `index.lock`:
//! placement tried again after each wake,
//! a dead service's lock reclaimed at once,
//! a holder proven alive and an owner nothing proves alive both waited for on the watch until the ceiling,
//! a lock that already outlasted one commit's wait refused at once to the commits queued behind it,
//! polled for where no watch can be set,
//! a dead holder reported at once,
//! and the notices that name the holder.
//! Why:
//!  The wait blocks on an inotify watch set before the first attempt,
//! so a release between an attempt and the wait is not missed;
//! the only timer is the repetition of the holder's line,
//! and a poll where no watch can be set.
//! The module is split from `service_index_lock.rs`,
//! which holds the acquisition's entry points and the lock itself.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! await waitAndPlace(platform, placing, watch, announce, holder)
//! ```
//!
//! The look at the held lock and the words it answers with are declared in
//! `service_index_holder_look.rs`,
//! and this file serves them.
//! The span one wait blocks for is chosen in `service_index_next_wake.rs`.
//! That file exists because the one walk a look makes put this file over the limit,
//! which is the repository linter's `rust/max-lines` of 300 code lines.

use crate::waits_logs_names_and_checksums_used_everywhere::what_a_wait_for_the_index_lock_found_and_where_its_time_went::service_index_found::{
    WaitNotes,
    describe_lock,
};
/// What one look at the held lock proved,
/// the words it answered with,
/// and the one look that reads Git's evidence about the holder.
use crate::waiting_your_turn_to_change_git_files::holding_the_index_lock_for_the_commit_service::service_index_holder_look::{
    COMMIT_NOT_MADE,
    Looked,
    Proved,
    earlier_commit_line,
    look_at_holder,
};
use crate::waiting_your_turn_to_change_git_files::holding_the_index_lock_for_the_commit_service::service_index_next_wake::until_next_wake;
use crate::waiting_your_turn_to_change_git_files::holding_the_index_lock_for_the_commit_service::putting_the_marked_file_in_place_as_the_lock::{
    Placed,
    Platform,
    log_placement_failure,
    place_lock,
};
use crate::waiting_your_turn_to_change_git_files::holding_the_index_lock_for_the_commit_service::removing_a_stale_index_lock::{
    Reclaimed,
    reclaim,
};
use crate::waiting_your_turn_to_change_git_files::holding_the_index_lock_for_the_commit_service::removing_a_stale_index_lock::{
    foreign_words,
    stale_lock_words,
    unjudged_words,
};
use crate::waiting_your_turn_to_change_git_files::holding_the_index_lock_for_the_commit_service::service_index_refused_lock::{
    forget,
    recall,
    remember,
};
use crate::waiting_your_turn_to_change_git_files::holding_the_index_lock_for_the_commit_service::staging_files_of_the_lock::refresh_age;
use crate::waiting_your_turn_to_change_git_files::holding_the_index_lock_for_the_commit_service::service_index_unheld_removal::{
    Unheld,
    remove_if_unheld,
    told_words,
};
use crate::waiting_your_turn_to_change_git_files::holding_the_index_lock_for_the_commit_service::watching_the_lock_folder::Watch;
use crate::waiting_your_turn_to_change_git_files::holding_the_index_lock_for_the_commit_service::the_names_of_the_index_lock::{
    Announce,
    Announcer,
    LockFailure,
    notice_every,
    storage_failure,
};
/// The holders one walk of the process table reported,
///  which this file keeps for the look that follows the removal.
use monochromatic_starting_and_watching_programs::which_programs_are_running_and_since_when::holder_scan_evidence::HolderEvidence;
/// The walk of the process table one look makes,
///  with the answers it gave.
use crate::waiting_your_turn_to_change_git_files::gathering_the_evidence_about_a_foreign_index_lock::index_lock_evidence::HoldersWalk;
/// The sentences a wait's ceiling and an unproven removal are reported in.
use crate::waiting_your_turn_to_change_git_files::holding_the_index_lock_for_the_commit_service::index_lock_evidence_words::{
    ceiling_line,
    unproven_removal_advice,
};
use crate::waits_logs_names_and_checksums_used_everywhere::the_checked_message_values_and_the_commands_a_failure_gives::service_protocol_messages_and_name_checks::FailureCode;
use std::path::Path;
use std::time::{
    Duration,
    Instant,
};

/// What one acquisition places and waits for.
#[derive(Clone, Copy)]
pub(crate) struct Placing<'a> {
    pub(crate) staged: &'a Path,
    pub(crate) held: &'a std::fs::File,
    /// The text of the marker,
    /// which the lock is given when it must be created before it can be written.
    pub(crate) marker: &'a str,
    pub(crate) lock: &'a Path,
    pub(crate) lock_name: &'a std::ffi::OsStr,
    pub(crate) index: &'a Path,
    /// How long a holder is waited for.
    pub(crate) ceiling: Duration,
}

/// The attempts and the wait of `acquire`,
/// with the staging file already written.
pub(crate) fn wait_and_place(
    platform: &Platform,
    placing: &Placing,
    watch: &mut Option<Watch>,
    announce: &dyn Announcer,
    notes: &mut WaitNotes,
) -> Result<Placed, LockFailure> {
    let Placing {
        staged,
        held,
        marker,
        lock,
        lock_name,
        index,
        ceiling,
    } = *placing;
    let directory: &Path = lock.parent().unwrap_or(Path::new("."));
    let began: Instant = Instant::now();
    let mut first: bool = true;
    let mut proof: Proved = Proved::Nothing;
    let mut last_notice: Instant = began;
    // How long earlier commits waited for this very lock, when it already outlasted a wait.
    let mut already_waited: Option<Duration> = None;
    loop {
        // What: the walk of every readable process that this look's removal makes, with the identity it looked for.
        // Why: the line that names the holder is written from that walk, so one look walks the account's process table once;
        //  and the identity travels with it, so a look at a lock another program replaced is walked again rather than answered for.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const holdersWalked: { current: HoldersWalk | undefined } = { current: undefined };
        // ```
        let holders_walked: std::cell::RefCell<Option<HoldersWalk>> = std::cell::RefCell::new(None);
        // What: the platform's scan, keeping its answer in `holders_walked` for the reading that follows.
        // Why: the removal decides on the answer it gets, and the holder's line then reads that same answer instead of walking again.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const keepingTheWalk = (lockPath, device, inode) => { const evidence = platform.scan(lockPath, device, inode); holdersWalked.current = { device, inode, evidence }; return evidence; };
        // ```
        let keeping_the_walk = |lock_path: &Path, device: u64, inode: u64| -> HolderEvidence {
            let evidence: HolderEvidence = (platform.scan)(lock_path, device, inode);
            *holders_walked.borrow_mut() = Some(HoldersWalk {
                device,
                inode,
                evidence: evidence.clone(),
            });
            return evidence;
        };
        // What the reclaim of this round found: a stale lock another reclaimer holds (looked at again at the poll pace, because
        //  the end of a hold leaves no event in the directory), and a stale lock that is not removed here (told to the person).
        let mut busy: bool = false;
        let mut left_stale: Option<(String, &str)> = None;
        // The hold begins at the placement, not at the staging that may have been long ago.
        refresh_age(held);
        match place_lock(platform, staged, marker, lock) {
            Ok(placed) => {
                forget();
                return Ok(placed);
            }
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {
                // A lock with the service's marker whose holder is gone is a dead instance's: it is removed, and the
                //  attempt is made again at once; so is a lock that was replaced while it was judged. A live holder of any
                //  release is waited for like a foreign one, and so is a stale lock another reclaimer is removing (the watch
                //  wakes when it is gone, and the notice timer looks again if that reclaimer died). A lock that cannot be
                //  removed ends the wait: more waiting would not change that.
                match reclaim(platform, lock) {
                    Reclaimed::Removed | Reclaimed::Changed => continue,
                    Reclaimed::Stuck => {
                        return Err(LockFailure {
                            code: FailureCode::Unavailable,
                        });
                    }
                    Reclaimed::Busy => busy = true,
                    Reclaimed::Unguarded(marked) => {
                        left_stale =
                            Some((stale_lock_words(lock, &marked), "A service that is gone"))
                    }
                    Reclaimed::Foreign {
                        file,
                        marked,
                    } => {
                        left_stale = Some((
                            foreign_words(file.as_path(), &marked),
                            "A service on another machine",
                        ))
                    }
                    Reclaimed::Unjudged {
                        file,
                        marked,
                    } => {
                        left_stale = Some((
                            unjudged_words(file.as_path(), marked.as_ref()),
                            "A reclaimer that cannot be judged",
                        ))
                    }
                    Reclaimed::Kept => {
                        // A lock that nothing holds and no Git lock PID file stands behind is removed (owner, 2026-11-07, "Service removes it"):
                        //  the check is made at the first look and at each repeat of the notice, as the evidence is, not at every wake.
                        if first || last_notice.elapsed() >= notice_every() {
                            match remove_if_unheld(platform, index, &keeping_the_walk) {
                                Unheld::Removed(removed) => {
                                    announce.announce(Announce::Waiting(told_words(&removed)));
                                    continue;
                                }
                                Unheld::Changed => continue,
                                Unheld::Kept => {}
                            }
                        }
                    }
                }
            }
            Err(error) => {
                log_placement_failure(lock, &error);
                return Err(LockFailure {
                    code: storage_failure(&error),
                });
            }
        }
        // What the placement found held is written down now, after the fast path has been left: the first look with the
        //  processes that have the lock open, every later look without that scan.
        notes.looks += 1;
        // A lock that is the very file an earlier commit already waited a whole ceiling for is not waited for again: the commits queued
        //  behind one blocked landing would otherwise each wait their own ceiling, one after another, for the same file.
        let earlier: Option<Duration> = if notes.looks == 1 { recall(lock) } else { None };
        if earlier.is_some() {
            already_waited = earlier;
        }
        let waited: Duration = began.elapsed();
        // A wake for something else in the directory repeats nothing: the line comes at the first look and then every interval.
        let due: bool = first || last_notice.elapsed() >= notice_every();
        // The evidence is read at the first look and at each repeat of the line, not at every wake or poll.
        let at_ceiling: bool = already_waited.is_some() || waited >= ceiling;
        let mut looked: Looked = if due || at_ceiling {
            look_at_holder(
                platform.scan,
                holders_walked.borrow().as_ref(),
                index,
                lock,
                waited,
                first,
                ceiling,
            )
        } else {
            Looked {
                blocker: String::new(),
                proved: proof,
                line: None,
                who: None,
                open: None,
                way_out: None,
            }
        };
        if let Some((words, who)) = left_stale {
            // The notice is the person's way to the lock; the holder is named from the marker, not from a process scan.
            looked.line = Some(words);
            looked.who = Some(String::from(who));
        }
        proof = looked.proved;
        let mut seen: String = describe_lock(lock);
        if let Some(text) = looked.open {
            seen.push(' ');
            seen.push_str(text.as_str());
        }
        if notes.found.is_none() {
            notes.found = Some(seen.clone());
        }
        notes.last = Some(seen);
        if looked.who.is_some() {
            notes.holder.clone_from(&looked.who);
        }
        if due {
            if let Some(text) = looked.line {
                announce.announce(Announce::Waiting(text));
            }
            first = false;
            last_notice = Instant::now();
        }
        // A holder proven alive and an owner nothing proves alive are both waited for until the ceiling, because a number
        //  the lock's PID file holds that this process table does not have may be a live Git's of another PID namespace
        //  (cross-vendor review of 2026-11-09, finding 2; owner, 2026-11-03: "nothing should ever wait forever or
        //  indefinitely"); then the wait ends, naming the blocker, and the batch is withdrawn by the caller.
        if at_ceiling && proof != Proved::Gone {
            let held_against_commits: Duration = waited + already_waited.unwrap_or(Duration::ZERO);
            remember(lock, held_against_commits);
            announce.announce(Announce::Waiting(ceiling_line(
                lock,
                looked.blocker.as_str(),
                held_against_commits.as_secs(),
                COMMIT_NOT_MADE,
            )));
            if let Some(earlier_wait) = already_waited {
                announce.announce(Announce::Waiting(earlier_commit_line(
                    earlier_wait.as_secs(),
                )));
            }
            if let Some(way_out) = looked.way_out {
                announce.announce(Announce::Waiting(way_out));
            }
            if proof == Proved::Nothing {
                announce.announce(Announce::Waiting(unproven_removal_advice(lock)));
            }
            announce.announce(Announce::Holder(match looked.who {
                Some(who) => who,
                None => String::from("Another program"),
            }));
            return Err(LockFailure {
                code: FailureCode::IndexInUse,
            });
        }
        // A claim on the stale lock ends without an event on the lock's name, so the wait looks again at the poll pace while
        //  one is held, and says so for the landing's log and for the controls.
        let watched: bool = !busy;
        let next_wake: Duration = until_next_wake(
            notice_every().saturating_sub(last_notice.elapsed()),
            ceiling.saturating_sub(waited),
            watched,
        );
        if !watched {
            notes.polled = true;
        }
        match watch.as_ref() {
            Some(active) => {
                if !active.wait(next_wake, lock_name) {
                    // The watch ended with its directory or by the directory being moved: the ended watch is dropped first, because a
                    //  new one may need the descriptor and the quota it holds, then the lock is looked at again with a new watch set.
                    drop(watch.take());
                    *watch = (platform.watch)(directory);
                }
            }
            // No watch could be set (the limit is reached, or the file system gives none): the lock is looked at again after a
            //  poll pause, and a watch is tried again each time.
            None => {
                std::thread::sleep(until_next_wake(
                    notice_every().saturating_sub(last_notice.elapsed()),
                    ceiling.saturating_sub(waited),
                    false,
                ));
                *watch = (platform.watch)(directory);
            }
        }
    }
}

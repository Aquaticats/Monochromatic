//! What:
//!  What one add does with the snapshots the commit service made ahead of it:
//! prove the newest candidate equal to the
//!  source's index,
//! claim it by one rename into the stage name,
//! wait for one when there is none,
//! and hand the service what it
//!  proved stale or keeps no longer.
//! Why:
//!  One `BTRFS_IOC_SNAP_CREATE_V2` forces a btrfs transaction commit of the whole filesystem on the thread that calls
//!  it,
//! which took 5,413.0 ms at the median on this volume
//! (`doc/planning/git-policy-cli-btrfs-transaction-waits.md`,
//! "A worktree add"),
//! so the copy an add uses is usually one the commit
//!  service made before the add arrived,
//! and the add's own cost is a walk of it against the source's index and one rename.
//! A copy may not be trusted
//!  because it is there:
//! the files the new worktree receives must equal the source's index,
//! and a copy that fell behind
//!  it would give a worktree whose tracked files carry an older state beside freshly recorded stat data,
//! which Git
//!  would then report as clean.
//! The walk is the same one the index step makes over a copy the add took itself,
//! so a copy
//!  proven before it was claimed is never walked twice.
//! The names,
//! the work items and the service seam this file uses are in `worktree_snapshot_ahead.rs`,
//! and the answers that need no pool entry and no service,
//! such as what the wait came to,
//! are beside this file in `worktree_snapshot_ahead_claim_facts.rs`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const look = lookForASnapshotAhead({ source, plan, stage, environment, service });
//! // 'claimed' with the proof, 'none' (take one here), or 'timedOut' with the words for the person
//! ```

use crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::debug;
use crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits::waiting_notice_after;
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_entries::rename_at;
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_identity::ObjectId;
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_open::open_root;
use crate::waits_logs_names_and_checksums_used_everywhere::recording_where_worktree_add_spent_its_time::add_timing_steps::{
    begin_step,
    end_step,
    note as note_timing,
};
use crate::running_the_real_git_program::deciding_whether_one_worktree_is_clean_enough_to_copy_from::worktree_clean_content_attribute_sources::ConversionEnvironment;
use crate::running_the_real_git_program::the_repository_locations_and_worktree_command_plans_of_one_command::worktree_command_facts::AddPlan;
use crate::extra_working_folders_for_one_project::the_pool_of_copies_made_ahead_and_handing_the_stale_ones_over::worktree_snapshot_ahead::{
    AheadLook,
    pool_folder,
};
use crate::extra_working_folders_for_one_project::naming_a_copy_made_ahead_and_asking_the_service_for_one::worktree_snapshot_ahead_asks::AheadService;
use crate::extra_working_folders_for_one_project::taking_a_copy_the_service_made_ahead_and_making_one::worktree_snapshot_ahead_claim_facts::identity_of_name;
/// Import the plain facts the claim and its wait are written from.
use crate::extra_working_folders_for_one_project::taking_a_copy_the_service_made_ahead_and_making_one::worktree_snapshot_ahead_claim_facts::{
    Waited,
    given_up,
    in_words,
    is_a_directory,
};
use crate::extra_working_folders_for_one_project::naming_a_copy_made_ahead_and_asking_the_service_for_one::worktree_snapshot_ahead_names::{
    AHEAD_KEPT,
    kept_in,
};
use crate::extra_working_folders_for_one_project::naming_a_copy_made_ahead_and_asking_the_service_for_one::worktree_snapshot_ahead_names::{
    POLL,
    ahead_key,
    candidates,
    made_at,
    over_kept,
};
use crate::extra_working_folders_for_one_project::filling_one_worktree_from_the_whole_source_and_reading_the_worktrees_already_there::worktree_snapshot_index_step::{
    Proof,
    prove_the_copy,
};
use crate::extra_working_folders_for_one_project::filling_one_worktree_from_the_whole_source_and_reading_the_worktrees_already_there::worktree_snapshot_source::SnapshotSource;
use std::ffi::{
    OsStr,
    OsString,
};
use std::fs::File;
use std::io::Write;
use std::path::{
    Path,
    PathBuf,
};
use std::time::{
    Duration,
    Instant,
    SystemTime,
};

/// Tag used for diagnostics from this module.
const TAG: &str = "worktreeSnapshotAheadClaim";

/// What:
///  Claim the newest snapshot ahead whose files equal the source's index,
/// by renaming it into the stage name.
/// Why:
///   The proof runs first,
/// because an unproven snapshot must never reach the stage:
/// the add would install the
///  source's index over that snapshot's files and Git would report the difference as clean.
/// The rename is what makes one
///  claim out of racing adds:
/// the loser finds the name gone and tries the next candidate,
/// and the winner's stage
///  name holds the object this process proved.
/// Every candidate the proof refused is answered so the caller hands it to
///  the service.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const claim = (source, stage, environment, folder, key) => { for (const name of candidates(folder, key)) { if (!isADirectory(folder, name)) continue; if (!prove(source, join(folderPath, name))) { stale.push(name); continue; } if (rename(folder, name, folder, stageName)) return proof; } };
/// ```
fn claim_the_newest_proven(
    source: &SnapshotSource,
    stage: &Path,
    environment: &ConversionEnvironment,
    folder: &File,
    folder_path: &Path,
    key: &str,
    stale: &mut Vec<OsString>,
    stages: &File,
) -> Option<(Proof, u128)> {
    let stage_name: &OsStr = stage.file_name()?;
    for name in candidates(folder, key) {
        // The millisecond in the name is the instant the copy was made, and the ignored state of the new worktree is
        //  that instant's; the caller names every ignored entry the source wrote after it.
        let Some(copied_at_millis) = made_at(name.as_os_str()) else {
            continue;
        };
        if !is_a_directory(folder, name.as_os_str()) {
            continue;
        }
        let entry: PathBuf = folder_path.join(&name);
        let proving: bool = begin_step("snapshotAheadProof");
        let proven: Result<Proof, String> = prove_the_copy(source, entry.as_path(), environment);
        end_step(proving);
        match proven {
            Err(refusal) => {
                debug(TAG, format!("{} does not equal the source's index ({refusal}), so it goes to the service and the next name is tried", entry.display()).as_str());
                // The wait looks again every `POLL`, so one name is proven stale once per pass: it is handed over once.
                if !stale.contains(&name) {
                    stale.push(name);
                }
            }
            // The pool is inside the Git directory and the stage is beside the destination, so the claim is one rename across two
            //  folders of one filesystem.
            Ok(proof) => {
                match rename_at(folder, name.as_os_str(), stages, stage_name, false) {
                    Ok(()) => {
                        debug(
                            TAG,
                            format!(
                                "{} was claimed as {} after proving it equal to the source's index",
                                entry.display(),
                                stage.display()
                            )
                            .as_str(),
                        );
                        return Some((proof, copied_at_millis));
                    }
                    // Another add claimed it between the proof and the rename; the next candidate is this add's chance.
                    Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {
                        debug(
                            TAG,
                            format!("{} was claimed by another add ({error})", entry.display())
                                .as_str(),
                        );
                    }
                    Err(error) => {
                        debug(TAG, format!("{} proved equal to the source's index and cannot be claimed ({error})", entry.display()).as_str());
                        return None;
                    }
                }
            }
        }
    }
    return None;
}

/// What:
///  Claim whatever a warm pool offers this add right now,
/// answering the names it proved stale.
/// Why:
///   This is the whole saving when the service is ahead:
/// one listing,
/// one proof and one rename,
/// and no btrfs
///  commit on the person's thread.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const claimNow = (source, stage, environment, stale) => claimed ?? undefined;
/// ```
fn claim_now(
    source: &SnapshotSource,
    stage: &Path,
    environment: &ConversionEnvironment,
    stale: &mut Vec<OsString>,
) -> Option<(ObjectId, Proof, u128)> {
    let folder_path: PathBuf = pool_folder(source.git_dir.as_path());
    let folder: File = open_root(folder_path.as_path()).ok()?;
    let stages: File = open_root(stage.parent()?).ok()?;
    let key: String = ahead_key(source.root.as_path());
    let (proof, copied_at_millis): (Proof, u128) = claim_the_newest_proven(
        source,
        stage,
        environment,
        &folder,
        folder_path.as_path(),
        key.as_str(),
        stale,
        &stages,
    )?;
    let made: ObjectId = identity_of_name(stage)?;
    return Some((made, proof, copied_at_millis));
}

/// What:
///  Hand the names this add settled to the service,
/// and forget them,
/// so no name is handed over twice.
/// Why:
///   The wait looks again and again,
/// so one name is settled once per pass,
/// and every hand-over is a wake and a
///  record;
/// `handed` is what this add already said.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const handOver = (service, stale) => { if (stale.length === 0) return; service.handOver(stale); stale.length = 0; };
/// ```
fn hand_over(
    service: &AheadService<'_>,
    stale: &mut Vec<OsString>,
    handed: &mut Vec<OsString>,
) {
    let mut unsaid: Vec<OsString> = Vec::with_capacity(stale.len());
    for name in stale.iter() {
        if !handed.contains(name) {
            unsaid.push(name.clone());
        }
    }
    *stale = unsaid;
    if stale.is_empty() {
        return;
    }
    let _told = (service.hand_over)(stale.as_slice());
    handed.extend_from_slice(stale.as_slice());
    stale.clear();
}

/// What:
///  Wait,
/// bounded,
/// for a snapshot ahead this add can claim.
/// Why:
///   The service takes the btrfs commit on its own thread,
/// so the add waits for an answer instead of for the kernel,
/// and
///  the ceiling is what keeps that wait finite when the service is busy or stopped.
/// A wait longer than
///  `waiting_notice_after` says on standard error what it waits for and until when,
/// so a person who sees a
///  slow add learns which step it is on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// while (Date.now() < deadline) { const claim = claimNow(); if (claim) return claimed(claim); if (givenUp()) return givenUp; await sleep(POLL); } return ceiling;
/// ```
fn wait_for_one(
    source: &SnapshotSource,
    stage: &Path,
    environment: &ConversionEnvironment,
    stale: &mut Vec<OsString>,
    asked: Option<&str>,
    ceiling: Duration,
) -> Waited {
    let began: Instant = Instant::now();
    let notice_after: Duration = waiting_notice_after();
    let work: PathBuf = crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::work_directory(source.git_dir.as_path());
    let mut noticed: bool = false;
    loop {
        if let Some((made, proof, copied_at_millis)) = claim_now(source, stage, environment, stale)
        {
            return Waited::Claimed(made, proof, copied_at_millis);
        }
        if given_up(work.as_path(), asked) {
            return Waited::GivenUp;
        }
        let spent: Duration = began.elapsed();
        let left: Duration = ceiling.saturating_sub(spent);
        if left.is_zero() {
            return Waited::Ceiling;
        }
        if !noticed && spent >= notice_after {
            noticed = true;
            // A closed standard error leaves nowhere to print; the timing record below still says how the wait ended.
            let _told = writeln!(
                std::io::stderr(),
                "monochromatic-git-policy-cli: still waiting for the commit service to make a snapshot ahead for this add ({} s so far, at most {}, after which Git's own checkout makes the worktree)",
                spent.as_secs(),
                in_words(ceiling)
            );
        }
        std::thread::sleep(POLL.min(left));
    }
}

/// What:
///  Hand the service everything this add proved stale and everything it keeps no longer,
/// and forget the names it handed it.
/// Why:
///   The sweep is what keeps a repository whose adds stopped from pinning the source's blocks,
/// and an
///  add that claims a copy returns before the waiting path,
/// so a sweep that ran only after a wait would never run in a
///  repository whose pool answers every add.
/// It travels with the names the proof refused,
/// so one wake says everything this
///  add wants gone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const handOverWhatLeaves = (pool, source, service, stale, handed) => { for (const name of overKept(keptIn(pool, source.root), now)) if (!stale.includes(name)) stale.push(name); handOver(service, stale, handed); };
/// ```
fn hand_over_what_leaves(
    pool: &Path,
    source: &SnapshotSource,
    service: &AheadService<'_>,
    stale: &mut Vec<OsString>,
    handed: &mut Vec<OsString>,
) {
    let now: u128 = SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis();
    for name in over_kept(kept_in(pool, source.root.as_path()).as_slice(), now) {
        // A name the proof already refused is handed over once.
        if !stale.contains(&name) {
            stale.push(name);
        }
    }
    hand_over(service, stale, handed);
}

/// What:
///  Look for a snapshot the wrapper made ahead of this add,
/// ask the service for one when there is none,
/// wait for it no longer than the ceiling,
/// and hand the service everything this add proved stale and keeps no longer.
/// Why:
///   The add's own snapshot forces a commit on the person's thread,
/// so it is taken only when nothing came;
/// a
///  ceiling that passed ends the snapshot rung with the reason,
/// and the caller makes the worktree the way Git does and tells
///  the person why.
/// The request goes out after the names this add wants deleted,
/// and the wait is for work this add asked
///  for and never for whatever a busy service happened to be doing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const look = ({ source, stage, environment, service }) => { if (source.dirty) return none; const warm = claimNow(); handOverWhatLeaves(); if (warm) { ask(); return claimed(warm); } if (ask() is err) return none; const waited = waitForOne(); handOverWhatLeaves(); return waited ? claimed(waited) : timedOut; };
/// ```
pub fn look_for_a_snapshot_ahead(
    source: &SnapshotSource,
    plan: &AddPlan,
    stage: &Path,
    environment: &ConversionEnvironment,
    service: &AheadService<'_>,
) -> AheadLook {
    // A source with uncommitted changes carries its own index, which is one instant with its files, so its snapshot has to be
    //  taken on this add's own path: nothing proves a copy of an earlier instant equal to what the add must carry.
    if source.dirty.is_some() {
        note_timing("snapshotAhead", "not-for-a-source-with-changes");
        return AheadLook::None;
    }
    let pool: PathBuf = pool_folder(source.git_dir.as_path());
    let mut stale: Vec<OsString> = Vec::new();
    let mut handed: Vec<OsString> = Vec::new();
    let warm: Option<(ObjectId, Proof, u128)> = claim_now(source, stage, environment, &mut stale);
    // Whatever this add proved stale, and whatever it keeps no longer, goes to the service before it asks for a copy of
    //  its own: a request the service takes while the copies that should leave are still unqueued is a request it can only
    //  answer with a pool that is full of them.
    hand_over_what_leaves(pool.as_path(), source, service, &mut stale, &mut handed);
    if let Some((made, proof, copied_at_millis)) = warm {
        note_timing("snapshotAhead", "claimed");
        // The add after this one needs one, and the wake that carries that request is the one that says what goes.
        let _asked = (service.ask)();
        return AheadLook::Claimed {
            made,
            proof,
            copied_at_millis,
        };
    }
    let asked: Option<String> = match (service.ask)() {
        Ok(answered) => answered,
        Err(reason) => {
            debug(
                TAG,
                format!(
                    "{}: no snapshot ahead was asked for ({reason}), so this add takes its own",
                    plan.destination.display()
                )
                .as_str(),
            );
            note_timing("snapshotAhead", "no-service");
            return AheadLook::None;
        }
    };
    let waiting: bool = begin_step("snapshotAheadWait");
    let waited: Waited = wait_for_one(
        source,
        stage,
        environment,
        &mut stale,
        asked.as_deref(),
        service.ceiling,
    );
    end_step(waiting);
    // What this add proved stale while it waited, and what it keeps no longer, goes to the service in its own time.
    hand_over_what_leaves(pool.as_path(), source, service, &mut stale, &mut handed);
    if matches!(waited, Waited::GivenUp) {
        // Nothing more is asked for: the service answered this source once, with a condition nothing of the add's changes.
        note_timing("snapshotAhead", "given-up");
        debug(TAG, format!("{}: the commit service gave this add's request for a snapshot ahead up, so this add takes its own", plan.destination.display()).as_str());
        return AheadLook::None;
    }
    // The add after this one needs a copy of its own, so one is asked for while the pool holds fewer than an add keeps.
    //  This is what makes a repository's pool stand ahead of its adds rather than answer them one at a time.
    if kept_in(pool.as_path(), source.root.as_path()).len() < AHEAD_KEPT {
        let _asked = (service.ask)();
    }
    return match waited {
        Waited::Claimed(made, proof, copied_at_millis) => {
            note_timing("snapshotAhead", "waited");
            AheadLook::Claimed {
                made,
                proof,
                copied_at_millis,
            }
        }
        // A request the service gave up on answered above,
        // with its own timing note;
        // the compiler cannot see that,
        // so this
        //  arm carries the ceiling's answer for both.
        Waited::GivenUp | Waited::Ceiling => {
            note_timing("snapshotAhead", "timed-out");
            AheadLook::TimedOut(format!(
                "no snapshot the wrapper makes ahead of an add came within {}, and nothing here waits on one indefinitely",
                in_words(service.ceiling)
            ))
        }
    };
}

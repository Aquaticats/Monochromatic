//! What:
//!  The housekeeping one round of the drain may start,
//! the upkeep it runs on the items it holds,
//! and what it leaves for a later round.
//! Why:
//!  A round spends a bounded slice on housekeeping and the person's pushes come first
//! (`housekeeping_of_one_round.rs`),
//! so the three steps that ask,
//! run and defer that housekeeping stand together,
//!  apart from the drain that orders the kinds of work
//! (`service_work_drain_pending_claims.rs`).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const slice = HousekeepingOfOneRound.startingNow(bound);
//! held = await upkeepAwaiting(held, workDir, handlers, upkeep, slice, started, leftBehind);
//! await leaveForALaterRound(held, gitDir, workDir, leftBehind, slice);
//! ```

use crate::the_background_commit_helper::landing_commits::housekeeping_of_one_round::HousekeepingOfOneRound;
use crate::the_background_commit_helper::after_commit_work_of_the_service::service_claim_renewal::HeldClaims;
use crate::the_background_commit_helper::after_commit_work_of_the_service::service_work_handlers_and_verdicts::WorkHandlers;
use crate::the_background_commit_helper::after_commit_work_of_the_service::service_work_storage_claims_awaited::{
    settle_all_awaiting,
    still_held_awaiting,
};
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_kinds_and_their_names::Verdict;
use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::Claimed;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_kinds_and_their_names::WorkKind;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_state_directories_and_claim_names::{
    CLAIMED,
    DONE,
    PENDING,
    entries_oldest_first,
};
use std::path::{
    Path,
    PathBuf,
};
use std::time::{
    Duration,
    Instant,
};
use std::collections::BTreeMap;
use std::sync::Mutex;
use std::sync::OnceLock;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_log_entry::log;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_log_entry::warn;

/// What:
///  The identity of a claimed item,
/// for the one line that names the housekeeping a round left for a later one.
/// Why:
///  A named function keeps the line that builds the list to the words that describe it,
/// and the drain reads it once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const idOf = (item: Claimed) => item.id;
/// ```
fn id_of_claimed(item: &Claimed) -> String {
    return item.id.clone();
}

/// What:
///  Whether this round may start the housekeeping item it is holding:
/// its slice still has room,
/// or no housekeeping of this round has started yet.
/// Why:
///   The bound is about how much housekeeping a round starts,
/// so the first item of a round always starts.
/// A round that could spend its whole slice on the listing,
/// the settling of the claims it refused and the steps of the kinds before this one would otherwise leave every item for a
///  later round that would spend its slice the same way,
/// so a repository's trash would be left to a round that never comes and the loop of later rounds would spin.
pub(super) fn may_start_housekeeping(
    slice: &HousekeepingOfOneRound,
    started: &mut bool,
) -> bool {
    if *started && slice.spent() {
        return false;
    }
    *started = true;
    return true;
}

/// What:
///  The last run of each housekeeping kind in each work directory,
///  in memory only.
/// Why:
///  The bound of a round cannot cut an item that has begun,
/// so what may begin keeps the bound:
/// an item whose last run took longer than what is left does not begin while anything waits.
///
/// Lock kept:
///  The map is read and written by drain tasks of one service process for several work directories,
///  and tests run several rounds at once;
///  the lock covers only one lookup or insert and nothing touches a disk under it.
static LAST_HOUSEKEEPING_RUN: OnceLock<Mutex<BTreeMap<(PathBuf, &'static str), Duration>>> =
    OnceLock::new();

/// Remember how long one housekeeping item of `kind` in `work_dir` took.
pub(super) fn remember_housekeeping_run(
    work_dir: &Path,
    kind: WorkKind,
    took: Duration,
) {
    let runs: &Mutex<BTreeMap<(PathBuf, &'static str), Duration>> =
        LAST_HOUSEKEEPING_RUN.get_or_init(|| return Mutex::new(BTreeMap::new()));
    match runs.lock() {
        Ok(mut held) => {
            held.insert((work_dir.to_path_buf(), kind.name()), took);
        }
        Err(poisoned) => {
            poisoned
                .into_inner()
                .insert((work_dir.to_path_buf(), kind.name()), took);
        }
    }
}

/// How long the last run of `kind` in `work_dir` took,
/// when one ran in this process.
fn last_housekeeping_run(
    work_dir: &Path,
    kind: WorkKind,
) -> Option<Duration> {
    let runs: &Mutex<BTreeMap<(PathBuf, &'static str), Duration>> =
        LAST_HOUSEKEEPING_RUN.get_or_init(|| return Mutex::new(BTreeMap::new()));
    let key = (work_dir.to_path_buf(), kind.name());
    return match runs.lock() {
        Ok(held) => held.get(&key).copied(),
        Err(poisoned) => poisoned.into_inner().get(&key).copied(),
    };
}

/// Whether a person or a program waits for a record of `work_dir` now.
fn anything_waits(work_dir: &Path) -> bool {
    for state in [PENDING, CLAIMED] {
        for (id, _) in entries_oldest_first(work_dir, state) {
            for kind in [WorkKind::Push, WorkKind::SnapshotAhead, WorkKind::Relink] {
                if id.starts_with(format!("{}-", kind.name()).as_str()) {
                    return true;
                }
            }
        }
    }
    return false;
}

/// What:
///  Whether a round may start one housekeeping item of `kind` of `work_dir` now.
/// Why:
///  The bound decides what begins and cannot cut an item already begun;
///  an item whose last run took longer than what is left does not begin while anything waits,
///  while nothing waits it may begin so housekeeping goes on.
///  The first item of a round starts whatever its slice spent,
///  unless that rule holds.
pub(super) fn may_start_housekeeping_item(
    slice: &HousekeepingOfOneRound,
    started: &mut bool,
    work_dir: &Path,
    kind: WorkKind,
) -> bool {
    if anything_waits(work_dir)
        && last_housekeeping_run(work_dir, kind).is_some_and(|took| return took > slice.remaining())
    {
        return false;
    }
    if *started && slice.spent() {
        return false;
    }
    *started = true;
    return true;
}

/// What:
///  Runs the upkeep of the items this round still holds,
/// until its slice is spent or none is left,
/// and settles each as it ends.
/// Why:
///   The person's push is the backup and the upkeep is what keeps the repository cheap to read,
/// so a round that has spent its housekeeping stops starting upkeep here and the rest waits for a later round,
///  named by `leave_housekeeping_for_a_later_round`.
/// The claims travel in and out of every storage job,
/// so the caller keeps its one owner of them;
/// no answer means a job the system refused a thread for took the set,
///  and the round is over.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// held = await upkeepAwaiting(held, workDir, handlers, upkeep, slice, started, leftBehind) // undefined ends the round
/// ```
pub(super) async fn upkeep_the_held_items_awaiting<H: WorkHandlers + Sync + ?Sized>(
    mut held: HeldClaims,
    work_dir: &Path,
    handlers: &H,
    upkeep: Vec<Claimed>,
    slice: &HousekeepingOfOneRound,
    housekeeping_has_started: &mut bool,
    left_for_a_later_round: &mut Vec<Claimed>,
    upkept: &mut Vec<PathBuf>,
) -> Option<HeldClaims> {
    let still_here: Vec<Claimed> = match still_held_awaiting(held, work_dir, upkeep).await {
        Some((back, mine)) => {
            held = back;
            mine
        }
        None => return None,
    };
    for item in still_here {
        // What: whether this repository's upkeep already ran in this round.
        // Why:  every pending maintenance item of one repository is settled done by that one run,
        // so a later wave does not run it again and no item waits for an upkeep that already happened.
        // In TS: `const alreadyUpkept = upkept.includes(item.repository);`
        if upkept.contains(&item.item.repository) {
            match settle_all_awaiting(held, work_dir, vec![item], DONE).await {
                Some(back) => held = back,
                None => return None,
            }
            continue;
        }
        // The person's push is the backup and the upkeep is what keeps the repository cheap to read, so a round that has
        //  spent its housekeeping ends here and the rest waits for a later round, named below.
        if !may_start_housekeeping_item(
            slice,
            housekeeping_has_started,
            work_dir,
            WorkKind::Maintenance,
        ) {
            left_for_a_later_round.push(item);
            continue;
        }
        upkept.push(item.item.repository.clone());
        if monochromatic_starting_and_watching_programs::watching_a_started_program_until_it_stops_making_progress::stop_of_the_service_noticed_by_its_children::is_stopping() {
            match settle_all_awaiting(held, work_dir, vec![item], PENDING).await {
                Some(back) => held = back,
                None => return None,
            }
            continue;
        }
        let upkeep_began: Instant = Instant::now();
        match handlers.maintenance_awaiting(&item.item).await {
            Verdict::Failed(reason) | Verdict::Retry(reason) => {
                warn(format!("automatic maintenance did not run: {reason}").as_str())
            }
            // Only a push answers this, and the upkeep of this kind keeps no record; the address it names is said in the
            //  journal beside the line that the upkeep ran.
            Verdict::NoRemoteAtTheAddress {
                address,
                said,
            } => warn(format!(
                "automatic maintenance ran and answered as a push whose address `{address}` holds no repository did: {said}"
            ).as_str()),
            // Only a push answers `Delivered`, and the upkeep of this kind keeps no record; what it said would be a line about
            //  work that was not a push, so it is said in the journal beside the line that the upkeep ran.
            Verdict::Delivered {
                said,
                ..
            } => log(format!(
                "automatic maintenance ran maintenance_ms={} and said: {said}",
                upkeep_began.elapsed().as_millis()
            ).as_str()),
            // Skipped while the repository is shallow: the upkeep said so once itself, and nothing ran.
            Verdict::Skipped(_) => {}
            Verdict::Done | Verdict::DoneWithNote(_) => log(format!(
                "automatic maintenance ran maintenance_ms={}",
                upkeep_began.elapsed().as_millis()
            ).as_str()),
        };
        remember_housekeeping_run(work_dir, WorkKind::Maintenance, upkeep_began.elapsed());
        let settled_state: &'static str = if monochromatic_starting_and_watching_programs::watching_a_started_program_until_it_stops_making_progress::stop_of_the_service_noticed_by_its_children::is_stopping() {
            PENDING
        } else {
            DONE
        };
        match settle_all_awaiting(held, work_dir, vec![item], settled_state).await {
            Some(back) => held = back,
            None => return None,
        }
    }
    return Some(held);
}

/// What:
///  How many names of the housekeeping left for a later round the line says.
/// Why:
///   A round with hundreds of items waiting left tens of kilobytes of names in one line on every look;
///  the count and a few names say where the trash went without growing with the queue.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const HOUSEKEEPING_NAMES_NAMED = 5;
/// ```
const HOUSEKEEPING_NAMES_NAMED: usize = 5;

/// What:
///  The items last said to be left,
///  for each Git directory and each place they were left in.
/// Why:
///  Lock kept:
///  one process can serve more than one Git directory and tests run several rounds at once,
///  so the map that remembers the last items is read and written under one short lock that covers only the map insert;
///  the line is logged outside it.
///  The same deferral is said once while nothing changed,
///  so a look that finds the same slice spent and the same items left does not repeat a line nobody needs again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LAST_HOUSEKEEPING_LEFT_LINE = new Map<string, string>();
/// ```
static LAST_HOUSEKEEPING_LEFT_LINE: OnceLock<Mutex<BTreeMap<(PathBuf, &'static str), String>>> =
    OnceLock::new();

/// What:
///  The line naming the housekeeping a round left,
///  with a count and only a few names.
/// Why:
///   A line that named every item grew with the queue;
///  the count and the first few names say the same thing in a bounded line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function leftLine(names: string[], gitDir: string, spentMs: number, boundMs: number): string { const shown = names.slice(0, 5); const rest = names.length - shown.length; return `the round leaves ${names.length} housekeeping items of ${gitDir} for a later round, because it spent ${spentMs} ms of its ${boundMs} ms on housekeeping: ${shown.join(', ')}${rest > 0 ? `, and ${rest} more` : ''}`; }
/// ```
pub(super) fn housekeeping_left_line(
    names: &[String],
    git_dir: &Path,
    spent_ms: u128,
    bound_ms: u128,
) -> String {
    let shown: Vec<&str> = names
        .iter()
        .take(HOUSEKEEPING_NAMES_NAMED)
        .map(String::as_str)
        .collect();
    let rest: usize = names.len().saturating_sub(shown.len());
    let listed: String = if rest > 0 {
        format!("{}, and {rest} more", shown.join(", "))
    } else {
        shown.join(", ")
    };
    return format!(
        "the round leaves {} housekeeping items of {} for a later round, because its {} ms bound decides only what may begin and cannot cut an item that has begun, and it spent {} ms on housekeeping: {}",
        names.len(),
        git_dir.display(),
        bound_ms,
        spent_ms,
        listed
    );
}

/// What:
///  Says the line for this Git directory and place unless the same items were left when it said one last,
///  remembers the items,
///  and answers whether it said the line.
/// Why:
///  The line is not said again while nothing changed.
///  The items decide and not the line,
///  because the line also names the milliseconds a round spent,
///  which differ from round to round.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function sayLeftOnce(leftAt: string, items: string, line: string): boolean {
///   const previous = last.get(leftAt);
///   last.set(leftAt, items);
///   if (previous === items) return false;
///   log(line);
///   return true;
/// }
/// ```
pub(super) fn say_the_left_line_once(
    (git_dir, left_where): (&Path, &'static str),
    items: &str,
    line: &str,
) -> bool {
    let last: &Mutex<BTreeMap<(PathBuf, &'static str), String>> =
        LAST_HOUSEKEEPING_LEFT_LINE.get_or_init(|| return Mutex::new(BTreeMap::new()));
    let previous: Option<String> = match last.lock() {
        Ok(mut held) => held.insert((git_dir.to_path_buf(), left_where), items.to_owned()),
        Err(poisoned) => poisoned
            .into_inner()
            .insert((git_dir.to_path_buf(), left_where), items.to_owned()),
    };
    if previous.as_deref() == Some(items) {
        return false;
    }
    log(line);
    return true;
}

/// What:
///  Says in the journal which housekeeping items this round left for a later one,
///  and says it again only when other items are left.
/// Why:
///  A person reading the journal sees where their trash went,
///  whether the items were claimed and put back or still wait in `pending`.
///  `left_where` names which of the two it is:
///  one round can say both,
///  and with one memory for both each line would make the service forget the other.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// sayHousekeepingLeftForALaterRound(gitDir, slice, names, 'pending')
/// ```
pub(super) fn say_housekeeping_left_for_a_later_round(
    git_dir: &Path,
    slice: &HousekeepingOfOneRound,
    names: &[String],
    left_where: &'static str,
) {
    let line: String =
        housekeeping_left_line(names, git_dir, slice.spent_ms(), slice.bound().as_millis());
    let _said: bool = say_the_left_line_once(
        (git_dir, left_where),
        names.join(" ").as_str(),
        line.as_str(),
    );
}

/// What:
///  Puts the housekeeping this round did not start back to `pending` for a later round,
/// and says once in the journal what it left where.
/// Why:
///  A person reading the journal sees where their trash went,
/// and the service says when it looks again.
/// A set the system refused a thread for cannot be handed back,
/// and the records it held keep their lease.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await leaveForALaterRound(held, gitDir, workDir, leftBehind, slice)
/// ```
pub(super) async fn leave_housekeeping_for_a_later_round(
    held: HeldClaims,
    git_dir: &Path,
    work_dir: &Path,
    left_for_a_later_round: &mut Vec<Claimed>,
    slice: &HousekeepingOfOneRound,
) {
    let names: Vec<String> = left_for_a_later_round.iter().map(id_of_claimed).collect();
    say_housekeeping_left_for_a_later_round(git_dir, slice, names.as_slice(), "handed back");
    // A set the system refused a thread for cannot be handed back, and the records it held keep their lease.
    let _settled: Option<HeldClaims> = settle_all_awaiting(
        held,
        work_dir,
        std::mem::take(left_for_a_later_round),
        PENDING,
    )
    .await;
}

/// Controls of the line that names the housekeeping left for a later round.
#[cfg(test)]
#[path = "service_work_drain_housekeeping_and_upkeep_tests.rs"]
mod tests;

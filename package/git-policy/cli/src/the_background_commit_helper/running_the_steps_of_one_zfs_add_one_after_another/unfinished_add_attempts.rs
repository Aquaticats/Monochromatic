//! What:
//!  The commit service's one try to settle each unfinished ZFS add that has none standing,
//!  and the record of what came of it.
//! Why:
//!  A try that cannot succeed is not repeated until something changed,
//!  and it lets go when a person's removal asks.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const said = settleTheUnfinishedAddsNoCommandWaitsFor(commonDir, realGit);
//! ```

/// ```
use super::unfinished_add_recovery::settle_one;
/// ```
use super::unfinished_add_recovery_slots::{
    Meeting,
    meetings_for,
};
/// ```
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::unfinished_add_attempt_record::{
    Attempt,
    AttemptState,
    a_process_runs,
    a_removal_asks,
    give_way_if_asked,
    read_attempt,
    what_the_records_say,
    watch_for_the_word,
    write_attempt,
};
/// ```
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_capture_store::{
    attempt_name,
    give_way_name,
};
/// ```
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_route_plan::Stops;
/// ```
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::registration_home::home_folder;
use std::path::{
    Path,
    PathBuf,
};

/// Import the question whether the add is still known to stay.
/// What:
///  `still_stays` compares a record of a try with the add as it is now.
/// Why:
///  The service and a command judge a remembered refusal the same way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { stillStays } from './unfinished_add_notices';
/// ```
use super::unfinished_add_notices::still_stays;

/// The step word a test holds a try at,
/// before it reads anything of the clone.
const HOLD_A_TRY_STEP: &str = "unfinished-attempt";

/// What:
///  Make the one try for each unfinished add of a repository that has none standing,
///  and answer the lines the service writes in its log.
///  A try runs on the thread that calls this,
///  which watches for a removal's word while it works.
/// Why:
///  The commit service calls this after its upkeep,
///  where no person waits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function settleTheUnfinishedAddsNoCommandWaitsFor(commonDir: string, realGit: string): string[];
/// ```
pub(crate) fn settle_the_unfinished_adds_no_command_waits_for(
    common_dir: &Path,
    real_git: &Path,
) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    // `std::slice::from_ref` views one value as a list of one.
    let meetings = match meetings_for(std::slice::from_ref(&common_dir.to_path_buf())) {
        Ok(found) => found,
        Err(reason) => {
            lines.push(format!("unfinished adds cannot be listed ({reason})"));
            return lines;
        }
    };
    // What: `for (a, b, c) in &list` walks borrowed triples.
    // Why:  Each unfinished add is judged by its own record.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const [common, slot, record] of meetings) { ... }
    // ```
    for (common, slot, record) in &meetings {
        let meeting: Meeting<'_> = Meeting {
            common_dir: common.as_path(),
            slot: slot.as_str(),
            record,
        };
        try_one(&meeting, real_git, &mut lines);
    }
    return lines;
}

/// What:
///  One try,
///  unless one runs,
///  the add is known to stay,
///  or a removal asks.
/// Why:
///  A try that cannot succeed is not repeated until something changed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function tryOne(meeting, realGit, lines): void;
/// ```
fn try_one(
    meeting: &Meeting<'_>,
    real_git: &Path,
    lines: &mut Vec<String>,
) {
    let slot: &str = meeting.slot;
    let home: PathBuf = home_folder(meeting.common_dir);
    let nonce: &str = meeting.record.nonce.as_str();
    if a_removal_asks(home.join(give_way_name(slot)).as_path()) {
        return;
    }
    if let Some(attempt) = read_attempt(home.as_path(), slot, Some(nonce)) {
        if attempt.state == AttemptState::Running && a_process_runs(attempt.pid) {
            return;
        }
        if attempt.state == AttemptState::Stays
            && still_stays(home.as_path(), slot, meeting.record, &attempt)
        {
            return;
        }
    }
    let mut attempt: Attempt = Attempt {
        state: AttemptState::Running,
        pid: std::process::id(),
        seen: String::new(),
        said: String::new(),
    };
    // The record stands before the claim is taken, so a removal that meets the claim can tell it is a try's.
    if let Err(error) = write_attempt(home.as_path(), slot, nonce, &attempt) {
        lines.push(format!("`{slot}`: the try cannot be recorded ({error})"));
        return;
    }
    watch_for_the_word(Some((home.as_path(), slot)));
    let settled: Result<Option<String>, String> = hold_and_settle(meeting, real_git);
    // `.is_err()` is true when a removal's word made the try let go.
    let let_go: bool = give_way_if_asked().is_err();
    watch_for_the_word(None);
    // What: `match` takes each of the three ends.
    // Why:  Only a refusal is remembered as one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (settled.error && !letGo) stays(); else if (settled.line) done(); else forget();
    // ```
    match settled {
        Ok(Some(line)) => {
            lines.push(String::from(line.trim_end()));
            attempt.state = AttemptState::Done;
            attempt.said = line;
        }
        // Another command holds the slot, or the add moved on: the next command asks again.
        Ok(None) => {
            forget(home.as_path(), slot, lines);
            return;
        }
        Err(reason) => {
            lines.push(format!("`{slot}`: {reason}"));
            if let_go {
                forget(home.as_path(), slot, lines);
                return;
            }
            attempt.state = AttemptState::Stays;
            attempt.seen = what_the_records_say(home.as_path(), slot, meeting.record);
            attempt.said = reason;
        }
    }
    if let Err(error) = write_attempt(home.as_path(), slot, nonce, &attempt) {
        lines.push(format!(
            "`{slot}`: what the try came to cannot be recorded ({error})"
        ));
    }
}

/// Wait where a test holds a try,
/// then settle.
fn hold_and_settle(
    meeting: &Meeting<'_>,
    real_git: &Path,
) -> Result<Option<String>, String> {
    // `?` returns a refusal of the switches or of the hold at once.
    let stops: Stops = Stops::from_environment()?;
    stops.hold(HOLD_A_TRY_STEP)?;
    return settle_one(meeting, None, None, None, real_git, &[]);
}

/// Remove the record of a try that came to nothing.
fn forget(
    home: &Path,
    slot: &str,
    lines: &mut Vec<String>,
) {
    if let Err(error) = std::fs::remove_file(home.join(attempt_name(slot)))
        && error.kind() != std::io::ErrorKind::NotFound
    {
        lines.push(format!(
            "`{slot}`: the record of the try cannot be removed ({error})"
        ));
    }
}

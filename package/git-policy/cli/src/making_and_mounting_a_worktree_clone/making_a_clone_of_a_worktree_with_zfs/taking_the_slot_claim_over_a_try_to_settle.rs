//! What:
//!  Taking a slot's single-owner claim,
//!  and asking a running try of the commit service to let go when it holds the claim.
//! Why:
//!  An add or a removal a person types wins over a try that settles a cut-off add;
//!  the try stops between two folders or two groups of objects,
//!  the command leaves the word `<slot>.give-way` that the try watches,
//!  and the command takes the next claim generation when the try has given the claim back.
//!  The add's route and the removal's route both call this one function,
//!  so they use one pause,
//!  one bound and one word.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const outcome = takeTheSlotClaimOverATryToSettle(home, slot);
//! ```

/// Import what taking a claim answers and the function that takes it.
/// What:
///  `take_claim` creates the next numbered claim generation,
///  and `ClaimOutcome` is either the claim this process now holds
///  or the live owner that stopped it.
/// Why:
///  A claim held by a try is retried after the try is asked to let go,
///  and every other live owner is returned to the caller as it stands.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type ClaimOutcome, takeClaim } from './single_owner_claim';
/// ```
use crate::converting_the_main_checkout::single_owner_claim::{
    ClaimOutcome,
    take_claim_with_purpose,
};
use crate::converting_the_main_checkout::single_owner_claim_record::ClaimPurpose;
/// Import the refusal a claim series reports when its files cannot be read or written.
/// What:
///  `MigrateError` is the error type both `take_claim` and this function answer with.
/// Why:
///  The add and the removal map this same error to their own refusal after the call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { MigrateError } from './subvolume_error';
/// ```
use crate::converting_the_main_checkout::subvolume_error::MigrateError;
/// Import the word a command leaves and the record that tells a try from another holder.
/// What:
///  `ask_to_give_way` writes the word,
///  `the_live_owner_is_a_try_to_settle` answers whether the claim owner is the service's try,
///  and `withdraw_the_word_to_give_way` removes the word once this command holds the claim.
/// Why:
///  Only a try may be asked to let go,
///  and a word left behind would stop a later try that nobody is waiting for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { askToGiveWay, theLiveOwnerIsATryToSettle, withdrawTheWordToGiveWay } from './unfinished_add_attempt_record';
/// ```
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::unfinished_add_attempt_record::{
    ask_to_give_way,
    the_live_owner_is_a_try_to_settle,
    withdraw_the_word_to_give_way,
};
/// Import the name prefix of one slot's claim generations.
/// What:
///  `claim_prefix` builds the `<slot>.claim` prefix the claim folder lists generations under.
/// Why:
///  The add and the removal both hold the same claim for one slot,
///  so the shared taker reads that one prefix.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { claimPrefix } from './registration_home';
/// ```
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::registration_home::claim_prefix;
/// Import the bound on how long one bulk step may take.
/// What:
///  `OBJECT_STEP_CEILING` is the longest wait the wrapper gives one bulk step of a settle.
/// Why:
///  A try that does not stop within that bound is stuck,
///  and the command then returns the live owner to its caller instead of waiting forever.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { OBJECT_STEP_CEILING } from './longest_waits';
/// ```
use crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits::OBJECT_STEP_CEILING;
/// Import the runtime's door for one pause from a synchronous function.
/// What:
///  `run_on_runtime` runs one future on the process's runtime and waits for its answer.
/// Why:
///  The pause between two asks uses the runtime's timer rather than a thread's own sleep.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: await.
/// ```
use monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::lazy_runtime::run_on_runtime;
/// Import the borrowed path and the two time values one try is bounded by.
/// What:
///  `Path` is a borrowed path,
///  `Duration` is a length of time,
///  and `Instant` is a moment this process reads from its own monotonic clock.
/// Why:
///  The claim lives under the path the caller hands in,
///  and the bound is checked against elapsed time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: string paths and performance.now().
/// ```
use std::path::Path;
use std::time::{
    Duration,
    Instant,
};

/// How long this command waits between two asks for a claim a try still holds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BETWEEN_TWO_ASKS = 50;
/// ```
const BETWEEN_TWO_ASKS: Duration = Duration::from_millis(50);

/// What:
///  Take the slot's claim,
///  and while the live owner is the commit service's try to settle this slot,
///  ask it to let go and look again after a short pause.
/// Why:
///  The try reads every file of a clone and may stand for minutes,
///  so a command that meets it asks it to stop at its next level of folders or object group
///  and takes the claim when it has.
///  A claim held by another add or a removal is returned as the live owner,
///  because no record says its owner may be told to let go.
///
/// # Errors
/// A claim file that cannot be read or written,
/// or too many claimants arriving while this command looks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function takeTheSlotClaimOverATryToSettle(home: string, slot: string): ClaimOutcome
/// ```
pub(crate) fn take_the_slot_claim_over_a_try_to_settle(
    home: &Path,
    slot: &str,
) -> Result<ClaimOutcome, MigrateError> {
    return take_the_slot_claim_over_a_try_to_settle_with_purpose(
        home,
        slot,
        ClaimPurpose::AnythingElse,
    );
}

/// The same take,
/// with the purpose the claim it publishes names.
pub(crate) fn take_the_slot_claim_over_a_try_to_settle_with_purpose(
    home: &Path,
    slot: &str,
    purpose: ClaimPurpose,
) -> Result<ClaimOutcome, MigrateError> {
    // What: `Instant::now()` starts the monotonic clock this loop compares with the bound.
    // Why:  A try that never gives way must end as a refusal rather than hold this command forever.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const began = performance.now();
    // ```
    let began: Instant = Instant::now();
    // What: `loop` repeats until a `return`.
    // Why:  The try gives the claim back between two of its own steps.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (;;) { ... }
    // ```
    loop {
        // What: `take_claim` reads the newest generation and publishes the next one if no live owner holds it.
        // Why:  Every retry asks the claim folder again, so a released claim is taken at once.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const taken = takeClaim(home, claimPrefix(slot));
        // ```
        let taken: Result<ClaimOutcome, MigrateError> =
            take_claim_with_purpose(home, claim_prefix(slot).as_os_str(), purpose);
        // What: `if let Ok(..) = &taken && ..` looks into a success of one shape without taking it.
        // Why:  Only a live owner that the attempt record names as this slot's running try is asked to let go.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (taken.kind === 'busy' && isTry(home, slot, taken.owner.pid) && notTimedOut && asked && paused) continue;
        // ```
        if let Ok(ClaimOutcome::Busy(owner)) = &taken
            && the_live_owner_is_a_try_to_settle(home, slot, owner.pid, None)
            && began.elapsed() < OBJECT_STEP_CEILING
            && ask_to_give_way(home, slot).is_ok()
        {
            crate::waits_logs_names_and_checksums_used_everywhere::recording_where_worktree_add_spent_its_time::add_timing_steps::note(
                "zfsClaimWaitedFor",
                format!("process {} (a try to settle this slot)", owner.pid).as_str(),
            );
            if pause(BETWEEN_TWO_ASKS) {
                continue;
            }
        }
        // What: `withdraw_the_word_to_give_way` removes `<slot>.give-way` if it stands.
        // Why:  The word belongs to this attempt, which is ending either with the claim or with a refusal.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // removeFile(join(home, `${slot}.give-way`));
        // ```
        withdraw_the_word_to_give_way(home, slot);
        // What: the tail expression hands `taken` back to the caller.
        // Why:  The caller maps a held claim or a live owner to its own sentence.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return taken;
        // ```
        return taken;
    }
}

/// Wait on the runtime's timer,
/// answering false where no runtime can run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pause(ms: number): boolean { try { await sleep(ms); return true } catch { return false } }
/// ```
fn pause(length: Duration) -> bool {
    // What: `async move { .. }` builds the future `run_on_runtime` runs to its end.
    // Why:  The sleep is async and the caller is synchronous.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return runOnRuntime(async () => { await sleep(length); }).ok !== undefined;
    // ```
    return run_on_runtime(async move { tokio::time::sleep(length).await }).is_ok();
}

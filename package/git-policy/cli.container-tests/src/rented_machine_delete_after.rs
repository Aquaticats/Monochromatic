//! When Google Cloud deletes a rented machine
/// What:
///     `GuestBackendKind` is the typed word for which provider a call uses.
///     Its sibling in `guest_options_backend` has the same name and is the one the create step reads.
/// Why:
///     Only Google Cloud gets a deletion time,
///     so the words builder branches on this kind,
///     the one the machine size words already take.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GuestBackendKind } from './rented_options_guest_backend_kind.rs';
/// ```
use crate::rented_options_guest_backend_kind::GuestBackendKind;
/// Import the bound of one guest recipe step.
/// What:
///     `RECIPE_STEP_TIMEOUT_MS` is the milliseconds the recipe's create or destroy step may run.
/// Why:
///     Removing the machine is one such step,
/// and the machine must not vanish while it runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { RECIPE_STEP_TIMEOUT_MS } from './guest_options_bounds.rs';
/// ```
use crate::guest_options_bounds::RECIPE_STEP_TIMEOUT_MS;
/// Import the bound of one action.
/// What:
///     `ACTION_TIMEOUT_MS` is the milliseconds a check,
/// Clippy or test action may run in the machine.
/// Why:
///     Every action's machine time includes it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ACTION_TIMEOUT_MS } from './remote_machine_options.rs';
/// ```
use crate::remote_machine_options::ACTION_TIMEOUT_MS;
/// Import the list of step words.
/// What:
///     `RENTED_STEPS` holds every step word a call may give,
/// and `RentedStep` reads one.
/// Why:
///     The number of actions a round may run on one machine is counted from this list,
///     so a new action lengthens the machine's time without an edit here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { RENTED_STEPS, RentedStep } from './remote_machine_options.rs';
/// ```
use crate::remote_machine_options::{
    RENTED_STEPS,
    RentedStep,
};
/// Import the bounds of preparing the machine and of following a log.
/// What:
///     `PREPARE_TIMEOUT_MS` bounds the preparation script.
///     `FOLLOW_FINISH_MARGIN_MS` is how much longer the log follower waits than the script's own bound.
/// Why:
///     Every call prepares the machine and follows the log of each script it starts there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FOLLOW_FINISH_MARGIN_MS, PREPARE_TIMEOUT_MS } from './remote_machine_steps.rs';
/// ```
use crate::remote_machine_steps::{
    FOLLOW_FINISH_MARGIN_MS,
    PREPARE_TIMEOUT_MS,
};
/// Import the bound of fetching the commit.
/// What:
///     `GIT_DEADLINE_MILLISECONDS` bounds one Git command,
/// here the fetch inside the machine.
///     It is a `u64`,
/// an integer that cannot be negative.
/// Why:
///     A call fetches its commit on the machine before the action starts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { GIT_DEADLINE_MILLISECONDS } from './rented_commit_git_query.rs';
/// ```
use crate::rented_commit_git_query::GIT_DEADLINE_MILLISECONDS;

/// What:
///     the longest run time Google Cloud accepts,
///     120 days,
///     in seconds.
///     `u64` is an integer that cannot be negative;
///     `u32` would also hold it,
///     and `u64` is what the seconds are printed from.
/// Why:
///     `package/mvm/cli/README.md` records Google's limits as 30 seconds to 120 days,
///     so a huge checks deadline asks for this instead of refusing the call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const GCLOUD_MAX_DELETE_AFTER_SECONDS = 120 * 24 * 60 * 60;
/// ```
pub const GCLOUD_MAX_DELETE_AFTER_SECONDS: u64 = 120 * 24 * 60 * 60;

/// What:
///     turns a backend and a length of time into the create words that say when the machine is deleted.
///     `f64` is TS's `number`;
///     `Vec<String>` is a growable list of owned texts,
///     TS's `string[]`.
/// Why:
///     The gate and the other rented actions ask for this in the same words,
///     with the same cap,
///     and only of Google Cloud:
///     `mvm` refuses the option on other providers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function deleteAfterWordsOf(backend: GuestBackendKind, milliseconds: number): string[] {
///   if (backend !== 'gcloud') return [];
///   const max = GCLOUD_MAX_DELETE_AFTER_SECONDS;
///   const seconds = milliseconds < max * 1000 ? Math.ceil(milliseconds / 1000) : max;
///   return ['--delete-after', `${seconds}s`];
/// }
/// ```
pub fn delete_after_words_of(
    backend: GuestBackendKind,
    milliseconds: f64,
) -> Vec<String> {
    if backend != GuestBackendKind::Gcloud {
        // What: `Vec::new()` is an empty list, TS's `[]`.
        // Why:  this provider gets no option.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return [];
        // ```
        return Vec::new();
    }
    // What: `as f64` turns the integer into TS's `number`, so it compares with the time.
    // Why:  the comparison below is between milliseconds.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const maxMilliseconds = GCLOUD_MAX_DELETE_AFTER_SECONDS * 1000;
    // ```
    let max_milliseconds: f64 = (GCLOUD_MAX_DELETE_AFTER_SECONDS as f64) * 1_000.0;
    // What: an `if` that is itself the value of `seconds`, TS's ternary.
    //  `.ceil()` rounds up and `as u64` turns the `number` into a whole one.
    // Why:  a time under Google's longest is rounded up so the machine is not deleted early;
    //  anything else, infinity included, takes the longest.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const seconds = milliseconds < maxMilliseconds ? Math.ceil(milliseconds / 1000) : GCLOUD_MAX_DELETE_AFTER_SECONDS;
    // ```
    let seconds: u64 = if milliseconds < max_milliseconds {
        (milliseconds / 1_000.0).ceil() as u64
    } else {
        GCLOUD_MAX_DELETE_AFTER_SECONDS
    };
    // What: `vec![...]` builds a list; `.to_string()` makes an owned text from a literal;
    //  `format!` is TS's template string. No trailing `;`, so the list is the return value.
    // Why:  `mvm create` takes the option and its duration as two words.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return ['--delete-after', `${seconds}s`];
    // ```
    vec![
        "--delete-after".to_string(),
        format!("{seconds}s"),
    ]
}

/// What:
///     the bounds one machine of `native.rented.check` and its siblings lives under.
///     `struct` is a record type;
///     `i64` is a signed integer,
///     the type the bounds already have
///     (TS has only `number`).
/// Why:
///     The sum takes them as a value,
///     so a test can lengthen one and see the sum grow.
///     `#[derive(Clone, Copy, Debug)]` makes the compiler write copying and printing for it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RentedActionBounds = { prepare: number; fetch: number; action: number; followMargin: number; removal: number };
/// ```
#[derive(Clone, Copy, Debug)]
pub struct RentedActionBounds {
    /// Milliseconds the preparation script may run.
    pub prepare: i64,
    /// Milliseconds the commit fetch may run.
    pub fetch: i64,
    /// Milliseconds the action may run.
    pub action: i64,
    /// Milliseconds the follower of each of those three logs waits past the script's bound.
    pub follow_margin: i64,
    /// Milliseconds the recipe step that removes the machine may run.
    pub removal: i64,
}

/// What:
///     the bounds those steps run under today,
///     each the constant the step itself reads.
///     `as i64` turns the Git bound's unsigned integer into the signed one of the record.
/// Why:
///     No number of this file's own stands beside them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RENTED_ACTION_BOUNDS = { prepare: PREPARE_TIMEOUT_MS, fetch: GIT_DEADLINE_MILLISECONDS, action: ACTION_TIMEOUT_MS, followMargin: FOLLOW_FINISH_MARGIN_MS, removal: RECIPE_STEP_TIMEOUT_MS };
/// ```
pub const RENTED_ACTION_BOUNDS: RentedActionBounds = RentedActionBounds {
    prepare: PREPARE_TIMEOUT_MS,
    fetch: GIT_DEADLINE_MILLISECONDS as i64,
    action: ACTION_TIMEOUT_MS,
    follow_margin: FOLLOW_FINISH_MARGIN_MS,
    removal: RECIPE_STEP_TIMEOUT_MS,
};

/// What:
///     how long a machine of these actions may be needed,
///     in milliseconds:
///     one call of every action,
///     then one removal.
/// Why:
///     Every such call keeps its machine for the next one,
///     and the end is fixed when the machine is made.
///     A round runs each action on the one machine and then destroys it
///     (the how-to guide of `package/git-policy/cli`),
///     so each gets its time once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function rentedActionDeleteAfterMillisecondsOf(bounds: RentedActionBounds): number {
///   const actions = RENTED_STEPS.filter((word) => RentedStep.parse(word)?.action() !== undefined).length;
///   const call = bounds.prepare + bounds.fetch + bounds.action + 3 * bounds.followMargin;
///   return actions * call + bounds.removal;
/// }
/// ```
pub fn rented_action_delete_after_milliseconds_of(bounds: RentedActionBounds) -> i64 {
    // What: `let mut` declares a variable that may be reassigned, TS's `let`.
    // Why:  the loop below counts into it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let actions = 0;
    // ```
    let mut actions: i64 = 0;
    // What: `for word in RENTED_STEPS` walks the list, TS's `for (const word of ...)`.
    // Why:  `destroy` is a step word and no action, so the words are asked one by one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const word of RENTED_STEPS) if (RentedStep.parse(word)?.action() !== undefined) actions += 1;
    // ```
    for word in RENTED_STEPS {
        // What: `RentedStep::parse(word)` answers `Option`, TS's `T | undefined`;
        //  `.and_then(...)` is TS's `?.`, and `.is_some()` is `!== undefined`.
        // Why:  only a step with an action costs a call's time.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (RentedStep.parse(word)?.action() !== undefined) actions += 1;
        // ```
        if RentedStep::parse(word).and_then(RentedStep::action).is_some() {
            actions += 1;
        }
    }
    // What: a call's time; three scripts are started and followed, so three margins.
    // Why:  preparation, fetch and action each have a follower that waits that much longer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const call = bounds.prepare + bounds.fetch + bounds.action + 3 * bounds.followMargin;
    // ```
    let call: i64 = bounds.prepare + bounds.fetch + bounds.action + 3 * bounds.follow_margin;
    // What: no trailing `;`, so this sum is the return value.
    // Why:  the machine is removed once, after the calls.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return actions * call + bounds.removal;
    // ```
    actions * call + bounds.removal
}

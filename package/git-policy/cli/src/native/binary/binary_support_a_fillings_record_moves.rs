//! What:
//!  The moves a filling's record makes between the states of one work directory,
//!  and the order a look at that queue reads the states in.
//! Why:
//!   A record stands in exactly one state at every moment,
//! and it moves between two of them by a rename,
//! which is atomic:
//! a look that reads the state a record stands in cannot see a half-moved record,
//! so a look that finds the record in no state at all saw the record move between two of its own reads.
//!  The order below is the order this reader has always read the states in,
//! and no control could make a look meet a move before it,
//! because a look had no point between its reads where a control could move one.
//! That point is `run_before_each_state_read`, and the controls of the wait plant their moves through it
//! (`binary_support_package_filling_tests.rs`).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! beforeEachStateRead(step); const standing = statesInTheOrderARecordMoves.find((state) => standsIn(work, state));
//! ```

/// What:
///  The state names a look reads,
///  which are the queue's own words for them.
/// Why:
///  A look that spelled a state itself could read a folder the queue never writes.
use git_policy_cli::work_item::{
    CLAIMED,
    DONE,
    FAILED,
    HELD,
    PENDING,
    RECOVERING,
};

/// What:
///  The states of the work directory one look reads,
///  in the order this reader reads them:
///  `done`,
///  `failed`,
///  `held`,
///  `pending`,
///  `recovering`,
///  `claimed`.
/// Why:
///   A record that has settled is the answer a control wants first,
/// and a record in one of the four states that may yet run is waited for whatever else the queue holds.
/// What this order does not do is stated where the wait is: a record that moves into a state the look has already read
/// during that look is one the look cannot see.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const statesInTheOrderARecordMoves = ['done', 'failed', 'held', 'pending', 'recovering', 'claimed'] as const;
/// ```
pub const STATES_A_LOOK_READS_IN_THE_ORDER_A_RECORD_MOVES_THROUGH: &[&str] =
    &[DONE, FAILED, HELD, PENDING, RECOVERING, CLAIMED];

/// What:
///  A step a control runs before one state is read,
///  and no ordinary run installs one.
/// Why:
///  The window this wait is about is one record moving between two states while a look reads them,
/// and only a step between two reads moves the record there without waiting on a clock,
/// so the controls of the wait install one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type BeforeAStateRead = (state: string) => void;
/// ```
type BeforeAStateRead = fn(state: &str);

thread_local! {
    /// The step the running control installed,
    /// and nothing in an ordinary run.
    static BEFORE_A_STATE_READ: std::cell::Cell<Option<BeforeAStateRead>> = const { std::cell::Cell::new(None) };
}

/// What:
///  Install the step a look runs before it reads each state,
///  or take the step away with `None`.
/// Why:
///  A control that means to move a record between two states of one look has to move it between two reads,
/// and this is the only point between them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// beforeEachStateRead(step);
/// ```
pub fn run_before_each_state_read(step: Option<BeforeAStateRead>) {
    BEFORE_A_STATE_READ.with(|installed| {
        installed.set(step);
    });
}

/// What:
///  Run the installed step before the read of `state`,
///  or do nothing where no control installed one.
/// Why:
///  The look calls this before each of its reads and keeps no reference to the seam itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// beforeAStateRead(state);
/// ```
pub fn before_a_state_read(state: &str) {
    let installed: Option<BeforeAStateRead> = BEFORE_A_STATE_READ.with(std::cell::Cell::get);
    if let Some(step) = installed {
        step(state);
    }
}

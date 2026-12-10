//! The forced arm of a clone removal: who the caller is, which holders a forced removal spares or ends, and every word it answers with.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `a_locked_holders_own_unit.rs`:
//!   the reads that tell whether a locked holder runs in a service unit of this
//!   account's own user manager,
//!   and so whether a stop of that unit may end it.
//! - `the_units_state_after_the_last_signal.rs`:
//!   the four states a read of that unit answers after the act's last signal,
//!   the functions that make one of them,
//!   and the sentence a failed exchange with the bus becomes.
//! - `a_service_unit_stopped_through_the_accounts_manager.rs`:
//!   the stop of that unit through the account's own manager,
//!   the wait that follows it,
//!   and the verdict each read after that wait gives.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // removing_a_clone_the_kernel_will_not_release/index.ts: one `export * from './file'` per module below.
//! ```
/// The reads that tell whether a locked holder runs in a service unit of this
/// account's own user manager,
/// and so whether a stop of that unit may end it.
pub mod a_locked_holders_own_unit;

/// The four states a read of that unit answers after the act's last signal,
/// the functions that make one of them,
/// and the sentence a failed exchange with the bus becomes.
pub mod the_units_state_after_the_last_signal;

/// The stop of that unit through the account's own manager,
/// and the wait that follows it.
pub mod a_service_unit_stopped_through_the_accounts_manager;

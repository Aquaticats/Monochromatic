//! What:
//!  The forced removal's test modules,
//!  one declaration each,
//!  so the folder's own module list stays under the linter's code-line limit.
//! Why:
//!  Six `#[cfg(test)]` modules cost three code lines each in `mod.rs`,
//!  and that file was already at the limit before the round that added the stop's fallback:
//!  one module for the guest arms' fixture,
//!  one for what the stop's own answer becomes in this folder's words,
//!  two for the phases a locked holder's unit gets,
//!  one for the arms themselves,
//!  and one for the destroy the act asks again after the last holder has left.
//!  Declaring them here keeps every published path of the folder as it was,
//!  because these modules are test-only and no other file names one by its path.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export * as theForcedActGuestArms from './theForcedActGuestArms.test.js';
//! ```

// The fixture every guest phase runs in.
#[cfg(test)]
#[path = "the_forced_act_guest_fixture_tests.rs"]
mod the_forced_act_guest_fixture;

// What the stop's own answer becomes in this folder's words.
#[cfg(test)]
#[path = "the_stops_answer_tests.rs"]
mod the_stops_answer;

// The guest arm's phase for a locked holder that is a unit of the account's own manager.
#[cfg(test)]
#[path = "the_forced_act_guest_arms_locked_unit_tests.rs"]
mod the_forced_act_guest_arms_locked_unit;

// The guest arm's phase for the report a stop leaves, and the journal entry it files.
#[cfg(test)]
#[path = "the_forced_act_guest_arms_the_stops_report_tests.rs"]
mod the_forced_act_guest_arms_the_stops_report;

// The guest arm's phase for the stop's fallback, where the manager's stop did not end the unit.
#[cfg(test)]
#[path = "the_forced_act_guest_arms_locked_unit_fallback_tests.rs"]
mod the_forced_act_guest_arms_locked_unit_fallback;

// The guest arm that proves every kernel call of the act in a throwaway guest.
#[cfg(test)]
#[path = "the_forced_act_guest_arms_tests.rs"]
mod the_forced_act_guest_arms;

// The guest arm's phase for the destroy the act asks again after the last holder has left.
#[cfg(test)]
#[path = "the_forced_act_guest_arms_release_tests.rs"]
mod the_forced_act_guest_arms_release;

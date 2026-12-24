//! What:
//!  The settling command a state names,
//!  which this release's management grammar admits:
//!  `git monochromatic-git-policy-cli settle-worktree-clone-record <slot>
//!  --confirm-removal-of <slot> --confirm-clone-guid <the last four decimal digits of cloneGuid=>`.
//! Why:
//!  A binding whose recorded clone is gone and whose absence the pool cannot
//!  prove keeps its slot refusing the next add,
//!  and the project chose a command that removes the record once a person
//!  confirms it with two values the record supplies
//!  (`doc/decision/cli-git-zfs-clone-worktree-records-seven-answers.md`,
//!  "A slot whose recorded clone is gone and cannot be proved gone").
//!  The design that states the command,
//!  its six reads,
//!  its two modes and its refusal is `doc/planning/cli-git-zfs-add-binding-record-design.md`,
//!  "The settling command" and its veto entries V21 and V23.
//!  This release's management grammar admits the command,
//!  and the sentences that name it send a person to it.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `settling_refusal.rs`:
//!   Every way the settling command stops without settling,
//!   and the sentence a person reads.
//! - `settling_absence.rs`:
//!   What the pool answers about the recorded clone's existence,
//!   read by its name and by its GUID under.
//! - `settling_slot.rs`:
//!   What stands at one slot and at the registration its record names:
//!   the `.git` pointer's words,
//!   the.
//! - `settling_standing_records.rs`:
//!   The two records that may stand beside a slot's binding:
//!   an origin cleanup record and a destruction.
//! - `settling_steps.rs`:
//!   The two orders the settling command removes records in,
//!   as data a control reads without watching.
//! - `settling_removals.rs`:
//!   The removals themselves,
//!   run in the order `settling_steps` states and proved gone one by one.
//! - `settling_words.rs`:
//!   The words the settling command reads and prints:
//!   its two flags,
//!   the placeholders a printed line.
//! - `settling_refusal_sentences.rs`
//! - `settling_request.rs`:
//!   The three values the settling command's grammar carries,
//!   read from its arguments:
//!   the slot,
//!   the.
//! - `settling_record.rs`:
//!   The binding record the settling command acts on:
//!   its reading,
//!   the identities a removal compares.
//! - `settling_lines.rs`:
//!   The lines the settling command prints:
//!   the slot and the record it confirmed,
//!   what each read.
//! - `the_next_step_for_a_settling_clone.rs`:
//!   what a person can do about a clone still settling,
//!   by whether its worktree is gone.
//! - `settling_command.rs`:
//!   The settling command's one entry:
//!   the reads the design orders,
//!   the two modes and the refusal,
//!   and.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import { settleTheRecordsOfASlot, parseSettlingArguments } from '@monochromatic-dev/git-policy-cli/worktree-clone-record-settling';
//! ```

pub mod settling_absence;
pub mod settling_command;
pub mod settling_lines;
pub mod settling_record;
pub mod settling_refusal;
pub mod settling_removals;
pub mod settling_request;
pub mod settling_slot;
pub mod settling_standing_records;
pub mod settling_steps;
pub mod settling_words;

/// What a person can do about a clone still settling.
pub(crate) mod the_next_step_for_a_settling_clone;

pub use settling_command::{
    SettlingDone,
    SettlingReads,
    settle_the_records_of_a_slot,
};
pub use settling_refusal::SettlingStop;
pub use settling_request::{
    SettlingRequest,
    parse_settling_arguments,
};
pub use settling_steps::{
    SettlingStep,
    TheOrderFacts,
    WHEN_A_CHECKOUT_HAS_BEGUN,
    WHEN_NO_CHECKOUT_HAS_BEGUN,
    the_steps,
};
pub use settling_words::{
    CONFIRM_GUID_FLAG,
    CONFIRM_REMOVAL_FLAG,
    GUID_DIGITS_SHOWN,
    carries_a_placeholder,
    the_last_four_digits,
    the_usage_line,
};

/// The folder and record fixtures every control of this module starts from,
/// never part of the release executable.
#[cfg(test)]
#[path = "settling_fixtures_tests.rs"]
pub(crate) mod settling_fixtures;

/// The guest arm of this module's piece,
/// compiled for tests only and run in the throwaway guest.
#[cfg(test)]
#[path = "settling_guest_arm_tests.rs"]
mod settling_guest_arm_tests;

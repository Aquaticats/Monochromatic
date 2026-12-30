//! The execution half of the ZFS add route:
//! from the claimed slot to a verified fill.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `add_capture_tree.rs`:
//!   one descriptor-relative path read of tracked paths and the walker's contract.
//! - `add_capture_tree_parallel_walk.rs`:
//!   one walk of many tracked paths on several threads within the process's budget.
//! - `add_capture.rs`:
//!   the frozen capture's facts and the walk that takes them.
//! - `add_capture_record_bound.rs`:
//!   the record's header,
//!   keys and widths,
//!   and the bound they name.
//! - `add_capture_record_fields.rs`:
//!   one field of the record's grammar and the refusal that names it.
//! - `add_capture_record.rs`:
//!   the record's bytes in order and its reading.
//! - `add_fill_tree_store.rs`:
//!   the digest of the mounted clone's tree while the fill writes it,
//!   its publication and its reading.
//! - `unfinished_add_record_names.rs`:
//!   the file names of the records a settle of an unfinished add adds.
//! - `add_route_stop_after_variable.rs`:
//!   the variable that makes a control add die after one named step.
//! - `add_capture_store.rs`:
//!   where the capture and the proof marker live,
//!   and how they are published.
//! - `unfinished_add_attempt_record.rs`:
//!   who tries to settle an unfinished add,
//!   what came of it,
//!   and the word a removal leaves to make a try let go.
//! - `taking_the_slot_claim_over_a_try_to_settle.rs`:
//!   taking a slot's claim,
//!   asking a running try to let go and taking the claim when it has.
//! - `unfinished_add_doctor_report.rs`:
//!   the command that removes an unfinished add which stays,
//!   and what `doctor` says about it.
//! - `set_aside_clone_report.rs`:
//!   what a person is told about a copy an add set aside.
//! - `add_exchange_trash.rs`:
//!   the trash the exchange keeps the copied administration in,
//!   and its own manifest.
//! - `add_exchange_preparation.rs`:
//!   the trash entry the saved pointer takes,
//!   and the identities on both sides.
//! - `add_exchange.rs`:
//!   the one swap of the two entries,
//!   and the check of what each holds after it.
//! - `add_frozen_proof.rs`:
//!   the clone's index and tracked files against the capture.
//! - `add_git_words.rs`:
//!   the locked add's arguments and the person's own-lock refusal.
//! - `add_index.rs`:
//!   the fill's private index and its publication.
//! - `add_mount.rs`:
//!   the wait for the mount and its verification in this namespace.
//! - `add_registration_reads.rs`:
//!   what the scan reads:
//!   the entries of `<common>/worktrees`,
//!   a `gitdir`,
//!   one record that may be absent,
//!   and the slots the home holds.
//! - `add_registration_lock.rs`:
//!   the lock the adopted registration owes,
//!   settled or refused.
//! - `add_registration_clearing.rs`:
//!   one incomplete registration cleared,
//!   and the names a person reads.
//! - `add_registration.rs`:
//!   the scan of `<common>/worktrees` and what it settles.
//! - `add_slot_name_for_a_new_clone.rs`:
//!   the slot the gate takes for a new clone,
//!   and the two refusals a destination earns.
//! - `add_route_gate.rs`:
//!   which add the route serves,
//!   and its facts.
//! - `add_route_decline.rs`:
//!   why the route declined an add after its gate,
//!   and the one line a person reads for it.
//! - `add_route_git.rs`:
//!   the Git runner the fill's own restore steps start.
//! - `add_route_plan.rs`:
//!   the names it chooses,
//!   its request,
//!   and the test-only stop switch.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const finished = runAZfsAdd(realGit, args, overlay, facts); // null: the ordinary add
//! ```
/// The frozen capture and the walk that takes it.
pub mod add_capture;

/// The capture's durable record.
pub mod add_capture_record;

/// The record's header,
/// keys and widths,
/// and the bound they name.
pub mod add_capture_record_bound;

/// One field of the record's grammar and the refusal that names it.
pub mod add_capture_record_fields;

/// The fill tree's digest record and its reading.
pub mod add_fill_tree_store;

/// The variable that makes a control add die after one named step.
pub mod add_route_stop_after_variable;

/// Where the capture and the proof's marker live.
pub mod add_capture_store;

/// One descriptor-relative path read of many tracked paths and the walker's contract.
pub mod add_capture_tree;
/// One descriptor-relative walk of many tracked paths on several threads within the process's budget.
pub(crate) mod add_capture_tree_parallel_walk;
/// Taking a slot's claim and asking a running try to let go while it looks again.
pub(crate) mod taking_the_slot_claim_over_a_try_to_settle;
/// The record of who tries to settle an unfinished add and what came of it,
/// and the word that makes a try let go.
pub(crate) mod unfinished_add_attempt_record;
/// The command that removes an unfinished add which stays,
/// and what `doctor` says about it.
pub(crate) mod unfinished_add_doctor_report;
/// The file names of those records and of what the fill's clean removes.
pub(crate) mod unfinished_add_record_names;

/// What a person is told about a copy an add set aside.
pub(crate) mod set_aside_clone_report;

/// The pointer's exchange.
pub mod add_exchange;

/// What the exchange is given before it swaps the two entries.
pub mod add_exchange_preparation;

/// The trash that holds the copied administration after the exchange.
pub mod add_exchange_trash;

/// The frozen proof of a mounted clone.
pub mod add_frozen_proof;

/// The words of the one locked Git invocation.
pub mod add_git_words;

/// The fill's private index.
pub mod add_index;

/// The wait for the mount.
pub mod add_mount;

/// The scan of the registrations and what it settles.
pub mod add_registration;

/// One incomplete registration cleared through the recipe.
pub mod add_registration_clearing;

/// The lock the adopted registration owes.
pub mod add_registration_lock;

/// What the scan of the registrations reads.
pub mod add_registration_reads;

/// Why the route declined an add after its gate,
/// and the one line a person reads for it.
pub(crate) mod add_route_decline;

/// Which add the route serves,
/// and the facts every step uses.
pub mod add_route_gate;

/// The Git runner the fill's own restore steps start.
pub mod add_route_git;

/// The names one add chooses,
/// its request,
/// and the stop switch the guest arms use.
pub mod add_route_plan;

/// The slot the gate takes for a new clone,
/// and the two refusals a destination earns before the add writes.
mod add_slot_name_for_a_new_clone;

pub use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_capture_record_bound::{
    CAPTURE_HEADER,
    capture_bound,
};

pub use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_registration_reads::ScanInput;

pub use add_capture::{
    Capture,
    CaptureInput,
    CapturedEntry,
    CapturedIndex,
    CapturedKind,
    capture_the_source,
};

pub use add_capture_record::{
    encode_capture,
    parse_capture,
};

pub use add_capture_store::{
    capture_name,
    marker_name,
    publish_capture,
    read_capture,
    remove_capture,
};

pub use add_frozen_proof::prove_the_clone;

pub use add_git_words::{
    ROUTE_OPTIONS,
    person_lock_word,
    the_locked_add_words,
};

pub use add_registration::{
    Registration,
    ScanOutcome,
    scan_and_settle,
};

pub use add_route_gate::{
    CheckoutMount,
    RouteFacts,
    decide_the_routes_add,
    destination_is_the_routes_slot,
    the_routes_add,
};

pub use add_route_plan::{
    AddNames,
    STOP_STEPS,
    Stops,
    name_the_add,
    request_of,
};

pub use add_route_stop_after_variable::STOP_AFTER_VARIABLE;

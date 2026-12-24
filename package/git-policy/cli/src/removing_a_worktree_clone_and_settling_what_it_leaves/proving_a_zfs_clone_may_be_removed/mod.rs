//! The removal-side half of the ZFS worktree plan:
//! the lineage proof,
//! the inventory and bookmark rule,
//! and the persisted destruction plan.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `forced_act_traces.rs`:
//!   the folder a forced removal's detached child files its answer and its own lines in,
//!   which is the account's own record home and not the handler's `/run` folder.
//!
//! - `loss_names.rs`:
//!   the list of names a removal prints as lost.
//!
//! - `plan_refusal.rs`:
//!   why bytes are not a plan,
//!   and the sentence a person reads.
//!
//! - `plan_lines.rs`:
//!   the one line reader both halves of the parse share.
//!
//! - `plan_words.rs`:
//!   the header line,
//!   the eighteen keys in order,
//!   the five snapshot outcomes and the five head words.
//!
//! - `plan_bounds.rs`:
//!   the header and line bounds and the per-field widths they rest on.
//!
//! - `plan_name.rs`:
//!   the file's GUID name,
//!   a dataset's name and a snapshot's.
//!
//! - `plan_header_fields.rs`:
//!   the header region read into one plan's fields.
//!
//! - `plan_record.rs`:
//!   the plan's fields and its first write.
//!
//! - `plan_attempt_parse.rs`:
//!   one attempt region read into one line per attempt.
//!
//! - `plan_parse.rs`:
//!   the header completed into the plan's facts and the two halves joined.
//!
//! - `plan_reading.rs`:
//!   the two-stage file read and the folder and owner checks.
//!
//! - `removal_stop.rs`:
//!   every way the removal stops.
//!
//! - `removal_stop_after_the_unmount.rs`:
//!   the clause a stop carries once the clone has left its slot,
//!   and which stops keep their own words.
//!
//! - `plan_publication.rs`:
//!   the folder's creation and the one write a removal makes.
//!
//! - `plan_record_bytes.rs`:
//!   the bytes a plan publishes.
//!
//! - `removal_force.rs`:
//!   how many forces one command carried,
//!   counted the way Git counts them,
//!   and what each count passes.
//!
//! - `removal_inventory.rs`:
//!   the clone's live snapshots and bookmarks by kind,
//!   name,
//!   GUID,
//!   owning dataset and `createtxg`.
//!
//! - `removal_reads.rs`:
//!   the pool reads the proof makes,
//!   as a seam with one live implementation over the binding.
//!
//! - `origin_cleanup_attempt_counts.rs`:
//!   the clone and hold counts and the mark that block before any request.
//!
//! - `origin_cleanup_attempt_identity.rs`:
//!   the identity proof of the origin dataset and the recorded snapshot.
//!
//! - `origin_cleanup_attempt.rs`:
//!   the seven steps of one attempt.
//!
//! - `bookmark_rule.rs`:
//!   the decided rule `A: Live or planned`.
//!
//! - `the_layers_an_overlay_mount_names.rs`:
//!   the folders an overlay's mount table row names.
//!
//! - `who_keeps_a_refused_destroy_busy.rs`:
//!   the search of every process and mount table for who keeps a dataset the pool would not destroy.
//!
//! - `the_words_about_who_keeps_a_dataset_busy.rs`:
//!   the lines a person reads about what that search found and did not read.
//!
//! - `held_worktree_record.rs`:
//!   the record of a worktree whose clone a holder kept,
//!   its holders' process identities and words,
//!   and whether any recorded holder still runs.
//!
//! - `the_holder_lines_a_scan_prints.rs`:
//!   the names and record shapes one scan's holders print as.
//!
//! - `waiting_for_a_holder_to_leave.rs`:
//!   the short while a blocked removal asks again before it cancels.
//!
//! - `the_report_of_a_root_scan.rs`:
//!   what a refused unmount says about the holders root's scan named.
//!
//! - `fresh_holder_scan.rs`:
//!   the fresh all-namespace scan each destroy is preceded by.
//!
//! - `holder_pidfd.rs`:
//!   whether a holder process a scan saw has ended,
//!   learned from a pidfd.
//!
//! - `holder_report.rs`:
//!   one scan's answer as a report that names holders reads it.
//!
//! - `removal_clock.rs`:
//!   the three process facts a removal's plan records.
//!
//! - `removal_force_refusal_sentences.rs`:
//!   the sentences of the five refusals a force count decides.
//!
//! - `removal_forced_acts.rs`:
//!   the acts a removal does only because of a force,
//!   and the lines a person reads about them.
//!
//! - `a_stops_first_act.rs`:
//!   the words for what force did before a stop happened.
//!
//! - `removal_identities.rs`:
//!   the identities the add recorded,
//!   the origin-side inventory it recorded,
//!   and the registration's own identity.
//!
//! - `removal_records_end.rs`:
//!   the removal's own records,
//!   removed as the last witness.
//!
//! - `removal_resume_live_intent.rs`:
//!   whether a standing plan's clone still has the intent a removal may go on from.
//!
//! - `removal_settle.rs`:
//!   the Git settle of one removal.
//!
//! - `removal_slot_claim.rs`:
//!   the per-slot claim the whole order takes first and releases last,
//!   and what a release did.
//!
//! - `removal_report.rs`:
//!   the lines a finished removal prints.
//!
//! - `removal_snapshot_settlement.rs`:
//!   the names settled by their GUIDs and the amended plan a new own snapshot takes.
//!
//! - `removal_staging_folder.rs`:
//!   the folder a removal's unmount binds,
//!   made by the wrapper before it asks the handler for anything.
//!
//! - `removal_stop_sentences_for_the_holders.rs`:
//!   the two sentences a removal prints when a fresh scan still finds the clone held.
//!
//! - `the_clones_absence.rs`:
//!   the absence proof a head destroy's word rests on:
//!   the clone's name read back as its GUID,
//!   the parent dataset that pins it,
//!   and every child of that parent that could carry its GUID.
//!
//! - `the_clones_own_objects.rs`:
//!   the two facts that tell a clone's own objects from the history it inherited:
//!   the group each snapshot was made in,
//!   and the GUIDs the origin side's inventory recorded.
//!
//! - `lineage_proof.rs`:
//!   the three checks,
//!   the origin-side comparison and the refusal each makes.
//!
//! - `removal_entry_types.rs`:
//!   the entry's own vocabulary:
//!   its prepared inputs and proof,
//!   and what it does with a plan that stands.
//!
//! - `the_failed_acts_receipt_sentence.rs`:
//!   the sentence a person reads about a forced act that stopped short,
//!   and the one about a file that is no receipt.
//!
//! - `the_failed_acts_receipt_line.rs`:
//!   the one line a command prints about that act:
//!   the receipt the act's child filed,
//!   read under the plan's own two identities,
//!   and nothing stored.
//!
//! - `the_head_destroy_stop_sentences.rs`:
//!   the two sentences a head destroy's own refusal prints.
//!
//! - `the_lineage_refusal_sentences.rs`:
//!   the eight sentences of the refusals the proof makes before the first delete.
//!
//! - `the_lock_a_removal_refuses.rs`:
//!   the refusal a removal owes a lock whose words are not its add's.
//!
//! - `the_plan_writes_of_the_head.rs`:
//!   the plan writes a head destroy makes,
//!   what a refused one answers,
//!   and the stop that carries it beside the stop an arm took.
//!
//! - `removal_head_destroy.rs`:
//!   the head destroy with its absence proof.
//!
//! - `removal_head_destroy_the_act_asks_again.rs`:
//!   that destroy asked under the two numbers the forced act answers,
//!   which is the ask a mount's last reference can refuse.
//!
//! - `the_record_of_a_handed_on_removal.rs`:
//!   the small record one handed-on removal leaves under its slot's name,
//!   its two writes and its end,
//!   and the one line a command prints from it.
//!
//! - `the_scan_as_the_arm_asks_about_it.rs`:
//!   one fresh holder scan in the two shapes the forced arm is asked about:
//!   the rows it weighs,
//!   and the reads that left a namespace's mounts unknown.
//!
//! - `the_holder_refusals_before_the_unmount.rs`:
//!   the two positions a two-force removal asks the forced arm at before the clone leaves its slot:
//!   the read and every refusal it makes,
//!   before a person's lock is answered,
//!   and the endings in place of the holders that read passed,
//!   after the last refusal.
//!
//! - `the_self_cancelling_seam.rs`:
//!   what a removal that a holder stops asks of the answer that puts the clone back,
//!   and which stop points this build reaches.
//!
//! - `the_sentences_of_a_plan_write_and_the_unmount.rs`:
//!   the words of a refused plan write and of the clause that says the clone left its slot.
//!
//! - `the_settling_command_sentences.rs`:
//!   the two sentences that name the settling command of a slot whose clone is gone.
//!
//! - `the_slot_claim_sentences.rs`:
//!   the two sentences about who holds a slot's claim.
//!
//! - `removal_stop_sentences.rs`:
//!   the sentence each way of stopping prints.
//!
//! - `unmount_request.rs`:
//!   the removal intent and the verified answer.
//!
//! - `live_removal_unmount.rs`:
//!   the release answer to the removal's intent:
//!   step 7's property writer and wait.
//!
//! - `removal_entry_facts.rs`:
//!   the loss a standing plan records,
//!   the plan fields the first write carries,
//!   and the answer to a plan that names another clone.
//!
//! - `staged_unmount.rs`:
//!   the staging folder and its claim before an unmount request,
//!   and the cleanup after it,
//!   shared by a removal and an add's settle.
//!
//! - `removal_entry_unmount_and_plan.rs`:
//!   the steps after a removal's proof that change something outside this process:
//!   the staging folder the handler binds,
//!   the unmount and its verified answer,
//!   and the plan this run writes.
//!
//! - `removal_compare_clone_cleanup.rs`:
//!   the seam one whole removal asks to clear the comparison clone a proof left behind.
//!
//! - `removal_entry.rs`:
//!   the one order a removal's proof,
//!   intent,
//!   unmount and plan take,
//!   and every step of it that changes nothing.
//!
//! - `removal_completion_inputs.rs`:
//!   everything one whole removal drives,
//!   as named seams a control answers without a pool.
//!
//! - `removal_act_the_order_asks_for.rs`:
//!   the act's own caller,
//!   asked once by the order after the plan it hands the child and before the first destroy.
//!
//! - `removal_destruction.rs`:
//!   the deferred-origin check before every snapshot request,
//!   the batch those requests destroy,
//!   the fresh enumeration and the check before the head destroy,
//!   and the head destroy itself,
//!   asked under the two numbers the forced act answers.
//!
//! - `plan_names_and_states.rs`:
//!   the plan's names and the state each one's history ends on.
//!
//! - `removal_origin_of_an_unproved_clone.rs`:
//!   the one snapshot a destroyed clone's own `origin` property named,
//!   destroyed after that clone when no other clone depends on it.
//!
//! - `removal_origin_step.rs`:
//!   the answers removal origin step holds.
//!
//! - `removal_reading.rs`:
//!   the removal's read-only reading:
//!   what a removal would prove and lose,
//!   and the lines a command prints instead of writing.
//!
//! - `removal_self_cancelling_step.rs`:
//!   the one call each stop point makes,
//!   turned into the stop a removal ends in.
//!
//! - `removal_completion_holder_scan.rs`:
//!   the fresh all-namespace scan before each destroy,
//!   its holders and the reads it could not finish,
//!   and what two forces do with the holders a smaller count stops on.
//!
//! - `removal_settle_step.rs`:
//!   the Git settle of one removal,
//!   called only with the proof that this slot's clone is gone.
//!
//! - `removal_start_inputs.rs`:
//!   the seams one removal's start reads,
//!   and the two answers it can end in.
//!
//! - `removal_forced_start.rs`:
//!   where a forced removal starts past a plan it may not read.
//!
//! - `removal_resume.rs`:
//!   where a removal starts:
//!   a fresh entry,
//!   an adopted kept plan,
//!   or the head-gone path.
//!
//! - `the_snapshot_requests_of_the_head_present_path.rs`:
//!   the pass that settles the plan's names and sends its remaining snapshots,
//!   and the plan writes it makes.
//!
//! - `removal_completion_head_gone.rs`:
//!   the steps a removal takes when its plan's head word is already `gone`.
//!
//! - `removal_completion_owe.rs`:
//!   the removal whose mount-only holder leaves its destruction owed.
//!
//! - `removal_completion_head_present.rs`:
//!   the steps one removal takes while its clone still stands.
//!
//! - `retired_clone_mount.rs`:
//!   identify the exact mount a successful removal may retire from Cargo's history.
//!
//! - `removal_completion.rs`:
//!   the whole order from the plan to the report.
//!
//! - `removal_command_path.rs`:
//!   the whole removal over the live seams a person's command runs.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const proven = proveTheLineage(reads, recorded, requested);
//! const plan = proven.firstWrite(facts);
//! return enterTheRemoval(folder, plan);
//! ```
mod a_stops_first_act;

pub mod bookmark_rule;

pub mod forced_act_traces;

pub(crate) mod held_worktree_record;

pub mod fresh_holder_scan;
mod the_holder_lines_a_scan_prints;
mod the_report_of_a_root_scan;

mod waiting_for_a_holder_to_leave;

/// The folders an overlay's mount row names as its layers.
mod the_layers_an_overlay_mount_names;
/// The search for who keeps a refused dataset busy.
pub mod who_keeps_a_refused_destroy_busy;
/// The lines a person reads about what that search found.
mod the_words_about_who_keeps_a_dataset_busy;

pub mod holder_report;

pub mod lineage_proof;

pub mod loss_names;

pub mod plan_attempt_parse;

pub mod plan_bounds;

pub mod plan_header_fields;

pub mod plan_lines;

pub mod plan_name;

pub mod plan_names_and_states;

pub mod plan_parse;

pub mod plan_publication;

pub mod plan_reading;

pub mod plan_record;

pub mod plan_record_bytes;

pub mod plan_refusal;

pub mod plan_words;

pub mod removal_act_the_order_asks_for;

pub mod removal_clock;

pub mod removal_command_path;

pub mod removal_completion;

pub mod removal_completion_head_gone;

pub mod removal_completion_head_present;

/// The path of a removal whose destruction is owed until its mount has no copy.
mod removal_completion_owe;

/// Whether a holder process a scan saw has ended,
/// learned from a pidfd.
pub(crate) mod holder_pidfd;

pub mod removal_completion_holder_scan;

pub mod removal_compare_clone_cleanup;

pub mod removal_completion_inputs;

pub mod removal_destruction;

pub mod removal_entry;

pub mod removal_entry_facts;

mod removal_entry_types;

mod removal_entry_unmount_and_plan;
pub(crate) mod staged_unmount;

pub mod removal_force;

pub mod removal_force_refusal_sentences;

pub mod removal_forced_acts;

pub mod removal_forced_start;

pub mod removal_head_destroy;

mod removal_head_destroy_the_act_asks_again;

pub mod removal_identities;

pub mod removal_inventory;

mod removal_origin_of_an_unproved_clone;

pub mod removal_origin_step;

pub mod removal_reading;

pub mod removal_reads;

pub mod removal_records_end;

pub mod removal_report;

pub mod removal_resume;

pub mod removal_resume_live_intent;

pub mod removal_self_cancelling_step;

pub mod removal_settle;

pub mod removal_settle_step;

pub mod removal_slot_claim;

pub mod removal_snapshot_settlement;

pub mod removal_staging_folder;

pub mod removal_start_inputs;

pub mod removal_stop;

mod removal_stop_after_the_unmount;

pub mod removal_stop_sentences;

pub mod removal_stop_sentences_for_the_holders;

pub mod the_clones_absence;

pub mod the_clones_own_objects;

pub mod the_failed_acts_receipt_line;

pub mod the_failed_acts_receipt_sentence;

mod the_head_destroy_stop_sentences;

pub(crate) mod the_holder_refusals_before_the_unmount;

mod the_lineage_refusal_sentences;

pub mod the_lock_a_removal_refuses;

pub mod the_plan_writes_of_the_head;

pub(crate) mod the_record_of_a_handed_on_removal;

pub(crate) mod the_scan_as_the_arm_asks_about_it;

pub mod the_self_cancelling_seam;

mod the_sentences_of_a_plan_write_and_the_unmount;

mod the_settling_command_sentences;

mod the_slot_claim_sentences;

mod the_snapshot_requests_of_the_head_present_path;

pub mod live_removal_unmount;

pub mod unmount_request;

/// The plan every control of this folder starts from.
/// Never part of the release executable.
#[cfg(test)]
#[path = "plan_fixtures_tests.rs"]
pub(crate) mod fixtures;

/// The repository,
/// binding,
/// origin inventory and scripted pool the removal's controls drive.
/// Never part of the release executable.
#[cfg(test)]
#[path = "removal_fixtures_tests.rs"]
pub(crate) mod removal_fixtures;

/// The guest arm of this folder's piece,
/// compiled for tests only and run in the throwaway guest.
#[cfg(test)]
#[path = "removal_guest_arm_tests.rs"]
mod removal_guest_arm_tests;

/// The live pool and repository the guest arms build,
/// shared by both of them.
/// Never part of the release executable.
#[cfg(test)]
#[path = "removal_live_fixtures_tests.rs"]
pub(crate) mod removal_live_fixtures;

/// The guest arm of the resume:
/// a plan that stands beside a bookmark nothing explains,
/// once with no force,
/// once with one and once with two.
/// compiled for tests only and run in the throwaway guest.
#[cfg(test)]
#[path = "removal_resume_guest_arm_tests.rs"]
mod removal_resume_guest_arm_tests;

/// The guest arm of the destruction step,
/// compiled for tests only and run in the throwaway guest.
#[cfg(test)]
#[path = "removal_destruction_guest_arm_tests.rs"]
mod removal_destruction_guest_arm_tests;

/// The guest arm of the whole removal,
/// compiled for tests only and run in the throwaway guest.
#[cfg(test)]
#[path = "removal_completion_guest_arm_tests.rs"]
mod removal_completion_guest_arm_tests;

/// The seams a whole-removal control answers,
/// and the one call that runs the completion over the fixture.
/// Never part of the release executable.
#[cfg(test)]
#[path = "removal_completion_fixtures_tests.rs"]
pub(crate) mod removal_completion_fixtures;

/// The controls of the door two forces reach the forced arm by:
/// the count that asks it,
/// the count that does not,
/// and the two refusals that answer before it is asked anything.
/// Never part of the release executable.
#[cfg(test)]
#[path = "removal_completion_forced_arm_tests.rs"]
mod removal_completion_forced_arm;

pub use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::plan_folder_read::PLAN_HEADER;

pub use bookmark_rule::{
    Explanations,
    explanations_of,
    refuse_the_unexplained_bookmarks,
};

pub use fresh_holder_scan::{
    FreshHolderScan,
    TheLiveHolderScan,
};

pub use lineage_proof::{
    ObjectIdentity,
    ProvenIdentities,
    ProvenRemoval,
    prove_the_lineage,
};

pub use loss_names::NamesToBeLost;

pub use plan_bounds::{
    ATTEMPT_COUNT_MAXIMUM_DIGITS,
    ATTEMPT_LINE_MAXIMUM_BYTES,
    ERRNO_MAXIMUM_DIGITS,
    NUMBER_MAXIMUM_DIGITS,
    PLAN_HEADER_MAXIMUM_BYTES,
    SLOT_PATH_MAXIMUM_BYTES,
    ZFS_NAME_MAXIMUM_BYTES,
    header_field_maximum_bytes,
    line_bytes,
    plan_maximum_bytes,
    widest_attempt_line_bytes,
    widest_header_bytes,
};

pub use plan_name::{
    is_a_snapshot_of,
    is_dataset_name,
    is_snapshot_name,
};

pub use plan_parse::{
    PlanHeader,
    parse_plan,
    parse_plan_header,
};

pub use plan_publication::PlanFolder;

pub use plan_reading::{
    HEADER_LINE_COUNT,
    check_the_folder,
    check_the_record_owner,
    is_a_plan_entry,
    read_an_existing_plan,
    read_the_plan,
    read_the_plan_at,
    split_the_header,
};

pub use plan_record::{
    DestructionPlan,
    PlanAttempt,
    PlanFacts,
    PlanSnapshot,
    owner_text,
    target_hexadecimal,
};

pub use plan_refusal::{
    PlanRefusal,
    PlanRefusalCause,
};

pub use plan_words::{
    ATTEMPT_KEY,
    ATTEMPT_NAME_KEY,
    HeadWord,
    NO_ERRNO,
    NO_MOUNT_ID,
    PLAN_KEYS_IN_ORDER,
    SNAPSHOT_KIND,
    SnapshotOutcome,
};

pub use removal_clock::{
    RemovalClock,
    TheLiveClock,
};

pub use removal_command_path::{
    REMOVED_EXIT_CODE,
    TheRemovalAnswer,
    complete_the_bound_clones_removal,
};

pub use removal_completion::complete_the_removal;

pub use removal_completion_inputs::RemovalCompletion;

pub use removal_destruction::{
    DestructionUnderway,
    RemovalDestruction,
    destroy_the_removal,
};

pub use removal_entry::{
    EnteredRemoval,
    RemovalEntry,
    enter_the_removal,
};

pub use removal_force::RemovalForce;

pub use removal_forced_acts::ForcedActs;

pub use removal_head_destroy::{
    DatasetDestroyDevice,
    HeadDestroyed,
};

pub use removal_identities::{
    RecordedBinding,
    prove_the_adds_registration,
    read_the_origin_inventory,
    read_the_recorded_binding,
};

pub use removal_inventory::{
    LiveInventory,
    LiveObject,
};

pub use removal_reads::{
    LiveRemovalReads,
    RemovalPoolReads,
    whole_inventory,
};

pub use removal_records_end::{
    RecordsGone,
    remove_the_removal_records,
};

pub use removal_report::{
    OriginCleanupDone,
    TheRemovalDone,
};

pub use removal_resume::start_the_removal;

pub use removal_resume_live_intent::refuse_the_live_intent;

pub use removal_settle::{
    RegistrationSettle,
    SettleAnswer,
    SettleRequest,
    TheLiveSettle,
};

pub use removal_slot_claim::{
    ClaimEnd,
    RemovalClaim,
    release_at_the_last_step,
    take_the_removals_claim,
};

pub use removal_start_inputs::{
    TheStart,
    TheStartingRemoval,
};

pub use removal_stop::{
    BookmarkRefusalReason,
    RefusedBookmark,
    RemovalStop,
    WhatBecameOfTheClone,
};

pub use the_clones_absence::{
    CloneAbsence,
    the_clone_absence,
};

pub use the_plan_writes_of_the_head::ThePlanWriteThatFailed;

pub use the_self_cancelling_seam::{
    THE_ROLLBACK_STEPS,
    TheCancellationFailed,
    TheCancelledRemoval,
    TheRemovalCancelling,
    TheStopPoint,
    TheStoppedRemoval,
    is_the_handlers_rollback,
};

pub use live_removal_unmount::LiveRemovalUnmount;

pub use unmount_request::{
    ExpectedUnmount,
    RemovalIntent,
    RemovalUnmount,
    UnmountAnswer,
    UnmountProof,
    verify_the_answer,
};

/// The destruction plan a control plants,
/// published by the removal's own writer;
/// never part of the release executable,
/// and included by path in the binary controls' crate,
/// which cannot reach this one.
#[cfg(test)]
pub(crate) mod the_destruction_plan_a_control_plants;

/// One line of a planted plan's own snapshot,
/// for the controls that plant a history of more than a first write;
/// never part of the release executable,
/// and kept out of the binary controls' crate,
/// which plants a removal's first write and no history.
#[cfg(test)]
pub(crate) mod a_planted_plans_snapshot_line;

/// The controls of the plan helper above;
/// never part of the release executable,
/// and kept out of the binary controls' crate,
/// which plants plans through the same helper.
#[cfg(test)]
#[path = "the_destruction_plan_a_control_plants_tests.rs"]
pub(crate) mod the_destruction_plan_a_control_plants_tests;

/// What:
///  The btrfs fixture root a run states,
///  and the name it states the absence by,
///  shared by the controls that need a btrfs fixture.
/// Why:
///  A control that needs a btrfs file system and quietly returns passes a run in which it never ran,
///  so one file decides whether this host has one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // the-btrfs-fixture-root-a-run-states.ts: btrfsFixture(name), BTRFS_ABSENT_ACKNOWLEDGED_VARIABLE
/// ```
#[cfg(test)]
#[cfg(unix)]
pub(crate) mod the_btrfs_fixture_root_a_run_states;

pub mod origin_cleanup_attempt;

pub use origin_cleanup_attempt::{
    CleanupAttempt,
    CleanupOutcome,
    attempt_the_cleanup,
};

//! What:
//!  The forced arm of a ZFS worktree clone's removal:
//!  who the command's caller and its session are,
//!  which holders a forced removal spares,
//!  which holders it may end and which it refuses,
//!  what it reads before it ends anything,
//!  and every word it answers with.
//! Why:
//!  Plan step 17 builds,
//!  with `--force`,
//!  "the ending of the holders other than the caller and its session,
//!  once the owed measurement shows it
//!  works;
//!  the identification of the caller and its session among the holders"
//!  (`doc/planning/cli-git-zfs-worktree-implementation-plan.md`,
//!  "Step 17").
//!  The design is
//!  `doc/planning/cli-git-zfs-forced-removal-holders-ended-and-caller-spared-design.md`,
//!  accepted with its V10 answer "Stop that unit" by
//!  `doc/decision/cli-git-zfs-step-17-forced-and-cancelled-removal-designs-accepted.md`.
//!  Nothing in this folder ends a holder except the act's own caller and the child it detaches:
//!  `the_holders_a_force_ends.rs` asks the arm the crate root builds,
//!  and that arm's `before_the_removal_acts` weighs the holders a fresh scan named
//!  and ends the ones the table ends by ending their blockers,
//!  here or in a child of the command's own session.
//!  The refusals a read can make come first,
//!  through the same arm's `the_read_and_its_refusals_before_the_locks_answer`:
//!  a holder a read proves the removal cannot finish with refuses it while this removal has unmounted
//!  nothing at the slot and read no mount there,
//!  with a person's lock standing,
//!  no plan written and no process ended,
//!  and the endings come after the last of them,
//!  through that arm's `end_the_holders_the_read_passed`
//!  (`the_holder_refusals_before_the_unmount.rs`,
//!  of the removal's folder).
//!  A person's command reaches that caller,
//!  because the crate root builds the arm and threads it down every frame of the removal's own command path,
//!  and the seam's shapes live in `foundation`
//!  (`foundation/the_holders_a_forced_removal_hands_over.rs`):
//!  the removal's folder may not use this one,
//!  because this one already uses the removal's folder for its plan's shapes,
//!  and the crate's folder-uses rule tolerates that loop,
//!  and lets a round remove a use and never add one.
//!  Two forces are the count that reaches the arm,
//!  one force and none never do.
//!  What a person's two-force removal reaches is a holder ended through its own pin,
//!  a child of the command's own session that ends the holders the command may not and makes the rest of the removal,
//!  or a sentence that names every holder it ended and every one it could not.
//!  The endings the preflight would make are not built into the order:
//!  the structural stage and the unmount stage of one holder namespace answer no caller,
//!  and the guest arms are what shows the act against a real pool.
//!  No sentence of a release offers `--force`,
//!  and the cancelled removal and the `cancel-worktree-removal` command are the sibling design's and not built here.
//!  Every ending this folder would make is gated twice:
//!  by the evidence the probe rounds recorded for that kind of holder
//!  (`holder_endings.rs`),
//!  and by the constant that sizes its wait,
//!  which is set (`forced_arm_numbers.rs`).
//!  A kind the evidence does not show keeps the ending the decision gives it,
//!  and its row names the arm still owed;
//!  a kind the table does not end by ending its blockers is refused whole,
//!  and every other kind is ended through the signal stage.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `forced_removal_words.rs`:
//!   every word this arm writes or answers,
//!   the property names and the reserved file and directory suffixes.
//! - `forced_arm_numbers.rs`:
//!   the waits and the heartbeat this arm runs with,
//!   each a constant with the record its value rests on beside it.
//! - `process_session_record.rs`:
//!   one process record as the kernel prints it,
//!   the fields the caller's chain and the protected set are read from,
//!   and which read failures are a blind spot and which are a task that has gone.
//! - `caller_property.rs`:
//!   the caller property and the force property,
//!   their values and their reading.
//! - `the_values_the_intent_travels_with.rs`:
//!   the two values one `unmount` intent travels with,
//!   built from this process's own identity under the intent's nonce,
//!   and the sentence a read that could not be made answers.
//! - `caller_chain_walk.rs`:
//!   the walk from the command to the first process,
//!   the two checks each step makes,
//!   and the session leader and ancestors it proves for the request.
//! - `the_requesters_unit.rs`:
//!   the unit a removal's own control-group line names,
//!   the tasks the kernel lists in that unit's control group,
//!   and the refusal a line that names no unit answers.
//! - `the_never_end_set.rs`:
//!   the processes a forced removal spares in the set's two halves:
//!   the half no force count ends,
//!   which is the command itself,
//!   the first process,
//!   and every process above the requester's own unit,
//!   and the half the detached child ends,
//!   which is the tasks of that unit and of a group below it.
//! - `holder_scan_file.rs`:
//!   how root's finding reaches the account's wrapper:
//!   the second root-owned file beside the receipt,
//!   read under the request's own GUID and nonce,
//!   and the refusal a missing file is.
//! - `holder_scan_file_publish.rs`:
//!   the write of one scan's own text beside the receipt:
//!   the staging name,
//!   the bytes,
//!   and the rename over the dataset's own name.
//! - `receiver_closure.rs`:
//!   the mounts that receive an unmount's propagation,
//!   the kept receivers that have a mount at the slot,
//!   and the covered ones.
//! - `holder_endings.rs`:
//!   what this arm may do to each kind of holder,
//!   with the round that showed it or the refusal it answers instead.
//! - `holder_preflight.rs`:
//!   the reads a forced removal makes before it ends anything,
//!   and the refusal each incomplete or unusable answer is.
//! - `blocker_end.rs`:
//!   the signal stage:
//!   `SIGTERM` through a pin,
//!   a wait,
//!   then `SIGKILL` to the survivors while the caller still lives.
//! - `the_units_tasks_ended_where_the_stop_did_not.rs`:
//!   the stop's fallback for a locked holder that is this account's own unit:
//!   which of the three states the manager's stop was answered with,
//!   the unit's tasks ended through the signal stage,
//!   and the one read of the unit after the last signal.
//! - `namespace_owner.rs`:
//!   the user namespace that owns a mount namespace,
//!   and the read that tells a locked holder.
//! - `recorded_handle.rs`:
//!   the add's recorded handle of the slot's underlay,
//!   the two calls that take and reopen it,
//!   and a descriptor's mount id.
//! - `descriptor_calls.rs`:
//!   the descriptor-relative opens,
//!   creates,
//!   directory calls and the rename,
//!   which the act and the progress file both make.
//! - `the_childs_report.rs`:
//!   how one child's piece of the act ended,
//!   the mount table it read afterwards,
//!   the bounded text that carries them,
//!   and why no report came back.
//! - `mount_namespace_child.rs`:
//!   the single-threaded child that enters one holder namespace and runs one
//!   piece of the act there.
//! - `the_mount_table_the_act_reads.rs`:
//!   the kernel's mount table as the act reads it inside a holder's namespace,
//!   one row per mount and the topmost mount at a path.
//! - `the_namespace_listing.rs`:
//!   the kernel's own namespace calls the walk makes:
//!   the syscall and ioctl numbers,
//!   the two records they read and answer,
//!   one page of the listing and the rule that walks the pages,
//!   and one listed id as a namespace descriptor.
//! - `taskless_namespace_walk.rs`:
//!   the walk that finds a mount namespace no task holds:
//!   the kernel's own listing,
//!   the ids its tasks answer,
//!   the descriptor one listed id becomes,
//!   and the copy that namespace holds.
//! - `the_copy_taken_out_of_a_namespace.rs`:
//!   the shapes the act speaks in:
//!   one holder namespace's copy,
//!   what the structural stage left,
//!   what the unmount stage took out,
//!   why the act stopped,
//!   and the word a failed child's report becomes.
//! - `the_structural_stage.rs`:
//!   the act's first stage in both halves:
//!   prove the copy and the checkout's own mount,
//!   and for way 7 stop the parent propagating and make the directory.
//! - `the_unmount_stage.rs`:
//!   the act's second stage in both halves:
//!   take the copy out by the handle,
//!   or move it onto way 7's directory and unmount it there.
//! - `the_progress_file_lines.rs`:
//!   the five lines one progress file holds,
//!   with the writer that makes them and the reader that takes them apart.
//! - `removal_progress_file.rs`:
//!   one progress file's folder,
//!   whose request it answers and how often its counter moves,
//!   and the proof of the folder every read and write makes first.
//! - `the_progress_file_reads.rs`:
//!   what the wrapper reads out of a progress file,
//!   and whether a counter that stopped reads as a dead handler.
//! - `the_progress_file_writes.rs`:
//!   the first stage and the heartbeat that starts with it,
//!   one word per stage the act reaches,
//!   and the staging sibling every publish renames over the file.
//! - `forced_receipt.rs`:
//!   the receipt the act files for its own answer.
//! - `the_acts_journal_lines.rs`:
//!   the lines the design gives the handler's journal,
//!   which the records record makes the record of
//!   who a forced removal ended,
//!   and which this build puts in the report or the child's lines file,
//!   and files as one journal entry through `the_journal_entry_of_one_ending.rs`.
//! - `the_journal_entry_of_one_ending.rs`:
//!   the one journal entry an ending owes:
//!   the `blocker-ended` line as its message,
//!   one field per fact of that line,
//!   and the send that fails nothing,
//!   which both acts that print the line ask for it.
//! - `the_refusal_sentences.rs`:
//!   the sentences a forced removal prints.
//! - `the_recorded_set_a_forced_act_may_end.rs`:
//!   what the request records of the processes its child may end:
//!   one process by number and start time,
//!   the session and its leader,
//!   every ancestor,
//!   and the refusals a record that cannot be proved answers.
//! - `the_line_the_child_says_its_session_in.rs`:
//!   the one line the detached child writes to the parent that forked it:
//!   the session and the group it leads and the directory it changed to,
//!   or the call that stopped it,
//!   with the bound the parent reads it under and the handle the parent keeps.
//! - `the_acts_the_child_makes.rs`:
//!   what the child holds and does once the parent has handed it the request:
//!   the request's shapes,
//!   the constants that name where the child reads and goes,
//!   the bounded wait on its line,
//!   the two places a control can hold it,
//!   the session it starts,
//!   the act it makes,
//!   and the answer it files when a step stopped it.
//! - `the_detached_child.rs`:
//!   the parent's side of the fork:
//!   the two refusals it answers,
//!   the bound on the line the child says its session in,
//!   the reading of that line,
//!   and the two readings a control takes of this process.
//! - `the_tasks_a_holder_namespace_has.rs`:
//!   the tasks of one holder namespace,
//!   and which of them something shows to hold the clone through its working
//!   directory,
//!   its root,
//!   an open file or a mapping.
//! - `the_live_process_table.rs`:
//!   the live answer to one holder namespace's tasks:
//!   every thread group of one mount namespace,
//!   read from the kernel's own tree under the root the caller names.
//! - `the_tasks_the_act_weighs.rs`:
//!   every refusal a read of the holders can prove,
//!   and every task it proves the act may end,
//!   with no never-end set,
//!   requester or plan,
//!   which is what lets the removal ask it before it unmounts anything.
//! - `the_weighing_the_act_makes.rs`:
//!   the half that needs the plan:
//!   which half of the never-end set spares each task,
//!   and which of them the command may not end in place.
//! - `the_reads_inside_a_holder_namespace.rs`:
//!   the read of one holder namespace's mount table from inside it,
//!   which is one forked child per namespace,
//!   and the row that namespace shows at the slot.
//! - `the_sentence_of_a_refusal_of_the_read.rs`:
//!   the design's own sentence for each refusal of that read,
//!   the word it carries,
//!   and the one line that keeps the scan's own unfinished reads out of it.
//! - `the_holders_before_the_first_mount_call.rs`:
//!   the read an unmount turn makes before its first mount call:
//!   root's scan of the clone's dataset,
//!   the scan file published beside the receipt,
//!   and the read-only preflight over every holder namespace.
//! - `the_reads_of_one_process_of_the_commands_namespace.rs`:
//!   the reads one process of that namespace answers:
//!   the links its working directory,
//!   root and program are,
//!   the folders its descriptors,
//!   mappings and threads are listed in,
//!   the account its status names,
//!   and the table a socket's address is read from.
//! - `the_path_holders_the_commands_namespace_has.rs`:
//!   the words a path holder of the command's own mount namespace is spoken
//!   in:
//!   the read that showed it holding the clone,
//!   the row one holder is answered as,
//!   what one read of this account's processes came to,
//!   what those reads of one process say about the clone,
//!   and the mount point one path stands under.
//! - `the_path_holders_in_the_commands_namespace.rs`:
//!   the pass over this account's processes that finds those holders.
//! - `the_seams_of_a_stop.rs`:
//!   the six answers one stop of a locked holder's unit is built from,
//!   each a value a caller states in place of the release's own.
//! - `the_sentences_of_the_stops.rs`:
//!   the sentence for a unit this removal stopped,
//!   the one for a unit whose tasks it ended,
//!   and the sentence of each refusal the stop can make.
//! - `the_stop_of_one_locked_unit.rs`:
//!   the stop of a locked holder that is a service unit of this account's own user manager,
//!   the unit's name read again where the act names it to the manager,
//!   and the tasks ended where the stop did not end it.
//! - `the_stops_the_act_makes.rs`:
//!   the stop as the act asks it,
//!   its one release's seat,
//!   and the sentences a person reads when it cannot go on.
//! - `the_refusals_the_endings_make.rs`:
//!   the sentences an ending files when it is not made whole:
//!   the refusal of a request the signal stage could not serve,
//!   the two refusals of a holder a half or this command spares,
//!   the sentence of an act that ended some holders and not others,
//!   and the points of a holder's mounts they quote.
//! - `the_acts_shapes_and_endings.rs`:
//!   the signal stage the command's own act ends its weighed holders through,
//!   with the line a person reads and the `blocker-ended` line for each ending.
//! - `the_reasons_the_child_is_asked.rs`:
//!   why the act went on in a child of the command's own session,
//!   as one value of three shapes,
//!   the clause that says it and the one thing a person can do about the holder,
//!   and the weighing that reads it.
//! - `the_childs_act.rs`:
//!   the child that takes the act out of the command's session,
//!   rereads the plan the order wrote,
//!   ends the holders,
//!   makes the rest of the removal,
//!   and files the answer a person reads once the terminal is gone.
//! - `the_unit_a_two_force_removal_reads.rs`:
//!   the two answers of the command's own control-group file a two-force removal reads,
//!   the unit and the control group it spares,
//!   and the refusals a line that names no unit or could not be read answers.
//! - `the_refusals_before_the_clone_leaves_its_slot.rs`:
//!   the refusals the account's own reads make before the removal asks for the unmount:
//!   the unit guard,
//!   the command's own control group,
//!   a holder's record this account may not read,
//!   and a holder of a kind the table does not end.
//! - `the_act_the_removal_asks_for.rs`:
//!   the act's own caller:
//!   the unit read,
//!   the requester's own record,
//!   the request that ends the holders a fresh scan named,
//!   and the fork a holder of the command's own session asks for.
//! - `the_lines_of_the_endings_before_the_plan.rs`:
//!   the two lines one ending made before the plan leaves,
//!   built from the act's own sentence and its own `blocker-ended` line.
//! - `the_sentences_of_a_stop_before_the_plan.rs`:
//!   the sentences the act that ends the holders in place files when it stops before the plan,
//!   each with the lines of the tasks it could not weigh in front of it,
//!   and the sentence that names a holder this command may not end with the line a person runs again.
//! - `the_path_holders_the_command_ends.rs`:
//!   the path holders of the command's own namespace that a two-force removal ends before its plan,
//!   weighed against the never-end set,
//!   refused by name when the command may not end one,
//!   and answered with the act's own two lines for each ending it makes;
//!   the weighing and the ending are two answers,
//!   because the removal asks them at two positions.
//! - `the_holders_the_arm_ends_before_the_plan.rs`:
//!   the arm's whole work before the plan,
//!   at the two positions the order puts it in:
//!   the refusals a read can make before a person's lock is answered,
//!   and the endings of the holders that read passed,
//!   after the last refusal.
//! - `the_holders_a_force_ends.rs`:
//!   the arm this build answers a two-force removal with:
//!   its `the_read_and_its_refusals_before_the_locks_answer`,
//!   its `end_the_holders_the_read_passed`,
//!   its `before_the_removal_acts`,
//!   which asks the act's own caller,
//!   and the trait the removal's order reaches it by.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const forced = planTheForcedRemoval({ scan, callerProperty, forceProperty, tables });
//! forced.refusal; forced.namespaces;
//! ```

/// Every word this arm writes or answers.
pub mod forced_removal_words;

/// The waits and the heartbeat,
/// each a constant with the record its value rests on beside it.
pub mod forced_arm_numbers;

/// One process record and what a read failure proves.
pub mod process_session_record;

/// The caller property and the force property.
pub mod caller_property;

/// The two values one `unmount` intent travels with,
/// built from this process's own identity under the intent's nonce.
pub mod the_values_the_intent_travels_with;

/// The walk to the first process,
/// and the ancestors the request records.
pub mod caller_chain_walk;

/// The unit a removal's own control-group line names,
/// and its tasks.
pub mod the_requesters_unit;

/// The two halves of the processes a forced removal spares.
pub mod the_never_end_set;

/// How root's finding reaches the wrapper.
pub mod holder_scan_file;

/// The mounts an unmount reaches.
pub mod receiver_closure;

/// What this arm may do to each kind of holder.
pub mod holder_endings;

/// The reads before the first act,
/// and their refusals.
pub mod holder_preflight;

/// The signal stage.
pub mod blocker_end;

/// The stop's fallback for a locked holder that is this account's own unit.
pub mod the_units_tasks_ended_where_the_stop_did_not;

/// The user namespace that owns a mount namespace.
pub mod namespace_owner;

/// The add's recorded handle and the calls that take and reopen it.
pub mod recorded_handle;

/// The descriptor-relative calls the act and the progress file make.
pub mod descriptor_calls;

/// The report one child hands back.
pub mod the_childs_report;

/// The child that enters one holder namespace and runs one piece of the act.
pub mod mount_namespace_child;

/// The kernel's mount table as the act reads it.
pub mod the_mount_table_the_act_reads;

/// The kernel's own namespace calls the walk makes.
pub mod the_namespace_listing;

// What:     the walk that finds a mount namespace no task holds.
// Why:      the forced arm's own wiring is the step that takes it, and until then the folder publishes its pieces the
//           way it publishes every other one.
//
// In TS you'd write (pseudocode):
// ```ts
// import { findTheTasklessNamespacesHolding } from './tasklessNamespaceWalk.js';
// ```
pub mod taskless_namespace_walk;

/// Which tasks one holder namespace has,
/// and which of them something shows to hold the clone.
pub mod the_tasks_a_holder_namespace_has;

/// The shapes the act speaks in,
/// and the word a failed child's report becomes.
pub mod the_copy_taken_out_of_a_namespace;

/// The act's first stage,
/// in both halves.
pub mod the_structural_stage;

/// The act's second stage,
/// in both halves.
pub mod the_unmount_stage;

/// The five lines one progress file holds and the two halves of their grammar.
pub mod the_progress_file_lines;

/// One progress file,
/// and the proof of the folder every read and write makes first.
pub mod removal_progress_file;

/// What the wrapper reads out of a progress file.
pub mod the_progress_file_reads;

/// What the handler writes into a progress file.
pub mod the_progress_file_writes;

/// The receipt the act files for its own answer.
pub mod forced_receipt;

/// The lines the design gives the handler's journal,
/// which this build prints.
pub mod the_acts_journal_lines;

/// The one journal entry an ending owes,
/// which both acts that print the `blocker-ended` line file.
pub mod the_journal_entry_of_one_ending;

/// The sentences a forced removal prints.
pub mod the_refusal_sentences;

pub(crate) mod the_recorded_set_a_forced_act_may_end;

pub(crate) mod the_line_the_child_says_its_session_in;

pub(crate) mod the_detached_child;

/// What a control plants to hold a child of its own thread,
/// and the reading of this process's threads at the line of the fork:
/// a test-only file,
/// so it stands behind `#[cfg(test)]`
/// and outside the file list above,
/// as `the_test_modules_of_the_forced_removals_arm.rs` does.
#[cfg(test)]
pub(crate) mod the_holds_a_control_plants_for_the_child;

/// What the child holds and does once the parent has handed it the request:
/// the request's shapes,
/// the constants it reads by,
/// the bounded wait on its line,
/// the session it starts,
/// and the act it makes.
pub(crate) mod the_acts_the_child_makes;

/// The six answers one stop of a locked holder's unit is built from,
/// each a value a caller states.
pub(crate) mod the_seams_of_a_stop;

/// The sentences one stop of a locked holder's unit prints,
/// and the sentence of each refusal it can make.
pub(crate) mod the_sentences_of_the_stops;

/// The stop of one locked holder's unit,
/// the tasks ended where the stop did not end it,
/// and the sentence and the journal entry each of the two leaves.
pub(crate) mod the_stop_of_one_locked_unit;

/// The stop as the act asks it,
/// its release's seat,
/// and the release's own answers.
pub(crate) mod the_stops_the_act_makes;

/// The sentences an ending files when it is not made whole,
/// and the points of a holder's mounts they quote.
pub mod the_refusals_the_endings_make;

/// The shapes the act and its child share,
/// and the endings made in this command.
pub mod the_acts_shapes_and_endings;

/// The weighing of the holders one fresh scan named.
pub mod the_tasks_the_act_weighs;
pub mod the_weighing_the_act_makes;

/// The read of one holder namespace's mount table from inside that namespace,
/// which is one forked child per namespace.
pub(crate) mod the_reads_inside_a_holder_namespace;

/// The design's own sentence for each refusal that read makes.
pub(crate) mod the_sentence_of_a_refusal_of_the_read;

/// The read a forced removal's unmount turn makes before its first mount call:
/// root's holder scan,
/// the scan file it publishes,
/// and the read-only preflight over every holder namespace.
pub(crate) mod the_holders_before_the_first_mount_call;

/// The live answer to one holder namespace's tasks.
pub mod the_live_process_table;

/// The reads one process of the command's own namespace answers.
pub mod the_reads_of_one_process_of_the_commands_namespace;

/// The words a path holder of that namespace is spoken in,
/// and what one read of this account's processes came to.
pub mod the_path_holders_the_commands_namespace_has;

/// The pass that finds the path holders of the command's own namespace.
pub mod the_path_holders_in_the_commands_namespace;

/// Why the act went on in a child of the command's own session:
/// the three shapes of that reason,
/// the clause that says it,
/// and the weighing that reads it.
pub mod the_reasons_the_child_is_asked;

/// The child of the act's own session and the answer it files.
pub mod the_childs_act;

/// The unit a two-force removal spares,
/// and the refusal a manager's child answers.
pub mod the_unit_a_two_force_removal_reads;

/// The refusals a two-force removal makes from its own reads
/// before the clone leaves its slot.
pub(crate) mod the_refusals_before_the_clone_leaves_its_slot;

/// The act's own caller:
/// the unit read,
/// the request and the detached child.
pub mod the_act_the_removal_asks_for;

/// The two lines one ending made before the plan leaves.
pub mod the_lines_of_the_endings_before_the_plan;

/// The sentences the act that ends the holders in place files when it stops before the plan,
/// with the lines of the tasks it could not weigh in front of each.
pub mod the_sentences_of_a_stop_before_the_plan;

/// The path holders of the command's own namespace that a two-force removal ends before its plan.
pub mod the_path_holders_the_command_ends;

/// The arm's whole work before the plan:
/// the refusals,
/// the path holders of the command's own namespace,
/// and their endings.
pub mod the_holders_the_arm_ends_before_the_plan;

/// The holders a two-force removal reaches this folder by.
pub mod the_holders_a_force_ends;

/// The forced removal's test modules:
/// the guest arms' fixture,
/// what the stop's own answer becomes,
/// the phases a locked holder's unit gets,
/// and the arms themselves.
#[cfg(test)]
#[path = "the_test_modules_of_the_forced_removals_arm.rs"]
mod the_test_modules_of_the_forced_removals_arm;

/// The signal stage.
pub use blocker_end::{
    ASK,
    Blocker,
    EndResult,
    Endability,
    KILL,
    MOST_BLOCKERS_ONE_ACT_HOLDS,
    SignalStage,
    end_the_blockers,
    endability_of,
    endable_from,
};
/// The walk to the first process and the ancestors it proves.
pub use caller_chain_walk::{
    CallerChain,
    ChainRefusal,
    MOST_ANCESTORS_ASKED_FOR,
    walk_the_caller_chain,
};
/// The caller property and the force property.
pub use caller_property::{
    BOOT_ID_BYTES,
    CallerIdentity,
    CallerPropertyRefusal,
    ForceWordRefusal,
    MAXIMUM_CALLER_PROPERTY_BYTES,
    MAXIMUM_FORCE_PROPERTY_BYTES,
    caller_property_value,
    force_property_value,
    is_boot_id,
    parse_caller_property,
    parse_force_property,
};
/// The descriptor-relative calls the act and the progress file make.
pub use descriptor_calls::{
    create_at,
    make_directory_at,
    open_directory,
    open_directory_below,
    open_file_below,
    remove_directory_at,
    remove_entry_at,
    rename_at,
    sync_directory,
};
/// The waits and the heartbeat.
pub use forced_arm_numbers::{
    GIVE_UP_HEARTBEATS,
    HEARTBEAT_PERIOD,
    RefusedClock,
    STOP_WAIT,
    TERMINATION_WAIT,
    TimeoutWindow,
    the_stop_wait,
};
/// The receipt the act files for its own answer.
pub use forced_receipt::{
    FilingRefusal,
    TheActsAnswer,
    receipt_of,
    refusal_answer,
};

/// Every word this arm writes or answers.
pub use forced_removal_words::{
    CALLER_PROPERTY,
    DESTINATION_DIRECTORY_PREFIX,
    FAILED_STEP_MAXIMUM_BYTES,
    FORCE_PROPERTY,
    PROGRESS_FILE_SUFFIX,
    RefusalWord,
    SCAN_FILE_SUFFIX,
    Stage,
};
/// What this arm may do to each kind of holder.
pub use holder_endings::{
    Ending,
    HolderKind,
    IN_PLACE_SHOWN_BY,
    KindEvidence,
    LOCKED_NO_UNITS_TASKS_OWED,
    LOCKED_NO_UNITS_TASKS_SHOWN_BY,
    LOCKED_UNIT_SHOWN_BY,
    MOVE_SHOWN_BY,
    MissingKind,
    PATH_HOLDER_SHOWN_BY,
    TASKLESS_NOT_BUILT,
    TASKLESS_SHOWN_BY,
    THE_KINDS,
    ending_of,
    ends_blockers,
};
/// The reads before the first act,
/// and their refusals.
pub use holder_preflight::{
    ALockedNamespaceTheActEnds,
    ForcedPlan,
    ForcedRefusal,
    PreflightReads,
    Route,
    plan_the_forced_removal,
};
/// How root's finding reaches the wrapper.
pub use holder_scan_file::{
    ScanFile,
    ScanFileRefusal,
};
/// The child that enters one holder namespace and runs one piece of the act.
pub use mount_namespace_child::run_in;
/// The user namespace that owns a mount namespace.
pub use namespace_owner::{
    NamespaceOwner,
    OUR_USER_NAMESPACE,
    OwnerRefusal,
    identity_of,
    open_a_namespace,
    our_user_namespace,
    owner_of,
    read_the_owner,
};
/// One process record and what a read failure proves.
pub use process_session_record::{
    CommandWord,
    GROUP_FIELD,
    PARENT_FIELD,
    ProcessRecord,
    ReadOutcome,
    SESSION_FIELD,
    STARTED_FIELD,
    STAT_FIELDS,
    STATE_FIELD,
    cause_of,
    parse_process_record,
    read_process_record,
};
/// The mounts an unmount reaches.
pub use receiver_closure::{
    MountRow,
    NamespaceTable,
    Receiver,
    ReceiverSet,
    parent_of,
    plan_the_receivers,
};
/// The add's recorded handle and the calls that take and reopen it.
pub use recorded_handle::{
    HANDLE_RECORD_VERSION,
    HandleRefusal,
    MAXIMUM_HANDLE_BYTES,
    RecordedHandle,
    folder_facts,
    mount_id_of,
    name_the_handle,
    open_from_the_handle,
};
/// One progress file and its words.
pub use removal_progress_file::{
    ProgressFile,
    ProgressRefusal,
};
/// The walk that finds a mount namespace no task holds.
pub use taskless_namespace_walk::{
    TasklessNamespace,
    TasklessWalkRefusal,
    find_the_taskless_namespaces_holding,
    the_ids_no_task_holds,
    the_ids_this_machines_tasks_hold,
    the_table_of_namespace,
};
/// The lines the design gives the handler's journal,
/// which this build prints.
pub use the_acts_journal_lines::{
    ABlockersEnd,
    AClosingLine,
    ADestinationDirectory,
    AHolderNotEnded,
    APropagationChange,
    ARefusedNamespace,
    AStoppedUnit,
    AStructuralRefusal,
    AUnitsTasksEnded,
    LINE_PREFIX,
    TheActsJournal,
    as_a_block,
    dataset_word,
    quoted,
};
/// The report one child hands back.
pub use the_childs_report::{
    ActOutcome,
    ActReport,
    ChildRefusal,
    MAXIMUM_HEADER_BYTES,
};
/// The shapes the act speaks in and the word a failed child's report becomes.
pub use the_copy_taken_out_of_a_namespace::{
    CopyRefusal,
    DESTINATION_MODE,
    NamespaceCopy,
    Ready,
    WayOut,
};
/// The arm this build answers a two-force removal with,
/// whose table names each holder's kind and what that kind owes.
pub use the_holders_a_force_ends::TheForcedArmThisBuildHas;
/// The kernel's mount table as the act reads it.
pub use the_mount_table_the_act_reads::{
    row_of,
    rows_of,
    topmost_at,
};
/// The kernel's own namespace calls the walk makes.
pub use the_namespace_listing::{
    FILEID_NSFS,
    IDS_ONE_CALL_ASKS_FOR,
    IOCTL_READING,
    LISTNS_CURRENT_USER,
    LISTNS_SYSCALL,
    MNT_NAMESPACE_TYPE,
    NS_GET_ID,
    NS_GET_ID_NUMBER,
    NS_GET_ID_WIDTH,
    NS_ID_REQUEST_BYTES,
    NSFS_FILE_HANDLE_BYTES,
    NSIO,
    OUR_MOUNT_NAMESPACE,
    PageAnswer,
    TheCallsRefusal,
    open_by_the_id,
    pages_until_the_end,
    the_mount_namespaces_on_this_machine,
};
/// The two halves of the processes a forced removal spares.
pub use the_never_end_set::{
    FIRST_PROCESS_NUMBER,
    SparedBy,
};
/// The five lines one progress file holds.
pub use the_progress_file_lines::{
    MAXIMUM_PROGRESS_BYTES,
    PROGRESS_KIND,
    PROGRESS_VERSION,
    parse_progress,
    progress_text,
};
/// What the wrapper reads out of a progress file.
pub use the_progress_file_reads::ProgressReading;
/// What the handler writes into a progress file.
pub use the_progress_file_writes::ProgressWriting;
/// The sentences a forced removal prints.
pub use the_refusal_sentences::{
    TheHolder,
    WhatTheRemovalHasChanged,
    WhyNotStopped,
    a_holder_that_would_not_end,
    a_locked_holder,
    caller_holds_in_its_working_directory,
    the_callers_namespace_holds,
    the_refusal_text,
};
/// The unit a removal's own control-group line names,
/// its tasks,
/// and the refusal of a line that names one.
pub use the_requesters_unit::{
    CONTROL_GROUP_ROOT,
    NoUnitNamesThisCommand,
    OWN_CONTROL_GROUP_LINE,
    THE_LINE_LIMIT,
    THE_TASKS_FILE,
    THE_TASKS_LIMIT,
    THE_UNIT_ENDINGS,
    TheRequestersUnit,
    TheUnitOfTheLine,
    read_the_requesters_unit,
    the_tasks_the_kernel_lists,
    the_unit_the_line_names,
};
/// The act's first stage.
pub use the_structural_stage::make_the_way_ready;
// What:     the stop's fallback is named by its module path wherever a round reads it, so this folder re-exports none of
//           its names.
// Why:      eight more re-export lines here would put this file past the linter's own code-line limit, and the surface
//           guard reads each name at `the_units_tasks_ended_where_the_stop_did_not`, which is where a caller writes it.
//
// In TS you'd write (pseudocode):
// ```ts
// import { endTheUnitsTasks } from './theUnitsTasksEndedWhereTheStopDidNot.js';
// ```
/// The act's second stage.
pub use the_unmount_stage::take_the_copy_out;

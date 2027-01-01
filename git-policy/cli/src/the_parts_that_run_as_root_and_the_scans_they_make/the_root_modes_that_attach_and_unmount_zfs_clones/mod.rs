//! The root modes of the one wrapper executable,
//! and the sweep that attaches and unmounts the standing clone mounts.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `a_path_inside_a_printed_command.rs`:
//!   a path as the one word a shell reads back,
//!   for a command this program prints for a person to paste.
//!
//! - `event_filter_decision.rs`:
//!   the answer for one delivery,
//!   the reason it gives and the one line each answer is written as.
//!
//! - `event_identity.rs`:
//!   the pool and dataset one ZED delivery carries,
//!   read from the environment ZED builds for a zedlet.
//!
//! - `handler_mode_arguments_requests.rs`:
//!   what one invocation asks for,
//!   and the identities each mode that takes an argument is handed.
//!
//! - `mount_propagation_set.rs`:
//!   one mount's propagation as three flags,
//!   the five words the record carries for the sets the kernel can produce,
//!   and the reading of a table row's own tags.
//!
//! - `mount_descriptor_read.rs`:
//!   one mount's facts read from a descriptor by `statx(2)` and `statmount(2)`,
//!   with both mount numbers,
//!   the set,
//!   the peer group,
//!   the master and the three names.
//!
//! - `checkout_mount_checks.rs`:
//!   the five checks that prove which instance was read,
//!   and the table row that must describe the same mount.
//!
//! - `parent_scope.rs`:
//!   the pool and dataset the route's clone parent has,
//!   read from the one dataset name the configuration carries.
//!
//! - `event_filter_scope.rs`:
//!   the rule over those names,
//!   which reads and opens nothing.
//!
//! - `per_slot_root_claim.rs`:
//!   the root-owned directory of one claim file per slot,
//!   and the exclusive lock a sweep holds while it acts.
//!
//! - `propagation_calls.rs`:
//!   the kernel's acts behind one seam a control answers,
//!   the set being a `mount_setattr(2)` on the descriptor and never a path.
//!
//! - `propagation_words.rs`:
//!   the record's places,
//!   its version,
//!   kind and keys,
//!   the bound of every field and the derived file bound,
//!   the four outcome words and the words the `step` field carries.
//!
//! - `root_mode_names.rs`:
//!   the one start name and the group word,
//!   and the decision each start is read as.
//!
//! - `handler_install_paths.rs`:
//!   the paths one root-owned build serves,
//!   the checkout record's path,
//!   the words and the version line.
//!
//! - `root_mode_caller.rs`:
//!   the refusal a root mode answers a caller that is not root with.
//!
//! - `adopt_worktree_parent_mode.rs`:
//!   the administrator's adoption,
//!   decided by step 4's table and recorded here.
//!
//! - `shared_mounts_beneath.rs`:
//!   the exact count and the first four names of the shared mounts beneath the checkout,
//!   each in the kernel's own spelling.
//!
//! - `propagation_record.rs`:
//!   the record's fields and its one text.
//!
//! - `propagation_record_parse.rs`:
//!   the parser that reads that text back,
//!   and why a text is not a record this route wrote.
//!
//! - `propagation_record_file_refusals.rs`:
//!   why the record's directory or its file could not be used,
//!   with the sentence a person reads for each.
//!
//! - `propagation_record_file.rs`:
//!   the root-owned `0755` directory under `/run`,
//!   the `0644` record,
//!   the staging sibling and the one rename,
//!   and the read that proves what it reads.
//!
//! - `propagation_step_names.rs`:
//!   the checkout and dataset a caller resolved,
//!   the places,
//!   the answer and the refusal.
//!
//! - `propagation_step_records.rs`:
//!   the records the step files,
//!   the sentence a refusal says and the line a mode says.
//!
//! - `propagation_step.rs`:
//!   the step itself and its order.
//!
//! - `shutdown_unmount_answer.rs`:
//!   what one mount's turn did,
//!   what the whole pass did,
//!   and the lines it answers.
//!
//! - `shutdown_unmount_places.rs`:
//!   every place the pass reads and writes,
//!   and this boot's own identifier.
//!   - `standing_mount_source_call_refusal.rs`:
//!     The seccomp filter a control installs so the mount-source call answers nothing,
//!     and the statement a.
//!
//! - `sweep_attach_step_answers.rs`:
//!   what one attach step is asked,
//!   the answers it gives,
//!   and the step and errno each refusal is written as.
//!
//! - `sweep_attach_step_calls.rs`:
//!   the rollback's two calls and the one mount call,
//!   each as a seam a control answers.
//!
//! - `sweep_attach_step_rollback.rs`:
//!   the rollback of a mount the attach made that landed beside its slot,
//!   read back before it is reported as taken down.
//!
//! - `sweep_checkout_mount.rs`:
//!   the checkout's own mount,
//!   its dataset and its propagation,
//!   read from the kernel's table.
//!
//! - `sweep_clone_property_values.rs`:
//!   the values the design gives a clone's properties and its origin snapshot.
//!
//! - `sweep_configuration_refusal.rs`:
//!   why the sweep has no names to act on,
//!   one cause per finding.
//!
//! - `sweep_configuration.rs`:
//!   the names the sweep takes from the configuration and the mount table.
//!
//! - `propagation_step_before_a_sweep.rs`:
//!   the checkout's shared-propagation step at the head of the two modes that decide about attaches,
//!   and the seam a control hands its own step in through.
//!
//! - `sweep_configuration_refusal_words.rs`:
//!   the words a person reads for each cause,
//!   and the entries a configuration file can carry.
//!
//! - `sweep_dataset_facts.rs`:
//!   what one dataset the sweep reached says about itself.
//!
//! - `sweep_clone_refusals.rs`:
//!   why one child of the pinned parent is not a clone this sweep attaches,
//!   and the words each cause answers.
//!
//! - `sweep_clone_check.rs`:
//!   the checks one child of the pinned parent passes before it is attached.
//!
//! - `sweep_dataset_reader.rs`:
//!   the pool reads one sweep makes and the parent's child listing.
//!
//! - `holder_scan_mode.rs`:
//!   the all-namespace holder scan of one clone,
//!   which step 9 builds.
//!
//! - `record_checkout_mode_places.rs`:
//!   where one run reads and writes,
//!   with the installed places by default.
//!
//! - `record_checkout_mode_record.rs`:
//!   what the checkout record holds,
//!   the field a later run finds different,
//!   and the refusal each cause answers.
//!
//! - `mount_path_descendant_mode_refusals.rs`:
//!   why the mode mounted nothing,
//!   one variant per cause and the words each answers.
//!
//! - `mount_path_descendant_mode_properties.rs`:
//!   the properties an explicit mount is refused by,
//!   and the attributes a dataset's own properties resolve to.
//!
//! - `record_checkout_mode_paths_and_datasets.rs`:
//!   what a checkout's path and a dataset's name have to be.
//!
//! - `record_checkout_mode_record_file.rs`:
//!   the record as the file it is,
//!   its folder's proofs and the three lines an answer prints.
//!
//! - `mount_path_descendant_mode_plan.rs`:
//!   every proof the explicit mount makes before it acts,
//!   and the two answers a proved state gives.
//!
//! - `mount_path_descendant_mount_placement.rs`:
//!   the walk to the mountpoint through descriptors,
//!   and the mount placed on the folder that walk opened.
//!
//! - `mount_path_descendant_mode.rs`:
//!   the mode's own entry:
//!   where a run reads and the lines it answers.
//!
//! - `record_checkout_mode_record_comparison.rs`:
//!   the record the mode compares and writes,
//!   and the write a `--replace` token admits.
//!
//! - `record_checkout_mode.rs`:
//!   the checkout's path,
//!   dataset,
//!   GUID,
//!   container and pool,
//!   recorded under root control,
//!   and the GUID a legitimate restore replaces.
//!
//! - `shutdown_unmount_sources.rs`:
//!   the calls the pass makes,
//!   each a trait with a live implementation.
//!
//! - `shutdown_unmount_live_calls.rs`:
//!   the store and the device that pass opens when it first needs them.
//!
//! - `shutdown_unmount_request.rs`:
//!   one pass's places and calls as one value.
//!
//! - `unmountable_mounts.rs`:
//!   the mounts the pass may look at.
//!
//! - `one_mounts_checks.rs`:
//!   the comparisons that prove one mount is the clone's own at its slot.
//!
//! - `one_mounts_unmount.rs`:
//!   one mount's turn:
//!   its claim,
//!   its checks,
//!   its unmount and its busy answer.
//!
//! - `sweep_probe_refusals.rs`:
//!   why a run attaches nothing,
//!   one cause per finding,
//!   and the words each cause answers with.
//!
//! - `sweep_covered_entry.rs`:
//!   the checkout's covered entry read at a sweep's head:
//!   the account it must belong to,
//!   the verdict,
//!   and the refusal an entry that is not proved protected answers with.
//!
//! - `sweep_probe_record.rs`:
//!   this boot's identifier,
//!   the start probe's record for it and the fingerprint it must agree with.
//!
//! - `sweep_preconditions.rs`:
//!   what a run checks before any attach:
//!   the pool,
//!   the checkout,
//!   and the covered entry.
//!
//! - `the_boots_readiness.rs`:
//!   the withdrawal of this boot's record and what that record proves.
//!
//! - `shutdown_unmount_turn.rs`:
//!   the whole pass in the order the design gives.
//!
//! - `shutdown_unmount_mode.rs`:
//!   the shutdown unit's verified unmount,
//!   which runs the pass built beside it in `crate::worktree_clone_shutdown_unmount_pass`.
//!
//! - `sweep_first_attach.rs`:
//!   this boot's first attach,
//!   claimed after the key check and written before the receipt.
//!
//! - `sweep_standing_mount_source.rs`:
//!   one mount's source,
//!   asked of the kernel by the mount's unique number.
//!
//! - `sweep_standing_mounts_kernel_table.rs`:
//!   the kernel's mount table and the poll that says it changed,
//!   and the seam a control answers with a table it built.
//!
//! - `sweep_standing_mounts.rs`:
//!   whether a clone's own mount stands at its slot,
//!   from one polled read of the kernel's mount table and that one mount's source.
//!
//! - `sweep_attach_step.rs`:
//!   the attach step one clone goes through,
//!   and the answer an occupied slot gets before the attach.
//!
//! - `sweep_turn_context_and_outcome.rs`:
//!   what one clone's turn reads and writes,
//!   the outcome it answers with,
//!   and the step words a receipt names.
//!
//! - `sweep_intent_read_again.rs`:
//!   the clone's identity and intent read again under the claim,
//!   and whether the intent changed after the request a turn acted on.
//!
//! - `sweep_one_clone_answers.rs`:
//!   what one clone's turn files:
//!   a standing mount's `done` receipt,
//!   this boot's `first-attach` record,
//!   and the one receipt a request is answered with.
//!
//! - `sweep_refused_clone_answers.rs`:
//!   the answer to a clone the checks refused,
//!   and the receipt an unavailable key alone files.
//!
//! - `sweep_attach_answer.rs`:
//!   what one attach step's outcome files and answers.
//!
//! - `sweep_slot_first_observation.rs`:
//!   the slot's first observation:
//!   its record,
//!   its walk and its Git pointer.
//!
//! - `sweep_unmount_answers.rs`:
//!   the unmount arm's GUID read and refusal answer.
//!
//! - `sweeps_folder.rs`:
//!   the one root-owned folder the three records live in,
//!   made when a fresh boot has none and proved through its own descriptor.
//!
//! - `merge_lines.rs`:
//!   every line the device answers with,
//!   each naming what it did and who covers a request it left standing.
//!
//! - `pass_mark.rs`:
//!   the mark one trigger writes for a pass no pass has covered,
//!   whose presence is its whole meaning.
//!
//! - `run_claim.rs`:
//!   the route-wide run claim of one event-driven pass,
//!   taken without waiting.
//!
//! - `pass_budget_record.rs`:
//!   the boot clock window charged when a pass finishes.
//!
//! - `pass_budget_file.rs`:
//!   the complete account read and replaced under the run claim.
//!
//! - `pass_budget.rs`:
//!   the elapsed pass time rule applied before a mark is removed.
//!
//! - `sweep_progress_report.rs`:
//!   the claim,
//!   pending mark and charged window observed by doctor without changing any of them.
//!
//! - `merge_pass.rs`:
//!   the taker:
//!   one pass under the claim,
//!   one more for a mark,
//!   and the second claim attempt.
//!
//! - `write_boot_units_mode_refusals.rs`:
//!   why one boot-units write wrote nothing,
//!   one cause per variant and the words each answers.
//!
//! - `write_boot_units_mode_writing.rs`:
//!   one plan's files written under a root,
//!   the guard of the folder and the read that decides write,
//!   stand or differ.
//!
//! - `write_boot_units_mode.rs`:
//!   the mode's own entry:
//!   the record it reads and the files it writes or prints.
//!
//! - `origin_snapshot_mount_places.rs`:
//!   where one run keeps an origin snapshot mount's private folders and records,
//!   and the constants its paths and mount attributes are named by.
//!
//! - `origin_snapshot_mount_folders.rs`:
//!   the root-owned folders and paths an origin snapshot mount uses.
//!
//! - `origin_snapshot_mount_record.rs`:
//!   one record of an origin snapshot mount the handler made or began to make,
//!   its text and its reading.
//!
//! - `origin_snapshot_mount_calls.rs`:
//!   the kernel mount calls an origin snapshot mount makes.
//!
//! - `origin_snapshot_mount_request.rs`:
//!   the grammar and reading of one add's origin snapshot mount request.
//!
//! - `handler_mode_words.rs`:
//!   the mode words,
//!   the options each mode takes and the usage.
//!
//! - `handler_mode_argument_refusals.rs`:
//!   why one invocation is not a mode,
//!   and the words each cause answers.
//!
//! - `handler_mode_arguments_option_reads.rs`:
//!   each mode's options read,
//!   one mode at a time.
//!
//! - `handler_mode_arguments_write_boot_units_read.rs`:
//!   the boot-units write's checkout and its two flags,
//!   read in a file of their own.
//!
//! - `handler_mode_arguments.rs`:
//!   the mode word's read,
//!   and the words each mode takes.
//!
//! - `origin_snapshot_mount_proof.rs`:
//!   proving one origin snapshot mount request against the pool and answering with a receipt.
//!
//! - `origin_snapshot_mount_mount.rs`:
//!   mounting one origin snapshot for a request.
//!
//! - `origin_snapshot_mount_answers_unmount.rs`:
//!   answering one proved unmount request of an origin snapshot mount.
//!
//! - `origin_snapshot_mount_answers.rs`:
//!   answering and unmounting one origin snapshot mount request.
//!
//! - `origin_snapshot_mount_handler.rs`:
//!   the root half's work on an add's origin snapshot mount request:
//!   reconciling a mount left behind,
//!   and the doctor's lines.
//!
//! - `the_request_named_by_an_event.rs`:
//!   the one local mount or unmount request the cost decision may look at.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // the_root_modes_that_attach_and_unmount_zfs_clones/index.ts: one `export * from './file'` per module below.
//! ```
/// A path as the one word a shell reads back,
/// for a command this program prints for a person to paste.
pub mod a_path_inside_a_printed_command;

pub mod checkout_mount_checks;

pub mod mount_descriptor_read;

pub mod mount_propagation_set;

pub mod propagation_calls;

pub mod propagation_record;

pub mod propagation_record_file;

pub mod propagation_record_file_refusals;

pub mod propagation_record_parse;

pub mod propagation_step;

pub mod propagation_step_names;

pub mod propagation_step_records;

pub mod propagation_words;

pub mod shared_mounts_beneath;

/// The step's arm in a throwaway guest:
/// a real mount made shared,
/// shared and slave,
/// private,
/// slave and unbindable,
/// and a mount that is not the checkout's,
/// each driven through the step as root,
/// and then the accepted design's trigger measurement,
/// whose two rules decide whether the systemd trigger stays.
/// Never part of the release executable,
/// and it prints one `SKIPPED` line anywhere but the step's own guest.
#[cfg(all(test, target_os = "linux"))]
#[path = "propagation_guest_arms_tests.rs"]
mod guest_tests;

/// The fixture and the small helpers the step's guest arm shares across its phases:
/// the guest's pool,
/// its checkout dataset,
/// the table rows a phase reads,
/// and the lines a phase says.
/// Never part of the release executable.
#[cfg(all(test, target_os = "linux"))]
#[path = "propagation_guest_fixture_tests.rs"]
mod guest_fixture;

pub use checkout_mount_checks::{
    MountRefusal,
    check_the_facts,
    check_the_row,
};

pub use mount_descriptor_read::{
    DescriptorMount,
    MountReadFailure,
    read_the_mount,
};

pub use mount_propagation_set::{
    LONGEST_WORD,
    MountPropagation,
    PRIVATE_WORD,
    SHARED_AND_SLAVE_WORD,
    SHARED_WORD,
    SLAVE_WORD,
    UNBINDABLE_WORD,
};

pub use propagation_calls::{
    CallFailure,
    PropagationCalls,
    TheKernelsCalls,
};

pub use propagation_record::PropagationRecord;

pub use propagation_record_file::PropagationFile;

pub use propagation_record_file_refusals::PropagationFileRefusal;

pub use propagation_record_parse::{
    PropagationParseRefusal,
    parse_record,
};

pub use propagation_step::run_the_step;

pub use propagation_step_names::{
    CheckoutResolution,
    PropagationDone,
    PropagationPlaces,
    PropagationRefusal,
};

pub use propagation_words::{
    BENEATH_PATH_KEY,
    BENEATH_UNREAD,
    MAXIMUM_BENEATH_PATH_BYTES,
    MAXIMUM_BOOT_BYTES,
    MAXIMUM_CHECKOUT_PATH_BYTES,
    MAXIMUM_DATASET_BYTES,
    MAXIMUM_ERRNO_BYTES,
    MAXIMUM_NUMBER_BYTES,
    MAXIMUM_OUTCOME_BYTES,
    MAXIMUM_PROPAGATION_BYTES,
    MAXIMUM_SET_WORD_BYTES,
    MAXIMUM_STEP_BYTES,
    MAXIMUM_TIME_BYTES,
    NONE_WORD,
    PROPAGATION_DIRECTORY,
    PROPAGATION_DIRECTORY_MODE,
    PROPAGATION_KIND,
    PROPAGATION_MODE,
    PROPAGATION_NAME,
    PROPAGATION_VERSION,
    PropagationOutcome,
    PropagationStep,
    SHARED_MOUNTS_NAMED,
};

pub use shared_mounts_beneath::{
    SharedMountsBeneath,
    shared_mounts_beneath,
};

/// The places the pass reads and writes.
pub mod shutdown_unmount_places;

/// The calls the pass makes,
///  each a seam.
pub mod shutdown_unmount_sources;

/// One pass's places and calls as one value.
pub mod shutdown_unmount_request;

/// What one mount's turn and the whole pass answered.
pub mod shutdown_unmount_answer;

/// This boot's record,
///  its withdrawal,
///  and what it proves.
pub mod the_boots_readiness;

/// The mounts the pass may look at.
pub mod unmountable_mounts;

/// The comparisons that prove one mount.
pub mod one_mounts_checks;

/// One mount's whole turn.
pub mod one_mounts_unmount;

/// The whole pass in the design's order.
pub mod shutdown_unmount_turn;

/// The values the folder's value tests state,
///  never part of the release executable.
#[cfg(test)]
pub(crate) mod shutdown_unmount_pass_test_fixture_values;

/// The doubles the folder's value tests share,
///  never part of the release executable.
#[cfg(test)]
pub(crate) mod shutdown_unmount_pass_test_doubles;

pub use shutdown_unmount_answer::PassOutcome;

pub use shutdown_unmount_places::ShutdownUnmountPlaces;

pub use shutdown_unmount_request::ShutdownUnmountRequest;

pub use shutdown_unmount_sources::{
    HolderScanning,
    LiveDatasetGuids,
    LiveHolderScans,
    LiveSlotLookups,
    LiveWorktreesFolder,
    SlotLookups,
    WorktreesFolder,
};

pub use shutdown_unmount_turn::run_the_pass;

/// The one start name and the group word,
/// and the decision each start is read as.
pub mod root_mode_names;

/// The paths one root-owned build serves,
/// the checkout record's path,
/// the words and the version line.
pub mod handler_install_paths;

/// The mode words,
/// the options each mode takes and the usage text.
pub mod handler_mode_words;

/// Why one invocation is not a mode,
/// and the words each cause answers.
pub mod handler_mode_argument_refusals;

/// What one invocation asks for,
/// and the identities each mode that takes an argument is handed.
pub mod handler_mode_arguments_requests;

/// Each mode's options read,
/// one mode at a time.
pub mod handler_mode_arguments_option_reads;

/// The boot-units write's checkout and its two flags,
/// read in a file of their own.
pub mod handler_mode_arguments_write_boot_units_read;

/// The mode word's read,
/// and the words each mode takes.
pub mod handler_mode_arguments;

/// The refusal a root mode answers a caller that is not root with.
pub mod root_mode_caller;

/// The unmount arm's GUID read and refusal answer.
pub(crate) mod sweep_unmount_answers;

/// What one clone's turn reads and writes,
/// the outcome it answers with,
/// and the step words a receipt names.
pub mod sweep_turn_context_and_outcome;

/// What one clone's turn files.
pub mod sweep_one_clone_answers;

/// The answer to a clone the checks refused.
pub mod sweep_refused_clone_answers;

/// What one attach step's outcome files and answers.
pub mod sweep_attach_answer;

/// The clone's identity and intent read again under the slot's claim.
pub mod sweep_intent_read_again;

/// The slot's first observation:
/// its record,
/// its walk and its Git pointer.
pub mod sweep_slot_first_observation;

/// The checkout's shared-propagation step,
/// which both modes that decide about attaches run at their head,
/// and the seam a control hands its own step in through.
pub(crate) mod propagation_step_before_a_sweep;

/// The checkout's own mount,
/// its dataset and its propagation.
pub mod sweep_checkout_mount;

/// Why the sweep has no names to act on,
/// one cause per finding.
pub mod sweep_configuration_refusal;

/// The names the sweep takes from the configuration and the mount table.
pub mod sweep_configuration;

/// The words a person reads for each cause,
/// and the entries a configuration file can carry.
pub mod sweep_configuration_refusal_words;

/// What one dataset the sweep reached says about itself.
pub mod sweep_dataset_facts;

/// The checks one child of the pinned parent passes before it is attached.
pub mod sweep_clone_check;

/// The values the design gives a clone's properties and its origin snapshot.
pub mod sweep_clone_property_values;

/// Why one child of the pinned parent is not a clone this sweep attaches.
pub mod sweep_clone_refusals;

/// The pool reads one sweep makes and the parent's child listing.
pub mod sweep_dataset_reader;

/// This boot's first attach,
/// claimed after the key check and written before the receipt.
pub mod sweep_first_attach;

/// One mount's source,
/// asked of the kernel by the mount's unique number.
pub mod sweep_standing_mount_source;

/// The kernel's mount table and the poll that says it changed,
/// and the seam a control answers with a table it built.
pub mod sweep_standing_mounts_kernel_table;

/// Whether a clone's own mount stands at its slot,
/// from one polled read of the kernel's mount table and that one mount's source.
pub mod sweep_standing_mounts;

/// What one attach step is asked and the answers it gives,
/// with the step and errno each refusal is written as.
pub mod sweep_attach_step_answers;

/// The rollback's two calls and the one mount call,
/// each as a seam a control answers.
pub mod sweep_attach_step_calls;

/// The rollback of a mount the attach made that landed beside its slot.
pub mod sweep_attach_step_rollback;

/// The attach step one clone goes through,
/// and the answer an occupied slot gets before the attach.
pub mod sweep_attach_step;

/// The seccomp filter a control installs so the mount-source call answers nothing,
/// and the statement a run makes about its containers' profile,
/// never in the release build.
#[cfg(all(test, target_os = "linux"))]
pub(crate) mod standing_mount_source_call_refusal;

/// Why a run attaches nothing,
/// one cause per finding,
/// and the words each cause answers with.
pub mod sweep_probe_refusals;

/// The start probe's record for this boot and the standing it carries.
pub mod sweep_probe_record;

/// The checkout's covered entry read at a sweep's head.
pub mod sweep_covered_entry;

/// What a run checks before any attach.
pub mod sweep_preconditions;

/// The shutdown unit's verified unmount.
pub mod shutdown_unmount_mode;

/// The two calls of that pass this build opens late.
mod shutdown_unmount_live_calls;

/// The all-namespace holder scan of one clone,
/// and the line that counts what it found.
pub mod holder_scan_mode;

/// The administrator's adoption of a replacement parent folder.
pub mod adopt_worktree_parent_mode;

/// Where one run keeps an origin snapshot mount's private folders and records.
pub(crate) mod origin_snapshot_mount_places;

/// The root-owned folders and paths an origin snapshot mount uses.
pub(crate) mod origin_snapshot_mount_folders;

/// One record of an origin snapshot mount the handler made or began to make.
pub(crate) mod origin_snapshot_mount_record;

/// The kernel mount calls an origin snapshot mount makes.
pub(crate) mod origin_snapshot_mount_calls;

/// The grammar and reading of one add's origin snapshot mount request.
pub(crate) mod origin_snapshot_mount_request;

/// Proving one origin snapshot mount request against the pool and answering with a receipt.
pub(crate) mod origin_snapshot_mount_proof;

/// Mounting one origin snapshot for a request.
pub(crate) mod origin_snapshot_mount_mount;

/// Answering one proved unmount request of an origin snapshot mount.
pub(crate) mod origin_snapshot_mount_answers_unmount;

/// Answering and unmounting one origin snapshot mount request.
pub(crate) mod origin_snapshot_mount_answers;

/// The root half's origin snapshot mount request,
/// its reconcile and the doctor's lines.
pub(crate) mod origin_snapshot_mount_handler;

/// The named clone's possible unanswered request.
pub(crate) mod the_request_named_by_an_event;

/// What the checkout record holds,
/// the field a later run finds different and why the mode recorded nothing.
pub mod record_checkout_mode_record;

/// The record as the file it is:
/// its read,
/// its write and its folder's proofs.
pub mod record_checkout_mode_record_file;

/// Where one run reads and writes,
/// with the installed places by default.
pub mod record_checkout_mode_places;

/// What a checkout's path and a dataset's name have to be.
pub mod record_checkout_mode_paths_and_datasets;

/// The record the mode compares and writes,
/// and the write a `--replace` token admits.
pub mod record_checkout_mode_record_comparison;

/// The checkout's path,
/// dataset,
/// GUID,
/// container and pool,
/// and the GUID a legitimate restore replaces.
pub mod record_checkout_mode;

/// Why the `mount-path-descendant` mode mounted nothing,
/// one variant per cause and the words each answers.
pub mod mount_path_descendant_mode_refusals;

/// The properties an explicit mount is refused by,
/// and the attributes a dataset's own properties resolve to.
pub mod mount_path_descendant_mode_properties;

/// Every proof the explicit mount makes before it acts.
pub mod mount_path_descendant_mode_plan;

/// The walk to the mountpoint and the mount placed on it.
pub mod mount_path_descendant_mount_placement;

/// One nested dataset mounted beneath the recorded checkout.
pub mod mount_path_descendant_mode;

/// Why one boot-units write wrote nothing,
/// one cause per variant and the words each answers.
pub mod write_boot_units_mode_refusals;

/// One plan's files written under a root,
/// the guard of the folder and the read that decides write,
/// stand or differ.
pub mod write_boot_units_mode_writing;

/// The route's boot and shutdown units written at the paths systemd reads,
/// or printed and nothing written.
pub mod write_boot_units_mode;

/// The per-slot claim every sweep takes before it acts on a clone.
pub mod per_slot_root_claim;

/// The one start name's decisions,
/// which read the module the pin holds line for line,
/// so the module itself carries no test declaration.
#[cfg(all(test, target_os = "linux"))]
#[path = "root_mode_names_tests.rs"]
mod root_mode_names_tests;

/// The propagation step a control hands to the two modes' controls:
/// a fixture record place,
/// a stated boot,
/// and the step's acts answered from a script;
/// never part of the release executable.
#[cfg(test)]
#[path = "the_propagation_step_a_control_answers_tests.rs"]
pub(crate) mod the_propagation_step_a_control_answers_tests;

pub use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::handler_mode_argument_refusals::ArgumentRefusal;

/// The mode grammar,
/// its refusal and the requests the modes take.
pub use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::handler_mode_arguments_requests::{
    AdoptRequest,
    HandlerMode,
    HolderScanInvocation,
    MountPathDescendantRequest,
    RecordCheckoutRequest,
    WriteBootUnitsRequest,
};

/// The administrator's adoption and why it recorded nothing.
pub use adopt_worktree_parent_mode::AdoptFailure;

/// The paths one root-owned build serves,
/// the checkout record's path,
/// the words and the version line.
pub use handler_install_paths::{
    CHECKOUT_RECORD_PATH,
    CONFIGURATION_PATH,
    ROOT_MODE_INSTALL_PATH,
    ZEDLET_INSTALL_PATH,
    root_modes_name,
    version_line,
};

/// The per-slot claim and its refusal.
pub use per_slot_root_claim::{
    ClaimRefusal,
    HeldSlotClaim,
    SLOT_CLAIM_DIRECTORY,
    SlotClaimDirectory,
};

/// One tmpfs mounted at a fixture slot,
/// and a standing-mount reader whose table names it as a clone's own mount;
/// never part of the release executable.
#[cfg(test)]
#[cfg(target_os = "linux")]
pub(crate) mod standing_slot_mounts;

/// The two names one ZED delivery carries.
pub mod event_identity;

/// The two names the route's clone parent has.
pub mod parent_scope;

/// What the filter decided,
/// why,
/// and the line each answer is written as.
pub mod event_filter_decision;

/// The rule that decides one delivery.
pub mod event_filter_scope;

/// What the filter decided and the line it is written as.
pub use event_filter_decision::{
    DroppedWhy,
    FilterDecision,
    PassedWhy,
};

/// The rule over one delivery's names.
pub use event_filter_scope::decide_about_the_event;

/// The absent name a delivery can carry.
pub use event_identity::EventIdentity;

/// The names the route's clone parent has.
pub use parent_scope::ParentScope;

/// The one root-owned folder the device's records live in.
pub mod sweeps_folder;

/// The mark a trigger writes for a pass no pass has covered.
pub mod pass_mark;

/// The route-wide run claim of one event-driven pass.
pub mod run_claim;

/// Every line the device answers with.
pub mod merge_lines;

/// The window of completed passes and its one-line record.
pub(crate) mod pass_budget_record;

/// The sweep folder's account of elapsed pass time.
pub(crate) mod pass_budget_file;

/// The budget decision and the charge for a completed pass.
pub(crate) mod pass_budget;

/// The sweep records read once for the doctor's readiness details.
pub(crate) mod sweep_progress_report;

/// The taker:
/// one pass,
/// one more for a mark,
/// and the second claim attempt.
pub mod merge_pass;

/// The taker and the most passes one invocation runs.
pub use merge_pass::{
    MOST_PASSES,
    run_a_merge_pass,
};

/// The look for the mark.
pub use pass_mark::{
    MarkReading,
    the_mark_is_there,
};

/// The claim one event-driven pass holds.
pub use run_claim::{
    ClaimAnswer,
    HeldRunClaim,
    take_the_run_claim,
};

/// The folder the device's records live in,
/// and the mark's name and the one line it holds.
pub use sweeps_folder::{
    PASS_MARK_MODE,
    PASS_MARK_NAME,
    PASS_MARK_TEXT,
    RUN_CLAIM_PREFIX,
    SWEEPS_FOLDER,
    SWEEPS_FOLDER_MODE,
    SweepsFolder,
};

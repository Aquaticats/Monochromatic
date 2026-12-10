//! The root modes of the one wrapper executable, and the sweep that attaches and unmounts the standing clone mounts.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `a_path_inside_a_printed_command.rs`:
//!   a path as the one word a shell reads back,
//!   for a command this program prints for a person to paste.
//! - `mount_propagation_set.rs`:
//!   one mount's propagation as three flags,
//!   the five words the record carries for the sets the kernel can produce,
//!   and the reading of a table row's own tags.
//! - `mount_descriptor_read.rs`:
//!   one mount's facts read from a descriptor by `statx(2)` and
//!   `statmount(2)`,
//!   with both mount numbers,
//!   the set,
//!   the peer group,
//!   the master and the three names.
//! - `checkout_mount_checks.rs`:
//!   the five checks that prove which instance was read,
//!   and the table row that must describe the same mount.
//! - `propagation_calls.rs`:
//!   the kernel's acts behind one seam a control answers,
//!   the set being a `mount_setattr(2)` on the descriptor and never a path.
//! - `propagation_words.rs`:
//!   the record's places,
//!   its version,
//!   kind and keys,
//!   the bound of every field and the derived file bound,
//!   the four outcome words and the words the `step` field carries.
//! - `shared_mounts_beneath.rs`:
//!   the exact count and the first four names of the shared mounts beneath
//!   the checkout,
//!   each in the kernel's own spelling.
//! - `propagation_record.rs`:
//!   the record's fields and its one text.
//! - `propagation_record_parse.rs`:
//!   the parser that reads that text back,
//!   and why a text is not a record this route wrote.
//! - `propagation_record_file_refusals.rs`:
//!   why the record's directory or its file could not be used,
//!   with the sentence a person reads for each.
//! - `propagation_record_file.rs`:
//!   the root-owned `0755` directory under `/run`,
//!   the `0644` record,
//!   the staging sibling and the one rename,
//!   and the read that proves what it reads.
//! - `propagation_step_names.rs`:
//!   the checkout and dataset a caller resolved,
//!   the places,
//!   the answer and the refusal.
//! - `propagation_step_records.rs`:
//!   the records the step files,
//!   the sentence a refusal says and the line a mode says.
//! - `propagation_step.rs`:
//!   the step itself and its order.
//! - `shutdown_unmount_answer.rs`:
//!   what one mount's turn did,
//!   what the whole pass did,
//!   and the lines it answers.
//! - `shutdown_unmount_places.rs`:
//!   every place the pass reads and writes,
//!   and this boot's own identifier.
//! - `shutdown_unmount_sources.rs`:
//!   the calls the pass makes,
//!   each a trait with a live implementation.
//! - `shutdown_unmount_request.rs`:
//!   one pass's places and calls as one value.
//! - `the_boots_readiness.rs`:
//!   the withdrawal of this boot's record and what that record proves.
//! - `unmountable_mounts.rs`:
//!   the mounts the pass may look at.
//! - `one_mounts_checks.rs`:
//!   the comparisons that prove one mount is the clone's own at its slot.
//! - `one_mounts_unmount.rs`:
//!   one mount's turn:
//!   its claim,
//!   its checks,
//!   its unmount and its busy answer.
//! - `shutdown_unmount_turn.rs`:
//!   the whole pass in the order the design gives.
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

/// The fixture and the small helpers the step's guest arm shares across its
/// phases:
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

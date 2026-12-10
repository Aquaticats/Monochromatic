//! What:
//!  The account companion of the ZFS add route:
//!  the small user-namespace check the add's preflight runs before its first
//!  write,
//!  inside the wrapper's own executable,
//!  with its deadline,
//! its printed skip and its printed refusals.
//! Why:
//!  The project chose "Root plus account companion" for Q6:
//!  the account runs the companion before each managed add,
//!  the root probe stays the only evidence about the dataset mount path,
//!  and the companion never touches ZFS,
//! the key path or `/dev/zfs`
//!  (`doc/decision/cli-git-zfs-start-probe.md`,
//! Q6 and Q-a).
//!  A host that refuses it a user namespace,
//!  the capabilities inside one,
//!  or a mount the setup makes prints one skip line and the add goes ahead;
//!  every other failure refuses that add's managed attach and leaves the slot
//!  to the reflink or ordinary Git route.
//!  It runs in the wrapper's one executable rather than as a second program,
//!  because the project's one-program rule bars another executable,
//! and a
//!  re-exec of the wrapper is barred by its no-self-invocation rule.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `companion_calls.rs`: The calls the companion's child makes, the word each is named by, and the one value a failed call.
//! - `companion_deadline.rs`: The bound the companion's parent puts on its child, and the margin that covers the range its.
//! - `companion_descriptor_calls.rs`: The descriptor calls the companion's child makes: the no-crossing walk, the file-system context of.
//! - `companion_file_calls.rs`: The file and mount calls the companion's child makes: opening and writing the two mapping files.
//! - `companion_mount_calls.rs`: The mount calls the companion's child makes inside its own namespaces: the private propagation of.
//! - `companion_mount_table.rs`: The mount facts the companion reads back: one descriptor's mount ID from the kernel's own `fdinfo`.
//! - `companion_process_calls.rs`: The process calls the companion's parent makes: the pipe, the fork with its bounded retry, the.
//! - `companion_scratch.rs`: The run's scratch directory under the account's runtime directory: the folder the caller resolves.
//! - `companion_settings.rs`: The three settings the skip line prints, as this host answers them.
//! - `companion_steps.rs`: The account companion's steps, in the order its child runs them, the word each step is named by.
//! - `companion_buffers.rs`: Every name and every line the companion's child writes, built in the parent before the fork.
//! - `companion_child_tree.rs`: The scratch tree the companion's child owns inside its own tmpfs: the slot, the move target and the.
//! - `companion_child_controls.rs`: The four refusal controls the companion runs inside the tree it owns, each of which must refuse and.
//! - `companion_lines.rs`: What one companion run means for the add, and the lines a person reads: the skip, the failed arm.
//! - `companion_records.rs`: One step's record on the companion child's status pipe, its fixed byte layout, and the parent's.
//! - `companion_child_attach.rs`: The companion's descriptor attach onto its own slot, the mount facts read back after it, and the.
//! - `companion_child.rs`: The companion's child: its own process group and parent-death signal, its descriptor sweep, every.
//! - `companion_test_switch.rs`: The one test-only switch the companion reads, and the test deadline beside it.
//! - `group_drop_probe.rs`:
//!   the probe,
//!   the child,
//!   its bounded wait and what an answer means.
//! - `group_drop_report_line.rs`:
//!   the four lines a skipped drop prints,
//!   its settings and its remedies.
//! - `companion_parent.rs`: One companion run, as the add's preflight makes it: the scratch directory, the buffers, the fork.
//! - `companion_parent_run.rs`
//! - `companion_parent_verdict.rs`
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! if (!beforeTheAdd().theManagedAttachGoesAhead()) return null; // the slot takes the reflink or Git route
//! ```

/// Every name and line the child writes.
pub mod companion_buffers;
/// The calls a record can name.
pub mod companion_calls;
/// The child's sequence.
pub mod companion_child;
/// The attach and the second child.
pub mod companion_child_attach;
/// The four refusal controls.
pub mod companion_child_controls;
/// The scratch tree and the walk to the slot.
pub mod companion_child_tree;
/// The bound the parent enforces.
pub mod companion_deadline;
/// The walk,
/// the attach and the two moves.
pub mod companion_descriptor_calls;
/// The file and identity calls.
pub mod companion_file_calls;
/// The verdict and its lines.
pub mod companion_lines;
/// The namespace,
/// tmpfs,
/// bind and unmount calls.
pub mod companion_mount_calls;
/// The mount ID and the mount table's facts.
pub mod companion_mount_table;
/// The lines the add calls the companion through,
/// and one run and its verdict beside them.
pub mod companion_parent;

/// One run inside its scratch directory and its bounded wait.
pub mod companion_parent_run;

/// What one ended run means for the add.
pub mod companion_parent_verdict;
/// The pipe,
/// the fork,
/// the wait,
/// the kill and the ending a wait answers.
pub mod companion_process_calls;
/// One step's record.
pub mod companion_records;
/// The run's directory and its sweep.
pub mod companion_scratch;
/// The three settings the skip line prints.
pub mod companion_settings;
/// The steps in the child's order.
pub mod companion_steps;
/// The test-only switch.
pub mod companion_test_switch;

/// The bound the parent enforces.
pub use companion_deadline::{
    COMPANION_DEADLINE,
    COMPANION_DEADLINE_MARGIN,
};
/// What one run means for the add.
pub use companion_lines::{
    CompanionVerdict,
    Refusal,
    Skip,
    THE_FALLBACK_ROUTE,
};
/// The add's answer when the environment names no runtime folder,
/// with the line a person reads.
pub use companion_parent::the_accounts_runtime_folder;
/// The check the add's preflight runs before its first write,
/// printing every line it carries.
pub use companion_parent::the_managed_attach_may_go_ahead;
/// The account's runtime folder,
/// which the add route resolves once and hands to the check.
pub use companion_scratch::RuntimeFolder;
/// The test-only switch the controls set.
pub use companion_test_switch::{
    Switch,
    TEST_SWITCH_VARIABLE,
};

/// The probe of this host's group drop.
pub mod group_drop_probe;

/// The report a skipped group drop prints.
pub mod group_drop_report_line;

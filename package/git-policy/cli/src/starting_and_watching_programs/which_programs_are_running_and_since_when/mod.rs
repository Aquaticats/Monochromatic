//! Process facts: birth identity, start time, tree, users of a file, and network connections.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `the_file_a_descriptor_holds_open.rs`:
//!   the device and the inode of the file an open descriptor refers to,
//!   which two readers answer with and a third compares with a lock's own numbers.
//! - `descriptor_record.rs`:
//!   one descriptor's own record,
//!   opened only when the text of its link says it can be the file a scan looks for,
//!   and never past a bound.
//! - `telling_one_process_from_a_reused_number.rs`:
//!   process-birth identities in the incumbent's exact spelling.
//! - `holder_identity_parts_and_the_readers_own_facts.rs`:
//!   the parts an owner's identity is spelled in,
//!   and the boot,
//!   machine,
//!   PID namespace and `/proc` agreement a reader compares them with.
//! - `what_a_reader_makes_of_a_holders_identity.rs`:
//!   what a reader makes of the holder an identity names:
//!   gone,
//!   running,
//!   or unknown with the one check that decided it.
//! - `when_a_process_started.rs`:
//!   process start times for lock owners,
//!   read from `/proc`,
//!   `ps` or the Windows process table.
//! - `process_tree_thread_child_lists.rs`:
//!   the process numbers below one process,
//!   read from the kernel's per-thread child lists.
//! - `a_process_and_the_programs_below_it.rs`:
//!   the processes below one process,
//!   read before it is stopped and signalled only while they are still the ones found.
//! - `process_use_targets_and_answers.rs`:
//!   what a scan of this host's processes is asked for,
//!   and what it answers with.
//! - `open_file_of_a_descriptor.rs`:
//!   the device and the inode of the file an open descriptor refers to,
//!   read from the kernel's own copy of the descriptor.
//! - `descriptor_of_a_process_that_may_hold_the_file.rs`:
//!   whether one descriptor of one process is the file a scan looks for.
//! - `which_programs_use_a_file_or_folder.rs`:
//!   the processes of this host that use a directory or a file.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // which_programs_are_running_and_since_when/index.ts: one `export * from './file'` per module below.
//! ```
/// Process-birth identities in the incumbent's exact spelling.
pub mod telling_one_process_from_a_reused_number;

/// The parts an owner's identity is spelled in,
/// and the facts a reader compares them with.
pub(crate) mod holder_identity_parts_and_the_readers_own_facts;

/// What a reader makes of the holder an identity names:
/// gone,
/// running,
/// or unknown with the one check that decided it.
pub(crate) mod what_a_reader_makes_of_a_holders_identity;

/// Process start times for lock owners,
///  read from `/proc`,
///  `ps` or the Windows process table.
pub mod when_a_process_started;

/// The device and the inode of the file an open descriptor refers to,
/// which two readers answer with and a third compares with a lock's own numbers.
pub mod the_file_a_descriptor_holds_open;

/// One descriptor's own record,
/// opened only when the text of its link says it can be the file a scan looks for,
/// and never past a bound.
pub mod descriptor_record;

/// The processes of this host that use a directory or a file.
pub mod which_programs_use_a_file_or_folder;

/// What a scan of this host's processes is asked for,
/// and what it answers with.
pub mod process_use_targets_and_answers;

/// Whether one descriptor of one process is the file a scan looks for.
pub mod descriptor_of_a_process_that_may_hold_the_file;

/// The device and the inode of the file an open descriptor refers to,
/// read from the kernel's own copy of the descriptor.
pub mod open_file_of_a_descriptor;

/// The process numbers below one process,
/// read from the kernel's per-thread child lists.
pub mod process_tree_thread_child_lists;

/// The processes below one process,
/// read before it is stopped and signalled only while they are still the ones found.
pub mod a_process_and_the_programs_below_it;

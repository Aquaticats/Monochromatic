//! What:
//!  Process facts:
//!  birth identity,
//!  start time,
//!  tree,
//!  users of a file,
//!  and network connections.
//!  The facts about processes are read here:
//!  a birth identity that tells one process from a reused number,
//!  when it started,
//!  the tree below it,
//!  the processes using a file or a folder,
//!  the network connections it holds,
//!  and the parsers that read a lock holder scan’s answer.
//! Why:
//!  One folder of the program watch library,
//!  holding the files that answer one thing a caller asks it,
//!  so a reader finds a file by the question it answers.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `a_process_and_the_programs_below_it.rs`:
//!   The processes below one process,
//!   found before it is stopped,
//!   and signalled afterwards,
//!   each only while it is still the process that was found.
//! - `descriptor_record.rs`:
//!   One descriptor's own record (`/proc/<pid>/fdinfo/<n>`),
//!   read only when the descriptor's kind is known before the record is opened,
//!   and never past a bound.
//! - `index_lock_holders_accounts.rs`:
//!   Which account owns one process of this host's process table.
//! - `open_network_connections_and_bytes_sent.rs`:
//!   The TCP sockets of this machine that are connected,
//!   with the bytes each has sent and had acknowledged and the bytes it has received,
//!   and the sockets a process holds.
//! - `process_tree_thread_child_lists.rs`:
//!   The process numbers below one process,
//!   read from the kernel's per-thread child lists.
//! - `process_use_targets_and_answers.rs`:
//!   What a scan of this host's processes is asked for,
//!   and what it answers with,
//!   the processes found using one directory or one file,
//!   and the reasons it could not see everything.
//! - `telling_one_process_from_a_reused_number.rs`:
//!   Process-birth identities,
//!   a string that names one process for its whole life and changes when its PID is reused,
//!   in the incumbent's exact spelling.
//! - `holder_identity_parts_and_the_readers_own_facts.rs`:
//!   The parts an owner's identity is spelled in,
//!   and the facts a reader compares them with,
//!   this boot's identifier,
//!   this machine's identifier,
//!   this process's PID namespace,
//!   and whether this process's `/proc` numbers it as the operating system does.
//! - `the_file_a_descriptor_holds_open.rs`:
//!   The device number and the inode number of the file an open descriptor of a process refers to.
//! - `holder_scan_evidence.rs`:
//!   What one scan of a lock's holders reports,
//!   the mechanism it read,
//!   the processes holding the file open,
//!   and the reasons it could not see a process or identify a descriptor.
//! - `open_file_of_a_descriptor.rs`:
//!   The device number and the inode of the file an open descriptor of a process refers to.
//! - `descriptor_of_a_process_that_may_hold_the_file.rs`:
//!   Whether one descriptor of one process is the file a scan looks for,
//!   asked of the descriptor's own record first,
//!   and of a copy of the descriptor itself after.
//! - `proc_fd_holder_scan.rs`:
//!   The `/proc/<pid>/fd` scan,
//!   every process of a proc root other than this one,
//!   checked for an open descriptor on one file,
//!   newest process number first,
//!   and cut short at a moment or after a number of processes when a caller says so.
//! - `programs_holding_a_file_open.rs`:
//!   Processes holding a lock file open,
//!   found by device and inode,
//!   `/proc/<pid>/fd` on Linux,
//!   `lsof` on macOS,
//!   the Restart Manager on Windows.
//! - `what_a_reader_makes_of_a_holders_identity.rs`:
//!   What a reader makes of the holder an identity names,
//!   gone,
//!   running,
//!   or unknown,
//!   with the one check that decided an unknown,
//!   and whether the holder may be on another machine at all.
//! - `when_a_process_started.rs`:
//!   The wall-clock start time of a process,
//!   with its resolution,
//!   for comparing a Git lock PID file's owner with the lock's change time.
//! - `reading_the_output_of_a_holder_scan.rs`:
//!   Parsers of the holder-scan output that is not `/proc`,
//!   `lsof -F pcDi` records and the Restart Manager script lines,
//!   both matched to a lock by device and inode.
//! - `which_programs_use_a_file_or_folder.rs`:
//!   The processes of this host that use a directory or a file,
//!   a working directory or an open descriptor inside the directory,
//!   or an open descriptor on the file.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // which_programs_are_running_and_since_when/index.ts: one `export * from './file'` per module below.
//! ```

//region The files of this folder

/// The processes below one process,
/// found before it is stopped,
/// and signalled afterwards,
/// each only while it is still the process that was found.
pub mod a_process_and_the_programs_below_it;

/// One descriptor's own record (`/proc/<pid>/fdinfo/<n>`),
/// read only when the descriptor's kind is known before the record is opened,
/// and never past a bound.
pub mod descriptor_record;

/// Which account owns one process of this host's process table.
pub mod index_lock_holders_accounts;

/// The TCP sockets of this machine that are connected,
/// with the bytes each has sent and had acknowledged and the bytes it has received,
/// and the sockets a process holds.
pub mod open_network_connections_and_bytes_sent;

/// The process numbers below one process,
/// read from the kernel's per-thread child lists.
pub mod process_tree_thread_child_lists;

/// What a scan of this host's processes is asked for,
/// and what it answers with,
/// the processes found using one directory or one file,
/// and the reasons it could not see everything.
pub mod process_use_targets_and_answers;

/// Process-birth identities,
/// a string that names one process for its whole life and changes when its PID is reused,
/// in the incumbent's exact spelling.
pub mod telling_one_process_from_a_reused_number;

/// The parts an owner's identity is spelled in,
/// and the facts a reader compares them with,
/// this boot's identifier,
/// this machine's identifier,
/// this process's PID namespace,
/// and whether this process's `/proc` numbers it as the operating system does.
pub mod holder_identity_parts_and_the_readers_own_facts;

/// The device number and the inode number of the file an open descriptor of a process refers to.
pub mod the_file_a_descriptor_holds_open;

/// What one scan of a lock's holders reports,
/// the mechanism it read,
/// the processes holding the file open,
/// and the reasons it could not see a process or identify a descriptor.
pub mod holder_scan_evidence;

/// The device number and the inode of the file an open descriptor of a process refers to.
pub mod open_file_of_a_descriptor;

/// Whether one descriptor of one process is the file a scan looks for,
/// asked of the descriptor's own record first,
/// and of a copy of the descriptor itself after.
pub mod descriptor_of_a_process_that_may_hold_the_file;

/// The `/proc/<pid>/fd` scan,
/// every process of a proc root other than this one,
/// checked for an open descriptor on one file,
/// newest process number first,
/// and cut short at a moment or after a number of processes when a caller says so.
#[cfg(unix)]
pub mod proc_fd_holder_scan;

/// Processes holding a lock file open,
/// found by device and inode,
/// `/proc/<pid>/fd` on Linux,
/// `lsof` on macOS,
/// the Restart Manager on Windows.
pub mod programs_holding_a_file_open;

/// What a reader makes of the holder an identity names,
/// gone,
/// running,
/// or unknown,
/// with the one check that decided an unknown,
/// and whether the holder may be on another machine at all.
pub mod what_a_reader_makes_of_a_holders_identity;

/// The wall-clock start time of a process,
/// with its resolution,
/// for comparing a Git lock PID file's owner with the lock's change time.
pub mod when_a_process_started;

/// Parsers of the holder-scan output that is not `/proc`,
/// `lsof -F pcDi` records and the Restart Manager script lines,
/// both matched to a lock by device and inode.
pub mod reading_the_output_of_a_holder_scan;

/// The processes of this host that use a directory or a file,
/// a working directory or an open descriptor inside the directory,
/// or an open descriptor on the file.
pub mod which_programs_use_a_file_or_folder;

//endregion The files of this folder

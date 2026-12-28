//! What:
//!  The holder scans of the program for a question about a lock,
//!  with the program's own variable name filled in.
//! Why:
//!  A Git lock is held open for writing by its maker and opened read-only by a judge,
//!  so only a write descriptor is a holder;
//!  a person's file counts any open descriptor.
//!  These scans build the answers from the library and fill in the one variable the
//!  Restart Manager script reads,
//!  so every caller asks the same scan for the same question.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const scan = (path, device, inode) => scanPlatformHolders(path, device, inode, RESTART_MANAGER_TARGET_VARIABLE, 'only-a-writer-of-a-lock');
//! ```

/// What one scan of this process table answered about the processes holding one file open.
use monochromatic_starting_and_watching_programs::which_programs_are_running_and_since_when::holder_scan_evidence::HolderEvidence;
/// `Path` is a borrowed filesystem path.
use std::path::Path;

/// What:
///  The environment variable the Restart Manager script reads the lock's path from,
///  which the scan hands in rather than spelling.
/// Why:
///  The name is this program's,
///  so it stands here in the program and the library takes it as an argument
///  (`index_lock_holders.rs`,
///  `scan_restart_manager_holders`).
///  The Windows route that reads it is untested:
///  no gate compiles or runs that branch
///  (the crate does not build for Windows;
///  README,
///  Requirements).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RESTART_MANAGER_TARGET_VARIABLE = 'CLI_GIT_RM_TARGET';
/// ```
pub const RESTART_MANAGER_TARGET_VARIABLE: &str = "CLI_GIT_RM_TARGET";

/// What:
///  The holder scan of the program for a question where only a writer of a lock counts,
///  with the program's own variable name filled in.
/// Why:
///  A Git lock is held open for writing by its maker and opened read-only by a judge,
///  so only a write descriptor is a holder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const scan = (path, device, inode) => scanPlatformHolders(path, device, inode, RESTART_MANAGER_TARGET_VARIABLE, 'only-a-writer-of-a-lock');
/// ```
pub fn the_holder_scan_where_only_a_writer_counts(
    lock_path: &Path,
    device: u64,
    inode: u64,
) -> HolderEvidence {
    return monochromatic_starting_and_watching_programs::which_programs_are_running_and_since_when::programs_holding_a_file_open::scan_platform_holders(
        lock_path,
        device,
        inode,
        RESTART_MANAGER_TARGET_VARIABLE,
        monochromatic_starting_and_watching_programs::which_programs_are_running_and_since_when::process_use_targets_and_answers::WhoCountsAsHolder::OnlyAWriterOfALock,
    );
}

/// What:
///  The bounded holder scan for a question where only a writer of a lock counts,
///  with the program's own variable name filled in,
///  and its reason as `the_holder_scan_where_only_a_writer_counts`'s.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const scan = (path, device, inode) => scanPlatformHoldersBounded(path, device, inode, RESTART_MANAGER_TARGET_VARIABLE, 'only-a-writer-of-a-lock');
/// ```
pub fn the_bounded_holder_scan_where_only_a_writer_counts(
    lock_path: &Path,
    device: u64,
    inode: u64,
) -> HolderEvidence {
    return monochromatic_starting_and_watching_programs::which_programs_are_running_and_since_when::programs_holding_a_file_open::scan_platform_holders_bounded(
        lock_path,
        device,
        inode,
        RESTART_MANAGER_TARGET_VARIABLE,
        monochromatic_starting_and_watching_programs::which_programs_are_running_and_since_when::process_use_targets_and_answers::WhoCountsAsHolder::OnlyAWriterOfALock,
    );
}

/// What:
///  The holder scan of the program for a question where any open descriptor counts,
///  with the program's own variable name filled in.
/// Why:
///  For a person's file,
///  a copy aside,
///  a worktree,
///  a build folder or a dataset any open descriptor counts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const scan = (path, device, inode) => scanPlatformHolders(path, device, inode, RESTART_MANAGER_TARGET_VARIABLE, 'anyone-with-it-open');
/// ```
pub fn the_holder_scan_where_any_open_descriptor_counts(
    lock_path: &Path,
    device: u64,
    inode: u64,
) -> HolderEvidence {
    return monochromatic_starting_and_watching_programs::which_programs_are_running_and_since_when::programs_holding_a_file_open::scan_platform_holders(
        lock_path,
        device,
        inode,
        RESTART_MANAGER_TARGET_VARIABLE,
        monochromatic_starting_and_watching_programs::which_programs_are_running_and_since_when::process_use_targets_and_answers::WhoCountsAsHolder::AnyoneWithItOpen,
    );
}

/// What:
///  The bounded holder scan for a question where any open descriptor counts,
///  with the program's own variable name filled in,
///  and its reason as `the_holder_scan_where_any_open_descriptor_counts`'s.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const scan = (path, device, inode) => scanPlatformHoldersBounded(path, device, inode, RESTART_MANAGER_TARGET_VARIABLE, 'anyone-with-it-open');
/// ```
pub fn the_bounded_holder_scan_where_any_open_descriptor_counts(
    lock_path: &Path,
    device: u64,
    inode: u64,
) -> HolderEvidence {
    return monochromatic_starting_and_watching_programs::which_programs_are_running_and_since_when::programs_holding_a_file_open::scan_platform_holders_bounded(
        lock_path,
        device,
        inode,
        RESTART_MANAGER_TARGET_VARIABLE,
        monochromatic_starting_and_watching_programs::which_programs_are_running_and_since_when::process_use_targets_and_answers::WhoCountsAsHolder::AnyoneWithItOpen,
    );
}

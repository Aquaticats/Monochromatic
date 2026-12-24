//! What:
//!  Which command line a person ran,
//!  and whether it was already told about a queued push.
//! Why:
//!  One script runs several Git commands,
//!  each its own process,
//!  and each would say the same line.
//!  The commands of one script share a process group,
//!  which a shell with job control makes anew for each line typed.
//!  One small file in the queue's folder remembers the last line said.
//!  Nothing is synced:
//!  a lost file costs one line said again.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const command = thisCommandLine(); if (!toldAlready(workDir, command, said)) console.error(line);
//! ```

/// Import the writer that replaces a private file in one step.
/// What:
///     `replace_private_file_unsynced` writes beside the file and renames over it.
/// Why:
///     A reader beside this command sees a whole record or the one before it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { writeFile, rename } from 'node:fs/promises';
/// ```
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::private_storage_replacing_a_record::replace_private_file_unsynced;
/// Import the reader of a small plain file.
/// What:
///     `read_plain_text` reads a file as text and refuses a named pipe at its name.
/// Why:
///     A notice must never wait on a pipe.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readFile } from 'node:fs/promises';
/// ```
use crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::read_plain_text;
/// Import the reader of when a process started.
/// What:
///     `process_birth_identity` answers a process's start time,
/// or nothing when no live process has the number.
/// Why:
///     A group number alone can name a later group.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readFile } from 'node:fs/promises'; // the start field of /proc/<pid>/stat
/// ```
use monochromatic_starting_and_watching_programs::which_programs_are_running_and_since_when::telling_one_process_from_a_reused_number::process_birth_identity;
/// Import the borrowed path type.
/// What:
///     `Path` is a file path that is only looked at.
/// Why:
///     The record stands in the queue's folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import path from 'node:path';
/// ```
use std::path::Path;

/// The file of a queue's folder that remembers the last queued line said.
const TOLD_FILE: &str = "queued-push-told";

/// What:
///  A name for the command line the person ran:
///  this process's group and when the group's first process started.
/// Why:
///   Every Git command of one script has it,
///  and the next script does not.
///  A group whose first process has ended (the start of a pipeline) has no name,
///  and then the line is said.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const thisCommandLine = (): string | undefined => startOf(processGroup) && `${processGroup}:${startOf(processGroup)}`;
/// ```
pub(crate) fn this_command_line() -> Option<String> {
    // What: `rustix::process::getpgrp` asks the kernel for this process's group; `.as_raw_nonzero().get()` is its number.
    // Why:  It costs no file.
    let group: i64 = i64::from(rustix::process::getpgrp().as_raw_nonzero().get());
    // What: `.ok().flatten()?` turns "could not read" and "no such process" into an early `None`.
    // Why:  Without a start time the number proves nothing.
    let started: String = process_birth_identity(group).ok().flatten()?;
    // What: `Some(..)` is the present case of an optional value.
    // Why:  The command line has a name.
    return Some(format!("{group}:{started}"));
}

/// What:
///  Whether `command` was already told `said`,
///  writing it down when it was not.
/// Why:
///   `said` names the record and what was found,
///  so a changed answer is told again.
///  A record that cannot be written costs a repeated line only.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function toldAlready(workDir: string, command: string, said: string): boolean
/// ```
pub(crate) fn told_already(
    work_dir: &Path,
    command: &str,
    said: &str,
) -> bool {
    let path = work_dir.join(TOLD_FILE);
    let text: String = format!("{command}\n{said}");
    // What: `match` on the `Result` of the read; `Ok(held) if ..` also asks that the texts are the same.
    // Why:  A missing file means nothing was told.
    match read_plain_text(path.as_path()) {
        Ok(held) if held == text => return true,
        _ => {}
    }
    // What: `let _written = ..` drops a failure on purpose.
    // Why:  See this function's Why.
    let _written = replace_private_file_unsynced(path.as_path(), text.as_bytes());
    return false;
}

//! What:
//!  Whether any process on this machine is working in a folder,
//!  named by its process id,
//!  and what the read of its process entry showed.
//! Why:
//!  A worktree whose branch has landed is removed only when nothing is working inside it:
//!  a process whose working folder is in the worktree is a person's shell,
//!  an agent's session,
//!  or a build that would fail the moment the folder went.
//!  This is a read of each process's working folder (`/proc/<pid>/cwd`),
//!  of the files it holds open (`/proc/<pid>/fd`),
//!  of a readable root or program (`/proc/<pid>/root`,
//!  `/proc/<pid>/exe`),
//!  and of the paths its command line names (`/proc/<pid>/cmdline`),
//!  never of its environment.
//!  A process whose working folder is elsewhere can still be working in a worktree:
//!  an editor,
//!  a pager,
//!  a build started with `-C` from another directory,
//!  or any program that opened a file there and went on,
//!  holds a descriptor into it,
//!  and removing the worktree pulls the files out from under it.
//!  A descriptor into the worktree's own Git directory does not count:
//!  those files are the repository's administrative records,
//!  not checkout files a program works in;
//!  a Git writer or the commit service opens them only while its own step acts on them.
//!  A program can hide its working folder from every other reader
//!  (`PR_SET_DUMPABLE` 0 makes `/proc/<pid>/cwd` unreadable to the account that owns the process),
//!  and the kernel refuses its `root`,
//!  `exe`,
//!  `fd` and `ns` links as well,
//!  while it still answers `cmdline`.
//!  Such a process keeps nothing by itself:
//!  only readable evidence that it works in the worktree keeps it,
//!  and a path its command line names there is that evidence.
//!  A command line is that evidence for such a process alone:
//!  a program whose working folder reads as elsewhere is judged by what it holds,
//!  and naming the worktree does not put it there.
//!  A hidden program that led to this command,
//!  and one this command started,
//!  name the worktree because it is being removed,
//!  so their command lines keep nothing either
//!  (`worktree_process_inside_parents_and_children_of_this_command.rs`),
//!  while a working folder,
//!  root,
//!  program or open file of theirs inside it keeps it like anybody's.
//!  No program's name or kind decides this rule or appears in its reason:
//!  whoever hides its working folder keeps nothing.
//!  A process table that cannot be listed,
//!  or whose listing breaks off in the middle,
//!  is no reading at all and not evidence that nobody works there:
//!  the answer is an error that keeps the worktree until a later pass can read the whole table.
//!  What keeps a removal from doing harm is the removal itself:
//!  what it checks about the files,
//!  and that it sets a subvolume aside by a rename before anything in it is deleted.
//!  A process that ended while it was being read is skipped:
//!  it cannot be working there any more.
//!  This command's own process is read like every other one:
//!  a wrapper started with a worktree as its working folder
//!  (a program that spawns `git -C <another worktree> merge <branch>` there,
//!  which is what a tool driving this wrapper does) does not work in the worktree `-C` names,
//!  and skipping it removed the folder the command itself was started in,
//!  which a cross-vendor audit of the landed sweep reproduced:
//!  `/proc/<pid>/cwd` of the wrapper was the landed worktree,
//!  and no other process was in it.
//!  The worktree then stays,
//!  the notice says this command was started in it,
//!  and a person removes it when nothing there is theirs.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const working = processWorkingInside(worktree, gitDir, '/proc'); // undefined: nothing works there
//! ```

use super::worktree_process_inside_deleted_suffix::without_deleted_suffix;
use super::worktree_process_inside_parents_and_children_of_this_command::{
    ThisCommand,
    is_part_of_this_command,
    record_of,
    the_programs_that_led_to,
};
use crate::extra_working_folders_for_one_project::filling_one_worktree_from_the_whole_source_and_reading_the_worktrees_already_there::worktree_process_inside_answers::WorkingFolder;
use crate::extra_working_folders_for_one_project::filling_one_worktree_from_the_whole_source_and_reading_the_worktrees_already_there::worktree_process_inside_answers::WorkingProcess;
use crate::extra_working_folders_for_one_project::filling_one_worktree_from_the_whole_source_and_reading_the_worktrees_already_there::worktree_process_inside_answers::WorkingProcesses;
use crate::waits_logs_names_and_checksums_used_everywhere::answering_the_byte_questions_a_scan_of_git_output_asks::the_bytes_that_separate_lines_paths_and_words::is_nul_byte;
use crate::names_kept_from_the_earlier_release::telling_whether_an_earlier_commit_service_still_runs::earlier_service_command_line_read::COMMAND_LINE_BYTES;
use crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::read_plain_file;
use std::path::Path;

/// What:
///  Every process whose working folder is `root` or below it,
///  which holds a file open in it,
///  whose readable root or program is inside it,
///  or whose command line names a path in it,
///  in the order the kernel's listing gives them.
/// Why:
///   A person has to end every process that keeps a worktree before the folder may go,
///  so the walk answers all of them and never the first alone:
///  a line that named one made a person run the removal command once for each of them.
///  One such process keeps the worktree,
///  and what counts as one is the rule stated where the answer is built.
///  The caller's own process is read like every other one:
///  a command started in a worktree is a process working there,
///  and `-C` names the repository rather than that folder.
///  A process table that cannot be listed,
///  or whose listing gives an error after some entries,
///  answers an error instead of an empty reading:
///  nobody knows whether a process works there,
///  so the worktree stays.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// processWorkingInside(root, gitDir, procRoot) // Result<WorkingProcesses | undefined, string>
/// ```
pub fn process_working_inside(
    root: &Path,
    git_dir: &Path,
    proc_root: &Path,
) -> Result<Option<WorkingProcesses>, String> {
    let listing = match std::fs::read_dir(proc_root) {
        Ok(found) => found,
        Err(error) => {
            return Err(format!(
                "the process table {} could not be listed, so nothing proves no process works there: {error}",
                proc_root.display()
            ));
        }
    };
    let mut entries: Vec<Result<std::path::PathBuf, String>> = Vec::new();
    for listed in listing {
        match listed {
            Ok(found) => entries.push(Ok(found.path())),
            Err(error) => {
                return Err(format!(
                    "the process table {} stopped being readable while it was listed, so nothing proves no process works there: {error}",
                    proc_root.display()
                ));
            }
        }
    }
    return process_working_inside_from(root, git_dir, proc_root, std::process::id(), entries);
}

/// What:
///  The walk over an already opened listing,
///  where one entry may be an error that stops the whole reading.
/// Why:
///  A listing that breaks off halfway cannot say that no process works there,
///  so the first error is answered as it stands and no partial list is returned.
///  A control can hand in an iterator of entry paths and one error there to prove that mid-listing break.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// processWorkingInsideFrom(root, gitDir, procRoot, process.pid, [Ok(entry), Err('listing stopped')]) // { error: 'listing stopped' }
/// ```
pub(super) fn process_working_inside_from<I>(
    root: &Path,
    git_dir: &Path,
    proc_root: &Path,
    own: u32,
    entries: I,
) -> Result<Option<WorkingProcesses>, String>
where
    I: IntoIterator<Item = Result<std::path::PathBuf, String>>,
{
    // What: every process this walk has found that keeps the worktree.
    // Why:  a person has to end all of them, so the walk goes on after the first and answers them together.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const processes: WorkingProcess[] = [];
    // ```
    let mut processes: Vec<WorkingProcess> = Vec::new();
    // What: this command's own record and the programs that led to it.
    // Why:  their command lines name the worktree in order to remove it; `own` is this command's process number.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const command = theProgramsThatLedTo(procRoot, own);
    // ```
    let command: ThisCommand = the_programs_that_led_to(proc_root, own);
    for listed in entries {
        let entry: std::path::PathBuf = listed?;
        let Some(entry_name) = entry.file_name() else {
            continue;
        };
        let name: String = entry_name.to_string_lossy().into_owned();
        let Ok(pid) = name.parse::<u32>() else {
            continue;
        };
        // What: the evidence this process entry holds, or nothing when it holds none.
        // Why:  only readable evidence keeps the worktree, so a process with no evidence adds nothing.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const folder = workingFolderOf(entry, root, gitDir);
        // ```
        let Some(folder) = working_folder_of(entry.as_path(), root, git_dir) else {
            continue;
        };
        // What: a command line that names the worktree counts only when its program is no part of this command.
        //       `let Some(..) = ..` inside an `if` takes the record out when there is one, and the command line
        //       is read again after it.
        // Why:  the other kinds of evidence are a program standing or holding something there, whoever it is,
        //       and reading the record first makes the words and the parents those of one process.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const before = folder === 'command-line' ? recordOf(procRoot, pid) : undefined;
        // if (before && commandLineNamesPathIn(entry, root) && isPartOfThisCommand(procRoot, command, before)) continue;
        // ```
        if folder == WorkingFolder::CommandLine
            && let Some(before) = record_of(proc_root, pid)
            && command_line_names_path_in(entry.as_path(), root)
            && is_part_of_this_command(proc_root, &command, &before)
        {
            continue;
        }
        processes.push(working_process(pid, folder));
    }
    // What: the answer: every process found, or nothing when none keeps the worktree.
    // Why:  an empty answer is the one a removal reads as nothing, and every process found is what a person must end.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return Ok(processes.length === 0 ? undefined : { processes });
    // ```
    return Ok(match processes.is_empty() {
        true => None,
        false => Some(WorkingProcesses {
            processes,
        }),
    });
}

/// What:
///  The readable evidence that one process works in `root`,
///  or nothing when its entries show none.
/// Why:
///   Each readable answer is evidence on its own:
///  a working folder in the worktree,
///  a descriptor into it,
///  a root or program inside it,
///  or a command line naming a path there.
///  A refused read proves nothing and keeps nothing;
///  the process's command line is still answered by the kernel when its folder is hidden,
///  so it is read for a process whose working folder was refused,
///  after the other answers fail.
///  A process whose working folder reads as elsewhere is not judged by its words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function workingFolderOf(entry, root, gitDir): WorkingFolder | undefined {
///   const cwd = readLink(join(entry, 'cwd'));
///   if (cwd?.startsWith(root)) return 'inside';
///   if (cwd !== undefined && cwd !== 'ended' && holdsAFileOpenInside(entry, root, gitDir)) return 'open-file';
///   if (aReadablePathInside(entry, root)) return 'inside';
///   if (cwd === 'refused' && commandLineNamesPathIn(entry, root)) return 'command-line';
///   return undefined;
/// }
/// ```
fn working_folder_of(
    entry: &Path,
    root: &Path,
    git_dir: &Path,
) -> Option<WorkingFolder> {
    // What: `bool` is `true` or `false`, set when the kernel refuses the working folder.
    // Why:  only such a process is judged by its command line.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let hidden = false;
    // ```
    let mut hidden: bool = false;
    match std::fs::read_link(entry.join("cwd")) {
        // A working folder in the worktree is the strongest evidence, whatever the program is.
        Ok(working) if working.starts_with(root) => return Some(WorkingFolder::Inside),
        // Its working folder is elsewhere, and a descriptor into the worktree still shows it works there.
        Ok(_elsewhere) => {}
        // The process went while it was being read, so it cannot be working in the worktree any more.
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return None,
        // A refused working folder proves nothing by itself; the readable answers below decide.
        Err(_refused) => hidden = true,
    }
    // A readable descriptor into the worktree is evidence even when the working folder is elsewhere or hidden.
    if holds_a_file_open_inside(entry, root, git_dir) {
        return Some(WorkingFolder::OpenFile);
    }
    // A readable root or program inside the worktree is evidence the process works in it.
    if a_readable_path_inside(entry, root) {
        return Some(WorkingFolder::Inside);
    }
    // The kernel still answers the command line of a process whose folder it hides.
    if hidden && command_line_names_path_in(entry, root) {
        return Some(WorkingFolder::CommandLine);
    }
    return None;
}

/// What:
///  One process that keeps the worktree,
///  with what the reads of its entry showed.
/// Why:
///   The answer the caller decides by is this record,
///  and the reason it prints is built from the same record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// workingProcess(4242, 'inside') // { pid, folder }
/// ```
fn working_process(
    pid: u32,
    folder: WorkingFolder,
) -> WorkingProcess {
    return WorkingProcess {
        pid,
        folder,
    };
}

/// What:
///  Whether the process at `entry` holds a file open inside the worktree,
///  its own Git directory excepted.
/// Why:
///   A descriptor is the kernel's own record of what a program is using,
///  so a file a program writes or watches there is found however that program was started.
///  The worktree's Git directory is left out because it holds the repository's administrative records,
///  which Git writers and the commit service open only while their own steps act on them;
///  a program working in the checkout is found by the files it opens outside that directory.
///  A table or a link that could not be read is no evidence:
///  it proves nothing inside the worktree and keeps nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// openFilesIn(entry, worktree, gitDir) // true when one descriptor names a file of the worktree
/// ```
fn holds_a_file_open_inside(
    entry: &Path,
    worktree: &Path,
    git_dir: &Path,
) -> bool {
    let Ok(descriptors) = std::fs::read_dir(entry.join("fd")) else {
        return false;
    };
    for listed in descriptors {
        let Ok(descriptor) = listed else {
            continue;
        };
        let Ok(target) = std::fs::read_link(descriptor.path()) else {
            continue;
        };
        // The kernel appends this to a path whose file is already deleted, and the file itself is what a removal takes.
        let named: &Path = without_deleted_suffix(target.as_path());
        if named.starts_with(worktree) && !named.starts_with(git_dir) {
            return true;
        }
    }
    return false;
}

/// What:
///  Whether a readable root or program link of the process at `entry` lies inside `root`.
/// Why:
///   A process rooted in the worktree or running a program from it works there,
///  and the kernel shows neither link for a process that hides its folder:
///  a refused read is no evidence and keeps nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// aReadablePathInside(entry, root) // true when root or exe is under root
/// ```
fn a_readable_path_inside(
    entry: &Path,
    root: &Path,
) -> bool {
    for link in ["root", "exe"] {
        let Ok(path) = std::fs::read_link(entry.join(link)) else {
            continue;
        };
        // The kernel appends this to a path whose file is already deleted, and the path itself is what a removal takes.
        let named: &Path = without_deleted_suffix(path.as_path());
        if named.starts_with(root) {
            return true;
        }
    }
    return false;
}

/// What:
///  Whether any word of the process's command line names a path in `root`.
/// Why:
///   A process that hides its working folder still answers its command line,
///  and a path there is readable evidence that it works in the worktree.
///  A command line this read cannot open or read is no evidence and keeps nothing.
///  The words are split at the NUL bytes the kernel writes between arguments,
///  and read to the largest command line any program can carry.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// commandLineNamesPathIn(entry, root) // true when one NUL-split argument names a path under root
/// ```
fn command_line_names_path_in(
    entry: &Path,
    root: &Path,
) -> bool {
    let Ok(bytes) = read_plain_file(entry.join("cmdline").as_path(), COMMAND_LINE_BYTES) else {
        return false;
    };
    for word in bytes.split(is_nul_byte) {
        if word.is_empty() {
            continue;
        }
        if a_command_line_word_names_path_in(word, root) {
            return true;
        }
    }
    return false;
}

/// What:
///  Whether one byte is the equals sign that separates an option from its value.
/// Why:
///  Naming the test lets the position search use a function item instead of a closure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isEqualsByte = (byte) => byte === 61;
/// ```
fn is_equals_byte(byte: &u8) -> bool {
    return *byte == b'=';
}

/// What:
///  Whether one word of a command line is a path in `root`,
///  or an option whose value after `=` is one.
/// Why:
///   An argument is usually the path itself,
///  and options such as `--path=<worktree>` name one too.
///  A path is compared by its components,
///  so a sibling whose name begins with the same letters is outside.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// aCommandLineWordNamesPathIn('--file=/repo/linked/a.txt', '/repo/linked') // true
/// ```
fn a_command_line_word_names_path_in(
    word: &[u8],
    root: &Path,
) -> bool {
    if path_from_word_starts_with(word, root) {
        return true;
    }
    let Some(equals) = word.iter().position(is_equals_byte) else {
        return false;
    };
    let value: &[u8] = &word[equals + 1..];
    return !value.is_empty() && path_from_word_starts_with(value, root);
}

/// What:
///  Whether the NUL-free path word names `root` or a directory or file below it.
/// Why:
///   The kernel writes command-line arguments as raw bytes,
///  and a path token may be any bytes the filesystem allows.
///  A non-Unix build has no process command lines of this shape and answers no.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// pathFromWordStartsWith('/repo/linked/a.txt', '/repo/linked') // true
/// ```
#[cfg(unix)]
fn path_from_word_starts_with(
    word: &[u8],
    root: &Path,
) -> bool {
    use std::ffi::OsStr;
    use std::os::unix::ffi::OsStrExt;
    return Path::new(OsStr::from_bytes(word)).starts_with(root);
}

/// No raw-byte command-line words on a platform without Unix paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// pathFromWordStartsWith(word, root) // false
/// ```
#[cfg(not(unix))]
fn path_from_word_starts_with(
    _word: &[u8],
    _root: &Path,
) -> bool {
    return false;
}

/// Process look controls stay out of the release executable.
#[cfg(test)]
#[path = "worktree_process_inside_tests.rs"]
mod tests;

//! What:
//!  The finish after the word-level second pass resolved every conflicted file of a merge,
//! rebase,
//! cherry-pick,
//! revert or pull:
//!  the operation ends the way Git ends it after a clean run,
//! through the wrapper's own command path.
//! Why:
//!  The owner decided on 2026-11-03 ("Finish like a clean merge"):
//! when every conflicted file resolves,
//! make the merge
//!  commit with Git's prepared message,
//! or continue the rebase or cherry-pick,
//! and honour `--no-commit`,
//! `--squash`,
//! `--edit`
//!  and similar,
//! which stop as Git would.
//! The continuing step is a command this process runs through the top level,
//! so the
//!  commit policies and hooks apply to it and a later pick of a rebase that conflicts gets the second pass again;
//!  the commands themselves,
//!  and the state that carries them,
//!  are in `merge_second_pass_finish_step.rs`.
//!  What a clean run does,
//! from Git 2.56.0 (`builtin/merge.c`,
//! `sequencer.c`,
//! `builtin/pull.c`):
//!  a merge that is clean and wants a commit runs `prepare_to_commit` and commits (`merge.c` line 1828);
//! with `--no-commit`
//!  or `--squash` it writes the merge state and prints "Automatic merge went well;
//! stopped before committing as requested"
//!  to standard error and exits 0 (`merge.c` lines 1867 to 1873);
//! the editor opens when `--edit` is given,
//! or when nothing is
//!  given,
//! no `-m` was given and `GIT_MERGE_AUTOEDIT` is unset and standard input and output are one terminal
//!  (`default_edit_option`,
//! `merge.c` lines 1158 to 1180).
//! A cherry-pick or revert commits with the picked commit's message and
//!  edits only when `--edit` is given,
//! or for a revert on a terminal (`should_edit`,
//! `sequencer.c` line 2217);
//! after a conflict
//!  `--continue` runs `git commit` (`continue_single_pick`,
//! `sequencer.c` lines 5354 to 5378) and then picks the rest.
//!  A rebase continues with `git rebase --continue`.
//! `git pull` runs `git merge` or `git rebase` as a child
//!  (`builtin/pull.c` lines 525 and 750),
//! so the state files tell which of the two stopped.
//!  The options the person typed are read only by exact spelling;
//! any option this reader does not know leaves the operation
//!  stopped,
//! with the files staged,
//! as Git left it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const plan = planFinish({ command, environment, gitDir, configuredOptions, finishes }); // undefined: leave the operation stopped
//! ```

use crate::waits_logs_names_and_checksums_used_everywhere::environment_variables_for_git_children::environment_variables_for_git_children::environment_value;
use crate::running_the_real_git_program::the_word_a_typed_line_names_and_running_git_for_it::forwarded_command::ResolvedCommand;
use crate::combining_two_versions_of_the_same_file::rerunning_a_merge_word_by_word::merge_second_pass_finish_stops::{
    Operation,
    Stops,
    merge_stops,
    pick_stops,
    saved_pick_stops,
};
use std::ffi::OsString;
use std::io::IsTerminal;
use std::path::Path;

/// How deep one finish may start the next,
/// and the figures that bound it.
use crate::combining_two_versions_of_the_same_file::rerunning_a_merge_word_by_word::merge_second_pass_finish_nesting::FinishingDepth;

/// What:
///  Read Git's boolean spellings.
/// Why:
///   Settings accept `true`,
/// `yes`,
/// `on`,
/// `1` and their opposites in any letter case.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parseMaybeBool(text: string): boolean | undefined;
/// ```
pub fn parse_maybe_bool(text: &str) -> Option<bool> {
    match text.to_ascii_lowercase().as_str() {
        "true" | "yes" | "on" | "1" => return Some(true),
        "false" | "no" | "off" | "0" | "" => return Some(false),
        _ => return None,
    }
}

/// What:
///  Whether `git merge` would open an editor for the message.
/// Why:
///   `GIT_MERGE_AUTOEDIT` decides when it is set;
/// otherwise the editor opens when standard input and output are one terminal.
///  A merge that would open one over a checkout that holds nothing of the person's own work is still native Git's,
///  which opens the editor itself;
/// over that work the wrapper opens it (`merge_isolation_editor.rs`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function editorWouldOpen({ autoEdit, sameTerminal }): boolean | undefined;
/// ```
pub fn editor_would_open(
    auto_edit: Option<&str>,
    same_terminal: bool,
) -> Option<bool> {
    match auto_edit {
        Some(text) => return parse_maybe_bool(text),
        None => return Some(same_terminal),
    }
}

/// The device and inode a descriptor names,
/// to tell whether two descriptors are the same file;
/// nothing when it cannot be read.
#[cfg(unix)]
fn device_and_inode(descriptor: std::os::fd::BorrowedFd<'_>) -> Option<(u64, u64)> {
    use std::os::unix::fs::MetadataExt;
    let file = std::fs::File::from(descriptor.try_clone_to_owned().ok()?);
    let metadata = file.metadata().ok()?;
    return Some((metadata.dev(), metadata.ino()));
}

/// What:
///  Whether standard input and standard output are the same terminal.
/// Why:
///   Git's `default_edit_option` asks exactly this.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.stdin.isTTY && process.stdout.isTTY && sameDevice(0, 1)
/// ```
pub fn stdin_and_stdout_are_one_terminal() -> bool {
    use std::io::IsTerminal;
    if !std::io::stdin().is_terminal() || !std::io::stdout().is_terminal() {
        return false;
    }
    #[cfg(unix)]
    {
        use std::os::fd::AsFd;
        return device_and_inode(std::io::stdin().as_fd())
            == device_and_inode(std::io::stdout().as_fd());
    }
    // UNTESTED ON WINDOWS: no gate compiles or runs this branch (the crate does not build for Windows; README, Requirements).
    #[cfg(not(unix))]
    {
        return true;
    }
}

/// What:
///  Whether Git's default is to open the editor for a merge that was not told:
/// a message given,
/// `GIT_MERGE_AUTOEDIT`,
/// or one
///  terminal for standard input and output.
/// Why:
///   `default_edit_option`,
/// `merge.c` lines 1158 to 1180.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function mergeEditsByDefault(message: boolean, environment): boolean | undefined;
/// ```
fn merge_edits_by_default(
    message: bool,
    environment: &[(OsString, OsString)],
) -> Option<bool> {
    if message {
        return Some(false);
    }
    // The value as text, with bytes that are not text replaced; `.map` takes the two steps by path.
    let auto_edit: Option<String> = environment_value(environment, "GIT_MERGE_AUTOEDIT")
        .as_deref()
        .map(std::ffi::OsStr::to_string_lossy)
        .map(std::borrow::Cow::into_owned);
    return editor_would_open(auto_edit.as_deref(), stdin_and_stdout_are_one_terminal());
}

/// Which operation left its state in the Git directory,
/// from the state files Git writes.
fn operation_in_progress(
    git_dir: &Path,
    command: &ResolvedCommand,
    squash: bool,
) -> Option<Operation> {
    if git_dir.join("rebase-merge").is_dir() || git_dir.join("rebase-apply").is_dir() {
        return Some(Operation::Rebase);
    }
    if git_dir.join("CHERRY_PICK_HEAD").exists() || git_dir.join("REVERT_HEAD").exists() {
        return Some(Operation::Pick);
    }
    if git_dir.join("MERGE_HEAD").exists()
        || (squash && command.word() != b"cherry-pick" && command.word() != b"revert")
    {
        return Some(Operation::Merge);
    }
    return None;
}

/// A finish the second pass has planned and can run.
pub struct Finish {
    /// Which operation to end.
    pub(crate) operation: Operation,
    /// What the person typed that stops or shapes it.
    pub(crate) stops: Stops,
    /// The Git directory of the worktree,
    /// for the message file and the sequencer files.
    pub(crate) git_dir: std::path::PathBuf,
}

/// What:
///  Whether the rest of a rebase asks for an editor:
/// a later `reword`,
/// `squash` or `fixup -c`/`-C` of its todo list.
/// Why:
///   The continuing step of a rebase edits the message of the commit it makes after a conflict,
/// which a clean pick does not;
/// it is
///  run with the editor switched off (`:`),
/// which would also switch off the editor of a later `reword`,
/// so a todo list that wants
///  one is not finished here and the files stay staged.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function todoNeedsEditor(gitDir: string): boolean;
/// ```
fn todo_needs_editor(git_dir: &Path) -> bool {
    // The todo list is read as a plain file and to a bound, so a named pipe at its name answers as a list that asks for no
    //  editor rather than holding the finish (`merge_second_pass_finish_tests`).
    let Ok(todo) = crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::read_plain_text_at(
        git_dir.join("rebase-merge/git-rebase-todo").as_path(),
        crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::SMALL_FILE_LIMIT,
    ) else {
        return false;
    };
    for line in todo.lines() {
        let mut words = line.split_whitespace();
        let command: &str = words.next().unwrap_or_default();
        let fixup_edits: bool = match words.next() {
            Some(option) => option == "-c" || option == "-C",
            None => false,
        };
        if matches!(command, "reword" | "r" | "squash" | "s")
            || (matches!(command, "fixup" | "f") && fixup_edits)
        {
            return true;
        }
    }
    return false;
}

/// What:
///  Decide whether the stopped operation can be finished like a clean run,
/// and how.
/// Why:
///   Anything this does not know exactly leaves the operation stopped with the files staged:
/// an option it cannot read,
/// an
///  operation whose state files are not the ones it knows,
/// an editor value Git would refuse,
/// or a finish already
///  nested as deep as the budget the outermost one set from its input.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function planFinish({ command, environment, gitDir, mergeOptionsSet }): Finish | undefined;
/// ```
pub(crate) fn plan_finish(
    command: &ResolvedCommand,
    environment: &[(OsString, OsString)],
    git_dir: &Path,
    configured_options: &[OsString],
    finishes: &mut FinishingDepth,
) -> Option<Finish> {
    let region: &[OsString] = command.region();
    let word: &[u8] = command.word();
    // `branch.<name>.mergeoptions` is parsed before the command line (`merge.c` lines 1407 to 1409).
    let merge_region: Vec<OsString> = configured_options
        .iter()
        .chain(region.iter())
        .cloned()
        .collect();
    let (mut stops, continuing): (Stops, bool) = match word {
        b"merge" => (merge_stops(merge_region.as_slice(), false)?, false),
        b"pull" => (merge_stops(merge_region.as_slice(), true)?, false),
        b"rebase" => (Stops::default(), false),
        b"cherry-pick" | b"revert" => pick_stops(region)?,
        _ => return None,
    };
    // A pick told `--no-commit` leaves no pick head: Git applies the change and stops (`do_pick_commit`), with the index unmerged.
    let pick_without_commit: bool = matches!(word, b"cherry-pick" | b"revert") && stops.no_commit;
    let operation: Operation = match operation_in_progress(git_dir, command, stops.squash) {
        Some(found) => found,
        None if pick_without_commit => Operation::Pick,
        None => return None,
    };
    // The state must be the one this command makes: a merge's, a rebase's (also a pull's), a pick's.
    if !matches!(
        (word, operation),
        (b"merge" | b"pull", Operation::Merge)
            | (b"pull" | b"rebase", Operation::Rebase)
            | (b"cherry-pick" | b"revert", Operation::Pick)
    ) {
        return None;
    }
    // The outermost finish sets the budget from its input; the finishes nested in it spend it.
    if !finishes.allows(operation, git_dir) {
        return None;
    }
    if continuing {
        stops = Stops {
            passed_on: stops.passed_on.clone(),
            ..saved_pick_stops(git_dir)?
        };
    }
    if operation == Operation::Rebase && todo_needs_editor(git_dir) {
        return None;
    }
    if operation == Operation::Merge && stops.edit.is_none() {
        stops.edit = Some(merge_edits_by_default(stops.message, environment)?);
    }
    if operation == Operation::Pick {
        // A clean pick edits when asked to, and a revert also on a terminal (`should_edit`).
        let reverting: bool = word == b"revert" || git_dir.join("REVERT_HEAD").exists();
        stops.edit = Some(
            stops
                .edit
                .unwrap_or(reverting && std::io::stdin().is_terminal()),
        );
        // A range applied with `--no-commit` cannot be continued by Git either (`error_dirty_index`).
        if stops.no_commit && git_dir.join("sequencer/todo").exists() {
            return None;
        }
    }
    return Some(Finish {
        operation,
        stops,
        git_dir: git_dir.to_path_buf(),
    });
}

/// Controls for the option readers,
/// the hint cutting and the planning.
#[cfg(test)]
#[path = "merge_second_pass_finish_tests.rs"]
mod tests;

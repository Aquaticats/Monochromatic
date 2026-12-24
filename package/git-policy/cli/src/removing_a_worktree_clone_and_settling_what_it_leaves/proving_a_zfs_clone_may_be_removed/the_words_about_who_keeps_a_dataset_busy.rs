//! What:
//!  The lines a person reads about who keeps a refused dataset busy.
//! Why:
//!  Each holder is named once,
//!  with how it holds the place and the way to end that,
//!  and a search that names nobody says what it could not read.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! console.error(theLinesAbout(found).join('\n'));
//! ```

/// What:
///  Bring in what a search found.
/// Why:
///  These words are about it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { AKeeper, AWayOfKeeping, Found } from './whoKeepsARefusedDestroyBusy';
/// ```
use super::who_keeps_a_refused_destroy_busy::{
    AKeeper,
    AWayOfKeeping,
    WhoKeepsItBusy,
};
/// What:
///  Bring in the writing of a path as one word of a shell command,
///  and as one piece of a printed line.
/// Why:
///  A folder name with a space or a line break must not change the command or the report.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { asAShellWord, escapePath } from './printing';
/// ```
use crate::the_parts_that_run_as_root_and_the_scans_they_make::scanning_for_holders_and_reading_the_answer_back::holder_scan_text::escape_path;
/// What:
///  Bring in the ways a process itself can hold a folder.
/// Why:
///  Each has its own way out.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { AReadThatShowsAPathHolder } from './pathHolders';
/// ```
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_path_holders_the_commands_namespace_has::AReadThatShowsAPathHolder;
/// What:
///  See `escape_path`:
///  the shell's quoting.
/// Why:
///  The command is pasted into a shell.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { asAShellWord } from './aPathInsideAPrintedCommand';
/// ```
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::a_path_inside_a_printed_command::as_a_shell_word;
/// What:
///  An owned path,
///  borrowed here.
/// Why:
///  The mount points are paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import path from 'node:path';
/// ```
use std::path::Path;

/// What:
///  The command that unmounts one mount in a keeper's mount namespace.
/// Why:
///  A mount in another namespace is out of reach of a plain `umount`,
///  and `--user` is what lets an account enter a namespace its own user namespace owns.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const command = keeper.ours ? `umount -- ${at}` : `nsenter --target ${pid} [--user] --mount -- umount -- ${at}`;
/// ```
fn the_unmount_command(
    keeper: &AKeeper,
    at: &Path,
) -> String {
    let word: String = as_a_shell_word(at);
    if keeper.in_our_mount_namespace {
        return format!("`umount -- {word}`");
    }
    // What: `if` as a value, TypeScript's `? :`.
    // Why:  `nsenter` refuses to enter the user namespace it is already in.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const user = keeper.otherUserNamespace ? ' --user' : '';
    // ```
    let user: &str = if keeper.in_another_user_namespace {
        " --user"
    } else {
        ""
    };
    return format!(
        "`nsenter --target {}{user} --mount -- umount -- {word}`",
        keeper.pid
    );
}

/// What:
///  What a person does to end each way a process itself holds the worktree.
///  `&'static str` is text that lives as long as the program.
/// Why:
///  A working folder is left by changing folder,
///  which ending a program is not needed for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function howToLetGo(how: Read): string
/// ```
fn how_to_let_go(how: AReadThatShowsAPathHolder) -> &'static str {
    // What: `match` answers one text for each shape, a `switch` that must cover all.
    // Why:  each way is ended differently.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // switch (how) { case 'workingDirectory': return '...'; }
    // ```
    return match how {
        AReadThatShowsAPathHolder::WorkingDirectory => {
            "change its working folder to one outside the worktree, or end it"
        }
        AReadThatShowsAPathHolder::OpenFile => "have it close the file, or end it",
        AReadThatShowsAPathHolder::Root
        | AReadThatShowsAPathHolder::RunningProgram
        | AReadThatShowsAPathHolder::Mapping
        | AReadThatShowsAPathHolder::Socket => "end it",
    };
}

/// What:
///  One way of keeping,
///  and how to end it.
/// Why:
///  The requirement is that a person can act on each.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theWayInWords(keeper, way): string
/// ```
fn the_way_in_words(
    keeper: &AKeeper,
    way: &AWayOfKeeping,
) -> String {
    return match way {
        AWayOfKeeping::Itself(how) => format!(
            "holds the worktree in {}; to end that, {}",
            how.said(),
            how_to_let_go(*how)
        ),
        AWayOfKeeping::AMount {
            at,
        } => format!(
            "sees a mount of it at {}; to end that: {}",
            escape_path(at),
            the_unmount_command(keeper, at.as_path())
        ),
        AWayOfKeeping::ALayer {
            option,
            folder,
            at,
        } => format!(
            "sees an overlay mounted at {} that uses {} as a layer ({option}); to end that, once nothing uses that overlay: {}",
            escape_path(at),
            escape_path(folder),
            the_unmount_command(keeper, at.as_path())
        ),
    };
}

/// What:
///  One keeper with every way it keeps the worktree.
/// Why:
///  A process is named once however many ways it has.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const entry = `- ${keeper.words}: ${keeper.ways.map(...).join('. It also ')}`;
/// ```
fn the_entry_of(keeper: &AKeeper) -> String {
    // What: `iter`, `map` and `collect` are an array's `map`; `|way|` is an arrow function's parameter.
    // Why:  each way becomes one piece of the entry.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const ways = keeper.ways.map(way => theWayInWords(keeper, way));
    // ```
    let ways: Vec<String> = keeper
        .ways
        .iter()
        .map(|way| return the_way_in_words(keeper, way))
        .collect();
    let others: String = if keeper.others_in_the_namespace == 0 {
        String::new()
    } else {
        format!(
            " ({} other process(es) share its mount namespace.)",
            keeper.others_in_the_namespace
        )
    };
    return format!("- {}: it {}.{others}", keeper.words, ways.join(". It "));
}

/// What:
///  The sentences about what the search could not read or did not reach.
/// Why:
///  What was not read may be what keeps the dataset.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function whatWasNotRead(found): string[]
/// ```
fn what_was_not_read(found: &WhoKeepsItBusy) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    if found.unread_processes > 0 || found.unread_tables > 0 {
        lines.push(format!(
            "Not read: the working folder, root, program or open files of {} process(es), and the mount table of {} mount namespace(s). This account may not read them.",
            found.unread_processes, found.unread_tables
        ));
    }
    if found.cut_rows > 0 {
        lines.push(format!(
            "{} row(s) of a mount table were cut short or could not be read.",
            found.cut_rows
        ));
    }
    // What: `if let` runs the block only when there is a bound that ended the search.
    // Why:  the bound and the list's size stop it differently.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (found.boundEnded !== undefined) lines.push(...);
    // ```
    if let Some(bound) = found.bound_ended {
        lines.push(format!(
            "The search stopped at its bound of {} s with {} process(es) not looked at.",
            bound.as_secs(),
            found.not_looked_at
        ));
    } else if found.not_looked_at > 0 {
        lines.push(format!(
            "The search stopped at its most named processes, with {} process(es) not looked at.",
            found.not_looked_at
        ));
    }
    return lines;
}

/// What:
///  The whole report of one search.
/// Why:
///  A report never says that nobody holds the worktree:
///  the search cannot prove it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theLinesAbout(found: Found): string[]
/// ```
pub(super) fn the_lines_about(found: &WhoKeepsItBusy) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    if let Some(refusal) = &found.listing_refused {
        lines.push(format!(
            "The processes could not be listed ({refusal}), so who keeps the dataset busy is not known."
        ));
        return lines;
    }
    if found.keepers.is_empty() {
        lines.push(String::from(
            "The search found no process, mount or overlay layer to name. What keeps the dataset busy may be among what could not be read, may have ended since, or may be something this search cannot see: a detached mount, a path written from another root or through a link, or a use inside the kernel.",
        ));
    } else {
        lines.push(String::from("Found keeping it busy:"));
        for keeper in &found.keepers {
            lines.push(the_entry_of(keeper));
        }
    }
    // What: `extend` appends a whole list.
    // Why:  what was not read follows what was found.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // lines.push(...whatWasNotRead(found));
    // ```
    lines.extend(what_was_not_read(found));
    return lines;
}

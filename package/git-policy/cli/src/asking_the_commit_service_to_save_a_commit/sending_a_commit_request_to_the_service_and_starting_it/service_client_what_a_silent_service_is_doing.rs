//! What:
//!  What the process of a commit service that sends nothing is doing:
//!  working,
//!  stopped,
//!  stuck,
//!  ended,
//!  or not to be seen at all.
//! Why:
//!  Silence alone does not tell a service that is slow from one that cannot answer:
//!  a commit ended after five quiet seconds on a computer whose disk was busy,
//!  and nothing was wrong with the service (issue 7306).
//!  The kernel says what a process does,
//!  so the client asks it,
//!  and only a service that has ended or can be shown to be stuck ends the command.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const found = watch.look(address); // 'working' | 'stopped' | 'stuck' | 'ended' | 'unseen'
//! ```

/// What:
///  The address a service listens at.
///  Its variants are a file path,
///  an abstract name and an inherited socket.
/// Why:
///  Only a file path has a folder beside it in which the service writes which process it is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Bind } from './service_server_socket_binding';
/// ```
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::finding_starting_and_ending_the_commit_service_and_removing_the_scratch_tree_after_its_landing::service_server_socket_binding::Bind;
/// What:
///  The note a service writes beside its address:
///  its process number and what tells that process from a later one of the same number.
///  `path` names the note,
///  `read` reads it,
///  `text` writes what it would say of a process now,
///  and `the_boot_a_note_names` says whether it was written since the computer started.
/// Why:
///  A number alone could by now belong to another program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { path, read, text, theBootANoteNames, TheBootANoteNames } from './service_server_pid_note_of_an_instance';
/// ```
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::finding_starting_and_ending_the_commit_service_and_removing_the_scratch_tree_after_its_landing::service_server_pid_note_of_an_instance::{
    ServerProcess,
    TheBootANoteNames,
    path as pid_note,
    read as read_note,
    text as note_text,
    the_boot_a_note_names,
};
/// What:
///  `parse_activity` reads a process's state letter and processor time out of the text of its `/proc` status line,
///  and `is_working` says whether that letter means running or waiting for the disk.
/// Why:
///  The push watch already reads these two,
///  and a second reader of the same line could disagree with it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { isWorking, parseActivity } from '@monochromatic-dev/starting-and-watching-programs';
/// ```
use monochromatic_starting_and_watching_programs::watching_a_started_program_until_it_stops_making_progress::push_progress_meter::{
    is_working,
    parse_activity,
};
/// What:
///  Reads a file as text without ever waiting for it to be written.
/// Why:
///  The one reader every file of this crate is read through;
///  the kernel's `/proc` files are plain files to it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readFile } from 'node:fs/promises';
/// ```
use crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::read_plain_text;
/// What:
///  The trait of everything text can be written to:
///  a terminal's error stream,
///  or a list of bytes.
/// Why:
///  The line of a look goes where the command's other lines go.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Writable } from 'node:stream';
/// ```
use std::io::Write;
/// What:
///  A length of time.
/// Why:
///  The words say how long the service has been quiet.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a number of milliseconds.
/// ```
use std::time::Duration;

/// What:
///  What one look at a quiet service found.
///  `enum` is a type that is one of the listed variants,
///  each with its own fields.
/// Why:
///  Only `Working` is waited for,
///  and each of the others is named to the person in its own words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ServiceIs =
///   | { kind: 'working'; pid: number; doing: string }
///   | { kind: 'stopped' | 'stuck' | 'ended'; pid: number }
///   | { kind: 'unseen' };
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum ServiceIs {
    /// The process is there and works,
    /// or has not yet been seen twice.
    Working {
        /// The process number,
        /// `i32` as the system calls take it (not `u32`).
        pid: i32,
        /// What it does,
        /// in words fixed in the program,
        /// so `&'static str` and not an owned `String`.
        doing: &'static str,
    },
    /// A signal or a debugger holds the process.
    Stopped {
        /// The process number.
        pid: i32,
    },
    /// No thread of it ran between two looks,
    /// and none waits for the disk or a processor.
    Stuck {
        /// The process number.
        pid: i32,
    },
    /// The process the note names is gone.
    Ended {
        /// The process number.
        pid: i32,
    },
    /// No note says which process serves this address,
    /// so nothing can be shown either way.
    Unseen,
}

impl ServiceIs {
    /// Whether the command goes on waiting for the service.
    pub(crate) fn is_working(self) -> bool {
        // What: `matches!` answers whether a value is of the named variant; `{ .. }` passes over its fields.
        // Why:  One variant of the five is waited for.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.kind === 'working';
        // ```
        return matches!(self, Self::Working { .. });
    }

    /// What:
    ///  The line a person reads about a service that has sent nothing for `quiet`,
    ///  or `None` when nothing could be seen.
    ///  `Option<String>` is text that may be absent,
    ///  TS's `string | undefined`.
    /// Why:
    ///  A wait says what it waits for,
    ///  and an end says what was found.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// words(quiet: Duration): string | undefined
    /// ```
    pub(crate) fn words(
        self,
        quiet: Duration,
    ) -> Option<String> {
        // What: `as_secs` counts whole seconds, and `.max(1)` answers the larger of that and one.
        // Why:  A part of a second is a second waited.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const seconds = Math.max(1, Math.floor(quiet / 1000));
        // ```
        let seconds: u64 = quiet.as_secs().max(1);
        // What: `match` picks the arm of the variant `self` is and names its fields; `Some(..)` is a present value
        //       and `None` an absent one; the last `match` is the function's answer.
        // Why:  Each finding has its own sentence.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // switch (this.kind) { case 'working': return `...`; case 'unseen': return undefined; }
        // ```
        return match self {
            Self::Working {
                pid,
                doing,
            } => Some(format!(
                "The commit service (process {pid}) has sent nothing for {seconds} seconds and is alive: {doing}. This commit \
                 waits for it; Ctrl-C withdraws the commit."
            )),
            Self::Stopped {
                pid,
            } => Some(format!(
                "The commit service (process {pid}) has sent nothing for {seconds} seconds and is stopped: a signal or a debugger \
                 holds it, so it cannot answer."
            )),
            Self::Stuck {
                pid,
            } => Some(format!(
                "The commit service (process {pid}) has sent nothing for {seconds} seconds and is stuck: none of its threads has \
                 run since the last look, and none waits for the disk or a processor."
            )),
            Self::Ended {
                pid,
            } => Some(format!("The commit service (process {pid}) has ended.")),
            Self::Unseen => None,
        };
    }
}

/// What:
///  What the looks at one quiet service remember between each other:
///  the process and how much it had run.
///  `(i32, u64)` is a pair,
///  TS's `[number, number]`.
/// Why:
///  A process that sleeps at the moment of one look may run a moment later,
///  so only two looks show that it runs no more.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class WatchOfASilentService { earlier?: [pid: number, ran: number] }
/// ```
#[derive(Debug, Default)]
pub(crate) struct WatchOfASilentService {
    /// What the look before this one counted,
    /// `None` before the first look and after the service spoke.
    earlier: Option<(i32, u64)>,
}

impl WatchOfASilentService {
    /// What:
    ///  Forgets the earlier look.
    ///  `&mut self` lends this value so it can be changed.
    /// Why:
    ///  A service that spoke since then ran,
    ///  and two looks on either side of that say nothing of each other.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// forget() { this.earlier = undefined; }
    /// ```
    pub(crate) fn forget(&mut self) {
        self.earlier = None;
    }

    /// What:
    ///  One look at the service that listens at `address`,
    ///  with the line it comes to written to `notices`.
    ///  `&mut dyn Write` lends any writer.
    /// Why:
    ///  Both waits of a command say what they found in the same words.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// lookAndSay(address: Bind, quiet: Duration, notices: Writable): ServiceIs
    /// ```
    pub(crate) fn look_and_say(
        &mut self,
        address: &Bind,
        quiet: Duration,
        notices: &mut dyn Write,
    ) -> ServiceIs {
        let found: ServiceIs = self.look(address);
        // What: `if let Some(words)` runs the block only when there is a line to say, and `writeln!` writes it with a newline.
        // Why:  A look that could see nothing has nothing to say.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (words !== undefined) notices.write(words + '\n');
        // ```
        if let Some(words) = found.words(quiet) {
            let _written = writeln!(notices, "{words}");
        }
        return found;
    }

    /// What:
    ///  One look at the service that listens at `address`.
    ///  `&Bind` lends the address for this call alone.
    /// Why:
    ///  It is asked once for each silence bound that passes with nothing said.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// look(address: Bind): ServiceIs
    /// ```
    pub(crate) fn look(
        &mut self,
        address: &Bind,
    ) -> ServiceIs {
        // What: `let Some(service) = ... else` takes the note out of the `Option`, or runs the block that ends the call.
        // Why:  With no note nothing can be shown of the process.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const service = theProcessServing(address); if (service === undefined) return { kind: 'unseen' };
        // ```
        let Some(service) = the_process_serving(address) else {
            return ServiceIs::Unseen;
        };
        let pid: i32 = service.pid;
        // What: The note's line is compared with the line a note of the process now numbered `pid` would hold;
        //       `.as_deref()` lends the `Option<String>` as `Option<&str>` so the two compare.
        // Why:  A process that is gone, or a later one of the same number, writes another line.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (noteText(pid) !== `${pid} ${service.identity}\n`) return { kind: 'ended', pid };
        // ```
        if note_text(pid).as_deref() != Some(format!("{pid} {}\n", service.identity).as_str()) {
            return ServiceIs::Ended {
                pid,
            };
        }
        let Some(threads) = threads_of(pid) else {
            return ServiceIs::Ended {
                pid,
            };
        };
        if threads.state == 'T' || threads.state == 't' {
            return ServiceIs::Stopped {
                pid,
            };
        }
        if threads.state == 'Z' || threads.state == 'X' {
            return ServiceIs::Ended {
                pid,
            };
        }
        // What: `.replace(..)` stores this look's count and hands back the one stored before it.
        // Why:  The comparison below is between this look and that one.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const before = this.earlier; this.earlier = [pid, threads.ran];
        // ```
        let before: Option<(i32, u64)> = self.earlier.replace((pid, threads.ran));
        if threads.waits_for_the_disk {
            return ServiceIs::Working {
                pid,
                doing: "a thread of it waits for the disk",
            };
        }
        if threads.runs_or_waits_for_a_processor {
            return ServiceIs::Working {
                pid,
                doing: "a thread of it runs or waits for a processor",
            };
        }
        if before == Some((pid, threads.ran)) {
            return ServiceIs::Stuck {
                pid,
            };
        }
        return ServiceIs::Working {
            pid,
            doing: "it is there and not stopped",
        };
    }
}

/// What:
///  The note of the service listening at `address`:
///  the file beside a socket `<instance>.sock` named `<instance>.pid`,
///  written since this computer started.
/// Why:
///  A note of an earlier start names a process number that means nothing now.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theProcessServing(address: Bind): ServerProcess | undefined
/// ```
fn the_process_serving(address: &Bind) -> Option<ServerProcess> {
    // What: `let Bind::Path(socket) = address else` takes the path out of the one variant that has one.
    // Why:  An abstract name has no folder, so no note.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (address.kind !== 'path') return undefined;
    // ```
    let Bind::Path(socket) = address else {
        return None;
    };
    // What: The trailing `?` ends the function with `None` when the value before it is absent; `file_stem` is the file
    //       name without its ending, and `to_str` reads it as text where it is valid UTF-8.
    // Why:  The note is found by the folder and the instance's name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const note = readNote(join(dirname(socket), `${parse(socket).name}.pid`));
    // ```
    let note: ServerProcess =
        read_note(pid_note(socket.parent()?, socket.file_stem()?.to_str()?).as_path())?;
    if !matches!(
        the_boot_a_note_names(note.identity.as_str()),
        TheBootANoteNames::Here
    ) {
        return None;
    }
    // What: `Some(note)` is the present variant of `Option`, and as the last line it is the function's answer.
    // Why:  This note can be compared with what the kernel says.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return note;
    // ```
    return Some(note);
}

/// What:
///  What the threads of one process show together.
/// Why:
///  A process works when any of its threads does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Threads = { state: string; waitsForTheDisk: boolean; runsOrWaitsForAProcessor: boolean; ran: number };
/// ```
struct Threads {
    /// The state letter of the process's first thread,
    /// a `char` (one character,
    /// not a `String`).
    state: char,
    /// Whether any thread is in the kernel's wait for the disk.
    waits_for_the_disk: bool,
    /// Whether any thread runs or waits for a processor.
    runs_or_waits_for_a_processor: bool,
    /// A number that only grows,
    /// and grows whenever any thread runs.
    /// `u64` (not `u32`) holds nanoseconds for centuries.
    ran: u64,
}

/// What:
///  Reads the threads of process `pid` from the kernel's `/proc` folder,
///  `None` when the process is gone.
/// Why:
///  The kernel's word needs nothing of the quiet service.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function threadsOf(pid: number): Threads | undefined
/// ```
fn threads_of(pid: i32) -> Option<Threads> {
    // What: `read_plain_text` answers the whole file or an error, `.ok()?` ends the function on the error.
    // Why:  The first thread's state is the process's own.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const first = await readFile(`/proc/${pid}/stat`, 'utf8');
    // ```
    let first: String = read_plain_text(std::path::Path::new(&format!("/proc/{pid}/stat"))).ok()?;
    let (state, _ticks): (char, u64) = parse_activity(first.as_str())?;
    let mut found: Threads = Threads {
        state,
        waits_for_the_disk: false,
        runs_or_waits_for_a_processor: false,
        ran: 0,
    };
    // What: `for task in entries.flatten()` walks the folder's entries and passes over those that could not be read.
    // Why:  Each thread has a folder of its own, and one that ended meanwhile is no loss.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const task of await readdir(`/proc/${pid}/task`)) { ... }
    // ```
    for task in std::fs::read_dir(format!("/proc/{pid}/task"))
        .ok()?
        .flatten()
    {
        let Ok(line) = read_plain_text(task.path().join("stat").as_path()) else {
            continue;
        };
        let Some((letter, ticks)) = parse_activity(line.as_str()) else {
            continue;
        };
        // What: `is_working` answers for running (`R`) and waiting for the disk (`D`), and `|=` keeps a `true` once found.
        // Why:  The two are told apart for the words the person reads.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // found.waitsForTheDisk ||= letter === 'D'; found.runsOrWaitsForAProcessor ||= letter === 'R';
        // ```
        found.waits_for_the_disk |= is_working(letter) && letter == 'D';
        found.runs_or_waits_for_a_processor |= is_working(letter) && letter == 'R';
        // What: `saturating_add` adds and stops at the largest number instead of wrapping to zero.
        // Why:  The count of one thread is its time on a processor and the number of times it was given one, which grows
        //       even for a run too short to count as time; `ticks` stands in where the kernel keeps no such file.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // found.ran += (await schedstatSum(task)) ?? ticks;
        // ```
        found.ran = found
            .ran
            .saturating_add(scheduled(task.path().as_path()).unwrap_or(ticks));
    }
    return Some(found);
}

/// What:
///  The time on a processor and the number of turns of the thread whose folder is `task`,
///  added together,
///  from its `schedstat` line `<ran> <waited> <turns>`.
///  `&std::path::Path` lends the folder's path.
/// Why:
///  Either figure grows when the thread runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function scheduled(task: string): number | undefined
/// ```
fn scheduled(task: &std::path::Path) -> Option<u64> {
    let line: String = read_plain_text(task.join("schedstat").as_path()).ok()?;
    // What: `split_whitespace` gives the words one after another; `next()?` takes the next one, and `nth(1)?` passes
    //       over one and takes the one after; `parse().ok()?` reads it as a number.
    // Why:  The middle figure, time spent waiting for a processor, is not wanted.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [ran, , turns] = line.split(/\s+/).map(Number);
    // ```
    let mut words: std::str::SplitWhitespace<'_> = line.split_whitespace();
    let ran: u64 = words.next()?.parse().ok()?;
    let turns: u64 = words.nth(1)?.parse().ok()?;
    return Some(ran.saturating_add(turns));
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "service_client_what_a_silent_service_is_doing_tests.rs"]
mod tests;

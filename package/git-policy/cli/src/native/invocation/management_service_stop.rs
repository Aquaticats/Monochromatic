//! What:
//!  `git monochromatic-git-policy-cli service stop`:
//!  asks this worktree's commit service to finish what it holds and leave,
//!  says what became of it,
//!  and ends one that is there and does not answer or does not leave.
//! Why:
//!  The owner's decision of 2026-11-12 makes the commit service the wrapper's own:
//! "The commit service is started,
//!  found,
//!  replaced and stopped by the wrapper itself,
//!  as Bazel's client does with its server.
//!  The wrapper is whole on a machine with no systemd,
//!  and on one that has it,
//!  no commit depends on it."
//! (`doc/decision/cli-git-commit-service-needs-no-service-manager-owner-answers-2026-11-12.md`).
//! So a person who must end a service by hand has a word of the wrapper's own,
//!  and this is it.
//! The sentence of a commit whose service stopped names this command
//! (`landing/service_messages_what_a_failure_gives_a_person.rs`,
//!  `STOP_THE_SERVICE_COMMAND`),
//!  because a machine with no service manager has no `systemctl` to restart it with.
//!  The ask is the retire message a commit already sends when it replaces a service of another release
//! (`service_client_listen_and_ask_to_retire.rs`),
//!  over this worktree's own address.
//!  The ending is round A3's own:
//!  the note the service writes with its birth identity says which process serves the address,
//!  and the signal travels through the kernel's handle for that process
//! (`service_ended_through_a_pinned_handle.rs`),
//!  so the number the kernel may have given to another program is never signalled,
//!  and a service this command did not start is left alone by that proof.
//!  Nothing here reaches a service manager or a session bus.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const action = planServiceStop(globalArguments, environment, realGit); // { code, stdout, stderr }
//! ```

use crate::action::Action;
use crate::child_environment::environment_value;
use crate::management_service_repository_selection::{
    Selection,
    status_git_dir,
};
use crate::service_address_of_a_worktree::socket_address_of;
use crate::service_client_listen_and_ask_to_retire::{
    START_WAIT,
    ask_to_retire,
};
use crate::service_ended_through_a_pinned_handle::{
    CauseOfAnUnprovenNote,
    Ended,
    end_the_service,
};
use crate::service_host_of_a_worktree::runtime_directory;
use crate::service_instance::{
    socket_path,
    try_instance_of,
};
use crate::service_server::{
    Bind,
    address_text,
};
use crate::service_server_pid_note_of_an_instance::{
    ServerProcess,
    path as pid_note,
    read as read_note,
};
use crate::service_server_start_greeting::{
    GREETING_POLL,
    accepts,
    answered,
};
use std::ffi::OsString;
use std::path::{
    Path,
    PathBuf,
};
use std::time::{
    Duration,
    Instant,
};

/// What:
///  The command as a person types it,
///  named in every message about it.
/// Why:
///  A failure that says which command failed is one a person can run again,
///  and this program's every other command names itself the same way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const COMMAND = 'git monochromatic-git-policy-cli service stop';
/// ```
const COMMAND: &str = "git monochromatic-git-policy-cli service stop";

/// What:
///  How long the command looks away between two asks whether the address is free:
///  a `Duration`,
///  whose siblings a reader might expect are `Instant` and a count of milliseconds.
/// Why:
///   The two waits here are the same question asked again and again,
///  and the start's own wait polls at this cadence (`GREETING_POLL`),
///  so a service that leaves is seen as soon as the start would see a greeting rather than a moment later.
///  It is a cadence,
///  never a bound:
///  no wait of this command ends here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const POLL = GREETING_POLL; // 25 milliseconds between two looks
/// ```
const POLL: Duration = GREETING_POLL;

/// What:
///  The one bound of this command:
///  how long a service it asked to leave is waited for,
///  and how long a service it ended is waited for to stop taking connections.
/// Why:
///  It is one start's bound,
///  taken from the constant that already stands for the same wait:
/// `START_WAIT` is "how long the client waits for a service to start or to retire when it cannot ask the service
/// manager how the start is going",
///  and it was measured on this repository's own commit timing log
/// (`service_client_listen_and_ask_to_retire.rs`):
/// ten times the slowest of 52 cold starts (1,041 ms),
///  and the 70 commits that asked an older service to retire all reached it within that same 1,041 ms,
///  on 2026-11-03.
/// A service finishing the batch it holds does so inside the time a start is given,
/// so the same number is what a person pays at most for a service that cannot be ended.
/// One constant,
///  because the two waits are one question:
///  is the address free now?
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const STOP_BOUND = START_WAIT; // 10 seconds
/// ```
pub(crate) const STOP_BOUND: Duration = START_WAIT;

/// What:
///  Why this command is asking a service to end:
///  it answered nothing at all,
///  or it answered,
///  was asked to leave,
///  and did not.
/// Why:
///   The two states are the ones a person meets,
///  and the sentence the command ends with must say which one it was,
///  because one means "the service had stopped inside itself" and the other means "the service did not finish what it
///  held in time".
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Asked = 'answered-nothing' | 'did-not-leave';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Asked {
    /// Something holds the address and greets nothing.
    AnsweredNothing,
    /// The service greeted,
    /// was asked to leave,
    /// and still held the address at `STOP_BOUND`.
    DidNotLeave,
}

/// What:
///  An exit that stopped nothing,
///  with the reason on standard error.
/// Why:
///   Every refusal of this command changes nothing and says what to do,
///  and one place that writes the command's own name keeps the three failures spelled the same way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const refused = (reason: string) => ({ code: 1, stdout: '', stderr: `${COMMAND}: ${reason}\n` });
/// ```
fn refused(reason: &str) -> Action {
    // What: `Action::Exit` is the plan that prints and leaves, and `String::new()` an empty standard output.
    // Why:  A failure owes the person the reason and nothing on standard output.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { code: 1, stdout: '', stderr: `${COMMAND}: ${reason}\n` };
    // ```
    return Action::Exit {
        code: 1,
        stdout: String::new(),
        stderr: format!("{COMMAND}: {reason}\n"),
    };
}

/// What:
///  An exit that succeeded,
///  with the one sentence the person reads.
/// Why:
///   Every answer of this command is a sentence about what became of the service,
///  and four of them are not failures.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const stopped = (sentence: string) => ({ code: 0, stdout: `${sentence}\n`, stderr: '' });
/// ```
fn stopped(sentence: &str) -> Action {
    // What: `Action::Exit` with code 0 is the plan that prints and leaves well, and the sentence ends in one line feed.
    // Why:  Every sentence of this command is a whole line, as every other management word's is.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { code: 0, stdout: `${sentence}\n`, stderr: '' };
    // ```
    return Action::Exit {
        code: 0,
        stdout: format!("{sentence}\n"),
        stderr: String::new(),
    };
}

/// What:
///  Waits,
///  bounded by `STOP_BOUND`,
///  until nothing takes a connection at `address`,
///  and answers whether it became free.
/// Why:
///   A service that was asked to leave finishes the batch it holds first,
///  and one that was ended stops taking connections a moment later,
///  so both answers to "is it gone?"
///  are a wait and not one look.
///  The wait is bounded because a service that never stops taking connections must not hold the person for ever.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const freeWithin = (address, bound) => { const deadline = Date.now() + bound; while (true) { if (!accepts(address)) return true; if (Date.now() >= deadline) return false; sleep(POLL); } };
/// ```
fn free_within(address: &Bind) -> bool {
    // What: `Instant::now() + STOP_BOUND` is the moment this wait ends, kept as a fixed instant rather than a count.
    // Why:  A deadline is compared against the clock, so the looks between two of them cannot stretch it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const deadline = Date.now() + STOP_BOUND;
    // ```
    let deadline: Instant = Instant::now() + STOP_BOUND;
    loop {
        // What: `accepts` connects once and answers whether any process holds the address.
        // Why:  Nothing accepting is the state this command is waiting for, and it is the same question a start asks.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!accepts(address)) return true;
        // ```
        if !accepts(address) {
            return true;
        }
        // `Instant::now() >= deadline` reads the clock once per look and ends the wait at its bound.
        if Instant::now() >= deadline {
            return false;
        }
        // What: `std::thread::sleep` gives the processor away for one cadence.
        // Why:  A loop that asked without pausing would spend a core of the person's machine for the whole bound.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // sleep(POLL);
        // ```
        std::thread::sleep(POLL);
    }
}

/// What:
///  The sentence for a service this command ended through the note that names it.
/// Why:
///   The person learns what happened to the service and where the batch it held went,
///  and the two states say it differently:
///  one never answered,
///  the other was asked and did not leave in time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const endedWords = (instance, pid, asked) => asked === 'answered-nothing' ? `... was there and answered nothing ...` : `... was asked to leave and did not within ${STOP_BOUND.as_secs()} seconds ...`;
/// ```
fn ended_words(
    instance: &str,
    pid: i32,
    asked: Asked,
) -> String {
    // What: `match` reads which of the two states this ending answered.
    // Why:  The sentence must say what the service did, and only the state knows that.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (asked === 'answered-nothing') return `...`;
    // return `...`;
    // ```
    return match asked {
        // `format!` builds one sentence of the two facts the person needs: which service, and that it is gone.
        Asked::AnsweredNothing => format!(
            "The commit service of this worktree (instance {instance}) was there and answered nothing, so it was ended (pid {pid}) through the note that names it, and its address is free."
        ),
        // `STOP_BOUND.as_secs()` says the wait the person paid, and the journal sentence says where the batch went.
        Asked::DidNotLeave => format!(
            "The commit service of this worktree (instance {instance}, pid {pid}) was asked to leave and did not within {} seconds, so it was ended through the note that names it, and its address is free. The batch it held is in its journal, and the next commit of this worktree has it recovered.",
            STOP_BOUND.as_secs()
        ),
    };
}

/// What:
///  The clause a stop's failure uses when the note it read names a process that is not there any more.
/// Why:
///  A person acts on which of the four states they are in:
///  this one needs nothing of them,
///  a note this release cannot prove is one to look at,
///  a note of another boot is what a reboot left,
///  and an address with no note at all is one this command cannot end.
///  This clause is used only where a note was read,
///  so it never says a note names no process on an address that holds no note.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NO_LIVING_PROCESS = 'names no process that is still running';
/// ```
const NO_LIVING_PROCESS: &str = "names no process that is still running";

/// What:
///  The clause for an address this command found no note beside,
///  or a note whose text it could not read as one this program writes.
/// Why:
///  A service at an abstract name writes no note,
///  because an abstract name has no folder a note can sit in
///  (`service_server_pid_note_of_an_instance.rs`),
///  and a file of another shape is no note either.
///  Saying that such a note "names no process that is still running" would name a note the person cannot find,
///  so the cause names what stands instead:
///  no note,
///  and the reason a service can leave none.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NO_NOTE = 'is not there or holds no note this command can read, so nothing names the process that serves that address: a service at an abstract name writes no note at all';
/// ```
const NO_NOTE: &str = "is not there or holds no note this command can read, so nothing names the process that serves that address: a service at an abstract name writes no note at all";

/// What:
///  The clause for a note whose boot this host cannot match:
///  a note an earlier release wrote,
///  and one a host that cannot read its own boot identity wrote.
/// Why:
///  Every such note was true of the old words in all four states,
///  because the general claim ("this command could not prove the note's process") holds wherever the ending proved
///  nothing.
///  What the sentence may not do is name this cause for the states the ending met after the boot was proved this
///  host's:
///  a start time the note does not spell,
///  and a descriptor or a signal the kernel refused.
///  So the cause travels with the answer and each clause names the one it was given
///  (the round that held `f18f994941`, 2026-12-06).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NOT_PROVEN_AT_THE_BOOT = 'is a note whose process this command could not prove, because it carries no boot identity this host can match: what a note an earlier release wrote, and what a note of a host whose own boot identity cannot be read, look like';
/// ```
const NOT_PROVEN_AT_THE_BOOT: &str = "is a note whose process this command could not prove, because it carries no boot identity this host can match: what a note an earlier release wrote, and what a note of a host whose own boot identity cannot be read, look like";

/// What:
///  The clause for a note of this boot whose identity holds no start time the kernel wrote.
/// Why:
///  The boot part was proved this host's,
///  and the number the note names no longer spells the process's birth,
///  so there is no member to prove and nothing to signal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NOT_PROVEN_AT_THE_START_TIME = 'is a note of this boot whose process this command could not prove, because the start time its identity holds is not the number the kernel writes';
/// ```
const NOT_PROVEN_AT_THE_START_TIME: &str = "is a note of this boot whose process this command could not prove, because the start time its identity holds is not the number the kernel writes";

/// What:
///  The clause for a note of this boot whose process no descriptor could hold:
///  a handle the kernel refused,
///  or a record it would not show.
/// Why:
///  The boot part was proved this host's,
///  so the note names a process of this boot,
///  and what refused the ending is the kernel's own answer about holding it:
///  a descriptor a limit refused,
///  which a real gate test met
///  (`doc/troubleshooting/a-gate-test-that-signalled-the-first-process-of-its-container.md`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NOT_PROVEN_AT_THE_HANDLE = 'is a note of this boot whose process this command could not prove, because the kernel refused a handle for it, or the record of it could not be read';
/// ```
const NOT_PROVEN_AT_THE_HANDLE: &str = "is a note of this boot whose process this command could not prove, because the kernel refused a handle for it, or the record of it could not be read";

/// What:
///  The clause for a note of this boot whose signal the kernel refused.
/// Why:
///  The descriptor held the process,
///  and the kernel answered for the signal itself,
///  so nothing was sent and nothing is known about the service.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NOT_PROVEN_AT_THE_SIGNAL = 'is a note of this boot whose process this command could not prove, because the kernel refused the signal sent through the handle for it';
/// ```
const NOT_PROVEN_AT_THE_SIGNAL: &str = "is a note of this boot whose process this command could not prove, because the kernel refused the signal sent through the handle for it";

/// What:
///  The clause for a platform that gives no descriptor to tie a signal to a process.
/// Why:
///  No build the release ships on Linux reaches it,
///  and a platform without the descriptor still owes a person the cause it met rather than a boot it proved.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NOT_PROVEN_AT_THE_PLATFORM = 'is a note this command could not prove, because this platform gives no handle to a process';
/// ```
#[cfg(not(target_os = "linux"))]
const NOT_PROVEN_AT_THE_PLATFORM: &str =
    "is a note this command could not prove, because this platform gives no handle to a process";

/// What:
///  The clause for the note this command found but did not start,
///  which is not this command's to end.
/// Why:
///  A service another command started is left alone,
///  and a clause that named a missing boot or a refused handle would name a cause that is not this one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NOT_OURS = 'names a process this command did not start, so it is left alone and nothing was sent to it';
/// ```
const NOT_OURS: &str =
    "names a process this command did not start, so it is left alone and nothing was sent to it";

/// What:
///  The clause one ending's own cause prints,
///  in the words a person reads.
/// Why:
///  The ending's step is the only place that can tell the four causes apart,
///  and the sentence's clause is chosen here rather than guessed from the note:
///  a note that carries no boot identity this host can match is one cause,
///  and a note of this boot whose start time,
///  handle or signal refused the ending is each another.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const theClauseOfAnUnprovenNote = (cause) => ({ 'the-boot-is-not-this-hosts': NOT_PROVEN_AT_THE_BOOT, 'the-note-spells-no-start-time': NOT_PROVEN_AT_THE_START_TIME, 'the-process-could-not-be-held': NOT_PROVEN_AT_THE_HANDLE, 'the-kernel-refused-the-signal': NOT_PROVEN_AT_THE_SIGNAL })[cause];
/// ```
fn the_clause_of_an_unproven_note(cause: CauseOfAnUnprovenNote) -> &'static str {
    // `match` reads the one cause this ending carried, and each arm answers the clause that names it.
    return match cause {
        CauseOfAnUnprovenNote::TheBootIsNotThisHosts => NOT_PROVEN_AT_THE_BOOT,
        CauseOfAnUnprovenNote::TheNoteSpellsNoStartTime => NOT_PROVEN_AT_THE_START_TIME,
        CauseOfAnUnprovenNote::TheProcessCouldNotBeHeld => NOT_PROVEN_AT_THE_HANDLE,
        CauseOfAnUnprovenNote::TheKernelRefusedTheSignal => NOT_PROVEN_AT_THE_SIGNAL,
        #[cfg(not(target_os = "linux"))]
        CauseOfAnUnprovenNote::ThePlatformGivesNoHandle => NOT_PROVEN_AT_THE_PLATFORM,
    };
}

/// What:
///  The clause for a note that names a boot this machine is not in.
/// Why:
///  A process number and a start tick of an ended boot mean nothing here,
///  so the person is told which fact refused the ending.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ANOTHER_BOOT = 'names another boot';
/// ```
const ANOTHER_BOOT: &str = "names another boot";

/// What:
///  The failure for a state this command could not end:
///  it found no note beside the address,
///  the note names no process that is still running,
///  nothing could be proven about the process it names,
///  for each cause its own ending carried,
///  or it names another boot.
/// Why:
///   A person whose service is there and cannot be ended is owed the address,
///  the note's path,
///  and the two ways on:
///  end what holds that address yourself,
///  or remove the address and the note once nothing is left.
///  Sending nothing is what keeps a process the note does not name alive,
///  which is the whole point of the note.
///  The cause is the caller's clause,
///  so the sentence's spellings live beside the endings that choose them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const nothingWasSent = (instance, address, note, cause) => ({ code: 1, ..., stderr: `${COMMAND}: ... ${cause} ...` });
/// ```
fn nothing_was_sent(
    address: &Bind,
    note: &Path,
    instance: &str,
    cause: &str,
) -> Action {
    // What: `address_text` names the address as a person can act on: a path, or the name an abstract socket has.
    // Why:  An abstract socket has no file to look at, so a sentence that gave only a missing path would name nothing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const where = addressText(address);
    // ```
    let where_at: String = address_text(address);
    return refused(
        format!(
            "the commit service of this worktree (instance {instance}) is there at {where_at} and does not answer, and the note beside its address ({note}) {cause}, so nothing was sent and nothing else was changed. Look at what holds that address and end that process yourself, or remove the address and the note once nothing is left.",
            note = note.display()
        )
        .as_str(),
    );
}

/// What:
///  Ends this worktree's service through the note round A3 writes,
///  when the address takes connections and greets nothing.
/// Why:
///   A service stopped inside its own process,
///  under a debugger or in a kernel wait takes connections and greets nothing,
///  and "there was nothing to stop" about it would send the person back to the same failure.
///  What ends it is the note the service wrote with its own birth identity,
///  never a number this command guessed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const endOneThatAnswersNothing = (address, directory, instance) => endIt(address, directory, instance, 'answered-nothing');
/// ```
fn end_one_that_answers_nothing(
    address: &Bind,
    directory: &Path,
    instance: &str,
) -> Action {
    return end_it(address, directory, instance, Asked::AnsweredNothing);
}

/// What:
///  Ends this worktree's service through the note round A3 writes,
///  when it greeted,
///  was asked to leave,
///  and still held the address at `STOP_BOUND`.
/// Why:
///   A service held inside a landing that never ends answers "it finishes the batch it holds first" for ever,
///  and the batch is not lost:
///  it is in the journal,
///  and the next service recovers it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const endOneThatDidNotLeave = (address, directory, instance) => endIt(address, directory, instance, 'did-not-leave');
/// ```
fn end_one_that_did_not_leave(
    address: &Bind,
    directory: &Path,
    instance: &str,
) -> Action {
    return end_it(address, directory, instance, Asked::DidNotLeave);
}

/// What:
///  The ending both states go through:
///  reads the note for the process it names,
///  asks round A3's door to end that service,
///  and answers the person for each of the door's four answers.
/// Why:
///   One ending,
///  so the two states cannot end a service in two different ways,
///  and every answer of the door is told apart:
///  a signal the kernel took,
///  a process that is not there any more,
///  a process nothing can be proven about,
///  and a service that is not this command's to end.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const endIt = (address, directory, instance, asked) => { const note = pidNote(directory, instance); const named = readNote(note); const ended = endTheService(directory, instance, undefined); ... };
/// ```
fn end_it(
    address: &Bind,
    directory: &Path,
    instance: &str,
    asked: Asked,
) -> Action {
    // What: `pid_note` names the file beside the address, which is where the service wrote its own process.
    // Why:  Every reader and writer of that note asks for it by this one name, so the command reads the file the
    //      service wrote and no guess beside it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const note = pidNote(directory, instance);
    // ```
    let note: PathBuf = pid_note(directory, instance);
    // What: `read_note` gives the process the note names, or nothing when the file is not one this program wrote.
    // Why:  The pid is what the sentence names, so a person can find that process in their own tools.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const named = readNote(note);
    // ```
    let named: Option<ServerProcess> = read_note(note.as_path());
    // What: `end_the_service(directory, instance, None)` is round A3's ending: `None` says this command names no process
    //      it started itself, so the door ends whatever process the worktree's own note proves.
    // Why:  A second ending written here would be a second proof of which process serves the address,
    //      which is the one thing the note exists to decide.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const answered = endTheService(directory, instance, undefined);
    // ```
    let answered: Ended = end_the_service(directory, instance, None);
    // What: `map_or(0, ...)` reads the note's number, or 0 when the note names nothing.
    // Why:  A `Taken` or `Gone` answer may arrive with no note at all, and 0 is a number no process has, which the
    //      sentence then does not print.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const pid = named?.pid ?? 0;
    // ```
    let pid: i32 = named.as_ref().map_or(0, |service| {
        return service.pid;
    });
    // What: `match` reads the four answers the door gives, and each one ends this command differently.
    // Why:  "the signal was taken", "it was already gone", "nothing could be proven" and "it is not mine to end" are
    //      four different things for the person to be told.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // switch (answered) { case 'sent': ...; case 'gone': ...; default: ... }
    // ```
    return match answered {
        // What: `Ended::Sent` is the kernel taking the signal for the process the note names.
        // Why:  The service is gone, so the only question left is whether its address became free.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // case 'sent': return afterTheEnding(address, instance, pid, asked);
        // ```
        Ended::Sent => after_the_ending(address, directory, instance, pid, asked),
        // What: `Ended::Gone` is no process the note names being there any more, so nothing was sent.
        // Why:  A service that left as it was asked is an answer, and a service that was already gone is not an
        //      ending this command may claim. The clause is the one the note's own presence decides, because a
        //      service at an abstract name writes no note, and a sentence that said a note names no process would
        //      name a note the person cannot find (the second-pass read of `0.6.1-alpha.63`'s finding L8).
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // case 'gone': return asked === 'did-not-leave' ? itLeftByItself(address, directory, instance) : nothingWasSent(address, note, instance, named === undefined ? NO_NOTE : NO_LIVING_PROCESS);
        // ```
        Ended::Gone => {
            if asked == Asked::DidNotLeave {
                return it_left_by_itself(address, directory, instance);
            }
            // What: the clause this answer prints, chosen by whether a note was read at all.
            // Why:  only a note that exists can name a process that has gone, and an address with no note is the
            //       state a service at an abstract name leaves.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const cause = named === undefined ? NO_NOTE : NO_LIVING_PROCESS;
            // ```
            let cause: &str = if named.is_none() {
                NO_NOTE
            } else {
                NO_LIVING_PROCESS
            };
            nothing_was_sent(address, note.as_path(), instance, cause)
        }
        // What: `Ended::AnotherBoot` is a note a boot that has ended wrote, naming no process of this boot.
        // Why:  Nothing may be signalled for it, and the person is told which boot the note names.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // case 'another-boot': return nothingWasSent(address, note, instance, ANOTHER_BOOT);
        // ```
        Ended::AnotherBoot => nothing_was_sent(address, note.as_path(), instance, ANOTHER_BOOT),
        // What: `Ended::Unproven` is nothing known about the service, and the ending says which cause it met.
        // Why:  The four causes are four different things to do next, and one clause for all of them named a cause
        //      that was false for three (the round that held `f18f994941`, 2026-12-06).
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // case 'unproven': return nothingWasSent(address, note, instance, theClauseOfAnUnprovenNote(answered.cause));
        // ```
        Ended::Unproven {
            cause,
        } => nothing_was_sent(
            address,
            note.as_path(),
            instance,
            the_clause_of_an_unproven_note(cause),
        ),
        // What: `Ended::NotOurs` is a note naming a process this command did not start.
        // Why:  Such a service is left alone, and the clause says so rather than naming a cause about its boot.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // case 'not-ours': return nothingWasSent(address, note, instance, NOT_OURS);
        // ```
        Ended::NotOurs => nothing_was_sent(address, note.as_path(), instance, NOT_OURS),
    };
}

/// What:
///  The answer for a service this command ended,
///  or a failure naming what still holds its address.
/// Why:
///   An ending is complete only when the address is free,
///  and a service that was killed leaves its socket to the kernel for a moment:
///  a person told "it was ended" while something still answered at that address would be sent back to the same
///  failure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const afterTheEnding = (address, instance, pid, asked) => freeWithin(address) ? { code: 0, stdout: endedWords(...) } : { code: 1, ... };
/// ```
fn after_the_ending(
    address: &Bind,
    directory: &Path,
    instance: &str,
    pid: i32,
    asked: Asked,
) -> Action {
    // What: `free_within(address)` waits up to `STOP_BOUND` for nothing to take connections.
    // Why:  The sentence "and its address is free" is a claim about the address, so it is read and not assumed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!freeWithin(address)) return stillTaken(address, directory, instance, pid);
    // ```
    if !free_within(address) {
        return still_taken(address, directory, instance, pid, asked);
    }
    // What: `stopped(...)` prints `ended_words` as this command's success.
    // Why:  The service is ended and the address is free, which is the whole of what the person asked for.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { code: 0, stdout: `${endedWords(instance, pid, asked)}\n`, stderr: '' };
    // ```
    return stopped(ended_words(instance, pid, asked).as_str());
}

/// What:
///  The answer for a service that ended after it was asked to leave,
///  before its bound ran out.
/// Why:
///   A service that leaves when it is asked is the ordinary answer,
///  and the address is still waited for,
///  because a socket that was closed a moment ago is not a socket file that is gone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const itLeftByItself = (address, directory, instance) => freeWithin(address) ? { code: 0, stdout: '... ended as it was asked to leave ...' } : stillTaken(address, directory, instance, 0, 'did-not-leave');
/// ```
fn it_left_by_itself(
    address: &Bind,
    directory: &Path,
    instance: &str,
) -> Action {
    // `free_within` asks once more whether anything takes connections, for the reason the ending waits.
    if !free_within(address) {
        return still_taken(address, directory, instance, 0, Asked::DidNotLeave);
    }
    // What: `stopped` prints the sentence that the service went while it was being asked.
    // Why:  The person learns that nothing was signalled, which is the difference between "ended by this command"
    //      and "ended by itself".
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return stopped(`The commit service of this worktree (instance ${instance}) ended as it was asked to leave, and its address is free.`);
    // ```
    return stopped(
        format!(
            "The commit service of this worktree (instance {instance}) ended as it was asked to leave, and its address is free."
        )
        .as_str(),
    );
}

/// What:
///  The failure for an address that something still takes connections at after the ending.
/// Why:
///   The person must be able to see which address it is,
///  which note names the process this command tried to end,
///  and what to do,
///  because a process that is not the note's can hold that address.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const stillTaken = (address, directory, instance, pid) => ({ code: 1, ..., stderr: `${COMMAND}: ... still taken ...` });
/// ```
fn still_taken(
    address: &Bind,
    directory: &Path,
    instance: &str,
    pid: i32,
    asked: Asked,
) -> Action {
    // What: `address_text` and `pid_note` name the two facts the person acts on: the address that is taken, and the
    //      note beside it.
    // Why:  Naming the note is what lets a person tell whether the process the command ended is the one the address
    //      belonged to.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const where = addressText(address); const note = pidNote(directory, instance);
    // ```
    let where_at: String = address_text(address);
    let note: PathBuf = pid_note(directory, instance);
    // What: `asked` picks the clause that says what the command did before the address stayed taken.
    // Why:  "it was ended" and "it was asked to leave" are different states a person reads differently.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const did = asked === 'did-not-leave' ? `was asked to leave and did not within ${STOP_BOUND.as_secs()} seconds, and it was ended` : 'was ended';
    // ```
    let did: String = match asked {
        Asked::AnsweredNothing => String::from("was ended"),
        Asked::DidNotLeave => format!(
            "was asked to leave and did not within {} seconds, and it was ended",
            STOP_BOUND.as_secs()
        ),
    };
    return refused(
        format!(
            "the commit service of this worktree (instance {instance}, pid {pid}) {did}, and something still takes connections at {where_at} after another {} seconds. Look at what holds that address, and at the note that named the process this command ended ({note}); the service's log is beside its journal. Nothing else was changed.",
            STOP_BOUND.as_secs(),
            note = note.display()
        )
        .as_str(),
    );
}

/// What:
///  Asks the service at this worktree's address to leave,
///  and ends it through round A3's note when it answers nothing or does not leave.
/// Why:
///   This is the whole of the command,
///  in the three states an address has:
///  it greets,
///  so it is asked;
///  it takes connections and greets nothing,
///  so it is ended;
///  it takes nothing,
///  so there is nothing to stop.
///  The order matters:
///  a greeting is asked for first,
///  because a service that can leave by itself is never signalled.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const stopAtTheAddress = (address, directory, instance) => { if (answered(address)) { askToRetire(address); return freeWithin(address) ? { code: 0, stdout: askedWords() } : endOneThatDidNotLeave(...); } return accepts(address) ? endOneThatAnswersNothing(...) : { code: 0, stdout: nothingToStop() }; };
/// ```
fn stop_at_the_address(
    address: &Bind,
    directory: &Path,
    instance: &str,
) -> Action {
    // What: `answered` connects once and reads one line, so it is true only for a service that greets in this
    //      program's protocol.
    // Why:  The ask travels in a protocol version the greeting carries, and a file someone left at the address greets
    //      nothing and must not be treated as a service.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const greeted = answered(address);
    // ```
    let greeted: bool = answered(address);
    if greeted {
        // What: `ask_to_retire(address)` sends the message a commit sends when it replaces a service of another
        //      release: finish the batch you hold, then exit.
        // Why:  A service that is asked leaves by itself, with the batch it holds finished and recorded.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // askToRetire(address);
        // ```
        ask_to_retire(address);
        // What: `free_within` is the wait a service that was asked is given to leave.
        // Why:  A service that leaves inside the bound is the answer the person wanted, and one that does not is the
        //      state the ending exists for.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!freeWithin(address)) return endOneThatDidNotLeave(address, directory, instance);
        // ```
        if !free_within(address) {
            return end_one_that_did_not_leave(address, directory, instance);
        }
        // `stopped` prints the sentence that the service was asked and has left.
        return stopped(
            format!("The commit service of this worktree (instance {instance}) was asked to leave and has left.")
                .as_str(),
        );
    }
    // What: `accepts` answers whether any process holds the address, greeting or not.
    // Why:  Taking nothing at the address is the ordinary state between commands, which is not a failure.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!accepts(address)) return stopped(`No commit service answers for this worktree (instance ${instance}), so there was nothing to stop.`);
    // ```
    if !accepts(address) {
        return stopped(
            format!("No commit service answers for this worktree (instance {instance}), so there was nothing to stop.")
                .as_str(),
        );
    }
    // What: `end_one_that_answers_nothing` is the ending for a service that holds the address and greets nothing.
    // Why:  It is the state a service stopped inside its own process leaves, and the state this command exists for.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return endOneThatAnswersNothing(address, directory, instance);
    // ```
    return end_one_that_answers_nothing(address, directory, instance);
}

/// What:
///  Stops the service of the worktree whose Git directory is `git_dir`,
///  or answers why this command cannot tell which service that is.
/// Why:
///   The worktree is what names the address,
///  so a Git directory that cannot be resolved names no service to stop,
///  and an account with nowhere to listen has no service either.
///  Both are answered before anything is connected to.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const stopTheWorktreesService = (environment, gitDir) => { const instance = tryInstanceOf(gitDir); ... return stopAtTheAddress(socketAddressOf(runtimeDirectory(...), instance), socketFolder, instance); };
/// ```
pub(crate) fn stop_the_worktrees_service(
    environment: &[(OsString, OsString)],
    git_dir: &Path,
) -> Action {
    // What: `try_instance_of` answers the worktree's instance name, or why its Git directory has none.
    // Why:  A name made from a path that could not be resolved would name a socket, a journal and a note for a place
    //      that is not there.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const instance = tryInstanceOf(gitDir);
    // ```
    let instance: String = match try_instance_of(git_dir) {
        Ok(name) => name,
        Err(unreachable) => {
            return refused(
                format!(
                    "{unreachable}, so this command cannot tell which service to stop, and nothing was stopped."
                )
                .as_str(),
            );
        }
    };
    // What: `runtime_directory()` is this session's runtime folder, read in the one place this crate reads it
    //      (`foundation/session_runtime_directory_and_bus_address.rs`).
    // Why:  A build the release ships answers this session's own place, and a build made for tests answers only what
    //      the control that started it handed in, so a test process never reaches this account's place by accident
    //      (issue 6586). It is the place a commit gives its own service too, so both name one address.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const named = sessionRuntimeDirectory();
    // ```
    let named: Option<PathBuf> =
        crate::session_runtime_directory_and_bus_address::runtime_directory();
    // What: `environment_value(environment, "HOME")` is the place an account has of its own when a session names no
    //      runtime directory.
    // Why:  A container, a service's own child and a cron job set no `XDG_RUNTIME_DIR`, and a commit lands there.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const home = environmentValue(environment, 'HOME');
    // ```
    let home: Option<PathBuf> = environment_value(environment, "HOME")
        .filter(|value| {
            return !value.is_empty();
        })
        .map(PathBuf::from);
    // What: `runtime_directory` is the folder this account's services keep their sockets in, or nothing.
    // Why:  An account with neither a named folder nor a home has nowhere a service of its own could listen.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const runtime = runtimeDirectory(named, home); if (!runtime) return refused('... no runtime directory and no home ...');
    // ```
    let Some(runtime_dir) = runtime_directory(named.as_deref(), home.as_deref()) else {
        return refused(
            "this account names no runtime directory and no home, so there is nowhere its commit services could listen, and nothing was stopped.",
        );
    };
    // What: `socket_address_of` is this worktree's address: a socket file, or an abstract name where the path is too
    //      long for one.
    // Why:  The service and this command must make the same address from the same two facts, or nothing would answer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const address = socketAddressOf(runtime, instance);
    // ```
    let address: Bind = socket_address_of(runtime_dir.as_path(), instance.as_str());
    // What: `socket_path(...).parent()` is the folder the note sits in, beside the socket of every worktree.
    // Why:  The note is written beside the address the service bound, so the ending reads it from that folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const directory = dirname(socketPath(runtime, instance));
    // ```
    let directory: PathBuf = socket_path(runtime_dir.as_path(), instance.as_str())
        .parent()
        .map_or_else(
            || {
                return runtime_dir.clone();
            },
            Path::to_path_buf,
        );
    // `stop_at_the_address` is the three states of the address, asked at the worktree's own.
    return stop_at_the_address(&address, directory.as_path(), instance.as_str());
}

/// What:
///  Plans `service stop` for the worktree the invocation selects.
/// Why:
///   The repository is read as every other service command reads it,
///  so `-C` and the real Git's own answer name the worktree whose service is stopped,
///  and a repository that cannot be named stops nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const planServiceStop = (globalArguments, environment, realGit) => { const selection = statusGitDir(globalArguments, environment, realGit); ... };
/// ```
pub(crate) fn plan_service_stop(
    global_arguments: &[OsString],
    environment: &[(OsString, OsString)],
    real_git: Option<&Path>,
) -> Action {
    // What: `status_git_dir` answers the Git directory of the worktree the invocation selects.
    // Why:  The instance name is a hash of that directory, so the wrong selection would stop another worktree's
    //      service, or none.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const selection = statusGitDir(globalArguments, environment, realGit);
    // ```
    let selection: Selection = status_git_dir(global_arguments, environment, real_git);
    // What: `match` reads the three answers of the selection.
    // Why:  "outside a repository", "a directory" and "not known" are three different sentences for the person.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // switch (selection.kind) { case 'found': return stopTheWorktreesService(environment, selection.path); case 'outside': return refused(...); default: return refused(...); }
    // ```
    return match &selection {
        // `Found` names the worktree whose own service this command may stop.
        Selection::Found(git_dir) => stop_the_worktrees_service(
            environment,
            git_dir.as_path(),
        ),
        // What: `Outside` is Git's own answer that the invocation is in no repository.
        // Why:  A service belongs to a worktree, so no worktree means no service this command could name.
        Selection::Outside => refused(
            "this is not inside a repository, so there is no worktree whose service this command could stop, and nothing was stopped.",
        ),
        // What: `Unresolved` carries Git's own reason, which the sentence hands on.
        // Why:  Nothing may be guessed about which service was meant when the worktree itself is not known.
        Selection::Unresolved(reason) => refused(
            format!(
                "it is not known which worktree this invocation selects ({reason}), so nothing was stopped."
            )
            .as_str(),
        ),
    };
}

/// Controls of the command stay out of the release executable.
#[cfg(test)]
#[path = "management_service_stop_tests.rs"]
mod tests;

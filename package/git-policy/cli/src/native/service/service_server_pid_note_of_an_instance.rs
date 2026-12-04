//! What:
//!  The note that says which process is a worktree's commit service:
//! its process number and the birth identity that proves the number still names that process,
//! written by the service once it listens and removed as it ends.
//! Why:
//!   Without a service manager nothing else knows which process serves a worktree.
//! A socket that a killed service left behind refuses a connection and is replaced by the next bind,
//! but a service that stopped inside its own process still holds its socket and answers nothing,
//! and the command that needs an answer has to be able to end it and start a fresh one.
//! A process number alone is not enough:
//! the kernel reuses numbers,
//! and ending a stranger because it inherited the number would be a defect nobody would find.
//! The birth identity is the repository's own answer to that
//! (`process/process_identity.rs`:
//!  the start tick from `/proc/<pid>/stat`,
//!  field 22),
//! which is the fact `process/process_tree.rs` reads as `TreeMember::started`
//! and the fact a pidfd is made beside (`process/member_signalled_through_its_pidfd.rs`),
//! and every lock in this program already records an owner this way.
//! The note is written after the address is bound,
//! so a note that exists always means "this process had the socket",
//! and it is written through a temporary file of its own and a rename,
//! so a reader never sees half of it.
//!  The note goes when the service ends,
//! whichever way it ends:
//! the serving loop drops `TheNoteKept` when it returns,
//! and a stop removes it as one piece of the unfinished work the shutdown waits for,
//! because a stop ends the process by its signal and runs no destructor of that loop.
//! A service the kernel ended at once (`SIGKILL`,
//!  an out-of-memory kill) leaves its note,
//! and the ending reads the note's birth identity,
//!  finds that the number names another process or none,
//! and sends nothing.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! writeAtomic(join(instanceDir, `${instance}.pid`), `${process.pid} ${currentBirthIdentity()}\n`);
//! ```

// What:
//  The reader of the note has no caller in the release yet:
//  the door that ends a service through the note is this round's own,
//  and the rounds that call it are A4, A5 and B1 of
//  `doc/planning/cli-git-the-rebuild-of-the-commit-service-that-needs-no-service-manager-laid-out-in-rounds.md`.
// Why:
//  `read`, `parse` and `ServerProcess` are reachable only from that door, so the compiler would report them as code
//  nothing uses until the first of those rounds lands.
//  The line goes when it does, and its own controls use every one of them today.
#![cfg_attr(
    not(test),
    allow(
        dead_code,
        reason = "the note's reader waits for the door of rounds A4, A5 and B1 (doc/planning/cli-git-the-rebuild-of-the-commit-service-that-needs-no-service-manager-laid-out-in-rounds.md); delete this line when the first of them lands"
    )
)]

/// What:
///  `current_birth_identity` is the start tick of the process running now,
///  and `process_birth_identity` the tick of one process number,
///  both in the incumbent's spelling (`process/process_identity.rs`);
///  `ProcessIdentityError` is what either answers when the record cannot be read.
/// Why:
///   The note is written from the first and compared against neither:
///   the ending asks the kernel for the tick of the number the note names,
///   and a tick read here would answer nothing about a number the note does not name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { currentBirthIdentity, ProcessIdentityError } from './process/process_identity.js';
/// ```
use crate::process_identity::{
    ProcessIdentityError,
    current_birth_identity,
};
/// What:
///  `UnixListener` is the listening end of a unix socket,
///  the object a service accepts on.
/// Why:
///   The note is written beside the address the process bound,
///  and the listener is what says which address that is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { UnixListener } from 'node:net';
/// ```
use std::os::unix::net::UnixListener;
/// What:
///  `Path` is a borrowed filesystem path of raw bytes,
///  `PathBuf` an owned one;
///  the siblings a reader might expect are `CString` and `&[u8]`.
/// Why:
///  The note is named by a borrowed folder and taken over as an owned path when it is written.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};
/// What:
///  `Arc` is a reference-counted handle the threads share,
///  `AtomicBool` a boolean any thread may set at once,
///  and `Ordering` the strength of that access;
///  the siblings a reader might expect are `Rc` (one thread only) and `AtomicUsize`.
/// Why:
///  The note is removed by whichever comes first,
///  the serving loop's own end or the shutdown's removal at a stop,
///  and exactly one of them removes the file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // no threads in TS: one shared object, and no ordering question
/// ```
use std::sync::{
    Arc,
    atomic::{
        AtomicBool,
        Ordering,
    },
};

/// What:
///  `begin_unfinished_work` counts one piece of work the service's shutdown waits for,
///  `Unfinished` is that count,
///  given back when it is dropped,
///  `RefusedWhileStopping` is the refusal of work that may not begin after a stop,
///  and `is_noticing` says whether this process has a shutdown at all.
/// Why:
///  A stop ends the process by its signal,
///  so the note is removed as one piece of that work instead of a destructor.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { beginUnfinishedWork, isNoticing, RefusedWhileStopping, Unfinished } from './process/stop_of_the_service_noticed_by_its_children.js';
/// ```
use crate::stop_of_the_service_noticed_by_its_children::{
    RefusedWhileStopping,
    Unfinished,
    begin_unfinished_work,
    is_noticing,
};

/// What:
///  The ending of the note that names an instance's process:
///  the last characters of its file name,
///  after the instance.
/// Why:
///   The note sits in the folder of the address,
///  beside the socket and beside the journal's files,
///  so this ending is what tells a command which of them names the process.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PID_NOTE_ENDING = '.pid';
/// ```
pub(crate) const PID_NOTE_ENDING: &str = ".pid";

/// What:
///  How many bytes of a note are read:
///  a process number of at most eleven characters,
///  one space,
///  a birth identity (the shipped spelling is `linux:` and at most twenty digits,
///  and the platform inspectors' own spellings are longer),
///  and the line feed.
/// Why:
///  A file longer than a note is not a note this program wrote,
///  and the read stops at the bound instead of reading a file a person put there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LONGEST_NOTE_BYTES = 128;
/// ```
const LONGEST_NOTE_BYTES: u64 = 128;

/// What:
///  One running commit service,
///  as its note names it:
///  the process number the service had,
///  and the birth identity that proves the number still names that process.
/// Why:
///  Those two facts are the whole note:
///  a number alone is reused by the kernel,
///  and an identity alone names no process a caller could end.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ServerProcess = { pid: number; identity: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct ServerProcess {
    /// What:
    ///  `i32` is the signed 32-bit integer a process number is kept in,
    ///  which `libc::pid_t` also is;
    ///  the siblings a reader might expect are `u32`,
    ///  `i64` and `String`.
    /// Why:
    ///  The process calls of this crate take a number in this width,
    ///  and `u32` would need a checked conversion at every one of them.
    pub(crate) pid: i32,
    /// What:
    ///  `String` is an owned heap-allocated text buffer,
    ///  whose sibling `&str` borrows the bytes of another one.
    /// Why:
    ///  The identity outlives the bytes the note was read from,
    ///  and a borrowed slice into those bytes would dangle once the read's buffer is gone.
    pub(crate) identity: String,
}

/// What:
///  The note of one instance,
///  beside its socket.
/// Why:
///  Every reader and writer of the note asks for it here,
///  so the file's name is decided once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const notePath = (socketDirectory: string, instance: string) => join(socketDirectory, `${instance}.pid`);
/// ```
pub(crate) fn path(
    socket_directory: &Path,
    instance: &str,
) -> PathBuf {
    // What: `format!` builds the file's name, and `join` puts it in the folder the address sits in.
    // Why: the instance names the worktree, and the ending says the file is a process note.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return join(socketDirectory, `${instance}.pid`);
    // ```
    return socket_directory.join(format!("{instance}{PID_NOTE_ENDING}"));
}

/// What:
///  The exact text a note for `pid` holds:
///  the number,
///  one space,
///  the process's birth identity,
///  and one line feed.
/// Why:
///  A service removes its note only while the file still holds this text,
///  so the text it will write is also the text it compares later (`TheNoteOfThisRun`,
///  in this file).
///  A comparison of the two strings is the proof that the file is that service's and not a later server's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const noteText = (pid: number) => `${pid} ${currentBirthIdentity()}\n`; // '4242 linux:8423337\n'
/// ```
pub(crate) fn text(pid: i32) -> Result<String, ProcessIdentityError> {
    // What: `?` hands back the error of a process record that cannot be read, and gives the identity otherwise.
    // Why: a note made from a guessed identity would be a note no reader could trust.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const identity = currentBirthIdentity(); // throws
    // ```
    let identity: String = current_birth_identity()?;
    // What: `Ok(...)` is the success variant of `Result`, wrapping the text; with no `;` it is this function's return.
    // Why: the caller writes this exact text and keeps it for the comparison at the end.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `${pid} ${identity}\n`;
    // ```
    return Ok(format!("{pid} {identity}\n"));
}

/// What:
///  Writes the note that names `pid`,
///  through a temporary file of this write's own and one rename.
/// Why:
///  Only the service itself can say which process bound the socket,
///  and only its own birth identity is certainly its own.
///  The rename is what makes a reader see a whole note or none:
///  a note written in place could be read while it holds half a number,
///  which names a process that is not the one serving.
///  A platform without an identity source writes nothing and answers no failure:
///  no command could trust a note it made,
///  and serving does not depend on one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// writeAtomic(pidNotePath, `${process.pid} ${currentBirthIdentity()}\n`);
/// ```
pub(crate) fn write(
    note: &Path,
    pid: i32,
) -> std::io::Result<()> {
    // What: `let Ok(text) = ... else { }` reads the success variant and runs the `else` block for the failure.
    // Why: a platform with no identity source writes no note, and that is not a failure of the service's start.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let text: string;
    // try { text = noteText(pid); } catch { return; }
    // ```
    let Ok(text) = text(pid) else {
        return Ok(());
    };
    // What:
    //  The temporary file is this write's own:
    //  the process's number and a count of the writes this process has made.
    // Why:
    //  Two services of one instance start at once (a worktree made again while an earlier service still ends),
    //  and they write one note:
    //  a name they shared let one rename the other's file away, and the other's rename failed with `ENOENT`
    //  under a message about the address, which read as a service that could not keep its socket
    //  (the review of `567ae37198`, finding 2, measured through
    //  `two_services_pruning_at_once_lose_no_record_that_should_stay` on 2026-11-15).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const temporary = `${note}.${process.pid}.${nextNoteNumber()}.writing`;
    // ```
    let temporary: PathBuf = note.with_extension(format!(
        "pid.{}.{}.writing",
        std::process::id(),
        next_note_number()
    ));
    // What: `?` writes the text and hands back the operating system's refusal; `write` makes the file or replaces it.
    // Why: a temporary file that cannot be made is a note that cannot be published, and its reason is the caller's to say.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // writeFileSync(temporary, text);
    // ```
    std::fs::write(&temporary, text)?;
    // What: `rename` publishes the whole text at the note's name in one step of the kernel.
    // Why: a reader either sees no note or sees all of it, and never a half-written number.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // renameSync(temporary, note);
    // ```
    let published: std::io::Result<()> = std::fs::rename(&temporary, note);
    // What: `is_err()` is true for the failure variant.
    // Why: a temporary file left behind by a rename that failed is a file no reader looks at and a later sweep must not meet.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (failed) { unlinkSync(temporary); }
    // ```
    if published.is_err() {
        // What: `let _left = ...` drops the removal's own `Result` on purpose.
        // Why: the rename's refusal is the answer the caller needs; a temporary file that cannot be removed is noise.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // try { unlinkSync(temporary); } catch {}
        // ```
        let _left = std::fs::remove_file(&temporary);
    }
    // What: `published` is the tail expression, so the rename's own answer is the function's.
    // Why: the caller logs a note that could not be written and serves on.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return published;
    // ```
    return published;
}

/// What:
///  A number no other write of this process has taken.
/// Why:
///  The process's own number tells two processes apart and does not tell two writes of one process apart,
///  and two writes of one service must not share a temporary file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const nextNoteNumber = () => counter++; // one counter for this process
/// ```
fn next_note_number() -> u64 {
    // What:
    //  `static COUNTER` is one value for the whole process, and `AtomicU64` is the unsigned 64-bit integer any thread
    //  may advance at once; the siblings a reader might expect are `AtomicUsize` and a lock.
    // Why:
    //  Two services of one instance can start on two threads of one process,
    //  and a plain counter would let both take the same number.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let counter = 0; // single-threaded
    // ```
    static COUNTER: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    // What: `fetch_add` gives the value this call took and leaves the next one after it.
    // Why: the number this write takes is its own, even when another thread takes one at the same instant.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return counter++;
    // ```
    return COUNTER.fetch_add(1, Ordering::Relaxed);
}

/// What:
///  The text of the file at `path`,
///  or nothing when it is not a regular file or cannot be read.
/// Why:
///  The path can be a named pipe,
///  which a plain read waits on for ever
///  (the review of `e347be3115`,
///  part one,
///  finding 3),
///  so the read opens it so it cannot block,
///  refuses every file that is not a regular one,
///  and stops at `LONGEST_NOTE_BYTES`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const readText = (path: string) => readRegularFile(path, LONGEST_NOTE_BYTES); // string | undefined
/// ```
fn read_text(path: &Path) -> Option<String> {
    // What: `ok()` turns the `Result` of the read into the present variant of `Option` or nothing.
    // Why: a missing note, a link and a pipe are all "no note here", which every reader already handles.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const bytes = readRegularFile(path, LONGEST_NOTE_BYTES); if (!bytes) return;
    // ```
    let bytes: Vec<u8> = crate::a_record_read_with_the_reason_it_was_refused::read_regular_file(
        path,
        LONGEST_NOTE_BYTES,
    )
    .ok()?;
    // What: `String::from_utf8` makes owned text of the bytes, or answers the bytes it could not read.
    // Why: a note is text a person can read; a file holding anything else is not one this program wrote.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const text = new TextDecoder().decode(bytes);
    // ```
    return String::from_utf8(bytes).ok();
}

/// What:
///  The note's text as the server it names,
///  or nothing when it is not there.
/// Why:
///  A caller that ends a service reads the note once and then proves the process,
///  so the text and the file's absence are one answer here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const readNote = (note: string) => parse(readText(note) ?? '');
/// ```
pub(crate) fn read(note: &Path) -> Option<ServerProcess> {
    // What: `?` gives up on a note that is not there, and `as_str` lends the text to the parse.
    // Why: a note a person removed needs no second look at the path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const text = readText(note); return text === undefined ? undefined : parse(text);
    // ```
    return parse(read_text(note)?.as_str());
}

/// What:
///  The server a note's text names,
///  or nothing when the text is not a note this program wrote.
/// Why:
///  A file someone else put at that path must never be a reason to signal a process.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const parse = (text: string) => { const [pid, identity] = text.trimEnd().split(' '); return Number.isInteger(Number(pid)) && identity ? { pid: Number(pid), identity } : undefined; };
/// ```
pub(crate) fn parse(text: &str) -> Option<ServerProcess> {
    // What: `split_once(' ')` cuts the text at its first space into the two parts, and `?` gives up when there is none.
    // Why: the number and the identity are the two facts a note holds, and one without the other names nothing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const cut = text.trimEnd().split(' '); if (cut.length !== 2) return undefined;
    // ```
    let (number, identity) = text.trim_end().split_once(' ')?;
    // What: `parse().ok()?` reads the number, or gives up on text that is not one.
    // Why: a file that holds something else at this name is not a note, and its pid must never reach a signal.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const pid = Number(number); if (!Number.isInteger(pid)) return undefined;
    // ```
    let pid: i32 = number.parse().ok()?;
    // What: `to_string()` makes owned text of the borrowed identity, and `Some(...)` is the present variant of `Option`.
    // Why: the note's answer outlives the bytes it was read from.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { pid: number, identity };
    // ```
    return Some(ServerProcess {
        pid,
        identity: identity.to_string(),
    });
}

/// Removes the note;
/// a note that is not there is already removed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// try { unlinkSync(note); } catch {}
/// ```
pub(crate) fn remove(note: &Path) {
    // What: `let _removed = ...` drops the removal's own `Result` on purpose.
    // Why: the note is gone whether or not it was there, which is the only answer a caller acts on.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try { unlinkSync(note); } catch {}
    // ```
    let _removed = std::fs::remove_file(note);
}

/// What:
///  The note this process wrote,
///  and the text that proves the file is still its own.
/// Why:
///  The service removes its note only while the file still holds the text it wrote:
///  a second service of one instance (a worktree made again while an earlier service still ends)
///  writes its own note over this one,
///  and that note is the second service's to remove.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class TheNoteOfThisRun { #path: string; #text: string; #removed: boolean; remove(): void }
/// ```
pub(crate) struct TheNoteOfThisRun {
    /// Where the note is.
    path: PathBuf,
    /// The exact text this process wrote into it.
    text: String,
    /// Whether it was removed already,
    /// so the two ways it goes remove the file once.
    removed: AtomicBool,
}

impl TheNoteOfThisRun {
    /// What:
    ///  Writes the note of `instance` beside the address the listener holds,
    ///  and gives it back for the removal its caller keeps;
    ///  nothing when the run serves no instance or the address has no folder.
    /// Why:
    ///   The address the kernel answers with is the one this process bound,
    ///  so the note is written beside the address that really exists and never beside a path a caller guessed.
    ///  A development run that serves any worktree names no instance and writes no note,
    ///  because no command could ask which worktree such a note belongs to.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// TheNoteOfThisRun.written(listener, instance) // the note, or undefined
    /// ```
    pub(crate) fn written(
        listener: &UnixListener,
        instance: Option<&str>,
    ) -> Option<Self> {
        // What: `?` gives up on a run that serves no instance, and gives the name otherwise.
        // Why: a note names one instance's service, and a run that serves any worktree has none to name.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (instance === undefined) return undefined;
        // ```
        let name: &str = instance?;
        // What: `local_addr` asks the kernel which address the listener was bound at.
        // Why: that answer is the address itself, which no caller's guess about the folder can contradict.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const address = listener.address(); // { path: '/run/user/1000/…/abc.sock' } or { abstract: '…' }
        // ```
        let address: std::os::unix::net::SocketAddr = listener.local_addr().ok()?;
        // What: `as_pathname` is the file the address names, or nothing for an abstract name.
        // Why: only a path has a folder a note can sit in, and an abstract name is gone with the process that bound it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const socket = address.path; if (socket === undefined) return undefined;
        // ```
        let socket: &Path = address.as_pathname()?;
        // What: `parent` is the folder the address sits in, or nothing for a path with no folder.
        // Why: the note belongs beside the socket, as the journal's own files do.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const folder = dirname(socket);
        // ```
        let directory: &Path = socket.parent()?;
        // What: `path` names the note of this instance in that folder.
        // Why: every reader of a service's note asks for the file by this one name.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const note = notePath(folder, instance);
        // ```
        let note: PathBuf = path(directory, name);
        // What: `try_from` reads this process's number as the signed integer a note holds, and `ok()?` gives up on one that does not fit.
        // Why: a note's number is what the ending proves against the kernel, so it is the number the kernel gave this process.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const pid = process.pid;
        // ```
        let pid: i32 = i32::try_from(std::process::id()).ok()?;
        // What: `text` is the exact text this process writes, read from the same record the write reads it from.
        // Why: the removal compares the file against this text, so it is the text the write publishes and not another spelling.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const written = noteText(pid);
        // ```
        let text: String = text(pid).ok()?;
        // What: `if let Err(error) = ...` reads the failure variant of the write, and the call writes the note otherwise.
        // Why: a note that cannot be written must not stop a service that can serve.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // try { writeNote(note, pid); } catch (error) { warn(`…`); return undefined; }
        // ```
        if let Err(error) = write(note.as_path(), pid) {
            // What: `service_warn!` writes one line of this program's own log.
            // Why: a command that then reads no note starts a fresh service, and the reason this one wrote none is what a
            //      person needs to find it.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // console.warn(`the note that names this service cannot be written to ${note} (${error})`);
            // ```
            crate::service_warn!(
                "the note that names this service cannot be written to {} ({error})",
                note.display()
            );
            return None;
        }
        // What: `Some(...)` is the present variant of `Option`, wrapping the note this process just wrote.
        // Why: the note is now this process's, and its removal is the caller's to keep for the run's length.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { path: note, text: written, removed: false };
        // ```
        return Some(Self {
            path: note,
            text,
            removed: AtomicBool::new(false),
        });
    }

    /// What:
    ///  Removes the note,
    ///  once,
    ///  and only while the file still holds the text this process wrote.
    /// Why:
    ///   A note another service wrote over this one is that service's to remove,
    ///  and a note a person put there is not this program's at all.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// if (removed) return; removed = true; if (readFileSync(path) === text) unlinkSync(path);
    /// ```
    pub(crate) fn remove(&self) {
        // What: `swap` sets the flag and answers what it held, so the second call sees `true` and returns.
        // Why: the loop's own end and the shutdown's removal can both run, and the file is unlinked once.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (removed) return; removed = true;
        // ```
        if self.removed.swap(true, Ordering::SeqCst) {
            return;
        }
        // What: `as_deref` lends the text as `&str`, or gives nothing for a file that is not there.
        // Why: the comparison is between the exact texts, and a missing note needs no removal.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const current = readText(path);
        // ```
        let current: Option<String> = read_text(self.path.as_path());
        // What: `as_deref()` with `Some(...)` makes the present text comparable as a borrowed slice.
        // Why: a note that holds another text names another service, whose note is its own to remove.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (current === text) unlinkSync(path);
        // ```
        if current.as_deref() == Some(self.text.as_str()) {
            remove(self.path.as_path());
        }
    }
}

/// What:
///  The note of this run,
///  kept for as long as the run lasts.
/// Why:
///   The loop that serves drops it when it returns,
///  which is every ending of the loop,
///  and the shutdown's own work removes the note when a stop ends the process before that drop can run.
///  Both are one call of `remove`,
///  which unlinks the file once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class TheNoteKept { constructor(note: TheNoteOfThisRun); [Symbol.dispose]() { this.note.remove(); } }
/// ```
pub(crate) struct TheNoteKept {
    /// The note this run wrote.
    note: Arc<TheNoteOfThisRun>,
}

impl Drop for TheNoteKept {
    /// Drops the note of a run that is ending.
    fn drop(&mut self) {
        self.note.remove();
    }
}

/// What:
///  Keeps the note for the whole run,
///  and asks for its removal when a stop is told.
/// Why:
///   A stop ends the process by its signal,
///  so no destructor of the serving loop runs then
///   (`service_server_shutdown_after_a_stop.rs`),
///   and a service that was stopped must leave no note that names a process that is not there.
///   The removal is one piece of the unfinished work the shutdown waits for,
///   which is the same count a landing's own work is kept in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const note = keep(theNote); removeWhenTheStopIsTold(note); return note; // the caller holds it until the loop ends
/// ```
pub(crate) fn kept_until_the_service_ends(note: TheNoteOfThisRun) -> TheNoteKept {
    // What: `Arc::new` puts the note in a reference-counted handle both the caller and the shutdown's task hold.
    // Why: the note must live until both the loop has ended or the stop has removed it, whichever comes first.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const shared = note;
    // ```
    let shared: Arc<TheNoteOfThisRun> = Arc::new(note);
    // What: `Arc::clone` is a second handle to the same note, and the call below hands it to the stop's own task.
    // Why: the caller keeps its handle for the loop's end, and the task needs its own.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // removeTheNoteWhenAStopIsTold(shared);
    // ```
    remove_the_note_when_a_stop_is_told(Arc::clone(&shared));
    // What: `TheNoteKept { note: shared }` is the tail expression, so the caller holds the note for the run's length.
    // Why: its `Drop` is the removal on every ending of the loop.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { note: shared };
    // ```
    return TheNoteKept {
        note: shared,
    };
}

/// What:
///  Counts one piece of unfinished work of the service's runtime,
///  which removes the note when a stop is told.
/// Why:
///   The shutdown ends the process by the signal after the work in flight has settled or its bound has passed
///   (`process/stop_of_the_service_noticed_by_its_children.rs`),
///   so a removal counted there runs before the process goes and is waited for within that bound.
///   A process that never prepared to notice a stop (a development run,
///  or a control that serves on a thread of its own) has no shutdown to wait for this work,
///  and its note goes with the loop's own end alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if (!noticing) return; const work = beginUnfinishedWork(); const arm = work.takeArm(); if (!arm) { note.remove(); return; }
/// runtime.spawn(async () => { await arm.stopTold(); note.remove(); work.finish(); });
/// ```
fn remove_the_note_when_a_stop_is_told(note: Arc<TheNoteOfThisRun>) {
    // What: `is_noticing` says whether this process made the pipe a stop wakes its shutdown through.
    // Why: a process with no shutdown waits for no work, and counting one there would hold nothing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!noticing) return;
    // ```
    if !is_noticing() {
        return;
    }
    // What:
    //  `begin_unfinished_work(true, what)` counts one piece of work the shutdown waits for,
    //  `true` saying it may begin after the stop was recorded;
    //  `Unfinished` is the count it holds, given back when it is dropped.
    // Why:
    //  The removal must run before the process ends, and the shutdown's wait is the only step between the stop and the signal.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const work = beginUnfinishedWork({ afterTheStop: true }, 'the removal of the note that names this service');
    // ```
    let begun: Result<Unfinished, RefusedWhileStopping> =
        begin_unfinished_work(true, "the removal of the note that names this service");
    // What: `let Ok(...) = ... else { }` reads the count, and the `else` block runs for the refusal.
    // Why: work that may begin after the stop is never refused, and a refusal is answered by leaving the note to the sweep.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!work) return;
    // ```
    let Ok(mut work) = begun else {
        return;
    };
    // What: `take_arm` hands over the arm that resolves when the stop is told, once, or nothing when the stop came first.
    // Why: an armed task is what knows the stop; a piece of work that began after it has nothing to wait for.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const arm = work.takeArm();
    // ```
    let Some(mut arm) = work.take_arm() else {
        // What: `remove()` unlinks the note now, and the count goes back with `work` at the end of this block.
        // Why: the shutdown is already past the work it waits for, so a task would run after the signal.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // note.remove(); return;
        // ```
        note.remove();
        return;
    };
    // What:
    //  `spawn_on_runtime` starts one task of the service's own runtime, and answers nothing when the system gave it no worker;
    //  `async move` takes the note, the arm and the count into the task.
    // Why:
    //  A task costs no thread, and a system that could start none drops the future here,
    //  which gives the count back and leaves the note to a service that ends without one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // runtime.spawn(async () => {
    // ```
    let _started = crate::lazy_runtime::spawn_on_runtime(async move {
        // What: `stop_told().await` resolves once the shutdown has told every waiter that the stop came.
        // Why: the note must stay while the service still answers, and go before the process does.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        //   await arm.stopTold();
        // ```
        arm.stop_told().await;
        // What: `remove()` unlinks the note unless another service wrote over it.
        // Why: a stopped service must leave no note behind, as a retired one does not.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        //   note.remove();
        // ```
        note.remove();
        // What: `drop(work)` gives the count back, which is what lets the shutdown end the process now.
        // Why: the note is gone, so the last piece of work this service kept is over.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        //   work.finish();
        // });
        // ```
        drop(work);
    });
}

/// Controls of the note stay out of the release executable.
#[cfg(test)]
#[path = "service_server_pid_note_of_an_instance_tests.rs"]
mod tests;

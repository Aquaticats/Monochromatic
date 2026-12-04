//! What:
//!  One long-lived `git cat-file --batch` process that answers every object read of an invocation.
//! Why:
//!  Starting Git costs far more than reading one object,
//!  so candidate bytes are read
//!      through a single process whose count does not grow with the number of files.
//!      Blob bytes are remembered by object name:
//!  a name always denotes the same bytes,
//!      so a remembered blob can never become stale.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // const reader = startObjectReader(git); const bytes = await reader.blob(oid);
//! ```

/// Import the pure reply reader and the values it produces.
use crate::candidate_batch::{
    BatchReply,
    ObjectKind,
    read_batch_reply_within,
};
/// Import the layer's failure type and its closed list of causes.
use crate::candidate_error::{
    CandidateError,
    CandidateFailure,
};
/// Import the validated object name,
///  and the length every request line of it reaches.
use crate::candidate_object::{
    ObjectId,
    SHA256_HEX_LENGTH,
};
/// The watch that announces a request that takes long and stops the process at the bound.
use crate::child_watch::{
    ChildWatch,
    WatchTerms,
    watched_timeout_text,
};
/// Import the shared child-command builder.
use crate::forwarding::git_command;
/// Who a real-Git start runs for:
/// the wrapper's own work,
/// not the person's command.
use crate::hooks_off::StartOwner;
/// Starts that ride out a short shortage of processes.
use crate::start_retry::RetryStart;
/// What:
///  `HashMap<K, V>` is a key-to-value table (siblings:
///  `BTreeMap`,
///  which keeps keys
///       sorted,
///  and `Vec` of pairs).
/// Why:
///   Remembered blobs are looked up by object name and never listed in order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const blobs = new Map<ObjectId, Uint8Array>();
/// ```
use std::collections::HashMap;
/// `OsString` is owned operating-system text of raw OS bytes (sibling `String` must be UTF-8).
use std::ffi::OsString;
/// `BufReader` adds a read buffer to a pipe;
///  `Write` is the trait that gives pipes `.write_all(..)`.
use std::io::{
    BufReader,
    Write,
};
/// `Path` is a borrowed filesystem path of raw OS bytes.
use std::path::Path;
/// The child process record,
///  its two pipes,
///  and the stream selector.
use std::process::{
    Child,
    ChildStdin,
    ChildStdout,
    Stdio,
};
/// What:
///  `Rc<T>` is a shared,
///  read-only handle to one heap value,
///  counted so the value
///       lives until its last handle is gone (siblings:
///  `Box<T>`,
///  a single owner,
///  and
///       `Arc<T>`,
///  the thread-safe form).
/// Why:
///   The reader keeps a blob while callers also hold it;
///  copying large files for
///       each holder would double their memory.
///  Nothing here crosses threads,
///  so `Arc`
///       would add cost for no benefit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Every object reference in TS already behaves like this.
/// ```
use std::rc::Rc;

/// What:
///  The start of the message for a candidate object that Git does not have;
/// the object name follows.
/// Why:
///   A commit the service takes reads its content back through the policies,
/// and an object removed meanwhile (a pruning
///  `git gc`) fails there.
/// The commit path recognizes that message by this start,
/// so the producer and the reader of
///  the text cannot drift apart.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const OBJECT_MISSING_PREFIX = 'monochromatic-git-policy-cli could not read candidate content: Git has no object ';
/// ```
pub const OBJECT_MISSING_PREFIX: &str =
    "monochromatic-git-policy-cli could not read candidate content: Git has no object ";

/// What:
///  The request and reply pipes of a running reader.
/// Why:
///   Both are closed together:
///  after any reply failure the stream can no longer be
///       trusted,
///  and closing both ends lets the process stop whatever it was doing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ReaderPipes = { input: Writable; output: Readable };
/// ```
struct ReaderPipes {
    /// Where request lines are written.
    input: ChildStdin,
    /// Where replies are read,
    ///  through a buffer so header lines do not cost one read per byte.
    output: BufReader<ChildStdout>,
}

/// What:
///  A running object reader and the blobs it has already read.
///       `Option<ReaderPipes>` is "open pipes or nothing";
///  nothing means closed.
///       `Rc<[u8]>` is a shared read-only byte list.
/// Why:
///   One value owns the process for its whole life,
///  so the process is always
///       stopped and collected when the value is dropped.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class ObjectReader { #child: ChildProcess; #pipes?: ReaderPipes; #blobs: Map<ObjectId, Uint8Array> }
/// ```
pub struct ObjectReader {
    /// The `git cat-file --batch` process.
    child: Child,
    /// Open pipes,
    ///  or nothing once the reader was closed after a failure.
    pipes: Option<ReaderPipes>,
    /// Blob bytes already read,
    ///  by object name.
    blobs: HashMap<ObjectId, Rc<[u8]>>,
    /// What:
    ///  The replies that ended in a failure,
    ///  by object name.
    /// Why:
    ///  A read-ahead meets one object's failure before the call that asks for that object reaches it,
    ///  so the failure is kept here and that call reads its own reply's words rather than a second reply.
    failed: HashMap<ObjectId, CandidateError>,
    /// Announces a request that takes long and stops the process when one crosses the bound.
    watch: ChildWatch,
    /// The most content bytes one reply may hold,
    ///  which the controls shorten.
    ceiling: usize,
}

/// What:
///  Build the failure for a reader that can no longer answer.
/// Why:
///   The message tells the person how to see Git's own explanation,
///  because the
///       reader's error stream is discarded (an unread pipe could stall Git).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readerEnded(detail: string): CandidateError;
/// ```
fn reader_ended(detail: &str) -> CandidateError {
    return CandidateError::new(
        CandidateFailure::ReaderEnded,
        format!(
            "monochromatic-git-policy-cli could not read a Git object: the git cat-file --batch process {detail}. \
             Run `git cat-file --batch-check` in this repository to see Git's own diagnostic."
        )
        .as_str(),
    );
}

/// What:
///  Start the reader for the repository the caller's global options select.
///       `&[OsString]` borrows the arguments before the subcommand,
///  unchanged;
///       `&[(OsString, OsString)]` borrows added environment pairs.
///       `Result<T, E>` is "a value or a failure".
/// Why:
///   Replaying the global prefix makes the reader open the same repository as the
///       forwarded command.
///  The overlay may point it at a private object directory,
///  so
///       one reader is bound to one overlay for its whole life.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function startObjectReader(realGit, globalPrefix, overlay): ObjectReader;
/// ```
pub fn start_object_reader(
    real_git: &Path,
    global_prefix: &[OsString],
    overlay: &[(OsString, OsString)],
) -> Result<ObjectReader, CandidateError> {
    return start_object_reader_with(
        real_git,
        global_prefix,
        overlay,
        crate::transaction_git::object_reader_terms(),
    );
}

/// What:
///  `start_object_reader` with the notice cadence,
/// the bound and the notice sink of its requests chosen by the caller.
/// Why:
///   The production entry reads them from the environment;
///  tests choose short ones and read the notices from a buffer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function startObjectReader(realGit, globalPrefix, overlay, terms): ObjectReader;
/// ```
pub fn start_object_reader_with(
    real_git: &Path,
    global_prefix: &[OsString],
    overlay: &[(OsString, OsString)],
    terms: WatchTerms,
) -> Result<ObjectReader, CandidateError> {
    return start_object_reader_within(
        real_git,
        global_prefix,
        overlay,
        terms,
        crate::candidate_batch::CONTENT_CEILING,
    );
}

/// What:
///  `start_object_reader_with` with the content ceiling its replies obey,
///  which the controls shorten.
/// Why:
///   A control cannot stage 32 MiB to prove what an oversized reply does,
///  and the seam is the ceiling itself,
///  never the size of a
///       fixture object.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function startObjectReaderWithin(realGit, globalPrefix, overlay, terms, ceiling): ObjectReader;
/// ```
pub fn start_object_reader_within(
    real_git: &Path,
    global_prefix: &[OsString],
    overlay: &[(OsString, OsString)],
    terms: WatchTerms,
    ceiling: usize,
) -> Result<ObjectReader, CandidateError> {
    // `.to_vec()` copies the borrowed prefix into an owned, growable argument list.
    let mut arguments: Vec<OsString> = global_prefix.to_vec();
    arguments.push(OsString::from("cat-file"));
    arguments.push(OsString::from("--batch"));
    // What: `Stdio::piped()` connects a stream to this process; `Stdio::null()` discards it.
    //       `.spawn()` starts the child without waiting; `match` reads its `Result`.
    // Why:  Requests and replies travel over the two pipes. Standard error is discarded
    //       because nothing reads it while replies are awaited, and a full unread pipe
    //       would block Git forever.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const child = spawn(realGit, args, { stdio: ['pipe', 'pipe', 'ignore'] });
    // ```
    let started: std::io::Result<Child> =
        git_command(real_git, arguments.as_slice(), overlay, StartOwner::Wrapper)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn_retrying();
    let mut child: Child = match started {
        Ok(spawned) => spawned,
        Err(error) => {
            // `Err(...)` is the failure variant.
            return Err(CandidateError::new(
                CandidateFailure::GitNotStarted,
                format!(
                    "monochromatic-git-policy-cli could not start git cat-file --batch to read Git objects: {error}."
                )
                .as_str(),
            ));
        }
    };
    // What: `.take()` moves each pipe out of the child record, leaving nothing behind.
    //       `let (Some(a), Some(b)) = (x, y) else { ... };` unwraps both or exits.
    // Why:  The reader owns the pipes so it can close them independently of the process record.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const { stdin, stdout } = child;
    // ```
    let (Some(input), Some(output)) = (child.stdin.take(), child.stdout.take()) else {
        // Both streams were requested as pipes, so this is not expected; the child is still collected.
        let _ = child.kill();
        let _ = child.wait();
        return Err(reader_ended("started without its request and reply pipes"));
    };
    // `Ok(...)` is the success variant; `Some(...)` is the "present" variant.
    let watch: ChildWatch = ChildWatch::start(
        crate::transaction_git::reader_subject().as_str(),
        child.id(),
        terms,
    )
    .kept_as("git cat-file --batch")
    .within(crate::wait_ceilings::OBJECT_STEP_CEILING);
    return Ok(ObjectReader {
        child,
        pipes: Some(ReaderPipes {
            input,
            output: BufReader::new(output),
        }),
        blobs: HashMap::new(),
        failed: HashMap::new(),
        watch,
        ceiling,
    });
}

/// What:
///  `impl ObjectReader { ... }` attaches the read operations,
///  like class methods.
/// Why:
///   Only complete object names and the fixed word `HEAD` are ever written as
///       requests,
///  so no caller text can inject a second request line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class ObjectReader { blob(oid) {} headCommit() {} }
/// ```
impl ObjectReader {
    /// What:
    ///  Send one request line and read its reply.
    ///  `&mut self` borrows the reader
    ///       for changing:
    ///  its pipes advance and may be closed.
    /// Why:
    ///   Strict alternation (one request,
    ///  then its whole reply) can never fill a
    ///       pipe in both directions at once.
    ///  Any failure closes the pipes,
    ///  because the
    ///       rest of the stream could be object content that looks like a reply.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// async #request(name: Buffer): Promise<BatchReply>
    /// ```
    fn request(
        &mut self,
        name: &[u8],
    ) -> Result<BatchReply, CandidateError> {
        // A build made for controls counts the turns a pass over many objects takes, which a read-ahead removes.
        #[cfg(test)]
        note_a_turn();
        // The watch announces a request that takes long and stops the process when one crosses the bound.
        self.watch.begin();
        let reply: Result<BatchReply, CandidateError> = self.exchange(name);
        self.watch.end();
        if reply.is_err() && self.watch.expired() {
            self.pipes = None;
            return Err(CandidateError::new(
                CandidateFailure::ReaderEnded,
                format!(
                    "monochromatic-git-policy-cli could not read a Git object: {}",
                    watched_timeout_text(
                        crate::transaction_git::reader_subject().as_str(),
                        self.watch.limit(),
                        self.watch.window_variable(),
                    )
                )
                .as_str(),
            ));
        }
        return reply;
    }

    /// What:
    ///  One request line and its reply,
    /// without the watch.
    /// Why:
    ///   `request` marks the wait around it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// async #exchange(name: Buffer): Promise<BatchReply>
    /// ```
    fn exchange(
        &mut self,
        name: &[u8],
    ) -> Result<BatchReply, CandidateError> {
        // `.as_mut()` lends the open pipes for changing without taking them out.
        let Some(pipes) = self.pipes.as_mut() else {
            return Err(reader_ended("was closed after an earlier failure"));
        };
        let mut line: Vec<u8> = name.to_vec();
        line.push(b'\n');
        // `if let Err(error) = ...` runs the block only when the write failed.
        if let Err(error) = pipes.input.write_all(line.as_slice()) {
            // `None` is the "absent" variant: assigning it drops, and so closes, both pipes.
            self.pipes = None;
            return Err(reader_ended(
                format!("stopped accepting requests ({error})").as_str(),
            ));
        }
        let read: Result<BatchReply, CandidateError> =
            read_batch_reply_within(&mut pipes.output, name, self.ceiling);
        match read {
            Ok(reply) => return Ok(reply),
            Err(error) => {
                self.pipes = None;
                return Err(error);
            }
        }
    }

    /// What:
    ///  The exact bytes of one blob,
    ///  read once and shared afterwards.
    ///       `Rc::clone(..)` makes another handle to the same bytes without copying them.
    /// Why:
    ///   The same blob often backs several paths and several policies;
    ///  each further
    ///       use costs neither a request nor a copy.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// async blob(oid: ObjectId): Promise<Uint8Array>
    /// ```
    pub fn blob(
        &mut self,
        object: &ObjectId,
    ) -> Result<Rc<[u8]>, CandidateError> {
        // `.get(object)` is `Option<&Rc<[u8]>>`: the remembered bytes, if any.
        if let Some(bytes) = self.blobs.get(object) {
            return Ok(Rc::clone(bytes));
        }
        // What: a reply that already failed is answered with that failure.
        // Why:  a read-ahead found it, and the call that asks for this object reads its own reply's words instead of
        //       asking for a second reply.
        if !self.failed.is_empty()
            && let Some(error) = self.failed.get(object)
        {
            // `.clone()` copies the remembered failure, so the caller owns its own.
            return Err(error.clone());
        }
        // A build made for controls counts the reads a second pass over the same objects does not make.
        #[cfg(test)]
        note_a_blob_read();
        // A trailing `?` returns the failure to our caller, or unwraps the reply.
        let reply: BatchReply = self.request(object.as_str().as_bytes())?;
        return self.keep_reply(object, reply);
    }

    /// What:
    ///  What one reply to a request for `object` leaves behind:
    ///  its bytes,
    ///  remembered under its name,
    ///  or the failure its own header and content carry.
    /// Why:
    ///  A read of one object and a read-ahead of many read the same kind of reply,
    ///  so the words a missing object,
    ///  a too-large object and an object that is not a blob are reported with
    ///       are built in one place and cannot drift apart.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const keepReply = (object, reply) => { if (reply.kind === 'missing') return err(missing(object)); if (reply.kind === 'too-large') return err(tooLarge(object, reply.size)); if (reply.kind !== 'blob') return err(notABlob(object)); blobs.set(object, reply.bytes); return reply.bytes; };
    /// ```
    fn keep_reply(
        &mut self,
        object: &ObjectId,
        reply: BatchReply,
    ) -> Result<Rc<[u8]>, CandidateError> {
        // What: `match` on the reply; `{ kind, bytes, .. }` binds two fields and ignores the rest.
        // Why:  Only a blob is file content; a missing or differently typed object is a failure the caller must not
        //       read as empty content.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (reply.kind === 'missing') throw ...; if (reply.type !== 'blob') throw ...;
        // ```
        match reply {
            BatchReply::Missing => {
                return Err(CandidateError::new(
                    CandidateFailure::ObjectMissing,
                    format!(
                        "{OBJECT_MISSING_PREFIX}{}. \
                         Run `git fsck` to check the object store.",
                        object.as_str()
                    )
                    .as_str(),
                ));
            }
            BatchReply::TooLarge {
                size,
                ..
            } => {
                // A check that reads no whole object reports the skip and goes on; the reply was consumed, so the
                // next request is answered normally.
                return Err(CandidateError::new(
                    CandidateFailure::ObjectTooLarge,
                    format!(
                        "monochromatic-git-policy-cli did not read the whole of object {} because the check reads at most {} bytes at a time and it declares {} bytes. \
                         No candidate content was read from it. If it is text a check should read, split it; the commit goes on and reports the check it skipped.",
                        object.as_str(),
                        crate::candidate_batch::CONTENT_CEILING,
                        size
                    )
                    .as_str(),
                ));
            }
            BatchReply::Found {
                kind,
                bytes,
                ..
            } => {
                if kind != ObjectKind::Blob {
                    return Err(CandidateError::new(
                        CandidateFailure::ObjectKindUnexpected,
                        format!(
                            "monochromatic-git-policy-cli could not read candidate content: object {} is not a blob.",
                            object.as_str()
                        )
                        .as_str(),
                    ));
                }
                // `Rc::from(bytes)` moves the owned bytes into shared storage.
                let shared: Rc<[u8]> = Rc::from(bytes);
                // `.clone()` copies the name so the table owns its key.
                self.blobs.insert(object.clone(), Rc::clone(&shared));
                return Ok(shared);
            }
        }
    }

    /// What:
    ///  Read these objects ahead of the calls that ask for them,
    ///  a window of request lines at a time,
    ///  and remember each reply so the call that asks for it costs a lookup and no turn.
    /// Why:
    ///  One object's read costs a turn to `git cat-file --batch`:
    ///  one write,
    ///  one wake of Git and one read back,
    ///  which the probe on the machine of 2026-12-04 puts at 8 to 10 microseconds of the 44 to 49 one
    ///       object's read costs;
    ///  a run of request lines costs one turn whatever number of names it carries.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readAhead(objects) { for (const window of chunks(objects, READ_AHEAD_WINDOW)) this.readWindow(window); }
    /// ```
    pub(crate) fn read_ahead(
        &mut self,
        objects: &[&ObjectId],
    ) {
        for window in objects.chunks(READ_AHEAD_WINDOW) {
            // What: the names of this window that neither a reply nor a failure answers already,
            //       in the order they were asked for.
            // Why:  a second pass over the same objects costs no turn at all.
            let mut wanted: Vec<&ObjectId> = Vec::with_capacity(window.len());
            for object in window {
                if self.blobs.contains_key(*object) || self.failed.contains_key(*object) {
                    continue;
                }
                wanted.push(*object);
            }
            if wanted.is_empty() {
                continue;
            }
            // A build made for controls counts one turn per window: the work a read-ahead removes.
            #[cfg(test)]
            note_a_turn();
            self.watch.begin();
            self.read_window(wanted.as_slice());
            self.watch.end();
        }
    }

    /// What:
    ///  Write one window of request lines,
    ///  then read one reply for each of them.
    /// Why:
    ///  Every reply of the window is read whatever one of them says,
    ///  because a reply left in the pipe would answer the next window's request;
    ///  a failure is remembered under its own object and the call that asks for that object reads it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readWindow(names) { write(names.map(n => n + '\n').join('')); for (const name of names) { if (!pipes) return; const reply = readReply(name); if (reply.error) { failed.set(name, reply.error); if (!pipes) return; } else keepReply(name, reply); } }
    /// ```
    fn read_window(
        &mut self,
        wanted: &[&ObjectId],
    ) {
        // `.with_capacity(..)` reserves room for one complete name and its line feed per object, so the run is one
        //  buffer and one write.
        let mut requests: Vec<u8> = Vec::with_capacity(wanted.len() * (SHA256_HEX_LENGTH + 1));
        for object in wanted {
            requests.extend_from_slice(object.as_str().as_bytes());
            requests.push(b'\n');
        }
        let Some(pipes) = self.pipes.as_mut() else {
            // A reader closed by an earlier failure answers nothing, and the call that asks meets that same failure.
            return;
        };
        // One write carries the whole window: the pipe holds far more than a window of names.
        if pipes.input.write_all(requests.as_slice()).is_err() {
            // `None` is the "absent" variant: assigning it drops, and so closes, both pipes.
            self.pipes = None;
            return;
        }
        for object in wanted {
            let read: Result<BatchReply, CandidateError> = match self.pipes.as_mut() {
                Some(pipes) => read_batch_reply_within(
                    &mut pipes.output,
                    object.as_str().as_bytes(),
                    self.ceiling,
                ),
                None => {
                    // The stream ended with an earlier reply's failure, so nothing more can be read.
                    return;
                }
            };
            #[cfg(test)]
            note_a_blob_read();
            let reply: BatchReply = match read {
                Ok(answered) => answered,
                Err(error) => {
                    // The rest of this stream can no longer be trusted, so both pipes go and the failure is kept.
                    self.pipes = None;
                    self.failed.insert((*object).clone(), error);
                    return;
                }
            };
            if let Err(error) = self.keep_reply(object, reply) {
                self.failed.insert((*object).clone(), error);
            }
        }
    }

    /// What:
    ///  The commit `HEAD` names,
    ///  or nothing when the branch has no commit yet.
    ///       `Option<ObjectId>` is "a commit name or nothing".
    /// Why:
    ///   The staged listing compares against this commit.
    ///  Asking the running
    ///       reader costs no further process.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// async headCommit(): Promise<ObjectId | undefined>
    /// ```
    pub fn head_commit(&mut self) -> Result<Option<ObjectId>, CandidateError> {
        match self.request(b"HEAD")? {
            BatchReply::Missing => return Ok(None),
            // What: A commit whose object is larger than a check reads whole still names a commit: the type field is
            //       all this answer needs, and the ceiling refused only the bytes.
            // Why:  Answering "no HEAD" would make the baseline the empty tree, so every staged file would be listed
            //       as an addition.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (reply.kind === 'too-large') return reply.object;
            // ```
            BatchReply::TooLarge {
                object,
                ..
            } => return Ok(Some(object)),
            BatchReply::Found {
                object,
                kind,
                ..
            } => {
                if kind != ObjectKind::Commit {
                    return Err(CandidateError::new(
                        CandidateFailure::ObjectKindUnexpected,
                        "monochromatic-git-policy-cli could not list candidate files: HEAD does not name a commit.",
                    ));
                }
                return Ok(Some(object));
            }
        }
    }
}

/// What:
///  `impl Drop` runs when the value goes out of scope,
///  like a `finally` block
///       attached to the value itself.
/// Why:
///   A child that is never waited for stays in the process table as a zombie,
///       which counts against the process limit of long sessions and containers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// [Symbol.dispose]() { this.#pipes = undefined; this.#child.kill(); }
/// ```
impl Drop for ObjectReader {
    /// Close both pipes,
    ///  which ends the process,
    ///  then collect it.
    fn drop(&mut self) {
        self.pipes = None;
        // `let _ =` discards the exit status: every reply was already checked on its own.
        let _ = self.child.wait();
    }
}

/// What:
///  How many object reads this process started,
///  counted only in a build made for controls.
/// Why:
///  A control that proves a second pass over the same objects reads nothing has to count the reads,
///  and no shipped build carries the counter.
#[cfg(test)]
static BLOBS_READ: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

/// What:
///  Count one object read the reader started.
/// Why:
///  The count is the thing a second pass is shown not to repeat.
#[cfg(test)]
fn note_a_blob_read() {
    BLOBS_READ.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
}

/// What:
///  Forget the reads counted so far.
/// Why:
///  One control counts two passes and starts from zero rather than from another control's figure.
#[cfg(test)]
pub(crate) fn reset_blobs_read() {
    BLOBS_READ.store(0, std::sync::atomic::Ordering::Relaxed);
}

/// What:
///  The object reads counted so far.
/// Why:
///  The control compares the second pass's figure with the first pass's.
#[cfg(test)]
pub(crate) fn blobs_read() -> usize {
    return BLOBS_READ.load(std::sync::atomic::Ordering::Relaxed);
}

/// What:
///  The most request lines one read-ahead run of the reader sends before it reads their replies.
/// Why:
///  A run of request lines costs one turn of `git cat-file --batch` whatever number of names it carries,
///  and one object's turn costs a write,
///  a wake of Git and a read back,
///  so the window is the number of objects one turn serves.
///  Value:
///   64,
///   because the turn a run removes is 8 to 10 microseconds of the 44 to 49 one object's read costs
///   (the probe of 2026-12-04 on the rented machine),
///   and the arm with a window of 64 measured 704.7 to 728.7 milliseconds over 20,000 objects
///   against 868.5 to 915.2 milliseconds one turn per object;
///   a larger window buys no further turn and holds more of the pipe.
pub(crate) const READ_AHEAD_WINDOW: usize = 64;

/// What:
///  How many turns of request lines and replies the reader took,
///  counted only in a build made for controls.
/// Why:
///  A turn is the work a run of request lines costs and a per-object read repeats;
///  the control that counts the work the read-ahead removes has to count the turns,
///  and no shipped build carries the counter.
#[cfg(test)]
static TURNS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

/// What:
///  Count one turn of request lines and replies the reader took.
/// Why:
///  The control compares the turns of a pass over many objects with the turns a read-ahead takes.
#[cfg(test)]
fn note_a_turn() {
    TURNS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
}

/// What:
///  Forget the turns counted so far.
/// Why:
///  One control counts one pass and starts from zero rather than from another control's figure.
#[cfg(test)]
pub(crate) fn reset_turns() {
    TURNS.store(0, std::sync::atomic::Ordering::Relaxed);
}

/// What:
///  The turns of request lines and replies counted so far.
/// Why:
///  The control compares two passes' figures with the count each pass is expected to take.
#[cfg(test)]
pub(crate) fn turns() -> usize {
    return TURNS.load(std::sync::atomic::Ordering::Relaxed);
}

/// Process controls stay out of the release executable.
#[cfg(test)]
#[path = "candidate_reader_tests.rs"]
mod tests;

/// Stand-in programs that cut replies short,
///  mismatch them,
///  or never answer.
#[cfg(test)]
#[path = "candidate_reader_failure_tests.rs"]
mod failure_tests;

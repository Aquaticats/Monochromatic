//! The one way a session file is changed,
//! and the thread the window's changes are saved on.
//!
//! What:
//!  Every writer of the session file changes its own part of one record.
//!  `Session::update` takes the lock,
//!  reads the file,
//!  lets the writer change the record,
//!  replaces the file
//!  and gives the lock back.
//!  `Session::update_later` hands such a change to a thread of its own,
//!  which does the same.
//! Why:
//!  A writer that reads on its own and writes later puts the old value of everything else back,
//!  and undoes what another thread saved in between.
//!  The window saves through the thread,
//!  because a save lasts as long as the disk takes to replace the file.
//!
//! The lock holds between the threads of one process.
//! Two copies of the player can still undo each other's changes.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const sessionLock = new Mutex();
//! function update<State>(state: State, change: (session: Session, state: State) => void): void {
//!   using _ = sessionLock.lock();
//!   const session = readForUpdate();
//!   change(session, state);
//!   replaceFile(session);
//! }
//! ```

/// What:
///     `Path` is a borrowed file path,
///     the sibling of the owned `PathBuf`.
/// Why:
///     The session file is only read and replaced here,
///     never kept.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Path = string;
/// ```
use std::path::Path;

/// What:
///     `Sender` is the sending end of a channel,
///     a queue between threads.
/// Why:
///     The window puts its saves into the queue of the thread that does them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Sender<T> = WritableStreamDefaultWriter<T>;
/// ```
use std::sync::mpsc::Sender;

/// What:
///     `Duration` is a length of time.
/// Why:
///     A quit waits for the saves only so long.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Duration = number; // milliseconds
/// ```
use std::time::Duration;

/// What:
///     `Session` is the record the file holds.
/// Why:
///     The methods below are added to it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Session } from './session_record';
/// ```
use super::Session;

/// What:
///     `Mutex<()>` is a lock that guards no value of its own:
///     `()` is the empty value.
/// Why:
///     Whoever holds it is the only one between reading the session file and replacing it.
///     The lock of `replace_file` covers only the replacing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const sessionLock = new Mutex();
/// ```
pub(super) static SESSION_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

/// What:
///     `Box<dyn FnOnce() + Send>` is a function on the heap that is called once and may move to another thread.
/// Why:
///     Each save waiting in the queue is a different function,
///     so their type is named by what they can do.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Job = () => void;
/// ```
type Job = Box<dyn FnOnce() + Send>;

/// What:
///     `OnceLock` holds a value set once for the whole process;
///     `Option` is that value or nothing.
/// Why:
///     The saving thread starts with the first save;
///     nothing means it could not be started.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// let writer: WritableStreamDefaultWriter<Job> | undefined;
/// ```
static WRITER: std::sync::OnceLock<Option<Sender<Job>>> = std::sync::OnceLock::new();

/// What:
///     A record of what a session file held.
/// Why:
///     A writer has to tell a file it can read from one whose text it would destroy.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Stored = { session: Session; formerShape: boolean; notASession?: Uint8Array };
/// ```
pub(super) struct Stored {
    /// The session the file holds,
    /// or the first-run one.
    pub(super) session: Session,
    /// Whether the file is written as an earlier build wrote it.
    pub(super) former_shape: bool,
    /// The bytes of a file that holds text and no session.
    not_a_session: Option<Vec<u8>>,
}

/// Start the thread that does the window's saves,
/// in the order they were handed over.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function startWriter(): WritableStreamDefaultWriter<Job> | undefined
/// ```
fn start_writer() -> Option<Sender<Job>> {
    // What:     `channel` gives the two ends of a queue.
    // Why:      The sender stays here, the receiver goes to the new thread.
    // In TS you'd write (pseudocode):
    // ```ts
    // const { readable, writable } = new TransformStream<Job>();
    // ```
    let (sender, receiver) = std::sync::mpsc::channel::<Job>();
    // What:     `move || { ... }` is a function that takes ownership of `receiver`; `for` waits for each job.
    // Why:      One thread takes one job after another, so the saves keep their order.
    // In TS you'd write (pseudocode):
    // ```ts
    // new Worker(async () => { for await (const job of readable) job(); });
    // ```
    let started = std::thread::Builder::new().name("session-writer".to_string()).spawn(move || {
        for job in receiver {
            job();
        }
    });
    // `match` tells a thread that started from one that did not.
    match started {
        Ok(_running) => return Some(sender),
        Err(error) => {
            tracing::warn!(?error, "no thread to save the session on; saving where the change is made");
            return None;
        }
    }
}

/// Put a job on the heap,
/// in the one shape the queue holds.
/// Its bound says that the queue keeps the function after the call,
/// which `Box::new` does not say to the linter.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const boxed = (job: () => void): Job => job;
/// ```
fn boxed<F: FnOnce() + Send + 'static>(job: F) -> Job {
    return Box::new(job);
}

/// One save of the saving thread,
/// which has nobody to hand a failure to but the log.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function saveAndLog<State>(what: string, state: State, change: (session: Session, state: State) => void): void
/// ```
fn save_and_log<State>(what: &'static str, state: State, change: fn(&mut Session, State)) {
    if let Err(error) = Session::update(state, change) {
        tracing::warn!(?error, what, "failed to save the session");
    }
}

/// The reading and changing of the session file.
impl Session {
    /// Read the file at `path` without changing it.
    /// A missing file is a first run.
    /// A file that cannot be read is an error,
    /// so that no writer takes it for an empty one.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function readStored(path: string): Stored
    /// ```
    pub(super) fn read_stored(path: &Path) -> std::io::Result<Stored> {
        let first_run = Stored {
            session: Session::default(),
            former_shape: false,
            not_a_session: None,
        };
        // What:     `read` gives the file's bytes or the error; the guard after `if` picks the missing file.
        // Why:      Bytes, because a file that is not UTF-8 is kept aside as it is.
        // In TS you'd write (pseudocode):
        // ```ts
        // let bytes; try { bytes = readFileSync(path); } catch (e) { if (e.code === 'ENOENT') return firstRun; throw e; }
        // ```
        let bytes: Vec<u8> = match std::fs::read(path) {
            Ok(bytes) => bytes,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(first_run),
            Err(error) => return Err(error),
        };
        // What:     `from_utf8_lossy` reads the bytes as text, with a mark where they are none.
        // Why:      Such a text then fails to parse and is handled as any text that is no session.
        // In TS you'd write (pseudocode):
        // ```ts
        // const text = new TextDecoder().decode(bytes);
        // ```
        let text = String::from_utf8_lossy(&bytes);
        match Session::parse_stored(&text) {
            Ok((stored, has_current_mode)) => {
                let (session, former_shape) = Session::from_stored(stored, has_current_mode);
                return Ok(Stored { session, former_shape, not_a_session: None });
            }
            Err(error) => {
                tracing::warn!(?error, path = %path.display(), "failed to parse the playback session; using defaults");
                // An empty file, as some file systems show after a power loss, holds nothing to keep.
                let holds_text = !text.trim().is_empty();
                drop(text);
                return Ok(Stored {
                    not_a_session: holds_text.then_some(bytes),
                    ..first_run
                });
            }
        }
    }

    /// Change the session file:
    /// read it,
    /// let `change` set its own part of the record,
    /// and replace the file.
    /// Nobody else reads for writing or writes in between.
    /// The file is left alone when `change` changes nothing.
    /// `change` is given `state`,
    /// what it needs from the caller,
    /// and captures nothing.
    /// It must not call `update`,
    /// which would wait for itself.
    ///
    /// # Errors
    ///
    /// The file cannot be read,
    /// so it is left as it is,
    /// or it cannot be replaced.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function update<State>(state: State, change: (session: Session, state: State) => void): void
    /// ```
    pub fn update<State>(state: State, change: fn(&mut Session, State)) -> std::io::Result<()> {
        // A profile without a config directory has nowhere to store anything.
        let Some(path) = super::session_path() else {
            return Ok(());
        };
        return Session::update_at(&path, state, change);
    }

    /// `update` for the session file at `path`,
    /// which the tests choose.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function updateAt<State>(path: string, state: State, change: (session: Session, state: State) => void): void
    /// ```
    pub(super) fn update_at<State>(
        path: &Path,
        state: State,
        change: fn(&mut Session, State),
    ) -> std::io::Result<()> {
        // What:     `lock` waits for the turn and `_guard` keeps it until the function ends.
        //           `into_inner` takes the turn also after a writer that failed while it held it.
        // Why:      The reading and the replacing are one step for every other writer.
        // In TS you'd write (pseudocode):
        // ```ts
        // using _guard = await sessionLock.lock();
        // ```
        let _guard = SESSION_LOCK
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        // `?` leaves with the error: a file that cannot be read is not written over.
        let stored: Stored = Session::read_stored(path)?;
        let mut next: Session = stored.session.clone();
        change(&mut next, state);
        if next == stored.session && !stored.former_shape {
            return Ok(());
        }
        // A file that holds no session may still hold somebody's settings: keep its text beside the new file.
        if let Some(bytes) = stored.not_a_session {
            // `with_file_name` names a file in the same folder.
            let aside = path.with_file_name("session.json.unreadable");
            super::replace_file(&aside, &bytes)?;
            tracing::warn!(path = %aside.display(), "kept the session file that could not be read");
        }
        return next.save_at(path);
    }

    /// Hand a change of the session to the saving thread and return at once.
    /// A failure is logged there,
    /// with `what` was being saved.
    /// The changes are saved in the order they were handed over.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function updateLater<State>(what: string, state: State, change: (session: Session, state: State) => void): void
    /// ```
    pub fn update_later<State: Send + 'static>(what: &'static str, state: State, change: fn(&mut Session, State)) {
        // `get_or_init` starts the thread the first time.
        let Some(writer) = WRITER.get_or_init(start_writer) else {
            return save_and_log(what, state, change);
        };
        // What:     `boxed(move || ...)` puts on the heap a function that owns `what`, `state` and `change`.
        // Why:      The queue takes it to the other thread.
        // In TS you'd write (pseudocode):
        // ```ts
        // writer.write(() => saveAndLog(what, state, change));
        // ```
        let sent = writer.send(boxed(move || save_and_log(what, state, change)));
        // A send fails only when the thread is gone, and gives the job back to be done here.
        if let Err(std::sync::mpsc::SendError(job)) = sent {
            job();
        }
    }

    /// What:
    ///     `fn on_the_saving_thread(job)` runs `job` after everything handed to that thread before it,
    ///     and returns at once.
    ///     `F: FnOnce() + Send + 'static` is a function called once that may move to another thread and keeps nothing lent.
    /// Why:
    ///     Other small files of the app's own folder are written there too,
    ///     and `finish_saves` waits for them as for the session.
    /// In TS you'd write (pseudocode):
    /// function onTheSavingThread(job:
    ///     () => void):
    ///     void
    pub(crate) fn on_the_saving_thread<F: FnOnce() + Send + 'static>(job: F) {
        let Some(writer) = WRITER.get_or_init(start_writer) else {
            return job();
        };
        if let Err(std::sync::mpsc::SendError(unsent)) = writer.send(boxed(job)) {
            unsent();
        }
    }

    /// Wait until every change handed to `update_later` is saved,
    /// at most `patience`.
    /// Answers whether they are.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function finishSaves(patienceMs: number): boolean
    /// ```
    pub fn finish_saves(patience: Duration) -> bool {
        // No thread was ever started, so nothing waits.
        let Some(Some(writer)) = WRITER.get() else {
            return true;
        };
        // What:     A last job in the queue answers on a channel of its own.
        // Why:      It runs after every save before it.
        // In TS you'd write (pseudocode):
        // ```ts
        // const { promise, resolve } = Promise.withResolvers<void>(); writer.write(resolve);
        // ```
        let (reached, answer) = std::sync::mpsc::channel::<()>();
        let sent = writer.send(boxed(move || {
            // `let _` drops the answer of a send nobody waits for any more.
            let _ = reached.send(());
        }));
        if sent.is_err() {
            return true;
        }
        return answer.recv_timeout(patience).is_ok();
    }
}

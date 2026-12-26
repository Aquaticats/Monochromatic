//! In-memory app folder that keeps the writer number and notes and can fail each call once.
//!
//! What:
//! `InMemoryApp` wraps a shared `AppState` behind one `Mutex`,
//! holds the notes and the writer number in memory with no disk at all,
//! and answers the same `AppFolder` calls the desktop and Android app folders answer.
//! Why:
//! the shared library logic can then be tested for every note and number branch in memory,
//! including an injected fault at each operation.

/// Import the fault queue and the fault names this folder fires.
/// What:
///     `Fault` names each operation that can fail once,
/// and `Faults` holds the armed ones with the error they answer.
/// Why:
///     a test arms a note or number failure here,
/// and the folder asks the shared queue before each operation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Fault, Faults } from "./faults";
/// ```
use super::faults::{
    Fault,
    Faults,
};

/// Import the app-folder trait this fixture implements.
/// What:
///     `AppFolder` is the shared interface whose note and writer-number calls the library drives.
/// Why:
///     implementing the real trait proves the shared library works over any app folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { AppFolder } from "../music_folder_library";
/// ```
use crate::music_folder_library::AppFolder;

/// Import the map that holds the notes by key.
/// What:
///     `HashMap` is the standard hash table (siblings:
/// `BTreeMap`,
/// which keeps keys sorted,
/// and `Vec` of pairs,
/// which is slower to look up).
/// Why:
///     notes are looked up and replaced by key,
/// which a hash table does in constant time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // A Map<string, Uint8Array> from the standard library
/// ```
use std::collections::HashMap;

/// Import the error type and kind that note operations return.
/// What:
///     `io::Result` and `io::Error` carry an injected note fault or the success of a note call.
/// Why:
///     the `AppFolder` trait already returns `io::Result`,
/// so the fixture answers in the same channel.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Errors are thrown in TypeScript
/// ```
use std::io;

/// Import the shared-pointer and mutex pair that make the in-memory state thread-safe.
/// What:
///     `Arc` is a reference-counted pointer shared across owners (siblings:
/// `Rc`,
/// which is single-threaded,
/// and `Box`,
/// which has one owner);
/// `Mutex` lets one owner lock the state at a time.
/// Why:
///     the test clones the app handle and shares its state through these locks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No locks are needed in single-threaded TypeScript
/// ```
use std::sync::{
    Arc,
    Mutex,
};

/// What:
/// `InMemoryApp` is one in-memory app folder that tests clone and share.
/// Why:
/// cloning the handle shares the same notes and writer number,
/// so a test can observe state through a second handle while the library holds the first.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type InMemoryApp = { state: AppState };
/// ```
#[derive(Clone)]
pub(crate) struct InMemoryApp {
    /// The shared state behind its mutex.
    pub(crate) state: Arc<Mutex<AppState>>,
}

/// What:
/// `AppState` is the mutable content of one in-memory app folder.
/// Why:
/// one mutex guards the notes,
/// the writer number and the fault queue together,
/// so a note write and its fault check see one consistent state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AppState = { writerNumber: bigint; nextNumber: bigint; notes: Map<string, Uint8Array>; faults: Faults; takeNewCalls: number; noteWrites: number };
/// ```
pub(crate) struct AppState {
    /// The writer number this folder currently reports.
    pub(crate) writer_number: u64,
    /// The next number `take_new_writer_number` hands out.
    pub(crate) next_number: u64,
    /// The notes by key.
    pub(crate) notes: HashMap<String, Vec<u8>>,
    /// The fault queue behind its own mutex.
    pub(crate) faults: Arc<Mutex<Faults>>,
    /// How many times `take_new_writer_number` was called.
    pub(crate) take_new_calls: usize,
    /// How many note writes succeeded.
    pub(crate) note_writes: usize,
}

/// What:
/// `impl InMemoryApp` holds the test-facing constructors and observers of the fixture.
/// Why:
/// tests build and inspect the folder through these calls without touching the locks directly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class InMemoryApp { new(number); failOnce(fault); clearFaults(); takeNewCalls(); noteWrites(); note(key); }
/// ```
impl InMemoryApp {
    /// What:
    /// `fn new(number: u64) -> InMemoryApp` builds an app folder holding `number` with no notes and no faults.
    /// Why:
    /// a test names the installation's starting writer number and then sees which number each call reports.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function newInMemoryApp(number: bigint): InMemoryApp { return new InMemoryApp(number, number + 1n); }
    /// ```
    pub(crate) fn new(number: u64) -> InMemoryApp {
        // What:     Build the shared state with the given number, the next number after it and empty notes. Tail expression.
        // Why:      the first `take_new_writer_number` then hands out `number + 1` while the folder started with `number`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { state: { writerNumber: number, nextNumber: number + 1n, notes: new Map(), faults: new Faults(), takeNewCalls: 0, noteWrites: 0 } };
        // ```
        return InMemoryApp {
            state: Arc::new(Mutex::new(AppState {
                writer_number: number,
                next_number: number + 1,
                notes: HashMap::new(),
                faults: Arc::new(Mutex::new(Faults::new())),
                take_new_calls: 0,
                note_writes: 0,
            })),
        };
    }

    /// What:
    /// `fn fail_once(&self, fault: Fault)` arms one fault to fire at the next matching operation.
    /// Why:
    /// a test can make one note or number call fail without breaking every later one.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// failOnce(fault: Fault): void { this.state.faults.list.push(fault); }
    /// ```
    pub(crate) fn fail_once(
        &self,
        fault: Fault,
    ) {
        // What:     Lock the app state, clone the fault queue's shared handle and push the fault into it.
        // Why:      the queue sits behind its own lock inside the state, so pushing needs that second lock.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.state.faults.push(fault);
        // ```
        self.state
            .lock()
            .expect("app state")
            .faults
            .lock()
            .expect("faults")
            .push(fault);
    }

    /// What:
    /// `fn clear_faults(&self)` disarms every waiting fault of this app folder.
    /// Why:
    /// a test clears faults before asserting a step that must succeed.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// clearFaults(): void { this.state.faults.clear(); }
    /// ```
    pub(crate) fn clear_faults(&self) {
        // What:     Clone the fault queue's shared handle out of the app state and clear the queue.
        // Why:      the queue is its own mutex, so clearing it needs only that lock.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const faults = this.state.faults; faults.clear();
        // ```
        let faults = self.state.lock().expect("app state").faults.clone();
        let mut guard = faults.lock().expect("faults");
        guard.clear();
    }

    /// What:
    /// `fn take_new_calls(&self) -> usize` reports how many times a new writer number was drawn.
    /// Why:
    /// tests assert that a later write takes no new number when the own file is still ours.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// takeNewCalls(): number { return this.state.takeNewCalls; }
    /// ```
    pub(crate) fn take_new_calls(&self) -> usize {
        // What:     Lock the app state and read the call counter. Tail expression.
        // Why:      the count proves whether the library asked for a new number.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.state.takeNewCalls;
        // ```
        return self.state.lock().expect("app state").take_new_calls;
    }

    /// What:
    /// `fn note_writes(&self) -> usize` reports how many note writes succeeded.
    /// Why:
    /// tests assert that an unchanged library writes no note on a second launch.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// noteWrites(): number { return this.state.noteWrites; }
    /// ```
    pub(crate) fn note_writes(&self) -> usize {
        // What:     Lock the app state and read the successful write counter. Tail expression.
        // Why:      the count shows whether a launch moved any note to the app folder.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.state.noteWrites;
        // ```
        return self.state.lock().expect("app state").note_writes;
    }

    /// What:
    /// `fn note(&self, key: &str) -> Option<Vec<u8>>` reads one stored note's bytes,
    /// or `None` when absent.
    /// Why:
    /// tests check the exact note bytes the library wrote,
    /// such as the last record position.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// note(key: string): Uint8Array | undefined { return this.state.notes.get(key); }
    /// ```
    pub(crate) fn note(
        &self,
        key: &str,
    ) -> Option<Vec<u8>> {
        // What:     Lock the app state, look the note up by key and clone its bytes into an owned copy. Tail expression.
        // Why:      the caller gets the bytes after the lock is released.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.state.notes.get(key);
        // ```
        return self
            .state
            .lock()
            .expect("app state")
            .notes
            .get(key)
            .cloned();
    }
}

/// What:
/// `impl AppFolder for InMemoryApp` answers the shared library's note and number calls over the in-memory state.
/// Why:
/// the library cannot tell this fixture from the desktop or Android folder,
/// so the same tests cover every platform-independent branch.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class InMemoryApp implements AppFolder { readNote(key); writeNote(key, bytes); deleteNote(key); writerNumber(); takeNewWriterNumber(); }
/// ```
impl AppFolder for InMemoryApp {
    /// What:
    /// `fn read_note(&self, key: &str) -> io::Result<Option<Vec<u8>>>` fires an armed `NoteRead` fault and else returns the note's copy.
    /// Why:
    /// the library must handle a read failure like a missing note and keep a present note's bytes intact.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readNote(key: string): Uint8Array | undefined { this.faults.maybe("noteRead"); return this.notes.get(key); }
    /// ```
    fn read_note(
        &self,
        key: &str,
    ) -> io::Result<Option<Vec<u8>>> {
        // What:     Lock the app state and ask the fault queue whether this call fails.
        // Why:      an armed `NoteRead` fault makes the call answer its configured error.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const guard = this.state; guard.faults.maybe("noteRead");
        // ```
        let guard = self.state.lock().expect("app state");
        guard
            .faults
            .lock()
            .expect("faults")
            .maybe(Fault::NoteRead)?;
        // What:     Clone the note's bytes out of the map, in a present `Some` or an absent `None`. Tail expression.
        // Why:      the caller gets the bytes after the lock is released.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.notes.get(key);
        // ```
        return Ok(guard.notes.get(key).cloned());
    }

    /// What:
    /// `fn write_note(&self, key: &str, bytes: &[u8]) -> io::Result<()>` fires an armed note-write fault and else stores the bytes.
    /// Why:
    /// the library's note ordering and retry rules are tested by failing the pending or current note write.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// writeNote(key: string, bytes: Uint8Array): void { this.faults.maybe(key.endsWith("-pending") ? "pendingNoteWrite" : "currentNoteWrite"); this.notes.set(key, bytes); this.noteWrites++; }
    /// ```
    fn write_note(
        &self,
        key: &str,
        bytes: &[u8],
    ) -> io::Result<()> {
        // What:     Lock the app state and keep the guard while the note and counters change.
        // Why:      the fault check and the note write must happen under one lock.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const guard = this.state;
        // ```
        let mut guard = self.state.lock().expect("app state");
        {
            // What:     Lock the fault queue for the duration of the checks.
            // Why:      the queue has its own mutex inside the app state.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const faults = guard.faults;
            // ```
            let mut faults = guard.faults.lock().expect("faults");
            // What:     A `NoteWrite` fault fails every note write; `?` returns that error early.
            // Why:      tests reach the branch where a note cannot be written at all.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // faults.maybe("noteWrite");
            // ```
            faults.maybe(Fault::NoteWrite)?;
            // What:     A key ending in `-pending` fires the pending fault, any other key the current fault.
            // Why:      the library writes a pending note before the file and a current note after,
            //           so each failure has its own case.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (key.endsWith("-pending")) faults.maybe("pendingNoteWrite"); else faults.maybe("currentNoteWrite");
            // ```
            if key.ends_with("-pending") {
                faults.maybe(Fault::PendingNoteWrite)?;
            } else {
                faults.maybe(Fault::CurrentNoteWrite)?;
            }
        }
        // What:     Store a copy of the bytes under the key.
        // Why:      the trait lends the bytes, so the fixture keeps its own copy.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // guard.notes.set(key, bytes);
        // ```
        guard.notes.insert(key.to_string(), bytes.to_vec());
        // What:     Count this successful note write.
        // Why:      tests assert how many notes a launch wrote.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // guard.noteWrites++;
        // ```
        guard.note_writes += 1;
        // What:     `Ok(())` reports a successful note write. Tail expression.
        // Why:      the library counts the note as written only on this success.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return;
        // ```
        return Ok(());
    }

    /// What:
    /// `fn delete_note(&self, key: &str) -> io::Result<()>` fires an armed `NoteDelete` fault and else forgets the note.
    /// Why:
    /// a completed write deletes its pending note,
    /// and a test checks both the deletion and a failure to delete.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// deleteNote(key: string): void { this.faults.maybe("noteDelete"); this.notes.delete(key); }
    /// ```
    fn delete_note(
        &self,
        key: &str,
    ) -> io::Result<()> {
        // What:     Lock the app state and fire an armed `NoteDelete` fault.
        // Why:      the branch where the pending note cannot be removed is reachable here.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const guard = this.state; guard.faults.maybe("noteDelete");
        // ```
        let mut guard = self.state.lock().expect("app state");
        guard
            .faults
            .lock()
            .expect("faults")
            .maybe(Fault::NoteDelete)?;
        // What:     Remove the note under the key, ignoring whether it was present.
        // Why:      deleting a note that is already gone still succeeds.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // guard.notes.delete(key);
        // ```
        guard.notes.remove(key);
        // What:     `Ok(())` reports that the note is gone. Tail expression.
        // Why:      the library treats the pending note as cleared.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return;
        // ```
        return Ok(());
    }

    /// What:
    /// `fn writer_number(&self) -> u64` returns the number this folder currently holds.
    /// Why:
    /// the library names every own file and pending note with this number.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// writerNumber(): bigint { return this.state.writerNumber; }
    /// ```
    fn writer_number(&self) -> u64 {
        // What:     Lock the app state and read the held number. Tail expression.
        // Why:      the field changes only when a new number is taken.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.state.writerNumber;
        // ```
        return self.state.lock().expect("app state").writer_number;
    }

    /// What:
    /// `fn take_new_writer_number(&mut self) -> io::Result<u64>` fires an armed `TakeNewNumber` fault,
    /// else hands out the next number and stores it as the held one.
    /// Why:
    /// tests reach the branch where a copied own file makes the library move to a new number,
    /// and the branch where that number cannot be drawn.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// takeNewWriterNumber(): bigint { this.faults.maybe("takeNewNumber"); const n = this.nextNumber++; this.writerNumber = n; this.takeNewCalls++; return n; }
    /// ```
    fn take_new_writer_number(&mut self) -> io::Result<u64> {
        // What:     Lock the app state and fire an armed `TakeNewNumber` fault.
        // Why:      the branch where a new number cannot be taken is reachable here.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const guard = this.state; guard.faults.maybe("takeNewNumber");
        // ```
        let mut guard = self.state.lock().expect("app state");
        guard
            .faults
            .lock()
            .expect("faults")
            .maybe(Fault::TakeNewNumber)?;
        // What:     Read the next number to hand out.
        // Why:      the first call answers one above the starting number.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const number = guard.nextNumber;
        // ```
        let number = guard.next_number;
        // What:     Advance the next number by one.
        // Why:      a second call must answer a different number.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // guard.nextNumber++;
        // ```
        guard.next_number += 1;
        // What:     Store the answered number as the held one.
        // Why:      later notes and files use the number this call returned.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // guard.writerNumber = number;
        // ```
        guard.writer_number = number;
        // What:     Count this successful new-number call.
        // Why:      tests assert when no new number was needed.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // guard.takeNewCalls++;
        // ```
        guard.take_new_calls += 1;
        // What:     `Ok(number)` wraps the new number in a success result. Tail expression.
        // Why:      the caller names its new own files with this number.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return number;
        // ```
        return Ok(number);
    }
}

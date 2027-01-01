//! Fault injection shared by the in-memory cache and app folders.
//!
//! What:
//! `Fault` names each operation that can fail once,
//! and `Faults` holds the queued faults together with the error kind they answer.
//! Why:
//! tests make one chosen operation fail and keep every other operation working,
//! so each failure branch of the shared library is reachable.

/// Import the error type and kind that an injected fault answers with.
/// What:
///     `io::Error` and `io::ErrorKind` are the standard error value and its class;
/// `ErrorKind::StorageFull` stands for a full drive,
/// and `from_raw_os_error` builds the error this system reports for one.
/// Why:
///     the injected failure must be indistinguishable from the real write error the library handles.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Errors in TypeScript carry a code string such as "ENOSPC"
/// ```
use std::io;

/// The number for a full drive on Linux and macOS:
/// `ENOSPC`.
#[cfg(unix)]
const STORAGE_FULL_ERROR_NUMBER: i32 = 28;

/// The number for a full drive on Windows:
/// `ERROR_DISK_FULL`.
/// Windows reads 28 as a printer out of paper,
/// which the standard library does not class as a full drive.
#[cfg(windows)]
const STORAGE_FULL_ERROR_NUMBER: i32 = 112;

/// What:
/// `Fault` names one operation of the in-memory folders that a test can make fail once.
/// Why:
/// each variant is checked at the one place that operation runs,
/// so a test can reach every failure branch without a real failing disk.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Fault = "list" | "openRead" | "openAppend" | "createTemp" | "writeNew" | "syncNew" | "readBackNew" | "renameNew" | "afterRename" | "delete" | "appendWrite" | "appendSync" | "noteRead" | "noteWrite" | "pendingNoteWrite" | "currentNoteWrite" | "noteDelete" | "takeNewNumber";
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Fault {
    /// The cache folder's `list` call.
    List,
    /// Opening an existing cache file for reading.
    OpenRead,
    /// Opening an existing cache file for appending.
    OpenAppend,
    /// Making the temporary new file.
    CreateTemp,
    /// The first write into the temporary new file.
    WriteNew,
    /// Forcing the temporary new file to disk.
    SyncNew,
    /// Reading the new file back whole after renaming.
    ReadBackNew,
    /// Renaming the temporary file to its final name.
    RenameNew,
    /// The step after the rename,
    /// as a failure the folder reports.
    AfterRename,
    /// Deleting a cache file.
    Delete,
    /// A positioned write into an appended cache file.
    AppendWrite,
    /// Forcing an appended cache file to disk.
    AppendSync,
    /// Reading an app-folder note.
    NoteRead,
    /// Writing any app-folder note.
    NoteWrite,
    /// Writing the note whose key ends in `-pending`.
    PendingNoteWrite,
    /// Writing the note whose key does not end in `-pending`.
    CurrentNoteWrite,
    /// Deleting an app-folder note.
    NoteDelete,
    /// Drawing a new writer number.
    TakeNewNumber,
}

/// What:
/// `Faults` holds the faults still waiting to fire and the error each one answers with.
/// Why:
/// one queue lets a test arm several failures in order,
/// and the configured kind and raw OS number make the same queue answer a plain or a storage-full error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Faults = { list: Fault[]; kind: string; rawOs?: number };
/// ```
pub(crate) struct Faults {
    /// The faults still waiting,
    /// in the order the test armed them.
    list: Vec<Fault>,
    /// The error kind a fault answers with when no raw OS number is set.
    kind: io::ErrorKind,
    /// The Linux error number a fault answers with instead of `kind`,
    /// when set.
    raw_os: Option<i32>,
}

/// What:
/// `impl Faults` holds arming,
/// firing and clearing one fault queue.
/// Why:
/// the cache and app folders share one queue type,
/// so the same methods arm and clear faults in both.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Faults { new(); maybe(fault); push(fault); failWithEnospc(fault); clear(); }
/// ```
impl Faults {
    /// What:
    /// `fn new() -> Faults` builds an empty queue that answers a plain "injected failure" error.
    /// Why:
    /// every in-memory folder starts with no armed fault and a known default error kind.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function newFaults(): Faults { return { list: [], kind: "other", rawOs: undefined }; }
    /// ```
    pub(super) fn new() -> Faults {
        // What:     An empty list, the generic error kind and no raw OS number. Tail expression.
        // Why:      without an armed fault `maybe` answers `Ok` and never reads these fields.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { list: [], kind: "other", rawOs: undefined };
        // ```
        return Faults {
            list: Vec::new(),
            kind: io::ErrorKind::Other,
            raw_os: None,
        };
    }

    /// What:
    /// `fn maybe(&mut self, fault: Fault) -> io::Result<()>` fires the first armed copy of `fault`,
    /// or answers `Ok(())` when it is not armed.
    /// Why:
    /// one call at each operation lets a test fail that operation once and see the next call succeed.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function maybe(fault: Fault): void { const i = list.indexOf(fault); if (i < 0) return; list.splice(i, 1); throw makeError(); }
    /// ```
    pub(super) fn maybe(
        &mut self,
        fault: Fault,
    ) -> io::Result<()> {
        // What:     `self.list.iter().position(...)` finds the first armed copy with a closure that compares each item.
        // Why:      only an armed fault fails, and firing it removes exactly one copy so later calls pass.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const index = self.list.findIndex((item) => item === fault);
        // ```
        if let Some(index) = self.list.iter().position(|item| return *item == fault) {
            // What:     `self.list.remove(index);` takes that one fault out of the queue.
            // Why:      a fault fires once, so the retry a test writes next succeeds.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // self.list.splice(index, 1);
            // ```
            self.list.remove(index);
            // What:     `match self.raw_os` answers a raw OS error when one is set, else the configured kind.
            // Why:      the same queue produces both a plain error and the system's own storage-full error.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // throw self.rawOs !== undefined ? osError(self.rawOs) : new Error("injected failure");
            // ```
            return match self.raw_os {
                Some(code) => Err(io::Error::from_raw_os_error(code)),
                None => Err(io::Error::new(self.kind, "injected failure")),
            };
        }
        // What:     `return Ok(());` answers that this operation had no armed fault.
        // Why:      every unarmed operation of the fixture keeps working.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return;
        // ```
        return Ok(());
    }

    /// What:
    /// `fn push(&mut self, fault: Fault)` arms one fault at the end of the queue.
    /// Why:
    /// `fail_once` on either in-memory folder arms a fault through this one call.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// list.push(fault);
    /// ```
    pub(super) fn push(
        &mut self,
        fault: Fault,
    ) {
        // What:     `self.list.push(fault);` adds the fault to the waiting queue.
        // Why:      the next call to that operation finds and fires it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // self.list.push(fault);
        // ```
        self.list.push(fault);
    }

    /// What:
    /// `fn fail_with_enospc(&mut self, fault: Fault)` arms one fault and makes the queue answer this system's
    /// storage-full error.
    /// Why:
    /// the decision reads the no-space error as a full drive,
    /// and each system gives it a number of its own.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// list.push(fault); kind = "storageFull"; rawOs = STORAGE_FULL_ERROR_NUMBER;
    /// ```
    pub(super) fn fail_with_enospc(
        &mut self,
        fault: Fault,
    ) {
        // What:     `self.list.push(fault);` arms the fault like `push`.
        // Why:      the next call to that operation fails.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // self.list.push(fault);
        // ```
        self.list.push(fault);
        // What:     `self.kind = io::ErrorKind::StorageFull;` records the storage-full error class.
        // Why:      an error built from the kind alone reports a full drive too.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // self.kind = "storageFull";
        // ```
        self.kind = io::ErrorKind::StorageFull;
        // What:     `self.raw_os = Some(..);` puts this system's error number inside an `Option`.
        // Why:      code that reads `raw_os_error` sees the real system number.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // self.rawOs = STORAGE_FULL_ERROR_NUMBER;
        // ```
        self.raw_os = Some(STORAGE_FULL_ERROR_NUMBER);
    }

    /// What:
    /// `fn clear(&mut self)` disarms every queued fault and restores the plain error kind.
    /// Why:
    /// a test clears faults between phases so a later step sees no leftover failure.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// list.length = 0; kind = "other"; rawOs = undefined;
    /// ```
    pub(super) fn clear(&mut self) {
        // What:     `self.list.clear();` removes every waiting fault.
        // Why:      no armed fault survives into the next phase of the test.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // self.list.length = 0;
        // ```
        self.list.clear();
        // What:     `self.kind = io::ErrorKind::Other;` restores the default error kind.
        // Why:      an `ENOSPC` armed earlier must not linger in the queue's answer.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // self.kind = "other";
        // ```
        self.kind = io::ErrorKind::Other;
        // What:     `self.raw_os = None;` drops the raw OS number.
        // Why:      without an armed storage-full fault the queue answers with `kind`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // self.rawOs = undefined;
        // ```
        self.raw_os = None;
    }
}

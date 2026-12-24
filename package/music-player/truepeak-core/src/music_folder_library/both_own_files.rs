//! Reading this installation's facts file and listening file side by side
/// Imports what opening the facts file gives.
/// What:
///     `super::opening::OpenedFacts` names what opening the facts file gives.
/// Why:
///     Half of the pair returned.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { OpenedFacts } from "./opening";
/// ```
use super::opening::OpenedFacts;
/// Imports what opening the listening file gives.
/// What:
///     `super::opening::OpenedListening` names what opening the listening file gives.
/// Why:
///     The other half.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { OpenedListening } from "./opening";
/// ```
use super::opening::OpenedListening;
/// Imports the reader of the facts file.
/// What:
///     `super::opening::open_facts` names the reader of the facts file.
/// Why:
///     It runs on this thread.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { openFacts } from "./opening";
/// ```
use super::opening::open_facts;
/// Imports the reader of the listening file.
/// What:
///     `super::opening::open_listening` names the reader of the listening file.
/// Why:
///     It runs on a thread of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { openListening } from "./opening";
/// ```
use super::opening::open_listening;
/// Imports the trait of a cache folder.
/// What:
///     `super::traits::CacheFolder` names the trait of a cache folder.
/// Why:
///     Both readers ask it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { CacheFolder } from "./traits";
/// ```
use super::traits::CacheFolder;
/// Imports one listed file of the folder.
/// What:
///     `super::types::CacheFileEntry` names one listed file of the folder.
/// Why:
///     Both readers pick their file from the list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { CacheFileEntry } from "./types";
/// ```
use super::types::CacheFileEntry;
/// Imports the identity of the measuring code.
/// What:
///     `crate::policy::CacheIdentity` names the identity of the measuring code.
/// Why:
///     The facts reader needs it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { CacheIdentity } from "../policy";
/// ```
use crate::policy::CacheIdentity;
/// Imports the input and output error type.
/// What:
///     `std::io` names the input and output error type.
/// Why:
///     A read that fails is returned.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a thrown Error.
/// ```
use std::io;
/// Imports the threads that may borrow local values.
/// What:
///     `std::thread` names the threads that may borrow local values.
/// Why:
///     The two reads wait at the same time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `Promise.all` needs no import.
/// ```
use std::thread;

/// What:
///     `pub(super) fn open_both_own_files(folder, entries, installation, identity) -> io::Result<(OpenedFacts, OpenedListening)>`
///     reads both files and gives both.
///     `&dyn CacheFolder` is a lent folder of any kind (sibling `Box<dyn CacheFolder>`,
///     an owned one);
///     `&[CacheFileEntry]` is a lent list (sibling `Vec`,
///     an owned one);
///     `u64` (not `u32`) is the installation's number.
/// Why:
///     The two files do not depend on each other,
///     and on a slow drive each is a wait of its own:
///     asked together,
///     the list is ready when the facts file is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function openBothOwnFiles(...): Promise<[OpenedFacts, OpenedListening]> {
///   return Promise.all([openFacts(...), openListening(...)]);
/// }
/// ```
pub(super) fn open_both_own_files(
    folder: &dyn CacheFolder,
    entries: &[CacheFileEntry],
    installation: u64,
    identity: CacheIdentity,
) -> io::Result<(OpenedFacts, OpenedListening)> {
    // What:     `thread::scope` runs a closure that may start threads which borrow local values;
    //           all of them have ended when it returns.
    //           `scope.spawn(|| ...)` starts the listening read on a second thread; `|| ...` is a closure with no
    //           arguments, and `entries` lends the list to both threads.
    // Why:      The two files do not depend on each other, and on a slow drive each is a wait of its own:
    //           asked together, the list is ready when the facts file is.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [openedFacts, openedListening] = await Promise.all([openFacts(...), openListening(...)]);
    // ```
    let (facts_read, listening_read) = thread::scope(|scope| {
        let listening = scope.spawn(|| return open_listening(folder, entries, installation));
        let facts = open_facts(folder, entries, installation, identity);
        // What:     `join()` waits for the thread and gives `Ok` with its value, or `Err` with what a panic carried;
        //           `resume_unwind` continues that panic here.
        // Why:      A panic in the read stays a panic, as when this thread made it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const listeningRead = await listening; // a thrown error propagates
        // ```
        let listening_read = match listening.join() {
            Ok(read) => read,
            Err(panic) => std::panic::resume_unwind(panic),
        };
        return (facts, listening_read);
    });
    // `?` gives the facts error first, as when the two were read in turn.
    // `Ok((a, b))` is the success answer holding the pair; no `;` makes it what the function returns.
    return Ok((facts_read?, listening_read?));
}

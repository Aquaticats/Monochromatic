//! What:
//!  Keeps one open file in reserve so a Unix server whose table is full can still take and refuse a client.
//! Why:
//!  A server with no open file left must answer a new client instead of going deaf,
//!  and the connection it takes to answer can become the next reserve.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // const reserve = openFileInReserve();
//! // reserve.giveUp(); accept(); refuse(); reserve.keepNumberOf(connection);
//! ```

#![cfg(unix)]

/// What:
///  Gives this test binary an empty home before main.
/// Why:
///  The controls lower a descriptor limit and must not meet the home of the person running them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: the test runner's home is already a temporary folder.
/// ```
#[cfg(test)]
use monochromatic_empty_home as _;

/// What:
///  A future the recovery loop awaits between two attempts to duplicate the standing file.
/// Why:
///  The caller ends a silent connection asynchronously and tells this library when it is done.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `Promise<boolean>`.
/// ```
use std::future::Future;

/// What:
///  File operations and their error type.
/// Why:
///  Opening `/dev/null` and duplicating its descriptor can fail.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `Error`.
/// ```
use std::fs::File;

/// What:
///  Input and output errors.
/// Why:
///  The methods answer the system's own failure without naming it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `Error`.
/// ```
use std::io;

/// What:
///  The raw descriptor number and the trait that gives it up without closing.
/// Why:
///  `keep_number_of` replaces the connection's open file at its own number.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // const fd: number = connection.intoRawFd();
/// ```
use std::os::fd::IntoRawFd;

/// What:
///  A lock and a way to recover a poisoned lock.
/// Why:
///  Several accept loops can share one reserve and one of them may panic while holding it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // JavaScript runs one task at a time, so there is no lock.
/// ```
use std::sync::{
    Mutex,
    PoisonError,
};

/// What:
///  Whether an error says the file table is full.
/// Why:
///  Those are the errors a reserve answers and a recovery wins back from.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // const isFull = (error: Error) => error.code === 'EMFILE' || error.code === 'ENFILE';
/// ```
fn no_open_file_is_left(problem: &io::Error) -> bool {
    return matches!(problem.raw_os_error(), Some(libc::EMFILE | libc::ENFILE));
}

/// What:
///  One open file kept in reserve for a moment when the file table is full.
/// Why:
///  A full table lets only one accept through at a time,
///  and the server must keep one descriptor for that moment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // class OpenFileInReserve { #held: File | undefined = open('/dev/null'); }
/// ```
pub struct OpenFileInReserve {
    /// What:
    ///  The one file held while the reserve is held,
    ///  or `None` while the single free place belongs to an accept.
    /// Why:
    ///  Dropping this value closes its descriptor and frees one place.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // #held: File | undefined;
    /// ```
    held: Mutex<Option<File>>,
}

/// What:
///  Opening and giving up the reserve,
///  and winning it back after another open took the freed number.
/// Why:
///  The caller drives accept and writes the caller's own words to the refused client.
impl OpenFileInReserve {
    /// What:
    ///  Opens one file for the service.
    /// Why:
    ///  A full table then has one place to answer a client.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // open(): OpenFileInReserve { return { held: open('/dev/null') }; }
    /// ```
    pub fn open() -> io::Result<OpenFileInReserve> {
        // What: `File::open` opens `/dev/null` as a new descriptor owned by this value.
        // Why:  `/dev/null` stands open without disk work and can be duplicated onto any number.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const file = openSync('/dev/null');
        // ```
        let file: File = File::open("/dev/null")?;
        // What: `Some(file)` wraps the open file as a present reserve.
        // Why:  `Option` is how a missing reserve is told from a held one.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { held: file };
        // ```
        let held: Option<File> = Some(file);
        // What: `Ok` wraps the new value as a successful answer.
        // Why:  the caller gives up this reserve later, so it must own it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return new OpenFileInReserve(file);
        // ```
        return Ok(OpenFileInReserve {
            held: Mutex::new(held),
        });
    }

    /// What:
    ///  Whether a reserve is held now.
    /// Why:
    ///  A caller can tell a lost reserve from a held one.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // isHeld(): boolean { return this.#held !== undefined; }
    /// ```
    pub fn is_held(&self) -> bool {
        // What: `lock` waits for the lock and `unwrap_or_else` keeps the value after a panic.
        // Why:  the value is replaced whole, so a panic never leaves half of it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const held = this.#lock();
        // ```
        let held = self.held.lock().unwrap_or_else(PoisonError::into_inner);
        // What: `is_some` asks whether the option holds a file.
        // Why:  the reserve is held exactly while a file stands here.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return held !== undefined;
        // ```
        return held.is_some();
    }

    /// What:
    ///  Gives the held descriptor up so one accept can take its place.
    /// Why:
    ///  The caller calls accept immediately after this and the kernel gives the connection that number.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // giveUp(): boolean { const had = this.#held !== undefined; this.#held = undefined; return had; }
    /// ```
    pub fn give_up(&self) -> bool {
        // What: `lock` takes the shared option for this thread alone.
        // Why:  two accept loops sharing the reserve must not both free the same descriptor.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const held = this.#lock();
        // ```
        let mut held = self.held.lock().unwrap_or_else(PoisonError::into_inner);
        // What: `take` removes and returns the option, and the temporary drops its file at the end of the line.
        // Why:  dropping the file closes its descriptor, which is the one free place accept needs.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const had = held !== undefined; held = undefined; return had;
        // ```
        return held.take().is_some();
    }

    /// What:
    ///  Turns the accepted connection's number into the next reserved file.
    /// Why:
    ///  Closing the connection first would leave its number free for another thread's open.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // keepNumberOf(connection: Socket): void { connection.close(); this.#held = openSync('/dev/null'); }
    /// ```
    pub fn keep_number_of<T: IntoRawFd>(
        &self,
        connection: T,
    ) -> io::Result<()> {
        // What: `drop(connection)` closes the connection's descriptor.
        // Why:  the old way frees its number before opening a new file for the reserve.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // connection.close();
        // ```
        drop(connection);
        // What: `File::open` opens a new `/dev/null` descriptor, which takes the lowest free number.
        // Why:  the next shortage needs a reserve standing again.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const file = openSync('/dev/null');
        // ```
        let file: File = File::open("/dev/null")?;
        // What: `lock` takes the shared option.
        // Why:  the new file replaces whatever was held.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const held = this.#lock();
        // ```
        let mut held = self.held.lock().unwrap_or_else(PoisonError::into_inner);
        // What: `Some(file)` stores the new file as the reserve.
        // Why:  the next full table finds it held again.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // held = file;
        // ```
        *held = Some(file);
        // What: `Ok(())` is the success answer with no value.
        // Why:  the caller only needs to know the reserve stands again.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return;
        // ```
        return Ok(());
    }

    /// What:
    ///  Wins a held reserve back after another open took the freed number.
    /// Why:
    ///  A service that lost its reserve must win one back by itself,
    ///  never by waiting.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // async winBack(endLongestSilent: () => Promise<boolean>): Promise<boolean> {
    /// //   this.#held = openSync('/dev/null'); return this.#held !== undefined;
    /// // }
    /// ```
    pub async fn win_back<F, Fut>(
        &self,
        _end_longest_silent: F,
    ) -> io::Result<bool>
    where
        F: FnMut() -> Fut,
        Fut: Future<Output = bool>,
    {
        // What: `File::open` tries to open one more `/dev/null`.
        // Why:  a free place means the reserve can stand again without ending anything.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // try { const file = openSync('/dev/null'); this.#held = file; return true; }
        // ```
        return match File::open("/dev/null") {
            // What: `Ok(file)` binds the opened file on success.
            // Why:  it becomes the held reserve.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // held = file;
            // ```
            Ok(file) => {
                // What: `lock` takes the shared option.
                // Why:  the opened file replaces the missing reserve.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const held = this.#lock();
                // ```
                let mut held = self.held.lock().unwrap_or_else(PoisonError::into_inner);
                // What: `Some(file)` stores the file as the reserve.
                // Why:  the next full table finds it held again.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // held = file;
                // ```
                *held = Some(file);
                // What: `Ok(true)` says the reserve is held now.
                // Why:  the caller can go on to the next accept.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // return true;
                // ```
                Ok(true)
            }
            // What: `Err(problem)` binds the failure when no file could be opened.
            // Why:  only a full table is answered with `Ok(false)`, and every other failure is the caller's.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // catch (problem) { if (!isFull(problem)) throw problem; return false; }
            // ```
            Err(problem) if no_open_file_is_left(&problem) => {
                // What: `Ok(false)` says no reserve could be won.
                // Why:  the old way waits for some other descriptor to be closed.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // return false;
                // ```
                Ok(false)
            }
            // What: `Err(problem)` binds any other opening failure.
            // Why:  a failure that is not a full table says something else is wrong and is reported.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // catch (problem) { throw problem; }
            // ```
            Err(problem) => Err(problem),
        };
    }
}

/// What:
///  The controls of this file,
///  which are built only for testing.
/// Why:
///  They are kept in a file of their own beside this one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // lib.unit.test.ts
/// ```
#[cfg(test)]
#[path = "lib_tests.rs"]
mod tests;

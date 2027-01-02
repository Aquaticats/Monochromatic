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
///  The raw descriptor number and the three traits that read,
///  give up and take a number.
/// Why:
///  `keep_number_of` replaces the connection's open file at its own number,
///  and the standing file's number is the source of the copy.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // const fd: number = connection.intoRawFd();
/// ```
use std::os::fd::{
    AsRawFd,
    FromRawFd,
    IntoRawFd,
    RawFd,
};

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
///  Whether a future has its answer already.
/// Why:
///  `look_once` asks for it one single time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // type Poll<T> = { ready: T } | 'pending';
/// ```
use std::task::Poll;

/// What:
///  Whether an error says the file table is full.
/// Why:
///  Those are the errors a reserve answers and a recovery wins back from.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // const isFull = (error: Error) => error.code === 'EMFILE' || error.code === 'ENFILE';
/// ```
pub fn no_open_file_is_left(problem: &io::Error) -> bool {
    return matches!(problem.raw_os_error(), Some(libc::EMFILE | libc::ENFILE));
}

/// What:
///  Asks a future once and does not wait for it.
/// Why:
///  Linux answers `accept` with `EMFILE` before it looks whether a client waits,
///  so a server with a full table hears it although nobody is there.
///  A reserve given up for an `accept` that waits leaves one number free until the next client comes,
///  and any other open of the program takes it.
///  A bound of no time still waits for the next tick of the clock.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // A promise cannot be asked whether it is settled.
/// ```
pub async fn look_once<Found>(looking: impl Future<Output = Found>) -> Option<Found> {
    let mut pinned = std::pin::pin!(looking);
    return std::future::poll_fn(|context| {
        return Poll::Ready(match pinned.as_mut().poll(context) {
            Poll::Ready(found) => Some(found),
            Poll::Pending => None,
        });
    })
    .await;
}

/// What:
///  One open file kept in reserve for a moment when the file table is full.
/// Why:
///  A full table lets only one accept through at a time,
///  and the server must keep one descriptor for that moment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // class OpenFileInReserve { #standing: File = open('/dev/null'); #held: File | undefined = open('/dev/null'); }
/// ```
pub struct OpenFileInReserve {
    /// What:
    ///  A file that stands open for as long as this value exists,
    ///  copied onto a connection's number to make the next reserve.
    /// Why:
    ///  `dup2` needs a file already open and never spends a free descriptor number.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // #standing: File;
    /// ```
    standing: File,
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
    ///  Opens the standing file and one file for the service.
    /// Why:
    ///  A full table then has one place to answer a client,
    ///  and the standing file is the copy source for the next reserve.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // open(): OpenFileInReserve { const standing = open('/dev/null'); return { standing, held: open('/dev/null') }; }
    /// ```
    pub fn open() -> io::Result<OpenFileInReserve> {
        // What: `File::open` opens `/dev/null` as a new descriptor owned by this value.
        // Why:  `/dev/null` stands open without disk work and can be copied onto any number.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const standing = openSync('/dev/null');
        // ```
        let standing: File = File::open("/dev/null")?;
        // What: `try_clone` duplicates the standing file into a second descriptor.
        // Why:  the duplicate is the one file given up for an accept while the standing file stays open.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const held: Option<File> = Some(standing.dup());
        // ```
        let held_file: File = standing.try_clone()?;
        // What: `Some(held_file)` wraps the open duplicate as a present reserve.
        // Why:  `Option` is how a missing reserve is told from a held one.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const held = heldFile;
        // ```
        let held: Option<File> = Some(held_file);
        // What: `Ok` wraps the new value as a successful answer.
        // Why:  the caller gives up this reserve later, so it must own it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return new OpenFileInReserve(standing, held);
        // ```
        return Ok(OpenFileInReserve {
            standing,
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
    /// // keepNumberOf(connection: Socket): void { dup2(this.#standing.fd, connection.fd); }
    /// ```
    pub fn keep_number_of<T: IntoRawFd>(
        &self,
        connection: T,
    ) -> io::Result<()> {
        // What: `into_raw_fd` takes the connection's descriptor number and stops its owner closing it.
        // Why:  `dup2` replaces the open file at that number in one step, never freeing the number.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const number = connection.intoRawFd();
        // ```
        let number: RawFd = connection.into_raw_fd();
        // What: `as_raw_fd` reads the standing file's number without giving it up.
        // Why:  it is the open file copied onto the connection's number.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const standing = this.#standing.fd;
        // ```
        let standing: RawFd = self.standing.as_raw_fd();
        // What: `dup2` closes what stands at `number` and makes it a copy of `standing`.
        // Why:  the connection's number is occupied throughout, so another thread's open cannot take it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const made = dup2(standing, number);
        // ```
        // SAFETY: both numbers belong to this process; `number` came from `into_raw_fd` and is not owned elsewhere.
        let made: libc::c_int = unsafe { libc::dup2(standing, number) };
        if made < 0 {
            // What: `last_os_error` turns the last system failure into an `io::Error`.
            // Why:  the caller reads what the kernel answered.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const problem = lastSystemError();
            // ```
            let problem: io::Error = io::Error::last_os_error();
            // What: `close` frees the connection's number.
            // Why:  `dup2` failed, so this library still owns that number and must not leak it.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // close(number);
            // ```
            // SAFETY: `number` still belongs to this library because `dup2` failed before replacing it.
            unsafe {
                libc::close(number);
            }
            return Err(problem);
        }
        // What: `fcntl` marks the new copy as closed in a program this process starts.
        // Why:  `dup2` leaves that mark off, and a started program has no use for the reserve.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // setCloseOnExec(number);
        // ```
        // SAFETY: `number` names the copy made just now and belongs to this process.
        unsafe {
            libc::fcntl(number, libc::F_SETFD, libc::FD_CLOEXEC);
        }
        // What: `File::from_raw_fd` takes ownership of the number `dup2` just made a copy of the standing file.
        // Why:  dropping the reserve later closes this number as usual.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const file = new FileAt(number);
        // ```
        // SAFETY: after `dup2` succeeded, `number` names a duplicate of `standing` owned only by this value.
        let file: File = unsafe { File::from_raw_fd(number) };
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
    ///  Takes the reserve back into the held file while one descriptor number is free,
    ///  without ending any connection.
    /// Why:
    ///  A synchronous door that gave its reserve up for an accept that found nobody waiting
    ///  restores it at once,
    ///  and a full table with no free number answers false instead of waiting.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // takeBack(): boolean { if (this.#held) return true; try { this.#held = this.#standing.dup(); return true; } catch (e) { if (!isFull(e)) throw e; return false; } }
    /// ```
    pub fn take_back(&self) -> io::Result<bool> {
        // What: `lock` takes the shared option for this thread across the duplicate and store.
        // Why:  two threads must not both duplicate and overwrite the one held file.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const held = this.#lock();
        // ```
        let mut held = self.held.lock().unwrap_or_else(PoisonError::into_inner);
        // What: `is_some` says a file already stands in the held place.
        // Why:  a held reserve needs no duplicate.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (held !== undefined) return true;
        // ```
        if held.is_some() {
            // What: `Ok(true)` says the reserve is held now.
            // Why:  the caller may go on with its accept loop.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return true;
            // ```
            return Ok(true);
        }
        // What: `try_clone` duplicates the standing file into the lowest free number.
        // Why:  the duplicate becomes the held reserve without ending any connection.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // try { const file = this.#standing.dup(); ... }
        // ```
        match self.standing.try_clone() {
            // What: `Ok(file)` binds the newly duplicated file.
            // Why:  it becomes the held reserve.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // held = file;
            // ```
            Ok(file) => {
                // What: `Some(file)` stores the duplicate as the held reserve.
                // Why:  the next full table finds the reserve held again.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // held = file;
                // ```
                *held = Some(file);
                // What: `Ok(true)` says a reserve stands now.
                // Why:  the caller stops asking for one.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // return true;
                // ```
                return Ok(true);
            }
            // What: `Err(problem)` binds a failure to duplicate the standing file.
            // Why:  a full table is the one failure this method answers as false.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // catch (problem) { if (!isFull(problem)) throw problem; }
            // ```
            Err(problem) if no_open_file_is_left(&problem) => {
                // What: `Ok(false)` says no free number was there for the reserve.
                // Why:  the caller decides whether to pause or free a connection.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // return false;
                // ```
                return Ok(false);
            }
            // What: `Err(problem)` binds a duplication failure that is not a full table.
            // Why:  something else is wrong and must reach the caller.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // throw problem;
            // ```
            Err(problem) => return Err(problem),
        }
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
    /// //   while (!this.#held) { try { this.#held = this.#standing.dup(); } catch (e) {
    /// //     if (!isFull(e)) throw e; if (!(await endLongestSilent())) return false; } }
    /// //   return true;
    /// // }
    /// ```
    pub async fn win_back<F, Fut>(
        &self,
        mut end_longest_silent: F,
    ) -> io::Result<bool>
    where
        F: FnMut() -> Fut,
        Fut: Future<Output = bool>,
    {
        loop {
            // What: `is_held` says whether a reserve already stands.
            // Why:  another caller may have won it back while this one waited.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (this.#held !== undefined) return true;
            // ```
            if self.is_held() {
                return Ok(true);
            }
            // What: `try_clone` duplicates the standing file, taking the lowest free number.
            // Why:  a free place lets the reserve stand again without ending any connection.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // try { const file = this.#standing.dup(); ... }
            // ```
            match self.standing.try_clone() {
                // What: `Ok(file)` binds the newly duplicated file.
                // Why:  it becomes the held reserve.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // held = file;
                // ```
                Ok(file) => {
                    // What: `lock` takes the shared option.
                    // Why:  the opened duplicate replaces the missing reserve.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // const held = this.#lock();
                    // ```
                    let mut held = self.held.lock().unwrap_or_else(PoisonError::into_inner);
                    // What: `Some(file)` stores the duplicate as the reserve.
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
                    return Ok(true);
                }
                // What: `Err(problem)` binds the failure when the full table answers.
                // Why:  only a full table asks the caller to end a silent connection; other failures are reported.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // catch (problem) { if (!isFull(problem)) throw problem; }
                // ```
                Err(problem) if no_open_file_is_left(&problem) => {
                    // What: `end_longest_silent` asks the caller to end its longest silent connection.
                    // Why:  the package knows no connections; the caller frees one number and says so.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // const ended = await endLongestSilent();
                    // ```
                    let ended: bool = end_longest_silent().await;
                    if !ended {
                        // What: `Ok(false)` says no reserve could be won.
                        // Why:  the caller has no silent connection left to end.
                        //
                        // In TS you'd write (pseudocode):
                        // ```ts
                        // return false;
                        // ```
                        return Ok(false);
                    }
                }
                // What: `Err(problem)` binds a duplication failure that is not a full table.
                // Why:  it says something else is wrong and must reach the caller.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // throw problem;
                // ```
                Err(problem) => return Err(problem),
            }
        }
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

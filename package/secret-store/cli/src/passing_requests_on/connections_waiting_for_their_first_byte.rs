//! What:
//!  Tracks connections that have not sent a byte yet,
//!  so the service can end the longest waiting one to win an open file back.
//! Why:
//!  A connection that says nothing may speak much later and is otherwise never cut,
//!  but a service that lost its reserve must end one of them rather than stay deaf.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // class ConnectionsWaitingForTheirFirstByte { begin(): WaitingForAFirstByte; async endLongest(): boolean }
//! ```

/// What:
///  The number of a socket's open file.
/// Why:
///  The first byte is peeked from the Unix socket without taking it from the stream.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // const fd: number = socket.fd;
/// ```
use std::os::fd::AsRawFd;

/// What:
///  Input and output failures.
/// Why:
///  Peeking a socket can fail for another reason than an empty queue.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `Error`.
/// ```
use std::io;

/// What:
///  A value that several owners share,
///  a lock,
///  and the recovery from a poisoned lock.
/// Why:
///  Every connection task registers itself and the one accept task reads the list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // JavaScript runs one task at a time, so there is no lock.
/// ```
use std::sync::{
    Arc,
    Mutex,
    MutexGuard,
    PoisonError,
    atomic::{
        AtomicU64,
        Ordering,
    },
};

/// What:
///  A length of time and a point in time.
/// Why:
///  The longest waiting connection is the one whose wait began earliest.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `Date.now()` and milliseconds.
/// ```
use std::time::{
    Duration,
    Instant,
};

/// What:
///  A Unix or TCP socket on this computer.
/// Why:
///  Its first byte is waited for and peeked without taking it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import type { Socket } from 'node:net';
/// ```
use tokio::net::{
    TcpStream,
    UnixStream,
};

/// What:
///  A pair of one-way channels and their two ends.
/// Why:
///  The task ending a silent connection tells the accept loop when its file is closed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `Promise` and its resolver.
/// ```
use tokio::sync::oneshot::{
    self,
    Receiver,
    Sender,
};

/// What:
///  A point in time on the clock of `tokio`.
/// Why:
///  A bounded wait for the first byte uses tokio's own timer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `performance.now()`.
/// ```
use tokio::time::Instant as TokioInstant;

/// What:
///  How long a first byte may take before the connection is cut,
///  or that it may wait without a bound.
/// Why:
///  The command door bounds its wait,
///  while a program or SSH connection may speak much later.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // type Within = number | undefined;
/// ```
type Within = Option<Duration>;

/// What:
///  One connection that has not sent a byte yet.
/// Why:
///  Its wait began at one moment and the task holding it can be told to end.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // type Entry = { number: number; since: Date; end: (ack) => void };
/// ```
#[derive(Debug)]
struct Entry {
    /// What:
    ///  The number this entry was given when it began.
    /// Why:
    ///  The task removes its own entry by this number when a byte arrives or it ends.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // number: number;
    /// ```
    number: u64,
    /// What:
    ///  The moment the wait for the first byte began.
    /// Why:
    ///  The connection waiting longest has the earliest moment.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // since: Date;
    /// ```
    since: Instant,
    /// What:
    ///  The channel on which the task is told to end and that receives who it must answer.
    /// Why:
    ///  The accept loop learns that the task closed its connection before looking for a place.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // end: { resolve: (ack) => void };
    /// ```
    ending: Sender<Sender<()>>,
}

/// What:
///  The list of connections waiting for their first byte.
/// Why:
///  One list belongs to the service and every door registers in it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // class ConnectionsWaitingForTheirFirstByte { #entries = []; }
/// ```
#[derive(Debug, Default)]
pub struct ConnectionsWaitingForTheirFirstByte {
    /// What:
    ///  The next number to give an entry.
    /// Why:
    ///  Each task removes only its own entry.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // #next = 0;
    /// ```
    next: AtomicU64,
    /// What:
    ///  The entries of the connections waiting now.
    /// Why:
    ///  The longest waiting one is found by its `since` and removed under the lock.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // #entries: Entry[] = [];
    /// ```
    waiting: Mutex<Vec<Entry>>,
}

/// What:
///  One task's registration in the list.
/// Why:
///  Dropping it on a first byte or an ending takes its entry out.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // class WaitingForAFirstByte { constructor(owner, number, receiver) {} }
/// ```
pub struct WaitingForAFirstByte {
    /// What:
    ///  The list this registration belongs to.
    /// Why:
    ///  Dropping this value removes its entry by its number.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // #owner: ConnectionsWaitingForTheirFirstByte;
    /// ```
    owner: Arc<ConnectionsWaitingForTheirFirstByte>,
    /// What:
    ///  The number of this registration.
    /// Why:
    ///  The list finds and removes this entry alone.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // #number: number;
    /// ```
    number: u64,
    /// What:
    ///  The receiving end on which this task is told to end.
    /// Why:
    ///  The task selects it beside waiting for the peer's first byte.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // #ending: Promise<(ack) => void>;
    /// ```
    ending: Option<Receiver<Sender<()>>>,
}

/// What:
///  Why a connection waiting for its first byte stopped waiting.
/// Why:
///  Each door tells its client in its own protocol,
///  and the one evicted first writes its refusal and closes its connection.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // type FirstByte = 'arrived' | 'closed' | 'timed-out' | { evicted: ack | undefined } | { problem: Error };
/// ```
pub enum FirstByte {
    /// What:
    ///  Bytes stand ready in the socket without having been taken.
    /// Why:
    ///  The door can now read its own message under its own rule.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // 'arrived'
    /// ```
    Arrived,
    /// What:
    ///  The peer closed the connection before sending a byte.
    /// Why:
    ///  Nothing can be answered and the connection is done.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // 'closed'
    /// ```
    Closed,
    /// What:
    ///  The allowed time for the first byte ran out.
    /// Why:
    ///  The command door refuses a client that did not answer within its bound.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // 'timed-out'
    /// ```
    TimedOut,
    /// What:
    ///  The service is ending this connection to win one open file back,
    ///  with the channel on which the task reports its file closed.
    /// Why:
    ///  The client hears why and no other connection is cut.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // { evicted: ack }
    /// ```
    Evicted(Option<Sender<()>>),
    /// What:
    ///  Reading the socket failed for another reason.
    /// Why:
    ///  The failure is logged and the connection ends.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // { problem: Error }
    /// ```
    Problem(io::Error),
}

/// What:
///  Beginning and ending the waits,
///  and asking the task holding a connection to end it.
/// Why:
///  The accept loop wins a reserve back without knowing what a connection carries.
impl ConnectionsWaitingForTheirFirstByte {
    /// What:
    ///  Registers one connection that has not sent a byte yet.
    /// Why:
    ///  The accept loop can find and end the longest waiting one.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // begin(owner: Arc<ConnectionsWaitingForTheirFirstByte>): WaitingForAFirstByte
    /// ```
    pub fn begin(owner: &Arc<ConnectionsWaitingForTheirFirstByte>) -> WaitingForAFirstByte {
        // What: `fetch_add` takes this registration's number and counts up.
        // Why:  every registration has a number of its own to remove its entry.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const number = owner.#next++;
        // ```
        let number: u64 = owner.next.fetch_add(1, Ordering::SeqCst);
        // What: `oneshot::channel` makes the two ends used to tell the task and hear it is done.
        // Why:  the task can be woken from its wait and the accept loop waits for its file closed.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const [ending, hearing] = oneshot();
        // ```
        let (ending, hearing): (Sender<Sender<()>>, Receiver<Sender<()>>) = oneshot::channel();
        // What: `lock` locks the list.
        // Why:  one registration is added for all tasks to see.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const waiting = owner.#lock();
        // ```
        let mut waiting: MutexGuard<'_, Vec<Entry>> =
            owner.waiting.lock().unwrap_or_else(PoisonError::into_inner);
        // What: `push` adds the entry with the current moment as its wait start.
        // Why:  the earliest `since` names the connection silent longest.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // waiting.push({ number, since: Date.now(), ending });
        // ```
        waiting.push(Entry {
            number,
            since: Instant::now(),
            ending,
        });
        // What: `Some(hearing)` holds the receiving end in the registration.
        // Why:  the task awaits it beside its first byte.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const endingReceiver = Some(hearing);
        // ```
        let ending: Option<Receiver<Sender<()>>> = Some(hearing);
        // What: `WaitingForAFirstByte` is the registration the task keeps.
        // Why:  dropping it removes the entry when the first byte arrives.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return new WaitingForAFirstByte(owner, number, endingReceiver);
        // ```
        return WaitingForAFirstByte {
            owner: Arc::clone(owner),
            number,
            ending,
        };
    }

    /// What:
    ///  Removes one registration.
    /// Why:
    ///  A connection that spoke or ended must not be chosen later.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // #remove(number: number): void { this.#waiting = this.#waiting.filter((e) => e.number !== number); }
    /// ```
    fn remove(
        &self,
        number: u64,
    ) {
        // What: `lock` locks the list.
        // Why:  removal must not race the accept loop taking an entry.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const waiting = this.#lock();
        // ```
        let mut waiting: MutexGuard<'_, Vec<Entry>> =
            self.waiting.lock().unwrap_or_else(PoisonError::into_inner);
        // What: `retain` keeps every entry whose number is not this one.
        // Why:  only this task's entry leaves the list.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // waiting.retain((entry) => entry.number !== number);
        // ```
        waiting.retain(|entry| return entry.number != number);
    }

    /// What:
    ///  Ends the connection that has been waiting longest and says it is done.
    /// Why:
    ///  The accept loop needs one closed descriptor to duplicate the reserve into.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // async endLongest(): Promise<boolean>
    /// ```
    pub async fn end_longest(&self) -> bool {
        loop {
            // What: `lock` locks the list.
            // Why:  the entry chosen is taken out under the same lock.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const chosen = (() => { const waiting = this.#lock(); ...
            // ```
            let chosen: Option<(u64, Sender<Sender<()>>)> = {
                // What: `lock` locks the list for this block.
                // Why:  the longest waiting entry is found and removed in one step.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const waiting = this.#lock();
                // ```
                let mut waiting: MutexGuard<'_, Vec<Entry>> =
                    self.waiting.lock().unwrap_or_else(PoisonError::into_inner);
                // What: `min_by_key` finds the entry with the earliest start moment.
                // Why:  that connection has been silent longest.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // let index = -1; let earliest = Infinity;
                // waiting.forEach((entry, at) => { if (entry.since < earliest) { earliest = entry.since; index = at; } });
                // ```
                let found: Option<usize> = waiting
                    .iter()
                    .enumerate()
                    .min_by_key(|(_at, entry)| return entry.since)
                    .map(|(at, _entry)| return at);
                // What: `map` takes the chosen entry out of the list.
                // Why:  no other eviction chooses the same connection.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const entry = index === -1 ? undefined : waiting.splice(index, 1)[0];
                // ```
                found.map(|at| {
                    let entry: Entry = waiting.swap_remove(at);
                    return (entry.number, entry.ending);
                })
            };
            // What: `let Some(...) = ... else` leaves when nothing waits.
            // Why:  the caller learns no silent connection is left to end.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (chosen === undefined) return false;
            // ```
            let Some((_number, ending)) = chosen else {
                return false;
            };
            // What: `oneshot::channel` makes the channel on which the task reports its file closed.
            // Why:  the accept loop must not look for a free place before that file is closed.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const [tell, done] = oneshot();
            // ```
            let (tell, done): (Sender<()>, Receiver<()>) = oneshot::channel();
            // What: `ending.send` wakes the task and hands it the channel to report back.
            // Why:  a task that already ended cannot be told, and the loop chooses the next one.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (!ending.resolve(tell)) continue;
            // ```
            if ending.send(tell).is_err() {
                continue;
            }
            // What: `done.await` waits until the task closed its connection.
            // Why:  the freed descriptor exists before the caller retries its duplication.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // await done;
            // return true;
            // ```
            let _ = done.await;
            return true;
        }
    }
}

/// What:
///  Telling one task to end and removing its entry when it stops waiting.
/// Why:
///  A connection that sent a byte or ended must leave the list.
impl WaitingForAFirstByte {
    /// What:
    ///  Resolves when the service asks this silent connection to end.
    /// Why:
    ///  Its task selects this beside waiting for the peer's first byte.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // async toldToEnd(): Promise<ack | undefined>
    /// ```
    pub async fn told_to_end(&mut self) -> Option<Sender<()>> {
        // What: `as_mut` borrows the receiver without taking it.
        // Why:  the task can await it in a select branch.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const receiver = this.#ending;
        // ```
        let receiver: Option<&mut Receiver<Sender<()>>> = self.ending.as_mut();
        // What: `Some(...)` checks the receiver is still there.
        // Why:  `None` means this notification is already used or absent.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return receiver === undefined ? undefined : (await receiver).value;
        // ```
        return match receiver {
            Some(hearing) => return hearing.await.ok(),
            None => None,
        };
    }
}

/// What:
///  Removing the entry when the task stops waiting.
/// Why:
///  A connection that got its byte or ended is no longer a silent connection.
impl Drop for WaitingForAFirstByte {
    /// What:
    ///  Takes this registration out of the list.
    /// Why:
    ///  The accept loop must not pick a connection that already spoke.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // [Symbol.dispose]() { this.#owner.remove(this.#number); }
    /// ```
    fn drop(&mut self) {
        // What: `remove` takes this registration's entry out.
        // Why:  a finished wait is not chosen for ending.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.#owner.remove(this.#number);
        // ```
        self.owner.remove(self.number);
    }
}

/// What:
///  Waits until a Unix connection has its first byte or EOF,
///  or until the service ends this silent connection.
/// Why:
///  The command and SSH doors use this so a silent connection can be freed
///  and its client told why.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // async function waitForAFirstByte(waiting, connection, within): Promise<FirstByte>
/// ```
pub async fn wait_for_a_first_byte(
    waiting: &mut WaitingForAFirstByte,
    connection: &UnixStream,
    within: Within,
) -> FirstByte {
    // What: `map` turns an allowed length of time into its deadline.
    // Why:  the loop can look again after a spurious readable event under the same bound.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const deadline = within === undefined ? undefined : performance.now() + within;
    // ```
    let deadline: Option<TokioInstant> = within.map(|length| return TokioInstant::now() + length);
    loop {
        // What: `select!` goes on with the first of a notice to end and the socket becoming readable.
        // Why:  a task told to end must not wait for a byte that may never come.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const ready = await Promise.race([waiting.toldToEnd(), connection.readable(deadline)]);
        // ```
        let ready: Result<(), io::Error> = tokio::select! {
            told = waiting.told_to_end() => return FirstByte::Evicted(told),
            ready = readable_within(connection, deadline) => match ready {
                Ok(result) => result,
                Err(_elapsed) => return FirstByte::TimedOut,
            },
        };
        if let Err(problem) = ready {
            return FirstByte::Problem(problem);
        }
        // What: `byte` is the one-byte buffer peeked from the socket.
        // Why:  `MSG_PEEK` reads the byte without taking it from the stream.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let byte = new Uint8Array(1);
        // ```
        let mut byte: u8 = 0;
        // What: `libc::recv` with `MSG_PEEK` and `MSG_DONTWAIT` asks whether a byte stands ready.
        // Why:  a spurious readable event leaves the socket empty and the loop waits again.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const peeked = recv(fd, byte, MSG_PEEK | MSG_DONTWAIT);
        // ```
        // SAFETY: `byte` is one live byte this call writes and reads, and the socket descriptor is open for this borrow.
        let peeked: libc::ssize_t = unsafe {
            libc::recv(
                connection.as_raw_fd(),
                (&mut byte as *mut u8).cast::<libc::c_void>(),
                1,
                libc::MSG_PEEK | libc::MSG_DONTWAIT,
            )
        };
        if peeked > 0 {
            return FirstByte::Arrived;
        }
        if peeked == 0 {
            return FirstByte::Closed;
        }
        // What: `last_os_error` turns the failure into an `io::Error`.
        // Why:  an empty queue is waited for again and any other failure is reported.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const problem = lastSystemError();
        // ```
        let problem: io::Error = io::Error::last_os_error();
        if matches!(
            problem.raw_os_error(),
            Some(libc::EAGAIN | libc::EINTR)
        ) {
            continue;
        }
        return FirstByte::Problem(problem);
    }
}

/// What:
///  Waits until a program on TCP has its first byte or EOF,
///  or until the service ends this silent connection.
/// Why:
///  A program may keep a connection open and speak much later,
///  but a lost reserve must still be able to end its wait and tell it why.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // async function waitForAFirstByteOnAProgram(waiting, connection): Promise<FirstByte>
/// ```
pub async fn wait_for_a_first_byte_on_a_program(
    waiting: &mut WaitingForAFirstByte,
    connection: &TcpStream,
) -> FirstByte {
    let mut one: [u8; 1] = [0; 1];
    return tokio::select! {
        told = waiting.told_to_end() => FirstByte::Evicted(told),
        peeked = connection.peek(&mut one) => match peeked {
            Ok(0) => FirstByte::Closed,
            Ok(_) => FirstByte::Arrived,
            Err(problem) => FirstByte::Problem(problem),
        },
    };
}

/// What:
///  Waits until a socket is readable,
///  or until a deadline passes.
/// Why:
///  Both a bounded door and an unbounded one use one wait shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // async function readableWithin(connection, deadline): Promise<Result<void, Timeout>>
/// ```
async fn readable_within(
    connection: &UnixStream,
    deadline: Option<TokioInstant>,
) -> Result<io::Result<()>, tokio::time::error::Elapsed> {
    // What: `let Some(deadline) = deadline else` leaves the unbounded wait when there is no deadline.
    // Why:  programs and SSH programs may speak much later and are not cut by this bound.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (deadline === undefined) return connection.readable();
    // ```
    let Some(deadline) = deadline else {
        return Ok(connection.readable().await);
    };
    // What: `timeout_at` stops the wait at the deadline.
    // Why:  the command door refuses a connection that waited too long.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return withTimeout(connection.readable(), deadline);
    // ```
    return tokio::time::timeout_at(deadline, connection.readable()).await;
}

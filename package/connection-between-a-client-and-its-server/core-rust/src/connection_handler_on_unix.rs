//! What:
//!  The handler shape of a Unix listener,
//!  waiting until a client is queued,
//!  and winning a lost reserve back.
//! Why:
//!  The listener hands every client to a handler and frees a full table's place by ending a silent client.

/// What:
///     One open file kept in reserve for a full file table.
/// Why:
///     The shared library wins the reserve back after another open took its freed number.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { OpenFileInReserve } from '@monochromatic-dev/open-file-kept-in-reserve/ts';
/// ```
use monochromatic_open_file_kept_in_reserve::OpenFileInReserve;
/// A value that answers once later.
/// What:
///     `Future` is the trait of a value still to be produced;
///     here it is the reserve library's recovery.
/// Why:
///     The reserve library's `win_back` is async,
/// and the accepting thread polls it once to its answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: Promise.
/// ```
use std::future::Future;
/// The standard library's input and output.
/// What:
///     `io` is the module whose `Result` carries a read or write failure.
/// Why:
///     `poll` can fail.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: `Error`.
/// ```
use std::io;
/// The number behind an open descriptor.
/// What:
///     `AsRawFd` lends the kernel's number for a file.
///     Its sibling is `AsFd`,
/// which lends the descriptor as a handle.
/// Why:
///     `poll` watches the listening socket's number until a client waits on it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a number from `fs.openSync`.
/// ```
use std::os::fd::AsRawFd;
/// A socket that waits for connections.
/// What:
///     `UnixListener` is a socket bound to an address that hands out connections.
/// Why:
///     Waiting for a client watches the listener's descriptor.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { createServer } from 'node:net';
/// ```
use std::os::unix::net::UnixListener;
/// What:
///     `Context` ties a polled future to the waker it would wake;
///     `Poll` is its answer so far,
///     ready with a value or pending;
///     `Waker` is the handle it would wake.
/// Why:
///     The accepting thread polls the reserve library's always-ready recovery future once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: the promise executor's resolve and the promise's state.
/// ```
use std::task::{
    Context,
    Poll,
    Waker,
};

/// What:
///     One end of a conversation between the client and the server.
/// Why:
///     A handler runs one accepted connection.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Connection } from './connection_on_unix.ts';
/// ```
use crate::connection_on_unix::Connection;
/// What:
///     The handle another thread keeps to stop the accepting.
/// Why:
///     Waiting ends when a stop is asked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Stop } from './connection_stop_on_unix.ts';
/// ```
use crate::connection_stop_on_unix::Stop;
/// The writer of a server's own lines.
/// What:
///     `writeLine` writes one line on standard error.
/// Why:
///     A reserve that cannot be won back is worth a line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { writeLine } from './lines_written_to_standard_error.ts';
/// ```
use crate::lines_written_to_standard_error::write_line;

/// What:
///     Runs one accepted connection and,
///     when asked,
///     ends the client that has said nothing longest.
/// Why:
///     A server whose file table is full wins a lost reserve back by ending its longest silent client,
///     and the listener knows no program's protocol to choose that client.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface ConnectionHandler { handle(connection: Connection): void; endLongestSilent(): boolean; }
/// ```
pub trait ConnectionHandler: Send + Sync + 'static {
    /// What:
    ///     Runs `connection` on this handler's own handler thread.
    /// Why:
    ///     Every accepted client is the caller's to serve.
    fn handle(
        &self,
        connection: Connection,
    );

    /// What:
    ///     Ends the client that has said nothing longest and answers whether one was ended.
    /// Why:
    ///     The listener frees a full table's place to win its reserve back,
    ///     and a handler with no silent client answers false.
    fn end_longest_silent(&self) -> bool {
        return false;
    }
}

/// What:
///     Gives one plain closure the handler shape,
///     with no silent client to end.
/// Why:
///     A server that tracks silent connections writes its own handler,
///     and every other caller still passes one closure.
pub(crate) struct ClosureHandler<F> {
    /// The closure that serves one connection.
    pub(crate) handle: F,
}

/// What:
///     Runs the wrapped closure on each connection.
/// Why:
///     `serve` keeps its closure parameter's type inferred through this wrapper.
impl<F> ConnectionHandler for ClosureHandler<F>
where
    F: Fn(Connection) + Send + Sync + 'static,
{
    /// Runs the closure on the connection.
    fn handle(
        &self,
        connection: Connection,
    ) {
        (self.handle)(connection);
    }
}

/// What:
///     Waits until a client is queued on `socket` or `stop` is asked.
/// Why:
///     An accept takes an open file even while nobody comes,
///     so the reserve is given up only once a client waits.
pub(crate) fn wait_until_a_client_waits(
    socket: &UnixListener,
    stop: &Stop,
) -> io::Result<()> {
    // `pollfd` tells the kernel which descriptor to watch and which event it should report.
    let mut descriptor = libc::pollfd {
        fd: socket.as_raw_fd(),
        events: libc::POLLIN,
        revents: 0,
    };
    loop {
        // A stop asked before the wait ends the loop at once.
        if stop.asked.load(std::sync::atomic::Ordering::SeqCst) {
            return Ok(());
        }
        // SAFETY: `descriptor` names this live listener socket and `poll` reads only its own fields.
        let ready: libc::c_int = unsafe { libc::poll(&raw mut descriptor, 1, -1) };
        if ready > 0 {
            return Ok(());
        }
        if ready < 0 {
            // What: `last_os_error` turns the kernel's refusal into an `io::Error`.
            // Why:  a signal that interrupted the wait must ask again.
            let problem: io::Error = io::Error::last_os_error();
            if problem.raw_os_error() == Some(libc::EINTR) {
                continue;
            }
            return Err(problem);
        }
    }
}

/// What:
///     Wins a lost reserve back,
///     ending the handler's longest silent connection while the table stays full.
/// Why:
///     A lost reserve must stand again before the next client is taken.
pub(crate) fn win_the_reserve_back(
    reserve: &OpenFileInReserve,
    handler: &dyn ConnectionHandler,
) -> bool {
    // What: `win_back` is an async call whose callback is already ready, so one poll finishes it.
    // Why:  the accepting thread is synchronous and waits for the library's recovery once.
    let mut winning = std::pin::pin!(
        reserve.win_back(|| return std::future::ready(handler.end_longest_silent()))
    );
    // `Context` carries the waker the future would use; an always-ready future never wakes.
    let mut context: Context<'_> = Context::from_waker(Waker::noop());
    return match winning.as_mut().poll(&mut context) {
        // `Ok(won)` says whether a reserve is held now.
        Poll::Ready(Ok(won)) => won,
        // A failure other than a full table is a line the caller must read.
        Poll::Ready(Err(problem)) => {
            write_line(&format!("the reserve could not be won back: {problem}"));
            false
        }
        // Every future this closure makes is already ready, so a pending wait never happens.
        Poll::Pending => unreachable!("the reserve callback answers without waiting"),
    };
}

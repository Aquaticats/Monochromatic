//! What:
//! Reads the first request head of a program within a bound,
//! and hands the bytes to `hyper` again.
//! Why:
//! A program that says nothing or stops in the middle must hear one line and lose its place,
//! and `hyper` must see what it already sent.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // const head = await Promise.race([readHead(socket), timeout(WAITING_LIMIT)]);
//! // hyper.serveConnection(new Replayed(head, socket));
//! ```

/// What:
/// Input and output failures and a cursor over the bytes already read.
/// Why:
/// Reading the first request head has a bound,
/// and its bytes are then handed on to `hyper`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `Error` and a position in a `Uint8Array`.
/// ```
use std::io::{
    self,
    Cursor,
};

/// What:
/// A pinned value and the task that polls it.
/// Why:
/// A stream that replays bytes before the connection implements two async traits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: promises are polled by the runtime.
/// ```
use std::pin::Pin;

/// What:
/// The parts a poll receives from the runtime.
/// Why:
/// The replaying stream answers polls of reads and writes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: the runtime drives async functions.
/// ```
use std::task::{
    Context,
    Poll,
};

/// What:
/// The number and reason of an HTTP answer.
/// Why:
/// The timeout answer names its status in the standard words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `new Response(null, { status: 408 }).status`.
/// ```
use hyper::StatusCode;

/// What:
/// Reading and writing on a connection.
/// Why:
/// The first request is read with a bound and the timeout line is written on the same connection.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: Readable and Writable streams.
/// ```
use tokio::{
    io::{
        AsyncRead,
        AsyncReadExt,
        AsyncWrite,
        AsyncWriteExt,
        ReadBuf,
    },
    net::TcpStream,
};

/// What:
/// How long a connection may say nothing before its door answers it.
/// Why:
/// A program that says nothing must not hold its task and the service for ever.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { WAITING_LIMIT } from './how_busy_it_is.ts';
/// ```
use crate::passing_requests_on::how_busy_it_is::WAITING_LIMIT;

/// What:
/// Writes a line beside the answer.
/// Why:
/// A reader that has gone away must not end the program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { remark } from '../telling_the_person/lines_for_a_person.ts';
/// ```
use crate::telling_the_person::lines_for_a_person::remark;

/// What:
/// How many bytes of the first request head are read before `hyper` takes over,
/// in bytes.
/// Why:
/// One CONNECT line with its headers fits well under this,
/// and a program that sends more cannot make the service buffer it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LONGEST_FIRST_HEAD = 16 * 1024;
/// ```
pub(super) const LONGEST_FIRST_HEAD: usize = 16 * 1024;

/// What:
/// Bytes that were already read from a connection before `hyper` reads the rest.
/// Why:
/// The first request head is read with a bound,
/// and `hyper` must see those bytes before it reads from the connection itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Replayed { head = new Cursor(headBytes); connection = socket; }
/// ```
pub(super) struct Replayed {
    /// The bytes read from the connection beforehand.
    head: Cursor<Vec<u8>>,
    /// The connection that carries the rest.
    connection: TcpStream,
}

/// What:
/// A stream that replays bytes and then continues with its connection.
/// Why:
/// `hyper` takes its connection as one value with both async traits.
impl Replayed {
    /// What:
    /// Puts the bytes read beforehand before the connection.
    /// Why:
    /// The connection has already given those bytes up.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function newReplayed(head: Uint8Array, connection: Socket): Replayed
    /// ```
    pub(super) fn new(
        head: Vec<u8>,
        connection: TcpStream,
    ) -> Replayed {
        return Replayed {
            head: Cursor::new(head),
            connection,
        };
    }
}

/// What:
/// Reading the bytes that were read beforehand first,
/// and then the connection.
/// Why:
/// `hyper` reads the request head from this,
/// without knowing it was read already.
impl AsyncRead for Replayed {
    /// Reads from the saved bytes while any are left,
    /// then from the connection.
    fn poll_read(
        self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &mut ReadBuf<'_>,
    ) -> Poll<io::Result<()>> {
        let this = self.get_mut();
        let saved: u64 = this
            .head
            .get_ref()
            .len()
            .try_into()
            .expect("a list of bytes has a length that fits in u64");
        if this.head.position() < saved {
            return Pin::new(&mut this.head).poll_read(cx, buf);
        }
        return Pin::new(&mut this.connection).poll_read(cx, buf);
    }
}

/// What:
/// Writing straight to the connection.
/// Why:
/// The answer of the service does not come out of the saved bytes.
impl AsyncWrite for Replayed {
    /// Writes to the connection.
    fn poll_write(
        self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &[u8],
    ) -> Poll<io::Result<usize>> {
        return Pin::new(&mut self.get_mut().connection).poll_write(cx, buf);
    }

    /// Flushes the connection.
    fn poll_flush(
        self: Pin<&mut Self>,
        cx: &mut Context<'_>,
    ) -> Poll<io::Result<()>> {
        return Pin::new(&mut self.get_mut().connection).poll_flush(cx);
    }

    /// Closes the writing side of the connection.
    fn poll_shutdown(
        self: Pin<&mut Self>,
        cx: &mut Context<'_>,
    ) -> Poll<io::Result<()>> {
        return Pin::new(&mut self.get_mut().connection).poll_shutdown(cx);
    }
}

/// What:
/// Reads the first request head until its empty line,
/// or until it is too long.
/// Why:
/// A program that says nothing must not hold its connection for ever,
/// and what it sent before then is still needed by `hyper`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function readFirstHead(connection: Socket): Promise<Uint8Array>
/// ```
pub(super) async fn read_first_head(connection: &mut TcpStream) -> io::Result<Vec<u8>> {
    let mut head: Vec<u8> = Vec::new();
    let mut piece: [u8; 1024] = [0; 1024];
    while head.len() < LONGEST_FIRST_HEAD {
        let read: usize = connection.read(&mut piece).await?;
        if read == 0 {
            break;
        }
        head.extend_from_slice(&piece[..read]);
        // The empty line can begin in the last three bytes of what stood here before.
        let new_part: usize = head.len().saturating_sub(read + 3);
        if head[new_part..]
            .windows(4)
            .any(|four| return four == b"\r\n\r\n")
        {
            break;
        }
    }
    return Ok(head);
}

/// What:
/// Tells a program that its request arrived too slowly,
/// and closes its connection.
/// Why:
/// A program must read one plain line instead of nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function answerTooSlow(connection: Socket): Promise<void>
/// ```
pub(super) async fn answer_too_slow(connection: &mut TcpStream) {
    let body: String = format!(
        "secret: the request did not arrive within {} seconds\n",
        WAITING_LIMIT.as_secs()
    );
    let answer: String = format!(
        "HTTP/1.1 {}\r\nContent-Type: text/plain; charset=utf-8\r\nConnection: close\r\nContent-Length: {}\r\n\r\n{body}",
        StatusCode::REQUEST_TIMEOUT,
        body.len()
    );
    if let Err(problem) = connection.write_all(answer.as_bytes()).await {
        remark(&format!("a timeout answer could not be sent: {problem}"));
    }
    if let Err(problem) = connection.shutdown().await {
        remark(&format!(
            "a timeout answer could not close the connection: {problem}"
        ));
    }
}

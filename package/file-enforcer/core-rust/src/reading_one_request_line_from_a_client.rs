//! What:
//!  Reads one request line from a client while the server runs,
//!  and leaves once the server has asked to end.
//! Why:
//!  Keeping the read loop out of `server_connection` keeps that file under the code line limit,
//!  and the timeout lets an idle handler leave when the server ends without closing a silent client early.

/// What:
///  The reading interface whose buffer is filled and consumed one request at a time.
/// Why:
///  The reader keeps bytes that have not made a complete line across a timeout.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `Readable`.
/// ```
use std::io::BufRead;
/// What:
///  The buffered reader around the shared connection.
/// Why:
///  It holds the bytes read from the client between calls.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { BufReader } from './std-io.ts';
/// ```
use std::io::BufReader;
/// What:
///  The ordering constant for the shutdown flag.
/// Why:
///  A timeout checks the flag another thread set.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No 1:1 equivalent: JavaScript runs one thread on a value.
/// ```
use std::sync::atomic::Ordering;
/// What:
///  A length of time.
/// Why:
///  It names how long one wait for bytes lasts before the shutdown flag is checked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: milliseconds as a number.
/// ```
use std::time::Duration;

/// What:
///  The state shared by every connection thread.
/// Why:
///  The read loop asks the shared shutdown flag whether the server is ending.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Shared } from './server.ts';
/// ```
use crate::server::Shared;
/// What:
///  One end of a conversation with a client.
/// Why:
///  The reader works on the connection the shared listener handed the handler.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Connection } from 'connection-between-a-client-and-its-server/connection';
/// ```
use connection_between_a_client_and_its_server::connection::Connection as SharedConnection;

/// What:
///  How long a handler waits for the next bytes of a request before it asks whether the server is ending.
/// Why:
///  A client that says nothing may speak later,
///  so the timeout does not close its connection;
///  it lets the handler leave when the server ends instead of holding the shared listener's join.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const READ_CHECK_INTERVAL = 100;
/// ```
pub(crate) const READ_CHECK_INTERVAL: Duration = Duration::from_millis(100);

/// What:
///  Whether `byte` ends a line in the protocol.
/// Why:
///  Both line endings are stripped before the JSON text is parsed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isLineEnd = (byte: number) => byte === 10 || byte === 13;
/// ```
fn is_line_end(byte: &u8) -> bool {
    return *byte == b'\n' || *byte == b'\r';
}

/// What:
///  Whether `byte` is the newline that ends a request line.
/// Why:
///  Finding it says how much of the buffer makes one whole line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isNewline = (byte: number) => byte === 10;
/// ```
fn is_newline(byte: &u8) -> bool {
    return *byte == b'\n';
}

/// What:
///  Removes trailing line endings from `line`.
/// Why:
///  The parser receives the same text `BufRead::lines` gave it before.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function stripLineEnds(line: Uint8Array): void { while (line.length && isLineEnd(line.at(-1)!)) line.pop(); }
/// ```
fn strip_line_ends(line: &mut Vec<u8>) {
    while line.last().is_some_and(is_line_end) {
        line.pop();
    }
}

/// What:
///  Reads one request line while the server runs,
///  and answers nothing once the server has asked to end.
/// Why:
///  A timeout only checks the shutdown flag and keeps the partial line,
///  so a silent client still keeps its connection until the server ends.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readRequestLine(reader: BufReader<Connection>, shutdown: AtomicBool): string | undefined;
/// ```
pub(crate) fn read_request_line(
    reader: &mut BufReader<SharedConnection>,
    shared: &Shared,
) -> Option<String> {
    // The bytes read so far for this one line;
    // a timeout keeps them until the rest arrives.
    let mut line: Vec<u8> = Vec::new();
    loop {
        let available = match reader.fill_buf() {
            Ok(available) => available,
            Err(error) if error.kind() == std::io::ErrorKind::Interrupted => continue,
            Err(error)
                if error.kind() == std::io::ErrorKind::WouldBlock
                    || error.kind() == std::io::ErrorKind::TimedOut =>
            {
                if shared.shutdown.load(Ordering::SeqCst) {
                    return None;
                }
                continue;
            }
            Err(_) => return None,
        };
        if available.is_empty() {
            if line.is_empty() {
                return None;
            }
            strip_line_ends(&mut line);
            return String::from_utf8(line).ok();
        }
        let newline = available.iter().position(is_newline);
        let take = match newline {
            Some(index) => index + 1,
            None => available.len(),
        };
        line.extend_from_slice(&available[..take]);
        reader.consume(take);
        if newline.is_some() {
            strip_line_ends(&mut line);
            return String::from_utf8(line).ok();
        }
    }
}

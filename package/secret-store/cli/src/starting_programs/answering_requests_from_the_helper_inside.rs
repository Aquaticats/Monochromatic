//! What:
//! Answers the requests that the other helper hands to the helper inside the container.
//! Why:
//! Only a process in the container's network can reach another container by its name.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // One connection per request, answered from inside the container's network.
//! ```

/// What:
/// The standard library's part for reading and writing.
/// Why:
/// A request is one line read and one socket or sentence written back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: streams.
/// ```
use std::io::{
    self,
    Read,
    Write,
};

/// What:
/// Addresses of connections.
/// Why:
/// A site's name is looked up and connected to from inside the container.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { connect } from 'node:net';
/// ```
use std::net::{
    SocketAddr,
    TcpStream,
    ToSocketAddrs,
};

/// What:
/// A borrowed number of an open file.
/// Why:
/// The socket of a reached site is handed back to the other helper.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a number.
/// ```
use std::os::fd::AsFd;

/// What:
/// A connection within this computer.
/// Why:
/// One request from the other helper arrives over it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Socket } from 'node:net';
/// ```
use std::os::unix::net::UnixStream;

/// What:
/// A length of time.
/// Why:
/// A connection attempted from inside cannot wait for ever.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // A number of milliseconds.
/// ```
use std::time::Duration;

/// What:
/// The largest message between the helpers.
/// Why:
/// A request's line is read up to that many bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { LONGEST_INNER_MESSAGE } from './limits_of_the_door.ts';
/// ```
use crate::starting_programs::limits_of_the_door::LONGEST_INNER_MESSAGE;

/// What:
/// The parser of a site's name and port.
/// Why:
/// A line from the other helper names the site and port to reach.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SiteAtTheDoor, parseSite } from './a_site_at_the_door.ts';
/// ```
use crate::starting_programs::a_site_at_the_door::{
    SiteAtTheDoor,
    parse_site,
};

/// What:
/// The one plain line every refused connection at the door gets.
/// Why:
/// A request refused for want of a thread answers the other helper with it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { REFUSAL_SENTENCE } from './a_request_at_the_door.ts';
/// ```
use crate::starting_programs::a_request_at_the_door::REFUSAL_SENTENCE;

/// What:
/// Sending sockets and messages between the helpers.
/// Why:
/// The reached site's socket goes back over the request's connection.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { sendSockets } from './sockets_and_mounts_between_namespaces.ts';
/// ```
use crate::starting_programs::sockets_and_mounts_between_namespaces::send_sockets;
/// What:
/// Starts a thread for one request from the other helper.
/// Why:
/// The helper inside reads its site and connects to it while other requests go on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function answerTheRequestOnItsOwnThread(request: Socket, waiting: Duration): void;
/// ```
pub(super) fn answer_the_request_on_its_own_thread(
    mut request: UnixStream,
    waiting: Duration,
) {
    // What:
    // A second handle on this request's connection for the thread that serves it.
    // Why:
    // When no thread can be started, this handle still tells the other helper.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const workerRequest = request.dup();
    // ```
    let mut worker_request: UnixStream = match request.try_clone() {
        Ok(clone) => clone,
        Err(_problem) => {
            let _ = request.write_all(format!("E{REFUSAL_SENTENCE}\n").as_bytes());
            return;
        }
    };
    // What:
    // The result of starting the thread.
    // Why:
    // A refused thread is one refused request,
    // never a panic that ends the helper.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const spawned = thread.trySpawn(() => answerRequestFromInside(workerRequest, waiting));
    // ```
    let spawned = std::thread::Builder::new().spawn(move || {
        let _ = answer_request_from_inside(&mut worker_request, waiting);
    });
    if spawned.is_err() {
        let _ = request.write_all(format!("E{REFUSAL_SENTENCE}\n").as_bytes());
    }
}

/// What:
/// Answers one request over the connection that belongs to it.
/// Why:
/// The helper inside reads its site,
/// connects from inside the container,
/// and sends the socket or the failure back over the same connection.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function answerRequestFromInside(request: Socket, waiting: Duration): Promise<void>;
/// ```
fn answer_request_from_inside(
    request: &mut UnixStream,
    waiting: Duration,
) -> io::Result<()> {
    let Some(line): Option<String> = read_one_line(request, LONGEST_INNER_MESSAGE)? else {
        return Ok(());
    };
    // What:
    // The site and port without its line break.
    // Why:
    // It goes to name lookup and to the connection.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const authority = line.trimEnd();
    // ```
    let authority_text: String = line.trim_end().to_owned();
    // What:
    // The connection made from inside the container.
    // Why:
    // It reaches other containers and sites as the container does.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const result = await connectInside(authority, waiting);
    // ```
    let made: Result<TcpStream, String> = connect_inside(&authority_text, waiting);
    match made {
        Ok(stream) => {
            // What:
            // The other side may have stopped waiting and closed this connection.
            // Why:
            // A late answer goes nowhere, and this request is done either way.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // try { sendMessage(request, 'C', [stream]); } catch { /* late answer */ }
            // ```
            let _ = send_sockets(request, b"C", &[stream.as_fd()]);
        }
        Err(problem) => {
            // What:
            // A closed other side throws the failure away.
            // Why:
            // Nobody waits for this answer any more.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // try { write(request, 'E' + problem); } catch { /* late answer */ }
            // ```
            let _ = request.write_all(format!("E{problem}\n").as_bytes());
        }
    }
    return Ok(());
}

/// What:
/// Reads one line from the connection between the helpers.
/// `None` means that the other side closed it.
/// Why:
/// The other helper asks one site at a time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function readOneLine(channel: Socket, longest: number): Promise<string | undefined>;
/// ```
fn read_one_line(
    channel: &mut UnixStream,
    longest: usize,
) -> io::Result<Option<String>> {
    // What:
    // The bytes of the line read so far.
    // Why:
    // The line ends with a line break.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const line = [];
    // ```
    let mut line: Vec<u8> = Vec::new();
    // What:
    // One byte at a time, so no following line is lost.
    // Why:
    // The same connection carries every following site.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const one = Buffer.alloc(1);
    // ```
    let mut one = [0u8; 1];
    loop {
        match channel.read(&mut one) {
            Ok(0) => {
                if line.is_empty() {
                    return Ok(None);
                }
                return Err(io::Error::new(
                    io::ErrorKind::UnexpectedEof,
                    "the other helper ended in the middle of a request",
                ));
            }
            Ok(_) => {
                line.push(one[0]);
                if line.len() > longest {
                    return Err(io::Error::new(
                        io::ErrorKind::InvalidData,
                        format!("a request from the other helper is longer than {longest} bytes"),
                    ));
                }
                if one[0] == b'\n' {
                    // What:
                    // The line as text.
                    // Why:
                    // A site and port are text.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // return new TextDecoder().decode(line);
                    // ```
                    let text: String = String::from_utf8(line).map_err(|problem| {
                        return io::Error::new(
                            io::ErrorKind::InvalidData,
                            format!("a request from the other helper is not text: {problem}"),
                        );
                    })?;
                    return Ok(Some(text));
                }
            }
            Err(problem) if problem.kind() == io::ErrorKind::Interrupted => {}
            Err(problem) => return Err(problem),
        }
    }
}

/// What:
/// Connects to a site from inside the container's network.
/// Why:
/// Name lookup uses the container's names and hosts files,
/// so nothing on this computer answers for it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function connectInside(authority: string, waiting: Duration): Promise<Socket>;
/// ```
fn connect_inside(
    authority_text: &str,
    waiting: Duration,
) -> Result<TcpStream, String> {
    // What:
    // The site and port checked in the door's own form.
    // Why:
    // Its host is already without brackets,
    // which name lookup needs for an address.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const site = parseSite(authorityText);
    // ```
    let site: SiteAtTheDoor = parse_site(authority_text).map_err(|problem| {
        return format!("the site {authority_text} is not a valid name and port: {problem}");
    })?;
    // What:
    // The port to reach.
    // Why:
    // A connection needs a port.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const port = site.port;
    // ```
    let port: u16 = site.port();
    // What:
    // The name or address to look up.
    // Why:
    // The container's name files answer for this name,
    // and an address in brackets is given without them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const host = site.host;
    // ```
    let host: &str = site.host();
    // What:
    // The addresses that name lookup gave.
    // Why:
    // A name can have several addresses, and one may not answer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const addresses = await dns.lookup(host, { all: true, port });
    // ```
    let addresses: Vec<SocketAddr> = (host, port)
        .to_socket_addrs()
        .map_err(|problem| {
            return format!("{authority_text} cannot be looked up inside the container: {problem}");
        })?
        .collect();
    if addresses.is_empty() {
        return Err(format!(
            "{authority_text} has no address inside the container"
        ));
    }
    // What:
    // The last connection failure.
    // Why:
    // When every address fails, its error says what was wrong.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let lastProblem;
    // ```
    let mut last_problem: Option<io::Error> = None;
    for address in addresses {
        match TcpStream::connect_timeout(&address, waiting) {
            Ok(stream) => return Ok(stream),
            Err(problem) => last_problem = Some(problem),
        }
    }
    return Err(match last_problem {
        Some(problem) => {
            format!("{authority_text} cannot be reached from inside the container: {problem}")
        }
        None => format!("{authority_text} has no address inside the container"),
    });
}

/// What:
/// The tests of this file,
/// which are built only for testing.
/// Why:
/// They are kept in a file of their own beside this one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // answering_requests_from_the_helper_inside.unit.test.ts
/// ```
#[cfg(test)]
#[path = "answering_requests_from_the_helper_inside_tests.rs"]
mod tests;

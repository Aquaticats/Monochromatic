//! What:
//! Reads one request from a program and asks the service about its site.
//! Why:
//! The door passes a site in the rules to the service,
//! and a site outside them is reached from inside the network of the container.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! async function readRequest(program: Socket): Promise<string>;
//! ```

/// What:
/// The standard library's part for reading and writing.
/// Why:
/// Connections can break off or take too long.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: Error.
/// ```
use std::io::{
    self,
    Read,
    Write,
};

/// What:
/// An address with its port.
/// Why:
/// The service listens at `127.0.0.1` and the port chosen for it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a `URL` or `{ host, port }`.
/// ```
use std::net::{
    SocketAddr,
    TcpStream,
};

/// What:
/// A connection that can be closed in one direction.
/// Why:
/// When one side has sent all it has,
/// the other side hears of it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `socket.end()`.
/// ```
use std::net::Shutdown;

/// What:
/// A length of time.
/// Why:
/// A request that never comes cannot hold a connection for ever.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // A number of milliseconds.
/// ```
use std::time::{
    Duration,
    Instant,
};

/// What:
/// The longest request the door reads.
/// Why:
/// A request that is refused is read to the same bound as one that is answered.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { LONGEST_REQUEST } from './limits_of_the_door.ts';
/// ```
use crate::starting_programs::limits_of_the_door::LONGEST_REQUEST;

/// What:
/// The checked site and port.
/// Why:
/// Its parts are parsed in a file of their own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SiteAtTheDoor, parseSite } from './a_site_at_the_door.ts';
/// ```
pub use crate::starting_programs::a_site_at_the_door::SiteAtTheDoor;
/// What:
/// The function that checks a site and port from the door's request.
/// Why:
/// The request is taken apart strictly before it reaches the service.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { parseSite } from './a_site_at_the_door.ts';
/// ```
use crate::starting_programs::a_site_at_the_door::parse_site;

/// What:
/// The answer of the service to one question.
/// Why:
/// `200` goes through the service,
/// `421` is reached from inside the container,
/// and every other answer becomes a refusal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AnswerOfService = { kind: 'in-the-rules'; stream: Socket } | { kind: 'not-in-the-rules' } | { kind: 'other'; status: string };
/// ```
#[derive(Debug)]
pub enum AnswerOfService {
    /// The site is in the rules and the connection goes to the service.
    InTheRules(
        /// The connection that has already accepted the tunnel.
        TcpStream,
    ),
    /// The service says this site is not in the rules.
    NotInTheRules,
    /// The service answered with another status.
    Other(
        /// The first line of its answer,
        /// in words.
        String,
    ),
}

/// What:
/// Reads the beginning of one request until its headers end.
/// Gives back `None` when the program closed the connection before sending anything.
/// Why:
/// Only the first request line is needed to decide where it goes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function readHeaders(stream: Socket, longest: number, waiting: Duration): Promise<Uint8Array | undefined>;
/// ```
pub fn read_headers(
    stream: &mut TcpStream,
    longest: usize,
    waiting: Duration,
) -> Result<Option<Vec<u8>>, String> {
    // What:
    // Puts a deadline on every read from the connection.
    // Why:
    // A program that says nothing must not hold the door open.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // stream.setTimeout(waiting);
    // ```
    stream
        .set_read_timeout(Some(waiting))
        .map_err(|problem| return format!("cannot set a time limit: {problem}"))?;
    // What:
    // The bytes read so far.
    // Why:
    // The first line and the headers are read once.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const head = [];
    // ```
    let mut head: Vec<u8> = Vec::new();
    // What:
    // One byte at a time, so nothing after the headers is taken from the program.
    // Why:
    // What follows belongs to the site, not to the door.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const one = Buffer.alloc(1);
    // ```
    let mut one = [0u8; 1];
    loop {
        // What:
        // `read` waits for one byte or for the deadline.
        // Why:
        // Every failure here becomes an answer in words.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const got = await new Promise((resolve) => stream.once('readable', () => resolve(stream.read(1))));
        // ```
        match stream.read(&mut one) {
            Ok(0) => {
                if head.is_empty() {
                    return Ok(None);
                }
                return Err(String::from(
                    "the request ended before its headers were complete",
                ));
            }
            Ok(_) => {
                // What:
                // Adds the byte to the head.
                // Why:
                // Its end is the empty line after the headers.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // head.push(one[0]);
                // ```
                head.push(one[0]);
                if head.len() > longest {
                    return Err(format!("the request head is longer than {longest} bytes"));
                }
                if head.ends_with(b"\r\n\r\n") {
                    return Ok(Some(head));
                }
            }
            Err(problem) if problem.kind() == io::ErrorKind::Interrupted => {}
            Err(problem) if problem.kind() == io::ErrorKind::WouldBlock => {
                return Err(format!(
                    "the request did not arrive within {} seconds",
                    waiting.as_secs()
                ));
            }
            Err(problem) if problem.kind() == io::ErrorKind::TimedOut => {
                return Err(format!(
                    "the request did not arrive within {} seconds",
                    waiting.as_secs()
                ));
            }
            Err(problem) => return Err(format!("the request could not be read: {problem}")),
        }
    }
}

/// What:
/// Reads the site and port from the first line of a CONNECT request.
/// Why:
/// Any other request is refused here and never reaches the service.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function askedSite(head: Uint8Array): SiteAtTheDoor;
/// ```
pub fn asked_site(head: &[u8]) -> Result<SiteAtTheDoor, String> {
    // What:
    // The whole request head as text.
    // Why:
    // HTTP request lines and header names are text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const text = new TextDecoder().decode(head);
    // ```
    let Ok(text) = std::str::from_utf8(head) else {
        return Err(String::from("the request is not plain HTTP text"));
    };
    // What:
    // The first line of the request.
    // Why:
    // It holds the method and the site.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const firstLine = text.split('\r\n')[0];
    // ```
    let first_line: &str = text.split("\r\n").next().unwrap_or_default();
    // What:
    // An iterator over the words of the first line.
    // Why:
    // The method, the target and the version are separated by spaces.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const words = firstLine.split(' ');
    // ```
    let mut words = first_line.split_whitespace();
    // What:
    // The method of the request.
    // Why:
    // Only CONNECT may use the door.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const method = words.next();
    // ```
    let Some(method) = words.next() else {
        return Err(String::from("the request has no method"));
    };
    // What:
    // The site and port that the request names.
    // Why:
    // The door asks the service about this one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const target = words.next();
    // ```
    let Some(target) = words.next() else {
        return Err(String::from("the request does not name a site"));
    };
    // What:
    // The version of HTTP.
    // Why:
    // A request without an HTTP version is not an HTTP request.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const version = words.next();
    // ```
    let Some(version) = words.next() else {
        return Err(String::from("the request has no HTTP version"));
    };
    if words.next().is_some() {
        return Err(String::from("the request line has more than three words"));
    }
    if !version.starts_with("HTTP/") {
        return Err(String::from("the request is not an HTTP request"));
    }
    if method != "CONNECT" {
        return Err(format!(
            "the door only accepts CONNECT requests, not {method}"
        ));
    }
    // What:
    // The target checked and kept in its parts.
    // Why:
    // A malformed site or port is refused here and never reaches the service.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return parseSite(target);
    // ```
    return parse_site(target);
}

/// What:
/// Writes one HTTP answer to a program.
/// `sentence` is the body of a refusal and `None` for a tunnel.
/// Why:
/// A refusal explains in words what is wrong.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function writeAnswer(program: Socket, status: number, phrase: string, sentence?: string): Promise<void>;
/// ```
pub fn write_an_answer(
    program: &mut TcpStream,
    status: u16,
    phrase: &str,
    sentence: Option<&str>,
) -> io::Result<()> {
    // What:
    // The whole answer as text.
    // Why:
    // The door sends it in one piece.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let answer = `HTTP/1.1 ${status} ${phrase}\r\n`;
    // ```
    let mut answer: String = format!("HTTP/1.1 {status} {phrase}\r\n");
    if let Some(words) = sentence {
        // What:
        // The body ends with a line break.
        // Why:
        // A program that prints it sees a complete line.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const body = words + '\n';
        // ```
        let body: String = format!("{words}\n");
        answer.push_str("Content-Type: text/plain; charset=utf-8\r\n");
        answer.push_str(&format!("Content-Length: {}\r\n", body.len()));
        answer.push_str("Connection: close\r\n\r\n");
        answer.push_str(&body);
    } else {
        answer.push_str("\r\n");
    }
    // What:
    // Writes the answer to the program.
    // Why:
    // A program that closed its end is no error for the door.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await writeAll(program, answer);
    // ```
    return program.write_all(answer.as_bytes());
}

/// What:
/// The one plain line that a refused connection at the door gets.
/// Why:
/// A full door,
/// a door without a free thread,
/// a door without a free file
/// and a door that is ending all answer the same words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const REFUSAL_SENTENCE = 'the door cannot take this connection';
/// ```
pub const REFUSAL_SENTENCE: &str = "the door cannot take this connection";

/// What:
/// Writes the door's refusal to a program:
/// `503 Service Unavailable` with the one plain line.
/// Why:
/// A connection the door cannot serve is told so and closed,
/// never left without a word.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function writeTheRefusal(program: Socket): Promise<void> {
///   await writeAnswer(program, 503, 'Service Unavailable', REFUSAL_SENTENCE);
/// }
/// ```
pub fn write_the_refusal(program: &mut TcpStream) -> io::Result<()> {
    return write_an_answer(program, 503, "Service Unavailable", Some(REFUSAL_SENTENCE));
}

/// What:
/// Takes the request a program has sent,
/// and answers it with the refusal.
/// Why:
/// A connection closed while a request lies in it unread is reset,
/// and the program loses the answer that was on its way.
/// The wait for the request has one bound for all of it,
/// so a program that sends byte after byte holds the door no longer than a silent one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function takeTheRequestAndRefuse(program: Socket, waiting: number): Promise<void>
/// ```
pub fn take_the_request_and_refuse(
    program: &mut TcpStream,
    waiting: Duration,
) -> io::Result<()> {
    let until: Instant = Instant::now() + waiting;
    let mut taken: Vec<u8> = Vec::new();
    let mut part = [0u8; 1024];
    while !taken.ends_with(b"\r\n\r\n") && taken.len() <= LONGEST_REQUEST {
        let left: Duration = until.saturating_duration_since(Instant::now());
        if left.is_zero() {
            break;
        }
        program.set_read_timeout(Some(left))?;
        match program.read(&mut part) {
            Ok(0) | Err(_) => break,
            Ok(count) => taken.extend_from_slice(&part[..count]),
        }
    }
    return write_the_refusal(program);
}

/// What:
/// Asks the service whether a site is in the rules.
/// Why:
/// The service holds the rules and never reaches a site outside them for us.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function askService(at: SocketAddr, site: SiteAtTheDoor, longest: number, waiting: Duration): Promise<AnswerOfService>;
/// ```
pub fn ask_the_service(
    at: SocketAddr,
    site: &SiteAtTheDoor,
    longest: usize,
    waiting: Duration,
) -> Result<AnswerOfService, String> {
    // What:
    // The site and port written anew from its checked parts.
    // Why:
    // No text the program sent reaches the service.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const authority = site.authority();
    // ```
    let authority: String = site.authority();
    // What:
    // The connection to the service.
    // Why:
    // It carries the CONNECT request and then the tunnel.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const service = await connectWithTimeout(at, waiting);
    // ```
    let mut service: TcpStream = TcpStream::connect_timeout(&at, waiting)
        .map_err(|problem| return format!("the service at {at} could not be reached: {problem}"))?;
    service
        .set_write_timeout(Some(waiting))
        .map_err(|problem| return format!("cannot set a time limit for the service: {problem}"))?;
    // What:
    // The request line and the two headers.
    // Why:
    // The service answers `421` only when told that only sites in the rules are wanted.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const request = `CONNECT ${authority} HTTP/1.1\r\nHost: ${authority}\r\nonly-in-the-rules: yes\r\n\r\n`;
    // ```
    let request: String = format!(
        "CONNECT {authority} HTTP/1.1\r\nHost: {authority}\r\nonly-in-the-rules: yes\r\n\r\n"
    );
    service
        .write_all(request.as_bytes())
        .map_err(|problem| return format!("the service at {at} could not be asked: {problem}"))?;
    // What:
    // The head of the answer from the service.
    // Why:
    // Its status line decides where the connection goes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const head = await readHeaders(service, longest, waiting);
    // ```
    let head: Vec<u8> = match read_headers(&mut service, longest, waiting)? {
        Some(head) => head,
        None => return Err(format!("the service at {at} closed without an answer")),
    };
    // What:
    // The answer head as text.
    // Why:
    // The status line is read from it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const text = new TextDecoder().decode(head);
    // ```
    let Ok(text) = std::str::from_utf8(&head) else {
        return Err(format!(
            "the service at {at} answered with text that is not HTTP"
        ));
    };
    // What:
    // The status line of the service.
    // Why:
    // It holds the status code and the words that go with it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const statusLine = text.split('\r\n')[0];
    // ```
    let status_line: &str = text.split("\r\n").next().unwrap_or_default();
    // What:
    // The words of the status line.
    // Why:
    // The second word is the code.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const words = statusLine.split(' ');
    // ```
    // What:
    // Whether the answer carries the header that says the condition was understood.
    // Why:
    // A service from before knows no condition and would connect to any address.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let marked = false;
    // ```
    let mut marked: bool = false;
    for line in text.split("\r\n").skip(1) {
        if line.is_empty() {
            break;
        }
        let Some((name, value)) = line.split_once(':') else {
            continue;
        };
        if name.trim().eq_ignore_ascii_case("only-in-the-rules")
            && value.trim().eq_ignore_ascii_case("yes")
        {
            marked = true;
        }
    }
    let mut words = status_line.split_whitespace();
    let _version: Option<&str> = words.next();
    // What:
    // The number that says what the service answered.
    // Why:
    // `200` and `421` have meanings here, and anything else is refused.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const code = Number(words.next());
    // ```
    let code: Option<u16> = words.next().and_then(|word| return word.parse().ok());
    return match code {
        Some(200) => {
            if marked {
                Ok(AnswerOfService::InTheRules(service))
            } else {
                return Err(format!(
                    "the service at {at} answered 200 without the header only-in-the-rules: yes"
                ));
            }
        }
        Some(421) => Ok(AnswerOfService::NotInTheRules),
        _ => Ok(AnswerOfService::Other(status_line.to_owned())),
    };
}

/// What:
/// Copies in both directions between the program and the other side.
/// Why:
/// After the tunnel is open the door does not read what passes through.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function carryBothWays(program: Socket, onward: Socket): Promise<void>;
/// ```
pub fn carry_between(
    program: TcpStream,
    onward: TcpStream,
) -> io::Result<()> {
    // What:
    // Removes any deadline from both connections.
    // Why:
    // A tunnel may be quiet for longer than a request takes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // program.setTimeout(0); onward.setTimeout(0);
    // ```
    program.set_read_timeout(None)?;
    program.set_write_timeout(None)?;
    onward.set_read_timeout(None)?;
    onward.set_write_timeout(None)?;
    // What:
    // A second handle on the program's connection for reading.
    // Why:
    // One side reads while the other writes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const programReader = program.dup();
    // ```
    let mut program_reader: TcpStream = program.try_clone()?;
    // What:
    // A second handle on the other connection for reading.
    // Why:
    // The other direction runs at the same time.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const onwardReader = onward.dup();
    // ```
    let mut onward_reader: TcpStream = onward.try_clone()?;
    let mut program_writer: TcpStream = program;
    let mut onward_writer: TcpStream = onward;
    // What:
    // Runs both directions at once.
    // Why:
    // Either side can speak without waiting for the other.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await Promise.all([pipe(programReader, onwardWriter), pipe(onwardReader, programWriter)]);
    // ```
    std::thread::scope(|scope| {
        let other_way = scope.spawn(|| {
            return copy_one_way(&mut onward_reader, &mut program_writer);
        });
        let _ = copy_one_way(&mut program_reader, &mut onward_writer);
        let _ = other_way.join();
    });
    return Ok(());
}

/// What:
/// Copies one direction until it ends,
/// then tells the other side that nothing more follows.
/// Why:
/// Half of a tunnel closing must reach its far end.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function copyOneWay(reader: Socket, writer: Socket): void {
///   reader.pipe(writer);
///   writer.end();
/// }
/// ```
fn copy_one_way(
    reader: &mut TcpStream,
    writer: &mut TcpStream,
) -> io::Result<()> {
    // What:
    // Copies until the reader ends or breaks off.
    // Why:
    // Either is how a tunnel ends.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await pipeline(reader, writer);
    // ```
    let _copied: io::Result<u64> = io::copy(reader, writer);
    // What:
    // Closes the writer's sending side.
    // Why:
    // The far end then sees that its partner is done.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // writer.end();
    // ```
    return writer.shutdown(Shutdown::Write);
}

/// What:
/// The tests of this file,
/// which are built only for testing.
/// Why:
/// They are kept in a file of their own beside this one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // a_request_at_the_door.unit.test.ts
/// ```
#[cfg(test)]
#[path = "a_request_at_the_door_tests.rs"]
mod tests;

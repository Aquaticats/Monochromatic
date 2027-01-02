//! What:
//! Answers one connection taken at the door.
//! Why:
//! A connection goes to the service when its site is in the rules,
//! and is reached from inside the container otherwise.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // A connection answered by its own thread.
//! ```

/// What:
/// The standard library's part for reading and writing.
/// Why:
/// A connection is written to and the other helper is asked over one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: Error.
/// ```
use std::io::{
    self,
    Write,
};

/// What:
/// Addresses and connections.
/// Why:
/// The door asks the service at `127.0.0.1` and reaches a site through a connection.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Socket } from 'node:net';
/// ```
use std::net::{
    SocketAddr,
    TcpStream,
};

/// What:
/// A number of an open file.
/// Why:
/// The other helper sends a connection back as one,
/// and this side lends its end to that message.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a number.
/// ```
use std::os::fd::{
    AsFd,
    OwnedFd,
};

/// What:
/// A connection within this computer.
/// Why:
/// It carries requests to the helper inside the container.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Socket } from 'node:net';
/// ```
use std::os::unix::net::UnixStream;

/// What:
/// Sharing and counting between this thread and the accept loop.
/// Why:
/// Both read the ending flag,
/// and the helper connection is asked by one thread at a time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Nothing alike: JavaScript runs on one thread.
/// ```
use std::sync::{
    Arc,
    Mutex,
    MutexGuard,
    PoisonError,
    atomic::{
        AtomicBool,
        Ordering,
    },
};

/// What:
/// The limits of the door.
/// Why:
/// Every request and every answer is bounded by them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { LONGEST_INNER_MESSAGE, LONGEST_REQUEST, LONGEST_SERVICE_ANSWER, REQUEST_SOCKET_MESSAGE, WAITING_LIMIT } from './limits_of_the_door.ts';
/// ```
use crate::starting_programs::limits_of_the_door::{
    LONGEST_INNER_MESSAGE,
    LONGEST_REQUEST,
    LONGEST_SERVICE_ANSWER,
    REQUEST_SOCKET_MESSAGE,
    WAITING_LIMIT,
};

/// What:
/// Reading requests and talking to the service.
/// Why:
/// This file only keeps one connection's answers in order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { AnswerOfService, askTheService, askedSite, carryBetween, readHeaders, writeAnAnswer, writeTheRefusal, REFUSAL_SENTENCE, SiteAtTheDoor } from './a_request_at_the_door.ts';
/// ```
use crate::starting_programs::a_request_at_the_door::{
    AnswerOfService,
    REFUSAL_SENTENCE,
    SiteAtTheDoor,
    ask_the_service,
    asked_site,
    carry_between,
    read_headers,
    write_an_answer,
    write_the_refusal,
};

/// What:
/// Receiving sockets and messages between the helpers.
/// Why:
/// A site outside the rules is reached through the helper inside the container.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { receiveSockets, sendSockets } from './sockets_and_mounts_between_namespaces.ts';
/// ```
use crate::starting_programs::sockets_and_mounts_between_namespaces::{
    receive_sockets,
    send_sockets,
};
/// What:
/// Answers one connection of a program in the container.
/// Why:
/// The first request decides whether it goes to the service or into the container's network.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function answerOne(program: Socket, service: SocketAddr, channel: Arc<Mutex<Socket>>, ending: boolean): Promise<void>;
/// ```
pub(super) fn answer_one(
    mut program: TcpStream,
    service: SocketAddr,
    channel: Arc<Mutex<UnixStream>>,
    ending: Arc<AtomicBool>,
) -> io::Result<()> {
    // What:
    // The request head from the program.
    // Why:
    // It names the site and whether this is a CONNECT request.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const head = await readHeaders(program, LONGEST_REQUEST, WAITING_LIMIT);
    // ```
    let head: Vec<u8> = match read_headers(&mut program, LONGEST_REQUEST, WAITING_LIMIT) {
        Ok(Some(head)) => head,
        Ok(None) => {
            // What:
            // Whether the door ended while this connection waited.
            // Why:
            // A client cut short by the ending hears the refusal line, not silence.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (ending) await writeTheRefusal(program);
            // ```
            if ending.load(Ordering::SeqCst) {
                let _ = write_the_refusal(&mut program);
            }
            return Ok(());
        }
        Err(sentence) => {
            if ending.load(Ordering::SeqCst) {
                let _ = write_the_refusal(&mut program);
            } else {
                write_an_answer(&mut program, 400, "Bad Request", Some(&sentence))?;
            }
            return Ok(());
        }
    };
    if ending.load(Ordering::SeqCst) {
        write_the_refusal(&mut program)?;
        return Ok(());
    }
    // What:
    // The site and port that the request names.
    // Why:
    // Anything that is not CONNECT is refused before the service hears of it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const authority = askedSite(head);
    // ```
    let site: SiteAtTheDoor = match asked_site(&head) {
        Ok(site) => site,
        Err(sentence) => {
            if ending.load(Ordering::SeqCst) {
                write_the_refusal(&mut program)?;
            } else {
                write_an_answer(&mut program, 400, "Bad Request", Some(&sentence))?;
            }
            return Ok(());
        }
    };
    // What:
    // The checked site written anew for messages and the other helper.
    // Why:
    // Nothing the program sent goes into a request or a sentence unchanged.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const authority = site.authority();
    // ```
    let authority: String = site.authority();
    // What:
    // The answer of the service about this site.
    // Why:
    // It decides whether the connection goes through the service or from inside the container.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const answer = await askService(service, site, LONGEST_SERVICE_ANSWER, WAITING_LIMIT);
    // ```
    let answer = ask_the_service(service, &site, LONGEST_SERVICE_ANSWER, WAITING_LIMIT);
    if ending.load(Ordering::SeqCst) {
        write_the_refusal(&mut program)?;
        return Ok(());
    }
    match answer {
        Ok(AnswerOfService::InTheRules(onward)) => {
            write_an_answer(&mut program, 200, "Connection established", None)?;
            carry_between(program, onward)?;
            return Ok(());
        }
        Ok(AnswerOfService::NotInTheRules) => {}
        Ok(AnswerOfService::Other(status_line)) => {
            let sentence: String = format!(
                "the service at {service} did not allow {authority} through: {status_line}"
            );
            write_an_answer(&mut program, 502, "Bad Gateway", Some(&sentence))?;
            return Ok(());
        }
        Err(words) => {
            write_an_answer(&mut program, 502, "Bad Gateway", Some(&words))?;
            return Ok(());
        }
    }
    // What:
    // A connection to the site from inside the container's network.
    // Why:
    // The site is not in the rules, so it is reached as the container itself would reach it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const made = await reachFromInside(channel, authority);
    // ```
    let made: Result<TcpStream, String> = reach_from_inside(&channel, &authority, WAITING_LIMIT);
    if ending.load(Ordering::SeqCst) {
        write_the_refusal(&mut program)?;
        return Ok(());
    }
    match made {
        Ok(onward) => {
            write_an_answer(&mut program, 200, "Connection established", None)?;
            return carry_between(program, onward);
        }
        Err(words) => {
            // What:
            // Whether the helper inside refused this one client for want of a thread.
            // Why:
            // The program then hears the same refusal line as from the door itself.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (words === REFUSAL_SENTENCE) { await writeTheRefusal(program); return; }
            // ```
            if words == REFUSAL_SENTENCE {
                write_the_refusal(&mut program)?;
                return Ok(());
            }
            let sentence: String = format!(
                "the site {authority} is not in the rules, and cannot be reached from inside the container: {words}"
            );
            write_an_answer(&mut program, 502, "Bad Gateway", Some(&sentence))?;
            return Ok(());
        }
    }
}

/// What:
/// Asks the helper inside the container for a connection.
/// Why:
/// Only that helper is in the container's network.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function reachFromInside(channel: Arc<Mutex<Socket>>, authority: string): Promise<Socket>;
/// ```
pub(super) fn reach_from_inside(
    channel: &Mutex<UnixStream>,
    authority: &str,
    waiting: std::time::Duration,
) -> Result<TcpStream, String> {
    // What:
    // A pair of connections for this request alone.
    // Why:
    // The helper inside answers this end by itself,
    // so a late answer goes nowhere after this side stops waiting.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [here, there] = socketPair();
    // ```
    let (mut here, there) = UnixStream::pair().map_err(|problem| {
        return format!(
            "a request to the helper inside the container cannot be prepared: {problem}"
        );
    })?;
    // What:
    // The shared connection, held only for handing over one end of the pair.
    // Why:
    // One byte and one descriptor tell the helper inside that a connection waits.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const held = channel.lock();
    // sendMessage(held, 'R', [there]);
    // ```
    {
        let held: MutexGuard<'_, UnixStream> =
            channel.lock().unwrap_or_else(PoisonError::into_inner);
        send_sockets(&held, REQUEST_SOCKET_MESSAGE, &[there.as_fd()]).map_err(|problem| {
            return format!("the helper inside the container cannot be asked: {problem}");
        })?;
    }
    // What:
    // Closes this side's handle on the end that the helper inside owns.
    // Why:
    // Only the helper inside keeps it,
    // so its late answer finds this end closed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // there.close();
    // ```
    drop(there);
    here.set_read_timeout(Some(waiting)).map_err(|problem| {
        return format!(
            "the wait for the helper inside the container cannot be bounded: {problem}"
        );
    })?;
    here.set_write_timeout(Some(waiting)).map_err(|problem| {
        return format!(
            "the wait for the helper inside the container cannot be bounded: {problem}"
        );
    })?;
    // What:
    // The line that names the site and port.
    // Why:
    // The helper inside reads one line per request.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await writeAll(here, authority + '\n');
    // ```
    here.write_all(format!("{authority}\n").as_bytes())
        .map_err(|problem| {
            return format!("the helper inside the container cannot be asked: {problem}");
        })?;
    // What:
    // The room for the message that comes back.
    // Why:
    // A failure is text and a success carries a socket.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const message = new Uint8Array(LONGEST_INNER_MESSAGE);
    // ```
    let mut message = [0u8; LONGEST_INNER_MESSAGE];
    // What:
    // The message and the possible socket.
    // Why:
    // One of them says how the connection went.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const { received, sockets } = await receiveSockets(here, message);
    // ```
    let (received, sockets) = receive_sockets(&here, &mut message).map_err(|problem| {
        return format!("the helper inside the container gave no answer: {problem}");
    })?;
    if let Ok([stream]) = <[OwnedFd; 1]>::try_from(sockets) {
        return Ok(TcpStream::from(stream));
    }
    if received > 0 {
        // What:
        // The failure sentence from the other helper.
        // Why:
        // The refusal tells the program why the site could not be reached.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const text = new TextDecoder().decode(message.slice(0, received));
        // ```
        let text: String = String::from_utf8_lossy(&message[..received]).into_owned();
        let words: String = text.strip_prefix('E').unwrap_or(&text).trim().to_owned();
        return Err(words);
    }
    return Err(String::from(
        "the helper inside the container gave no answer",
    ));
}

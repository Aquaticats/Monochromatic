//! What:
//! Answers the connections that arrive at the door.
//! Why:
//! The helper on this side asks the service,
//! and asks the helper inside the container when a site is not in the rules.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // A server with one handler per connection.
//! ```

/// What:
/// The standard library's part for reading and writing.
/// Why:
/// Polling can be interrupted,
/// threads can be refused,
/// and a site is written to the other helper.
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
/// Addresses and connections.
/// Why:
/// The door accepts connections and asks the service at `127.0.0.1`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { createServer, connect } from 'node:net';
/// ```
use std::net::{
    Ipv4Addr,
    SocketAddr,
    TcpListener,
    TcpStream,
};

/// What:
/// The numbers of open files.
/// Why:
/// The pidfd ends the door,
/// and sockets pass between helpers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a number.
/// ```
use std::os::fd::{
    AsFd,
    AsRawFd,
    OwnedFd,
};

/// What:
/// A connection within this computer.
/// Why:
/// It carries requests into the container's network.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Socket } from 'node:net';
/// ```
use std::os::unix::net::UnixStream;

/// What:
/// Sharing and counting between the connection threads.
/// Why:
/// Only one thread may ask the other helper at a time,
/// and the door bounds how many run at once.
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
        AtomicUsize,
        Ordering,
    },
};

/// What:
/// The limits of the door.
/// Why:
/// Every request and every connection is bounded by them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { LONGEST_INNER_MESSAGE, LONGEST_REQUEST, LONGEST_SERVICE_ANSWER, REQUEST_SOCKET_MESSAGE, WAITING_LIMIT, mostConnectionsAtOnce } from './limits_of_the_door.ts';
/// ```
use crate::starting_programs::limits_of_the_door::{
    ACCEPT_ERROR_PAUSE,
    LONGEST_INNER_MESSAGE,
    LONGEST_REQUEST,
    LONGEST_SERVICE_ANSWER,
    REQUEST_SOCKET_MESSAGE,
    WAITING_LIMIT,
    most_connections_at_once,
};

/// What:
/// Reading requests and talking to the service.
/// Why:
/// This file only puts those pieces together.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { AnswerOfService, askTheService, askedSite, carryBetween, readHeaders, writeAnAnswer } from './a_request_at_the_door.ts';
/// ```
use crate::starting_programs::a_request_at_the_door::{
    AnswerOfService,
    SiteAtTheDoor,
    ask_the_service,
    asked_site,
    carry_between,
    read_headers,
    write_an_answer,
};

/// What:
/// Receiving messages and sockets between helpers.
/// Why:
/// The other helper sends connections back this way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { receiveSockets } from './sockets_and_mounts_between_namespaces.ts';
/// ```
use crate::starting_programs::sockets_and_mounts_between_namespaces::{
    receive_sockets,
    send_sockets,
};

/// What:
/// Reading the helper's open file limit.
/// Why:
/// The door's connection bound follows from its own soft limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { softOpenFileLimit } from './what_a_helper_gives_up.ts';
/// ```
use crate::starting_programs::what_a_helper_gives_up::soft_open_file_limit;

/// What:
/// Writing a line for the person or the log.
/// Why:
/// An accept error that the door goes on after is still reported.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { remark } from '../telling_the_person/lines_for_a_person.ts';
/// ```
use crate::telling_the_person::lines_for_a_person::remark;

/// What:
/// Serves connections on the door until the container ends.
/// Why:
/// Each connection gets its own thread,
/// and the pidfd ends the whole helper.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function serveTheDoor(port: number, listener: Server, pidfd: number, channel: Socket): Promise<void>;
/// ```
pub(super) fn serve_the_door(
    port: u16,
    listener: TcpListener,
    pidfd: OwnedFd,
    channel: UnixStream,
) -> io::Result<()> {
    // What:
    // The address of the service on this computer.
    // Why:
    // Both the service and the door use the port chosen for the service.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const service = { host: '127.0.0.1', port };
    // ```
    let service: SocketAddr = SocketAddr::from((Ipv4Addr::LOCALHOST, port));
    // What:
    // The connection to the helper inside the container, shared by all threads.
    // Why:
    // Only one of them can ask it at a time.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const shared = { channel };
    // ```
    let shared: Arc<Mutex<UnixStream>> = Arc::new(Mutex::new(channel));
    // What:
    // The helper's soft open file limit.
    // Why:
    // The door's connection bound follows from the files the helper may hold.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const openFiles = softOpenFileLimit();
    // ```
    let open_files: u64 = soft_open_file_limit().map_err(|problem| {
        return io::Error::other(format!(
            "the door cannot read its open file limit: {problem}"
        ));
    })?;
    // What:
    // How many connections the door handles at once.
    // Why:
    // At that bound it leaves new connections waiting in the listener's queue.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const mostConnections = mostConnectionsAtOnce(openFiles);
    // ```
    let most_connections: usize = most_connections_at_once(open_files);
    // What:
    // How many connections are being served right now.
    // Why:
    // The door stops accepting when this reaches its bound.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let active = 0;
    // ```
    let active: Arc<AtomicUsize> = Arc::new(AtomicUsize::new(0));
    // What:
    // A pair of connections that wakes the accept loop when a place is free.
    // Why:
    // A thread that ends lowers the count,
    // and the loop must notice without polling or spinning.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [wakeReader, wakeWriter] = socketPair();
    // wakeReader.setNonBlocking(true); wakeWriter.setNonBlocking(true);
    // ```
    let (wake_reader, wake_writer) = UnixStream::pair()?;
    wake_reader.set_nonblocking(true)?;
    wake_writer.set_nonblocking(true)?;
    let wake: Arc<UnixStream> = Arc::new(wake_writer);
    // What:
    // The three things the door waits for.
    // Why:
    // A new connection when there is room,
    // the end of the container,
    // and a freed place when it is at its bound.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const polls = [{ fd: listener.fd, events: 'read' }, { fd: pidfd, events: 'read' }, { fd: wakeReader.fd, events: 'read' }];
    // ```
    let mut polls = [
        libc::pollfd {
            fd: listener.as_raw_fd(),
            events: libc::POLLIN,
            revents: 0,
        },
        libc::pollfd {
            fd: pidfd.as_raw_fd(),
            events: libc::POLLIN,
            revents: 0,
        },
        libc::pollfd {
            fd: wake_reader.as_raw_fd(),
            events: libc::POLLIN,
            revents: 0,
        },
    ];
    loop {
        // What:
        // Whether a new connection may be accepted now.
        // Why:
        // At the bound the listener is not polled,
        // so connections wait in its queue instead of failing.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const hasRoom = active < mostConnections;
        // ```
        let has_room: bool = active.load(Ordering::SeqCst) < most_connections;
        polls[0].fd = if has_room { listener.as_raw_fd() } else { -1 };
        for poll in &mut polls {
            poll.revents = 0;
        }
        // What:
        // Waits until something the door watches is ready.
        // Why:
        // Nothing else needs attention.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // await poll(polls);
        // ```
        //
        // SAFETY: every file number is open and the array lives until the call returns.
        let ready: libc::c_int = unsafe { libc::poll(polls.as_mut_ptr(), 3, -1) };
        if ready < 0 {
            let problem = io::Error::last_os_error();
            if problem.kind() == io::ErrorKind::Interrupted {
                continue;
            }
            return Err(problem);
        }
        if polls[1].revents != 0 {
            return Ok(());
        }
        if polls[2].revents != 0 {
            // What:
            // The reader of the wake pair.
            // Why:
            // Reading its bytes clears the wake so the next poll can sleep again.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // let reader = wakeReader;
            // ```
            let mut reader: &UnixStream = &wake_reader;
            let mut drained = [0u8; 64];
            loop {
                match reader.read(&mut drained) {
                    Ok(0) => break,
                    Ok(_) => continue,
                    Err(problem) if problem.kind() == io::ErrorKind::WouldBlock => break,
                    Err(problem) if problem.kind() == io::ErrorKind::Interrupted => continue,
                    Err(_problem) => break,
                }
            }
        }
        if !has_room {
            continue;
        }
        if polls[0].revents & libc::POLLIN == 0 {
            continue;
        }
        // What:
        // The connection from a program in the container.
        // Why:
        // Each one gets an answer of its own.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const [program] = await accept(listener);
        // ```
        let (program, _) = match listener.accept() {
            Ok(pair) => pair,
            Err(problem) if problem.kind() == io::ErrorKind::Interrupted => continue,
            Err(problem) => {
                // What:
                // A line saying why one connection was not accepted.
                // Why:
                // The door goes on for the other connections,
                // but the failure is still reported.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // remark(`the door did not accept a connection: ${problem}`);
                // ```
                remark(&format!("the door did not accept a connection: {problem}"));
                // What:
                // A short pause before trying again.
                // Why:
                // An ended connection or a full descriptor table must not spin the loop.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // await sleep(ACCEPT_ERROR_PAUSE);
                // ```
                std::thread::sleep(ACCEPT_ERROR_PAUSE);
                continue;
            }
        };
        let _ = program.set_nodelay(true);
        active.fetch_add(1, Ordering::SeqCst);
        // What:
        // The counter that this thread lowers when it is done.
        // Why:
        // Its connection no longer counts after that.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const me = active;
        // ```
        let me: Arc<AtomicUsize> = Arc::clone(&active);
        // What:
        // The shared channel to the helper inside the container.
        // Why:
        // This connection may need a site from inside.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const link = shared;
        // ```
        let link: Arc<Mutex<UnixStream>> = Arc::clone(&shared);
        // What:
        // The writer of the wake pair for this thread.
        // Why:
        // It tells the accept loop that this place is free again.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const wakeLoop = wake;
        // ```
        let wake_loop: Arc<UnixStream> = Arc::clone(&wake);
        // What:
        // A thread for this connection alone.
        // Why:
        // One connection that waits must not hold up another.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // void answerOne(program, service, link).finally(() => { active--; wakeLoop.write('.'); });
        // ```
        std::thread::spawn(move || {
            let _ = answer_one(program, service, link);
            me.fetch_sub(1, Ordering::SeqCst);
            let mut writer: &UnixStream = &wake_loop;
            let _ = writer.write(&[1]);
        });
    }
}

/// What:
/// Answers one connection of a program in the container.
/// Why:
/// The first request decides whether it goes to the service or into the container's network.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function answerOne(program: Socket, service: SocketAddr, channel: Arc<Mutex<Socket>>): Promise<void>;
/// ```
fn answer_one(
    mut program: TcpStream,
    service: SocketAddr,
    channel: Arc<Mutex<UnixStream>>,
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
        Ok(None) => return Ok(()),
        Err(sentence) => {
            write_an_answer(&mut program, 400, "Bad Request", Some(&sentence))?;
            return Ok(());
        }
    };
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
            write_an_answer(&mut program, 400, "Bad Request", Some(&sentence))?;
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
    let answer = ask_the_service(
        service,
        &site,
        LONGEST_SERVICE_ANSWER,
        WAITING_LIMIT,
    );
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
    match made {
        Ok(onward) => {
            write_an_answer(&mut program, 200, "Connection established", None)?;
            return carry_between(program, onward);
        }
        Err(words) => {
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
fn reach_from_inside(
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
        return format!("a request to the helper inside the container cannot be prepared: {problem}");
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
        let held: MutexGuard<'_, UnixStream> = channel
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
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
        return format!("the wait for the helper inside the container cannot be bounded: {problem}");
    })?;
    here.set_write_timeout(Some(waiting)).map_err(|problem| {
        return format!("the wait for the helper inside the container cannot be bounded: {problem}");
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
        let words: String = text
            .strip_prefix('E')
            .unwrap_or(&text)
            .trim()
            .to_owned();
        return Err(words);
    }
    return Err(String::from(
        "the helper inside the container gave no answer",
    ));
}

/// What:
/// The tests of this file,
/// which are built only for testing.
/// Why:
/// They are kept in a file of their own beside this one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // serving_connections_at_the_door.unit.test.ts
/// ```
#[cfg(test)]
#[path = "serving_connections_at_the_door_tests.rs"]
mod tests;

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
/// The standard library's part for errors.
/// Why:
/// Polling and accepting can fail.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: Error.
/// ```
use std::io;

/// What:
/// Files and folders.
/// Why:
/// The door keeps a file descriptor in reserve for a client it cannot accept.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { openSync } from 'node:fs';
/// ```
use std::fs::File;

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
    Shutdown,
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
        AtomicBool,
        AtomicUsize,
        Ordering,
    },
    mpsc::{
        self,
        RecvTimeoutError,
    },
};

/// What:
/// A length of time and a point in time.
/// Why:
/// The ending waits for its connections only until its own bound passes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: `setTimeout` and `Date.now()`.
/// ```
use std::time::{
    Duration,
    Instant,
};

/// What:
/// The limits of the door.
/// Why:
/// Every connection is bounded by them,
/// and the ending uses the same bound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ACCEPT_ERROR_PAUSE, WAITING_LIMIT, mostConnectionsAtOnce } from './limits_of_the_door.ts';
/// ```
use crate::starting_programs::limits_of_the_door::{
    ACCEPT_ERROR_PAUSE,
    FREE_PLACE_PAUSE,
    REFUSED_REQUEST_LIMIT,
    WAITING_LIMIT,
    most_connections_at_once,
};

/// What:
/// Writing the door's refusal to a program.
/// Why:
/// A client the door cannot serve hears the same plain line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { writeTheRefusal } from './a_request_at_the_door.ts';
/// ```
use crate::starting_programs::a_request_at_the_door::take_the_request_and_refuse;

/// What:
/// Answering one connection taken at the door.
/// Why:
/// Each connection gets its own thread that reads its request and answers it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { answerOne } from './answering_a_connection_at_the_door.ts';
/// ```
use crate::starting_programs::answering_a_connection_at_the_door::answer_one;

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
/// async function serveTheDoor(port: number, listener: Server, pidfd: number, channel: Socket, aPlaceIsWaitedFor: number): Promise<void>;
/// ```
pub(super) fn serve_the_door(
    port: u16,
    listener: TcpListener,
    pidfd: OwnedFd,
    channel: UnixStream,
    a_place_is_waited_for: Duration,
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
    // At that bound the door tells the next client it cannot take it,
    // instead of leaving it in the listener's queue.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const mostConnections = mostConnectionsAtOnce(openFiles);
    // ```
    let most_connections: usize = most_connections_at_once(open_files);
    // What:
    // How many connections are being served right now.
    // Why:
    // The door refuses a client when this reaches its bound.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let active = 0;
    // ```
    let active: Arc<AtomicUsize> = Arc::new(AtomicUsize::new(0));
    // What:
    // The flag that tells a connection in flight that the container ended.
    // Why:
    // A connection that waits when the door ends answers the refusal line.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let ending = false;
    // ```
    let ending: Arc<AtomicBool> = Arc::new(AtomicBool::new(false));
    // What:
    // Every connection the door took, with a second handle to it.
    // Why:
    // Ending wakes a blocked read through the second handle,
    // and the thread removes its own entry when it is done.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const live = new Map<number, Socket>();
    // ```
    let live: Arc<Mutex<Vec<(u64, TcpStream)>>> = Arc::new(Mutex::new(Vec::new()));
    // What:
    // The channel a finished connection sends on.
    // Why:
    // Ending waits for the connections it took only until its bound passes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [finished, someoneFinished] = channel();
    // ```
    let (finished, someone_finished) = mpsc::channel::<()>();
    // What:
    // One file descriptor kept back for a client the door cannot accept.
    // Why:
    // A full descriptor table must still let the door tell that client and close it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let reserve = openSync('/dev/null');
    // ```
    let mut reserve: Option<File> = match File::open("/dev/null") {
        Ok(file) => Some(file),
        Err(problem) => {
            remark(&format!(
                "the door cannot keep a descriptor in reserve: {problem}"
            ));
            None
        }
    };
    // What:
    // The number given to the next connection the door takes.
    // Why:
    // Naming each taken connection lets its thread remove its own handle.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let nextConnection = 0;
    // ```
    let mut next_connection: u64 = 0;
    // What:
    // Since when a program waits while every place is taken.
    // Why:
    // The wait for a free place has a bound.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let fullSince: number | undefined;
    // ```
    let mut full_since: Option<Instant> = None;
    // What:
    // The two things the door waits for.
    // Why:
    // A new connection,
    // and the end of the container.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const polls = [{ fd: listener.fd, events: 'read' }, { fd: pidfd, events: 'read' }];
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
    ];
    loop {
        // What:
        // Clears the events of the previous round.
        // Why:
        // Poll reports only what is ready this time.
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
        let ready: libc::c_int = unsafe { libc::poll(polls.as_mut_ptr(), 2, -1) };
        if ready < 0 {
            let problem = io::Error::last_os_error();
            if problem.kind() == io::ErrorKind::Interrupted {
                continue;
            }
            return Err(problem);
        }
        if polls[1].revents != 0 {
            break;
        }
        if polls[0].revents & libc::POLLIN == 0 {
            continue;
        }
        // What:
        // With every place taken,
        // the next program waits in the listener's queue until a place is free.
        // Why:
        // A package manager opens many connections at once,
        // and a refused one fails its install while a waiting one only comes later.
        // The wait has a bound,
        // so nobody waits for ever.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (active < mostConnections) fullSince = undefined;
        // else if (now - (fullSince ??= now) < aPlaceIsWaitedFor) { await sleep(FREE_PLACE_PAUSE); continue; }
        // ```
        if active.load(Ordering::SeqCst) < most_connections {
            full_since = None;
        } else if full_since.get_or_insert_with(Instant::now).elapsed() < a_place_is_waited_for {
            std::thread::sleep(FREE_PLACE_PAUSE);
            continue;
        }
        // What:
        // The connection from a program in the container.
        // Why:
        // Each one gets an answer of its own,
        // or the refusal line when the door cannot take it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const [program] = await accept(listener);
        // ```
        let (mut program, _) = match listener.accept() {
            Ok(pair) => pair,
            Err(problem) if problem.kind() == io::ErrorKind::Interrupted => continue,
            Err(problem)
                if problem.raw_os_error() == Some(libc::EMFILE)
                    || problem.raw_os_error() == Some(libc::ENFILE) =>
            {
                // What:
                // Gives up the reserved descriptor for this one client.
                // Why:
                // A full descriptor table must still let the door take the client.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // reserve.close(); reserve = undefined;
                // ```
                drop(reserve.take());
                match listener.accept() {
                    Ok((mut refused_client, _)) => {
                        let _ = refused_client.set_nodelay(true);
                        let _ =
                            take_the_request_and_refuse(&mut refused_client, REFUSED_REQUEST_LIMIT);
                    }
                    Err(second) => {
                        remark(&format!("the door did not accept a connection: {second}"));
                    }
                }
                // What:
                // Opens the reserved descriptor again for the next refused client.
                // Why:
                // The next client with no free file must be told too.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // reserve = openSync('/dev/null');
                // ```
                match File::open("/dev/null") {
                    Ok(file) => reserve = Some(file),
                    Err(reserve_problem) => {
                        remark(&format!(
                            "the door cannot keep its descriptor in reserve again: {reserve_problem}"
                        ));
                    }
                }
                continue;
            }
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
        // What:
        // Whether every place is still taken after the whole wait.
        // Why:
        // Then this program hears that,
        // instead of waiting in silence.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (fullSince !== undefined && active >= mostConnections) { refuse(program); continue; }
        // ```
        if full_since.is_some() && active.load(Ordering::SeqCst) >= most_connections {
            let _ = take_the_request_and_refuse(&mut program, REFUSED_REQUEST_LIMIT);
            continue;
        }
        // What:
        // A second handle to this client's connection.
        // Why:
        // Ending wakes a blocked read through it,
        // and the thread removes it when it is done.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const watching = program.dup();
        // ```
        let watching: TcpStream = match program.try_clone() {
            Ok(clone) => clone,
            Err(_problem) => {
                let _ = take_the_request_and_refuse(&mut program, REFUSED_REQUEST_LIMIT);
                continue;
            }
        };
        // What:
        // The name of this connection among the live ones.
        // Why:
        // Its thread removes exactly its own handle.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // nextConnection += 1; const connection = nextConnection;
        // ```
        next_connection += 1;
        let connection: u64 = next_connection;
        {
            let mut list: MutexGuard<'_, Vec<(u64, TcpStream)>> =
                live.lock().unwrap_or_else(PoisonError::into_inner);
            list.push((connection, watching));
        }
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
        // The ending flag this thread reads.
        // Why:
        // It answers the refusal line when the door ends during its work.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const endingAtWork = ending;
        // ```
        let ending_at_work: Arc<AtomicBool> = Arc::clone(&ending);
        // What:
        // The live connections for this thread to remove its own handle from.
        // Why:
        // A handle of a finished connection would leak a descriptor.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const owner = live;
        // ```
        let owner: Arc<Mutex<Vec<(u64, TcpStream)>>> = Arc::clone(&live);
        // What:
        // The channel this thread tells that its connection is finished.
        // Why:
        // Ending stops waiting when every taken connection is done.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const sender = finished;
        // ```
        let sender: mpsc::Sender<()> = finished.clone();
        // What:
        // A thread for this connection alone.
        // Why:
        // One connection that waits must not hold up another.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const spawned = thread.spawn(() => { answerOne(...); owner.delete(connection); active--; sender.send(); });
        // ```
        let spawned = std::thread::Builder::new().spawn(move || {
            let _ = answer_one(program, service, link, ending_at_work);
            {
                let mut list: MutexGuard<'_, Vec<(u64, TcpStream)>> =
                    owner.lock().unwrap_or_else(PoisonError::into_inner);
                list.retain(|(which, _stream)| return *which != connection);
            }
            me.fetch_sub(1, Ordering::SeqCst);
            let _ = sender.send(());
        });
        if spawned.is_err() {
            // What:
            // One refused thread is one refused client.
            // Why:
            // The door goes on and tells this client with the refusal line.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // active--; const stream = owner.get(connection); owner.delete(connection); stream?.write(refusal);
            // ```
            active.fetch_sub(1, Ordering::SeqCst);
            let refused: Option<TcpStream> = {
                let mut entries: MutexGuard<'_, Vec<(u64, TcpStream)>> =
                    live.lock().unwrap_or_else(PoisonError::into_inner);
                let position: Option<usize> = entries
                    .iter()
                    .position(|(which, _stream)| return *which == connection);
                position.map(|index| return entries.swap_remove(index).1)
            };
            if let Some(mut stream) = refused {
                let _ = take_the_request_and_refuse(&mut stream, REFUSED_REQUEST_LIMIT);
            }
        }
    }
    // What:
    // Closes the listener before waiting for the connections already taken.
    // Why:
    // A new client finds the door closed instead of waiting behind an ending door.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // listener.close();
    // ```
    drop(listener);
    // What:
    // Tells every connection in flight that the container ended.
    // Why:
    // A connection that waits answers the refusal line instead of being cut off.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // ending = true;
    // ```
    ending.store(true, Ordering::SeqCst);
    // What:
    // Wakes every connection that waits to read from its program.
    // Why:
    // A blocked read returns at once so the thread can write the refusal line.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const stream of live.values()) stream.shutdown('read');
    // ```
    {
        let list: MutexGuard<'_, Vec<(u64, TcpStream)>> =
            live.lock().unwrap_or_else(PoisonError::into_inner);
        for (_which, stream) in list.iter() {
            let _ = stream.shutdown(Shutdown::Read);
        }
    }
    // What:
    // The last moment ending waits for the connections it took.
    // Why:
    // Every wait of a connection is bounded by the same limit.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const deadline = Date.now() + WAITING_LIMIT;
    // ```
    let deadline: Instant = Instant::now() + WAITING_LIMIT;
    loop {
        if active.load(Ordering::SeqCst) == 0 {
            break;
        }
        let remaining: Duration = match deadline.checked_duration_since(Instant::now()) {
            Some(left) if !left.is_zero() => left,
            _other => break,
        };
        match someone_finished.recv_timeout(remaining) {
            Ok(()) => continue,
            Err(RecvTimeoutError::Timeout) => break,
            Err(RecvTimeoutError::Disconnected) => break,
        }
    }
    return Ok(());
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

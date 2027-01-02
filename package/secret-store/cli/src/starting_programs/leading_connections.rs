//! What:
//! Takes the connections from the network of a program and leads them on.
//! Why:
//! The program could not say where it wants to go,
//! since every name has the same address there.
//! A secure connection begins with the name of its site,
//! and that decides.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! server.on('connection', async socket => { const { name, start } = await readName(socket); /* ... */ });
//! ```

/// What:
/// A list of pairs that finds an entry by its key.
/// Why:
/// The answers to packets have to find their way back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: Map.
/// ```
use std::collections::HashMap;

/// What:
/// The standard library's part for reading and writing.
/// Why:
/// Connections can break off at any time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: Error.
/// ```
use std::io;

/// What:
/// An address with its port.
/// Why:
/// Packets carry the address they came from.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { AddressInfo } from 'node:net';
/// ```
use std::net::SocketAddr;

/// What:
/// A value that several owners share.
/// Why:
/// The rules for a program are used by all of its connections.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: every object can be shared.
/// ```
use std::sync::Arc;

/// What:
/// A span of time.
/// Why:
/// Each wait for another side has a bound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Duration = number;
/// ```
use std::time::Duration;

/// What:
/// Reading the beginning of a secure connection.
/// Why:
/// The library knows all the forms that it can have.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Nothing built in: the name is behind several layers of lengths.
/// ```
use rustls::server::Acceptor;

/// What:
/// Network connections,
/// packets and copying between two connections.
/// Why:
/// What comes in on one goes out on another.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { connect, createServer } from 'node:net';
/// ```
use tokio::{
    io::{
        AsyncRead,
        AsyncReadExt,
        AsyncWriteExt,
        copy_bidirectional,
    },
    net::{
        TcpListener,
        TcpStream,
        UdpSocket,
    },
};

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
/// A count of places that tasks may hold.
/// Why:
/// How many connections wait at once is bounded by what the process may open.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: JavaScript runs on one thread.
/// ```
use tokio::sync::Semaphore;

/// What:
/// The limits of the door.
/// Why:
/// A silent connection and a failed accept are bounded as the door bounds them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ACCEPT_ERROR_PAUSE, WAITING_LIMIT, mostConnectionsAtOnce } from './limits_of_the_door.ts';
/// ```
use crate::starting_programs::limits_of_the_door::{
    ACCEPT_ERROR_PAUSE,
    WAITING_LIMIT,
    most_connections_at_once,
};

/// What:
/// Reads this process's soft open file limit.
/// Why:
/// The bound on waiting connections follows from the files the program may hold.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { softOpenFileLimit } from './what_a_helper_gives_up.ts';
/// ```
use crate::starting_programs::what_a_helper_gives_up::soft_open_file_limit;

/// What:
/// Patterns for sites.
/// Why:
/// A program with a real value can only reach these.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { anyFits, Pattern } from '../reading_the_rules/patterns_for_the_whole_text.ts';
/// ```
use crate::reading_the_rules::patterns_for_the_whole_text::{
    Pattern,
    any_fits,
};

/// What:
/// The sockets in the network of the program.
/// Why:
/// They are served here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Doors, SECURE } from './a_network_of_its_own.ts';
/// ```
use crate::starting_programs::a_network_of_its_own::{
    Doors,
    SECURE,
};

/// What:
/// Answering questions for addresses.
/// Why:
/// Every name gets the same one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { answer } from './names_in_packets.ts';
/// ```
use crate::starting_programs::names_in_packets::answer;

/// What:
/// How many bytes the longest packet has.
/// Why:
/// Its length is written in two bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LONGEST_PACKET = 0xffff;
/// ```
const LONGEST_PACKET: usize = 0xffff;

/// What:
/// The longest the service may take to reach a site before it begins to answer.
/// Why:
/// The service connects to the site first,
/// and Linux itself gives such an attempt up after 127 seconds
/// (one second and six doublings,
/// `tcp_syn_retries` at its default of six),
/// so a longer silence comes from a service that hangs and not from a slow network.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const A_SITE_IS_REACHED_WITHIN = 180_000;
/// ```
const A_SITE_IS_REACHED_WITHIN: Duration = Duration::from_secs(180);

/// What:
/// Where the connections of a program lead.
/// Why:
/// A program without real values goes through the service,
/// and one with real values straight to its sites.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type LeadTo = { goBetween: string; forHttp3: string } | { onlyTo: Pattern[] };
/// ```
#[derive(Clone, Debug)]
pub enum LeadTo {
    /// To the service,
    /// which puts in the secrets.
    TheService {
        /// Where it takes connections.
        go_between: String,
        /// Where it takes packets of HTTP/3.
        for_http3: String,
    },
    /// Straight to these sites and to no others.
    OnlyTo(
        /// Patterns for the names of the sites.
        Vec<Pattern>,
    ),
}

/// What:
/// Serves the network of a program for as long as it runs.
/// Why:
/// It ends only when a socket breaks,
/// and then the program has no way out any more.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function lead(doors: Doors, to: LeadTo): Promise<void>
/// ```
pub async fn lead(
    doors: Doors,
    to: LeadTo,
) -> io::Result<()> {
    let secure: TcpListener = TcpListener::from_std(doors.secure)?;
    let names: UdpSocket = UdpSocket::from_std(doors.names)?;
    let http3: UdpSocket = UdpSocket::from_std(doors.http3)?;
    let for_http3: Option<String> = match &to {
        LeadTo::TheService {
            for_http3,
            ..
        } => Some(for_http3.clone()),
        // A program that gets no answer to HTTP/3 goes on with HTTP/2,
        // where the name of the site can be read.
        LeadTo::OnlyTo(_) => None,
    };
    return tokio::select! {
        ended = lead_connections(&secure, Arc::new(to)) => ended,
        ended = answer_names(&names) => ended,
        ended = lead_packets(Arc::new(http3), for_http3) => ended,
    };
}

/// What:
/// Leads each connection on in a task of its own.
/// Why:
/// One that waits must not hold up the others.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// server.on('connection', connection => leadOne(connection, to));
/// ```
async fn lead_connections(
    door: &TcpListener,
    to: Arc<LeadTo>,
) -> io::Result<()> {
    // What:
    // The open files this process may hold.
    // Why:
    // How many connections may wait at once follows from it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const openFiles = softOpenFileLimit();
    // ```
    let open_files: u64 = soft_open_file_limit().map_err(|problem| {
        return io::Error::other(format!(
            "the network of the program cannot read its open file limit: {problem}"
        ));
    })?;
    // What:
    // The places that waiting connections may take.
    // Why:
    // At the bound the listener is not asked for more,
    // so the next connection waits in its queue.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const places = new Semaphore(mostConnectionsAtOnce(openFiles));
    // ```
    let places: Arc<Semaphore> = Arc::new(Semaphore::new(most_connections_at_once(open_files)));
    loop {
        // What:
        // One place for the next connection.
        // Why:
        // Without a free place no connection is accepted.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const place = await places.acquire();
        // ```
        let Ok(place) = Arc::clone(&places).acquire_owned().await else {
            return Err(io::Error::other(
                "the network of the program lost its places for connections",
            ));
        };
        let (connection, _) = match door.accept().await {
            Ok(pair) => pair,
            Err(problem) => {
                drop(place);
                // What:
                // Whether the listening socket itself can no longer take connections.
                // Why:
                // A broken socket ends the leading,
                // while a filled descriptor table or a vanished connection lets it go on.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // if ([EBADF, ENOTSOCK, EINVAL, EOPNOTSUPP].includes(error.rawOsError)) throw error;
                // ```
                if matches!(
                    problem.raw_os_error(),
                    Some(libc::EBADF | libc::ENOTSOCK | libc::EINVAL | libc::EOPNOTSUPP)
                ) {
                    return Err(io::Error::other(format!(
                        "the socket of the program cannot take connections any more: {problem}"
                    )));
                }
                if problem.kind() != io::ErrorKind::Interrupted {
                    remark(&format!(
                        "secret: a connection of the program has to wait: {problem}"
                    ));
                    tokio::time::sleep(ACCEPT_ERROR_PAUSE).await;
                }
                continue;
            }
        };
        let connection_to: Arc<LeadTo> = Arc::clone(&to);
        tokio::spawn(async move {
            let _place = place;
            lead_and_tell(connection, connection_to).await;
        });
    }
}

/// What:
/// Leads one connection on,
/// and tells the person when that fails.
/// Why:
/// The program itself only sees that its connection ended.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const leadAndTell = (connection, to) => leadOne(connection, to).catch(problem => console.error(problem));
/// ```
async fn lead_and_tell(
    connection: TcpStream,
    to: Arc<LeadTo>,
) {
    if let Err(problem) = lead_one(connection, &to).await {
        remark(&format!("secret: {problem}"));
    }
}

/// What:
/// Reads which site a connection is for and leads it there.
/// Why:
/// What was read is sent on first,
/// so the site notices nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function leadOne(program: Socket, to: LeadTo): Promise<void>
/// ```
async fn lead_one(
    mut program: TcpStream,
    to: &LeadTo,
) -> io::Result<()> {
    program.set_nodelay(true)?;
    // What:
    // The site name and the start of the program's greeting,
    // read within the door's waiting limit.
    // Why:
    // The limit fits because the program is local and sends its greeting at once;
    // a connection that stops before saying its site gives its place to another.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const named = await withTimeout(readTheName(program), WAITING_LIMIT);
    // ```
    let named = match tokio::time::timeout(WAITING_LIMIT, read_the_name(&mut program)).await {
        Ok(read) => read?,
        Err(_) => {
            return Err(io::Error::new(
                io::ErrorKind::TimedOut,
                format!(
                    "the program did not say which site it wants within {} seconds, so its connection was ended",
                    WAITING_LIMIT.as_secs()
                ),
            ));
        }
    };
    let Some((name, start)) = named else {
        return Ok(());
    };
    let mut onward: TcpStream = match to {
        LeadTo::TheService {
            go_between,
            ..
        } => through(go_between, &name).await?,
        LeadTo::OnlyTo(sites) => straight(sites, &name).await?,
    };
    onward.set_nodelay(true)?;
    onward.write_all(&start).await?;
    // Either side may break off at any time,
    // and the other one notices it by itself.
    let _ended = copy_bidirectional(&mut program, &mut onward).await;
    return Ok(());
}

/// What:
/// Reads the beginning of a secure connection until the name of the site is known.
/// It gives back the name and everything that was read.
/// `None` means that the program closed the connection before that.
/// Why:
/// Some programs open connections only to see whether they can.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function readTheName(program: Socket): Promise<{ name: string; start: Uint8Array } | undefined>
/// ```
async fn read_the_name(program: &mut TcpStream) -> io::Result<Option<(String, Vec<u8>)>> {
    let mut acceptor: Acceptor = Acceptor::default();
    let mut start: Vec<u8> = Vec::new();
    loop {
        let read_before: usize = start.len();
        if program.read_buf(&mut start).await? == 0 {
            return Ok(None);
        }
        let mut new_part: &[u8] = &start[read_before..];
        while !new_part.is_empty() {
            acceptor.read_tls(&mut new_part)?;
        }
        match acceptor.accept() {
            Ok(Some(beginning)) => {
                let Some(name) = beginning
                    .client_hello()
                    .server_name()
                    .map(str::to_ascii_lowercase)
                else {
                    return Err(io::Error::other(
                        "the program did not say which site it wants, so its connection was ended",
                    ));
                };
                return Ok(Some((name, start)));
            }
            Ok(None) => {}
            Err((problem, _)) => {
                return Err(io::Error::other(format!(
                    "the program tried a connection that is not secure, and it was ended ({problem})"
                )));
            }
        }
    }
}

/// What:
/// Goes straight to a site,
/// if it is one of those allowed.
/// Why:
/// The service cannot look into this connection,
/// and it does not have to:
/// the program can send its real value only to these sites.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function straight(sites: Pattern[], name: string): Promise<Socket>
/// ```
async fn straight(
    sites: &[Pattern],
    name: &str,
) -> io::Result<TcpStream> {
    if !any_fits(sites, name) {
        let mut allowed: Vec<&str> = Vec::new();
        for site in sites {
            allowed.push(site.written());
        }
        return Err(io::Error::other(format!(
            "blocked: this program has a real secret and may only reach {}, not {name}",
            allowed.join(" or ")
        )));
    }
    return match TcpStream::connect((name, SECURE)).await {
        Ok(connection) => Ok(connection),
        Err(problem) => Err(io::Error::other(format!(
            "{name} cannot be reached: {problem}"
        ))),
    };
}

/// What:
/// Reads the service's answer for one site,
/// up to the empty line that ends it.
/// Why:
/// The service reaches the site before it begins to answer,
/// which may rightly take long;
/// once it has begun,
/// the rest comes at once.
/// So the two waits have bounds of their own,
/// and a service that hangs holds no connection for ever.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function answerOfTheService(connection: Reader, name: string, untilItBegins: number, untilTheNextByte: number): Promise<Uint8Array>
/// ```
async fn answer_of_the_service(
    connection: &mut (impl AsyncRead + Unpin),
    name: &str,
    until_it_begins: Duration,
    until_the_next_byte: Duration,
) -> io::Result<Vec<u8>> {
    let mut answered: Vec<u8> = Vec::new();
    // One byte at a time,
    // because what follows belongs to the program.
    while !answered.ends_with(b"\r\n\r\n") {
        let bound: Duration = if answered.is_empty() {
            until_it_begins
        } else {
            until_the_next_byte
        };
        match tokio::time::timeout(bound, connection.read_u8()).await {
            Ok(read) => answered.push(read?),
            Err(_) => {
                return Err(io::Error::new(
                    io::ErrorKind::TimedOut,
                    format!(
                        "the service did not answer for {name} within {} seconds, so its connection was ended",
                        bound.as_secs()
                    ),
                ));
            }
        }
    }
    return Ok(answered);
}

/// What:
/// Goes to a site through the service.
/// Why:
/// It is asked in the same way in which other programs ask it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function through(goBetween: string, name: string): Promise<Socket>
/// ```
async fn through(
    go_between: &str,
    name: &str,
) -> io::Result<TcpStream> {
    let mut connection: TcpStream = match TcpStream::connect(go_between).await {
        Ok(connection) => connection,
        Err(problem) => {
            return Err(io::Error::other(format!(
                "the service cannot be reached: {problem}"
            )));
        }
    };
    let request: String =
        format!("CONNECT {name}:{SECURE} HTTP/1.1\r\nHost: {name}:{SECURE}\r\n\r\n");
    connection.write_all(request.as_bytes()).await?;
    let answered: Vec<u8> = answer_of_the_service(
        &mut connection,
        name,
        A_SITE_IS_REACHED_WITHIN,
        WAITING_LIMIT,
    )
    .await?;
    if !answered.starts_with(b"HTTP/1.1 200") {
        return Err(io::Error::other(format!("{name} cannot be reached")));
    }
    return Ok(connection);
}

/// What:
/// Answers questions for addresses.
/// Why:
/// Something that is no question is passed over,
/// as every such service does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// socket.on('message', (question, from) => socket.send(answer(question), from));
/// ```
async fn answer_names(door: &UdpSocket) -> io::Result<()> {
    let mut packet: Vec<u8> = vec![0; LONGEST_PACKET];
    loop {
        let (length, from) = door.recv_from(&mut packet).await?;
        if let Some(reply) = answer(&packet[..length]) {
            door.send_to(&reply, from).await?;
        }
    }
}

/// What:
/// Leads packets of HTTP/3 to the service and its answers back.
/// Why:
/// Each connection of the program has a port of its own,
/// so it gets a socket of its own towards the service.
/// They all go away when the program ends.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// socket.on('message', (packet, from) => onwardFor(from).send(packet));
/// ```
async fn lead_packets(
    door: Arc<UdpSocket>,
    for_http3: Option<String>,
) -> io::Result<()> {
    let mut packet: Vec<u8> = vec![0; LONGEST_PACKET];
    let mut onward: HashMap<SocketAddr, Arc<UdpSocket>> = HashMap::new();
    loop {
        let (length, from) = door.recv_from(&mut packet).await?;
        let Some(service) = &for_http3 else {
            continue;
        };
        let known: Option<Arc<UdpSocket>> = onward.get(&from).cloned();
        let socket: Arc<UdpSocket> = match known {
            Some(socket) => socket,
            None => {
                let opened: Arc<UdpSocket> = Arc::new(UdpSocket::bind("127.0.0.1:0").await?);
                opened.connect(service).await?;
                tokio::spawn(lead_packets_back(
                    Arc::clone(&opened),
                    Arc::clone(&door),
                    from,
                ));
                onward.insert(from, Arc::clone(&opened));
                opened
            }
        };
        // A packet may get lost on any network,
        // and the program sends it again.
        let _lost = socket.send(&packet[..length]).await;
    }
}

/// What:
/// Leads the answers of the service back to one port of the program.
/// Why:
/// It ends when the socket breaks,
/// and the program then begins anew.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// onward.on('message', packet => door.send(packet, to));
/// ```
async fn lead_packets_back(
    onward: Arc<UdpSocket>,
    door: Arc<UdpSocket>,
    to: SocketAddr,
) {
    let mut packet: Vec<u8> = vec![0; LONGEST_PACKET];
    loop {
        let Ok(length) = onward.recv(&mut packet).await else {
            return;
        };
        if door.send_to(&packet[..length], to).await.is_err() {
            return;
        }
    }
}

/// What:
/// The tests of this file,
/// which are built only for testing.
/// Why:
/// They are kept in a file of their own beside this one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // leading_connections.unit.test.ts
/// ```
#[cfg(test)]
#[path = "leading_connections_tests.rs"]
mod tests;

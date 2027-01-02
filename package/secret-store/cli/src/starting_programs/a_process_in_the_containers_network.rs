//! What:
//! The helper that lives inside the network of the container.
//! Why:
//! It binds the door there and opens connections from inside,
//! where another container can be found by its name.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // Nothing alike: it enters a network namespace and reads the container's files.
//! ```

/// What:
/// Files and folders.
/// Why:
/// It opens the container's network namespace and mounts settings files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { openSync, realpathSync } from 'node:fs';
/// ```
use std::fs;

/// What:
/// The standard library's part for reading and writing.
/// Why:
/// Lines pass between the helpers and files are written into memory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: streams and buffers.
/// ```
use std::io::{
    self,
    Read,
    Write,
};

/// What:
/// Addresses of connections.
/// Why:
/// The door listens on `127.0.0.1` and reaches sites by their names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { createServer, connect } from 'node:net';
/// ```
use std::net::{
    Ipv4Addr,
    SocketAddr,
    SocketAddrV4,
    TcpListener,
    TcpStream,
    ToSocketAddrs,
};

/// What:
/// The numbers of open files.
/// Why:
/// The listening socket is handed to the other helper.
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
/// It carries the door and the connections back out.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Socket } from 'node:net';
/// ```
use std::os::unix::net::UnixStream;

/// What:
/// The types for paths.
/// Why:
/// The settings files have paths on this computer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a path is a string.
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// What:
/// A length of time.
/// Why:
/// A connection that is attempted from inside cannot wait for ever.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // A number of milliseconds.
/// ```
use std::time::Duration;

/// What:
/// The parser of a site's name and port.
/// Why:
/// A line from the other helper names the site and port,
/// and its checked parts keep the brackets out of the address.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { parseSite } from './a_site_at_the_door.ts';
/// ```
use crate::starting_programs::a_site_at_the_door::{
    SiteAtTheDoor,
    parse_site,
};

/// What:
/// Calls to the system about mounts and namespaces.
/// Why:
/// Only these calls can enter the container's network and keep the mounts private.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Nothing alike in Node.js.
/// ```
use rustix::{
    net::{
        AddressFamily,
        SocketFlags,
        SocketType,
        bind,
        listen,
        socket_with,
        sockopt::{
            set_socket_reuseaddr,
            set_socket_reuseport,
        },
    },
    thread::{
        LinkNameSpaceType,
        UnshareFlags,
        move_into_link_name_space,
        unshare_unsafe,
    },
};

/// What:
/// The largest message from the other helper.
/// Why:
/// A site and port fit in it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { LONGEST_INNER_MESSAGE } from './limits_of_the_door.ts';
/// ```
use crate::starting_programs::limits_of_the_door::{
    LISTENER_QUEUE_LENGTH,
    LONGEST_INNER_MESSAGE,
    REQUEST_SOCKET_MESSAGE,
};

/// What:
/// The steps that mounts and sockets need in another namespace.
/// Why:
/// They are shared with the network for a program of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { makeTheMountsPrivate, putInPlace, sendSockets } from './sockets_and_mounts_between_namespaces.ts';
/// ```
use crate::starting_programs::sockets_and_mounts_between_namespaces::{
    make_the_mounts_private,
    put_in_place,
    receive_sockets,
    send_sockets,
};

/// What:
/// Binds the door on `127.0.0.1` in the container's network.
/// Why:
/// Two containers in one network,
/// as in a pod or with `--network container:NAME`,
/// each start a door on the same port,
/// so both sockets ask Linux to share the port with `SO_REUSEPORT`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function bindTheDoor(port: number): Server;
/// ```
fn bind_the_door(port: u16) -> Result<TcpListener, String> {
    let socket = socket_with(
        AddressFamily::INET,
        SocketType::STREAM,
        SocketFlags::CLOEXEC,
        None,
    )
    .map_err(|problem| {
        return format!("the door socket cannot be made inside the container: {problem}");
    })?;
    set_socket_reuseaddr(&socket, true).map_err(|problem| {
        return format!("the door socket cannot reuse an address: {problem}");
    })?;
    set_socket_reuseport(&socket, true).map_err(|problem| {
        return format!("the door socket cannot share its port with another door: {problem}");
    })?;
    let address = SocketAddrV4::new(Ipv4Addr::LOCALHOST, port);
    bind(&socket, &address).map_err(|problem| {
        return format!(
            "the door cannot listen on 127.0.0.1:{port} inside the container: {problem}"
        );
    })?;
    let backlog: i32 = i32::try_from(LISTENER_QUEUE_LENGTH).map_err(|problem| {
        return format!("the door's queue cannot be sized: {problem}");
    })?;
    listen(&socket, backlog).map_err(|problem| {
        return format!(
            "the door cannot listen on 127.0.0.1:{port} inside the container: {problem}"
        );
    })?;
    return Ok(TcpListener::from(socket));
}

/// What:
/// The helper inside the network of the container.
/// It mounts the two settings files and a name switch that uses only them and DNS,
/// enters the container's network,
/// binds the door,
/// and opens connections from there when asked.
/// Why:
/// Only a process inside that network can reach another container in it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function liveInTheContainerNetwork(pid: number, port: number, names: string, hosts: string, channel: Socket, waiting: Duration): Promise<void>;
/// ```
pub(super) fn live_in_the_container_network(
    pid_number: u32,
    port: u16,
    names: &Path,
    hosts: &Path,
    channel: &mut UnixStream,
    waiting: Duration,
) -> Result<(), String> {
    // What:
    // Keeps mounts made here away from the rest of this computer.
    // Why:
    // The settings files are mounted over the host's files otherwise.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // unshareMountNamespace();
    // ```
    //
    // SAFETY: this process has a single thread and no other thread relies on its mount namespace.
    unsafe { unshare_unsafe(UnshareFlags::NEWNS) }.map_err(|problem| {
        return format!("the helper inside the container cannot have its own mounts: {problem}");
    })?;
    make_the_mounts_private().map_err(|problem| {
        return format!(
            "the mounts of the helper inside the container cannot be kept private: {problem}"
        );
    })?;
    put_a_setting_file(names, "/etc/resolv.conf")?;
    put_a_setting_file(hosts, "/etc/hosts")?;
    use_only_files_and_dns()?;
    // What:
    // The network namespace of the container process.
    // Why:
    // The door and every connection from inside belong to it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const namespace = open(`/proc/${pid}/ns/net`);
    // ```
    let namespace_path: String = format!("/proc/{pid_number}/ns/net");
    let namespace = fs::File::open(&namespace_path).map_err(|problem| {
        return format!(
            "the network of container process {pid_number} cannot be opened: {problem}"
        );
    })?;
    // What:
    // Moves this process into that network.
    // Why:
    // A rootless helper cannot return to this computer's network afterwards,
    // which is why the other helper stays there.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // setns(namespace.fd, 'network');
    // ```
    move_into_link_name_space(namespace.as_fd(), Some(LinkNameSpaceType::Network)).map_err(
        |problem| {
            return format!(
                "the helper cannot enter the network of container process {pid_number}: {problem}"
            );
        },
    )?;
    // What:
    // The door inside the container's network.
    // Why:
    // Programs in the container connect to `127.0.0.1` and this port.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const listener = server.listen(port, '127.0.0.1');
    // ```
    let listener: TcpListener = bind_the_door(port)?;
    // What:
    // Hands the listening socket to the other helper.
    // Why:
    // Only it stays in this computer's network and can reach the service.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // sendSocket(channel, listener);
    // ```
    send_sockets(channel, b"C", &[listener.as_fd()]).map_err(|problem| {
        return format!("the door cannot be handed to the other helper: {problem}");
    })?;
    drop(listener);
    loop {
        // What:
        // The one connection that the other helper handed over for a request.
        // Why:
        // Each request has a connection of its own,
        // so one that waits or answers late cannot reach another request.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const { received, sockets } = await receiveSockets(channel, message);
        // ```
        let mut message = [0u8; LONGEST_INNER_MESSAGE];
        let (received, sockets) = receive_sockets(channel, &mut message).map_err(|problem| {
            return format!("a request from the other helper cannot be read: {problem}");
        })?;
        if received == 0 && sockets.is_empty() {
            return Ok(());
        }
        if received != REQUEST_SOCKET_MESSAGE.len()
            || &message[..received] != REQUEST_SOCKET_MESSAGE
        {
            return Err(String::from(
                "the other helper sent a message without the mark of a request",
            ));
        }
        // What:
        // The end of the pair that belongs to this request alone.
        // Why:
        // This helper reads the site from it and answers over it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const request = sockets[0];
        // ```
        let Ok([request_descriptor]) = <[OwnedFd; 1]>::try_from(sockets) else {
            return Err(String::from(
                "the other helper sent a request without one connection",
            ));
        };
        let mut request: UnixStream = UnixStream::from(request_descriptor);
        // What:
        // One request answered on a thread of its own.
        // Why:
        // A lookup or connection that waits must not hold up another request.
        // Its number is bounded by the connections of the other helper.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // void answerTheRequestOnItsOwnThread(request, waiting);
        // ```
        answer_the_request_on_its_own_thread(request, waiting);
    }
}

/// What:
/// Starts a thread for one request from the other helper.
/// Why:
/// The helper inside reads its site and connects to it while other requests go on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function answerTheRequestOnItsOwnThread(request: Socket, waiting: Duration): void;
/// ```
fn answer_the_request_on_its_own_thread(
    mut request: UnixStream,
    waiting: Duration,
) {
    std::thread::spawn(move || {
        let _ = answer_request_from_inside(&mut request, waiting);
    });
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

// What:
// The C function that chooses where names are looked up.
// Why:
// Only it can replace the host's `/etc/nsswitch.conf` inside this process.
//
// In TS you'd write (pseudocode):
// ```ts
// // Nothing alike in Node.js.
// ```
unsafe extern "C" {
    /// What:
    /// Tells glibc which sources answer for one database.
    /// Why:
    /// `hosts` answers only from files and DNS after this.
    fn __nss_configure_lookup(
        database: *const libc::c_char,
        configuration: *const libc::c_char,
    ) -> libc::c_int;
}

/// What:
/// Makes the helper's name lookup use only files and DNS.
/// Why:
/// The host's settings may name a service of this computer such as systemd-resolved,
/// which must answer nothing here.
fn use_only_files_and_dns() -> Result<(), String> {
    // What:
    // The result of choosing the sources, zero on success.
    // Why:
    // A failure would let this computer answer for a name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const result = nssConfigureLookup('hosts', 'files dns');
    // ```
    //
    // SAFETY: both pointers name C strings that live for the call.
    let result: libc::c_int =
        unsafe { __nss_configure_lookup(c"hosts".as_ptr(), c"files dns".as_ptr()) };
    if result != 0 {
        return Err(format!(
            "the name lookup of the helper inside the container cannot be limited to files and DNS: {}",
            io::Error::last_os_error()
        ));
    }
    return Ok(());
}

/// What:
/// Mounts one file in place of a settings file of this computer.
/// Why:
/// Programs inside the container then read the files that Podman made for it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function putASettingFile(file: string, place: string): void;
/// ```
fn put_a_setting_file(
    file: &Path,
    place: &str,
) -> Result<(), String> {
    // What:
    // The place where the settings file really lives.
    // Why:
    // The usual place may be a link to another file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const target = realpathSync(place);
    // ```
    let target: PathBuf = match fs::canonicalize(place) {
        Ok(target) => target,
        Err(_) => PathBuf::from(place),
    };
    // What:
    // That place as text.
    // Why:
    // The mount call takes a path as text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const targetText = target.toString();
    // ```
    let target_text: &str = match target.to_str() {
        Some(text) => text,
        None => return Err(format!("the place {place} is not readable text")),
    };
    put_in_place(file, target_text).map_err(|problem| {
        return format!(
            "the file {} cannot be put at {place}: {problem}",
            file.display()
        );
    })?;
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
/// // a_process_in_the_containers_network.unit.test.ts
/// ```
#[cfg(test)]
#[path = "a_process_in_the_containers_network_tests.rs"]
mod tests;

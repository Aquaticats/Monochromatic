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
/// A failure of the name lookup answers its operating system error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: Error.
/// ```
use std::io;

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
    SocketAddrV4,
    TcpListener,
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
/// Answering one request from the other helper on a thread of its own.
/// Why:
/// The helper inside the container hands each request to the code in a file of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { answerTheRequestOnItsOwnThread } from './answering_requests_from_the_helper_inside.ts';
/// ```
use crate::starting_programs::answering_requests_from_the_helper_inside::answer_the_request_on_its_own_thread;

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
        let request: UnixStream = UnixStream::from(request_descriptor);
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

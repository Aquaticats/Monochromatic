//! What:
//! The steps that two processes in different networks take together.
//! One hands sockets over,
//! puts settings files in place,
//! and switches a network on.
//! Why:
//! A program in a network of its own needs those sockets,
//! and the door inside a container needs the same steps.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // Nothing alike: sockets pass between processes only by SCM_RIGHTS.
//! ```

/// What:
/// The standard library's part for reading and writing.
/// `IoSlice` and `IoSliceMut` are borrowed pieces of a message.
/// Why:
/// Every step here can be refused by Linux.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: Error.
/// ```
use std::io;

/// What:
/// Memory that is not filled in yet.
/// Why:
/// Linux writes the numbers of open sockets into it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Nothing alike: memory is always filled with zeros.
/// ```
use std::mem::MaybeUninit;

/// What:
/// Numbers of open sockets.
/// `BorrowedFd` lends a number and `OwnedFd` closes it when it goes away.
/// Why:
/// The caller keeps the sockets open until the handover is done.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // A file descriptor, which is a plain number.
/// ```
use std::os::fd::{
    AsRawFd,
    BorrowedFd,
    OwnedFd,
};

/// What:
/// A connection between two processes on this computer.
/// Why:
/// The sockets are sent over it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Socket } from 'node:net';
/// ```
use std::os::unix::net::UnixStream;

/// What:
/// The types for paths.
/// Why:
/// A settings file has a place and a target.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a path is a string.
/// ```
use std::path::Path;

/// What:
/// Calls to the system.
/// `rustix` offers them without the dangers that C has.
/// Why:
/// The standard library has no calls to pass sockets or mount files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Nothing alike in Node.js.
/// ```
use rustix::{
    cmsg_space,
    io::Errno,
    mount::{
        MountPropagationFlags,
        mount_bind,
        mount_change,
    },
    net::{
        AddressFamily,
        RecvAncillaryBuffer,
        RecvAncillaryMessage,
        RecvFlags,
        SendAncillaryBuffer,
        SendAncillaryMessage,
        SendFlags,
        SocketType,
        recvmsg,
        sendmsg,
        socket,
    },
};

/// What:
/// The most sockets that one message carries.
/// Why:
/// A network hands over three sockets at once and the door one,
/// and three is the largest number any caller needs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MOST_SOCKETS_IN_ONE_MESSAGE = 3;
/// ```
const MOST_SOCKETS_IN_ONE_MESSAGE: usize = 3;

/// What:
/// Sends one message with sockets attached to it.
/// Why:
/// Linux passes a socket to another process only this way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `socket.send(message, otherSocket)`.
/// ```
pub fn send_sockets(
    on: &UnixStream,
    message: &[u8],
    sockets: &[BorrowedFd<'_>],
) -> io::Result<()> {
    if sockets.len() > MOST_SOCKETS_IN_ONE_MESSAGE {
        return Err(io::Error::other("too many sockets for one message"));
    }
    // What:
    // The room that Linux writes the numbers of the sockets into.
    // Why:
    // `sendmsg` takes it as a borrowed buffer of unknown bytes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const room = new Uint8Array(cmsgSpace(MOST_SOCKETS_IN_ONE_MESSAGE));
    // ```
    let mut room = [MaybeUninit::uninit(); cmsg_space!(ScmRights(MOST_SOCKETS_IN_ONE_MESSAGE))];
    // What:
    // A buffer that attaches the socket numbers to the message.
    // Why:
    // The receiver gets them together with the message.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const attached = new AncillaryBuffer(room);
    // ```
    let mut attached: SendAncillaryBuffer<'_, '_, '_> = SendAncillaryBuffer::new(&mut room);
    // What:
    // `push` adds the numbers to the buffer, if there is room.
    // Why:
    // A message that cannot carry them would arrive without sockets.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!attached.push(sockets)) return new Error('there is no room for the sockets');
    // ```
    if !attached.push(SendAncillaryMessage::ScmRights(sockets)) {
        return Err(io::Error::other("there is no room for the sockets"));
    }
    // What:
    // `sendmsg` sends the message and the numbers together.
    // Why:
    // Linux copies the sockets into the receiver's open files.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await sendMessage(on, message, attached);
    // ```
    sendmsg(
        on,
        &[std::io::IoSlice::new(message)],
        &mut attached,
        SendFlags::empty(),
    )?;
    return Ok(());
}

/// What:
/// Receives one message and the sockets that came with it.
/// Why:
/// The sender attaches the sockets in the same call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `socket.recvmsg(buffer, room)`.
/// ```
pub fn receive_sockets(
    on: &UnixStream,
    message: &mut [u8],
) -> io::Result<(usize, Vec<OwnedFd>)> {
    // What:
    // Room for the socket numbers in the arriving message.
    // Why:
    // Without it the numbers stay in the kernel and are lost.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const room = new Uint8Array(cmsgSpace(MOST_SOCKETS_IN_ONE_MESSAGE));
    // ```
    let mut room = [MaybeUninit::uninit(); cmsg_space!(ScmRights(MOST_SOCKETS_IN_ONE_MESSAGE))];
    // What:
    // A buffer that collects the socket numbers from the message.
    // Why:
    // They arrive beside the bytes of the message.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const attached = new AncillaryBuffer(room);
    // ```
    let mut attached: RecvAncillaryBuffer<'_> = RecvAncillaryBuffer::new(&mut room);
    // What:
    // `recvmsg` reads the message and fills the buffer with its socket numbers.
    // Why:
    // It is the other half of `send_sockets`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const received = await receiveMessage(on, message, attached);
    // ```
    let received: usize = recvmsg(
        on,
        &mut [std::io::IoSliceMut::new(message)],
        &mut attached,
        RecvFlags::CMSG_CLOEXEC,
    )?
    .bytes;
    // What:
    // The open sockets that the kernel made for us.
    // Why:
    // Each number becomes an `OwnedFd`, so it closes when dropped.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const sockets = [];
    // ```
    let mut sockets: Vec<OwnedFd> = Vec::new();
    // What:
    // `drain` takes the attached parts out of the buffer.
    // Why:
    // Only the socket numbers are needed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const part of attached.drain()) { /* ... */ }
    // ```
    for part in attached.drain() {
        // What:
        // `ScmRights` holds the socket numbers.
        // Why:
        // Other kinds of attached data are not used here.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (part.kind === 'rights') sockets.push(...part.fds);
        // ```
        if let RecvAncillaryMessage::ScmRights(numbers) = part {
            sockets.extend(numbers);
        }
    }
    // What:
    // Gives back the count of message bytes and the sockets.
    // Why:
    // The caller picks the sockets it expects.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { received, sockets };
    // ```
    return Ok((received, sockets));
}

/// What:
/// Keeps changes to mounts inside this process's mount namespace.
/// Why:
/// Without it a file put in place here would appear on the whole computer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // mount --make-rprivate /
/// ```
pub fn make_the_mounts_private() -> io::Result<()> {
    // What:
    // Marks every mount below `/` as private to this namespace.
    // Why:
    // Shared mounts would carry later changes back out.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await mountChange('/', { private: true, recursive: true });
    // ```
    mount_change(
        "/",
        MountPropagationFlags::PRIVATE | MountPropagationFlags::REC,
    )?;
    return Ok(());
}

/// What:
/// Lets one file stand in the place of another.
/// Why:
/// A computer without that settings file needs no other one,
/// because programs then ask at the right place by themselves.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // mount --bind file place
/// ```
pub fn put_in_place(
    file: &Path,
    place: &str,
) -> io::Result<()> {
    // What:
    // `mount_bind` gives `place` the contents of `file`.
    // Why:
    // The program then reads the settings chosen for it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try { await mountBind(file, place); } catch (error) { /* ... */ }
    // ```
    return match mount_bind(file, place) {
        Ok(()) => Ok(()),
        Err(Errno::NOENT) => Ok(()),
        Err(problem) => Err(problem.into()),
    };
}

/// What:
/// Switches the new network on.
/// A new one has only the way of a computer to itself,
/// and that is switched off.
/// Why:
/// Without it not even `127.0.0.1` can be reached.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // ip link set lo up
/// ```
pub fn switch_the_network_on() -> io::Result<()> {
    // What:
    // A socket of any kind, only to name the network to Linux.
    // Why:
    // The order about a network is given through a socket.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const anySocket = socket('inet', 'dgram');
    // ```
    let any_socket: OwnedFd = socket(AddressFamily::INET, SocketType::DGRAM, None)?;
    // What:
    // `ifreq` is the form in which Linux takes orders about a network.
    // The first letters are the name `lo`,
    // and the rest is zero.
    // Why:
    // There is no function for this in `rustix`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const order = { name: 'lo', flags: UP | RUNNING };
    // ```
    //
    // SAFETY: `ifreq` is made of numbers only, so all zeros is a value of it.
    let mut order: libc::ifreq = unsafe { std::mem::zeroed() };
    // What:
    // Copies the two letters `lo` into the name of the order.
    // Why:
    // Linux knows the loopback network by that name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let i = 0; i < 2; i++) order.name[i] = 'lo'.charCodeAt(i);
    // ```
    for (letter, target) in b"lo".iter().zip(&mut order.ifr_name) {
        *target = libc::c_char::from_ne_bytes([*letter]);
    }
    // What:
    // The two flags that mean the network is on and can send.
    // Why:
    // A network that is only up cannot carry packets yet.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const on = IFF_UP | IFF_RUNNING;
    // ```
    let on: libc::c_int = libc::IFF_UP | libc::IFF_RUNNING;
    // What:
    // Writes the flags into the order.
    // Why:
    // `ioctl` takes them from there.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // order.flags = on;
    // ```
    order.ifr_ifru.ifru_flags = libc::c_short::try_from(on).map_err(io::Error::other)?;
    // What:
    // `ioctl` applies the order to the loopback network.
    // Why:
    // It returns zero on success.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const result = ioctl(anySocket, SIOCSIFFLAGS, order);
    // ```
    //
    // SAFETY: the socket is open, and the order is complete and lives until the call returns.
    let result: libc::c_int = unsafe {
        libc::ioctl(
            AsRawFd::as_raw_fd(&any_socket),
            libc::SIOCSIFFLAGS,
            &raw const order,
        )
    };
    // What:
    // Any number but zero is a refusal by Linux.
    // Why:
    // The caller has to know that the network did not turn on.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (result !== 0) throw new Error(lastOsError());
    // ```
    if result != 0 {
        return Err(io::Error::last_os_error());
    }
    return Ok(());
}

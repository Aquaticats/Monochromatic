//! What:
//! Gives a program a network in which only `secret` can be reached.
//! Why:
//! Some programs pay no attention to settings for a go-between.
//! In such a network they have no other way out.
//! Linux allows this to every person,
//! without the administrator.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // Nothing alike: this is `unshare --user --map-current-user --net --mount`.
//! ```

/// What:
/// Files and folders.
/// Why:
/// The program gets three settings files of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdir, rm, writeFile } from 'node:fs/promises';
/// ```
use std::fs::{
    self,
    DirBuilder,
};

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
use std::io::{
    self,
    IoSlice,
    IoSliceMut,
};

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
/// The sockets of the standard library.
/// Why:
/// They are opened inside of the network and used outside of it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { createServer } from 'node:net';
/// ```
use std::net::{
    TcpListener,
    UdpSocket,
};

/// What:
/// Numbers of open files and sockets.
/// `OwnedFd` closes its number when it goes away,
/// and `AsFd` borrows it.
/// Why:
/// The sockets are handed over by their numbers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // A file descriptor, which is a plain number.
/// ```
use std::os::fd::{
    AsFd,
    OwnedFd,
};

/// What:
/// Parts of the standard library that exist only on Unix-like systems.
/// Why:
/// The sockets go through a connection between the two processes,
/// and only the person may look into the folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdir } from 'node:fs/promises';
/// ```
use std::os::unix::{
    fs::DirBuilderExt,
    net::UnixStream,
};

/// What:
/// The types for paths.
/// Why:
/// Each settings file has a path and a place.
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
/// Calls to the system.
/// `rustix` offers them without the dangers that C has.
/// Why:
/// The standard library has none of these.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Nothing alike in Node.js.
/// ```
use rustix::{
    cmsg_space,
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
    process::{
        DumpableBehavior,
        getgid,
        getuid,
        set_dumpable_behavior,
    },
    thread::{
        UnshareFlags,
        unshare_unsafe,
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
/// The port of secure connections and of HTTP/3.
/// Why:
/// It is the number that the standard for `https` sets.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SECURE = 443;
/// ```
pub const SECURE: u16 = 443;

/// What:
/// The port at which questions for the address of a name are answered.
/// Why:
/// Every program expects it there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NAMES = 53;
/// ```
const NAMES: u16 = 53;

/// What:
/// The address of a computer for itself.
/// Why:
/// In the new network it is the only one there is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ITSELF = '127.0.0.1';
/// ```
const ITSELF: &str = "127.0.0.1";

/// What:
/// The settings files of the program:
/// where they are for it and what is in them.
/// Why:
/// With these,
/// a program asks for every name inside of its network.
/// The usual ones can lead to a service of the computer that answers from outside,
/// and then the program would try addresses it cannot reach.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SETTINGS = [['/etc/resolv.conf', 'nameserver 127.0.0.1\\n'] /* ... */];
/// ```
const SETTINGS: [(&str, &str); 3] = [
    ("/etc/resolv.conf", "nameserver 127.0.0.1\n"),
    (
        "/etc/nsswitch.conf",
        "passwd: files systemd\ngroup: files systemd\nhosts: files dns\n",
    ),
    ("/etc/hosts", "127.0.0.1 localhost\n"),
];

/// What:
/// The three sockets of the new network.
/// Why:
/// They are open in there and served from outside.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Doors = { secure: Server; http3: Socket; names: Socket };
/// ```
#[derive(Debug)]
pub struct Doors {
    /// Takes secure connections.
    pub secure: TcpListener,
    /// Takes packets of HTTP/3.
    pub http3: UdpSocket,
    /// Takes questions for addresses.
    pub names: UdpSocket,
}

/// What:
/// The settings files,
/// ready to be put in their places.
/// Why:
/// They are written before the program is started.
/// Between the two there is little that a process may safely do.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SettingsFiles = { folder: string; files: [string, string][] };
/// ```
#[derive(Debug)]
pub struct SettingsFiles {
    /// The folder they are in.
    folder: PathBuf,
    /// Each file with its place.
    files: Vec<(PathBuf, &'static str)>,
}

/// What:
/// Writing the files and taking them away again.
/// Why:
/// They are only needed until the program has started.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class SettingsFiles { /* ... */ }
/// ```
impl SettingsFiles {
    /// What:
    /// Writes them into a new folder that only the person can open.
    /// It fails if there is one of that name.
    /// Why:
    /// Somebody else could have made it to change the files in it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static async write(within: string): Promise<SettingsFiles>
    /// ```
    pub fn write(within: &Path) -> io::Result<SettingsFiles> {
        let folder: PathBuf = within.join(format!("secret-run-{}", std::process::id()));
        DirBuilder::new().mode(0o700).create(&folder)?;
        let mut files: Vec<(PathBuf, &'static str)> = Vec::new();
        for (number, (place, contents)) in SETTINGS.iter().enumerate() {
            let path: PathBuf = folder.join(number.to_string());
            fs::write(&path, contents)?;
            files.push((path, *place));
        }
        return Ok(SettingsFiles {
            folder,
            files,
        });
    }
}

/// What:
/// Deletes the folder.
/// Why:
/// Rust calls this by itself when the value goes away.
/// The program keeps seeing the files,
/// because Linux keeps a file for as long as it has a place somewhere.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// [Symbol.dispose]() { rmSync(this.#folder, { recursive: true }); }
/// ```
impl Drop for SettingsFiles {
    /// Deletes what `write` made.
    fn drop(&mut self) {
        if let Err(problem) = fs::remove_dir_all(&self.folder) {
            remark(&format!(
                "secret: {} is left over: {problem}",
                self.folder.display()
            ));
        }
    }
}

/// What:
/// Moves this process into a new network and hands its sockets to `outside`.
/// Why:
/// It is called in the new process,
/// right before that one becomes the program.
/// Everything it needs was prepared before.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function moveIntoANewNetwork(files: SettingsFiles, outside: Socket): void
/// ```
pub fn move_into_a_new_network(
    files: &SettingsFiles,
    outside: &UnixStream,
) -> io::Result<()> {
    let person: u32 = getuid().as_raw();
    let group: u32 = getgid().as_raw();
    // The installed command is closed to other programs.
    // This process is about to become an ordinary one,
    // and Linux lets only such a one describe itself in the next steps.
    set_dumpable_behavior(DumpableBehavior::Dumpable)?;
    // What:
    // `unsafe` marks a call whose rules the compiler cannot check.
    // Why:
    // The rule is that no other thread may count on what is given up here.
    // A new process has only this one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // unshare({ user: true, network: true, mounts: true });
    // ```
    //
    // SAFETY: this process was just made and has a single thread.
    unsafe {
        unshare_unsafe(UnshareFlags::NEWUSER | UnshareFlags::NEWNET | UnshareFlags::NEWNS)?;
    }
    // The person and the group stay the same inside.
    fs::write("/proc/self/setgroups", "deny")?;
    fs::write("/proc/self/uid_map", format!("{person} {person} 1"))?;
    fs::write("/proc/self/gid_map", format!("{group} {group} 1"))?;
    // From here on nothing that is put in place shows outside.
    mount_change(
        "/",
        MountPropagationFlags::PRIVATE | MountPropagationFlags::REC,
    )?;
    for (file, place) in &files.files {
        put_in_place(file, place)?;
    }
    switch_the_network_on()?;
    let secure: TcpListener = TcpListener::bind((ITSELF, SECURE))?;
    let http3: UdpSocket = UdpSocket::bind((ITSELF, SECURE))?;
    let names: UdpSocket = UdpSocket::bind((ITSELF, NAMES))?;
    let mut room = [MaybeUninit::uninit(); cmsg_space!(ScmRights(3))];
    let mut attached: SendAncillaryBuffer<'_, '_, '_> = SendAncillaryBuffer::new(&mut room);
    let sockets = [secure.as_fd(), http3.as_fd(), names.as_fd()];
    if !attached.push(SendAncillaryMessage::ScmRights(&sockets)) {
        return Err(io::Error::other("there is no room for the sockets"));
    }
    sendmsg(
        outside,
        &[IoSlice::new(b"3")],
        &mut attached,
        SendFlags::empty(),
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
fn put_in_place(
    file: &Path,
    place: &str,
) -> io::Result<()> {
    return match mount_bind(file, place) {
        Ok(()) => Ok(()),
        Err(rustix::io::Errno::NOENT) => Ok(()),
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
fn switch_the_network_on() -> io::Result<()> {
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
    for (letter, target) in b"lo".iter().zip(&mut order.ifr_name) {
        *target = libc::c_char::from_ne_bytes([*letter]);
    }
    let on: libc::c_int = libc::IFF_UP | libc::IFF_RUNNING;
    order.ifr_ifru.ifru_flags = libc::c_short::try_from(on).map_err(io::Error::other)?;
    // SAFETY: the socket is open, and the order is complete and lives until the call returns.
    let result: libc::c_int = unsafe {
        libc::ioctl(
            std::os::fd::AsRawFd::as_raw_fd(&any_socket),
            libc::SIOCSIFFLAGS,
            &raw const order,
        )
    };
    if result != 0 {
        return Err(io::Error::last_os_error());
    }
    return Ok(());
}

/// What:
/// Takes the three sockets over from the new process.
/// Why:
/// After this,
/// connections of the program can be served.
/// Those made earlier wait in line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function takeDoors(inside: Socket): Doors
/// ```
pub fn take_doors(inside: &UnixStream) -> io::Result<Doors> {
    let mut room = [MaybeUninit::uninit(); cmsg_space!(ScmRights(3))];
    let mut attached: RecvAncillaryBuffer<'_> = RecvAncillaryBuffer::new(&mut room);
    let mut message: [u8; 1] = [0];
    recvmsg(
        inside,
        &mut [IoSliceMut::new(&mut message)],
        &mut attached,
        RecvFlags::CMSG_CLOEXEC,
    )?;
    let mut sockets: Vec<OwnedFd> = Vec::new();
    for part in attached.drain() {
        if let RecvAncillaryMessage::ScmRights(numbers) = part {
            sockets.extend(numbers);
        }
    }
    let Ok([secure, http3, names]) = <[OwnedFd; 3]>::try_from(sockets) else {
        return Err(io::Error::other(
            "the new network did not hand over its sockets",
        ));
    };
    let doors: Doors = Doors {
        secure: TcpListener::from(secure),
        http3: UdpSocket::from(http3),
        names: UdpSocket::from(names),
    };
    doors.secure.set_nonblocking(true)?;
    doors.http3.set_nonblocking(true)?;
    doors.names.set_nonblocking(true)?;
    return Ok(doors);
}

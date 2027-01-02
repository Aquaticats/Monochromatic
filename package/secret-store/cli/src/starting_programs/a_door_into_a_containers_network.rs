//! What:
//! Opens a door at `127.0.0.1` inside the network of a container,
//! which leads to the service on this computer.
//! Why:
//! Podman starts it as a `createRuntime` hook.
//! The helper in the network of the container cannot go back to the network of this computer,
//! so two processes hand sockets between them.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // Nothing alike: this runs as a hook and forks two helpers.
//! ```

/// What:
/// An open file that keeps the lock on the certificates folder.
/// Why:
/// Its lock lasts as long as the helper process lives.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // A file descriptor.
/// ```
use std::fs::File;

/// What:
/// The standard library's part for reading and writing.
/// Why:
/// The state comes on standard input and the readiness answer comes through a pipe.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: streams and pipes.
/// ```
use std::io::{
    self,
    Read,
    Write,
};

/// What:
/// A listener on the door.
/// Why:
/// The helper receives it from the process inside the container.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Server } from 'node:net';
/// ```
use std::net::TcpListener;

/// What:
/// The numbers of open files.
/// Why:
/// The helper keeps its sockets across the cleanup.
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
/// It carries the sockets between the two helpers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Socket } from 'node:net';
/// ```
use std::os::unix::net::UnixStream;

/// What:
/// The types for paths.
/// Why:
/// `--names` and `--hosts` name files.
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
/// The command waits only a bounded time for the helper to open the door.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // A number of milliseconds.
/// ```
use std::time::Duration;

/// What:
/// Reading the state of the container.
/// Why:
/// Podman writes it as JSON on standard input.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `JSON.parse`.
/// ```
use serde::Deserialize;

/// What:
/// Calls to the system about a process.
/// Why:
/// The helper watches the container with a pidfd.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Nothing alike in Node.js.
/// ```
use rustix::process::{
    Pid,
    PidfdFlags,
    pidfd_open,
};

/// What:
/// The limits of the door.
/// Why:
/// The helpers and the answer use the same numbers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { LONGEST_INNER_MESSAGE, LONGEST_STARTUP_ANSWER, LONGEST_STATE, WAITING_LIMIT } from './limits_of_the_door.ts';
/// ```
use crate::starting_programs::limits_of_the_door::{
    FREE_PLACE_LIMIT,
    LONGEST_INNER_MESSAGE,
    LONGEST_STARTUP_ANSWER,
    LONGEST_STATE,
    WAITING_LIMIT,
};

/// What:
/// Receives the listening socket from the other helper.
/// Why:
/// The door is bound in the container and accepted here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { receiveSockets } from './sockets_and_mounts_between_namespaces.ts';
/// ```
use crate::starting_programs::sockets_and_mounts_between_namespaces::receive_sockets;

/// What:
/// The process that lives inside the container's network.
/// Why:
/// This side starts it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { liveInTheContainerNetwork } from './a_process_in_the_containers_network.ts';
/// ```
use crate::starting_programs::a_process_in_the_containers_network::live_in_the_container_network;

/// What:
/// The side that serves the connections of the container.
/// Why:
/// This side hands the door over to it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { serveTheDoor } from './serving_connections_at_the_door.ts';
/// ```
use crate::starting_programs::serving_connections_at_the_door::serve_the_door;

/// What:
/// What a helper gives up before it goes on alone.
/// Why:
/// Both helpers use it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { endWithTheParent, giveUpWhatAHelperDoesNotNeed, leaveTheTerminalBehind } from './what_a_helper_gives_up.ts';
/// ```
use crate::starting_programs::what_a_helper_gives_up::{
    end_with_the_parent,
    give_up_what_a_helper_does_not_need,
    leave_the_terminal_behind,
    raise_the_soft_open_file_limit_to_the_hard_one,
};

/// What:
/// Checks the files and the certificates folder of a container.
/// Why:
/// The hook reads them before the helpers start.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { checkSettingFile, checkCertificatesFolder, lockCertificatesFolder, removeCertificatesFolder } from './files_and_folders_of_a_container.ts';
/// ```
use crate::starting_programs::files_and_folders_of_a_container::{
    check_certificates_folder,
    check_setting_file,
    lock_certificates_folder,
    remove_certificates_folder,
};

/// What:
/// The state of the container that Podman writes on standard input.
/// Why:
/// The door needs the process number to watch the container and to enter its network.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ContainerState = { pid: number };
/// ```
#[derive(Deserialize)]
struct ContainerState {
    /// The process number of the container.
    pid: u32,
}

/// What:
/// Opens the door and returns once it listens.
/// Why:
/// Podman waits for a `createRuntime` hook to end,
/// and the helper goes on alone after that.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function openTheDoor(port: number, names: string, hosts: string): Promise<void>;
/// ```
pub fn open_the_door(
    port: u16,
    names_file: &Path,
    hosts_file: &Path,
    certificates_folder: Option<&Path>,
) -> Result<(), String> {
    // What:
    // The absolute path of the names file.
    // Why:
    // The helper changes its working folder to `/` before it mounts the file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const names = checkFile(namesFile, 'names');
    // ```
    let names: PathBuf = check_setting_file(names_file, "names")?;
    // What:
    // The absolute path of the hosts file.
    // Why:
    // It is mounted in the same step.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const hosts = checkFile(hostsFile, 'hosts');
    // ```
    let hosts: PathBuf = check_setting_file(hosts_file, "hosts")?;
    // What:
    // The absolute path of the certificates folder of this container.
    // Why:
    // The helper removes exactly this folder when the container ends.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const certificates = certificatesFolder ? checkFolder(certificatesFolder) : undefined;
    // ```
    let certificates: Option<PathBuf> = match certificates_folder {
        Some(folder) => Some(check_certificates_folder(folder)?),
        None => None,
    };
    // What:
    // The open handle whose lock keeps the certificates folder for this door.
    // Why:
    // The sweep removes only old folders that no door holds,
    // and the kernel drops this lock when the helper dies in any way.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const certificatesLock = certificates ? lockCertificatesFolder(certificates) : undefined;
    // ```
    let certificates_lock: Option<File> = match &certificates {
        Some(folder) => Some(lock_certificates_folder(folder)?),
        None => None,
    };
    // What:
    // The process number of the container.
    // Why:
    // It names the network to enter and the process to watch.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const pid = readContainerState(process.stdin);
    // ```
    let pid_number: u32 = read_container_state(io::stdin().lock())?;
    // What:
    // The process number as Linux uses it.
    // Why:
    // Rustix uses a signed number for a process number.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const rawPid = Number(pid);
    // ```
    let raw_pid: i32 = i32::try_from(pid_number).map_err(|_| {
        return format!("the process number {pid_number} of the container is too large");
    })?;
    // What:
    // The checked process number.
    // Why:
    // Rustix and the pidfd call take this type.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const process = rawPid;
    // ```
    let process: Pid = match Pid::from_raw(raw_pid) {
        Some(process) => process,
        None => {
            return Err(format!(
                "the process number {pid_number} of the container is not valid"
            ));
        }
    };
    // What:
    // The handle that rings when the container ends.
    // Why:
    // The door must end then, also when the container is killed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const pidfd = pidfdOpen(process);
    // ```
    let pidfd: OwnedFd = pidfd_open(process, PidfdFlags::NONBLOCK).map_err(|problem| {
        return format!("the container process {pid_number} cannot be watched: {problem}");
    })?;
    // What:
    // A pair of connected sockets between the helpers.
    // Why:
    // One lives here and one lives in the network of the container.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [outside, inside] = socketPair();
    // ```
    let (outer_side, inner_side) = UnixStream::pair()
        .map_err(|problem| return format!("the two helpers cannot be connected: {problem}"))?;
    // What:
    // A pipe from the helper back to this command.
    // Why:
    // This command returns only after the helper has the door open or has failed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [readyReader, readyWriter] = pipe();
    // ```
    let (ready_reader, ready_writer) = io::pipe()
        .map_err(|problem| return format!("the readiness pipe cannot be made: {problem}"))?;
    // What:
    // The new process that goes on alone.
    // Why:
    // This command ends so Podman stops waiting for it,
    // while the helper serves the container.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const helper = fork();
    // ```
    //
    // SAFETY: this command has a single thread when it forks.
    let helper: libc::pid_t = unsafe { libc::fork() };
    if helper < 0 {
        return Err(format!(
            "the door helper could not start: {}",
            io::Error::last_os_error()
        ));
    }
    if helper == 0 {
        drop(ready_reader);
        return be_the_helper(
            port,
            &names,
            &hosts,
            certificates.as_deref(),
            certificates_lock,
            pid_number,
            outer_side,
            inner_side,
            ready_writer,
            pidfd,
        );
    }
    // What:
    // Gives up the ends that belong to the helper.
    // Why:
    // This command must close them, so the pipe ends when the helper writes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // outside.close(); inside.close(); readyWriter.close(); pidfd.close();
    // ```
    drop(outer_side);
    drop(inner_side);
    drop(ready_writer);
    drop(pidfd);
    drop(certificates_lock);
    // What:
    // What the helper wrote before it closed the pipe.
    // Why:
    // One byte says whether the door listens, and the rest says why it does not.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const answer = await readAll(readyReader);
    // ```
    let mut answer: Vec<u8> = Vec::new();
    let mut limited_reader = ready_reader.take(LONGEST_STARTUP_ANSWER as u64);
    limited_reader.read_to_end(&mut answer).map_err(|problem| {
        return format!("the door helper did not answer: {problem}");
    })?;
    return match answer.first() {
        Some(b'1') => Ok(()),
        Some(b'0') => Err(format!(
            "the door could not be opened: {}",
            String::from_utf8_lossy(answer.get(1..).unwrap_or_default())
        )),
        _ => Err(String::from(
            "the door helper ended before the door was open",
        )),
    };
}

/// What:
/// Reads the state of the container from Podman's standard input.
/// Why:
/// The process number in it names the network to enter and the process to watch.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readContainerState(input: Readable): number;
/// ```
fn read_container_state(mut input: impl Read) -> Result<u32, String> {
    // What:
    // The bytes that Podman wrote, up to one more than the limit.
    // Why:
    // One extra byte shows that the state is too long.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const bytes = [];
    // ```
    let mut bytes: Vec<u8> = Vec::new();
    // What:
    // The bounded reader for the state.
    // Why:
    // A broken input must not fill memory.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const limited = input.take(LONGEST_STATE + 1);
    // ```
    let mut limited = input.by_ref().take((LONGEST_STATE + 1) as u64);
    limited.read_to_end(&mut bytes).map_err(|problem| {
        return format!("the state of the container could not be read: {problem}");
    })?;
    if bytes.len() > LONGEST_STATE {
        return Err(format!(
            "the state of the container is longer than {LONGEST_STATE} bytes"
        ));
    }
    // What:
    // The parsed state.
    // Why:
    // The process number is held in it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const state = JSON.parse(new TextDecoder().decode(bytes));
    // ```
    let state: ContainerState = serde_json::from_slice(&bytes).map_err(|problem| {
        return format!("the state of the container was not understood: {problem}");
    })?;
    if state.pid == 0 {
        return Err(String::from("the state of the container names no process"));
    }
    return Ok(state.pid);
}

/// What:
/// The helper process that lives in the network of this computer.
/// It starts the helper in the container's network,
/// waits for its door,
/// and then serves connections until the container ends.
/// Why:
/// This process must never leave,
/// because its parent waits for it only until the door is open.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function beTheHelper(port: number, names: string, hosts: string, pid: number, outside: Socket, inside: Socket, ready: Writable, pidfd: number): never;
/// ```
fn be_the_helper(
    port: u16,
    names: &Path,
    hosts: &Path,
    certificates: Option<&Path>,
    certificates_lock: Option<File>,
    pid_number: u32,
    outer_side: UnixStream,
    inner_side: UnixStream,
    mut ready_writer: std::io::PipeWriter,
    pidfd: OwnedFd,
) -> Result<(), String> {
    // What:
    // Keeps the lock on the certificates folder for this helper's whole life.
    // Why:
    // A sweep must not remove the folder while this helper serves the container,
    // and ending this process lets the kernel release the lock.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const keepLock = certificatesLock;
    // ```
    let held_certificates_lock: Option<File> = certificates_lock;
    // What:
    // The number of the open file whose lock is kept.
    // Why:
    // Giving up unneeded files must not close the lock of the certificates folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const lockFd = keepLock ? keepLock.fd : -1;
    // ```
    let lock_fd: libc::c_int = match &held_certificates_lock {
        Some(file) => file.as_raw_fd(),
        None => -1,
    };
    // What:
    // The process that lives in the network of the container.
    // Why:
    // It binds the door there and opens connections from inside.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const inner = fork();
    // ```
    //
    // SAFETY: this helper has a single thread when it forks.
    let inner: libc::pid_t = unsafe { libc::fork() };
    if inner < 0 {
        let problem: String = format!(
            "the helper inside the container could not start: {}",
            io::Error::last_os_error()
        );
        let _ = ready_writer.write_all(format!("0{problem}").as_bytes());
        let _ = ready_writer.flush();
        remove_certificates_folder(certificates);
        // SAFETY: this helper ends at once, and its parent reads the message from the pipe.
        unsafe { libc::_exit(1) };
    }
    if inner == 0 {
        // What:
        // The helper inside the container owns only its end of the socket pair.
        // Why:
        // The other end belongs to the helper on this side.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // outside.close(); readyWriter.close();
        // ```
        drop(outer_side);
        drop(ready_writer);
        // What:
        // The end of the socket pair that this helper keeps.
        // Why:
        // It sends the door and the connections back over it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let channel = inside;
        // ```
        let mut channel: UnixStream = inner_side;
        // What:
        // The result of everything inside the container.
        // Why:
        // A failure is written back so the command can show it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const outcome = await setupAndServe();
        // ```
        let outcome: Result<(), String> = (|| -> Result<(), String> {
            raise_the_soft_open_file_limit_to_the_hard_one().map_err(|problem| {
                return format!(
                    "the helper inside the container cannot raise its open file limit: {problem}"
                );
            })?;
            end_with_the_parent().map_err(|problem| {
                return format!(
                    "the helper inside the container cannot watch its parent: {problem}"
                );
            })?;
            give_up_what_a_helper_does_not_need(&[channel.as_raw_fd(), lock_fd]).map_err(
                |problem| {
                    return format!("the helper inside the container cannot give up what it does not need: {problem}");
                },
            )?;
            return live_in_the_container_network(
                pid_number,
                port,
                names,
                hosts,
                &mut channel,
                WAITING_LIMIT,
            );
        })();
        if let Err(problem) = outcome {
            let _ = channel.write_all(format!("E{problem}\n").as_bytes());
            // SAFETY: this helper ends at once after telling the other side what failed.
            unsafe { libc::_exit(1) };
        }
        // SAFETY: the other helper has ended its side or this helper was asked to end.
        unsafe { libc::_exit(0) };
    }
    // What:
    // The end of the socket pair that belongs to this side.
    // Why:
    // The helper inside the container got the other one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // inside.close();
    // ```
    drop(inner_side);
    // What:
    // Everything that has to be ready before the door opens.
    // Why:
    // Its failure goes back to the command through the readiness pipe.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const startup = giveUp() && receiveDoor();
    // ```
    let startup: Result<TcpListener, String> = (|| -> Result<TcpListener, String> {
        raise_the_soft_open_file_limit_to_the_hard_one().map_err(|problem| {
            return format!("the helper cannot raise its open file limit: {problem}");
        })?;
        leave_the_terminal_behind().map_err(|problem| {
            return format!("the helper cannot leave the terminal behind: {problem}");
        })?;
        give_up_what_a_helper_does_not_need(&[
            outer_side.as_raw_fd(),
            ready_writer.as_raw_fd(),
            pidfd.as_raw_fd(),
            lock_fd,
        ])
        .map_err(|problem| {
            return format!("the helper cannot give up what it does not need: {problem}");
        })?;
        return receive_the_door(&outer_side, WAITING_LIMIT);
    })();
    // What:
    // The door that the other helper handed over.
    // Why:
    // This side accepts connections on it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const listener = startup;
    // ```
    let listener: TcpListener = match startup {
        Ok(listener) => listener,
        Err(problem) => {
            let _ = ready_writer.write_all(format!("0{problem}").as_bytes());
            let _ = ready_writer.flush();
            drop(ready_writer);
            stop_the_other_helper(inner);
            remove_certificates_folder(certificates);
            // SAFETY: this helper ends at once and the command reads the message.
            unsafe { libc::_exit(1) };
        }
    };
    // What:
    // Tells the command that the door is open.
    // Why:
    // Only now may Podman go on with starting the container.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // ready.write('1'); ready.end();
    // ```
    if ready_writer.write_all(b"1").is_err() || ready_writer.flush().is_err() {
        drop(ready_writer);
        stop_the_other_helper(inner);
        remove_certificates_folder(certificates);
        // SAFETY: the command is gone, so the door is of no use.
        unsafe { libc::_exit(1) };
    }
    drop(ready_writer);
    // What:
    // Serves connections until the container ends.
    // Why:
    // The container process ends when its pidfd becomes readable.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const served = await serveDoor(port, listener, pidfd, outside);
    // ```
    let served: io::Result<()> =
        serve_the_door(port, listener, pidfd, outer_side, FREE_PLACE_LIMIT);
    // What:
    // Stops the helper inside the container.
    // Why:
    // No process of the door stays after the container ends.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // kill(inner, 'SIGKILL'); waitpid(inner);
    // ```
    stop_the_other_helper(inner);
    remove_certificates_folder(certificates);
    // SAFETY: this helper ends at once, with the outcome of its loop.
    unsafe { libc::_exit(if served.is_ok() { 0 } else { 1 }) }
}

/// What:
/// Stops the helper inside the container and waits for it.
/// Why:
/// Its process must not stay after this side ends or fails.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function stopTheOtherHelper(pid: number): void;
/// ```
fn stop_the_other_helper(pid: libc::pid_t) {
    if pid <= 0 {
        return;
    }
    // SAFETY: the number came from this process's own fork.
    let _ = unsafe { libc::kill(pid, libc::SIGKILL) };
    // What:
    // The exit status that Linux writes.
    // Why:
    // `waitpid` needs a place for it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let status = 0;
    // ```
    let mut status: libc::c_int = 0;
    // SAFETY: the number is this process's own child, and the status lives until the call returns.
    let _ = unsafe { libc::waitpid(pid, &raw mut status, 0) };
}

/// What:
/// Receives the listening socket from the helper inside the container.
/// Why:
/// The connection is bound in the container's network and accepted here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function receiveTheDoor(channel: Socket, waiting: Duration): Promise<Server>;
/// ```
fn receive_the_door(
    channel: &UnixStream,
    waiting: Duration,
) -> Result<TcpListener, String> {
    channel.set_read_timeout(Some(waiting)).map_err(|problem| {
        return format!("the door wait cannot be bounded: {problem}");
    })?;
    // What:
    // The room for the message that comes with the socket.
    // Why:
    // A failure is written as text in the same place.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const message = new Uint8Array(LONGEST_INNER_MESSAGE);
    // ```
    let mut message = [0u8; LONGEST_INNER_MESSAGE];
    // What:
    // The message and the sockets that arrived with it.
    // Why:
    // Success has one socket, failure has none and text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const { received, sockets } = await receiveSockets(channel, message);
    // ```
    let (received, sockets) = receive_sockets(channel, &mut message).map_err(|problem| {
        return format!("the helper inside the container did not hand over the door: {problem}");
    })?;
    channel.set_read_timeout(None).map_err(|problem| {
        return format!("the time limit cannot be removed again: {problem}");
    })?;
    if let Ok([listener]) = <[OwnedFd; 1]>::try_from(sockets) {
        return Ok(TcpListener::from(listener));
    }
    if received > 0 {
        // What:
        // What the other helper wrote before it ended.
        // Why:
        // It says why the door could not be opened.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const text = new TextDecoder().decode(message.slice(0, received));
        // ```
        let text: String = String::from_utf8_lossy(&message[..received]).into_owned();
        // What:
        // The sentence without its first marker letter and line break.
        // Why:
        // The command shows it to whoever reads the hook's error.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const words = text.replace(/^E/, '').trim();
        // ```
        let words: String = text.strip_prefix('E').unwrap_or(&text).trim().to_owned();
        return Err(words);
    }
    return Err(String::from(
        "the helper inside the container handed over no door",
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
/// // a_door_into_a_containers_network.unit.test.ts
/// ```
#[cfg(test)]
#[path = "a_door_into_a_containers_network_tests.rs"]
mod tests;

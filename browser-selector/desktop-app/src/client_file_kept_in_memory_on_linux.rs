//! Keeps the client's program file in memory while the picker server runs,
//! as Linux does it:
//! maps the file read-only and shared,
//! locks the mapping into memory,
//! and watches the file's folder so that a replacement of the file releases the old one.
//!
//! The client program stands beside the server program under the name below.
//! The server takes the new file over when it sees a replacement,
//! and runs as it did before when the system refuses the lock,
//! saying so once in its log.

/// The reader and writer of a program's own lines.
/// What:
///     `write_line` writes a line to standard error and never ends the program over it.
/// Why:
///     The server says in its log when it cannot keep the client file in memory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { writeLine } from './lines_written_to_standard_error.ts';
/// ```
use browser_selector_shared_by_client_and_server::lines_written_to_standard_error::write_line;
/// Linux's folder-change notifications.
/// What:
///     `inotify` creates a watch on a folder and reads the events the kernel records there.
///     Its sibling is polling the folder's metadata on a timer.
/// Why:
///     An install replaces the client's file while the server is idle,
///     and the server must release the old one without polling for hours.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { watch } from 'node:fs';
/// ```
use rustix::fs::inotify;
/// The errors of the safe Linux system-call library.
/// What:
///     `Errno` names one failure by the kernel's number;
///     its sibling `std::io::Error` carries the same number and a message.
/// Why:
///     A read of the watch can be interrupted by a signal and asks to try again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `error.code === 'EINTR'`.
/// ```
use rustix::io::Errno;
/// Making a file's memory mapping.
/// What:
///     `rustix::mm` holds `mmap`,
/// `mlock`,
/// `munlock` and `munmap`;
///     the sibling `std::fs::read` copies the file's bytes into a heap buffer instead.
/// Why:
///     A locked mapping of the client's own file is what keeps its pages in memory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No Node equivalent: the operating system maps the executable file itself.
/// ```
use rustix::mm;
/// The size of a memory page for locking.
/// What:
///     `rustix::param` reads kernel parameters that cannot be changed;
///     `page_size` is the size of one page of memory.
/// Why:
///     `mlock` locks whole pages,
/// so the log reports the exact amount locked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No Node equivalent: `os.constants` has no page size.
/// ```
use rustix::param::page_size;
/// A raw C pointer,
/// the kind of pointer `mmap` and `mlock` speak in.
/// What:
///     `c_void` is C's untyped pointer target.
///     Its sibling is Rust's own `u8` or typed pointers such as `*mut u8`.
/// Why:
///     The mapping functions return an address without a Rust type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a numeric address.
/// ```
use std::ffi::c_void;
/// An open file.
/// What:
///     `File` is a file this value owns,
///     closed when the value goes out of use.
///     Its sibling `&Path` only names a file and opens nothing.
/// Why:
///     The mapping is made from an open file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { openSync } from 'node:fs';
/// ```
use std::fs::File;
/// The standard library's input and output failures.
/// What:
///     The module `std::io`;
///     `io::Result` is "a value,
/// or why the file could not be kept".
/// Why:
///     Opening,
/// mapping,
/// locking and watching can each fail.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: `Error`.
/// ```
use std::io;
/// Storage for a value that may not yet be initialized.
/// What:
///     `MaybeUninit` is a box of uninitialized bytes until the kernel writes them.
///     Its sibling `Vec<u8>` is always initialized.
/// Why:
///     The inotify reader fills a buffer the kernel writes into.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // A preallocated `Buffer` that the native call fills.
/// ```
use std::mem::MaybeUninit;
/// The metadata of a file on Unix.
/// What:
///     `MetadataExt` adds `dev`,
/// `ino`,
/// `mtime` and `mtime_nsec` to file metadata.
/// Why:
///     The server tells a replaced file from the same one by these values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { statSync } from 'node:fs';
/// ```
use std::os::unix::fs::MetadataExt;
/// Reading the file's folder as a path.
/// What:
///     `Path` is a path lent to read,
/// `PathBuf` is an owned path.
///     Their siblings are `str` and `String`,
/// which are text rather than paths.
/// Why:
///     The client file's path and its folder are passed to the thread that watches them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a `string`.
/// ```
use std::path::{
    Path,
    PathBuf,
};
/// A channel whose receiver waits for one message.
/// What:
///     `mpsc` is Rust's "many senders,
/// one receiver" channel;
///     `sync_channel` gives it a bounded buffer,
/// and `channel` an unbounded one.
/// Why:
///     The server waits until the watcher thread has made its first mapping.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // A message channel with one value, as `MessageChannel` in a worker.
/// ```
use std::sync::mpsc;
/// Starting a thread.
/// What:
///     `thread::Builder` names a thread and reports why one could not be started.
/// Why:
///     The file is watched on a thread of its own while the server handles windows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Worker } from 'node:worker_threads';
/// ```
use std::thread;

/// What:
///     The file name of the client's program,
///     which stands beside the server's own file.
///     `&str` is borrowed text,
///     the sibling of the owned `String`.
/// Why:
///     The package's Cargo manifest and its install task use this name;
///     the server finds the client's file without a search or a setting.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CLIENT_PROGRAM_NAME = 'monochromatic-browser-selector';
/// ```
pub(crate) const CLIENT_PROGRAM_NAME: &str = "monochromatic-browser-selector";

/// What:
///     The sentence the server logs when it starts keeping the file,
///     whose exact text is looked for in the tests and in the log.
/// Why:
///     The amount locked is part of what the server did,
///     and one text keeps the log and the test from drifting apart.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const KEEPING_THE_FILE = 'keeping the client file in memory';
/// ```
pub(crate) const KEEPING_THE_FILE: &str = "keeping the client file in memory";

/// What:
///     A failure of an operating-system call with the action that failed in front of its words.
///     `action` is the borrowed text naming the step,
///     and `error` the failure it gave.
/// Why:
///     The log then says whether opening,
///     mapping or locking the client file failed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function describing(action: string, error: Error): Error {
///   const wrapped = new Error(`${action}: ${error.message}`);
///   return wrapped;
/// }
/// ```
fn describing(
    action: &str,
    error: io::Error,
) -> io::Error {
    // What:     `io::Error::new(kind, message)` builds a failure of the given kind with its own words.
    //           `format!` builds the text; the `!` marks a macro, code that writes code.
    // Why:      The caller keeps the failure's kind and gets the step that failed in its words.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return new Error(`${action}: ${error.message}`);
    // ```
    return io::Error::new(error.kind(), format!("{action}: {error}"));
}

/// What:
///     Starts the thread that keeps the client's file in memory,
///     and returns after the thread's first attempt,
///     so the server's listening means the file is already mapped when it could be.
///     `this_program` is the server's own file,
///     beside which the client's file stands.
/// Why:
///     A link starts the client while the server runs,
///     and the client's pages must not come from the disk.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function keepClientFileBeside(thisProgram: string): void {
///   startWatcher(join(dirname(thisProgram), CLIENT_PROGRAM_NAME));
/// }
/// ```
pub(crate) fn keep_client_file_beside(this_program: &Path) -> io::Result<()> {
    // What:     `.with_file_name(...)` replaces the last part of the path; `PathBuf` is built from the result.
    // Why:      Client and server are installed together under the same folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const clientPath = join(dirname(thisProgram), CLIENT_PROGRAM_NAME);
    // ```
    let client_path = this_program.with_file_name(CLIENT_PROGRAM_NAME);
    // What:     `mpsc::channel()` makes the two ends of a one-value channel.
    //           `let (ready_sender, ready_receiver) = ...` takes both ends out of the pair.
    // Why:      The server waits for the thread's first attempt before it starts accepting requests.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const { port1: readyReceiver, port2: readySender } = new MessageChannel();
    // ```
    let (ready_sender, ready_receiver) = mpsc::channel();
    // What:     `thread::Builder::new().name(...).spawn(closure)?` starts a thread with a name,
    //           running the closure, and `?` returns at once when no thread could be started.
    //           `move` gives the closure the path and the sender. `"client file".into()` turns the fixed
    //           text into owned text.
    // Why:      Watching for a replacement blocks in the kernel for hours, so it runs on its own thread.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // new Worker(() => watchClientFile(clientPath, readySender));
    // ```
    thread::Builder::new()
        .name("client file".into())
        .spawn(move || {
            // What:     `ClientFileKeeper { ... }` builds the record that holds the path and the mapping.
            // Why:      Its first attempt maps the file before the ready message is sent.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const keeper = new ClientFileKeeper(clientPath);
            // ```
            let mut keeper = ClientFileKeeper {
                path: client_path,
                held: None,
                reported_failure: false,
            };
            // What:     Takes the file over and logs a failure once.
            // Why:      The mapping exists before the server says it listens.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // keeper.replace();
            // ```
            keeper.replace();
            // What:     `.send(())` messages the wait is over; `let _ =` discards the failure when the receiver
            //           has already gone.
            // Why:      The server thread resumes after the first attempt.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // readySender.postMessage(undefined);
            // ```
            let _ = ready_sender.send(());
            // What:     Watches the folder and returns only on a failure to watch.
            // Why:      Normally it runs for the server's whole life.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // keeper.watch();
            // ```
            if let Err(error) = keeper.watch_for_replacements() {
                // What:     Writes one line naming the failure.
                // Why:      Without the watch, a replacement would not release the old file.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // writeLine(`picker server: cannot watch the client file: ${error}`);
                // ```
                write_line(&format!(
                    "picker server: the client file cannot be watched for changes: {error}"
                ));
                // What:     `loop { thread::park(); }` waits without using a processor until the process ends;
                //           `park` may wake by itself, so the loop parks again.
                // Why:      The mapping this keeper holds stays alive for the server's life.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // for (;;) Atomics.wait(new Int32Array(new SharedArrayBuffer(4)), 0, 0);
                // ```
                loop {
                    thread::park();
                }
            }
        })?;
    // What:     `.recv()` waits until the thread sends its first message; `is_err()` is true when it ended
    //           before sending one.
    // Why:      The server must not listen before the file is mapped and locked.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (await readyReceiver.receive() === closed) throw new Error('the client file watch did not start');
    // ```
    if ready_receiver.recv().is_err() {
        // What:     `io::Error::other(...)` builds a failure of no special kind from words.
        // Why:      The caller logs this and the server still runs.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // throw new Error('the client file keeper stopped before it started');
        // ```
        return Err(io::Error::other(
            "the client file keeper stopped before it started",
        ));
    }
    // What:     `Ok(())` is the success case of `Result`, carrying no value.
    // Why:      The server goes on to listen and serve requests.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return;
    // ```
    return Ok(());
}

/// What:
///     The client file that is mapped and locked,
///     with everything needed to release it and to tell whether the path still names it.
///     The address is kept as a number so the value may move to another thread,
///     since Rust's raw pointers do not move between threads by themselves.
/// Why:
///     The mapping is held until its value is dropped or the server exits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type HeldClientFile = { path: string; address: number; length: number; device: number; inode: number; size: number; modifiedSeconds: number; modifiedNanoseconds: number };
/// ```
struct HeldClientFile {
    /// Where the file stood when it was mapped.
    path: PathBuf,
    /// The numeric address of the mapping.
    address: usize,
    /// The file's length in bytes,
    /// as mapped.
    length: usize,
    /// The device number of the file's filesystem.
    device: u64,
    /// The file's inode number on that filesystem.
    inode: u64,
    /// The file's length when it was mapped.
    size: u64,
    /// The file's last modification time,
    /// in whole seconds.
    modified_seconds: i64,
    /// The nanoseconds part of that modification time.
    modified_nanoseconds: i64,
}

/// What:
///     Maps a file read-only and shared and locks its pages in memory.
/// Why:
///     The client program then starts without reading its own file from the disk.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function openAndLock(path: string): HeldClientFile;
/// ```
impl HeldClientFile {
    /// What:
    ///     Opens `path`,
    ///     maps all of it read-only and shared,
    ///     and locks the mapping.
    ///     `&Path` is a path lent to read.
    /// Why:
    ///     This is the one operation that puts the client's file in memory.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function openAndLock(path: string): HeldClientFile {
    ///   const file = openSync(path);
    ///   const stat = statSync(path);
    ///   const mapping = mmap(file, stat.size);
    ///   mlock(mapping, stat.size);
    ///   return { path, address: mapping, length: stat.size, ... };
    /// }
    /// ```
    fn open_and_lock(path: &Path) -> io::Result<Self> {
        // What:     `File::open(path)` opens the file for reading; `.map_err(|error| ...)` turns a failure into
        //           words; `|error|` is an arrow function's parameter; `?` returns the failure at once.
        // Why:      Without an open file the kernel cannot map it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const file = openSync(path, 'r');
        // ```
        let file = File::open(path)
            .map_err(|error| return describing("the client file could not be opened", error))?;
        // What:     `.metadata()?` asks the open file for its metadata.
        // Why:      Its length and identity decide the mapping and later replacements.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const metadata = fstatSync(file);
        // ```
        let metadata = file.metadata().map_err(|error| {
            return describing("the client file's metadata could not be read", error);
        })?;
        // What:     `.len()` is the file's length as a `u64` (64 bits without a sign);
        //           `usize::try_from` converts it to a count the size of an address, the sibling of `u32` and `u64`,
        //           and `?` returns the failure when the file does not fit this computer's memory.
        // Why:      `mmap` and `mlock` take lengths as `usize`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const length = Number(metadata.size);
        // ```
        let length = usize::try_from(metadata.len()).map_err(|_| {
            return io::Error::new(
                io::ErrorKind::InvalidData,
                "the client file is larger than this computer can map",
            );
        })?;
        // What:     `if length == 0 { ... }` stops before mapping nothing.
        // Why:      `mmap` and `mlock` with length zero fail with their own error; an empty file is not a program.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (length === 0) throw new Error('the client file is empty');
        // ```
        if length == 0 {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "the client file is empty",
            ));
        }
        // What:     `rustix::mm::mmap(null_mut(), length, ProtFlags::READ, MapFlags::SHARED, &file, 0)`
        //           asks the kernel to map the whole file: readable, shared with other mappings of the same file,
        //           starting at byte zero, with no fixed address (`null_mut()` lets the kernel choose).
        //           It is an unsafe call because it returns raw memory addresses; `?` returns its failure.
        // Why:      A shared read-only mapping is the file's own pages in memory, not a private copy.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const mapping = mmap(null, length, PROT_READ, MAP_SHARED, file, 0);
        // ```
        let mapping = unsafe {
            mm::mmap(
                std::ptr::null_mut(),
                length,
                mm::ProtFlags::READ,
                mm::MapFlags::SHARED,
                &file,
                0,
            )
        }
        .map_err(|error| {
            let converted: io::Error = error.into();
            return describing("the client file could not be mapped", converted);
        })?;
        // What:     `rustix::mm::mlock(mapping, length)` locks every page of the mapping into memory;
        //           the call is unsafe because it takes the raw `mapping` address, which was checked by `mmap`.
        //           `if let Err(error) = ...` runs its block when the system refuses.
        // Why:      Locked pages cannot be dropped from memory while the server runs.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // mlock(mapping, length);
        // ```
        if let Err(error) = unsafe { mm::mlock(mapping, length) } {
            // What:     `let _ = unsafe { mm::munmap(mapping, length) }` asks the kernel to remove the mapping
            //           again; `let _` discards the answer because the lock failure is what is returned.
            // Why:      The pages stay evictable, as they were before the server started.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // munmap(mapping, length);
            // ```
            let _ = unsafe { mm::munmap(mapping, length) };
            // What:     `.into()` converts the kernel error into `io::Error`; `describing` adds what failed.
            //           `Err(...)` is the failure case of `Result`, the tail expression here.
            // Why:      The caller logs the refusal and the server runs as it did before.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // throw new Error(`the client file could not be locked in memory: ${error.message}`);
            // ```
            let converted: io::Error = error.into();
            return Err(describing(
                "the client file could not be locked in memory",
                converted,
            ));
        }
        // What:     `drop(file)` closes the open file now; the mapping keeps the file's pages alive without it.
        // Why:      The server does not need one open file for each mapping.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // closeSync(file);
        // ```
        drop(file);
        // What:     `mapping as usize` stores the raw address as a number.
        // Why:      A number moves between threads without unsafe code, while a raw pointer does not.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const address = mapping;
        // ```
        let address = mapping as usize;
        // What:     `Ok(Self { ... })` builds the success value with the fields read from the metadata.
        // Why:      The holder can later unlock, unmap and compare the path's identity.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { path, address, length, device: metadata.dev, inode: metadata.ino, size: metadata.size, modifiedSeconds: metadata.mtime, modifiedNanoseconds: metadata.mtimeNs };
        // ```
        return Ok(Self {
            path: path.to_path_buf(),
            address,
            length,
            device: metadata.dev(),
            inode: metadata.ino(),
            size: metadata.len(),
            modified_seconds: metadata.mtime(),
            modified_nanoseconds: metadata.mtime_nsec(),
        });
    }

    /// What:
    ///     Whether the path still names this same file with the same size and modification time.
    ///     Answers false when the path is gone or its metadata cannot be read.
    /// Why:
    ///     An install replaces the file with another inode,
    ///     or a rewrite changes its time.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// stillAtPath(): boolean {
    ///   try {
    ///     const st = statSync(this.path);
    ///     return st.dev === this.device && st.ino === this.inode && st.size === this.size && st.mtimeMs === this.modifiedSeconds * 1000 + this.modifiedNanoseconds / 1e6;
    ///   } catch { return false; }
    /// }
    /// ```
    fn still_at_path(&self) -> bool {
        // What:     `let Ok(metadata) = ... else { ... };` takes the successful metadata out of the `Result`,
        //           or runs the block for a failure. `std::fs::metadata(&self.path)` reads the path's metadata now.
        // Why:      A path that is gone is no longer this file.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let metadata; try { metadata = statSync(this.path); } catch { return false; }
        // ```
        let Ok(metadata) = std::fs::metadata(&self.path) else {
            return false;
        };
        // What:     `==` compares numbers; `&&` is "and"; all five fields must match.
        // Why:      The device and inode catch a replacement, the size and times catch a rewrite in place.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return metadata.dev === this.device && metadata.ino === this.inode && metadata.size === this.size && metadata.mtime === this.modifiedSeconds && metadata.mtimeNs === this.modifiedNanoseconds;
        // ```
        return metadata.dev() == self.device
            && metadata.ino() == self.inode
            && metadata.len() == self.size
            && metadata.mtime() == self.modified_seconds
            && metadata.mtime_nsec() == self.modified_nanoseconds;
    }
}

/// What:
///     Releases the locked mapping when the holder goes out of use.
/// Why:
///     An update asks the server to give the old file up,
///     and the server leaving releases what it held.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No destructor equivalent for a plain object; a `using` resource calls close().
/// ```
impl Drop for HeldClientFile {
    /// What:
    ///     Unlocks the pages and removes the mapping.
    /// Why:
    ///     The old file's pages can then leave memory.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// close(): void { munlock(this.address, this.length); munmap(this.address, this.length); }
    /// ```
    fn drop(&mut self) {
        // What:     `self.address as *mut c_void` turns the stored number back into the raw address the kernel
        //           gave `mmap`; the two calls below take raw addresses and so are unsafe.
        // Why:      Each was returned by this holder's own `mmap` with the same length.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const address = this.address;
        // ```
        let address = self.address as *mut c_void;
        // What:     `mm::munlock(address, self.length)` lets the pages leave memory again;
        //           `let _` discards its answer because the holder has no caller to report to.
        // Why:      Without it a mapping that is no longer read would keep its pages locked until exit.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // munlock(address, this.length);
        // ```
        let _ = unsafe { mm::munlock(address, self.length) };
        // What:     `mm::munmap(address, self.length)` removes the mapping;
        //           `let _` discards its answer here too.
        // Why:      The old file is given up completely.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // munmap(address, this.length);
        // ```
        let _ = unsafe { mm::munmap(address, self.length) };
    }
}

/// What:
///     The state of the server's client file in memory:
///     the path it watches,
///     the mapping it holds or nothing,
///     and whether it has logged a failure.
/// Why:
///     One record owns the mapping and the watch for the server's life.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ClientFileKeeper = { path: string; held?: HeldClientFile; reportedFailure: boolean };
/// ```
struct ClientFileKeeper {
    /// The client file's path.
    path: PathBuf,
    /// The locked mapping,
    /// or nothing when the file could not be kept.
    held: Option<HeldClientFile>,
    /// Whether a failure to keep the file was already written to the log.
    reported_failure: bool,
}

/// What:
///     Replaces the held file and watches for its replacement.
/// Why:
///     These are the two operations the watcher thread performs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class ClientFileKeeper { replace(): void; watchForReplacements(): void; }
/// ```
impl ClientFileKeeper {
    /// What:
    ///     Drops the old mapping and tries to open and lock the file at the path.
    ///     When it cannot,
    ///     it logs the failure once and holds nothing.
    /// Why:
    ///     An update replaces the file,
    ///     and a refusal to lock must not stop the server.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// replace(): void {
    ///   this.held = undefined;
    ///   try { const held = HeldClientFile.openAndLock(this.path); this.held = held; writeLine(...); }
    ///   catch (error) { this.reportFailure(error); }
    /// }
    /// ```
    fn replace(&mut self) {
        // What:     `self.held = None` drops the old holder, whose `drop` unlocks and unmaps the old file.
        // Why:      The old file is given up before the new one is mapped.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.held = undefined;
        // ```
        self.held = None;
        // What:     `match` on the `Result` of `open_and_lock`: `Ok(held)` maps success, `Err(error)` failure.
        // Why:      The server keeps serving either way.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // try { this.held = HeldClientFile.openAndLock(this.path); } catch (error) { this.reportFailure(error); }
        // ```
        match HeldClientFile::open_and_lock(&self.path) {
            Ok(held) => {
                // What:     `page_size()` is the kernel's page size; `.div_ceil(...)` rounds up the division;
                //           `* page_size()` multiplies back to whole pages.
                // Why:      This is the number of bytes `mlock` actually charges.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const locked = Math.ceil(length / pageSize) * pageSize;
                // ```
                let page = page_size();
                let locked_bytes = held.length.div_ceil(page) * page;
                // What:     `self.held = Some(held)` puts the holder into the record.
                // Why:      The mapping stays alive until the next replacement or the process ends.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // this.held = held;
                // ```
                self.held = Some(held);
                // What:     Writes one line naming the file and the bytes locked; `format!` builds the text.
                // Why:      The log states how much of the lock budget the client takes.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // writeLine(`picker server: ${KEEPING_THE_FILE} (${locked_bytes} bytes locked)`);
                // ```
                write_line(&format!(
                    "picker server: {KEEPING_THE_FILE} ({} bytes locked)",
                    locked_bytes
                ));
            }
            Err(error) => {
                // What:     Logs the failure once through the record.
                // Why:      A refusal to lock is reported, and a later retry does not repeat it.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // this.reportFailure(error);
                // ```
                self.report_failure(&error);
            }
        }
    }

    /// What:
    ///     Logs why the file is not kept in memory,
    ///     the first time only.
    /// Why:
    ///     The brief asks for one line in the log when the system refuses the lock.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// reportFailure(error: Error): void {
    ///   if (this.reportedFailure) return;
    ///   this.reportedFailure = true;
    ///   writeLine(`picker server: the client file ${this.path} is not kept in memory: ${error.message}`);
    /// }
    /// ```
    fn report_failure(
        &mut self,
        error: &io::Error,
    ) {
        // What:     `if ... { return; }` leaves at once when a failure was already said.
        // Why:      The log gets one line, not one for each event.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (this.reportedFailure) return;
        // ```
        if self.reported_failure {
            return;
        }
        // What:     `self.reported_failure = true` records that the line is written.
        // Why:      Later failures of the same kind stay quiet.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.reportedFailure = true;
        // ```
        self.reported_failure = true;
        // What:     `.display()` writes the path for people; `format!` builds the line.
        // Why:      The log names the file and the operating system's reason.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // writeLine(`picker server: the client file ${this.path} is not kept in memory: ${error.message}`);
        // ```
        write_line(&format!(
            "picker server: the client file {} is not kept in memory: {error}",
            self.path.display()
        ));
    }

    /// What:
    ///     Watches the file's folder with inotify and replaces the held file whenever the client file changes.
    ///     Returns only when the watch cannot be set up or fails.
    /// Why:
    ///     An install replaces the client's file while the server may be idle;
    ///     the old file is released and the new one is taken over without waiting for the next server.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// watchForReplacements(): void {
    ///   const folder = dirname(this.path);
    ///   const watch = inotifyInit();
    ///   addWatch(watch, folder, IN_CLOSE_WRITE | IN_MOVED_TO | IN_MOVED_FROM | IN_DELETE | IN_CREATE | IN_ATTRIB);
    ///   for (;;) {
    ///     const event = readEvent(watch);
    ///     if (event.name === CLIENT_PROGRAM_NAME || event.queueOverflow) this.replace();
    ///   }
    /// }
    /// ```
    fn watch_for_replacements(&mut self) -> io::Result<()> {
        // What:     `.parent()` answers the folder containing the path, or nothing for a path with no folder;
        //           `.ok_or_else(...)` turns nothing into a failure from the closure; `?` returns it at once.
        // Why:      The watch is on the folder, so an atomic rename into the path is seen.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const folder = dirname(this.path);
        // ```
        let folder = self.path.parent().ok_or_else(|| {
            return io::Error::new(
                io::ErrorKind::InvalidInput,
                "the client file has no folder to watch",
            );
        })?;
        // What:     `inotify::init(inotify::CreateFlags::CLOEXEC)` creates the kernel's watch object;
        //           `CLOEXEC` makes programs this one starts close it; `?` returns its failure.
        // Why:      The watch must not leak into browsers the server starts.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const watch = inotifyInit(IN_CLOEXEC);
        // ```
        let watch = inotify::init(inotify::CreateFlags::CLOEXEC)?;
        // What:     `WatchFlags::CLOSE_WRITE | MOVED_TO | MOVED_FROM | DELETE | CREATE | ATTRIB | ONLYDIR` asks
        //           for changes to names in the folder; `ONLYDIR` refuses a path that is not a folder.
        //           `add_watch(&watch, folder, flags)` registers the watch, and `?` returns its failure.
        // Why:      A replacement by rename arrives as `MOVED_TO` with the client's name.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // addWatch(watch, folder, IN_CLOSE_WRITE | IN_MOVED_TO | IN_MOVED_FROM | IN_DELETE | IN_CREATE | IN_ATTRIB | IN_ONLYDIR);
        // ```
        inotify::add_watch(
            &watch,
            folder,
            inotify::WatchFlags::CLOSE_WRITE
                | inotify::WatchFlags::MOVED_TO
                | inotify::WatchFlags::MOVED_FROM
                | inotify::WatchFlags::DELETE
                | inotify::WatchFlags::CREATE
                | inotify::WatchFlags::ATTRIB
                | inotify::WatchFlags::ONLYDIR,
        )?;
        // What:     A buffer the kernel writes event records into, 4 KiB held uninitialized until then.
        // Why:      `Reader` reads many events at once into it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const buffer = Buffer.allocUnsafe(4096);
        // ```
        let mut buffer = [MaybeUninit::<u8>::uninit(); 4096];
        // What:     `Reader::new(&watch, &mut buffer)` builds the event iterator over the watch and buffer;
        //           `&watch` and `&mut buffer` lend them to it.
        // Why:      Events are read one at a time from the kernel.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const reader = inotifyReader(watch, buffer);
        // ```
        let mut reader = inotify::Reader::new(&watch, &mut buffer);
        // What:     `CLIENT_PROGRAM_NAME.as_bytes()` views the file name as bytes; `.as_bytes()` borrows them.
        // Why:      An event's file name is a byte string, so it is compared as bytes.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const clientName = Buffer.from(CLIENT_PROGRAM_NAME);
        // ```
        let client_name = CLIENT_PROGRAM_NAME.as_bytes();
        // What:     `loop { ... }` repeats until a `break` or a `return`.
        // Why:      The watch runs for the server's life.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (;;) { ... }
        // ```
        loop {
            // What:     `reader.next()` waits for one event; `match` takes `Ok(event)` or `Err(error)`.
            //           `Err(error) if error == Errno::INTR => continue` tries again after a signal;
            //           any other failure returns as an `io::Error`.
            // Why:      A signal may interrupt a blocking read without ending the watch.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // let event;
            // while (true) { try { event = reader.next(); break; } catch (e) { if (e.code === 'EINTR') continue; throw e; } }
            // ```
            let event = match reader.next() {
                Ok(event) => event,
                Err(error) if error == Errno::INTR => continue,
                Err(error) => {
                    let converted: io::Error = error.into();
                    return Err(converted);
                }
            };
            // What:     `event.file_name()` is the changed name as an `Option` of C string,
            //           `Some(name)` there is one, `None` the watch itself or the queue overflowed;
            //           `.to_bytes()` views the C string's bytes; `==` compares with the client's bytes.
            // Why:      Only a change to the client's own name, or an overflow that loses events,
            //           concerns the client's file.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const named = event.name === null || event.name === CLIENT_PROGRAM_NAME;
            // ```
            let named = match event.file_name() {
                Some(name) => name.to_bytes() == client_name,
                None => true,
            };
            // What:     `.contains(inotify::ReadFlags::QUEUE_OVERFLOW)` is true when the kernel lost events;
            //           `named || overflowed` asks whether to look at the path again.
            // Why:      A lost event might have been the client file's replacement.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const overflowed = event.mask & IN_Q_OVERFLOW;
            // ```
            let overflowed = event.events().contains(inotify::ReadFlags::QUEUE_OVERFLOW);
            // What:     `if named || overflowed { ... }` refreshes the held file.
            // Why:      The path's current metadata decides whether the held mapping is still the file.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (named || overflowed) this.refreshIfChanged();
            // ```
            if named || overflowed {
                // What:     `self.held.as_ref().is_some_and(|held| ...)` is true when there is a holder and its
                //           test holds; `|held|` is an arrow function with its parameter between the bars.
                // Why:      An event on another name, or a chmod that left the file the same, needs no work.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const unchanged = this.held?.stillAtPath() ?? false;
                // ```
                let unchanged = self.held.as_ref().is_some_and(|held| {
                    return held.still_at_path();
                });
                // What:     `if unchanged { continue; }` skips to the next event.
                // Why:      The same file still stands at the path and stays mapped.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // if (unchanged) continue;
                // ```
                if unchanged {
                    continue;
                }
                // What:     Replaces the old holder with a new mapping or logs why it cannot.
                // Why:      The old file is given up and the new file is taken over.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // this.replace();
                // ```
                self.replace();
            }
        }
    }
}

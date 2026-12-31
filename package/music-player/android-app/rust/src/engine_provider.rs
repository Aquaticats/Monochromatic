//! A provider can return a pipe instead of a file.
//! The worker polls for audio data and replacement together,
//! so an idle provider cannot keep a new load or engine shutdown waiting for its first byte.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export class Provider implements Read {
//!   read(output: Uint8Array): Promise<number>;
//! }
//! ```

/// What:
///     `monochromatic_audio_decode::source::MediaSource` is the shared decoder's trait for a byte source.
///     It extends Rust's `Read` and `Seek` traits and adds two questions:
///     whether the source can seek,
///     and whether it knows its total byte length.
///     Its siblings are a plain `std::fs::File`,
///     which implements it for regular files,
///     and `std::io::Cursor`,
///     which implements it for bytes already in memory.
/// Why:
///     The Android engine hands provider pipes and held files to the same shared decoder,
///     and `MediaSource` is the one abstraction the decoder accepts without knowing which kind it got.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { MediaSource } from "../../../../audio-decode/core-rust/src/source.ts";
/// ```
use monochromatic_audio_decode::source::MediaSource;

/// What:
///     `std` is Rust's standard library.
///     `fs::File` is an owned operating-system file handle.
///     Its sibling `std::fs::File` opened from a path is the same type,
///     while `BorrowedFd` only borrows another owner's descriptor and does not close it.
/// Why:
///     The provider wraps the file descriptor that Kotlin passed into the engine,
///     and `File` owns that duplicate so closing the provider closes exactly its own handle.
///
/// What:
///     `io` is the standard input/output module,
///     which holds the `Read` and `Seek` traits and the `io::Result` and `io::Error` types.
///     `ErrorKind` is the enum of broad categories an `io::Error` carries.
///     Its sibling `io::Error` keeps both that category and the operating system's message,
///     while `ErrorKind` alone is what `poll` and the marker checks compare.
/// Why:
///     This adapter implements `Read` and `Seek` over the provider file,
///     and its cancellation answer must use the same category a held file uses (`WouldBlock`)
///     so the engine treats a replaced provider as an interrupted read rather than a broken file.
///
/// What:
///     `Read` is the trait whose `read` method fills a caller's byte buffer,
///     `Seek` is the trait whose `seek` method moves a source to a byte position,
///     and `SeekFrom` is the enum saying whether that position is absolute or relative.
///     Their siblings are `AsyncRead` and `AsyncSeek`,
///     which need an async runtime;
///     this provider is read by a blocking worker thread,
///     so the blocking traits fit.
/// Why:
///     `MediaSource: Read + Seek` requires both traits,
///     and the shared decoder calls `seek` only when opening a seekable source;
///     this provider refuses every seek instead of pretending to support one.
///
/// What:
///     `os::fd::AsRawFd` is the trait that turns an owned file or socket into its bare integer descriptor.
///     Its sibling `std::os::fd::RawFd` is that integer type by itself,
///     which carries no ownership and does not close the handle.
/// Why:
///     `libc::poll` takes raw descriptor numbers rather than Rust file values,
///     so `as_raw_fd` borrows the number out of each owned handle for the duration of the call.
///
/// What:
///     `os::unix::net::UnixStream` is one end of a connected pair of local Unix-domain sockets.
///     Its sibling `std::os::unix::net::UnixListener` waits for incoming connections,
///     while a stream pair connects two ends made together in one process.
/// Why:
///     The provider and the engine hold the two ends of one private socket pair.
///     Dropping the engine's end wakes `poll` on the provider's end,
///     which is how a replacement load or shutdown interrupts an idle read without a timer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { openSync } from "node:fs";
/// import type { Readable } from "node:stream";
/// // Built in: `openSync` returns a numeric descriptor, `Error` carries a `kind`, and `node:net` sockets stand in for the pair.
/// ```
use std::{
    fs::File,
    io::{
        self,
        ErrorKind,
        Read,
        Seek,
        SeekFrom,
    },
    os::{
        fd::AsRawFd,
        unix::net::UnixStream,
    },
};

/// What:
///     `Provider` is the byte source that reads one provider pipe while watching for cancellation.
///     `input` is the file the provider returned,
///     and `cancelled` is the read end of a private socket pair whose other end the engine keeps.
///     Its sibling `std::fs::File` reads the same bytes but cannot be interrupted while idle,
///     because a blocking read on a file descriptor has no second event to wait for.
/// Why:
///     A provider pipe may stay silent for a long time,
///     and the engine must still wake to load a replacement track or stop its worker.
///     Watching both descriptors in one `poll` call lets the worker sleep with no timer
///     and gives cancellation priority over bytes that arrived at the same moment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Provider = { input: File; cancelled: Socket };
/// ```
pub(super) struct Provider {
    /// What:
    ///     `input: File` is the operating-system handle for the provider's pipe or file descriptor.
    ///     It is owned by this provider,
    ///     so dropping the provider closes its duplicate handle.
    /// Why:
    ///     The bytes being played come from this handle,
    ///     and closing only our duplicate leaves the caller's original descriptor open.
    input: File,
    /// What:
    ///     `cancelled: UnixStream` is the reading end of the private cancellation socket pair.
    ///     The engine keeps the matching writing end and drops it to signal cancellation.
    /// Why:
    ///     `poll` can watch this descriptor beside `input`,
    ///     and a closed peer makes it report an event even while the provider pipe stays silent.
    cancelled: UnixStream,
}

/// What:
///     The `impl Provider` block holds the constructor that creates the private cancellation pair.
/// Why:
///     A fresh pair must be made together with the provider,
///     so an old wakeup from a previous stream can never reach its replacement.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Provider.new(input): [Provider, cancelHandle]
/// ```
impl Provider {
    /// What:
    ///     `new` wraps `input` and creates a fresh connected `UnixStream` pair.
    ///     It returns the provider holding the read end as `cancelled`,
    ///     and the other socket end as `handle` for the engine to keep.
    ///     `UnixStream::pair()` returns an `io::Result`,
    ///     and the `?` propagates a creation failure
    ///     as the function's error before any provider exists.
    /// Why:
    ///     The engine stores `handle` beside the channel sender,
    ///     and dropping or replacing it closes the peer so the provider's `poll` wakes.
    ///     A pair per loaded pipe keeps each cancellation signal tied to one provider stream.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static new(input: File): [Provider, Socket] {
    ///   const [cancelled, handle] = socketPair();
    ///   return [{ input, cancelled }, handle];
    /// }
    /// ```
    pub(super) fn new(input: File) -> io::Result<(Self, UnixStream)> {
        // What:
        //     `UnixStream::pair()` creates two connected ends of a local socket in one call.
        //     The result is `Ok((cancelled, handle))` on success and an `io::Error` otherwise.
        // Why:
        //     Both ends must be made together so the engine has a handle it can drop later.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const [cancelled, handle] = socketPair();
        // ```
        let (cancelled, handle) = UnixStream::pair()?;
        // What:
        //     `Ok((Self { input, cancelled }, handle))` constructs the provider and pairs it
        //     with the engine's socket end inside the success variant of `io::Result`.
        // Why:
        //     Returning both together lets the caller store the handle before the provider is read,
        //     so cancellation is already armed when the worker starts waiting.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return [{ input, cancelled }, handle];
        // ```
        return Ok((
            Self {
                input,
                cancelled,
            },
            handle,
        ));
    }
}

/// What:
///     The `impl MediaSource for Provider` block tells the shared decoder this source is a pipe
///     whose total length is unknown.
/// Why:
///     The decoder uses these answers to choose streaming access,
///     keep a replay window,
///     and avoid seeking to a file end it cannot reach.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Provider is a non-seekable MediaSource with no known byte length.
/// ```
impl MediaSource for Provider {
    /// What:
    ///     `is_seekable` answers `false` because a provider pipe cannot move back to an earlier byte.
    /// Why:
    ///     `prepare` turns a non-seekable source into a streaming source with a replay window,
    ///     and claiming seekability would make the decoder call a seek this provider refuses.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// isSeekable(): boolean { return false; }
    /// ```
    fn is_seekable(&self) -> bool {
        // A provider pipe has no random access to earlier bytes.
        return false;
    }

    /// What:
    ///     `byte_len` answers `None` because a provider pipe does not declare how many bytes it will send.
    ///     Its sibling `Some(length)` is used by a regular file or a held file whose size is known.
    /// Why:
    ///     A streaming read must not try to learn the end by seeking,
    ///     so the decoder needs to distinguish an unknown length from a length of zero.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// byteLen(): number | undefined { return undefined; }
    /// ```
    fn byte_len(&self) -> Option<u64> {
        // Unknown length is the absent `Option` case, not a zero-byte file.
        return None;
    }
}

/// What:
///     The `impl Seek for Provider` block refuses every seek attempt on a provider pipe.
/// Why:
///     The trait is required by `MediaSource`,
///     and returning an unsupported error keeps a mistaken seek from hanging or reading the wrong bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Seek throws Unsupported for every position.
/// ```
impl Seek for Provider {
    /// What:
    ///     `seek` ignores the requested `SeekFrom` position and returns an `Unsupported` `io::Error`.
    ///     `ErrorKind::Unsupported.into()` converts the category enum into a full `io::Error` value.
    /// Why:
    ///     A provider pipe carries bytes once and cannot rewind,
    ///     so any seek is a refusal rather than a silent wrong-position read.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// seek(_: SeekFrom): number { throw new Error("Unsupported"); }
    /// ```
    fn seek(
        &mut self,
        _: SeekFrom,
    ) -> io::Result<u64> {
        // What:
        //     `ErrorKind::Unsupported.into()` converts the error category into an `io::Error`.
        //     `Err(...)` wraps it as the failure variant of `io::Result`.
        // Why:
        //     `Seek` requires an `io::Result`, and every position on this pipe is unsupported.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // throw new Error("Unsupported");
        // ```
        return Err(ErrorKind::Unsupported.into());
    }
}

/// What:
///     `poll_readable` builds one `libc::pollfd` asking to wait until `fd` is readable.
///     Its sibling `poll` waits on two of these records together.
/// Why:
///     The read loop needs two identical poll descriptors for the input and cancellation handles,
///     and a named function keeps the mapping free of a zero-capture closure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pollReadable(fd: number): { fd: number; events: number; revents: number } {
///   return { fd, events: POLLIN, revents: 0 };
/// }
/// ```
fn poll_readable(fd: std::os::fd::RawFd) -> libc::pollfd {
    // Build the poll descriptor asking for readable events on this handle.
    return libc::pollfd {
        fd,
        events: libc::POLLIN,
        revents: 0,
    };
}

/// What:
///     The `impl Read for Provider` block supplies the blocking read that waits on both the pipe and cancellation.
/// Why:
///     The shared decoder reads bytes through this method,
///     and its `poll` loop is what makes an idle provider interruptible without a timer or extra worker.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Provider.read waits for either the input bytes or the cancellation signal.
/// ```
impl Read for Provider {
    /// What:
    ///     `read` fills `output` with bytes from the provider,
    ///     waiting until input is readable,
    ///     the provider closes,
    ///     or the engine drops its cancellation handle.
    ///     A cancellation event takes precedence over readable data and returns a `WouldBlock` `io::Error`.
    /// Why:
    ///     No timer or extra worker is needed to interrupt a pending read:
    ///     the cancellation socket is one more descriptor in the same `poll` call.
    ///     Returning `WouldBlock` matches the category the held file uses for a cancelled read,
    ///     so an engine replacement or shutdown does not look like a broken drive.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// read(output: Uint8Array): Promise<number> {
    ///   if (output.length === 0) return 0;
    ///   await Promise.race([readable(input), closed(cancelled)]);
    ///   ...
    /// }
    /// ```
    fn read(
        &mut self,
        output: &mut [u8],
    ) -> io::Result<usize> {
        // What:
        //     `output.is_empty()` is true when the caller offered a zero-length buffer.
        //     `return Ok(0)` answers "zero bytes read" immediately, the standard contract for an empty read.
        // Why:
        //     A zero-length read must not wait for a provider that may never send data.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (output.length === 0) return 0;
        // ```
        if output.is_empty() {
            return Ok(0);
        }
        // What:
        //     `let mut events = [self.input.as_raw_fd(), self.cancelled.as_raw_fd()].map(...)`
        //     builds a two-element array of `libc::pollfd` records, one per descriptor.
        //     `as_raw_fd()` borrows each owned handle's integer number;
        //     `poll_readable` turns each number into a `pollfd` asking for `POLLIN` (readable) events.
        //     `events: libc::POLLIN` is the event mask to wait for, and `revents: 0` is cleared for `poll` to fill.
        //     `mut` allows `poll` to write the reported events into the array.
        // Why:
        //     One `poll` call must wait on both the data pipe and the cancellation socket,
        //     and `pollfd` is the structure the operating system's `poll` call reads and updates.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const events = [toPollFd(input.fd), toPollFd(cancelled.fd)];
        // ```
        let mut events = [self.input.as_raw_fd(), self.cancelled.as_raw_fd()].map(poll_readable);
        loop {
            // What:
            //     `unsafe { libc::poll(...) }` calls the operating system's polling function.
            //     `events.as_mut_ptr()` lends the array's first element as a raw pointer for the call,
            //     `events.len() as libc::nfds_t` converts the array length to the C integer type `poll` expects,
            //     and `-1` asks it to wait with no timeout.
            //     The `unsafe` block is required because Rust cannot check the foreign function's pointer use;
            //     the comment above the call states why the pointer stays valid for the duration.
            //     `ready` holds the number of descriptors with events, or `-1` on error.
            // Why:
            //     Sleeping in the operating system with no timeout is what avoids a polling timer,
            //     and the array lives on this stack frame for the whole call so its pointer cannot dangle.
            // Gotcha:
            //     `events.len() as libc::nfds_t` narrows `usize` to the platform's `nfds_t`;
            //     two entries always fit, which is why the cast cannot truncate here.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const ready = os.poll(events, -1);
            // ```
            let ready =
                unsafe { libc::poll(events.as_mut_ptr(), events.len() as libc::nfds_t, -1) };
            // What:
            //     `ready < 0` means `poll` itself failed.
            //     `io::Error::last_os_error()` builds an `io::Error` from the operating system's last error value,
            //     and `error.kind()` reads its category.
            //     `ErrorKind::Interrupted` means a signal interrupted the wait before any event;
            //     `continue` re-enters the loop to wait again with the same descriptors.
            //     Any other error returns `Err(error)` to the caller.
            // Why:
            //     A signal can interrupt `poll` without anything being wrong,
            //     and the standard Rust read contract retries it; a real poll failure must reach the decoder.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (ready < 0) {
            //   const error = lastError();
            //   if (error.kind === "Interrupted") continue;
            //   throw error;
            // }
            // ```
            if ready < 0 {
                let error = io::Error::last_os_error();
                if error.kind() == ErrorKind::Interrupted {
                    continue;
                }
                return Err(error);
            }
            // What:
            //     `events[1].revents` is the event mask `poll` reported for the cancellation socket.
            //     A non-zero mask means the engine dropped its handle, so this read is cancelled.
            //     `return Err(ErrorKind::WouldBlock.into())` converts the category into an `io::Error`
            //     and returns it as the read failure.
            // Why:
            //     Cancellation is checked before the data pipe so a replacement stream wins
            //     even if both became ready in the same `poll` call.
            //     `WouldBlock` is the category the engine already treats as an interrupted read.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (events[1].revents !== 0) throw new Error("WouldBlock");
            // ```
            if events[1].revents != 0 {
                return Err(ErrorKind::WouldBlock.into());
            }
            // What:
            //     `events[0].revents` is the event mask reported for the input pipe.
            //     A non-zero mask means bytes, end-of-file, or an error is ready on `input`.
            //     `self.input.read(output)` then performs the actual operating-system read into the caller's buffer
            //     and returns its byte count or error.
            // Why:
            //     `poll` only says a read will not block; calling `read` is still needed to get the bytes or the result.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (events[0].revents !== 0) return input.read(output);
            // ```
            if events[0].revents != 0 {
                return self.input.read(output);
            }
        }
    }
}

/// What:
/// Provider cancellation tests.
#[cfg(test)]
#[path = "engine_provider_tests.rs"]
mod tests;

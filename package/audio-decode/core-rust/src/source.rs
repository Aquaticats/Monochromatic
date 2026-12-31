//! What:
//!     Media handles shared by the player and its peak meter.
//!     A provider may give Android a pipe,
//!     whose bytes arrive once and cannot be asked for again.
//! Why:
//!     Every format reader wants to inspect a header and then rewind to the audio start,
//!     so this file keeps just the recent bytes a reader needs to revisit while inspecting headers,
//!     with no seek on that pipe.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export type MediaSource = NodeJS.ReadableStream & { isSeekable(): boolean; byteLength(): bigint | undefined };
//! export function prepare(input: MediaSource, partial: boolean): [MediaSource, Access];
//! ```

/// What:
///     `Access` is the playback access mode this library's readers branch on:
///     `ForwardOnly` cannot rewind,
///     `Held` can rewind but may not have the whole file yet,
///     and `Complete` has every byte available.
/// Why:
///     A probe that would seek to the end for duration must not do that on a partial download,
///     so the caller states what the handle can do instead of each format guessing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Access = 'ForwardOnly' | 'Held' | 'Complete';
/// ```
use crate::playback::Access;
/// What:
///     `std` is Rust's standard library.
///     `collections::VecDeque` is a growable double-ended queue used as a ring buffer;
///     its siblings `Vec` only appends at one end and `&[u8]` borrows fixed bytes.
///     `fs::File` is an operating-system file handle;
///     its memory sibling is `std::io::Cursor<T>`,
///     used for in-memory byte slices.
///     `io::Read` lends bytes,
///     `io::Seek` moves a cursor,
///     `io::SeekFrom` names a target position,
///     `io::ErrorKind` classifies an error,
///     and `io` itself is the module path for `io::Result` and `io::Error`.
/// Why:
///     A player can open either a real file or an in-memory buffer,
///     and the replay window needs to push bytes at the back and drop old ones at the front.
///     `Vec` could not drop from the front without shifting the whole cache,
///     and a fixed slice could not accept new pipe bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { FileHandle } from 'node:fs/promises';
/// // Built in: a growable queue, a byte cursor, error kinds and a seek position.
/// ```
use std::{
    collections::VecDeque,
    fs::File,
    io::{
        self,
        Cursor,
        ErrorKind,
        Read,
        Seek,
        SeekFrom,
    },
};

/// What:
///     `MediaSource` is the trait every byte source implements for the player:
///     it can read bytes and move a cursor like `Read + Seek`,
///     report whether it can seek at all,
///     and optionally report its total length.
///     `Send + Sync` lets the player move the owned handle between worker threads.
/// Why:
///     A provider can decline random access or omit the file length independently of the other property,
///     and a format reader needs both answers before choosing a decode strategy.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface MediaSource {
///   read(buffer: Uint8Array): Promise<number>;
///   seek(position: bigint): Promise<bigint>;
///   isSeekable(): boolean;
///   byteLength(): bigint | undefined;
/// }
/// ```
pub trait MediaSource: Read + Seek + Send + Sync {
    /// What:
    ///     `is_seekable` answers whether this source supports random reads.
    ///     A file answers true when its metadata says it is a regular file;
    ///     a memory cursor always answers true;
    ///     the replay window always answers false.
    /// Why:
    ///     The probe uses this to decide between an untouched forward-only handle and a rewinding reader.
    fn is_seekable(&self) -> bool;
    /// What:
    ///     `byte_len` answers the total byte length when the source knows it,
    ///     and `None` when the length is unknown or the source is not a regular file.
    /// Why:
    ///     Duration recovery and trailing-tag lookup need the end position,
    ///     while a pipe cannot report a length and leaves it to playback to discover EOF.
    fn byte_len(&self) -> Option<u64>;
}

/// The `impl MediaSource for File` block gives an operating-system file its two capability answers.
impl MediaSource for File {
    /// A regular file is seekable;
    /// a pipe opened as a file is not.
    fn is_seekable(&self) -> bool {
        // Ask the operating system for the file's metadata, then keep only the regular-file answer.
        return match self.metadata() {
            // A successful metadata read says whether the handle is a regular file.
            Ok(metadata) => metadata.is_file(),
            // A failed metadata read cannot promise random access.
            Err(_) => false,
        };
    }

    /// Only a regular file has a meaningful length here;
    /// a failed metadata read answers `None`.
    fn byte_len(&self) -> Option<u64> {
        // `let Ok(metadata) = ... else` is the early-return form of a fallible binding.
        let Ok(metadata) = self.metadata() else {
            return None;
        };
        if !metadata.is_file() {
            return None;
        }
        // Wrap the byte length as the present `Option` variant.
        return Some(metadata.len());
    }
}

/// The `impl MediaSource for Cursor<T>` block handles in-memory byte buffers.
impl<T: AsRef<[u8]> + Send + Sync> MediaSource for Cursor<T> {
    /// A memory buffer can always seek to any stored byte.
    fn is_seekable(&self) -> bool {
        return true;
    }

    /// The length of a memory buffer is its slice length.
    fn byte_len(&self) -> Option<u64> {
        return Some(self.get_ref().as_ref().len() as u64);
    }
}

/// What:
///     `prepare` selects the shared format reader's access mode without reading bytes.
///     It returns the handle to use and the `Access` value that describes it.
/// Why:
///     Rewinding a prefix is essential even on an unseekable provider,
///     so an unseekable input is wrapped in the replay window and marked held.
///     A held source also avoids an end seek but already has its own byte cache,
///     so a seekable partial source is kept and only its mode changes.
///     In TypeScript,
///     `return [seekable ? file : replayWindow(file), access]`.
pub fn prepare(
    input: Box<dyn MediaSource>,
    partial: bool,
) -> (Box<dyn MediaSource>, Access) {
    if !input.is_seekable() {
        // What:
        //     `Box::new(Window::new(input))` allocates a replay window on the heap and
        //     boxes it as the trait object `Box<dyn MediaSource>`.
        //     `Box<T>` is a unique owning pointer;
        //     its siblings `Rc<T>` and `Arc<T>` share ownership between holders,
        //     which this function never needs.
        // Why:
        //     The window must own the provider handle for as long as the reader lives,
        //     and `Box` keeps that ownership single and movable between threads.
        //     `Rc` and `Arc` would add reference counting for one owner.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return [new Window(input), Access.Held];
        // ```
        return (Box::new(Window::new(input)), Access::Held);
    }
    let mode = if partial {
        Access::Held
    } else {
        Access::Complete
    };
    return (input, mode);
}

/// What:
///     `REPLAY_BYTES: usize` is the number of recent stream bytes the window keeps for rewinding.
///     `usize` is the machine's unsigned index width,
///     matching slice lengths and buffer capacities;
///     its siblings `u32` and `u64` would need casts at every `Vec` call.
/// Why:
///     The previous player's 64 KiB stream cache used this capacity for pipes in its pinned
///     `symphonia-core/src/io/media_source_stream.rs`.
///     The newest half of that old buffer could be occupied by one speculative read;
///     here the whole window remains available for requested bytes.
///     `u64` would not fit a slice length without a cast and `u32` is narrower than memory on 64-bit hosts.
pub const REPLAY_BYTES: usize = 64 * 1024;

/// What:
///     `Window` is the bounded replay cache over a forward-only source.
///     `bytes` holds the recent bytes in a `VecDeque<u8>`,
///     `position` is the logical cursor the caller reads from,
///     `consumed` is how many bytes the provider has delivered so far,
///     and `end` is the known length once the provider reaches EOF.
/// Why:
///     A pipe cannot seek back,
///     yet format probing rewinds over the prefix it just read.
///     Keeping the last `REPLAY_BYTES` bytes lets a short rewind replay from memory
///     while a forward skip drains the provider without buffering the skipped tag.
///     The deque stores positions `[consumed - bytes.len(), consumed)`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Window implements MediaSource {
///   private bytes: number[] = [];
///   private position = 0n;
///   private consumed = 0n;
///   private end: bigint | undefined;
///   constructor(private input: MediaSource) {}
/// }
/// ```
struct Window {
    /// The wrapped provider,
    /// which may itself be seekable or a pipe.
    input: Box<dyn MediaSource>,
    /// Recent bytes still available for replay,
    /// oldest at the front.
    bytes: VecDeque<u8>,
    /// Logical read and seek position in the logical stream,
    /// in bytes from its start.
    position: u64,
    /// Number of bytes the provider has actually produced so far.
    consumed: u64,
    /// Exclusive end of the stream once a provider read returned zero,
    /// or the length the provider reported.
    end: Option<u64>,
}

/// The `impl Window` block holds the constructor and the provider-filling helpers.
impl Window {
    /// What:
    ///     `new` wraps one provider and preallocates the replay buffer.
    ///     `input.byte_len()` captures a known length before the provider is moved into the struct.
    /// Why:
    ///     Preallocating `REPLAY_BYTES` once keeps the buffer from growing during playback,
    ///     and a provider that already knows its length can answer end-relative seeks immediately.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static new(input: MediaSource): Window {
    ///   return Object.assign(new Window(input), { end: input.byteLength() });
    /// }
    /// ```
    fn new(input: Box<dyn MediaSource>) -> Self {
        // What:
        //     `Self { ... }` constructs the same type as the enclosing `impl` block,
        //     and field shorthand puts local variables of the same name into matching fields.
        //     `VecDeque::with_capacity(REPLAY_BYTES)` allocates room for that many bytes without filling them.
        // Why:
        //     The provider handle is moved into the struct by value,
        //     and `Self` avoids repeating the type name at every constructor.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { input, bytes: [], position: 0n, consumed: 0n, end: input.byteLength() };
        // ```
        return Self {
            end: input.byte_len(),
            input,
            bytes: VecDeque::with_capacity(REPLAY_BYTES),
            position: 0,
            consumed: 0,
        };
    }

    /// What:
    ///     `receive` reads one chunk from the provider into `output`,
    ///     advances the consumed counter,
    ///     and slides the replay window forward to keep the newest bytes.
    /// Why:
    ///     Every direct read and forward skip goes through this one function,
    ///     so the cache and the absolute counters stay consistent.
    ///     A zero-byte read records the end of the stream and returns it unchanged.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// async receive(output: Uint8Array): Promise<number> {
    ///   const count = await this.input.read(output);
    ///   if (count === 0) { this.end = this.consumed; return 0; }
    ///   this.consumed += BigInt(count);
    ///   this.bytes.push(...output.subarray(count - kept, count));
    ///   return count;
    /// }
    /// ```
    fn receive(
        &mut self,
        output: &mut [u8],
    ) -> io::Result<usize> {
        // What:
        //     `self.input.read(output)?` reads at most `output.length` bytes from the provider.
        //     The `?` propagates a drive error to the caller.
        // Why:
        //     The window never invents bytes; a provider error must reach the player as cancellation or I/O failure.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const count = await this.input.read(output);
        // ```
        let count = self.input.read(output)?;
        if count == 0 {
            // Remember the exact byte count at EOF for `byte_len` and end-relative seeks.
            self.end = Some(self.consumed);
            return Ok(0);
        }
        // What:
        //     `checked_add` adds without wrapping and returns `Option`:
        //     `Some(next)` when the sum fits, `None` on overflow.
        //     `let Some(next) = ... else { return Err(...); }` extracts the success value or returns an error.
        //     `io::Error::new(ErrorKind::InvalidData, ...)` builds a classified error value.
        // Why:
        //     A stream position that overflows `u64` cannot be represented in any file API,
        //     and carrying on would wrap the cache position into the past.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const next = this.consumed + BigInt(count);
        // if (next > 0xffffffffffffffffn) throw invalidData('stream position overflow');
        // this.consumed = next;
        // ```
        let Some(next) = self.consumed.checked_add(count as u64) else {
            return Err(io::Error::new(
                ErrorKind::InvalidData,
                "stream position overflow",
            ));
        };
        self.consumed = next;
        // Keep only the newest `kept` bytes from this chunk;
        // a chunk larger than the whole cache contributes only its last `REPLAY_BYTES`.
        let kept = count.min(REPLAY_BYTES);
        // Compute how many old bytes must fall off the front so the queue never exceeds the cache size.
        let oldest = self.bytes.len().saturating_sub(REPLAY_BYTES - kept);
        // `drain(..oldest)` removes the oldest entries from the front and drops them.
        self.bytes.drain(..oldest);
        // Append the newest bytes;
        // `&output[count - kept..count]` borrows that suffix slice from the caller's buffer.
        self.bytes.extend(&output[count - kept..count]);
        // Return the number of bytes the provider actually produced.
        return Ok(count);
    }

    /// Jumping over an unknown tag does not require reading it into memory.
    /// A short source ends naturally and a cancelled read leaves the cursor pending at the same requested position.
    fn skip_forward(&mut self) -> io::Result<bool> {
        // One eighth of the cache is enough to discard a window in eight reads.
        let mut block = [0; REPLAY_BYTES / 8];
        // Drain the provider until the consumed position reaches the logical cursor.
        while self.consumed < self.position {
            // Ask for at most one block and never past the requested position.
            let wanted = (self.position - self.consumed).min(block.len() as u64) as usize;
            // A zero read means the provider ended before the requested position.
            if self.receive(&mut block[..wanted])? == 0 {
                return Ok(false);
            }
        }
        // The cursor is now exactly where the caller asked to be.
        return Ok(true);
    }
}

/// The `impl MediaSource for Window` block reports that the wrapper itself cannot seek.
impl MediaSource for Window {
    /// The replay window only simulates rewind over its bounded cache.
    fn is_seekable(&self) -> bool {
        return false;
    }

    /// Once the provider has reached EOF,
    /// the window knows the total length.
    fn byte_len(&self) -> Option<u64> {
        return self.end;
    }
}

/// The `impl Read for Window` block implements byte reads over the replay cache and provider.
impl Read for Window {
    /// What:
    ///     `read` serves bytes from the replay cache when the cursor is inside the cached range,
    ///     skips the provider forward when the cursor is ahead of it,
    ///     and otherwise reads the next provider chunk into `output`.
    /// Why:
    ///     Format probing rewinds a little and then reads forward,
    ///     and a forward skip must not fill memory with a large tag.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// async read(output: Uint8Array): Promise<number> {
    ///   if (output.length === 0) return 0;
    ///   if (this.position < this.consumed) return this.replay(output);
    ///   if (this.position > this.consumed && !(await this.skipForward())) return 0;
    ///   const count = await this.receive(output);
    ///   this.position = this.consumed;
    ///   return count;
    /// }
    /// ```
    fn read(
        &mut self,
        output: &mut [u8],
    ) -> io::Result<usize> {
        if output.is_empty() {
            // An empty request consumes nothing and signals no failure.
            return Ok(0);
        }
        if self.position < self.consumed {
            // The cursor lies inside the cached range.
            // Offset is measured from the front of the deque.
            let offset = self.bytes.len() - (self.consumed - self.position) as usize;
            // `as_slices` exposes the deque's two contiguous internal slices without copying.
            let (first, second) = self.bytes.as_slices();
            // Pick whichever contiguous slice starts at the requested offset.
            let mut cached = if offset < first.len() {
                &first[offset..]
            } else {
                &second[offset - first.len()..]
            };
            // `cached.read(output)?` copies from the consecutive cache bytes only.
            let count = cached.read(output)?;
            self.position += count as u64;
            return Ok(count);
        }
        if self.position > self.consumed && !self.skip_forward()? {
            // The provider ended before the seek target, so this read sees EOF.
            return Ok(0);
        }
        // Read the next provider chunk straight into the caller's output buffer.
        let count = self.receive(output)?;
        // A direct read advances both the logical cursor and the consumed position together.
        self.position = self.consumed;
        return Ok(count);
    }
}

/// The `impl Seek for Window` block moves the logical cursor within the replay bounds.
impl Seek for Window {
    /// What:
    ///     `seek` computes an absolute target from a start,
    ///     current delta or end delta,
    ///     rejects a target older than the replay cache,
    ///     and stores the requested position without reading ahead yet.
    /// Why:
    ///     A format probe seeks back over a prefix it just read and seeks forward over a tag to skip.
    ///     Deferring a forward skip lets a zero-length seek stay free.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// async seek(to: SeekFrom): Promise<bigint> {
    ///   const target = resolveTarget(to, this.position, this.end);
    ///   if (target < this.consumed - BigInt(this.bytes.length)) throw unsupported('cannot replay');
    ///   this.position = target;
    ///   return target;
    /// }
    /// ```
    fn seek(
        &mut self,
        to: SeekFrom,
    ) -> io::Result<u64> {
        // What:
        //     `match to` branches on the three `SeekFrom` variants:
        //     `Start(n)` is absolute,
        //     `Current(delta)` adds a signed delta to the logical cursor,
        //     and `End(delta)` adds a signed delta to the known end.
        //     `checked_add_signed` returns `None` when the sum falls below zero or overflows.
        // Why:
        //     All three seek forms are supported by the `Seek` trait,
        //     but end-relative seeks can only work after the end is known.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let target: bigint | undefined;
        // if (to.kind === 'start') target = to.position;
        // else if (to.kind === 'current') target = checkedAdd(this.position, to.delta);
        // else target = this.end === undefined ? throwUnsupported() : checkedAdd(this.end, to.delta);
        // ```
        let requested = match to {
            SeekFrom::Start(position) => Some(position),
            SeekFrom::Current(delta) => self.position.checked_add_signed(delta),
            SeekFrom::End(delta) => {
                let Some(end) = self.end else {
                    return Err(io::Error::new(
                        ErrorKind::Unsupported,
                        "the end of the stream is unknown",
                    ));
                };
                end.checked_add_signed(delta)
            }
        };
        // What:
        //     `let Some(target) = requested else { ... }` unwraps the optional arithmetic result.
        //     The `Err(io::Error::new(...))` household returns an invalid-input error on underflow or overflow.
        // Why:
        //     A negative or overflowing target cannot name a byte position,
        //     and the caller needs a clear error instead of a wrapped pointer.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (target === undefined) throw invalidInput('seek outside the stream');
        // ```
        let Some(target) = requested else {
            return Err(io::Error::new(
                ErrorKind::InvalidInput,
                "seek outside the stream",
            ));
        };
        // The oldest byte the cache still holds is `consumed - bytes.len()`.
        if target < self.consumed - self.bytes.len() as u64 {
            // A seek older than the bounded cache cannot be replayed from the provider.
            return Err(io::Error::new(
                ErrorKind::Unsupported,
                "the provider cannot replay that part of the stream",
            ));
        }
        // Record the target; a forward skip reads the provider only when a read actually needs the bytes.
        self.position = target;
        return Ok(target);
    }
}

/// What:
///     The `tests` module exercises pipe replay,
///     cancellation and progress in a sidecar file.
/// Why:
///     The package rule keeps tests beside the code in their own file so this module stays readable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import './source_tests.ts';
/// ```
#[cfg(test)]
#[path = "source_tests.rs"]
mod tests;

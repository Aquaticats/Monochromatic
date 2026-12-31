// SPDX-License-Identifier: LGPL-3.0-or-later
//! What:
//!     Play native MPEG-1,
//!     MPEG-2 and MPEG-2.5 Layer III over a caller-owned source.
//!     The player keeps the same file handle during probing,
//!     playback and seeking.
//!     `mp3_timing` reads the timing tags,
//!     `mp3_frames` validates packet boundaries,
//!     `mp3_seek` locates reference frames,
//!     and this module hands those frames to the Rust `rusty_mp3` decoder while discarding only non-audible samples.
//! Why:
//!     Both music player apps share one in-process reader that handles tagged and untagged MP3 files,
//!     gapless delay and padding,
//!     and sample-accurate seeks without an external process.
//!     The file reader adapts FFmpeg n9.1 `libavformat/mp3dec.c` and `libavformat/id3v2.c`,
//!     copyright (c) 2003 Fabrice Bellard.
//!     Rust changes began on 2026-12-31.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export class Playback {
//!   static open(input: FileHandle, complete: boolean): Playback | Other {}
//!   nextChunk(): Float32Array {}
//!   seekSeconds(seconds: number): void {}
//! }
//! export function details(input: FileHandle): Details | undefined {}
//! ```

/// What:
///     `frames` is the side module that finds and validates complete Layer III packets in the byte stream.
///     Its parser is shared with `mp3_packet` so raw files and containers accept the same headers.
/// Why:
///     Separating packet boundary scanning from playback keeps this file focused on the cursor,
///     timing and trim policy
///     while the same byte-level checks serve both the file reader and container packets.
///     The sidecar name matches the file `mp3_frames.rs`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Frames, sideStart, mainStart } from "./mp3_frames.ts";
/// ```
#[path = "mp3_frames.rs"]
mod frames;

/// What:
///     `packet` is the side module that decodes MPEG audio packets already extracted by a container.
///     It exposes `PacketDecoder` for MP4 and Matroska packets that carry their own timestamps and trims.
/// Why:
///     A container needs the same Layer III validation and trimming as raw playback
///     without the byte-stream probing and sparse file index that belong to a standalone file.
///     Keeping that decoder in `mp3_packet.rs` lets this module re-export its type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PacketDecoder } from "./mp3_packet.ts";
/// ```
#[path = "mp3_packet.rs"]
mod packet;

/// What:
///     `PacketDecoder` is re-exported at the `mp3` module boundary so container readers can name `mp3::PacketDecoder`.
///     Its sibling `Playback` is the native file cursor for standalone MP3 files.
/// Why:
///     The MP4 and Matroska readers live beside this module and should import the decoder by its module name,
///     not reach through a private child module path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { PacketDecoder } from "./mp3_packet.ts";
/// ```
pub use packet::PacketDecoder;

/// What:
///     `seek` is the side module that resolves exact compressed frame addresses and the preceding main data a seek needs.
///     It owns the sparse file index and the bit-reservoir cache used during seeking.
/// Why:
///     File positioning and reservoir reconstruction are a separate decision from sequential playback,
///     and the packet decoder borrows the reservoir type from here too.
///     The sidecar name matches `mp3_seek.rs`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Index, Reservoir } from "./mp3_seek.ts";
/// ```
#[path = "mp3_seek.rs"]
mod seek;

/// What:
///     `timing` is the side module that skips ID3v2 tags and reads LAME,
///     Xing,
///     Info and VBRI gapless timing without decoding audio.
///     It also provides the shared first-header scanner for the elementary reader.
/// Why:
///     Timing metadata parsing is independent of sample synthesis,
///     so `details` and playback share one implementation and this file can stay about cursor state.
///     The sidecar name matches `mp3_timing.rs`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Timing, metadata, firstHeader } from "./mp3_timing.ts";
/// ```
#[path = "mp3_timing.rs"]
mod timing;

/// What:
///     `first_after_id3` re-exports `timing::first_header` under a longer name for the elementary reader.
///     It skips any leading ID3v2 tags and returns the next byte offset and its four leading bytes.
/// Why:
///     All MPEG audio layers and raw ADTS share the same ID3 prefix format,
///     so the elementary reader calls this one scanner instead of duplicating tag skipping.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { firstHeader as firstAfterId3 } from "./mp3_timing.ts";
/// ```
pub(crate) use timing::first_header as first_after_id3;

/// What:
///     `rusty_mp3::Mp3Decode` is the imported stateful Layer III decoder from `src/vendor/rusty-mp3-decoder`.
///     It keeps the bit reservoir,
///     spectral overlap and synthesis filter history across frames.
///     Its sibling `rusty_mp3::layer12` in the packet reader handles Layers I and II.
/// Why:
///     The public frame API accepts exactly one packet at a time without a second parser or process,
///     so the playback state owns one boxed decoder that advances for every MPEG packet.
///     Importing only this type keeps the file reader independent of the decoder's internal tables.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No Node module decodes MP3. The Rust crate in src/vendor/rusty-mp3-decoder supplies it.
/// type Mp3Decode = { decodeFrame(header: FrameHeader, side: Uint8Array, main: Uint8Array): Float32Array };
/// ```
use rusty_mp3::Mp3Decode;

/// What:
///     `std::io` is Rust's standard input and output module,
///     used through the names imported below.
///     `BufRead` adds the buffer-consumption method used for direct reads;
///     `BufReader` wraps the caller's source with read-ahead or zero capacity;
///     `ErrorKind` is the broad error category compared by `declined`;
///     `Read` and `Seek` are the source traits the generic playback requires;
///     `SeekFrom` names an absolute or relative seek position.
/// Why:
///     Every caller supplies a file,
///     memory cursor or held-source handle through `Read + Seek`,
///     and partial packets or drive failures propagate as `io::Error`.
///     `BufReader` avoids reading one byte per call on complete files while a zero-capacity buffer delegates exact reads for held sources.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a FileHandle has read and seek,
/// // and a thrown Error carries a category such as "WouldBlock".
/// ```
use std::io::{
    self,
    BufRead,
    BufReader,
    ErrorKind,
    Read,
    Seek,
    SeekFrom,
};

/// What:
///     `declined` reports whether `error` is one of the three categories that let another reader try the input:
///     `UnexpectedEof`,
///     `InvalidData` and `Unsupported`.
///     `&io::Error` borrows the error read-only instead of consuming it,
///     so callers can still return the same error after asking.
/// Why:
///     A truncated,
///     malformed or unsupported MP3 attempt should leave the handle at its starting position for the next codec,
///     while a storage failure such as `WouldBlock` must reach the caller.
///     Both `Probe::open` and `details` need the same answer,
///     so one predicate keeps the two policies from drifting.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function declined(error: { kind: string }): boolean {
///   return ["UnexpectedEof", "InvalidData", "Unsupported"].includes(error.kind);
/// }
/// ```
fn declined(error: &io::Error) -> bool {
    // What:
    //     `matches!` compares the error's `kind` against the three included categories;
    //     the `|` separates alternatives inside the pattern, not a boolean OR expression.
    // Why:
    //     These three are exactly the answers that mean "not this reader's file"
    //     and every other category is a storage or caller failure that must propagate.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return ["UnexpectedEof", "InvalidData", "Unsupported"].includes(error.kind);
    // ```
    return matches!(
        error.kind(),
        ErrorKind::UnexpectedEof | ErrorKind::InvalidData | ErrorKind::Unsupported
    );
}

/// What:
///     `Probe<R>` is the open result for an MP3 attempt:
///     either a primed player or the original input still at its starting position.
///     `R` is the caller's source type and stays the same in both variants.
/// Why:
///     The ID3 marker can belong to another format,
///     and an undecodable first packet must not leave the next reader stranded in the middle of the file.
///     Returning the same handle lets the shared format dispatcher try the next reader without reopening the source.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Probe<R> = { ready: Playback<R> } | { other: R };
/// ```
pub enum Probe<R> {
    /// What:
    ///     `Ready(Box<Playback<R>>)` is the variant holding a successfully primed player.
    ///     `Box<T>` moves the playback state to the heap and owns it;
    ///     its siblings `Rc<T>` and `Arc<T>` add sharing this single owner does not use.
    /// Why:
    ///     A successful probe hands over the only playback object,
    ///     and boxing keeps the enum small while the caller holds it in a match arm.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { ready: Playback<R> }
    /// ```
    Ready(
        /// Heap-owned primed player handed over to the caller when this probe succeeds.
        Box<Playback<R>>,
    ),
    /// What:
    ///     `Other(R)` is the variant returning the untouched source to the next reader.
    /// Why:
    ///     This input was not an MP3 this reader can play,
    ///     so the caller must try another format on the same bytes.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { other: R }
    /// ```
    Other(
        /// Original source returned at its starting byte so the next reader can try another format.
        R,
    ),
}

/// What:
///     `Playback<R>` is a native MP3 cursor and the one open handle it owns.
///     `input` is the buffered caller source,
///     `state` is the framing/decoder/clock state,
///     and `first` holds the primed first decoded block until the caller asks for it.
/// Why:
///     Probing already decodes the first audible block to prove this file plays,
///     so that block is saved here and delivered exactly once instead of decoding it twice.
///     Keeping the source generic over `R` lets the same player read files,
///     memory cursors and held sources.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Playback<R> {
///   private input: BufReader<R>;
///   private state: State;
///   private first: Float32Array | undefined;
/// }
/// ```
pub struct Playback<R> {
    /// What:
    ///     `input: BufReader<R>` is the caller's source with read-ahead enabled only for complete sources.
    ///     `BufReader<R>` owns the source and a byte buffer;
    ///     its sibling `R` has no buffer and would read every small header piece separately.
    /// Why:
    ///     Complete files can read ahead into one buffer,
    ///     while held sources keep zero capacity so each request reaches the source directly and partial availability is reported.
    ///     The reader borrows from this one source for probing,
    ///     playback and seeking.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// input: BufReader<R>;
    /// ```
    input: BufReader<R>,
    /// What:
    ///     `state: State` owns the packet frame buffer,
    ///     gapless timing,
    ///     sparse seek index,
    ///     reservoir cache,
    ///     raw decoder and frame counters for the current position.
    /// Why:
    ///     All mutable decoding state lives in one structure so its methods can borrow the input alongside it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// state: State;
    /// ```
    state: State,
    /// What:
    ///     `first: Option<Vec<f32>>` stores the first decoded audible block from probing.
    ///     `Option` is `T | undefined`;
    ///     `Some` holds the block and `None` means it was already delivered.
    ///     `Vec<f32>` is the owned growable float list sibling of `&[f32]` and `[f32; N]`.
    /// Why:
    ///     Probe time must verify the first packet decodes,
    ///     and playback must deliver those samples once without decoding that packet again.
    ///     An owned vector can be handed out by value from `next_chunk`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// first: Float32Array | undefined;
    /// ```
    first: Option<Vec<f32>>,
}

/// What:
///     `State` is one stream's framing,
///     decoding and gapless sample count.
///     `frames` holds the current encoded packet and stable output layout,
///     `timing` holds delay and end positions,
///     `index` holds sparse byte addresses for seeks,
///     `reservoir` holds preceding main data for a seek's first frame,
///     `decoder` is the boxed imported decoder,
///     and the remaining fields track the next packet,
///     requested sample,
///     duration and EOF.
/// Why:
///     The reader must never move to a different clock when bitrate or padding changes between frames,
///     so every packet shares this one state and one decoder history.
///     Grouping the clock fields here lets `read` and `seek_seconds` operate on one borrow of the source.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type State = {
///   frames: Frames;
///   timing: Timing;
///   index: Index;
///   reservoir: Reservoir;
///   decoder: Mp3Decode;
///   next: bigint;
///   wanted: bigint;
///   duration: number;
///   ended: boolean;
/// };
/// ```
struct State {
    /// What:
    ///     `frames: frames::Frames` is the packet scanner and reusable frame buffer.
    ///     It tracks the absolute byte offset and the stable output layout of this stream.
    /// Why:
    ///     Playback reads headers and payloads through this scanner,
    ///     and seeks update its offset so both paths parse packet boundaries identically.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// frames: Frames;
    /// ```
    frames: frames::Frames,
    /// What:
    ///     `timing: timing::Timing` holds the sample positions before removing initial delay and trailing padding.
    ///     `delay` is the initial discard count and `end` is one past the last audible frame when known.
    /// Why:
    ///     Tagged files declare gapless trims that shall not be played,
    ///     and seeks and packet clipping both use this one interval to avoid double trimming.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// timing: Timing;
    /// ```
    timing: timing::Timing,
    /// What:
    ///     `index: seek::Index` is the lazy sparse map of packet numbers to byte offsets.
    ///     The sibling fields are one entry per packet,
    ///     which a long recording does not need to store.
    /// Why:
    ///     Playback records observed packet boundaries as it reads,
    ///     and a later distant seek can start from a remembered checkpoint instead of rescanning from zero.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// index: Index;
    /// ```
    index: seek::Index,
    /// What:
    ///     `reservoir: seek::Reservoir` holds the preceding compressed main-data suffix after a seek.
    /// Why:
    ///     A Layer III packet after a discontinuity can reference bytes from earlier packets,
    ///     so the first decoded frame needs those exact bytes supplied once.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// reservoir: Reservoir;
    /// ```
    reservoir: seek::Reservoir,
    /// What:
    ///     `decoder: Box<Mp3Decode>` is the imported stateful decoder on the heap.
    ///     `Box<T>` owns the large transform state at a stable address;
    ///     its sibling `Mp3Decode` would be moved when Playback moves and would bloat the stack.
    /// Why:
    ///     The bit reservoir and synthesis history must survive every packet and cursor move,
    ///     and heap storage keeps the `Playback` enum variant small.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// decoder: Mp3Decode;
    /// ```
    decoder: Box<Mp3Decode>,
    /// What:
    ///     `next: u64` is the number of the next encoded packet in the untrimmed timeline.
    ///     `u64` is an unsigned 64-bit integer;
    ///     its siblings are `u32`,
    ///     `usize` and `i64`.
    /// Why:
    ///     Packet numbers multiply by samples per frame to give absolute sample positions,
    ///     so the count needs room beyond `u32`.
    ///     `u32` would overflow on very long tracks and `usize` varies by platform.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// next: bigint;
    /// ```
    next: u64,
    /// What:
    ///     `wanted: u64` is the first sample to present after the last seek,
    ///     including initial delay.
    /// Why:
    ///     Playback skips every decoded sample before this position,
    ///     and seeking updates it to the requested frame plus delay.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// wanted: bigint;
    /// ```
    wanted: u64,
    /// What:
    ///     `duration: f64` is the exact gapless duration in seconds when the file supplies it,
    ///     otherwise an estimate or zero.
    ///     `f64` is Rust's double-precision floating number;
    ///     its sibling `f32` has less precision and `u32` cannot hold a fractional second.
    /// Why:
    ///     The player displays durations as seconds and may know an estimate before EOF,
    ///     and the public `duration_secs` method returns this same type.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// duration: number;
    /// ```
    duration: f64,
    /// What:
    ///     `ended: bool` records that physical EOF was reached and stays true until a new seek.
    /// Why:
    ///     Repeated EOF reads must return an empty block without trying to read the source again,
    ///     and a seek resets the flag to resume playback.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// ended: boolean;
    /// ```
    ended: bool,
}

/// What:
///     The `impl Probe<R>` block opens a seekable MP3 candidate and decides whether this reader claims it.
/// Why:
///     The shared dispatcher needs one probe that either primes playback or returns the original handle.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Methods grouped on the Probe type.
/// ```
impl<R: Read + Seek> Probe<R> {
    /// What:
    ///     `open` probes a seekable MP3,
    ///     including files with ID3v2 tags and no filename hint.
    ///     It primes the first audible block,
    ///     returns `Ready` when decoding succeeds,
    ///     and otherwise restores the starting position and returns `Other(original)`.
    ///     `complete` says whether the source can report its length without waiting for data.
    /// Why:
    ///     Held sources cannot rely on a tail read to open the first audible packet,
    ///     so complete files get read-ahead and length-based estimates while held files get exact reads and no tail access.
    ///     A failure reading,
    ///     positioning or restoring the caller's source propagates unchanged.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static open(input: R, complete: boolean): Probe<R> {
    ///   const origin = input.position;
    ///   const reader = complete ? new BufReader(input) : new BufReader(input, 0);
    ///   const ready = prepare(reader, origin, complete);
    ///   if (ready && ready.samples.length) return { ready: new Playback(reader, ready.state, ready.samples) };
    ///   const original = reader.intoInner();
    ///   original.seek(origin);
    ///   return { other: original };
    /// }
    /// ```
    pub fn open(
        mut input: R,
        complete: bool,
    ) -> io::Result<Self> {
        // What:
        //     `input.stream_position()?` reads the current absolute byte offset and propagates a seek failure.
        // Why:
        //     A non-claim must restore exactly this position, even when the file is embedded after a prefix.
        //     `?` returns the error early instead of continuing with an unknown origin.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const origin = await input.position;
        // ```
        let origin = input.stream_position()?;
        // What:
        //     `reader` wraps `input` in a `BufReader` whose capacity is default for complete sources
        //     and zero for held sources.
        //     The `if complete` expression chooses between `BufReader::new(input)` and `BufReader::with_capacity(0, input)`.
        // Why:
        //     A zero-capacity buffer delegates each exact request to the held reader,
        //     avoiding lookahead that would consume bytes not yet needed or available;
        //     complete files benefit from read-ahead while walking headers.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const reader = complete ? new BufReader(input) : new BufReader(input, 0);
        // ```
        let mut reader = if complete {
            BufReader::new(input)
        } else {
            BufReader::with_capacity(0, input)
        };
        // What:
        //     `match prepare(&mut reader, origin, complete)` receives one of three answers:
        //     `Ok(Some((state, first)))` for a primed player,
        //     an error that is not `declined` and must propagate,
        //     or every other result that means this reader does not claim the input.
        // Why:
        //     Only a successful first audible block becomes `Ready`;
        //     a malformed or unsupported MP3 attempt falls through to returning the original handle,
        //     while a storage error keeps its own kind.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const result = prepare(reader, origin, complete);
        // if (result.ok) return { ready: new Playback(reader, result.value.state, result.value.first) };
        // if (!declined(result.error)) throw result.error;
        // ```
        match prepare(&mut reader, origin, complete) {
            // `Ok(Some(...))` gives the primed state and first block, and boxing builds the ready variant.
            Ok(Some((state, first))) => {
                return Ok(Self::Ready(Box::new(Playback {
                    input: reader,
                    state,
                    first: Some(first),
                })));
            }
            // `Err(error) if !declined(&error)` keeps storage failures for the caller and returns them unchanged.
            Err(error) if !declined(&error) => {
                return Err(error);
            }
            // Every other outcome belongs to another format, so the original handle is rewound and returned.
            _ => {
                // What:
                //     `reader.into_inner()` unwraps the `BufReader` and discards its buffered lookahead,
                //     returning the original owned reader.
                //     `original.seek(SeekFrom::Start(origin))?` moves it back to the exact starting byte.
                // Why:
                //     The next reader must see the file as if this probe never read anything.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const original = reader.intoInner();
                // original.seek(origin);
                // return { other: original };
                // ```
                let mut original = reader.into_inner();
                original.seek(SeekFrom::Start(origin))?;
                // `Ok(Self::Other(original))` wraps the restored handle in the declined variant.
                return Ok(Self::Other(original));
            }
        }
    }
}

/// What:
///     `Details` is the header metadata and presentation duration used during playback.
///     `rate` is samples per second per channel,
///     `channels` is the channel count before device mixing,
///     and `duration_secs` is exact when a frame count is present and otherwise an estimate from the first bitrate.
/// Why:
///     File details and playback must agree on the same values,
///     and returning a copy of these three numbers keeps metadata reading separate from opening a decoder.
///     `#[derive(Clone, Copy, Debug)]` generates copying for the small plain record and debug printing for tests.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Details = { rate: number; channels: number; durationSecs: number };
/// ```
#[derive(Clone, Copy, Debug)]
pub struct Details {
    /// What:
    ///     `rate: u32` is samples per second in each channel.
    ///     `u32` matches the MPEG sample-rate field used by the decoder and public API;
    ///     its siblings `u64`,
    ///     `i32` and `usize` are wider,
    ///     signed or platform-sized.
    /// Why:
    ///     The player opens its device at this rate and converts seconds to samples with it.
    pub rate: u32,
    /// What:
    ///     `channels: u16` is the interleaved channel count before device mixing.
    ///     `u16` matches the public playback channel API;
    ///     its siblings `u8`,
    ///     `u32` and `usize` are narrower or need casts.
    /// Why:
    ///     Packets and frames carry this count into the player mixer.
    pub channels: u16,
    /// What:
    ///     `duration_secs: f64` is the presentation duration in seconds excluding known delay and padding,
    ///     exact from a frame count or an estimate from the first bitrate.
    /// Why:
    ///     The player displays and seeks using seconds,
    ///     and `f64` holds fractional seconds without the precision loss of `f32`.
    pub duration_secs: f64,
}

/// What:
///     `details` reads at most the first MPEG packet after any ID3 tags and returns its header timing,
///     leaving the input at its starting position.
///     The packet can carry Xing,
///     Info or VBRI timing metadata.
///     `&mut (impl Read + Seek)` is a mutable borrow of any source implementing both read and seek traits.
/// Why:
///     File details can show format,
///     rate,
///     channels and duration without allocating a transform or decoding samples.
///     Restoring the starting position even when the file belongs to a different codec lets the shared metadata reader continue probing.
///     Storage and seek errors propagate unchanged while declined header errors become `Ok(None)`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function details(input: FileHandle): Details | undefined {
///   const origin = await input.position;
///   const result = layout(input, origin, true);
///   await input.seek(origin);
///   if (!result.ok) {
///     if (declined(result.error)) return undefined;
///     throw result.error;
///   }
///   return result.value?.[2];
/// }
/// ```
pub fn details(input: &mut (impl Read + Seek)) -> io::Result<Option<Details>> {
    // What:
    //     `input.stream_position()?` records where this probe started so the cursor can be restored.
    // Why:
    //     Metadata probing must not change the caller's byte position even when no MP3 is recognized.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const origin = await input.position;
    // ```
    let origin = input.stream_position()?;
    // What:
    //     `layout(input, origin, true)` performs the actual header and timing read with complete-file duration estimation.
    //     `true` is `complete`, telling it the source can report its length for an untagged bitrate estimate.
    // Why:
    //     Metadata reading shares the exact header and gapless interpretation with playback opening.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const result = layout(input, origin, true);
    // ```
    let result = layout(input, origin, true);
    // What:
    //     `input.seek(SeekFrom::Start(origin))?` returns the source to its exact starting byte and propagates a seek error.
    // Why:
    //     The caller may try another format or open the file for playback from this position.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await input.seek(origin);
    // ```
    input.seek(SeekFrom::Start(origin))?;
    // What:
    //     `match result` keeps the successful details,
    //     turns declined header errors into `Ok(None)`,
    //     and returns every other error unchanged.
    //     For `Ok(Some((_, _, details)))` the pattern ignores frames and timing and extracts only the details value.
    // Why:
    //     A different format or unplayable header is "no MP3 details",
    //     while a drive failure must remain visible to the caller.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!result.ok) {
    //   if (declined(result.error)) return undefined;
    //   return result.error;
    // }
    // return result.value ? result.value[2] : undefined;
    // ```
    return match result {
        // `Ok(Some(...))` extracts and returns the metadata record.
        Ok(Some((_, _, details))) => Ok(Some(details)),
        // `Ok(None)` means the header looked like another format and carries no details.
        Ok(None) => Ok(None),
        // `Err(error) if declined(&error)` turns a declined header attempt into absent metadata.
        Err(error) if declined(&error) => Ok(None),
        // Every storage or positioning error is handed back unchanged.
        Err(error) => Err(error),
    };
}

/// What:
///     `layout` reads the first packet after tags and returns its frame parser,
///     gapless timing and public details.
///     Both metadata and playback use this one gapless interval and skip the timing packet,
///     while only playback allocates the transform and decodes samples.
///     The tuple result is `Option` because a source that is not MP3 returns `Ok(None)`.
/// Why:
///     Sharing this step ensures File details and playback agree on rate,
///     channels and duration,
///     and an early `Ok(None)` returns the source for another format without changing playback state.
///     The three-value tuple mirrors the three things the caller needs and costs no named record type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function layout(input: R, origin: bigint, complete: boolean): [Frames, Timing, Details] | undefined {
///   const opened = Frames.open(input, origin);
///   if (opened === undefined) return undefined;
///   const [frames, first] = opened;
///   let timing = Timing.default();
///   const tag = timing.metadata(frames.packet(), first);
///   if (tag !== undefined) { frames.consume(); timing = tag; }
///   const duration = timing.end !== undefined
///     ? (timing.end <= timing.delay ? undefined : Number(timing.end - timing.delay) / frames.layout.rate)
///     : complete ? bitrateEstimate(input, frames, first) : 0;
///   if (duration === undefined) return undefined;
///   return [frames, timing, { rate: frames.layout.rate, channels: frames.layout.channels, durationSecs: duration }];
/// }
/// ```
fn layout<R: Read + Seek>(
    input: &mut R,
    origin: u64,
    complete: bool,
) -> io::Result<Option<(frames::Frames, timing::Timing, Details)>> {
    // What:
    //     `frames::Frames::open(input, origin)?` skips tags and parses the first complete MPEG frame,
    //     returning `Some((frames, first_header))` for an MP3 or `None` for another format.
    //     `let Some((mut frames, first)) = ... else` is a let-else early return when the pattern does not match.
    // Why:
    //     Without a complete first frame this reader cannot establish rate,
    //     channels or packet boundaries,
    //     so `Ok(None)` lets the dispatcher try another format.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const opened = Frames.open(input, origin);
    // if (opened === undefined) return undefined;
    // let [frames, first] = opened;
    // ```
    let Some((mut frames, first)) = frames::Frames::open(input, origin)? else {
        // `Ok(None)` returns the absent-optional result without claiming the file.
        return Ok(None);
    };
    // What:
    //     `timing::metadata(frames.packet(), &first)` asks whether the first packet is a Xing or Info tag.
    //     When `Some(tag)` holds timing data,
    //     `frames.consume()?` advances past that metadata packet because it contributes no decoded samples.
    //     `Timing::default()` supplies zero delay and unknown end when no tag exists.
    // Why:
    //     A timing frame describes the song and must not become an extra block of silence,
    //     and the `?` propagates a storage error while skipping it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let timing = timing.metadata(frames.packet(), first) ?? Timing.default();
    // ```
    let timing = if let Some(tag) = timing::metadata(frames.packet(), &first) {
        // `frames.consume()?` advances the frame cursor past the timing packet and returns an error early on failure.
        frames.consume()?;
        tag
    } else {
        // `Timing::default()` builds the zero-delay unknown-end default record.
        timing::Timing::default()
    };
    // What:
    //     `duration` is computed from three cases:
    //     a declared `timing.end` gives exact gapless seconds from the sample count,
    //     otherwise a complete source estimates seconds from remaining bytes and the first bitrate,
    //     otherwise a held source reports zero.
    // Why:
    //     A metadata block that leaves no samples (`end <= delay`) cannot describe a playable recording and returns `Ok(None)`.
    //     Untagged held sources lack a length and must not read the tail,
    //     so their estimate stays zero until EOF.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let duration: number;
    // if (timing.end !== undefined) {
    //   if (timing.end <= timing.delay) return undefined;
    //   duration = Number(timing.end - timing.delay) / frames.layout.rate;
    // } else if (complete) {
    //   const old = await input.position;
    //   const end = await input.seekEnd();
    //   await input.seek(old);
    //   duration = Number(end - frames.offset) * 8 / (first.bitrateKbps * 1000);
    // } else {
    //   duration = 0;
    // }
    // ```
    let duration = if let Some(end) = timing.end {
        // What:
        //     This guard rejects a metadata block whose declared audio range is empty or negative after delay.
        // Why:
        //     A timing tag saying the track ends before its priming would give negative duration and no audible frame.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (end <= timing.delay) return undefined;
        // ```
        if end <= timing.delay {
            return Ok(None);
        }
        // What:
        //     `(end - timing.delay) as f64 / f64::from(frames.layout.rate)` subtracts initial delay
        //     and converts samples to seconds using the sample rate.
        //     `as f64` widens the integer sample count; `f64::from` widens the rate.
        // Why:
        //     Duration in the public API is audible seconds excluding delay and padding.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // (end - timing.delay) / frames.layout.rate;
        // ```
        (end - timing.delay) as f64 / f64::from(frames.layout.rate)
    } else if complete {
        // What:
        //     `let resume = input.stream_position()?` saves the current byte offset,
        //     `input.seek(SeekFrom::End(0))?` reads the file length,
        //     and `input.seek(SeekFrom::Start(resume))?` returns to the saved offset.
        // Why:
        //     An untagged file has no frame count,
        //     so an estimate uses total bytes after tags divided by the first frame's bitrate.
        //     Restoring the cursor keeps probing from changing the caller's position.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const resume = await input.position;
        // const end = await input.seekEnd();
        // await input.seek(resume);
        // ```
        let resume = input.stream_position()?;
        let end = input.seek(SeekFrom::End(0))?;
        input.seek(SeekFrom::Start(resume))?;
        // What:
        //     `end.saturating_sub(frames.offset) as f64 * 8.0 / (f64::from(first.bitrate_kbps) * 1000.0)`
        //     estimates seconds by converting remaining bytes and the first bitrate in kbit/s to bits per second.
        //     `saturating_sub` floors at zero if the declared offset is somehow past the end.
        // Why:
        //     This estimate informs the UI only; decode and seek always use actual packets through the physical end.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // Number(end - frames.offset) * 8 / (Number(first.bitrateKbps) * 1000);
        // ```
        end.saturating_sub(frames.offset) as f64 * 8.0 / (f64::from(first.bitrate_kbps) * 1000.0)
    } else {
        // `0.0` is the zero estimate for a held source whose end is not readable without waiting for data.
        0.0
    };
    // What:
    //     `metadata` collects the stable layout rate and channel count with the computed duration.
    // Why:
    //     The caller receives one plain record, and this mutation of the local name is the only place the fields are assembled.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const metadata = { rate: frames.layout.rate, channels: frames.layout.channels, durationSecs: duration };
    // ```
    let metadata = Details {
        rate: frames.layout.rate,
        channels: frames.layout.channels,
        duration_secs: duration,
    };
    // What:
    //     `Ok(Some((frames, timing, metadata)))` wraps the three values in the optional success result for the caller.
    // Why:
    //     Playback needs the live frame scanner and timing,
    //     while `details` takes only the metadata from the same tuple.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return [frames, timing, metadata];
    // ```
    return Ok(Some((frames, timing, metadata)));
}

/// What:
///     `prepare` builds the playback state and decodes until the first nonempty audible block.
///     It returns that block together with the state,
///     or `Ok(None)` when the stream yields no playable audio.
/// Why:
///     A probe must prove the file plays before claiming it,
///     and delivering the primed block back to the caller avoids decoding the opening packets twice.
///     `&mut BufReader<R>` keeps the buffered source shared between probing and later playback.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function prepare(input: BufReader<R>, origin: bigint, complete: boolean): [State, Float32Array] | undefined {
///   const laid = layout(input, origin, complete);
///   if (laid === undefined) return undefined;
///   const [frames, timing, metadata] = laid;
///   const state = new State(frames, timing, metadata);
///   const samples = state.read(input);
///   return samples.length ? [state, samples] : undefined;
/// }
/// ```
fn prepare<R: Read + Seek>(
    input: &mut BufReader<R>,
    origin: u64,
    complete: bool,
) -> io::Result<Option<(State, Vec<f32>)>> {
    // What:
    //     `let Some((frames, timing, metadata)) = layout(input, origin, complete)? else` runs the layout step
    //     and returns `Ok(None)` when the source is not a playable MP3.
    // Why:
    //     Only a claimed layout has a frame scanner and clock to build playback state from.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const laid = layout(input, origin, complete);
    // if (laid === undefined) return undefined;
    // const [frames, timing, metadata] = laid;
    // ```
    let Some((frames, timing, metadata)) = layout(input, origin, complete)? else {
        // `Ok(None)` returns the absent-optional result for another format.
        return Ok(None);
    };
    // What:
    //     `state` starts with a fresh sparse index seeded from the first frame offset,
    //     an empty reservoir cache,
    //     the scanned frames and timing,
    //     a new boxed decoder,
    //     packet number zero,
    //     requested sample at initial delay,
    //     the metadata duration,
    //     and `ended` false.
    // Why:
    //     A fresh probe plays from the first audible frame after delay,
    //     and every later read or seek mutates this one state.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const state = new State(frames, timing, metadata, Index.new(frames), Reservoir.default(), new Mp3Decode(), 0n, timing.delay, metadata.durationSecs, false);
    // ```
    let mut state = State {
        index: seek::Index::new(&frames),
        reservoir: seek::Reservoir::default(),
        frames,
        timing,
        decoder: Box::new(Mp3Decode::new()),
        next: 0,
        wanted: timing.delay,
        duration: metadata.duration_secs,
        ended: false,
    };
    // What:
    //     `state.read(input)?` decodes forward until the first audible block exists or the recording ends.
    // Why:
    //     The probe needs real sound to prove this file plays, not just a valid header,
    //     and any storage error propagates with its kind.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const samples = state.read(input);
    // ```
    let samples = state.read(input)?;
    // What:
    //     `samples.is_empty()` tests whether no audible block was found through the end of the audio.
    // Why:
    //     A file with only priming or concealed frames is not playable and must be returned to the dispatcher.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (samples.length === 0) return undefined;
    // ```
    if samples.is_empty() {
        return Ok(None);
    }
    // What:
    //     `Ok(Some((state, samples)))` wraps the prepared state and first block together for `Probe::open`.
    // Why:
    //     The caller stores both in `Playback` and delivers the block once.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return [state, samples];
    // ```
    return Ok(Some((state, samples)));
}

/// What:
///     The `impl State` block holds sequential packet consumption and gapless trimming.
/// Why:
///     Audio frames can carry filter history even when all of their samples are trimmed,
///     so reading and trimming live together with the decoder state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Methods grouped on the State type.
/// ```
impl State {
    /// What:
    ///     `read` reads and decodes packets until it finds one with audible samples after delay and padding,
    ///     returning those interleaved floats or an empty vector at the end of the recording.
    ///     It records packet offsets in the sparse index,
    ///     consumes timing metadata packets,
    ///     drops invalid side information packets while keeping decoder history,
    ///     and skips concealed frames.
    /// Why:
    ///     Playback asks for the next audible block and expects empty only at EOF,
    ///     while corrupt or fully trimmed packets still must advance decoder history for later frames.
    ///     `&mut BufReader<R>` lets it read directly from bytes already read ahead when available.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// read(input: BufReader<R>): Float32Array {
    ///   while (!this.ended) {
    ///     const start = this.next * layout.samples;
    ///     if (start >= end) { this.ended = true; break; }
    ///     const packet = this.frames.next(input);
    ///     if (!packet) { this.ended = true; break; }
    ///     const decoded = this.reservoir.decode(this.decoder, ...);
    ///     this.next++;
    ///     if (decoded.error) continue;
    ///     if (through <= this.wanted || this.decoder.lastFrameConcealed()) continue;
    ///     return trim(decoded.samples);
    ///   }
    ///   return new Float32Array();
    /// }
    /// ```
    fn read<R: Read>(
        &mut self,
        input: &mut BufReader<R>,
    ) -> io::Result<Vec<f32>> {
        // What:
        //     `self.frames.layout` is a copy of the stream layout whose `samples` is the frame count per packet.
        //     `self.timing.end.unwrap_or(u64::MAX)` uses the declared end or an unreachable maximum when unknown.
        // Why:
        //     A tagged file stops at its declared audible end,
        //     while an untagged one reads until physical EOF.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const layout = this.frames.layout;
        // const end = this.timing.end ?? 0xFFFFFFFFFFFFFFFFn;
        // ```
        let layout = self.frames.layout;
        let end = self.timing.end.unwrap_or(u64::MAX);
        // What:
        //     This `while !self.ended` loop runs until a block returns or the recording ends.
        // Why:
        //     Skipped and trimmed packets must not escape to the caller,
        //     so the loop continues internally until one audible block is ready.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // while (!this.ended) {
        // ```
        while !self.ended {
            // What:
            //     `start` is the absolute sample position of the next packet,
            //     computed with `self.next.saturating_mul(layout.samples)` so overflow stops at the maximum.
            // Why:
            //     Comparing this start against `end` detects the gapless end before reading more audio.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const start = this.next * layout.samples;
            // ```
            let start = self.next.saturating_mul(layout.samples);
            // What:
            //     This guard ends playback when the next packet starts at or past the declared or actual end.
            // Why:
            //     Padding frames after the declared end must not be decoded or delivered.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (start >= end) { this.ended = true; break; }
            // ```
            if start >= end {
                self.ended = true;
                break;
            }
            // What:
            //     This three-part `if let` chooses a direct slice when `frames.buffered(input.buffer())`
            //     finds a complete packet in the reader's lookahead,
            //     otherwise it reads one packet through `frames.next(input)?` into the frame buffer.
            //     The tuple is `(header, bytes, direct)`:
            //     for the direct path `bytes` borrows `input.buffer()[..size]` and `direct` is the byte count;
            //     for the buffered path `bytes` borrows the frame buffer and `direct` is zero.
            //     `let Some(parsed) = ... else` returns to `ended` and breaks when the source ends.
            // Why:
            //     Borrowing a complete frame directly from lookahead avoids copying its bytes,
            //     while a held source or split packet falls back to the reusable frame buffer.
            //     The `?` propagates a storage error from the fallback read.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // let header, bytes, direct = 0;
            // const fast = this.frames.buffered(input.buffer);
            // if (fast) { header = fast.header; bytes = input.buffer.subarray(0, fast.size); direct = fast.size; }
            // else {
            //   header = this.frames.next(input);
            //   if (!header) { this.ended = true; break; }
            //   bytes = this.frames.packet;
            // }
            // ```
            let (header, bytes, direct) =
                if let Some((parsed, size)) = self.frames.buffered(input.buffer()) {
                    // `&input.buffer()[..size]` borrows the first `size` buffered bytes read-only for decoding.
                    (parsed, &input.buffer()[..size], size)
                } else {
                    // `let Some(parsed) = self.frames.next(input)? else` reads the next packet or ends playback on EOF.
                    let Some(parsed) = self.frames.next(input)? else {
                        self.ended = true;
                        break;
                    };
                    // `self.frames.packet()` borrows the complete frame buffer for the packet just read.
                    (parsed, self.frames.packet(), 0)
                };
            // What:
            //     `self.index.remember(self.next, self.frames.offset)` records this packet's byte address if it falls on an index stride.
            // Why:
            //     A later seek can use sparse remembered boundaries instead of scanning every packet from the start.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // this.index.remember(this.next, this.frames.offset);
            // ```
            self.index.remember(self.next, self.frames.offset);
            // What:
            //     `side` is the byte offset where side information begins after the header and optional CRC,
            //     and `main` is the byte offset where compressed main data begins after side information.
            //     Both are computed from the validated header by the shared `mp3_frames` functions.
            // Why:
            //     The imported decoder takes side information and main data separately,
            //     and the checked offsets exclude the MPEG header and any transport checksum.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const side = frames.sideStart(header);
            // const main = frames.mainStart(header);
            // ```
            let side = frames::side_start(&header);
            let main = frames::main_start(&header);
            // What:
            //     `self.reservoir.decode(...)` hands the mutable decoder,
            //     the header,
            //     the borrowed side-information slice `&bytes[side..main]`,
            //     and the borrowed main-data slice `&bytes[main..]` to the reservoir-aware decoder.
            //     The `&mut self.decoder` borrows the boxed decoder for mutation during this call.
            // Why:
            //     After a seek the reservoir must prepend the exact preceding main data to this frame's main data,
            //     while ordinary sequential frames pass through the same call.
            //     `bytes` is a slice either from lookahead or from the frame buffer; both have the same layout.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const decoded = this.reservoir.decode(this.decoder, header, bytes.subarray(side, main), bytes.subarray(main));
            // ```
            let decoded = self.reservoir.decode(
                &mut self.decoder,
                &header,
                &bytes[side..main],
                &bytes[main..],
            );
            // What:
            //     When `direct` is nonzero, `input.consume(direct)` advances the read-ahead cursor exactly that many bytes
            //     and `self.frames.advance(direct)?` adds the same count to the frame scanner's absolute offset.
            //     Otherwise `self.frames.consume()?` advances by the frame buffer length.
            // Why:
            //     The direct path borrowed bytes from the reader buffer and must consume them;
            //     the buffered path already read them into the frame buffer and must reset that buffer.
            //     The `?` propagates an offset overflow.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (direct !== 0) { input.consume(direct); this.frames.advance(direct); }
            // else this.frames.consume();
            // ```
            if direct != 0 {
                input.consume(direct);
                self.frames.advance(direct)?;
            } else {
                self.frames.consume()?;
            }
            // What:
            //     `self.next += 1` moves the packet number to the packet after this one.
            // Why:
            //     The next loop iteration computes its start sample from this advanced count.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // this.next++;
            // ```
            self.next += 1;
            // What:
            //     `let Ok(mut samples) = decoded else { continue; }` handles an invalid side-information decode error
            //     by dropping this one packet and continuing to the next.
            // Why:
            //     The decoder retains its main-data reservoir so a later valid frame can still refer to the corresponding bytes,
            //     and one damaged packet must not end playback of the rest of the file.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (decoded instanceof Error) continue;
            // let samples = decoded.samples;
            // ```
            let Ok(mut samples) = decoded else {
                continue;
            };
            // What:
            //     `through` is the absolute sample position one past this packet's end,
            //     computed with `saturating_add(layout.samples)`.
            // Why:
            //     Both the initial delay check and the gapless end clipping compare against this boundary.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const through = start + layout.samples;
            // ```
            let through = start.saturating_add(layout.samples);
            // What:
            //     This condition skips a packet whose end is not past `wanted` (all before the seek target)
            //     or whose decoder reported every granule concealed as silence for missing reservoir data.
            // Why:
            //     Concealed silence before the first real audio must not be delivered as sound,
            //     and fully skipped packets still advanced decoder history above.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (through <= this.wanted || this.decoder.lastFrameConcealed()) continue;
            // ```
            if through <= self.wanted || self.decoder.last_frame_concealed() {
                continue;
            }
            // What:
            //     `width` is the channel count as a `usize` for multiplying frame counts by interleaved sample offsets.
            // Why:
            //     Truncation and draining below work in whole frames and multiply by this width.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const width = layout.channels;
            // ```
            let width = usize::from(layout.channels);
            // What:
            //     `keep` is how many frames of this block end before the gapless end,
            //     and `skip` is how many front frames are before `wanted`.
            //     `end.min(through) - start` and `self.wanted.saturating_sub(start)` are non-negative frame counts.
            // Why:
            //     Clipping both ends in whole frames before multiplying by channel count keeps stereo channels aligned.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const keep = Math.min(end, through) - start;
            // const skip = Math.max(0, this.wanted - start);
            // ```
            let keep = end.min(through) - start;
            let skip = self.wanted.saturating_sub(start);
            // What:
            //     This guard skips a packet when `skip` is at least `keep`,
            //     meaning no frame of this block lies in the audible requested range.
            // Why:
            //     A block entirely before the wanted position has already contributed history and has nothing to deliver.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (skip >= keep) continue;
            // ```
            if skip >= keep {
                continue;
            }
            // What:
            //     `samples.truncate(keep as usize * width)` drops frames past the gapless end.
            //     `as usize` narrows the frame count, which fits because it came from this packet.
            // Why:
            //     The caller must receive only the declared audible range.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // samples.length = keep * width;
            // ```
            samples.truncate(keep as usize * width);
            // What:
            //     When `skip` is nonzero, `samples.drain(..skip as usize * width)` removes the leading interleaved samples before the wanted position.
            // Why:
            //     Seeking within a packet starts exactly at the requested frame, not the packet boundary.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (skip !== 0) samples.splice(0, skip * width);
            // ```
            if skip != 0 {
                samples.drain(..skip as usize * width);
            }
            // `Ok(samples)` returns the first audible block as this call's success result.
            return Ok(samples);
        }
        // What:
        //     `Ok(Vec::new())` returns an empty owned vector when the ended flag ended the loop.
        // Why:
        //     The public `next_chunk` uses an empty vector as its EOF marker.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return new Float32Array();
        // ```
        return Ok(Vec::new());
    }
}

/// What:
///     The `impl Playback<R>` block exposes the public format facts and the controls players call:
///     reading the next block and seeking in seconds.
/// Why:
///     Playback state stays private while these methods match the shared `Track` interface.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Methods grouped on the Playback type.
/// ```
impl<R: Read + Seek> Playback<R> {
    /// What:
    ///     `rate` returns sample frames per second from the stream layout.
    /// Why:
    ///     The player device and seek conversion need the same rate.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// rate(): number { return this.state.frames.layout.rate; }
    /// ```
    pub fn rate(&self) -> u32 {
        return self.state.frames.layout.rate;
    }

    /// What:
    ///     `channels` returns the interleaved output channel count.
    /// Why:
    ///     The mixer and sample buffer sizes need the layout width.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// channels(): number { return this.state.frames.layout.channels; }
    /// ```
    pub fn channels(&self) -> u16 {
        return self.state.frames.layout.channels;
    }

    /// What:
    ///     `duration_secs` returns presentation duration in seconds excluding known delay and padding.
    /// Why:
    ///     The player displays and seeks by this gapless length.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// durationSecs(): number { return this.state.duration; }
    /// ```
    pub fn duration_secs(&self) -> f64 {
        return self.state.duration;
    }

    /// What:
    ///     `largest_packet_bytes` returns the maximum wire packet size for this MPEG version and rate,
    ///     even on variable-bitrate streams.
    ///     The value is `u64` to match the shared playback API;
    ///     its siblings are `u32`,
    ///     `usize` and `i32`,
    ///     but the API uses a 64-bit offset-sized count.
    /// Why:
    ///     Read-ahead buffers size themselves from this bound without parsing future packets.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// largestPacketBytes(): bigint { return this.state.frames.layout.maxPacket; }
    /// ```
    pub fn largest_packet_bytes(&self) -> u64 {
        return self.state.frames.layout.max_packet;
    }

    /// What:
    ///     `next_chunk` returns one block of interleaved floating-point PCM,
    ///     or an empty buffer at EOF.
    ///     The first call returns the block saved during probing when it is still present.
    /// Why:
    ///     Players pull blocks on their own schedule and treat an empty vector as the end marker.
    ///     Delivering the primed block first keeps probing from decoding it twice.
    ///     A drive interruption or failed read returns its original `io::Error` kind.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// nextChunk(): Float32Array {
    ///   if (this.first) { const saved = this.first; this.first = undefined; return saved; }
    ///   return this.state.read(this.input);
    /// }
    /// ```
    pub fn next_chunk(&mut self) -> io::Result<Vec<f32>> {
        // What:
        //     `self.first.take()` moves the optional saved block out and leaves `None` in its place.
        //     `if let Some(samples) = ...` runs only when a saved block exists.
        // Why:
        //     The primed block is delivered exactly once; a later call falls through to reading new packets.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (this.first) { const saved = this.first; this.first = undefined; return saved; }
        // ```
        if let Some(samples) = self.first.take() {
            // `Ok(samples)` wraps the saved block in the success result.
            return Ok(samples);
        }
        // What:
        //     `self.state.read(&mut self.input)` reads the next audible block from the same buffered source.
        // Why:
        //     Sequential playback continues from the decoder state and byte cursor left by probing or the last call.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.state.read(this.input);
        // ```
        return self.state.read(&mut self.input);
    }

    /// What:
    ///     `seek_seconds` seeks to the nearest sample on the gapless presentation timeline,
    ///     including after EOF and before the start.
    ///     It either trims within the saved primed block without resetting filters,
    ///     marks playback ended when the target is past the declared end,
    ///     or locates a decoded anchor and resets the raw decoder.
    /// Why:
    ///     Seeking must land on the same samples continuous playback would produce,
    ///     and a seek in the already primed block must not discard filter state.
    ///     `&mut self` mutates the cursor,
    ///     decoder history and pending state;
    ///     a non-finite time is reported as `InvalidInput`,
    ///     and failures to read history or reposition the source propagate.
    ///
    /// # Errors
    ///
    /// Returns `InvalidInput` for a non-finite time and propagates history or seek errors.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// seekSeconds(seconds: number): void {
    ///   if (!Number.isFinite(seconds)) throw invalidInput("non-finite MP3 seek");
    ///   const audible = Math.round(seconds * this.rate());
    ///   const wanted = Math.max(0, audible + this.state.timing.delay);
    ///   // try the primed block first, then locate an anchor and reset the decoder
    /// }
    /// ```
    pub fn seek_seconds(
        &mut self,
        seconds: f64,
    ) -> io::Result<()> {
        // What:
        //     `!seconds.is_finite()` is true for `NaN` and both infinities,
        //     before the float is converted to a frame number.
        //     When true, the fixed `InvalidInput` error is returned and the seek state stays unchanged.
        // Why:
        //     A float-to-integer cast would silently turn a non-finite value into frame zero or the end,
        //     while the shared playback API reports a non-finite seek time as invalid input.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!Number.isFinite(seconds)) throw Object.assign(new Error("non-finite MP3 seek"), { kind: "InvalidInput" });
        // ```
        if !seconds.is_finite() {
            return Err(io::Error::new(
                ErrorKind::InvalidInput,
                "non-finite MP3 seek",
            ));
        }
        // What:
        //     `audible` is the requested frame position on the gapless timeline,
        //     computed by rounding `seconds * rate` and converting to `u64`.
        //     `as u64` saturates negative values to zero and truncates the already-rounded float.
        // Why:
        //     A negative seek time means the beginning,
        //     matching the shared test that seeks to `-1.0` and expects frame zero.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const audible = Math.max(0, Math.round(seconds * this.rate()));
        // ```
        let audible = (seconds * f64::from(self.rate())).round() as u64;
        // What:
        //     `wanted` adds the initial delay to the audible target with `saturating_add`.
        // Why:
        //     `State::read` clips decoded samples against the untrimmed timeline including delay,
        //     so the requested audible frame maps to `audible + delay` there.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const wanted = audible + this.state.timing.delay;
        // ```
        let wanted = audible.saturating_add(self.state.timing.delay);
        // What:
        //     `next` is the untrimmed sample position after all packets already consumed,
        //     computed as `state.next * samples` with saturation.
        // Why:
        //     This marks the end of the primed block so a seek inside it can trim only that block.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const next = this.state.next * this.state.frames.layout.samples;
        // ```
        let next = self
            .state
            .next
            .saturating_mul(self.state.frames.layout.samples);
        // What:
        //     `if let Some(first) = self.first.as_mut()` borrows the saved primed block mutably when present,
        //     checking whether `wanted` falls in its `(start..end)` range:
        //     `end` is the earlier of `next` and declared end,
        //     `start` is `end` minus the block's frame count.
        //     When inside, `first.drain(..(wanted - start) as usize * width)` drops the earlier frames,
        //     sets `state.wanted`, and returns `Ok(())`.
        // Why:
        //     The first valid packet may follow corrupt ones,
        //     and its actual length accounts for padding even on a one-packet track.
        //     A seek within this block needs no filter reset because the decoder already has this history.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (this.first) {
        //   const end = Math.min(next, this.timing.end ?? Infinity);
        //   const start = end - this.first.length / width;
        //   if (start <= wanted && wanted < end) {
        //     this.first.splice(0, (wanted - start) * width);
        //     this.state.wanted = wanted;
        //     return;
        //   }
        // }
        // ```
        if let Some(first) = self.first.as_mut() {
            // `width` is the channel count as `usize` for indexing the interleaved primed block.
            let width = usize::from(self.state.frames.layout.channels);
            // `end` is the block's untrimmed end, capped at the declared gapless end when present.
            let end = next.min(self.state.timing.end.unwrap_or(u64::MAX));
            // `start` is the block's untrimmed start derived from its length divided by channel width.
            let start = end.saturating_sub((first.len() / width) as u64);
            // What:
            //     `(start..end).contains(&wanted)` tests whether the target lies inside this half-open frame range.
            // Why:
            //     Only an in-block target can be served by draining the primed samples.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (start <= wanted && wanted < end) {
            // ```
            if (start..end).contains(&wanted) {
                // What:
                //     `first.drain(..(wanted - start) as usize * width)` removes the interleaved frames before the target.
                //     `self.state.wanted = wanted` records the new clip position and `return Ok(())` ends the seek.
                // Why:
                //     The remaining primed block starts exactly at the requested audible frame,
                //     and the next `next_chunk` already holds filter history for it.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // this.first.splice(0, (wanted - start) * width);
                // this.state.wanted = wanted;
                // return;
                // ```
                first.drain(..(wanted - start) as usize * width);
                self.state.wanted = wanted;
                return Ok(());
            }
        }
        // What:
        //     `had_first` records whether a primed block existed before `self.first.take()` clears it,
        //     and `current` is `had_first.then_some(self.state.next)`,
        //     giving `Some(state.next)` only when the reader position immediately follows that block.
        // Why:
        //     Rewinding to packet zero would throw away lookahead when the next unread packet is already a valid anchor.
        //     `then_some` turns the boolean into an option without a closure.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const hadFirst = this.first !== undefined;
        // this.first = undefined;
        // const current = hadFirst ? this.state.next : undefined;
        // ```
        let had_first = self.first.take().is_some();
        let current = had_first.then_some(self.state.next);
        // What:
        //     `self.state.timing.end.is_some_and(...)` is replaced by a pattern guard here:
        //     `matches!(end, Some(end) if wanted >= end)` checks both that an end exists and that the target reaches it.
        // Why:
        //     A seek to or past the declared end should set `ended` and return without reading audio or reallocating filters.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (this.state.timing.end !== undefined && wanted >= this.state.timing.end) {
        //   this.state.ended = true;
        //   return;
        // }
        // ```
        if matches!(self.state.timing.end, Some(end) if wanted >= end) {
            self.state.ended = true;
            return Ok(());
        }
        // What:
        //     `let Some(anchor) = self.state.index.locate(...)? else` seeks the packet reader to
        //     the reservoir and filter history before `wanted`;
        //     `&mut self.input`, `&mut self.state.frames`, `&mut self.state.reservoir` and `current`
        //     lend each piece to the locator.
        //     When it returns `None`, the stream ended before the target, so playback marks ended.
        // Why:
        //     Layer III frames can reference earlier main data,
        //     and synthesis needs preceding granules,
        //     so the locator picks an anchor before the target and refills the reservoir from the source.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const anchor = this.state.index.locate(this.input, this.state.frames, wanted, this.state.reservoir, current);
        // if (anchor === undefined) { this.state.ended = true; return; }
        // ```
        let Some(anchor) = self.state.index.locate(
            &mut self.input,
            &mut self.state.frames,
            wanted,
            &mut self.state.reservoir,
            current,
        )?
        else {
            self.state.ended = true;
            return Ok(());
        };
        // What:
        //     `*self.state.decoder = Mp3Decode::new()` replaces the boxed decoder's value with a fresh default decoder.
        // Why:
        //     At a new anchor the transform overlap and synthesis FIFO must be clean,
        //     and the reservoir cache already holds the compressed bytes needed for the first frame.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.state.decoder = new Mp3Decode();
        // ```
        *self.state.decoder = Mp3Decode::new();
        // What:
        //     The next four assignments start decoding at `anchor`, request `wanted`,
        //     clear `ended`, and return `Ok(())`.
        // Why:
        //     `read` then decodes and trims samples from that anchor through the requested position.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.state.next = anchor;
        // this.state.wanted = wanted;
        // this.state.ended = false;
        // return;
        // ```
        self.state.next = anchor;
        self.state.wanted = wanted;
        self.state.ended = false;
        return Ok(());
    }
}

/// What:
///     The `tests` module holds MP3 playback checks in a sidecar file.
/// Why:
///     Tests stay beside the code without counting toward this file's code line budget.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import "./mp3_tests.ts";
/// ```
#[cfg(test)]
#[path = "mp3_tests.rs"]
mod tests;

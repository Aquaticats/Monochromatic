//! What:
//!     Generates Matroska PCM recordings in memory for the previous-player speed controls.
//!     The eight-byte EBML length makes even the largest test cluster a direct append,
//!     and 48 kHz stereo fixed-size packets plus 96 kHz variable-size float packets cover the old playback paths.
//! Why:
//!     A listener must hear the same samples through both players,
//!     so the benchmark builds fixtures whose stored widths and packet boundaries are known without storing a fixture file.
//!     Generating them outside the timed loop keeps fixture cost out of the measurement.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function recording(codec: string, bits: number): [Uint8Array, number, number];
//! ```

/// What:
///     `super` is the parent `matroska_tests` module.
///     From it this module imports `Case`,
///     the record describing one fixture for the speed harness,
///     and `time`,
///     and from `matroska_tests` also `verify`,
///     the shared turn-taking comparison that checks samples and time.
/// Why:
///     The generated recordings are fed into the same Matroska comparison as the stored fixtures,
///     so they reuse its case record and timing rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Case, time, verify } from "./matroska_tests.ts";
/// ```
use super::{
    Case,
    time,
    verify,
};

/// What:
///     `RATE: u32 = 48_000` is the sample rate of the fixed-size generated recordings.
///     Its siblings are `u16`,
///     which cannot hold 48,000,
///     and `usize`,
///     whose width varies by platform;
///     `u32` is the rate type used by the shared audio API.
/// Why:
///     Twenty milliseconds at 48 kHz gives 960 frames per packet,
///     the steady packet size the old Matroska reader saw.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RATE = 48_000;
/// ```
const RATE: u32 = 48_000;
/// What:
///     `CHANNELS: usize = 2` is the number of interleaved channels in every generated recording.
///     Its sibling `u16` would match the codec field but would need widening for slice indexing;
///     `usize` is the count Rust uses to index sample slices.
/// Why:
///     Stereo frames exercise interleaving and make every frame two samples wide.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CHANNELS = 2;
/// ```
const CHANNELS: usize = 2;

/// What:
///     `element` wraps one EBML element as its identifier bytes,
///     an eight-byte size field and its payload.
///     `id` borrows the identifier bytes already carrying the EBML variable-length marker,
///     and `bytes` borrows the element payload.
/// Why:
///     Matroska is an EBML tree,
///     and fixing the size field at eight bytes lets the generator append payloads
///     without knowing their final size or rewriting earlier bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function element(id: Uint8Array, bytes: Uint8Array): Uint8Array {
///   const result = new Uint8Array(id.length + 8 + bytes.length);
///   result.set(id, 0);
///   result.set(encodeEightByteVint(bytes.length), id.length);
///   result.set(bytes, id.length + 8);
///   return result;
/// }
/// ```
fn element(
    id: &[u8],
    bytes: &[u8],
) -> Vec<u8> {
    // What:
    //     `id.to_vec()` copies the borrowed identifier bytes into a new owned growable byte list.
    //     `Vec<u8>` is Rust's owned growable byte array; its siblings are the borrowed `&[u8]` slice
    //     and the fixed-size `[u8; N]` array.
    // Why:
    //     The caller needs one contiguous buffer to append the size and payload into.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const result = new Uint8Array(id).slice();
    // ```
    let mut result = id.to_vec();
    // What:
    //     `1_u64 << 56` sets the high bit of the eight-byte size field, the EBML marker for an eight-byte length;
    //     `bytes.len() as u64` widens the platform-sized length to an unsigned 64-bit integer,
    //     and `|` combines them with bitwise OR.
    //     `u64` is chosen because eight bytes fit its width exactly;
    //     its siblings `u32` and `usize` are narrower or platform-dependent.
    // Why:
    //     Every Matroska element in this fixture is written with one direct, growable append width.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const size = (1n << 56n) | BigInt(bytes.length);
    // ```
    let size = (1_u64 << 56) | bytes.len() as u64;
    // Append the size in big-endian byte order and then the payload bytes.
    result.extend_from_slice(&size.to_be_bytes());
    result.extend_from_slice(bytes);
    return result;
}

/// What:
///     `payload` encodes `frames` stereo frames starting at frame `start` as packed PCM bytes.
///     `bits` selects 16-bit and 24-bit signed integers,
///     or 32-bit and 64-bit IEEE floats.
///     The packed sample points include both signs and every low byte.
/// Why:
///     The old and shared players must convert every supported byte width identically,
///     so the generator walks through positive and negative samples and every low-byte pattern.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function payload(start: number, frames: number, bits: number): Uint8Array {
///   const count = frames * CHANNELS;
///   const bytes: number[] = [];
///   for (let sample = start * CHANNELS; sample < start * CHANNELS + count; sample++) {
///     const value = wrapInt16(sample);
///     // pack little-endian 16/24-bit integer or normalized float
///   }
///   return Uint8Array.from(bytes);
/// }
/// ```
fn payload(
    start: usize,
    frames: usize,
    bits: u8,
) -> Vec<u8> {
    // One sample per channel per frame, so the interleaved count is frames times channels.
    let count = frames * CHANNELS;
    // What:
    //     `Vec::with_capacity(n)` allocates an empty owned byte list already sized for `n` bytes.
    //     `bits / 8` is the stored byte width; `usize::from(...)` widens the `u8` count to `usize`
    //     because allocation sizes and slice indexing use `usize`, not `u8`.
    // Why:
    //     Reserving the exact output length avoids reallocating while thousands of samples are appended.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const bytes: number[] = new Array(count * (bits / 8));
    // ```
    let mut bytes = Vec::with_capacity(count * usize::from(bits / 8));
    // What:
    //     `start * CHANNELS..start * CHANNELS + count` is a half-open range of global sample indexes
    //     from the first sample of this packet to one past its last sample.
    //     `for sample in ...` walks it in order without an index variable.
    // Why:
    //     Every packet continues the same sample sequence so a seek can compare the same audible points.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let sample = start * CHANNELS; sample < start * CHANNELS + count; sample++)
    // ```
    for sample in start * CHANNELS..start * CHANNELS + count {
        // What:
        //     `sample as i16` narrows the sample counter to a signed 16-bit integer,
        //     wrapping modulo 65,536 when the counter passes the `i16` range.
        //     Its siblings are `u16` (unsigned) and `i32`/`i64` (wider signed).
        // Why:
        //     Reusing the wrapped counter gives both signs and every low byte across the recording.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const value = ((sample + 32768) % 65536) - 32768;
        // ```
        let value = sample as i16;
        // What:
        //     `let [low, high] = value.to_le_bytes();` converts the integer to its two little-endian bytes
        //     and destructures the fixed array into the low byte first and the sign-carrying high byte second.
        // Why:
        //     Every stored PCM layout below starts from those two signed 16-bit bytes.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const [low, high] = [(value & 0xff) >>> 0, (value >> 8) & 0xff];
        // ```
        let [low, high] = value.to_le_bytes();
        // What:
        //     `match bits` selects the encoding arm for the requested bit depth;
        //     each arm appends the little-endian sample bytes to `bytes`.
        //     `_ => unreachable!("test width")` is the catch-all arm that panics if a caller passes another width.
        // Why:
        //     The four widths exercise the four PCM conversions the decoder supports.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // switch (bits) { case 16: ...; case 24: ...; case 32: ...; case 64: ...; default: throw new Error("test width"); }
        // ```
        match bits {
            16 => bytes.extend_from_slice(&[low, high]),
            // Packed 24-bit little-endian: high XOR low fills the low byte so every value appears,
            // low goes in the middle byte, and high carries the sign in the top byte.
            24 => bytes.extend_from_slice(&[high ^ low, low, high]),
            // Convert the signed 16-bit point to a signed 32-bit float normalized by 32,768.
            32 => bytes.extend_from_slice(&(f32::from(value) / -f32::from(i16::MIN)).to_le_bytes()),
            // Use the same normalization in 64-bit floating point for the variable-packet fixture.
            64 => bytes.extend_from_slice(&(f64::from(value) / -f64::from(i16::MIN)).to_le_bytes()),
            // No other bit depth is generated by this test fixture builder.
            _ => unreachable!("test width"),
        }
    }
    return bytes;
}

/// What:
///     `recording` builds one complete matroska file with an RFC 9559 Info element,
///     one stereo PCM track and a sequence of SimpleBlocks,
///     returning its bytes,
///     sample rate and total frame count.
///     `codec` is the Matroska codec identifier such as `A_PCM/INT/LIT`,
///     and `bits` is the stored bit depth.
/// Why:
///     The speed comparison needs one self-contained in-memory recording per stored width,
///     including a two-cluster variable-packet file whose later cluster has a millisecond timestamp.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function recording(codec: string, bits: number): [Uint8Array, number, number] { ... }
/// ```
fn recording(
    codec: &str,
    bits: u8,
) -> (Vec<u8>, u32, usize) {
    // FFmpeg n9.1 resampling 44.1 kHz signed 16-bit stereo to 96 kHz f64
    // produced these first packet lengths in bytes (ffprobe packet.size).
    // What:
    //     `(rate, sizes)` is a tuple of the output sample rate and a list of packet frame counts.
    //     The `if bits == 64` branch converts the three recorded byte lengths to frames
    //     by dividing by one stereo frame of two f64 samples; the else branch makes 50 equal 960-frame packets.
    // Why:
    //     The 64-bit fixture must reproduce variable packet sizes and a later cluster timestamp;
    //     the ordinary widths use one second of evenly spaced twenty-millisecond packets.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [rate, sizes] = bits === 64
    //   ? [96000, [142112, 142672, 142656].map((n) => n / (CHANNELS * 8))]
    //   : [RATE, Array.from({ length: 50 }, () => Math.trunc(RATE / 50))];
    // ```
    let (rate, sizes) = if bits == 64 {
        // `size_of::<f64>()` is the eight-byte width of one double-precision sample.
        let stride = CHANNELS * size_of::<f64>();
        (
            96_000,
            // What:
            //     `.map(|length| return length / stride)` applies the closure to each recorded byte length;
            //     `.to_vec()` copies the resulting three-element array into an owned vector.
            // Why:
            //     The fixture builder needs frame counts, not byte counts, to advance timestamps.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // [142112, 142672, 142656].map((length) => length / stride)
            // ```
            [142_112, 142_672, 142_656]
                .map(|length| return length / stride)
                .to_vec(),
        )
    } else {
        // What:
        //     `vec![value; 50]` is Rust's repeat constructor: one vector of fifty copies of
        //     `RATE as usize / 50`. `as usize` narrows/widens to the index-sized integer used by packet lengths.
        // Why:
        //     48 kHz divided by 50 gives 960-frame packets, fifty of which fill one second.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // [RATE, new Array(50).fill(Math.trunc(RATE / 50))]
        // ```
        (RATE, vec![RATE as usize / 50; 50])
    };
    // What:
    //     `sizes.iter().sum()` borrows each packet length without consuming the list and adds them into `frames`.
    //     `usize` is the index-sized unsigned integer chosen for frame counts because the same counts index slices later.
    // Why:
    //     The Matroska duration and the benchmark case must report the total number of stereo frames.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const frames = sizes.reduce((a, b) => a + b, 0);
    // ```
    let frames: usize = sizes.iter().sum();
    // Convert the frame count to seconds as a float, round to whole milliseconds, and store the f64 duration value.
    let duration = (frames as f64 * 1000.0 / f64::from(rate)).round();
    // What:
    //     The EBML header element `0x1A45DFA3` contains the DocType element `0x4282` with bytes `"matroska"`.
    // Why:
    //     Both probes need the Matroska family marker before they parse the segment below.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const header = element([0x1A, 0x45, 0xDF, 0xA3], element([0x42, 0x82], utf8("matroska")));
    // ```
    let header = element(
        &[0x1a, 0x45, 0xdf, 0xa3],
        &element(&[0x42, 0x82], b"matroska"),
    );
    // What:
    //     The Info element `0x1549A966` contains the Duration element `0x4489` with the f64 duration in milliseconds.
    // Why:
    //     The duration gives the player its declared time span while packets carry the actual sample positions.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const info = element([0x15, 0x49, 0xA9, 0x66], element([0x44, 0x89], f64Be(duration)));
    // ```
    let info = element(
        &[0x15, 0x49, 0xa9, 0x66],
        &element(&[0x44, 0x89], &duration.to_be_bytes()),
    );
    // What:
    //     The Audio element `0xE1` holds SampleRate `0xB5` (f64 big-endian),
    //     Channels `0x9F` (one byte) and BitDepth `0x6264` (one byte).
    //     `.concat()` joins the three byte lists into one borrowed-backed owned list.
    // Why:
    //     The shared and previous readers parse these three fields to choose the PCM conversion and frame width.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const audio = concat([
    //   element([0xB5], f64Be(rate)),
    //   element([0x9F], [CHANNELS]),
    //   element([0x62, 0x64], [bits]),
    // ]);
    // ```
    let audio = [
        element(&[0xb5], &f64::from(rate).to_be_bytes()),
        element(&[0x9f], &[CHANNELS as u8]),
        element(&[0x62, 0x64], &[bits]),
    ]
    .concat();
    // What:
    //     The TrackEntry element `0xAE` holds TrackNumber `1`, TrackUID `1`, TrackType `2` (audio),
    //     the CodecID bytes and the Audio element.
    // Why:
    //     The players skip non-audio tracks and select this one track by its identifier and codec name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const track = concat([
    //   element([0xD7], [1]), element([0x73, 0xC5], [1]), element([0x83], [2]),
    //   element([0x86], utf8(codec)), element([0xE1], audio),
    // ]);
    // ```
    let track = [
        element(&[0xd7], &[1]),
        element(&[0x73, 0xc5], &[1]),
        element(&[0x83], &[2]),
        element(&[0x86], codec.as_bytes()),
        element(&[0xe1], &audio),
    ]
    .concat();
    // Wrap the track entry in the Tracks element `0x1654AE6B`.
    let tracks = element(&[0x16, 0x54, 0xae, 0x6b], &element(&[0xae], &track));
    // What:
    //     `Vec::new()` creates an empty owned list of complete cluster bytes to append as we go.
    // Why:
    //     The 64-bit fixture needs two clusters, and storing them separately makes the split explicit.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const clusters: Uint8Array[] = [];
    // ```
    let mut clusters = Vec::new();
    // The first Cluster element `0x1F43B675` starts with a Timestamp element `0xE7` of zero.
    let mut data = element(&[0xe7], &[0]);
    // `start` is the first frame index of the packet being added; `base` is the current cluster's timestamp in milliseconds.
    let mut start = 0usize;
    let mut base = 0;
    // What:
    //     `sizes.into_iter().enumerate()` consumes the packet-size list and pairs each size with its index.
    //     `index` counts packets so the third 64-bit packet can start a second cluster;
    //     `count` is that packet's frame count.
    // Why:
    //     Timestamps must be computed from the accumulated frame position while the index finds the cluster split.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const [index, count] of sizes.entries())
    // ```
    for (index, count) in sizes.into_iter().enumerate() {
        // Round the packet's start time in frames to whole milliseconds for the SimpleBlock timestamp.
        let time = (start as f64 * 1000.0 / f64::from(rate)).round() as u16;
        // What:
        //     On the third 64-bit packet, close the first cluster and start a second one whose
        //     Timestamp is `base = time`; the new cluster's SimpleBlock then begins at relative time zero.
        // Why:
        //     A cue-less jump to the last cluster must recover variable sample positions despite millisecond rounding.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (bits === 64 && index === 2) {
        //   clusters.push(element(CLUSTER, data));
        //   base = time;
        //   data = element([0xE7], u16Be(base));
        // }
        // ```
        if bits == 64 && index == 2 {
            // A cue-less jump to the last cluster must recover the variable sample
            // positions despite its millisecond timestamp.
            clusters.extend(element(&[0x1f, 0x43, 0xb6, 0x75], &data));
            base = time;
            data = element(&[0xe7], &base.to_be_bytes());
        }
        // What:
        //     `vec![0x81]` starts a SimpleBlock with the one-byte variable-length track number 1.
        //     The block then holds a two-byte signed relative timestamp `time - base`,
        //     the flags byte `0x80` (keyframe) and the interleaved PCM payload.
        // Why:
        //     Every SimpleBlock points at the same selected audio track and carries the packet's audible samples.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const block = [0x81, ...u16Be(time - base), 0x80, ...payload(start, count, bits)];
        // ```
        let mut block = vec![0x81];
        block.extend_from_slice(&(time - base).to_be_bytes());
        // `0x80` marks this SimpleBlock as a keyframe with no lacing.
        block.push(0x80);
        block.extend(payload(start, count, bits));
        // What:
        //     Wrap `block` in the SimpleBlock element `0xA3` and append it to the current cluster payload.
        // Why:
        //     The cluster payload is one contiguous list of child elements passed to the final cluster wrapper.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // data = concat([data, element([0xA3], block)]);
        // ```
        data.extend(element(&[0xa3], &block));
        // Advance the frame position by this packet's frames for the next packet's timestamp.
        start += count;
    }
    // Close the last cluster, then wrap Info, Tracks and clusters inside the Segment element `0x18538067`.
    clusters.extend(element(&[0x1f, 0x43, 0xb6, 0x75], &data));
    let segment = element(
        &[0x18, 0x53, 0x80, 0x67],
        &[info, tracks, clusters].concat(),
    );
    // What:
    //     `[header, segment].concat()` joins the EBML header and Segment into one owned byte vector;
    //     the parentheses return that vector together with the rate and total frame count.
    // Why:
    //     The caller receives everything needed to describe and check the generated Matroska file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return [concat([header, segment]), rate, frames];
    // ```
    return ([header, segment].concat(), rate, frames);
}

/// What:
///     `#[cfg(test)] #[path = "matroska_pcm_tests.rs"] mod tests;`
///     declares the sidecar module holding the synthetic PCM sample and speed test.
/// Why:
///     The package keeps tests in sidecars,
///     and this sidecar can still call the private generators,
///     `CHANNELS` and `time`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import "./matroska_pcm_tests.ts"; // tests only
/// ```
#[cfg(test)]
#[path = "matroska_pcm_tests.rs"]
mod tests;

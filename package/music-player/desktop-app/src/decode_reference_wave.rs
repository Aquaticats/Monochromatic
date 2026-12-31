//! Independent test reader for the floating-point WAVE pipe produced by FFmpeg.
//! This file is compiled only by the desktop integration tests.
//! The process writes an unknown-length data chunk and signals EOF by closing stdout.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export class Pipe {
//!   static open(stdout: Readable): Pipe;
//!   spec(): AudioSpec;
//!   nextChunk(): Float32Array;
//! }
//! ```

/// What:
///     `super::AudioSpec` is the `rate`,
///     `channels` and `duration_secs` record
///     that both the desktop decoder and this reference reader report.
///     Its siblings are a separate reference-only spec type,
///     which would duplicate the fields,
///     and a raw tuple,
///     which would hide which number means what.
/// Why:
///     The test compares this FFmpeg pipe's format and samples with the shared decoder using the same record,
///     so both sides speak the player's own output format.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { AudioSpec } from "./decode";
/// ```
use super::AudioSpec;
/// What:
///     `std::io` is Rust's standard input/output module,
///     holding the `Read` trait,
///     the `io::Result` alias and `io::Error`.
///     `ErrorKind` is the enum of broad categories inside an `io::Error`,
///     with siblings `io::Error` that also keeps the operating system message
///     and `std::io::ErrorKind` alone that names only the category.
///     `Read` is the trait whose `read` method fills a byte buffer,
///     with `BufRead` as its buffered sibling.
/// Why:
///     This reader consumes a child process's stdout through `Read`,
///     and it reports a short header or partial frame through `io::Error` with the matching category.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Readable } from "node:stream";
/// // Built in: `Error` carries a code such as "UnexpectedEof".
/// ```
use std::io::{
    self,
    ErrorKind,
    Read,
};
/// What:
///     `std::process::ChildStdout` is the pipe end connected to a child process's standard output.
///     Its sibling `std::process::ChildStdin` writes into the child,
///     while this type reads out of it.
/// Why:
///     The FFmpeg reference test starts FFmpeg as a child process and reads its floating-point WAVE from this pipe.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ChildProcess } from "node:child_process";
/// type ChildStdout = ChildProcess["stdout"];
/// ```
use std::process::ChildStdout;

/// What:
///     `Pipe` is the reference decoder's streaming reader over FFmpeg's floating-point WAVE output.
///     `data` is the child's stdout pipe,
///     `spec` is the format read from its `fmt ` chunk,
///     and `storage` is a reusable byte buffer sized to one output block.
///     Its sibling `decode_ffmpeg` is the process and command side that creates this pipe and reports duration.
/// Why:
///     FFmpeg writes a WAVE stream whose `data` chunk length is unknown,
///     so this reader parses just enough chunk headers to find the format and data start,
///     then reads sample bytes until the pipe closes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Pipe = { data: ChildStdout; spec: AudioSpec; storage: Uint8Array };
/// ```
pub(super) struct Pipe {
    /// What:
    ///     `data: ChildStdout` is the readable pipe carrying FFmpeg's WAVE bytes.
    ///     It is owned here,
    ///     so dropping the `Pipe` closes the read end and lets the child stop writing.
    /// Why:
    ///     The next chunk call reads directly from this pipe until it has a full block or reaches EOF.
    data: ChildStdout,
    /// What:
    ///     `spec: AudioSpec` is the sample rate and channel count parsed from FFmpeg's `fmt ` chunk,
    ///     with an unknown duration of zero because a pipe does not announce a total length.
    /// Why:
    ///     `next_chunk` needs the channel count to check for whole frames and to convert byte counts,
    ///     and tests compare this spec with the shared decoder's format.
    spec: AudioSpec,
    /// What:
    ///     `storage: Vec<u8>` is the owned byte buffer one chunk is read into and then reused.
    ///     Its sibling `&mut [u8]` would borrow a caller's buffer,
    ///     while this reader keeps its own across calls.
    /// Why:
    ///     Reading a fixed block avoids allocating a fresh vector for every chunk,
    ///     and its length is computed once from the sample rate,
    ///     channels and `f32` width.
    storage: Vec<u8>,
}

/// What:
///     `discard` skips exactly `bytes` from `input` without allocating memory for them,
///     and returns an `UnexpectedEof` error if the stream ends before that many bytes arrive.
///     `input: &mut impl Read` borrows any readable source mutably,
///     `input.take(bytes)` limits the borrow to at most `bytes`,
///     and `io::copy` copies those limited bytes into `io::sink()`,
///     a destination that throws bytes away.
/// Why:
///     A WAVE header can declare a huge chunk length,
///     and this reference reader must skip it
///     without ever allocating from the untrusted length a pipe header carries.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function discard(input: Readable, bytes: number): void {
///   for (let skipped = 0; skipped < bytes; ) {
///     const chunk = input.read(Math.min(bytes - skipped, 8192));
///     if (chunk.length === 0) throw new Error("UnexpectedEof: short reference WAVE chunk");
///     skipped += chunk.length;
///   }
/// }
/// ```
fn discard(
    input: &mut impl Read,
    bytes: u64,
) -> io::Result<()> {
    // What:
    //     `io::copy(&mut input.take(bytes), &mut io::sink())?` copies at most `bytes` bytes to a discard sink,
    //     returning the number copied or propagating a read error with `?`.
    //     `!= bytes` compares that count with the full requested length.
    // Why:
    //     A WAVE chunk whose declared length exceeds the stream leaves a short copy,
    //     which must be an `UnexpectedEof` rather than silently accepting a truncated file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const copied = copyToSink(input.take(bytes));
    // if (copied !== bytes) throw new Error("UnexpectedEof: short reference WAVE chunk");
    // ```
    if io::copy(&mut input.take(bytes), &mut io::sink())? != bytes {
        // What:
        //     `io::Error::new(ErrorKind::UnexpectedEof, "short reference WAVE chunk")`
        //     builds an error with the end-of-file category and the fixed test message.
        // Why:
        //     The test reader must refuse a chunk shorter than its header promised.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // throw Object.assign(new Error("short reference WAVE chunk"), { kind: "UnexpectedEof" });
        // ```
        return Err(io::Error::new(
            ErrorKind::UnexpectedEof,
            "short reference WAVE chunk",
        ));
    }
    // What:
    //     `Ok(())` wraps the unit value as success.
    // Why:
    //     The caller only needs to know the bytes were discarded without error.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return;
    // ```
    return Ok(());
}

/// What:
///     `layout` reads one WAVE `fmt ` chunk from `input`,
///     checks that it describes 32-bit floating-point PCM with a sound rate and channel count,
///     discards any remaining format bytes and padding,
///     and returns the `AudioSpec`.
///     `size` is the chunk's declared byte length;
///     `bytes` is a sixteen-byte scratch array.
///     `tag` is the format code (3 is IEEE float,
///     `0xfffe` is extensible),
///     `channels` is the channel count,
///     `rate` is samples per second,
///     and `depth` is bits per sample.
/// Why:
///     FFmpeg is asked for `pcm_f32le` output,
///     so any other format means this reference is not comparable;
///     a wrong format must fail loudly rather than produce mismatched samples.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function layout(input: Readable, size: number): AudioSpec {
///   if (size < 16) throw new Error("InvalidData: missing reference WAVE layout");
///   const bytes = readExact(input, 16);
///   ...
///   return { rate, channels, durationSecs: 0 };
/// }
/// ```
fn layout(
    input: &mut impl Read,
    size: u32,
) -> io::Result<AudioSpec> {
    // What:
    //     `let mut bytes = [0; 16]` declares a mutable sixteen-byte fixed array for the base WAVE format fields.
    //     `size < bytes.len() as u32` compares the declared chunk length with sixteen after casting the length to `u32`.
    // Why:
    //     The base WAVE format chunk is at least sixteen bytes,
    //     and a shorter one has no complete layout to read.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const bytes = new Uint8Array(16);
    // if (size < bytes.length) throw new Error("InvalidData: missing reference WAVE layout");
    // ```
    let mut bytes = [0; 16];
    if size < bytes.len() as u32 {
        // What:
        //     `io::Error::new(ErrorKind::InvalidData, "missing reference WAVE layout")`
        //     returns an invalid-data error from `layout`.
        // Why:
        //     A format chunk shorter than the base fields cannot describe a WAVE layout.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // throw Object.assign(new Error("missing reference WAVE layout"), { kind: "InvalidData" });
        // ```
        return Err(io::Error::new(
            ErrorKind::InvalidData,
            "missing reference WAVE layout",
        ));
    }
    // What:
    //     `input.read_exact(&mut bytes)?` fills all sixteen bytes or returns an error with `?`;
    //     the mutable borrow lets the reader write into the array.
    // Why:
    //     The format fields are little-endian numbers at known offsets inside these sixteen bytes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // readExact(input, bytes);
    // ```
    input.read_exact(&mut bytes)?;
    // What:
    //     `tag`, `channels`, `rate` and `depth` decode the little-endian WAVE fields:
    //     format tag from bytes 0..2, channel count from 2..4,
    //     sample rate from 4..8 through `try_into().expect("sample rate")`,
    //     and bits per sample from 14..16.
    //     `u16::from_le_bytes` and `u32::from_le_bytes` decode the integer byte order;
    //     `bytes[4..8].try_into()` converts that slice to a four-byte array, and `.expect` panics only if the slice length is wrong,
    //     which the fixed array guarantees here.
    // Why:
    //     WAVE stores its fields little-endian, and the test must extract the exact rate, channels and depth.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const tag = le16(bytes, 0);
    // const channels = le16(bytes, 2);
    // const rate = le32(bytes, 4);
    // const depth = le16(bytes, 14);
    // ```
    let tag = u16::from_le_bytes([bytes[0], bytes[1]]);
    let channels = u16::from_le_bytes([bytes[2], bytes[3]]);
    let rate = u32::from_le_bytes(bytes[4..8].try_into().expect("sample rate"));
    let depth = u16::from_le_bytes([bytes[14], bytes[15]]);
    // What:
    //     `rest` is the number of format-chunk bytes after those sixteen,
    //     computed by converting the declared `size` to `u64` and subtracting the sixteen bytes just read.
    // Why:
    //     The remaining bytes and any odd-size padding must be discarded before the next chunk header.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let rest = BigInt(size) - 16n;
    // ```
    let mut rest = u64::from(size) - bytes.len() as u64;
    // What:
    //     `sample_tag` is the underlying format code:
    //     for `tag == 0xfffe` (WAVE_FORMAT_EXTENSIBLE) and at least twenty-four remaining bytes,
    //     it reads a twenty-four-byte extension, subtracts those bytes from `rest`,
    //     and takes the first two bytes of the sub-format GUID at `extended[8..10]` as the real sample tag.
    //     Otherwise it keeps `tag` as the sample tag.
    // Why:
    //     WAVE_FORMAT_EXTENSIBLE stores the actual PCM or float format code inside its extension GUID,
    //     so checking only `0xfffe` would reject valid floating-point extensible output.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let sampleTag = tag;
    // if (tag === 0xfffe && rest >= 24n) {
    //   const extended = readExact(input, 24);
    //   rest -= 24n;
    //   sampleTag = le16(extended, 8);
    // }
    // ```
    let sample_tag = if tag == 0xfffe && rest >= 24 {
        // What:
        //     `let mut extended = [0; 24]` holds the extensible format fields
        //     that follow the base sixteen bytes of WAVE_FORMAT_EXTENSIBLE.
        // Why:
        //     The sub-format GUID sits inside these twenty-four bytes at offset eight.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const extended = new Uint8Array(24);
        // ```
        let mut extended = [0; 24];
        // What:
        //     `input.read_exact(&mut extended)?` reads the extension or propagates a short-read error.
        // Why:
        //     The real format code cannot be read without the whole extension header.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // readExact(input, extended);
        // ```
        input.read_exact(&mut extended)?;
        // What:
        //     `rest -= extended.len() as u64` removes the extension's twenty-four bytes
        //     from the remaining format-chunk length that must still be discarded.
        // Why:
        //     The next WAVE chunk header starts after the full declared `fmt ` chunk.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // rest -= BigInt(extended.length);
        // ```
        rest -= extended.len() as u64;
        // What:
        //     `u16::from_le_bytes([extended[8], extended[9]])` reads the little-endian format code
        //     from the first two bytes of the sub-format GUID.
        // Why:
        //     Those two bytes carry the underlying PCM or IEEE-float format tag.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // sampleTag = le16(extended, 8);
        // ```
        u16::from_le_bytes([extended[8], extended[9]])
    } else {
        // What:
        //     The `else` branch keeps the original format tag unchanged.
        // Why:
        //     A non-extensible chunk already carries its real format code in `tag`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // // sampleTag stays tag
        // ```
        tag
    };
    // What:
    //     The condition accepts only sample format 3 (IEEE float),
    //     a bit depth equal to `u8::BITS as u16 * size_of::<f32>() as u16` (32 bits),
    //     a non-zero channel count and a non-zero sample rate.
    //     `size_of::<f32>()` is the byte width of a 32-bit float,
    //     `u8::BITS` is eight bits per byte, and the `as` casts widen the constants for comparison with `depth`.
    // Why:
    //     FFmpeg is asked for `f32le`; anything else would make the reference compare a different format,
    //     and zero channels or rate would break block sizing and time conversion.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (sampleTag !== 3 || depth !== 8 * 4 || channels === 0 || rate === 0) {
    //   throw new Error("InvalidData: expected FFmpeg floating-point PCM");
    // }
    // ```
    if sample_tag != 3
        || depth != u8::BITS as u16 * size_of::<f32>() as u16
        || channels == 0
        || rate == 0
    {
        // What:
        //     `io::Error::new(ErrorKind::InvalidData, "expected FFmpeg floating-point PCM")`
        //     constructs the refusal error.
        // Why:
        //     Only uncompressed 32-bit floating-point PCM is the reference output this test can read.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // throw Object.assign(new Error("expected FFmpeg floating-point PCM"), { kind: "InvalidData" });
        // ```
        return Err(io::Error::new(
            ErrorKind::InvalidData,
            "expected FFmpeg floating-point PCM",
        ));
    }
    // What:
    //     `discard(input, rest + u64::from(size & 1))?` skips the leftover format bytes
    //     plus one padding byte when `size` is odd (`size & 1`).
    // Why:
    //     RIFF chunks are padded to an even byte boundary,
    //     so the next chunk header starts after both the declared bytes and that pad.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // discard(input, rest + BigInt(size & 1));
    // ```
    discard(input, rest + u64::from(size & 1))?;
    // What:
    //     `Ok(AudioSpec { rate, channels, duration_secs: 0.0 })` wraps the parsed format as success,
    //     with zero duration because a pipe does not declare its total sample count.
    // Why:
    //     The caller needs the format to size blocks and compare with the shared decoder,
    //     and the test does not compare duration for a streaming pipe.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { rate, channels, durationSecs: 0 };
    // ```
    return Ok(AudioSpec {
        rate,
        channels,
        duration_secs: 0.0,
    });
}

/// What:
///     The `impl Pipe` block holds opening the WAVE headers,
///     reporting the format,
///     and reading decoded sample blocks from the pipe.
/// Why:
///     Tests drive this reference reader through the same `spec` and `next_chunk` calls they use on the shared decoder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // methods on Pipe
/// ```
impl Pipe {
    /// What:
    ///     `open` reads the twelve-byte RIFF header and walks WAVE chunks until the `data` chunk,
    ///     keeping the `fmt ` layout it found and sizing a reusable block buffer.
    ///     `riff` is the twelve-byte RIFF header,
    ///     `found` is the optional `AudioSpec` from `fmt `,
    ///     and `header` is each chunk's eight-byte tag-and-size pair.
    /// Why:
    ///     The format chunk must be read before accepting any audio,
    ///     and unknown chunks are skipped by their declared size so FFmpeg may add metadata before `data`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static open(data: ChildStdout): Pipe {
    ///   const riff = readExact(data, 12);
    ///   if (ascii(riff.slice(0, 4)) !== "RIFF" || ascii(riff.slice(8)) !== "WAVE") throw ...;
    ///   let found: AudioSpec | undefined;
    ///   while (true) {
    ///     const header = readExact(data, 8);
    ///     const size = le32(header, 4);
    ///     ...
    ///   }
    /// }
    /// ```
    pub(super) fn open(mut data: ChildStdout) -> io::Result<Self> {
        // What:
        //     `let mut riff = [0; 12]` is the fixed twelve-byte RIFF header buffer,
        //     `data.read_exact(&mut riff)?` fills it or returns a read error,
        //     and `&riff[..4] != b"RIFF" || &riff[8..] != b"WAVE"` checks the two four-byte markers.
        //     `b"RIFF"` is a byte-string literal, and the slices borrow the markers for comparison.
        // Why:
        //     A RIFF WAVE header starts with `RIFF`, stores its size in bytes 4..8,
        //     and ends with `WAVE` in bytes 8..12; a different marker means the reference output is not WAVE.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const riff = readExact(data, 12);
        // if (ascii(riff.slice(0, 4)) !== "RIFF" || ascii(riff.slice(8)) !== "WAVE") throw ...;
        // ```
        let mut riff = [0; 12];
        data.read_exact(&mut riff)?;
        if &riff[..4] != b"RIFF" || &riff[8..] != b"WAVE" {
            // What:
            //     `io::Error::new(ErrorKind::InvalidData, "reference output is not RIFF WAVE")`
            //     builds and returns the format-refusal error.
            // Why:
            //     The reference reader understands only RIFF WAVE output.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // throw Object.assign(new Error("reference output is not RIFF WAVE"), { kind: "InvalidData" });
            // ```
            return Err(io::Error::new(
                ErrorKind::InvalidData,
                "reference output is not RIFF WAVE",
            ));
        }
        // What:
        //     `let mut found = None` holds the `Option<AudioSpec>` until a `fmt ` chunk is read.
        //     `None` is the absent `Option` case, with `Some(spec)` as its sibling.
        // Why:
        //     A `data` chunk before any format chunk has no layout to read samples with.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let found: AudioSpec | undefined = undefined;
        // ```
        let mut found = None;
        loop {
            // What:
            //     `let mut header = [0; 8]` is the next chunk's four-byte tag and four-byte little-endian size,
            //     `data.read_exact(&mut header)?` fills it or propagates EOF,
            //     and `size` decodes bytes 4..8 with `try_into().expect("chunk size")`.
            // Why:
            //     WAVE files walk chunk headers until the `data` chunk that holds the samples.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const header = readExact(data, 8);
            // const size = le32(header, 4);
            // ```
            let mut header = [0; 8];
            data.read_exact(&mut header)?;
            let size = u32::from_le_bytes(header[4..].try_into().expect("chunk size"));
            // What:
            //     `match &header[..4]` classifies the four-byte chunk tag:
            //     `b"fmt "` parses the layout and stores it in `found`,
            //     `b"data"` requires `found` and builds the `Pipe`,
            //     and any other tag discards the chunk plus its odd-size padding.
            // Why:
            //     FFmpeg may emit chunks other than `fmt ` and `data`,
            //     and the sample reader can start only after both the format and the data header are known.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // switch (ascii(header.slice(0, 4))) {
            //   case "fmt ": found = layout(data, size); break;
            //   case "data": ...
            //   default: discard(data, size + (size & 1));
            // }
            // ```
            match &header[..4] {
                b"fmt " => found = Some(layout(&mut data, size)?),
                b"data" => {
                    // What:
                    //     `found.ok_or_else(|| ...)` unwraps the format spec or builds the "no reference WAVE format" error,
                    //     `?` returns that error if no `fmt ` chunk came first,
                    //     and `let spec = ...` owns the resulting `AudioSpec`.
                    // Why:
                    //     Sample bytes cannot be interpreted without the sample rate and channel count.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // const spec = found ?? throwError("no reference WAVE format");
                    // ```
                    let spec = found.ok_or_else(|| {
                        return io::Error::new(ErrorKind::InvalidData, "no reference WAVE format");
                    })?;
                    // What:
                    //     `let frames = 1_usize << (spec.rate / 10).max(1).ilog2()` computes a power-of-two frame count
                    //     near one tenth of a second: `spec.rate / 10` is tenth-second frames,
                    //     `.max(1)` keeps it positive, and `.ilog2()` gives its base-two exponent shifted into `1_usize`.
                    //     `bytes = frames * usize::from(spec.channels) * size_of::<f32>()` is the matching byte buffer length.
                    // Why:
                    //     The shared PCM reader uses a power-of-two block near a tenth of a second,
                    //     and matching its block boundary keeps the chunk shapes comparable in the test.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // const frames = 1 << Math.floor(Math.log2(Math.max(1, Math.trunc(spec.rate / 10))));
                    // const bytes = frames * spec.channels * 4;
                    // ```
                    let frames = 1_usize << (spec.rate / 10).max(1).ilog2();
                    let bytes = frames * usize::from(spec.channels) * size_of::<f32>();
                    // What:
                    //     `Ok(Self { data, spec, storage: vec![0; bytes] })` constructs the reader with
                    //     the pipe, the format spec and a zero-filled byte buffer of the computed size.
                    // Why:
                    //     Returning here ends the header walk at the `data` chunk,
                    //     with the pipe positioned at the first sample byte.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // return new Pipe(data, spec, new Uint8Array(bytes));
                    // ```
                    return Ok(Self {
                        data,
                        spec,
                        storage: vec![0; bytes],
                    });
                }
                // What:
                //     `_` matches any other chunk tag, and `discard(&mut data, u64::from(size) + u64::from(size & 1))?`
                //     skips the chunk's bytes plus its odd-size padding byte and propagates a short-read error.
                // Why:
                //     Unknown WAVE chunks are metadata or padding; their declared extents place the next header.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // default: discard(data, size + (size & 1));
                // ```
                _ => discard(&mut data, u64::from(size) + u64::from(size & 1))?,
            }
        }
    }

    /// What:
    ///     `spec` returns a copy of this pipe's `AudioSpec`.
    ///     `&self` borrows the pipe read-only,
    ///     and `AudioSpec` derives `Copy` so the returned value is a copy.
    /// Why:
    ///     The tests ask the reference reader for its sample rate and channels exactly as they ask the shared decoder.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// spec(): AudioSpec { return this.spec; }
    /// ```
    pub(super) fn spec(&self) -> AudioSpec {
        // Copy the stored format spec to the caller.
        return self.spec;
    }

    /// What:
    ///     `next_chunk` reads sample bytes until the storage block is full or the pipe closes,
    ///     rejects a final count that is not a whole frame,
    ///     and converts every four little-endian bytes into one `f32`.
    ///     `count` is the number of bytes read so far,
    ///     and the returned `Vec<f32>` is empty at EOF.
    /// Why:
    ///     The pipe has no declared data length,
    ///     so only a zero-byte read marks the end;
    ///     a partial frame at that end is corrupt output and must fail rather than produce a short sample list.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// nextChunk(): number[] {
    ///   let count = 0;
    ///   while (count < this.storage.length) {
    ///     const n = this.data.read(this.storage.subarray(count));
    ///     if (n === 0) break;
    ///     count += n;
    ///   }
    ///   if (count % (this.spec.channels * 4) !== 0) throw ...;
    ///   const words = new Uint8Array(this.storage.subarray(0, count));
    ///   return Array.from(chunksOf(words, 4), w => float32LE(w));
    /// }
    /// ```
    pub(super) fn next_chunk(&mut self) -> io::Result<Vec<f32>> {
        // What:
        //     `let mut count = 0` counts how many bytes of `storage` have been filled so far.
        //     The `while count < self.storage.len()` loop fills the rest of the block unless the pipe ends.
        // Why:
        //     One chunk should contain a full block from the pipe, while a shorter final block is still delivered at EOF.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let count = 0;
        // while (count < this.storage.length) { ... }
        // ```
        let mut count = 0;
        while count < self.storage.len() {
            // What:
            //     `self.data.read(&mut self.storage[count..])` lends the unfilled tail of the storage buffer to the pipe;
            //     `match` handles `Ok(0)` (EOF), `Ok(size)` (bytes added to `count`),
            //     `Err(error) if Interrupted` (retry the read), and any other `Err` (return it immediately).
            //     `continue` re-enters the loop after an interrupted read.
            // Why:
            //     A blocking pipe read can be interrupted by a signal without ending the stream,
            //     and the standard `Read::read_exact` contract retries those interruptions.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // try {
            //   const n = await read(this.data, this.storage.subarray(count));
            //   if (n === 0) break;
            //   count += n;
            // } catch (e) { if (e.kind === "Interrupted") continue; throw e; }
            // ```
            match self.data.read(&mut self.storage[count..]) {
                Ok(0) => break,
                Ok(size) => count += size,
                Err(error) if error.kind() == ErrorKind::Interrupted => continue,
                Err(error) => return Err(error),
            }
        }
        // What:
        //     `count.is_multiple_of(usize::from(self.spec.channels) * size_of::<f32>())` checks that
        //     the bytes read form whole interleaved frames, since each frame has one `f32` per channel.
        //     When false, `!` enters the block and returns an `UnexpectedEof` error with "partial reference PCM frame".
        // Why:
        //     A short trailing partial frame would desynchronise every following sample's channel and time.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (count % (this.spec.channels * 4) !== 0) throw ...;
        // ```
        if !count.is_multiple_of(usize::from(self.spec.channels) * size_of::<f32>()) {
            return Err(io::Error::new(
                ErrorKind::UnexpectedEof,
                "partial reference PCM frame",
            ));
        }
        // What:
        //     `self.storage[..count].as_chunks::<4>()` splits the filled bytes into four-byte arrays;
        //     `.0` is the tuple's first part, the full `[u8; 4]` chunks, ignoring any remainder.
        //     `.iter().map(|&word| return f32::from_le_bytes(word)).collect()` turns each little-endian four-byte array
        //     into an `f32` and collects them into a new `Vec<f32>`.
        //     `|&word|` destructures the borrowed four-byte array by copy; `collect()` infers the return vector type.
        // Why:
        //     FFmpeg writes `pcm_f32le`, so each group of four bytes is one little-endian floating-point sample.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const chunks = chunkBytes(this.storage.subarray(0, count), 4);
        // return chunks.map((w) => new DataView(w.buffer).getFloat32(0, true));
        // ```
        return Ok(self.storage[..count]
            .as_chunks::<4>()
            .0
            .iter()
            .map(|&word| return f32::from_le_bytes(word))
            .collect());
    }
}

//! Sidecar test for the previous player's HE-AAC packet trimming.
//! It patches a real fixture's media time base so ticks and output frames differ,
//! and checks that the listener still hears the intended audible samples.

/// What:
///     `super` is the parent `previous_player` module.
///     It supplies `decode`,
///     the old-player control that probes,
///     decodes and trims the fixture.
/// Why:
///     The sidecar reaches the private control without making it public to the package.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { decode } from "./previous_player.ts";
/// ```
use super::decode;

/// One stereo interleaved frame holds this many samples.
/// The chosen `tone.he-aac.m4a` fixture is stereo,
/// as its AudioSpecificConfig reports.
const STEREO_CHANNELS: usize = 2;
/// One packet's sample run is divided by this to choose a trim inside that packet.
const TRIM_FRACTION: u32 = 4;
/// Byte offset of a version-0 `mdhd` or `mvhd` timescale from the box's size field.
const V0_TIMESCALE_OFFSET: usize = 20;
/// Byte offset of a version-0 `mdhd` duration from the box's size field.
const MDHD_DURATION_OFFSET: usize = 24;
/// Byte offset of a version-0 `stts` entry count from the box's size field.
const STTS_ENTRY_COUNT_OFFSET: usize = 12;
/// Byte offset of the first `stts` sample delta from the box's size field.
const STTS_FIRST_DELTA_OFFSET: usize = 20;
/// Byte offset of a version-0 `elst` segment duration from the box's size field.
const ELST_DURATION_OFFSET: usize = 16;

/// What:
///     The real HE-AAC fixture whose media time base this test rewrites in memory.
/// Why:
///     A small metadata patch lets the test keep the real encoded audio while making one track tick half a frame.
const FIXTURE: &[u8] = include_bytes!("../../../music-player/desktop-app/fixture/tone.he-aac.m4a");

/// What:
///     `box_start` finds the byte offset of an MP4 box's size field by its four-byte type name.
///     `bytes` borrows the container and `kind` borrows the four type bytes to match.
/// Why:
///     Patching the fixture needs the exact start of the media header and timing tables,
///     and the fixture's boxes are fixed and unique.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function boxStart(bytes: Uint8Array, kind: string): number {
///   const at = bytes.findIndex((_, i) => bytes.slice(i, i + 4).join("") === kind);
///   if (at < 0) throw new Error("box type");
///   return at - 4;
/// }
/// ```
fn box_start(
    bytes: &[u8],
    kind: &[u8; 4],
) -> usize {
    // What:
    //     `bytes.windows(4)` walks every four-byte window in order;
    //     `.position(|window| return window == kind)` returns the first matching index as an `Option`,
    //     and `.expect("box type")` stops the test if the fixture lacks that box.
    //     Subtracting the four-byte size prefix gives the box start offset.
    // Why:
    //     The metadata fields are written relative to the box start, not its type name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return bytes.windows(4).position((w) => w.equals(kind)) - 4;
    // ```
    return bytes
        .windows(4)
        .position(|window| return window == kind)
        .expect("box type")
        - 4;
}

/// What:
///     `read_u32` reads one big-endian unsigned 32-bit integer at byte offset `at`.
/// Why:
///     MP4 box fields store timescales,
///     durations and sample deltas in big-endian order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readU32(bytes: Uint8Array, at: number): number {
///   return new DataView(bytes.buffer).getUint32(at, false);
/// }
/// ```
fn read_u32(
    bytes: &[u8],
    at: usize,
) -> u32 {
    // Take the four bytes at `at` as a fixed-size array, then decode them big-endian.
    return u32::from_be_bytes(bytes[at..at + 4].try_into().expect("four bytes"));
}

/// What:
///     `write_u32` writes one big-endian unsigned 32-bit integer at byte offset `at`.
/// Why:
///     The test rewrites timing fields in its in-memory fixture copy.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeU32(bytes: Uint8Array, at: number, value: number): void {
///   new DataView(bytes.buffer).setUint32(at, value, false);
/// }
/// ```
fn write_u32(
    bytes: &mut [u8],
    at: usize,
    value: u32,
) {
    // Borrow the four-byte destination mutably and copy the big-endian bytes into it.
    bytes[at..at + 4].copy_from_slice(&value.to_be_bytes());
}

/// What:
///     `he_aac_packet_trims_follow_track_ticks` decodes the real HE-AAC fixture twice,
///     once unchanged and once with its media timescale and sample deltas doubled
///     and its edit list shortened by a quarter packet.
///     The audible prefix and shortened length must match the unmodified playback.
/// Why:
///     The old player converted packet trim ticks to output frames through the track time base;
///     treating ticks as frames would trim twice as much from the end and let a listener lose sound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test("he aac packet trims follow track ticks", () => {
///   const patched = doubleMediaTimescale(FIXTURE, trimFrames);
///   expect(decode(patched, false)).toEqual(decode(FIXTURE, false).slice(0, expectedLength));
/// });
/// ```
#[test]
fn he_aac_packet_trims_follow_track_ticks() {
    // What:
    //     `FIXTURE.to_vec()` copies the static fixture bytes into an owned mutable list
    //     that this test may patch without changing the compiled fixture.
    // Why:
    //     The test needs a disposable container whose timing metadata differs from the original.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const patched = Uint8Array.from(FIXTURE);
    // ```
    let mut patched = FIXTURE.to_vec();
    // Find the four timing boxes this test reads and rewrites.
    let mvhd = box_start(&patched, b"mvhd");
    let mdhd = box_start(&patched, b"mdhd");
    let stts = box_start(&patched, b"stts");
    let elst = box_start(&patched, b"elst");
    // Read the movie and media timescales and require the fixture's known reciprocal relation.
    let movie_timescale = read_u32(&patched, mvhd + V0_TIMESCALE_OFFSET);
    let media_timescale = read_u32(&patched, mdhd + V0_TIMESCALE_OFFSET);
    assert_eq!(
        movie_timescale, media_timescale,
        "fixture movie and media timescales"
    );
    // Read the media duration, the single sample-to-time run, and the edit duration.
    let media_duration = read_u32(&patched, mdhd + MDHD_DURATION_OFFSET);
    assert_eq!(
        read_u32(&patched, stts + STTS_ENTRY_COUNT_OFFSET),
        1,
        "fixture stts entry count"
    );
    let sample_delta = read_u32(&patched, stts + STTS_FIRST_DELTA_OFFSET);
    let edit_duration = read_u32(&patched, elst + ELST_DURATION_OFFSET);
    // Shorten the edit by one fraction of a sample run, in media ticks (equal to output frames here).
    let trim_frames = sample_delta / TRIM_FRACTION;
    // What:
    //     The four `write_u32` calls double the media timescale and packet durations while keeping
    //     the same elapsed time, then shorten the edit-list duration by `trim_frames`.
    //     `media_timescale * 2`, `media_duration * 2` and `sample_delta * 2` keep timestamps in seconds identical;
    //     `edit_duration - trim_frames` makes the last packet's end trim nonzero in media ticks.
    // Why:
    //     Now one media tick is half an output frame, so converting ticks to frames must divide by two.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // writeU32(patched, mdhd + 20, mediaTimescale * 2);
    // writeU32(patched, mdhd + 24, mediaDuration * 2);
    // writeU32(patched, stts + 20, sampleDelta * 2);
    // writeU32(patched, elst + 16, editDuration - trimFrames);
    // ```
    write_u32(
        &mut patched,
        mdhd + V0_TIMESCALE_OFFSET,
        media_timescale * 2,
    );
    write_u32(
        &mut patched,
        mdhd + MDHD_DURATION_OFFSET,
        media_duration * 2,
    );
    write_u32(
        &mut patched,
        stts + STTS_FIRST_DELTA_OFFSET,
        sample_delta * 2,
    );
    write_u32(
        &mut patched,
        elst + ELST_DURATION_OFFSET,
        edit_duration - trim_frames,
    );
    // Decode the original and patched fixture through the previous player.
    let original = decode(FIXTURE, false);
    let shortened = decode(&patched, false);
    // What:
    //     `trim_frames as usize * STEREO_CHANNELS` converts the audible trim to interleaved samples,
    //     and `original.len() - ...` gives the expected shortened output length.
    // Why:
    //     The patched edit list must remove exactly that many frames from the end, no more.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const expectedLength = original.length - trimFrames * STEREO_CHANNELS;
    // ```
    let trim_samples = trim_frames as usize * STEREO_CHANNELS;
    let expected_length = original.len() - trim_samples;
    // What:
    //     `assert_eq!(shortened.len(), expected_length, ...)` checks no extra sound was trimmed,
    //     and `assert_eq!(shortened.as_slice(), &original[..expected_length], ...)` checks every kept sample matches.
    // Why:
    //     A listener must hear the same audio up to the intended shorter end.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(shortened.length).toBe(expectedLength);
    // expect(shortened).toEqual(original.slice(0, expectedLength));
    // ```
    assert_eq!(
        shortened.len(),
        expected_length,
        "HE-AAC trim must use track ticks converted to output frames"
    );
    assert_eq!(
        shortened.as_slice(),
        &original[..expected_length],
        "HE-AAC audible samples before the trimmed tail"
    );
}

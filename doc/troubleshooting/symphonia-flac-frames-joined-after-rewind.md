# Symphonia 0.6.1 ends FLAC early on rewind or with a trailing APEv2 tag

## Symptom

After a FLAC file plays to the end,
seeking back to sample zero succeeds but the reader can deliver all remaining audio in one packet.
On the next read it returns `IoError(Kind(UnexpectedEof))`.
Music Player's desktop test reported `Decode(IoError(Kind(UnexpectedEof)))`.
Android's decoder selection test caught the same packet taking the fallback path on `tone-cover.flac`.

## Root cause

In the player's pinned fork,
[`symphonia-bundle-flac/src/demuxer.rs:342-358`][seek] moves the reader before asking the parser to find a frame.

```rust
// symphonia-bundle-flac/src/demuxer.rs:342,358
self.reader.seek(SeekFrom::Start(start_byte_offset))?;
let sync = match self.parser.resync(&mut self.reader) {
```

If the search starts exactly on a valid header,
[`symphonia-bundle-flac/src/parser.rs:558-563`][reset] leaves the previous packet's state intact.

```rust
// symphonia-bundle-flac/src/parser.rs:558,561-563
reader.seek_buffered(frame_pos);
if init_pos != reader.pos() {
    self.soft_reset();
}
```

The boundary check at [`parser.rs:376-380`][last] and [`parser.rs:640-658`][sequence]
compares the next frame number with the stale one.
For a fixed stream ending on frame three,
the following candidates one through three all fail after rewinding.

```rust
// symphonia-bundle-flac/src/parser.rs:377,654
let last_header = self.builder.last_header();
BlockSequence::ByFrame(frame) => is_fixed && (u64::from(frame) > last_seq || frame == 0),
```

At [`parser.rs:469-481`][end] the apparent end of the joined packet comes from its first frame's header.
It falls short of the declared duration.

```rust
// symphonia-bundle-flac/src/parser.rs:476,478
let num_frames = sync.ts + u64::from(sync.dur);
if num_frames < num_total_frames {
```

## Verification

On 2026-12-31 Codex tested `Aquaticat/Symphonia` revision `bf59f2eeb47fe2271f881ff28a7eb8f1fa32bcc1`.
Use a standalone Rust test crate with the player's pinned `symphonia` dependency and the `flac` feature.
Set `PLAYER_FIXTURES` to the absolute path of [the recordings](../../package/music-player/desktop-app/fixture).
Run `cargo nextest run --offline --test rewind --success-output immediate` with that revision cached.
The test prints the initial read and the replay for each recording.

```rust
// tests/rewind.rs
use symphonia::core::formats::{FormatReader, SeekMode, SeekTo, TrackType, probe::Hint};
use symphonia::core::io::MediaSourceStream;
use symphonia::core::units::Timestamp;

fn drain(reader: &mut dyn FormatReader) {
    let mut lengths = Vec::new();
    loop {
        match reader.next_packet() {
            Ok(Some(packet)) => lengths.push(packet.data.len()),
            result => {
                println!("{} packets, first {:?}, {result:?}", lengths.len(), lengths.first());
                return;
            }
        }
    }
}

#[test]
fn rewind() {
    let folder = std::path::PathBuf::from(std::env::var_os("PLAYER_FIXTURES").expect("fixture directory"));
    for name in ["tone", "tone-cover", "invented-flac-768khz", "seek", "loud-32-bit-mid-side"] {
        println!("{name}");
        let file = std::fs::File::open(folder.join(format!("{name}.flac"))).expect("fixture");
        let media = MediaSourceStream::new(Box::new(file), Default::default());
        let mut reader = symphonia::default::get_probe()
            .probe(&Hint::default(), media, Default::default(), Default::default()).expect("probe");
        let track_id = reader.default_track(TrackType::Audio).expect("track").id;
        drain(reader.as_mut());
        reader.seek(SeekMode::Accurate, SeekTo::Timestamp { ts: Timestamp::new(0), track_id }).expect("seek");
        drain(reader.as_mut());
    }
}
```

- `tone.flac` and `tone-cover.flac` went from four packets to one,
  with the first packet growing from 1282 to 4092 bytes.
  Both replays ended in `Err(IoError(Kind(UnexpectedEof)))`.
- `invented-flac-768khz.flac` went from 38 packets to one,
  from 368 to 12539 bytes,
  with the same error.
- `seek.flac` returned 26 packets both times and `loud-32-bit-mid-side.flac` returned three both times.
  Both replays ended in `Ok(None)`.

## Verified workaround

The player fix landed in `0ed7f30d3da` (shared decoder),
`e8b08dcdade` (Android) and `5642f492de5` (desktop).
[The shared decoder](../../package/audio-decode/core-rust/src/flac.rs) counts the bits consumed
and checks the frame checksum at that boundary.

```rust
// package/audio-decode/core-rust/src/flac.rs:348-349
let frame_bytes = packet.len() - bits.unread_bytes();
if header::crc16(&packet[..frame_bytes]) != 0 {
```

[The packet reader](../../package/audio-decode/core-rust/src/flac_joined.rs)
retains the compressed packet and advances one verified block per read.
It keeps those bytes until the next packet,
a new reader seek or the source's release.
The reader accepts an apparent early end only after contiguous frames cover a known length from sample zero.
Partial or uncounted streams cannot use this exception.

```rust
// package/audio-decode/core-rust/src/flac_joined.rs:188-191
return pending.start == 0
    && pending.stream.total != 0
    && pending.next == pending.stream.total
    && pending.offset == pending.bytes.len();
```

Run `pants --no-pantsd export-codegen //package/audio-decode/core-rust:test`.
The joined-frame replay matched each separately decoded block.
Truncation,
a changed checksum and a gap failed the completeness check.
Both apps' route tests passed after the repair.
The desktop test compared the entire replay with the first pass for every recording listed here.

## What does not work

Retrying the combined bytes through the original decoder still left the reader reporting an early end.
Ignoring that error alone would leave subsequent frames in the same packet unplayed.

## Upstream filing decision

Nothing to add to [issue 564][issue] or [pull request 640][pull].
On 2026-12-31 `gh search issues --repo pdeljanov/Symphonia "flac seek"` found the open report.
`gh pr list --repo pdeljanov/Symphonia --state all --search '564 in:body'` found the open fix.
No Symphonia exemption appeared in `.out-of-scope/`.

- The reader reproduced the failure without any player decoding.
- The existing pull request changes the parser reset and adds a regression test.
- Seeking is an exposed reader operation and the reproduction uses it directly.
- [The project's communication rule][policy] excludes AI-written reports except for translation.
- The open fix shows work in progress.
  Its acceptance is undecided.
- The player tests verify the local workaround.
  The contributor already reported testing the upstream patch.

The report already contains the reproduction and the proposed change.
No additional draft or external message was needed.

## APEv2 after the audio, 2026-12-31T10:51:12-05:00

Codex also reproduced a different early end on the first pass through `tone.flac`.
The owner has not reviewed this revision.
The player now reads native FLAC itself.
The previous reader remains a test control.

### Symptom and cause

With a paired APEv2 header and footer appended,
the pinned reader delivered 13,824 of the declared 14,400 stereo frames,
then returned `IoError(Kind(UnexpectedEof))`.
No rewind was involved.
The original file and the copy ending with ID3v1 both produced all 14,400 frames.

The final-fragment branch at [`symphonia-bundle-flac/src/parser.rs:433 to 438`][tag-strip]
shortens the fragment for a terminal ID3v1 signature.
The APEv2 bytes remained attached to the final frame.

```rust
// symphonia-bundle-flac/src/parser.rs:434-436
if !found_next && buf.len() > 128 && &buf[buf.len() - 128..buf.len() - 125] == b"TAG" {
    buf.truncate(buf.len() - 128);
}
```

[`symphonia-bundle-flac/src/parser.rs:110 to 122`][crc]
uses the last two bytes as the CRC footer.
The appended record changes that boundary.

```rust
// symphonia-bundle-flac/src/parser.rs:113,115,119
let (top, bottom) = data.split_at(total_len - 2);
let footer = FragmentFooter::new(bottom);
let crc_match = footer.crc == crc16.crc();
```

[`symphonia-bundle-flac/src/parser.rs:229 to 277`][packet]
holds an unmatched fragment for a possible later merge.
At physical EOF the last accepted frame still ends at 13,824.

```rust
// symphonia-bundle-flac/src/parser.rs:261-266
else {
    // A range of fragments has not been found that forms a packet.
    self.push_fragment(frag);

    return None;
}
```

[`symphonia-bundle-flac/src/parser.rs:469 to 484`][early]
returns the read error when the accepted packets fall short.

```rust
// symphonia-bundle-flac/src/parser.rs:476,478,483
let num_frames = sync.ts + u64::from(sync.dur);
if num_frames < num_total_frames {
    return Err(Error::IoError(err));
}
```

### Verification and workaround

Add this test to the `tests/rewind.rs` harness and run the same nextest command.

```rust
// tests/rewind.rs
#[test]
fn end_tags() {
    let dir = std::path::PathBuf::from(std::env::var_os("PLAYER_FIXTURES").unwrap());
    let plain = std::fs::read(dir.join("tone.flac")).unwrap();
    let mut id3 = vec![0; 128];
    id3[..3].copy_from_slice(b"TAG");
    let mut ape = Vec::new();
    for flags in [0xa000_0000_u32, 0x8000_0000] {
        ape.extend_from_slice(b"APETAGEX");
        for field in [2000_u32, 32, 0, flags, 0, 0] {
            ape.extend_from_slice(&field.to_le_bytes());
        }
    }
    for trailer in [Vec::new(), id3, ape] {
        let data = [plain.as_slice(), &trailer].concat();
        let media = MediaSourceStream::new(Box::new(std::io::Cursor::new(data)), Default::default());
        let mut reader = symphonia::default::get_probe()
            .probe(&Hint::default(), media, Default::default(), Default::default()).unwrap();
        drain(reader.as_mut());
    }
}
```

The control produced four packets for clean and ID3v1 inputs,
then three followed by `Err(IoError(Kind(UnexpectedEof)))` for APEv2.
The [boundary control](../../package/audio-decode/core-rust/src/prefix_tag_tests.rs) at `141a45ba63e`
compares both complete and held playback against the source WAV,
including the 576-frame final packet.
Run `pants --no-pantsd export-codegen //package/audio-decode/core-rust:test`.
Suppressing the read error in the old reader did not recover those samples.
The workaround requires a correct stream boundary.
A raw concatenation of complete FLAC files does not form a continuous timestamp sequence.
The first stream's declared length remains authoritative.

### Upstream filing decision for appended tags

Nothing to add to [pull request 533][tag-pr].
`gh pr list --repo pdeljanov/Symphonia --state all --search id3v1` found the existing report and fix.

- The reader reproduced the failure without player decoding.
- The contributor already supplied a patch for trailer recognition.
- ID3v1 has explicit support in the pinned parser.
  The proposed change also covers APEv2.
- [The project's communication rule][policy] excludes AI-generated submissions except translations.
- The pull request was open when checked.
  `gh release list --repo pdeljanov/Symphonia --limit 4` showed `v0.6.1` as latest.
- Codex tested the native player path.
  The contributor supplied tests for the proposed fix.

[tag-strip]: https://github.com/Aquaticat/Symphonia/blob/bf59f2eeb47fe2271f881ff28a7eb8f1fa32bcc1/symphonia-bundle-flac/src/parser.rs#L433-L438
[crc]: https://github.com/Aquaticat/Symphonia/blob/bf59f2eeb47fe2271f881ff28a7eb8f1fa32bcc1/symphonia-bundle-flac/src/parser.rs#L110-L122
[packet]: https://github.com/Aquaticat/Symphonia/blob/bf59f2eeb47fe2271f881ff28a7eb8f1fa32bcc1/symphonia-bundle-flac/src/parser.rs#L229-L277
[early]: https://github.com/Aquaticat/Symphonia/blob/bf59f2eeb47fe2271f881ff28a7eb8f1fa32bcc1/symphonia-bundle-flac/src/parser.rs#L469-L484
[tag-pr]: https://github.com/pdeljanov/Symphonia/pull/533

[seek]: https://github.com/Aquaticat/Symphonia/blob/bf59f2eeb47fe2271f881ff28a7eb8f1fa32bcc1/symphonia-bundle-flac/src/demuxer.rs#L342-L358
[reset]: https://github.com/Aquaticat/Symphonia/blob/bf59f2eeb47fe2271f881ff28a7eb8f1fa32bcc1/symphonia-bundle-flac/src/parser.rs#L558-L563
[last]: https://github.com/Aquaticat/Symphonia/blob/bf59f2eeb47fe2271f881ff28a7eb8f1fa32bcc1/symphonia-bundle-flac/src/parser.rs#L376-L380
[sequence]: https://github.com/Aquaticat/Symphonia/blob/bf59f2eeb47fe2271f881ff28a7eb8f1fa32bcc1/symphonia-bundle-flac/src/parser.rs#L640-L658
[end]: https://github.com/Aquaticat/Symphonia/blob/bf59f2eeb47fe2271f881ff28a7eb8f1fa32bcc1/symphonia-bundle-flac/src/parser.rs#L469-L481
[issue]: https://github.com/pdeljanov/Symphonia/issues/564
[pull]: https://github.com/pdeljanov/Symphonia/pull/640
[policy]: https://github.com/pdeljanov/Symphonia/blob/a0fded45fa47152393f544ce1a65fa56c9b3a46a/CONTRIBUTING.md?plain=1#L74

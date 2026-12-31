# Audio decoding for Music Player

Both players use this Rust library to turn file bytes into interleaved floating-point samples.
Playback and peak measurement use the same sample data.
This crate forbids unsafe Rust.
It calls safe APIs in `opus1`,
[the adapted MP3 decoder](src/vendor/rusty-mp3-decoder/README.md),
`rusty_vorbis` and the [adapted AAC decoder](src/vendor/rusty-aac-decoder/README.md).
Those dependencies contain internal unsafe code for initialization or CPU-specific vector instructions.
[The migration decision](../../music-player/design/decisions.md) sets the scope.

## Embed in a Rust process

Link `monochromatic-audio-decode` as a library.
The calling process supplies a byte source implementing `Read + Seek`.
Use [`source::prepare`](src/source.rs) to provide bounded rewind support over a forward-only stream.
Call [`Opened::open`](src/playback.rs) for any supported codec and container.

A ready track exposes sample rate,
channel count,
duration,
`next_chunk` and `seek_seconds`.
Each chunk contains interleaved `f32` samples.
An empty chunk marks the end.
An unsupported file returns its input to the caller as `Opened::Other`.
The host owns scheduling and sound output.
Opening a file,
seeking and decoding require no child process,
service or installed media program.
[The embedding check](../core-rust.bench/README.md) records the observed process behavior.

For example,
a host can consume a complete file one block at a time.

```rust monochromatic-lint-skip-rustdoc
// examples of the public API in src/playback.rs
use monochromatic_audio_decode::playback::{Access, Opened};
use std::io::{self, Read, Seek};

fn play(
    source: impl Read + Seek,
    mut send: impl FnMut(u32, u16, &[f32]),
) -> io::Result<()> {
    let Opened::Ready(mut track) = Opened::open(source, Access::Complete)? else {
        return Err(io::Error::other("No supported audio track"));
    };
    loop {
        let samples = track.next_chunk()?;
        if samples.is_empty() {
            return Ok(());
        }
        send(track.rate(), track.channels(), &samples);
    }
}
```

Use `Access::Held` for a growing or partially available source.
A short read may mean more bytes are needed.
The host controls retry and cancellation.
A non-seekable handle passed through `source::prepare` can only revisit its bounded replay window.

## What the players use

- [Opus](src/opus.rs) takes a packet from the container reader and returns unclipped samples.
  Configure the output as mono or stereo once per track.
  The decoder keeps the output layout when the encoder changes how a packet codes its channels.
  Its clock is 48 kHz.
  Let it decode the initial delay before cutting inaudible frames.
  Reset its prediction history after changing the reader's position.
  Both apps apply the signed output gain before peak measurement and playback.
  The MP4 reader supplies big-endian gain bytes,
  while Ogg and Matroska use little-endian fields.
- [Raw AAC and MPEG Layers I and II](src/elementary.rs) follow packet headers after optional ID3 tags.
  For ADTS,
  File details samples up to 64 KiB of packet headers without creating an audio decoder.
  Playback starts with a smaller duration estimate and refines it when it reaches the end.
- [MP3](src/mp3.rs) reads Layer III frames and trims gapless delay and padding.
  A seek rebuilds the preceding compressed data and filter history before presenting samples.
  The ARM synthesis transform groups four sets of frequency coefficients.
  Its tests compare the result with the direct sum on identical samples.
  Run `pants --no-pantsd export-codegen //package/audio-decode/core-rust:test.mp3` for the imported tests.
- [Ogg Vorbis](src/ogg_vorbis.rs) handles page continuations and seeks with one predecessor packet.
- [Ogg FLAC](src/ogg_flac.rs) uses the native lossless decoder after checking the stream mapping.
- [Apple Lossless](src/alac.rs) reconstructs each packet from its own predictor state.
- [Core Audio Format](src/caf.rs) supports PCM,
  A-law,
  mu-law,
  IMA ADPCM,
  FLAC,
  ALAC and AAC.
  File details reads the description and frame count without building a seek index.
  A data chunk of unknown length requires a complete file for PCM and IMA playback.
- [AAC-LC, HE-AAC and HE-AAC v2](src/aac.rs) consume packet data and configuration from the container.
  The output clock includes spectral band replication.
  Parametric stereo can turn a mono core into two output channels.
  AAC-LC seeks restore the preceding transform.
  HE-AAC seeks use up to eleven preceding packets,
  covering the ten-packet header interval in both test files and one block of filter history.
  The decoder processes these packets without building discarded interleaved samples.
  For MP4,
  [per-stream state](src/aac_sbr_history.rs) restores the noise sequence at recently observed header positions.
  Encoders with other header intervals can take longer to regain the same high-frequency content.
- [AIFF and AIFF-C](src/aiff.rs) share PCM conversion and G.711 decoding with WAVE.
  The reader uses the file sample rate and skips any initial sound-data offset.
- [WAVE](src/wave.rs) supports integer and floating-point PCM,
  G.711 A-law and mu-law,
  Microsoft ADPCM and IMA ADPCM.
  The [block decoder](src/adpcm.rs) distinguishes actual three-bit IMA data from
  the player's mislabeled four-bit fixture by the declared frames per block.
  The [playback probe](src/wave_playback.rs) returns the original input for another reader
  when it cannot claim the file.
  It avoids a search through the end of a file still being loaded.
- [FLAC](src/flac.rs) checks the stream parameters,
  frame headers and checksums before handing back PCM.
  A frame count is per channel.
  The [residual reader](src/flac_prediction.rs) accepts older files where warm-up samples fill the first partition.
  Another partition must follow and the decoded frame must pass its checksum.
  The [Rice reader](src/flac_bits.rs) can unpack two residuals from a word when both fit.
  The [native file reader](src/flac_playback.rs) reads metadata and frames from the original handle.
  It uses seek points when available.
  The Matroska reader can also feed this decoder directly.
  When the FLAC probe cannot recognize a supported first frame,
  it rewinds the source and gives the caller its handle back.
  [Joined frames](src/flac_joined.rs) are split and checked one at a time after a rewind.
  The [reader fault](../../../doc/troubleshooting/symphonia-flac-frames-joined-after-rewind.md) explains the controls.

## Opening and seeking

The [shared probe](src/playback.rs) matches the signature at the current byte offset.
[The prefix reader](src/prefix.rs) walks zero padding,
ID3v2 and APEv2 records while retaining the length bytes before an MP4 file type.
The probe leaves a raw forward-only input untouched and restores an unclaimed source to its original offset.
A cancelled read returns to the player.
A partially available file opens without fetching its tail to estimate duration.

The [Ogg reader](src/ogg.rs) handles a single logical Opus stream.
It verifies page checksums and sequence numbers,
skips comments without buffering cover art,
and computes a sample range for each packet including the initial delay and last-page trims.
It preserves the starting position in a cropped stream.
[Strict packet inspection](src/ogg.rs) rejects page positions inconsistent with the packet lengths.
The [playback clock](src/ogg_opus_clock.rs) keeps consecutive intact packets when timestamps drift.
It trims the final page relative to the preceding reported position.
Seeking corrects one-frame rounding on the Opus grid and rejects larger offsets as restart points.
For an inconsistent recording the initial duration is an estimate until the last page plays.
A checksum failure,
a missing page or a backward position remains an error.
For [joined Ogg recordings](src/ogg_chain.rs),
the player exposes the first logical recording.
On complete files a detected join requires a sequential check of the remaining pages using bounded memory.
The reader validates checksums and stream boundaries without decoding the other recordings.
The [chain tests](src/ogg_chain_tests.rs) cover distinct and repeated stream serial numbers.
[Matroska block parsing](src/matroska_block.rs) separates packets sharing one block,
including Xiph,
fixed and EBML lacing.
The [Matroska and WebM reader](src/matroska.rs) selects the first supported audio track.
[Packet decoding](src/matroska_codec.rs) supports PCM,
ALAC,
MPEG audio,
AAC,
FLAC,
Vorbis and Opus.
The reader handles Opus timing,
including codec delay and final discard padding.
It requires the track definitions before the audio clusters.
It uses cues and cluster boundaries for seeking.
The [Vorbis clock](src/matroska_anchor.rs) accounts for a muxer that timestamps the silent first window.
It keeps both packets when their times coincide and restores sample spacing after a cluster jump.
Encryption,
codec-state changes and non-unit track scales remain outside this reader.
The [playback cursor](src/opus_playback.rs) decodes through pre-skip and retains the last packet for nearby seeks.
Longer jumps request up to 80 ms of decoder history.
For WebM and Matroska the bounded duration lookup can use a declared estimate until the end is known.
Unsupported layouts return the handle to the caller.

## MP4 playback

[The reader](src/mp4.rs) handles progressive MP4 and M4A files.
[Fragmented playback](src/mp4_fragments.rs) follows individual movie fragments and their packet clocks.
A held reader follows the declared offsets without asking for the file length.
If the movie header follows the audio,
the handle must be able to supply that header before playback can start.
It selects the first audio track and checks the decoder configuration,
local data reference and chunk boundaries.
Its [packet index](src/mp4_packet_locations.rs) uses 32-bit or 64-bit file offsets and supports changes
in packet count between chunks.
It skips the media data when looking for metadata and reuses the packet buffer during playback.
A failed read leaves the same packet pending.

The [shared probe](src/playback.rs) decodes AAC-LC,
HE-AAC,
ALAC,
Opus,
FLAC,
MPEG audio and supported QuickTime PCM layouts.
Encrypted tracks,
external references and unsupported edits are declined.
The [playback layer](src/mp4_playback.rs) limits retained playback tables to 16 MiB and a packet to 8 MiB.
Looping `tone-short-2.5.mp4` with FFmpeg stream copy gave a 6,142,392-byte movie header at one hour
and 12,284,068 bytes at two hours.
Artwork and padding can exceed the retained table size because the reader skips them.

### MP4 presentation clock

The [clock](src/mp4_clock.rs) takes the time-to-sample table,
an optional edit list and the movie,
media and output rates.
Its index stores one entry per run of equal packet lengths.
It converts absolute boundaries,
so a fractional frame in one packet does not accumulate drift across later packets.
The [edit reader](src/mp4_edits.rs) handles 32-bit and 64-bit entries,
leading empty edits,
an open end and a continuous unit-rate audio segment.
It checks iTunes gapless metadata against the entire track before using it.
The module rejects discontinuous edits.
The fragment reader uses its own packet index.

[The comparison](../core-rust.bench/src/mp4_clock_tests.rs) checks the new reader's codec configuration,
compressed bytes,
presentation positions and trims against the previous reader.
It compares packets in order and again after reverse seeks.

## AAC source and verification

The [local AAC decoder](src/vendor/rusty-aac-decoder/README.md) adapts `rusty_aac` 2.3.1.
It uses shared immutable transform windows and signed Huffman lookup tables.
The original decoder in the [benchmark lockfile](../core-rust.bench/Cargo.lock) supplies the unoptimized reference.
The previous HE implementation from `aac-decoder` 0.0.3 remains a test control.
Run `pants --no-pantsd export-codegen //package/audio-decode/core-rust:test.aac` for its tests.

## Verification

The [coverage audit](fixture-audit.md) records input support and explains all differing sample counts.
The [Matroska comparison](matroska-lengths.md) checks aligned samples,
start and end trims,
and packet lengths.

Run `pants --no-pantsd export-codegen //package/audio-decode/core-rust:test` for the library.
The [player fixture test](src/playback_fixture_tests.rs) compares every output sample through EOF between a complete
source and one without length queries.
It checks repeatable rewinds and rejects the picture-only and empty controls.
The [Opus comparison](src/opus_tests.rs) generates repeatable noise in the test process.
The test-only `opus` dependency supplies the encoder and the previous C decoder.
For each identical input packet the test checks frame count,
the final state of the entropy decoder and the difference at every floating-point sample.
The PCM check catches errors after entropy decoding,
including changes to channel order and scaling.
The [Ogg checks](src/ogg_fixture_tests.rs) independently verify the reader's timing against player fixtures.

The [release comparison](../core-rust.bench/README.md) measures opening and full playback against the old path.
Its controls use the same captured fixtures on a Ryzen desktop,
Apple M1 and Pixel 6.

## Decoder selection, 2026-12-31T06:02:40-05:00

The owner chose an attributed safe Rust implementation of the Opus standard with reference checks.
Codex compared `oxideav-opus` 0.1.4 and `opus-wave` 3.0.1 on Linux against the player's `libopus` 1.6.1.
The comparison used 1,280 packets covering SILK,
hybrid and CELT coding with mono and stereo output.
Both candidates returned every expected frame count.
For `oxideav-opus` all final entropy states matched and the largest absolute sample difference was 0.00001204.
For `opus-wave` the largest difference was 1.3708359.
The test could therefore distinguish equal lengths from equivalent sample data.
The full-scale sample value is 1.0.
The `opus-decoder` 0.1.1 float API converted through signed 16-bit integers,
so it could not preserve peaks above full scale.
This comparison covers synthetic input and the selected configurations.
It is neither a perceptual listening test nor an exhaustive conformance result.

## AAC selection, 2026-12-31T06:31:54-05:00

Codex tested `aac-decoder` 0.0.3 directly with its unsafe-code lint set to forbid,
without a Symphonia adapter.
The decoder is a Rust implementation of the AAC specifications.
FFmpeg 9.1 provided floating-point reference samples.
Every channel of every packet was compared.

- `tone.he-aac.m4a` gave 88,064 stereo frames at 44,100 Hz.
  The largest absolute sample difference was 0.00000106.
- `ticks.he-aac-v2.m4a` gave 106,496 stereo frames at 48,000 Hz.
  The largest absolute sample difference was 0.00003464.
  The test fixture was generated with GStreamer's `audiotestsrc` in ticks mode,
  48 buffers of 2,048 samples and volume 0.20.
  `fdkaacenc` encoded the stereo signal at 32,000 bits per second with profile `he-aac-v2`.
  `mp4mux` wrote the file.

The same HE-AAC v1 trial on `oxideav-aac` 0.2.1 reached the same maximum difference,
but required the framework crate and a separate float capture step.
`rusty_aac` 2.3.1 reached 0.00000385.
Its scalar build failed the unsafe-code check in `dsp.rs` and `encode.rs`.
The [HE-AAC tests](src/aac_tests.rs) check packet trimming and restart,
and the player suites check full-track playback,
seeking and peak measurement.
These results cover the fixtures and explicit profile signalling.

## Source and licence

The FFmpeg source reference is release `n9.1`.
Opus decoding uses `opus1` and the header and packet checks use `oxideav-opus`.
See [the notices](NOTICE.md) for the files,
licences and copyright holders.
The Rust port is distributed under the
[GNU Lesser General Public License version 3 or later](LICENSES/LGPL-3.0-or-later.txt)
with the [underlying GPL terms](LICENSES/GPL-3.0-or-later.txt).

## Player checks, 2026-12-31T06:52:27-05:00

Codex and the implementation agents checked the migration on Linux and an Android emulator.
The Rust decoder tests passed 72 cases.
On the FLAC comparisons,
all 184,860 floating-point samples across the five player FLAC fixtures matched FFmpeg exactly.
The WAVE checks compared every decoded sample of the ordinary player fixtures with the original signed PCM.
An additional signed 64-bit test file preserves its title and also exercises the File details fallback.
The clock comparisons used 214 Opus packets from the four playable Ogg fixtures.
The Matroska checks covered regular and 2.5 ms frames,
including an initial packet that is entirely encoder delay.

- The complete Linux desktop run passed all 2,681 enabled tests with 28 skipped by the suite.
  After metadata integration,
  68 targeted desktop checks passed,
  including File details,
  playback and the seek tests.
  The focused HE-AAC tests also passed after the seek history adjustment.
- The shared meter passed 332 tests with two opt-in benchmarks skipped.
  The metadata library passed 44 tests.
  Both app lockfiles include `oxideav-opus` and `aac-decoder` without the C Opus bindings.
- Android passed all 251 host-native tests.
  Both Android native targets built.
  The x86-64 emulator exercised the JNI decoder on Opus and FLAC paths and on Opus,
  FLAC and MP3 file descriptors.
  A second benchmark invocation put HE-AAC and HE-AAC v2 data in the same test paths,
  so that run also checked recognition by file contents.
  This does not establish physical-device audio quality or battery usage.
- The Linux release build passed the focused desktop UI scenario with a working `ffprobe` stand-in.
  The control invoked it.
  The player displayed WAVE,
  Matroska and MP4 details plus “Unknown” for an unreadable file,
  without invoking the stand-in.
  The [dialog check](../../music-player/desktop-app/src/audio_file_facts_tests.rs)
  exercises the 38 playable fixtures in the player corpus.
- The shared notice generator produced the original Ogg permission grant and the decoder credits for both products.
  The build does not constitute a published release.

The [full migration record](../../../doc/planning/music-player-without-symphonia.md)
describes the subsequent removal of the registry and the final HE-AAC implementation.

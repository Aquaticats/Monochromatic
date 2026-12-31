# Audio decoding for Music Player

Both players use this Rust library to turn file bytes into interleaved floating-point samples.
Playback and peak measurement use the same sample data.
The crate forbids unsafe Rust.
[The migration decision](../../music-player/design/decisions.md) sets the scope.

## What the players use

- [Opus](src/opus.rs) takes a packet from the container reader and returns unclipped samples.
  Configure the output as mono or stereo once per track.
  The decoder keeps the output layout when the encoder changes how a packet codes its channels.
  Its clock is 48 kHz.
  Let it decode the initial delay before cutting inaudible frames.
  Reset its prediction history after changing the reader's position.
- [WAVE](src/wave.rs) reads little-endian RIFF PCM and floating-point data.
  The [playback probe](src/wave_playback.rs) returns the original input for another reader
  when it cannot claim the file.
  It avoids a search through the end of a file still being loaded.
  Compressed WAVE and nonseekable sources remain with the existing reader.
- [FLAC](src/flac.rs) checks the stream parameters,
  frame headers and checksums before handing back PCM.
  A frame count is per channel.
  The container reader still supplies the compressed data.
  The existing decoder remains available if the new one cannot handle a packet.

## Reader work

The [Ogg reader](src/ogg.rs) handles a single logical Opus stream in order.
It verifies page checksums and sequence numbers,
skips comments without buffering cover art,
and computes a sample range for each packet including the initial delay and last-page trims.
It preserves the starting position in a cropped stream.
[Matroska block parsing](src/matroska_block.rs) separates packets sharing one block,
including Xiph,
fixed and EBML lacing.
Both players still use Symphonia for Opus container reads and seeks.

## Verification

Run `pants --no-pantsd export-codegen //package/audio-decode/core-rust:test` for the library.
The [Opus comparison](src/opus_tests.rs) generates repeatable noise in the test process.
The test-only `opus` dependency supplies the encoder and the previous C decoder.
For each identical input packet the test checks frame count,
the final state of the entropy decoder and the difference at every floating-point sample.
The PCM check catches errors after entropy decoding,
including changes to channel order and scaling.
The [Ogg checks](src/ogg_fixture_tests.rs) independently verify the reader's timing against player fixtures.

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

## Source and licence

The FFmpeg source reference is release `n9.1`.
The Opus decoder uses the standalone API of `oxideav-opus` with its framework features off.
See [the notices](NOTICE.md) for the files,
licences and copyright holders.
The Rust port is distributed under the
[GNU Lesser General Public License version 3 or later](LICENSES/LGPL-3.0-or-later.txt)
with the [underlying GPL terms](LICENSES/GPL-3.0-or-later.txt).

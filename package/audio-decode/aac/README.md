# AAC decoder for the embedded audio reader

This is the decoding part of `rusty_aac` 2.3.1,
copyright 2026 Mata Network,
under the [Apache License 2.0](LICENSE).
The package is the former `package/audio-decode/core-rust/src/vendor/rusty-aac-decoder` crate.
The player uses the raw access unit entry point.
The caller already separated packets and must preserve their header bytes.

## Local changes, 2026-12-31T08:58:37-05:00

The owner delegated implementation choices in [D202](../../music-player/design/decisions.md).
Codex adapted the source and checked the changes.
There is no owner review of this revision.

- [Stream initialization](src/decode/mod.rs) caches the immutable synthesis windows by transform length.
  Only low-delay streams construct low-delay sine windows.
  Only AAC Main allocates predictor records.
  Only AAC-LTP allocates long-term prediction history.
  Every stream keeps its own transform overlap,
  prediction and noise state.
- [Spectral decoding](src/decode/spectral.rs) uses signed tables indexed directly by a packed byte or nibble.
  The fast path covers only complete tuples without escape codes.
  Longer codes,
  signs outside the prefix table and escapes use the original decoder.
  The tests compare the fused and separate paths,
  including truncated input and the final bit position.
- [The crate root](src/lib.rs) leaves out the encoder,
  quality lab and multiplex transport.
  The original encoder remains a test dependency for generated fixtures.
  [Window sequences](src/ics.rs) omit their encoder-only conversion.
- The [upstream notes on unsafe code](UNSAFE.md) describe the architecture-specific kernels and buffer initialization.
  The local changes introduce no unsafe operations.
  The outer library calls safe packet APIs.

Run `pants --no-pantsd export-codegen //package/audio-decode/aac:test` for the imported tests.
Its sibling [benchmark](../core-rust.bench) compares the player paths
and its caller is the [shared audio package](../core-rust/README.md).

## Restarting AAC-LC, 2026-12-31T09:58:20-05:00

Codex adapted and tested [the decoder](src/decode/mod.rs) under
[the player's speed decision](../../music-player/design/decisions.md).
The owner has not reviewed this revision.

- `rewind_lc` retains allocated channel buffers for ordinary mono and stereo AAC-LC.
  It clears the previous window,
  spectral and time-domain samples,
  overlap history and noise generator state.
  [The caller](../core-rust/src/aac.rs) recreates the decoder after an incomplete packet,
  a layout change or spectral band replication.
  HE-AAC and HE-AAC v2 use a fresh decoder on seek.
- `advance` decodes an entire access unit and updates synthesis history.
  When the player discards every sample in that unit during a seek,
  it can omit allocating and filling an interleaved output vector.
- [The reset tests](../core-rust/src/elementary_aac_tests.rs) compare against new decoders
  after successful and truncated packets from mono and stereo recordings.
  They also check that discarded packets preserve the next audible samples.
  [The transport benchmark](../core-rust.bench/src/elementary_speed_tests.rs)
  compares startup,
  continuous playback and seeking with the previous player.

## Replaying HE-AAC headers, 2026-12-31T11:09:36-05:00

Codex adapted and tested the decoder in `9d5e6b0f059` under
[the player's decoder decisions](../../music-player/design/decisions.md).
The owner delegated the implementation and has not reviewed this revision.

In `rusty_aac` 2.3.1,
[spectral band replication](src/sbr/dec.rs) keeps the noise and sinusoid table positions
when an in-band header repeats the current spectrum.
A fresh decoder starts at zero.
That changes the high-frequency samples after a seek even with enough packets to prime the synthesis filters.

- [The decoder](src/decode/mod.rs) now exposes the observed positions for mono and stereo programs.
  It accepts a position for the next packet only.
  Restoration requires a validated header that rebuilt the frequency tables and a matching spectrum.
  The upstream filter and synthesis calculations remain unchanged.
- [The MP4 caller](../core-rust/src/aac_sbr_history.rs) keeps the six most recent header positions
  learned during uninterrupted decoding from packet zero.
  Each open stream owns its own records.
  A partial replay cannot replace them.
  Fresh seeks,
  evicted entries and unnumbered packets use the ordinary decoder state.
- [The seek tests](../core-rust/src/mp4_aac_seek_tests.rs) compare the remaining audio against uninterrupted playback.
  On the two HE-AAC player fixtures,
  the largest absolute sample error in 2,296 fresh seeks was 0.000618.
  Repeating those seeks after uninterrupted playback gave less than 0.000001.
  The checks included held and complete inputs.
  These files repeat their header every ten packets.
  Other header intervals and untested streams can produce different errors.

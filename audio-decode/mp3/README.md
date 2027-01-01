# MPEG audio frame decoders for the embedded audio reader

This is the decoding part of `rusty_mp3` 1.9.0,
copyright 2026 Mata Network,
under the [Apache License 2.0](LICENSE),
and its adapted parts keep the [LGPL 2.1 or later](LICENSE-LGPL) permission.
Our changes are under [LGPL 3.0 or later](LICENSES/LGPL-3.0-or-later.txt).
The package is the former `package/audio-decode/core-rust/src/vendor/rusty-mp3-decoder` crate.
The player uses the frame decoder through the [shared music player reader](../core-rust/src/mp3.rs),
which handles tags,
stream synchronization,
gapless trimming and seeks.

The [frame decoder](src/decode/mod.rs) comes from `rusty_mp3` 1.9.0,
copyright 2026 Mata Network,
under the [Apache License 2.0](LICENSE).
Its [math functions](src/dmath/mod.rs) carry the [upstream libm license and notices](LICENSES/MIT.txt).
The [32-point cosine transform](src/decode/synthesis/dct32.rs) adapts
FFmpeg n9.1 `libavcodec/dct32_template.c`,
copyright 2001 and 2002 Fabrice Bellard,
under the [GNU Lesser General Public License version 2.1 or later](LICENSE-LGPL).

## Local changes, 2026-12-31T09:28:03-05:00

Codex adapted the source and ran the decoder and playback tests under
[the player's implementation and speed decisions](../../music-player/design/decisions.md).
The owner has not reviewed this revision.

- The [crate root](src/lib.rs) keeps the Layer III decoder.
  The [shared music player reader](../core-rust/src/mp3.rs) handles tags,
  stream synchronization,
  gapless trimming and seeks.
  The imported code omits the encoder,
  experiment harness,
  streaming API and parallel pipeline.
  The bit writer and the slow reference decoder build only for the decoder tests,
  and the encoder-only math builds only for the pinned-bits test in `src/dmath/mod_tests.rs`.
- [Synthesis](src/decode/synthesis.rs) applies the factored cosine transform on AArch64.
  Each SIMD lane holds a separate time sample.
  A granule has eighteen time samples per subband.
  Its final group overlaps the previous group by two positions,
  and only the new positions enter the synthesis history.
  The AVX path keeps the upstream arithmetic.
- The [safety inventory](UNSAFE.md) lists the unsafe code that is in this package,
  and `src/lib_tests.rs` checks it against the source.
  The local transform uses the existing safe four-lane operations.
  The changed grouping of floating-point operations changes rounding.
  The original direct kernel still has its bitwise tests.
  The added ARM test checks the new mono and stereo output and history against that kernel,
  with a limit of one signed 16-bit sample step.
  On Apple M1 and Pixel Tensor G1,
  the largest observed difference was `0.0000030994415`.

The [playback comparison](../core-rust.bench/src/mp3_speed_tests.rs)
checks decoded samples and time against the previous player for startup,
complete playback and seeking.

## Layer I and Layer II, 2026-12-31T09:34:44-05:00

Codex restored [the Layer I and II decoder](src/layer12.rs) and its bit reader from the same upstream package.
Layer II uses the same AArch64 synthesis path as Layer III.
Layer I has only twelve subband samples per packet and uses the shorter block interface.
The upstream decoder tests including Layer I and II passed on Ryzen.
The owner has not reviewed this revision.

## Layer I synthesis, 2026-12-31T09:51:46-05:00

Codex changed [Layer I](src/layer12.rs) to visit only subbands with allocated codes.
[The synthesis filter bank](src/decode/synthesis.rs) keeps its circular history between packets
and applies the factored transform in four time slots at a time on x86-64 and AArch64.
The original twelve-slot block function remains the comparison for both mono and stereo.
The imported decoder tests passed on Ryzen and compiled for Android AArch64.
The owner has not reviewed this revision.

## A package of its own, 2026-12-31T16:00:00-05:00

The crate moved from the shared crate's vendor folder to `package/audio-decode/mp3`
with the package name `monochromatic-audio-decode-mp3`.
The manifest names both the imported permissions and the repository's LGPL 3.0 or later license.
The source now follows the repository's format and Clippy rules.
The original crate's stage profiler and kernel census counters were removed:
nothing in the repository read them,
and the `profile` feature they were behind is gone.
The decoded samples and the playback speed did not change.

Run `pants --no-pantsd export-codegen //package/audio-decode/mp3:test` for its tests.

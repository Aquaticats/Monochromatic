# AAC decoder for the embedded audio reader

This is the decoding part of `rusty_aac` 2.3.1,
copyright 2026 Mata Network,
under the [Apache License 2.0](LICENSE).
The player uses the raw access unit entry point.
The caller already separated packets and must preserve their header bytes.

## Local changes, 2026-12-31T08:58:37-05:00

The owner delegated implementation choices in [D202](../../../../../music-player/design/decisions.md).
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

Use the [shared audio package](../../..)'s `test.aac` task for the imported tests.
Its sibling [benchmark](../../../../core-rust.bench) compares the player paths.

# What it would take to rewrite FFmpeg in Rust

## Music Player and the whole of FFmpeg, 2026-12-31T04:35:01-05:00

Codex measured the sources and tested the decoder in a separate Linux program.
The owner asked “What if we limit the scope to what our music player needs?”
No change to the player was decided or made.

**Allow 2 to 4 engineer-weeks for playback on desktop and Android with an existing Rust decoder.**
That assumes we keep the Symphonia fork and `libopus`,
leave ordinary AAC alone and keep the optional File details lookup.
Writing the missing AAC extensions ourselves would put the work in the range of **3 to 6 engineer-months**.
These are estimates of work,
with no measured rate for a release of either app.

### Where the work ends

[Desktop playback](../../package/music-player/desktop-app/README.md#play-an-he-aac-file)
tries [the selected track](../../package/music-player/desktop-app/src/decode_open_from.rs)
with the existing decoder first.
Only a specific unsupported result on
[HE-AAC or HE-AAC v2 in MP4](../../package/music-player/desktop-app/src/decode_he_aac.rs)
takes playback and peak measurement to `ffmpeg`.
[Android](../../package/music-player/android-app/rust/src/decode.rs) has no such fallback.
[The library comparison](../audit/music-player-songs-of-a-real-library-decoded-like-ffmpeg-2026-12-28.md#the-sound)
found one HE-AAC file that needed it.
That count describes that library alone.

[File details](../../package/music-player/desktop-app/src/audio_file_facts.rs)
on desktop can ask `ffprobe` about any file that the shared reader could not identify.
That includes files the player cannot play.
Removing it risks losing information where the only remaining answer is “Unknown”.
Pricing equivalent coverage needs examples of files for which only that lookup returns useful facts.
Keeping [the Opus decoder](../../package/music-player/desktop-app/Cargo.toml) also keeps a native C library.

### What worked

A disposable Cargo consumer used the apps' exact Symphonia revision from
[the desktop manifest](../../package/music-player/desktop-app/Cargo.toml)
with `features = ["all"]`.
A Cargo patch directed the adapter's `symphonia-core` dependency to the same checkout.
`cargo tree --offline --invert symphonia-core` showed one shared core.
The consumer opened the first known audio track,
tried the default decoder,
then passed its parameters and packets to
[`aac-decoder-symphonia` 0.0.2](https://github.com/StayBlue/aac-decoder/tree/main/symphonia#usage)
with `aac-decoder` 0.0.3.
The fork returned `Unsupported("aac: aac too complex")` on both HE profiles.

I compared interleaved floating-point samples with `ffmpeg -i INPUT -map 0:a:0 -f f32le -` from FFmpeg 9.1.
I fed each complete output to
[the player's true-peak meter](../../package/music-player/truepeak-core/src/meter.rs).
A frame means one sample per channel.

- [The player's HE-AAC tone](../../package/music-player/desktop-app/fixture/tone.he-aac.m4a)
  gave 88,064 stereo frames at 44,100 Hz and a true peak of 0.573955297 from both decoders.
  The largest sample difference was 0.00000106 of full scale.
- A generated HE-AAC v2 stereo signal gave 96,000 frames at 48,000 Hz and a true peak of 0.131028235 from both.
  The largest sample difference was 0.00000551.
  The [test file's original MP4 header](../troubleshooting/syom-m4a-decoder-length-hides-the-sl-descriptor.md)
  failed before decoding.
  Repairing the length field and copying the audio into a fresh container gave identical Rust output.
- As a control the default decoder opened `tone.aac.m4a` (AAC-LC).
  Across 14,400 frames the default and the adapter both differed from FFmpeg by up to 0.09862 of full scale.
  The comparison does not establish which output is correct.

### Work estimate

My first choice for removing the playback dependency is to use the adapter for the HE profiles alone.
It keeps the existing track reader and lets Android play them too.
The existing fallback can stay during validation.
I would budget the work as follows.

- 2 to 4 engineering days to share decoder selection,
  resolve the common dependency and include both new crate versions in
  [the peak cache identity](../../package/music-player/truepeak-core/src/decoder_lock_hash.rs).
  It currently checks names beginning with `symphonia` or `opus`.
- 3 to 6 days to verify timing,
  channel expansion,
  trimming and seeking where the track and decoded sample rates differ.
- 2 to 4 days for the [playback and peak checks](../../package/music-player/desktop-app/src/decode_he_aac_tests.rs),
  cancellation when a drive leaves and operation with no installed decoder.
- 3 to 6 days to check real files,
  malformed inputs and builds on desktop and Android,
  and retire the redundant process path if the results support it.

The standalone run did not exercise these app paths or measure playback speed.
A failed comparison on real recordings could change the estimate.
[The existing decisions](../../package/music-player/design/decisions.md) on the fork and fallback still stand.

Writing the extensions ourselves means reconstructing high frequencies from the low band
and reconstructing stereo from a mono signal and side information.
To gauge [FFmpeg's implementation](https://github.com/FFmpeg/FFmpeg/blob/n9.1/libavcodec/Makefile#L196-L205),
Tokei counted 4,383 code lines under `libavcodec` in `aacsbr*`,
`aacps*` and `sbr*` C files and headers,
excluding `*fixed*` and the encoder file `aacpsy.c`.
This includes data tables and omits changes to the AAC core and processor-specific code.
At the illustrative rate in the whole-project calculation that gives 2.7 engineer-months.
I rounded up and allowed for integration and conformance testing.
The adapter already decoded the examples,
so I would spend that effort on a new implementation only if testing exposes a gap we cannot fix there.

### Whole-project comparison

For a fixed [FFmpeg 9.1](https://github.com/FFmpeg/FFmpeg/blob/n9.1/README.md#libraries)
with the programs,
libraries,
hardware paths and
[existing application compatibility](https://ffmpeg.org/developer.html#Library-public-interfaces),
I would think in terms of **roughly 100 engineer-years**.
That includes replacing handwritten assembly while aiming for comparable speed.
External codecs,
driver libraries and GPU toolchains remain dependencies.
It excludes following future FFmpeg releases.

- Tokei 15 counted 1,394,967 C and header code lines and 158,989 assembly lines in
  `fftools`,
  `libav*`,
  `libsw*`,
  `compat` and `tools` at `n9.1`,
  with `--no-ignore --exclude '*/tests/*'`.
  The command-line programs in `fftools` accounted for 33,056 lines of the 1,553,956.
  This measure omits other languages and separate tests.
- [The source registries](https://github.com/FFmpeg/FFmpeg/blob/n9.1/configure#L4562-L4576)
  gave 609 decoders,
  273 encoders,
  371 demuxers,
  189 muxers and 596 filters
  by counting the words from the corresponding `./configure --list-*` calls.
  These include wrappers and variants.
- [FATE](https://ffmpeg.org/fate.html#Using-FATE-from-your-FFmpeg-source-directory)
  listed 5,811 distinct `fate-` targets in a Linux configuration with
  `--disable-autodetect --disable-x86asm` and a samples path.
  `make --assume-old=ffmpeg fate-list` used the installed 9.1 binary for pixel formats.
  With `SAMPLES=` the count was 3,071.
  These are listed checks only.
- [The AV1 port team](https://www.memorysafety.org/blog/porting-c-to-rust-for-av1/#migration-approach)
  reported over 20 person-months after automated translation and reuse of the assembly.
  Tokei counted 32,387 C and header code lines in `src`,
  `include` and `tools`
  retained in [`rav1d` v1.0.0](https://github.com/memorysafety/rav1d/tree/v1.0.0#using-rav1d).
  That is a proxy for the input to the port.

Using 20 months for the arithmetic gives `1,394,967 / 32,387 × 20 / 12`,
about 72 engineer-years for the C portion.
If matching assembly performance took three times that effort per source line,
it would add about 25 engineer-years.
That multiplier is an assumption.
Halving or doubling both rates gives roughly 50 to 200 engineer-years.
This is a sensitivity check on one analogy.
Tables and shared code may be cheaper,
while platform differences and compatibility work may cost more.
I cannot infer a delivery date from it.

# What replacing Symphonia would cost Music Player

## Implementation result, 2026-12-31T13:31:34-05:00

Codex completed the shared reader and tested it in both players under
[D202 to D204](../../package/music-player/design/decisions.md).
The [embedding example](../../package/audio-decode/core-rust/README.md) accepts a caller-owned input.
Both applications now use Rust for playback,
peak scanning and File details without spawning an audio program.
Symphonia,
FFmpeg and C Opus remain useful reference tools.
The [license decision](../decision/music-player-third-party-licenses.md) records the adapted sources.

- The [input comparison](../../package/audio-decode/core-rust/fixture-audit.md) includes
  all 170 previously playable test inputs and a read-only pass over 4,431 local files.
  The final FLAC optimization in `55ef59f9784` also completed the 1,626 local FLAC files.
- The [playback results](../../package/audio-decode/core-rust.bench/README.md)
  and [File details results](../../package/audio-file-facts/core-rust/README.md)
  include the old control spread and the limits of the hardware evidence.
  The owner said “No need to recheck.”
  The final Pixel repetitions stopped after the affected middle cores passed.
- The desktop and Android dependency graphs contain the same audio and metadata implementation.
  The check included Linux with glibc and musl,
  Windows MSVC on x86-64 and ARM64,
  macOS on ARM64 and both Android architectures.
  The actual Windows application checks used the GNU build under Wine.
  No new release or installation on the owner's phone was part of this work.

## Implementation scope, 2026-12-31T05:59:30-05:00

[D202 in the player decisions](../../package/music-player/design/decisions.md) authorises the port.
The owner prioritised replacing `libopus` as soon as possible.
The effort estimates that excluded Opus and retained the metadata fallback describe a narrower scope.

- Compare the Rust and C Opus decoders on identical packets before replacing the reader.
- Move player formats onto the shared Rust library.
  Check complete audio,
  lengths and seek positions against the reference fixtures on both platforms.
- Preserve the metadata read by File details and remove `ffprobe` once supported formats have equivalent coverage.
- Keep FFmpeg for reference comparisons.
  Remove the player runtime dependency when the replacement covers HE-AAC and HE-AAC v2.

## Removing the app dependencies, 2026-12-31T11:51:21-05:00

The owner requested the port,
in-process operation and case-by-case speed parity,
including an early replacement of C Opus.
Codex implemented and tested the migration.
No owner review of this revision is recorded.

- Commit `1413e3df179` removed the final desktop playback fallback.
  The desktop and Android production locks no longer include Symphonia or C Opus.
  The [standalone library](../../package/audio-decode/core-rust/README.md) accepts an input handle.
  The [old player](../../package/audio-decode/core-rust.bench/src/previous_player.rs) remains a test control.
- The [input audit](../../package/audio-decode/core-rust/fixture-audit.md)
  covers 54 repository and 161 generated files.
  All 169 prior successes played in complete and held modes.
  The audit accounts for the different sample counts and identifies the extra formats that opened.
- Commit `68d1f117b6d` preserved external tags across container types.
  Commit `0dfa1926bd1` reduced repeated storage calls in File details.
  The [captured reports](../../package/audio-file-facts/core-rust/src/fixture_rows.json) cover every repository input.
- The Linux desktop suite passed 2,683 selected tests.
  The Android native suite passed 254 and the emulator passed all 19 device tests.
  The ordinary desktop and shared meter suites leave explicitly ignored tests out of their totals.
  Release comparisons use the measured hardware described in
  [the timing record](../../package/audio-decode/core-rust.bench/README.md).
  No public release was part of the implementation.

## Standalone playback, 2026-12-31T09:21:52-05:00

The owner asked for progress and an estimate.
Codex checked a standalone Rust consumer in release mode and added a permanent
[comparison](../../package/audio-decode/core-rust/src/playback_fixture_tests.rs).
No owner review of this revision is recorded.

- At 09:15 the consumer decoded and rewound 39 of 39 playable fixtures.
  The 8 kHz MP3 added in `64e345a3115` accounts for the change in corpus size.
  On a handle that refused seeks relative to EOF,
  30 files worked and nine progressive MP4 files needed a different reader.
- After the held MP4 change in `8d6a64b0ac5`,
  all 39 played through EOF and rewound with both types of handle.
  The permanent test compares every sample and the channel count and rate.
  Both probes rejected `nosound.opus`,
  `picture-only.mkv` and `picture-only.webm`.
  These tests leave the bytes available at their declared offsets.
  The [bounded startup controls](../../package/audio-decode/core-rust/src/mp4_reader_tests.rs)
  check reads when later data is unavailable.
- The consumer lockfile contained the application,
  `monochromatic-audio-decode`,
  `opus1`,
  `oxideav-opus`,
  `rusty-aac-decoder`,
  `rusty_mp3` and `rusty_vorbis`.
  The AAC crate has since moved to `package/audio-decode/aac` with package name
  `monochromatic-audio-decode-aac` on 2026-12-31.
  The MP3 crate has since moved to `package/audio-decode/mp3` with package name
  `monochromatic-audio-decode-mp3` on 2026-12-31.
  The player fallback and the independent File details reader still use Symphonia.

At 09:15 Toronto time Codex estimated four to eight additional hours of active work.
That estimate used the 3 hours 20 minutes since D202 and the new codec integrations since 08:30.
It assumes the devices remain available.
The outstanding metadata migration and per-device speed regressions had no established rate,
so this was a working estimate with substantial uncertainty.

## Playback coverage, 2026-12-31T08:27:01-05:00

The owner asked how far the migration had progressed.
Codex checked `93f1c503c22` with independent release-mode Rust consumers and Nextest.
No owner review of this measurement is recorded.
This counts the complete seekable files in the [desktop fixture folder](../../package/music-player/desktop-app/fixture).
The [player checks](../../package/audio-decode/core-rust/README.md) identify 38 playable inputs.
The other files are `nosound.opus` and two picture-only files.

- [`Opened::open`](../../package/audio-decode/core-rust/src/playback.rs) decoded 22 of the 38 to EOF
  with no Symphonia package in the consumer lockfile.
  That includes 3 WAVE,
  5 FLAC,
  10 Ogg or Matroska Opus and 4 MP4 files.
- `Opened::with_mp4` with the then-current `mp4_packet_decoder`
  decoded those same files to the same lengths and another 5 AAC-LC or ALAC files.
  The shared reader therefore covered 27 of 38.
- The remaining 11 playable files take the fallback reader.
  The set contains two MP3s,
  two Ogg Vorbis files,
  one ADPCM WAVE and six Matroska files.
  [File details](../../package/audio-file-facts/core-rust/src/reading.rs) still uses Symphonia independently.

These are fixture counts.
They do not estimate the proportion of a personal library or the percentage of development effort.
The [MP4 measurements](../../package/audio-decode/core-rust.bench/README.md)
cover timing and the in-process embedding check separately.

Tokei counted 6,449 code lines in the shared decoder source outside `vendor` and `*_tests.rs`,
3,538 in its own test files,
707 in the benchmark source and 12,629 in the imported AAC tree including upstream tests.
This excludes the player adapters,
File details and external crates such as `opus1`.
The original estimate included writing codec implementations that the project now reuses.

### Production dependencies, 2026-12-31T08:29:45-05:00

Codex checked the resolved Cargo graphs at `64376ee5d7e`.
The audit used `cargo tree --locked --offline --edges normal,no-proc-macro --prefix none`
through the repository Cargo target with no depth limit.
The Linux desktop with `alsa-fallback` on `x86_64-unknown-linux-gnu`
and Android on `aarch64-linux-android` each resolved 16 distinct Symphonia package names.
The standalone decoder on Linux resolved only `aac-decoder`,
`opus1` and `oxideav-opus` beyond the library itself.
The graphs exclude test dependencies.
They measure package reachability.
Linkers can remove unused code.
No owner edits were recorded.

## Progressive MP4, 2026-12-31T08:19:55-05:00

The [MP4 reader](../../package/audio-decode/core-rust/src/mp4.rs) now supplies packets for complete supported files.
The `mp4_packet_decoder` adapter then used the existing AAC-LC and ALAC codec implementations.
Commit `884c2bb6480` retired that adapter on 2026-12-31.
The [shared reader](../../package/audio-decode/core-rust/src/mp4_playback.rs) now owns both codecs.
Codex verified the new path against the [previous reader](../../package/audio-decode/core-rust.bench/README.md)
under the owner's D203 requirement.
The owner has not reviewed these measurements.
The [handover](../handover/music-player-current-state-and-open-work.md) describes the current dependency boundary.

## Shared readers and performance, 2026-12-31T07:40:34-05:00

The owner required the new code to match or beat the existing player in
[D203](../../package/music-player/design/decisions.md).
Codex moved native FLAC and Opus in Ogg,
Matroska and WebM onto [the shared reader](../../package/audio-decode/core-rust/src/playback.rs).
The [test comparisons](../../package/audio-decode/core-rust.bench/README.md) include the existing C Opus decoder,
the previous Symphonia readers and the former desktop FFmpeg process for high-efficiency AAC.
The owner's review of the results is not recorded.
The [remaining formats](../handover/music-player-current-state-and-open-work.md) still use Symphonia.

## Implementation evidence, 2026-12-31T06:47:05-05:00

The [decoder package](../../package/audio-decode/core-rust/README.md) now supplies WAVE,
FLAC frame decoding,
Opus and high-efficiency AAC.
The installed playback and File details programs left the player in `f56f5d27da6` and `b88aebc1f9d`.
The Ogg and Matroska readers have sequential packet tests.
[Open work](../handover/music-player-current-state-and-open-work.md) includes seek parity and replacing Symphonia.

Codex measured the source with `tokei --types Rust --output json package/audio-decode/core-rust/src`.
At that check,
production files contained 2,766 Rust code lines and files ending in `_tests.rs` contained 1,949.
This excludes app integration,
file metadata and external decoder implementations.
The earlier estimates included writing those implementations ourselves.

## Maintenance and replacement work, 2026-12-31T04:42:37-05:00

The owner asked “What if we want to replace Symphonia too?
The upstream maintainence situation is concerning.”
Codex checked the fork,
both apps,
the shared packages and upstream activity.
This estimates work.
No replacement library was selected and no implementation change was approved.

Removing all Symphonia code while keeping FFmpeg out of playback would take an estimated **6 to 12 engineer-months**
if existing Rust components cover every required format.
Writing those readers and decoders ourselves would be roughly **3 to 6 engineer-years**.
Control over when we ship a fix is already ours through the fork.

The estimates keep the existing C `libopus` decoder and its Rust bindings.
They include supplying its packets and correct timing without Symphonia.
They also keep the optional `ffprobe` lookup for otherwise unreadable files.
Replacing that lookup or requiring every decoder to be Rust adds separate work.
These are estimates of labour for feature parity at a fixed point.
No end-to-end migration or subsequent maintenance rate has been measured.

## Benefits of a player-specific FFmpeg port, 2026-12-31T05:50:06-05:00

Codex assessed the expected gains over the current player.
The owner asked about benefits and made no adoption decision.
The comparison assumes shared,
safe Rust code for the player's readers and decoders.
It keeps the existing sound output and true-peak meter.

### What a listener would gain

- HE-AAC and HE-AAC v2 could play on Android and desktop without installing anything else.
  [Desktop currently restarts FFmpeg on a seek][play-he].
  The [decoder experiment](what-it-would-take-to-rewrite-ffmpeg-in-rust.md#what-worked)
  matched frame counts and true peaks on the test tones.
  That verifies the principle on those inputs only.
- The [player's read-ahead system][read-ahead] could supply the same bytes to HE-AAC playback and peak measurement.
  Today the external decoder opens its own file.
  Sharing would extend prioritised reads after a seek and cancellation on a drive disconnect to those tracks.
- File details could use the same track selection,
  timing and tag interpretation as playback on both platforms.
  To remove FFmpeg entirely,
  the port must also cover the [optional desktop metadata lookup][facts-query].
  Recovering tags even when audio decoding fails is a separate requirement.
  Removing the fallback alone could lose useful information.

### What the design would buy us

- There would be **one implementation to fix**.
  The [code review][port-review] found identical Opus packet loops on both platforms.
  Keep the common packet,
  seek,
  trim and error rules in one library and the platform file handles in the apps.
  This removes duplication even if the underlying codec algorithms stay unchanged.
- It would give **more precise timing**.
  Separate types for container ticks,
  audio frames and audible positions
  make accidental substitutions detectable at compile time.
  Compare packet timestamps and trims with FFmpeg,
  and sound after a seek with the same track decoded from the start.
  [Real recordings][seek-faults] established why those checks matter.
  Preserve the fork's fixes where literal FFmpeg behaviour differs from our requirements.
- It would give **repeatable results**.
  Ship the same decoder revision in both apps and include it in the
  [identity used for cached levels][levels-id].
  The external decoder currently depends on what each computer has installed.
  Identical sample output across architectures still needs to be tested.
- It would leave **a smaller native-code boundary**.
  [Safe Rust][safe-language] prevents memory errors in the translated logic
  assuming sound dependencies.
  Symphonia is already Rust.
  Limit memory and work on malformed files and test cancellation,
  because an in-process decoder loses the isolation of the desktop child process.
  Keeping C `libopus` leaves that boundary in place.

### What would justify the cost

Our fork already lets us ship fixes.
Adding HE-AAC alone would deliver the most immediate format benefit.
The case for replacing the whole stack depends on shared maintenance,
portable behaviour and direct control over I/O.
It also means tracking upstream fixes ourselves and respecting
[FFmpeg's licence terms](https://ffmpeg.org/legal.html) for translated code.

There is no measured speed,
footprint,
battery or sound quality improvement for this proposed port.
In the [prior C comparison][open-cost] FFmpeg read 851,968 bytes before the first sound from the WAV fixture,
against 1,184 for the existing path.
Keep metadata scans off the path to the first sound and check bytes read as well as processor time.

[play-he]: ../../package/music-player/desktop-app/README.md#play-an-he-aac-file
[read-ahead]: ../../package/music-player/desktop-app/README.md#what-plays-is-read-ahead-into-memory
[facts-query]: ../../package/music-player/desktop-app/src/audio_file_facts.rs#L49-L66
[port-review]: ../audit/music-player-code-quality-compared-with-rust-ports-of-ffmpeg.md#warning-for-our-code
[seek-faults]: ../audit/music-player-songs-of-a-real-library-decoded-like-ffmpeg-2026-12-28.md#two-faults-this-found
[levels-id]: ../../package/music-player/truepeak-core/src/decoder_lock_hash.rs#L1-L26
[safe-language]: https://doc.rust-lang.org/nomicon/meet-safe-and-unsafe.html#meet-safe-and-unsafe
[open-cost]: the-player-with-ffmpeg-next-in-place-of-symphonia-size-and-speed.md#opening-a-file

## Existing Rust ports of FFmpeg, 2026-12-31T05:13:55-05:00

The owner specified “Only count ffmpeg ports.”
Codex checked the source and counted only projects that identify FFmpeg implementation code they translated.
This excludes bindings,
independent implementations of a format and comparisons that use FFmpeg only as a reference.
The estimate of 99,000 lines including tests used a broader set of libraries.
I would use 100,000 only as a rough scale for a selective port.
There is no measured ceiling for the whole player scope.

### Direct examples

The [code quality review](../audit/music-player-code-quality-compared-with-rust-ports-of-ffmpeg.md)
compares how these ports handle timing,
errors and testing.

- [Rustmpeg][rm] calls itself a clean-room rewrite but describes porting specific C files literally.
  Its [AAC reader and decoder][rmaac] names the FFmpeg 9.1 sources and follows the C arithmetic statement by statement.
  Its [Opus decoder][rmopus] maps to `libavcodec/opus/dec.c`.
  The [Matroska reader][rmmkv] identifies its source and lists unsupported cases.
- [FFmpeg Safe PoC][safemov] ports FFmpeg's MOV and MP4 reader and
  [Matroska and WebM reader][safemkv] into the existing program.
  [FLAC seeking still uses C][limits].
  The authors [report][checks] that after 2.4 million Matroska test sessions showed no problem,
  different starting inputs exposed a port error and errors in the test harness.
- [`ffmpeg_rs`][young] maps its MP3 decoder to FFmpeg's floating-point implementation.
  The [AAC port][young-aac] handles the low-complexity core and skips the high-efficiency extensions.
- [Wedeo's licence][wedeo] identifies FFmpeg as the source of its translation.
  It [lists][wcode] MP4,
  Matroska,
  WAV and PCM alongside audio adapters.
  The adapters are outside this count.
- [Oxmpeg][ox] [started as a Wedeo fork][lineage].
  It identifies native [AAC, SBR and parametric stereo ports][ox-aac] but lists [ALAC through an adapter][oxalac].
  The projects share history,
  so they are separate repositories with overlapping work.

These examples came from GitHub repository and code searches for FFmpeg ports and names of the corresponding C files.
This is a sample,
with no claim of an exhaustive census or completed player compatibility.
I checked source and project documentation without running the projects' test suites.

### A count from a single port

I counted a selection of Rustmpeg revision `48557f04f151` using Tokei 15.
The same 77 files gave 79,586 Rust code lines with inline tests and 70,941 after removing
50 `#[cfg(test)]` modules in a scratch copy.
The removed modules contained 384 `#[test]` declarations.
No such declarations remained in the sample.

- Container and metadata sources accounted for 37,766 lines.
- Opus accounted for 14,987,
  including 10,062 in [mechanically generated tables][optables].
- AAC including HE-AAC accounted for 8,644.
- The remaining selected codec sources accounted for 9,544.

The sample omits shared I/O,
signal processing,
resampling,
player integration and separate test suites.
Some files combine reading with writing or handle media outside the player's scope.
It therefore gives neither a minimum nor a maximum.
The Opus tables illustrate how much the line count can vary with how data is written.

For reproduction,
take these `.rs` file stems from the [audio codec source][rmaudio].

- `aac`,
  `aac_swb`,
  `aac_tables`,
  `aacps`,
  `aacsbr`,
  `adpcm`,
  `alac`,
  `flac`,
  `flac_parser`,
  `flacdsp`,
  `g711`.
- `mp3`,
  `mp3_tables`,
  `opus`,
  `opus_celt`,
  `opus_parse`,
  `opus_parser`,
  `opus_pvq`,
  `opus_rc`,
  `opus_silk`,
  `opus_tables`.
- `pcm`,
  `vorbis`,
  `vorbis_parser`,
  `vorbis_tables`.

For each [format crate][rmcrates] use `crates/rustmpeg-formats-<format>/src` with these stems.

- `aac` uses `lib`.
- `aiff` uses `aiff`,
  `demux`,
  `id3v2`,
  `lib`,
  `pcm`.
- `caf` uses `caf`,
  `demux`,
  `esds`,
  `lib`.
- `flac` uses `demux`,
  `id3v2`,
  `lib`,
  `metadata`,
  `picture`,
  `seek`.
- `matroska` uses `attachments`,
  `codec_tags`,
  `demux`,
  `ebml`,
  `language`,
  `lib`,
  `lzo`,
  `riff`,
  `tags`.
- `mp3` uses `id3v2`,
  `lib`.
- `mp4` uses `demux`,
  `isom`,
  `isom_tags`,
  `lib`,
  `mov_chan`,
  `mov_esds`,
  `mov_udta`.
- `ogg` uses `chapter`,
  `codecs`,
  `demux`,
  `flac`,
  `lib`,
  `opus`,
  `picture`,
  `seek`,
  `skeleton`,
  `vorbis`,
  `vorbiscomment`.
- `wav` uses `bext`,
  `chapters`,
  `demux`,
  `id3v2`,
  `lib`,
  `riff_info`,
  `wav_tags`.

[rm]: https://github.com/Yashhh999/rustmpeg/blob/48557f0/README.md
[rmaac]: https://github.com/Yashhh999/rustmpeg/blob/48557f0/crates/rustmpeg-codecs-audio/src/aac.rs#L1-L19
[rmopus]: https://github.com/Yashhh999/rustmpeg/blob/48557f0/crates/rustmpeg-codecs-audio/src/opus.rs#L1-L15
[rmmkv]: https://github.com/Yashhh999/rustmpeg/blob/48557f0/crates/rustmpeg-formats-matroska/src/demux.rs#L1-L29
[safemov]: https://github.com/GhalebDweikat/ffmpeg-safe-poc/blob/72a7756/rust/mov-demux-core/src/lib.rs#L1-L7
[safemkv]: https://github.com/GhalebDweikat/ffmpeg-safe-poc/blob/72a7756/rust/matroska-demux-core/src/lib.rs#L1-L9
[limits]: https://github.com/GhalebDweikat/ffmpeg-safe-poc/blob/72a7756/README.md#what-this-does-not-show
[checks]: https://github.com/GhalebDweikat/ffmpeg-safe-poc/blob/72a7756/README.md#what-went-wrong-on-our-side
[young]: https://github.com/YoungHaKim7/ffmpeg_rs/blob/d5284a0/src/codec/audio/mp3.rs#L1-L4
[young-aac]: https://github.com/YoungHaKim7/ffmpeg_rs/blob/d5284a0/src/codec/audio/aac.rs#L1-L25
[wedeo]: https://github.com/sharifhsn/wedeo/blob/bc13bd4/LICENSE#L1-L7
[wcode]: https://github.com/sharifhsn/wedeo/blob/bc13bd4/README.md#inside-the-project
[ox]: https://github.com/hakergeniusz/oxmpeg/blob/a89856e/NOTICE#L8-L16
[lineage]: https://github.com/hakergeniusz/oxmpeg/blob/a89856e/README.md#-license
[ox-aac]: https://github.com/hakergeniusz/oxmpeg/blob/a89856e/codecs/oxmpeg-codec-aac/src/lib.rs#L1-L14
[oxalac]: https://github.com/hakergeniusz/oxmpeg/blob/a89856e/CODECS.md#L48-L55
[optables]: https://github.com/Yashhh999/rustmpeg/blob/48557f0/crates/rustmpeg-codecs-audio/src/opus_tables.rs#L1-L16
[rmaudio]: https://github.com/Yashhh999/rustmpeg/tree/48557f0/crates/rustmpeg-codecs-audio/src
[rmcrates]: https://github.com/Yashhh999/rustmpeg/tree/48557f0/crates

## Size of the partial FFmpeg port, 2026-12-31T04:58:20-05:00

Plan for **60,000 production lines** of Rust and **20,000 lines of tests**.
Codex measured the source and estimated the ranges.
There has been no owner review of this estimate.
This assumes we implement the [player's formats](../../package/music-player/desktop-app/README.md#codecs) ourselves,
including HE-AAC and HE-AAC v2,
with the same Opus and File details exceptions as the effort estimate.
It excludes the existing playback engine,
UI,
peak meter,
external libraries and binary fixtures.
Lines are Tokei 15 code lines,
including lookup tables and excluding comments and blanks.
The estimate describes the finished source before subtracting any code it replaces.

### Rust estimate by responsibility

- **12,000 to 17,000** for common I/O,
  packet and time types,
  signal processing,
  metadata and tags.
  The comparable Rust sources contain 15,750 lines.
- **16,000 to 22,000** for reading containers and seeking,
  including MP4,
  Matroska,
  WebM,
  Ogg,
  WAV and AIFF.
  The format crates contain 15,134 lines.
- **9,000 to 13,000** for FLAC,
  MPEG audio,
  Vorbis,
  ALAC,
  PCM and ADPCM.
  The corresponding codecs and bundles contain 8,979 lines,
  including some file parsing.
- **10,000 to 13,000** for AAC including the high-efficiency profiles.
  [The Rust AAC decoder](https://github.com/StayBlue/aac-decoder/tree/feca20a07ce9/src) contains 9,506 lines.
- **3,000 to 5,000** for integration with both apps,
  File details and peak measurement.
  The existing non-test files referencing Symphonia contain 5,804 lines,
  some of which can stay.

The ranges sum to **50,000 to 70,000 production lines**.
The lower bound assumes shared code and a smaller interface than a general-purpose media library.
The upper bound allows for compatibility cases,
error handling and optimised paths.
The ranges are engineering judgement,
not statistical intervals.
Reusing a complete decoder as a dependency would remove most of its allocation from project-owned code.

Allow **15,000 to 25,000 lines of tests and fixture builders**,
or **65,000 to 95,000 lines in total**.
The test comparison comprises 9,862 lines from the reference libraries,
1,546 from the AAC conformance package and 4,256 in player test files that directly reference Symphonia.
Some can be reused and some check library internals.

### How the source counts were checked

For the [pinned fork](#what-has-to-move),
I recounted the same 16 crates after separating
`#[cfg(test)]` items,
standalone `#[test]` functions and `demuxer_tests.rs`.
This left 42,143 lines out of 48,002 in `src/`.
I subtracted the 2,280-line AAC-LC implementation and added the 9,506-line AAC implementation from
[the HE-AAC experiment](what-it-would-take-to-rewrite-ffmpeg-in-rust.md#what-worked),
without its Symphonia adapter.
That gives **49,369 library lines**.
I included separate `tests/` directories in the reference test counts.
For the 58 player files I separated files with `test` in the filename and counted each entire file.
These are source comparisons,
including optional code.

For a second comparison I configured FFmpeg `n9.1` for local audio input on Linux.
Its build references **119,742 C lines and 20,157 header lines**.
Whole files include unrelated paths such as [pixel descriptions][pixels].
This measures the source reached by the build,
not the amount of Rust required to play a song.

- I disabled all components initially,
  automatic library detection,
  assembly,
  programs,
  documentation,
  networking,
  devices,
  filters,
  scaling and resampling.
  The remaining libraries were `avformat`,
  `avcodec` and `avutil`.
- I enabled the file protocol and the `aac`,
  `aiff`,
  `caf`,
  `flac`,
  `matroska`,
  `mov`,
  `mp3`,
  `ogg` and `wav` readers.
  The parsers were AAC,
  FLAC,
  MPEG audio,
  Opus and Vorbis.
  Decoders were AAC,
  ALAC,
  FLAC,
  floating-point MPEG layers I to III,
  Vorbis,
  Microsoft ADPCM,
  IMA WAV,
  IMA QT,
  signed and unsigned integer PCM through 32 bits,
  floating-point PCM through 64 bits,
  A-law and mu-law.
- I matched the 277 compile commands in `make --dry-run V=1` against the static libraries' object lists.
  GCC dependency output added 15 included C files and 310 headers.
  I counted each original source file once,
  excluding generated configuration and registry files.
  This was a dependency count without linking or running that configuration.

[pixels]: https://github.com/FFmpeg/FFmpeg/blob/n9.1/libavutil/pixdesc.c#L203-L212

## Why the estimate keeps libopus, 2026-12-31T05:04:03-05:00

Codex assumed the existing Opus decoder stays when we replace the container readers.
The owner asked about this dependency and has made no decision to keep or replace it.

The [desktop](../../package/music-player/desktop-app/Cargo.lock) and
[Android](../../package/music-player/android-app/rust/Cargo.lock) lockfiles select the same versions.
The [Rust wrapper][wrapper] `opus` 0.4.0 calls into C.
The [build script][bindings] in `opusic-sys` 0.7.9 bundles and statically links libopus 1.6.1 by default.
The cached crate archives matched the checksums in the lockfiles.
The installed Linux player's `readelf --dynamic` output lists no shared libopus dependency.
A system Opus upgrade cannot update a copy linked into the player.
We need to ship a new build to change that copy.

The [desktop decoder](../../package/music-player/desktop-app/src/opus.rs) and
[Android decoder](../../package/music-player/android-app/rust/src/opus.rs)
pass mono or stereo packets to `decode_float` at 48 kHz.
The reader supplies packets and timing.
[Shared player code](../../package/music-player/truepeak-core/src/pcm_conversion.rs)
removes the initial delay and packet padding.
The [six-channel refusals][channels]
come from our choice of decoder interface.

In a standalone Linux consumer with the locked crate versions,
`opus::version()` returned `libopus 1.6.1`.
The first 454-byte packet from the desktop fixture `tone.opus` gave 960 stereo frames.
Resetting the decoder and playing the same packet again produced identical samples.
I did not run Android.
In the [test vector comparison][vectors] the libopus path matched the length of all 12 reference outputs.
FFmpeg's own Opus decoder had higher root mean square error on 10 of them.
This measures agreement with those references,
not perceptual quality.

### Maintenance and size

[Xiph lists 1.6.1 as stable](https://opus-codec.org/downloads/#source-code-stable-release).
[Upstream development](https://github.com/xiph/opus/compare/v1.6.1...02ba31e110) continued after that release.
The paginated GitHub commits endpoint for `xiph/opus` on `main` in 2026 through this check
gave 150 distinct commits from 16 author names.
Jean-Marc Valin authored 107 and was the committer on 125.
Commit activity alone cannot establish future support.

The [fork's Opus crate][placeholder] is a placeholder.
The [pure Rust proposal](https://github.com/pdeljanov/Symphonia/pull/398) remained open.
I measured [its source][proposed] at `2ad3a4a10870` without running it.
Tokei 15 counted 10,752 Rust code lines after separating `#[cfg(test)]` items,
`tests.rs` modules and `test_vectors.rs`.
The separated code and the `tests/` tree totalled 8,902 lines.
This proposal covers more than the player's mono and stereo use and depends on `symphonia-core`.
For comparison,
[FFmpeg's native decoder][ffopus] has 4,984 C and header code lines in `libavcodec/opus`
counting the decoder objects and their local includes once.
That excludes shared services such as resampling.

For our own Rust Opus decoder I would budget about 10,000 production lines and 9,000 test lines.
That brings the central estimate to about 70,000 production lines and 99,000 including tests.
This is a scope estimate,
with no evaluation of a replacement decoder's quality.

[wrapper]: https://github.com/SpaceManiac/opus-rs/blob/31e8ba1ae8/src/lib.rs#L736-L754
[bindings]: https://github.com/DoumanAsh/opusic-sys/blob/4418f9110f/build.rs#L261-L266
[channels]: which-files-symphonia-refuses-and-ffmpeg-reads.md#codecs-symphonia-does-not-have-in-other-containers
[vectors]:
  which-files-symphonia-refuses-and-ffmpeg-reads.md#refusals-and-differences-that-are-not-refusals-of-valid-files
[placeholder]: https://github.com/Aquaticat/Symphonia/blob/bf59f2e/symphonia-codec-opus/README.md
[proposed]: https://github.com/jiztastamablastamarang/symphonia/tree/2ad3a4a10870/symphonia-codec-opus
[ffopus]: https://github.com/FFmpeg/FFmpeg/blob/n9.1/libavcodec/opus/Makefile#L4-L20

## What the maintenance record shows

The maintainer [asked for co-maintainers](https://github.com/pdeljanov/Symphonia/issues/203) in 2023.
[On 2026-11-28](https://github.com/pdeljanov/Symphonia/pull/635#issuecomment-7232487759)
he explained that he reviews changes against the standard and tests good and broken files by hand when possible.
He favoured maintaining new components separately until they mature and made no commitment to HE-AAC.
[The HE-AAC proposal](https://github.com/pdeljanov/Symphonia/pull/473) was open at the check.

I checked GitHub with `gh api` on 2026-12-31 and compared the result with the local Git history.

- The 2026 history through the December 5 tip of `main` had 128 commits.
  Philip Deljanov authored 90.
  I counted the author names in the commits endpoint and in `git log` over the same UTC dates.
- GitHub's `mergedBy` field attributed all 30 pull requests merged into `main` in 2026 to `pdeljanov`.
  The median time from opening to merge was 15.2 days.
  [The Ogg seek fix](https://github.com/pdeljanov/Symphonia/pull/548) took 114.7 days.
  The median excludes everything still open.
- Of 78 open non-draft pull requests targeting `main`,
  11 were at least 90 days old and 69 had no formal GitHub review.
  A review count misses comments,
  private discussions and manual testing.
  Even 22 of the 30 merged requests had no formal review.
  I paginated both states of `repos/pdeljanov/Symphonia/pulls`,
  filtered by base,
  state and dates and queried GraphQL for reviews and merge accounts.
  The counts exclude branches such as `rel-0.5` and `dev-0.6`.
- I also checked the ten most recently updated issues and ten most recently updated pull requests.
  The 2026 comments endpoint showed one owner comment among those issues and none among those requests.
  The visible closures in that sample were by the submitters.
  Seven of those ten requests were closed by the same submitter,
  so that sample is particularly unrepresentative.

This is active development with concentrated merge responsibility.
The [August release](https://github.com/pdeljanov/Symphonia/releases/tag/v0.6.1)
lacks [15 subsequent commits](https://github.com/pdeljanov/Symphonia/compare/v0.6.1...a0fded45fa47).
The player's pinned fork includes them all.

## What the fork buys

The [desktop](../../package/music-player/desktop-app/Cargo.toml) and
[Android](../../package/music-player/android-app/rust/Cargo.toml) manifests pin our fork.
[The comparison](https://github.com/Aquaticat/Symphonia/compare/a0fded45fa47...bf59f2eeb47f)
and `git rev-list --left-right --count a0fded45fa...bf59f2e` give zero upstream-only and 101 fork-only commits.
That includes merges,
formatting and test changes.
[The scheduled workflow][sync] tests and pushes when it finds new commits.
The December 29,
30 and [31](https://github.com/Aquaticat/Symphonia/actions/runs/52900853128) runs skipped both steps
according to each run's jobs endpoint.
They have yet to demonstrate a merge of a new upstream change.

[sync]:
  https://github.com/Aquaticat/Symphonia/blob/bf59f2e/.github/workflows/take-in-the-makers-newest-commits.yml#L28-L47

The fork can ship a local fix even if upstream never takes it.
It still leaves us responsible for unmerged fixes,
reviewing incoming changes and regression testing.
A rewrite brings the same responsibility for every line we replace.
If reliability is the objective,
the first useful investment is portable tests against player behaviour.
Those tests remain useful even if the fork stays.

## What has to move

In the pinned checkout,
Tokei 15 counted 48,002 Rust code lines in the `src/` trees of the 16 Symphonia packages in each app's `Cargo.lock`.
The count includes tests inside those trees,
tables and optional paths.
It excludes separate test trees.
Code size is a measure of scope only.

- The dedicated codec crates and FLAC and MP3 bundles account for 11,802 lines.
  The bundles include some format handling.
- Container readers account for 18,097.
- Core,
  common code,
  metadata and the top-level crate account for 18,103.

I searched tracked Rust files under each package's `src/` for `symphonia::` outside lines starting with `//`.
This found 58 files across the packages,
with 20 in desktop,
16 in Android,
3 in the true-peak package and 19 in File details.
That includes tests and misses callers behind re-exports.

- The [desktop source](../../package/music-player/desktop-app/src/decode.rs) and
  [Android source](../../package/music-player/android-app/rust/src/decode.rs)
  already deliver interleaved samples and accept seeks.
  Keep those interfaces stable while changing the reader.
  The [meter](../../package/music-player/truepeak-core/src/source.rs) can stay.
- Preserve the [desktop opening behaviour](../../package/music-player/desktop-app/src/decode_recognise.rs),
  [Android reads](../../package/music-player/android-app/rust/src/read_ahead_source.rs)
  and [picture limits and timing](../../package/music-player/truepeak-core/src/held_container.rs).
  An input can be arriving slowly or disappear while playing.
- Preserve [File details](../../package/audio-file-facts/core-rust/src/reading.rs),
  including raw tags,
  artwork descriptions and chapters.
  [The peak cache](../../package/music-player/truepeak-core/src/decoder_lock_hash.rs)
  must notice changes to every replacement decoder.
  The [player decisions](../../package/music-player/design/decisions.md) cover these behaviours.
- The [HE-AAC probe](what-it-would-take-to-rewrite-ffmpeg-in-rust.md#what-worked) kept Symphonia's MP4 reader.
  [The decoder itself](https://github.com/StayBlue/aac-decoder/blob/feca20a07ce9/README.md#usage)
  accepts raw packets from another reader.
  The probe established no replacement for finding those packets,
  seeking or trimming them.

## How the estimates were built

For integration with existing Rust libraries I would allocate engineering time as follows.

- 4 to 8 weeks for both apps' input and output interfaces and portable comparison tests.
- 8 to 16 weeks for container selection,
  packet timing,
  gapless trimming,
  seeking and recovery.
- 6 to 12 weeks for codec integration,
  including HE-AAC and keeping Opus working.
- 3 to 6 weeks for File details,
  metadata and peak cache changes.
- 4 to 8 weeks for compatibility tests on real files and all target systems and removing the old paths.

That totals 25 to 50 engineer-weeks.
A missing format,
unsuitable licence or decoder that cannot handle the player's input model could increase this.
I have not run these checks on a full replacement stack.
The [previous FFmpeg experiment](the-player-with-ffmpeg-next-in-place-of-symphonia-size-and-speed.md)
measured a different scope that retains FFmpeg's C implementation.

For an independent implementation I would allocate 12 to 24 engineer-months each to codecs and container readers,
6 to 12 to common interfaces and metadata and 6 to 12 to integration and verification.
The ranges reflect engineering judgement.
They exclude unrelated Symphonia formats,
general public API compatibility and ongoing maintenance.

## The first useful comparison

For the first reader comparison after the Opus change,
use Matroska and WebM carrying Opus.
Keep the same Rust Opus decoder on both sides to isolate the reader.
Compare playback from the start with playback after a seek,
the first and last samples,
the peak and File details.
Test inputs with missing durations and an index pointing inside a cluster.
A player-level test must be able to expose the old errors before it can establish parity.

The [real-library comparison][audit]
found wrong times after seeking in five of six files.
The fork brought all twelve jumps within one millisecond.
A diff of Rust files between the checked revisions added 110 `#[test]` lines,
including 67 in Matroska and 23 in MP4.
The [reader comparison](#reader-comparison-2026-12-31t044800-0500) checked those declarations against the tests run.

[audit]: ../audit/music-player-songs-of-a-real-library-decoded-like-ffmpeg-2026-12-28.md#two-faults-this-found

## Reader comparison, 2026-12-31T04:48:00-05:00

Codex ran the fork's added Matroska and MP4 checks as an external Rust consumer on Linux.
No owner review or implementation decision was recorded.
The consumer called the public readers directly and used the same inputs and assertions in each run.

- The player's fork at `bf59f2eeb47f` passed 66 of 66 Matroska checks and 23 of 23 MP4 checks.
- Upstream `main` at `a0fded45fa47` passed 6 of 66 and 4 of 23 respectively.
- Release `v0.6.1` at `ee35874b571a` passed the same 10 tests as upstream `main`.
  I compared outcomes by test name and checked that none were missing or skipped.

These cases deliberately target **what the fork changed**.
The 79 failures on each upstream revision show which checks distinguish the readers.
Several can fail because of the same behaviour.
They do not measure the failure rate of files in a library.

### Examples of what changed

- In the [Matroska seek case][seek],
  both upstream revisions reported “asked for 2500,
  landed at 3000” in millisecond units.
  The fork landed at or before the request within 10 milliseconds and kept the subsequent timestamps in order.
- In the [Opus delay case][delay],
  upstream returned `None` where the fork reported the 312 samples of delay specified by the file.
- In the [MP4 edit list case][edit],
  upstream returned `None` for the leading delay.
  The fork reported 2,000 and exposed 6,000 frames after trimming.

[seek]: https://github.com/Aquaticat/Symphonia/blob/bf59f2e/symphonia-format-mkv/src/demuxer_tests.rs#L414-L434
[delay]: https://github.com/Aquaticat/Symphonia/blob/bf59f2e/symphonia-format-mkv/tests/opus_trimming.rs#L98-L103
[edit]: https://github.com/Aquaticat/Symphonia/blob/bf59f2e/symphonia-format-isomp4/src/demuxer.rs#L1739-L1759

### How to repeat the comparison

1.  Extract each revision with `git archive` in a separate disposable directory.
    Limit the workspace members to `symphonia-core`,
    `symphonia-common`,
    `symphonia-metadata`,
    `symphonia-format-mkv` and `symphonia-format-isomp4`.
    Leave the implementation sources unchanged.
2.  In the fork run `cargo nextest run --offline --package symphonia-format-mkv --package symphonia-format-isomp4`.
    All 93 passed,
    including the 90 added test names and the existing tests of element IDs and variable-length integers.
3.  Create a separate Rust 2024 consumer for each revision.
    Use path dependencies on that revision's core and both readers.
    In `tests/public.rs` put the following fork tests in separate modules.
    Replace imports from `super` with `symphonia_format_mkv::MkvReader` and `symphonia_format_isomp4::IsoMp4Reader`.
    - Take the contents of `mod tests` in each reader's `src/demuxer.rs`.
    - Take the files in `symphonia-format-mkv/tests/`.
    - Take `symphonia-format-mkv/src/demuxer_tests.rs` except
      `a_seek_near_the_end_holds_only_frames_between_sound_frames`.
      It reads the private test counter `held_frames_peak()` and passed in the fork's own run.
4.  Run `cargo nextest run --offline --status-level pass --no-fail-fast` in each consumer.
    The test sources were byte-identical.
    The release lockfile had one extra dependency edge to `symphonia-metadata` and the same package versions.

These are reader checks.
Another library would need its packet,
time and error types mapped to equivalent expectations.
They do not exercise the player UI,
decoding to samples,
peak measurement or Android.
The private queue check would need a separate measurement of memory held during a seek.

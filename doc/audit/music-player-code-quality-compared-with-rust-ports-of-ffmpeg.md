# Music Player code quality compared with Rust ports of FFmpeg

## MP4 timing and decoding, 2026-12-31T05:32:31-05:00

Codex reviewed the [direct ports](../planning/music-player-without-symphonia.md#direct-examples)
against the player's Rust code and our changes in the pinned Symphonia fork.
The owner clarified “I meant more in the line of code quality.”
No implementation change or adoption decision was requested.

**The strongest ports match our work on specific problems and do some things better.**
I would take Wedeo's distinction between time domains and Rustmpeg's packet comparisons.
Our clearest advantage is explaining and testing what a listener should hear at the start and end of a song.
Our clearest weakness is duplicating the surrounding playback logic across platforms.

This is a source review of the MP4 path,
with Opus as a check on the player's shared design.
I read the implementations and associated tests.
I timed Oxmpeg's edit-list routine in isolation.
I deliberately left full application benchmarks out because the review compares specific code paths.
The [fork test results](../planning/music-player-without-symphonia.md#reader-comparison-2026-12-31t044800-0500)
cover our reader and upstream Symphonia only.

## The same question for each reader

An MP4 file can describe which part of the recorded sound should play.
A good implementation makes the units explicit,
defines what happens when timing information conflicts and tests the resulting boundaries.

- **Our fork** [compares the edit list with the sample counts in the `iTunSMPB` tag][determine].
  If the start and end agree to within one tick of the movie clock,
  the exact sample counts win.
  [Tests cover agreement and disagreement][tick].
  This policy is narrow.
  It [warns and ignores lists with multiple nonempty edits][reject].
  The [desktop][desktop-end] and [Android][android-end] checks compare sample rate,
  channels and exact length with WAV.
  An equal length alone cannot prove that the samples are right.
- **Wedeo** makes [coded time and presentation time different Rust types][times].
  Its [conversion functions][map] make the direction explicit.
  A [test maps both ways across separate intervals][round].
  This is stronger than our [frame and tick conversions][units] where either argument can be an `i64`.
  It is evidence about the timeline API only.
- **FFmpeg Safe PoC** isolates calls to FFmpeg behind a [replaceable interface][shim].
  A [metadata test][tag] checks both the recorded delay and the tag passed to the caller.
  Its [index module][alloc] explains why even allocation sizes follow C behaviour.
  This is careful compatibility work.
  Its [index rebuild][index] also carries the complexity of FFmpeg's mutable stream state.
- **Rustmpeg** [checks packet timestamps, duration, flags and leading and trailing cuts][packet]
  against recorded `ffprobe` output.
  That localises errors before a track-length test would see them.
  Its [`mov_fix_index`][rebuild] spans lines 2877 to 3140 and updates several related fields in place.
  I find our split between parsing,
  deciding the trim and applying it easier to review.
  The port handles a broader set of edits.
- **Oxmpeg** [bounds the entry count by what fits in the edit list][limit]
  and [tests a partial cut of 144 samples][partial].
  Its [`apply_edit_list`][ranges] scans all kept ranges for each sample-table entry.
  That is easy to follow and costs the product of the two counts.
  The [timing check](#oxmpeg-edit-list-timing-2026-12-31t053608-0500) found a cost for long lists.
- **ffmpeg_rs** [reads the whole input into memory during header parsing][whole]
  and prefers the video track when both video and audio are supported.
  That design is a poor fit for a player opening long files from remote drives.
  Its [AAC check][len] accepts a nonempty [byte buffer][payload] up to 4,096 bytes shorter than the reference,
  with no upper length bound or content comparison in that assertion.
  The neighbouring FLAC check compares the bytes exactly.

## Oxmpeg edit-list timing, 2026-12-31T05:36:08-05:00

Codex measured the [non-fragmented MP4 audio path][caller] on Linux x86-64.
An edit tells the player which interval of recorded audio to keep.
The one-edit case took a median 0.018 ms for four minutes of audio.
Splitting the same interval into 256 edits raised this to 1.19 ms.
All eight tracked MP4 and M4A fixtures in
[`desktop-app/fixture`](../../package/music-player/desktop-app/fixture/) showed
`track[0].edit_count = 1` in `ffprobe -loglevel trace`.
That is a check on our fixtures only.
I would treat long lists as a scaling concern.
There is no evidence here of a playback problem for those fixtures.

### Measurement

I copied [`apply_edit_list`][ranges] and [its helpers][scale] from Oxmpeg `a89856e` into an isolated Rust test,
verified that the function bodies matched the source and used the original sample and edit structures.
`cargo nextest run --release --offline` passed `same_audio_split_into_more_edits`.
The test timed only the trim calculation on synthetic packet indexes.
It excluded file reading,
sample decoding and all other application work.

At 48,000 Hz and 1,024 samples per packet,
as in the full packets of `tone.aac.m4a`,
the four-minute index had 11,250 packets and the hour-long one had 168,750.
The test kept the same audio,
trimming 256 samples from the start and 144 from the end.
Interior edit boundaries fell on packet boundaries.
Every call was checked against the expected start and end trim for every packet.

After warming each input,
I ran nine rounds in one binary,
rotating the order of the edit counts.
Each timed call immediately followed a timed one-edit control.
The [raw observations](oxmpeg-mp4-edit-list-timing-2026-12-31.csv) give both times in nanoseconds.
Ratios are the median and range of the within-pair ratios.

- Four minutes,
  one edit repeated,
  1.00× (0.82 to 1.09).
  Eight edits took 2.85× (2.51 to 3.18),
  64 took 17.16× (16.74 to 20.85) and 256 took 67.26× (61.36 to 70.28).
- One hour,
  one edit repeated,
  0.98× (0.97 to 1.11).
  Eight edits took 2.83× (1.63 to 3.08),
  64 took 16.42× (13.21 to 16.87) and 256 took 62.21× (61.55 to 64.19).
  For the 256-edit pairs the median times were 0.268 ms for the control and 16.79 ms for the split interval.

[caller]: https://github.com/hakergeniusz/oxmpeg/blob/a89856e/formats/oxmpeg-format-mp4/src/demuxer.rs#L743-L763
[scale]: https://github.com/hakergeniusz/oxmpeg/blob/a89856e/formats/oxmpeg-format-mp4/src/demuxer.rs#L2732-L2774

## Warning for our code

The [desktop Opus packet loop][desk-opus] and [Android Opus packet loop][phone-opus] are identical
after removing empty lines and lines starting with `//`,
then collapsing whitespace.
I compared the complete `decode_next_raw` definitions in order.
All 58 retained lines match.
The [shared core plan](../planning/music-player-shared-truepeak-core.md#stage-decoder-sharing)
deliberately separated peak measurement first.
That made sense for the original extraction and now leaves two copies to keep in sync.

The [shared sample trimming rule][trim] already cuts overlapping delays only once,
with [tests for overlap and packet boundaries][trim-test].
The analogous improvement is to share the packet loop and leave the file-opening and lifecycle code in each app.
That removes a place where seeking and peak measurement can diverge after a change.

[desktop-end]: ../../package/music-player/desktop-app/src/decode_tests.rs#L297-L321
[android-end]: ../../package/music-player/android-app/rust/src/decode_tests.rs#L333-L354
[units]: ../../package/music-player/truepeak-core/src/held_container.rs#L159-L193
[desk-opus]: ../../package/music-player/desktop-app/src/opus.rs#L332-L527
[phone-opus]: ../../package/music-player/android-app/rust/src/opus.rs#L384-L591
[trim]: ../../package/music-player/truepeak-core/src/pcm_conversion.rs#L39-L60
[trim-test]: ../../package/music-player/truepeak-core/src/pcm_conversion_tests.rs#L25-L92
[alloc]: https://github.com/GhalebDweikat/ffmpeg-safe-poc/blob/72a7756/rust/mov-demux-core/src/index.rs#L1-L11
[whole]: https://github.com/YoungHaKim7/ffmpeg_rs/blob/d5284a0/src/format/mov.rs#L656-L700
[determine]: https://github.com/Aquaticat/Symphonia/blob/bf59f2e/symphonia-format-isomp4/src/demuxer.rs#L314-L351
[times]: https://github.com/sharifhsn/wedeo/blob/bc13bd4/crates/wedeo-graph/src/timeline.rs#L8-L16
[ranges]: https://github.com/hakergeniusz/oxmpeg/blob/a89856e/formats/oxmpeg-format-mp4/src/demuxer.rs#L2830-L2873
[partial]: https://github.com/hakergeniusz/oxmpeg/blob/a89856e/formats/oxmpeg-format-mp4/src/demuxer.rs#L3797-L3815
[packet]:
  https://github.com/Yashhh999/rustmpeg/blob/48557f0/crates/rustmpeg-formats-mp4/tests/oracle_mov_extra7.rs#L140-L172
[rebuild]: https://github.com/Yashhh999/rustmpeg/blob/48557f0/crates/rustmpeg-formats-mp4/src/demux.rs#L2874-L3140
[map]: https://github.com/sharifhsn/wedeo/blob/bc13bd4/crates/wedeo-graph/src/timeline.rs#L200-L246
[len]: https://github.com/YoungHaKim7/ffmpeg_rs/blob/d5284a0/tests/golden.rs#L1586-L1629
[limit]: https://github.com/hakergeniusz/oxmpeg/blob/a89856e/formats/oxmpeg-format-mp4/src/boxes.rs#L1071-L1099
[index]: https://github.com/GhalebDweikat/ffmpeg-safe-poc/blob/72a7756/rust/mov-demux-core/src/index.rs#L643-L869
[tick]: https://github.com/Aquaticat/Symphonia/blob/bf59f2e/symphonia-format-isomp4/src/demuxer.rs#L2025-L2070
[payload]: https://github.com/YoungHaKim7/ffmpeg_rs/blob/d5284a0/tests/golden.rs#L957-L961
[shim]: https://github.com/GhalebDweikat/ffmpeg-safe-poc/blob/72a7756/rust/mov-demux-core/src/io.rs#L536-L554
[tag]: https://github.com/GhalebDweikat/ffmpeg-safe-poc/blob/72a7756/rust/mov-demux-core/src/tests2.rs#L908-L928
[round]: https://github.com/sharifhsn/wedeo/blob/bc13bd4/crates/wedeo-graph/src/lib.rs#L549-L575
[reject]: https://github.com/Aquaticat/Symphonia/blob/bf59f2e/symphonia-format-isomp4/src/demuxer.rs#L208-L247

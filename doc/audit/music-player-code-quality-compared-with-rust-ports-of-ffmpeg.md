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
I did not run the ports or compare whole repositories.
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
  I did not measure a slowdown.
- **ffmpeg_rs** [reads the whole input into memory during header parsing][whole]
  and prefers the video track when both video and audio are supported.
  That design is a poor fit for a player opening long files from remote drives.
  Its [AAC check][len] accepts a nonempty [byte buffer][payload] up to 4,096 bytes shorter than the reference,
  with no upper length bound or content comparison in that assertion.
  The neighbouring FLAC check compares the bytes exactly.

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

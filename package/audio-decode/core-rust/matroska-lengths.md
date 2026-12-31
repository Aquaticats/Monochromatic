# Matroska and WebM sample counts, 2026-12-31T11:10:39-05:00

The [shared reader](src/matroska_timing.rs) preserved the audible start and end on every playable input.
All 26 count differences in the [saved comparison](fixture-audit-counts-2026-12-31.tsv)
come from removing encoder delay or padding the previous player left in the output.
Codex checked the working tree at `ef423eb3ad9` for [D202](../../music-player/design/decisions.md).
The owner has not reviewed this revision.

## Where the counts changed

One frame contains a sample for every channel.
The saved comparison counts individual samples.
Across the 11 player and 15 generated files with different counts,
the new output excludes 14,448 frames or 24,844 individual samples.
The [fixture generator](fixture-audit.md#reproduce-the-comparison) includes variants of the same recording.

- Opus removed 24 extra frames at the end of each affected file.
  At 48 kHz the 13,500,000 ns end padding spans 648 frames.
  The [previous path](../core-rust.bench/src/previous_player.rs) trimmed 13 whole milliseconds,
  or 624 frames.
  Both readers removed the initial 312 frames.
  The 2.5 ms packet control had 120 frames of delay and no end padding.
  Both returned 14,400 frames there.
- AAC removed 1,024 leading frames.
  The trailing counts were 768 for `cues-aac.mka`,
  zero for `halves-aac.mka`,
  164 for `seek.mka` and 960 for both generated AAC files.
- Vorbis already omitted the initial 128 frames in the previous player.
  The shared reader also removed 508 trailing frames in `first-sound.mkv`
  and 512 in each generated Vorbis file.
- MP2 removed 481 leading and 95 trailing frames.
  MP3 removed 1,105 leading and 623 trailing frames.
  Each returned the original 14,400 frames.

## How the alignment was checked

The Nextest consumer decoded the first audio track of all 36 playable inputs from memory.
Complete and held access returned identical samples.
The other eight rows yielded no audio for comparison.
The FFmpeg `n9.1` reference used `-map 0:a:0 -codec:a pcm_f32le -f f32le`,
with `-codec:a libopus -request_sample_fmt flt` for Opus and `-codec:a mp2float` for MP2 before `-i`.
For wrapped inputs only FFmpeg received the extracted container,
verified byte for byte against the corresponding player fixture.

An independent parser read each track's `CodecDelay` and final block's `DiscardPadding` in nanoseconds.
Rounding each to the nearest frame and trimming FFmpeg's `-flags2 +skip_manual` output
reproduced its ordinary output exactly.
All 2,424 input block timestamps were within one millisecond tick of the accumulated untrimmed sample clock.
All 2,415 nonempty output chunk lengths matched `ffprobe -show_frames`,
including the complete packets in `unfinished-matroska.mka`.

The maximum absolute error across 2,845,932 samples was below `2.76e-7` against FFmpeg
and below `6.19e-7` against the [previous decoder](../core-rust.bench/src/matroska_tests.rs)
after the stated trims.
Generated lossless PCM,
ALAC and FLAC matched the [source](../../music-player/desktop-app/fixture/tone.wav) exactly.
In the first and last 20 ms of every input,
the unshifted comparison had lower root mean square error than either one-frame shift.
Deleting one frame a third of the way through and duplicating another two thirds through
kept the length unchanged but raised the peak error above `0.0048` in every file.
The comparison found no missing or repeated audio.

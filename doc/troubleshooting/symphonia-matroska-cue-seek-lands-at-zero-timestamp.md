# symphonia 0.6.1 lands a Matroska cue seek at a wrong place

Note added 2026-12-27 (**Written by Claude**):
mended in our fork:
its `main` seeks back in Matroska files with and without cues,
so `prepare_retry` and `reopen_matroska_for_another_try` are gone;
the makers' version still has it.

## What happens

A seek into a Matroska or WebM file whose matching cue point has a nonzero time lands after the place asked for,
or decodes a mix of packets from a later cluster and from the start,
also after a retry.
Files without `CueRelativePosition` seek rightly.
It was met by `every_place_in_halves_aac_lands_on_its_tone`
(`package/music-player/desktop-app/src/decode_seek_tests.rs`,
fixture `halves-aac.mka`):
places in the first cluster played their 440 Hz tone,
while places in later clusters measured about 583 Hz,
a mix of one packet from the next cluster and packets from the start.

## Why

In `symphonia-format-mkv` 0.6.1,
the cue point is chosen rightly:
the time bases are reduced,
so `try_into_matroska_ticks` multiplies by one for ordinary files and both sides are milliseconds.
When the cue point has a `CueRelativePosition` (ffmpeg writes it),
the reader jumps past the cluster's `Timestamp` element and takes `CueTime.into_segment_ticks()`,
which divides milliseconds by 1,000,000.
The cued cluster gets times near zero,
it is skipped,
and the seek lands on the first frame of the next cluster.
`self.frames` is not cleared by a seek,
and `seek_track_by_ts_forward` looks there first.
So the next try,
further back,
answers with the frame left from the late landing,
and `next_packet` hands it out before the new place.
Without `CueRelativePosition` the cluster's `Timestamp` element is read and the landing is right.

The makers know it:
upstream issue 568 is open,
and pull request 662 has been open since 2026-12-12 with exactly these two changes.
Nothing was reported or commented by us.

## Workaround

Both apps' `seek_format` in `decode_seek.rs` call `format.seek`;
`seek_to_before_the_place` in `truepeak-core/src/seek_to_the_place.rs` retries from further back with a doubling step.
A reader is no longer opened again before a retry;
the fork's `main` lands at or before the place and drops its queued frames itself.

On the 9,988,371,110-byte film on an imitated 2 MB/s drive with 20 ms per read,
a jump to its middle took 451 reads,
15,041,536 bytes and 16,882 ms until sound from the file,
and 116 reads,
15,204,352 bytes and 9,963 ms from the held file.
The shared tests in `truepeak-core/src/held_container_seek_tests.rs` cover places in the first cluster,
at a cue,
just before one,
in the last cluster and after the end,
the same without cues and without `CueRelativePosition`,
a laced block,
and a counting test that a middle seek reads only a few clusters,
as a relation to the file's own cluster size (red with the earlier reading from the start).

Our fork's `main` seeks Matroska correctly now,
so the retry reopen left both apps and the shared helper and its tests are gone;
`every_place_in_halves_aac_lands_on_its_tone` passes without them.

# symphonia 0.6.1 lands a Matroska cue seek at a wrong place

## What happens

A seek into a Matroska or WebM file whose matching cue point has a nonzero time
lands after the place asked for,
or decodes a mix of packets from a later cluster and from the start,
also after a retry.
It was met by `every_place_in_halves_aac_lands_on_its_tone`
(`package/music-player/desktop-app/src/decode_seek_tests.rs`,
fixture `halves-aac.mka`):
places in the first cluster played their 440 Hz tone,
while places in later clusters all measured about 583 Hz,
a mix of one packet from the next cluster and packets from the start.

## Why

In `symphonia-format-mkv` 0.6.1,
`seek_track_by_ts` turns the chosen cue point's time into Segment ticks by
`MatroskaTicks::into_segment_ticks`.
That divides a raw cue time (already in Segment ticks,
milliseconds) by the
nanoseconds in one tick (1,000,000),
so every cue time below 1,000 seconds becomes zero.
The first cluster read after the cue therefore has timestamps near zero.
Its packets do not reach a later requested time,
so `seek_track_by_ts_forward` reads on to the next cluster and lands after the
requested place.
A further retry then sees the frames left from that later cluster at the front
of the packet queue,
returns one of them,
and the decoder mixes it with the cluster read next.

## Workaround

Both apps' `seek_format` in `decode_seek.rs` read a Matroska file from its start
to the packet just before the requested place,
keeping the last packet before it for the decoder's queue,
instead of calling `format.seek` on it.
The reader is reopened at its start first.
Remove the branch when a symphonia release seeks Matroska correctly:
take it out and `every_place_in_halves_aac_lands_on_its_tone` still passes.
No upstream report was filed.

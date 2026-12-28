# Symphonia 0.6.1 gives blocks the wrong times after a jump to a cue inside a Matroska cluster

**Written by Claude** on 2026-12-28.

The fork [`Aquaticat/Symphonia`](https://github.com/Aquaticat/Symphonia) mends this fault on its `main`,
in the merge whose subject is `Merge the mend of times after a jump into the middle of a cluster.`
([D195](../../package/music-player/design/decisions.md)).
Symphonia release 0.6.1 and the makers' `main` at commit `a0fded45fa47152393f544ce1a65fa56c9b3a46a` still have it.

## Symptom

After a seek in a Matroska or WebM file whose chosen cue carries a `CueRelativePosition`,
every block from that place to the next cluster gets a time that is too late by the distance between the cluster's
timestamp and the cue point's timestamp.
Blocks state their times relative to their cluster,
so when the cue points at a picture or block inside the cluster,
all following blocks in that cluster carry that error.
On a film the cue points to a picture that may lie anywhere in its cluster,
so the error can be as long as a cluster lasts.
When the time is too late,
a consumer that drops sound up to the place asked for drops too little and starts too early.
A file whose cues have no relative position reads the cluster's `Timestamp` element next and gets the right times,
as [the Matroska cue seek page](symphonia-matroska-cue-seek-lands-at-zero-timestamp.md) records.

Measured by the coordinating session on 2026-12-28 on six Opus files in WebM and Matroska from files of a real library:
five had packets after a jump with other times than in reading from the start;
a jump to the middle or the first quarter landed between 96 samples too late and 624 samples too early
(2 and 13 ms) at 48 kHz.
The sixth file,
whose cues agree with its clusters,
had equal times and landed within one tick.
Before the measurement nobody had noticed.

## Root cause

In `symphonia-format-mkv` 0.6.1,
`MkvReader::seek_track_by_ts` takes the time of the chosen cue point for the timestamp of its cluster
at [`symphonia-format-mkv/src/demuxer.rs:440-457`][cue-seek-061]:

```rust
// symphonia-format-mkv-0.6.1/src/demuxer.rs:440-457
            // Convert the cue point's timestamp (Matroska ticks) into Segment ticks for the cluster
            // state.
            let timestamp = target_cue_point.time.into_segment_ticks(
                self.media_info.time_base.expect("media info time base always populated"),
            );

            // Update the current cluster metadata.
            self.current_cluster =
                Some(ClusterState { timestamp: Some(timestamp), start: cluster.pos() });

            // Descend into the cluster element.
            self.iter.push_element()?;

            // If a cluster relative position is available, seek to the exact simple block or
            // block group element.
            if let Some(cluster_rel_pos) = target_cue_point.positions.cluster_rel_pos {
                self.iter.seek_to_child(cluster_rel_pos)?;
            }
```

The `CuePointElement::time` field that becomes `target_cue_point.time` is the time of the cued block,
which may lie anywhere in the cluster.
`self.iter.seek_to_child(cluster_rel_pos)` then jumps the iterator past the cluster's `Timestamp` element,
straight to the cued block or block group.
Without a relative position the next `next_header` answers the `Timestamp` element,
and its arm updates the cluster state at [`symphonia-format-mkv/src/demuxer.rs:495-503`][cluster-timestamp-061]:

```rust
// symphonia-format-mkv-0.6.1/src/demuxer.rs:495-503
                    MkvElement::Timestamp => {
                        // Cluster timestamp element.
                        match self.current_cluster.as_mut() {
                            Some(cc) => {
                                cc.timestamp = self.iter.read_u64()?.map(SegmentTicks::from)
                            }
                            _ => log::warn!("expected to have cluster"),
                        }
                    }
```

With the relative-position jump that `Timestamp` element is skipped,
so `current_cluster.timestamp` stays at the cue point's time.
Every `SimpleBlock` or `BlockGroup` then takes `cluster.timestamp` as `cluster_ts`
and passes it to `extract_frames` at [`symphonia-format-mkv/src/demuxer.rs:512-535`][cluster-ts-use-061]:

```rust
// symphonia-format-mkv-0.6.1/src/demuxer.rs:512-535
                        // Get the cluster timestamp.
                        let Some(cluster_ts) = cluster.timestamp
                        else {
                            log::warn!("missing cluster timestamp");
                            return Ok(true);
                        };

                        // Get block data and duration.
                        let (data, duration) = match block_type {
                            MkvElement::SimpleBlock => (self.iter.read_binary()?, None),
                            MkvElement::BlockGroup => {
                                let group = self.iter.read_master_element::<BlockGroupElement>()?;
                                (group.data, group.duration)
                            }
                            _ => unreachable!(),
                        };

                        // Extract frames.
                        if !extract_frames(
                            &data,
                            duration,
                            cluster_ts,
                            &self.track_states,
                            &mut self.frames,
                        )? {
                            warn!("pts for block is too large");
                            return Ok(false);
                        }
```

`calculate_block_pts` adds the block's relative time to that cluster timestamp
at [`symphonia-format-mkv/src/lacing.rs:86-99`][block-pts-061]:

```rust
// symphonia-format-mkv-0.6.1/src/lacing.rs:86-99
/// Calculate the PTS of a block. This is the PTS of the first frame in the block.
fn calculate_block_pts(
    cluster_ts: SegmentTicks,
    block_rel_ts: SignedTrackTicks,
    track: &TrackState,
) -> Option<SignedTrackTicks> {
    // Convert the cluster timestamp into Track ticks from Segment ticks.
    let cluster_ts = cluster_ts.into_track_ticks(track.track_timestamp_scale).try_into_signed()?;

    cluster_ts.checked_add(block_rel_ts).and_then(|ts| {
        // Codec delay must be converted into Track ticks from Matroska ticks.
        let codec_delay = track.codec_delay.into_track_ticks(track.track_time_base);
        ts.checked_sub_unsigned(codec_delay)
    })
}
```

So every frame in a block after the cued place starts by its relative time from the cue's time instead of from
the cluster's time.
The makers' `main` at `a0fded45fa47152393f544ce1a65fa56c9b3a46a` has the same lines:
[cue seek][cue-seek-main],
[cluster timestamp update][cluster-timestamp-main],
[cluster timestamp use][cluster-ts-use-main],
and [block timestamp addition][block-pts-main].

### What came before 8c2e951

`git log -S` on the line that stores `ClusterState { timestamp: Some(timestamp), .. }` names commit
[`8c2e951b8d06fa8b6f7d0ac14abd9127384995d9`][commit-8c2e951],
`mkv: Rework timestamps using new-types.`,
of 2026-05-05,
which replaced the raw `u64` timestamp types with the new timestamp types,
including `target_cue_point.time.into_segment_ticks(...)`.
The version before that commit had the same fault.
At its parent commit `fc02501e852af1de971982ae41d9e41b9ae14696`,
`seek_track_by_ts` stored the cue time directly as the cluster timestamp at
[`symphonia-format-mkv/src/demuxer.rs:420-421`][pre-cue-seek]:

```rust
// symphonia-format-mkv at fc02501e852af1de971982ae41d9e41b9ae14696, demuxer.rs:420-421
            self.current_cluster =
                Some(ClusterState { timestamp: Some(target_cue_point.time), start: cluster.pos() });
```

The cluster's `Timestamp` element overwrote the same `u64` field at
[`symphonia-format-mkv/src/demuxer.rs:468-471`][pre-cluster-timestamp]:

```rust
// symphonia-format-mkv at fc02501e852af1de971982ae41d9e41b9ae14696, demuxer.rs:468-471
                    MkvElement::Timestamp => {
                        // Cluster timestamp element.
                        match self.current_cluster.as_mut() {
                            Some(cc) => cc.timestamp = self.iter.read_u64()?,
                            _ => log::warn!("expected to have cluster"),
                        }
                    }
```

`CuePointElement::time` was a bare `u64` documented as time in segment ticks at
[`symphonia-format-mkv/src/segment.rs:800-804`][pre-cue-time],
and the same relative-position jump skipped the cluster's `Timestamp` element,
so the wrong cluster time and the later block times had the same offset.
Only what was read at that parent commit is stated here.

## Verification

The code of Symphonia 0.6.1 at tag `v0.6.1`
(commit `ee35874b571a35a9a6e15d3bc9a3aaf8f11fbeee`) and of the makers' `main` at `a0fded45fa47152393f544ce1a65fa56c9b3a46a`
was read on 2026-12-28;
neither was built or run here.
The fork's `main` carries the mend,
in the merge whose subject is `Merge the mend of times after a jump into the middle of a cluster.`
The fork's test in `symphonia-format-mkv/src/demuxer_tests.rs` is
`frames_after_a_cue_inside_a_cluster_have_their_own_times`.
The coordinating session ran it on a rented machine on 2026-12-28:
green with the mend and red with the mend's one-line change removed,
where it panicked with `asked for 2500, landed at 3000`
(recorded in `~/temp/agent/music-player-start-level-integration-2026-12-22/keep/linter-on-rented-machines/fork-y.out`).
The invented test file's cues point at the block in the middle of each cluster.

The measured files came from the coordinating session's run on 2026-12-28:
six Opus files in WebM and Matroska from files of a real library,
five with changed times after a jump,
between 96 samples too late and 624 samples too early (2 and 13 ms) at 48 kHz,
and the sixth equal within one tick.

## Verified workarounds

None were run in this session.

## Workarounds not tried

### Decode with FFmpeg

Not tried in this session.
A user of Symphonia 0.6.1 can decode the file through FFmpeg,
or convert its audio to a container without Matroska cues.
Tradeoff:
decoding through FFmpeg at playback time adds an external process and bypasses Symphonia,
and converting makes a new file that loses the original container,
may drop video unless it is mapped,
and changes the Matroska cue layout.

## What does not work

- Retrying the same seek in the same cluster:
  the next attempt selects the same cue and skips the same `Timestamp` element again,
  so the times stay at the cue's time.
- Expecting a later block's timestamp to correct itself before the next cluster:
  `current_cluster.timestamp` is set only when a `Timestamp` element is read,
  and the relative-position jump skipped it.
- A file without `CueRelativePosition`:
  it is not this fault;
  the cluster `Timestamp` element is read before the blocks and corrects the cluster state.
- Hoping [the Matroska cue seek page](symphonia-matroska-cue-seek-lands-at-zero-timestamp.md) covers this:
  that page records the separate `CueTime` scale and queued-frame faults on 0.6.1,
  not the choice of the cue time as the cluster timestamp.

## Upstream filing decision

`.out-of-scope/` has no exemption for Symphonia or Matroska (checked 2026-12-28).
Symphonia's `CONTRIBUTING.md` forbids AI-written communications at [line 74][contributing],
including issue and comment text,
and takes no whole pull requests;
the owner writes reports in the owner's own words,
and issue [#7330](https://github.com/Aquaticats/Monochromatic/issues/7330) of this repository collects them.
This page therefore delivers facts only and drafts no issue text,
and nothing was posted anywhere.
A read-only search of the makers' tracker on 2026-12-28 with `CueRelativePosition`,
`cluster timestamp seek`,
`mkv seek timestamps wrong`,
and `mkv pts wrong after seek` found open issue [#568](https://github.com/pdeljanov/Symphonia/issues/568),
`mkv: seek with CueRelativePosition treats CueTime as nanoseconds; queued frames not cleared on seek`,
and open pull request [#662](https://github.com/pdeljanov/Symphonia/pull/662),
`mkv: Handle CueTime as segment ticks on cue-relative seek`,
which are the earlier cue-time and queued-frame faults recorded on
[the Matroska cue seek page](symphonia-matroska-cue-seek-lands-at-zero-timestamp.md);
no issue or pull request was found for this cluster-timestamp fault.
The makers' `main` at `a0fded45fa47152393f544ce1a65fa56c9b3a46a` still has it.

[cue-seek-061]: https://github.com/pdeljanov/Symphonia/blob/ee35874b571a35a9a6e15d3bc9a3aaf8f11fbeee/symphonia-format-mkv/src/demuxer.rs#L440-L457
[cluster-timestamp-061]: https://github.com/pdeljanov/Symphonia/blob/ee35874b571a35a9a6e15d3bc9a3aaf8f11fbeee/symphonia-format-mkv/src/demuxer.rs#L495-L503
[cluster-ts-use-061]: https://github.com/pdeljanov/Symphonia/blob/ee35874b571a35a9a6e15d3bc9a3aaf8f11fbeee/symphonia-format-mkv/src/demuxer.rs#L512-L535
[block-pts-061]: https://github.com/pdeljanov/Symphonia/blob/ee35874b571a35a9a6e15d3bc9a3aaf8f11fbeee/symphonia-format-mkv/src/lacing.rs#L86-L99
[commit-8c2e951]: https://github.com/pdeljanov/Symphonia/commit/8c2e951b8d06fa8b6f7d0ac14abd9127384995d9
[pre-cue-seek]: https://github.com/pdeljanov/Symphonia/blob/fc02501e852af1de971982ae41d9e41b9ae14696/symphonia-format-mkv/src/demuxer.rs#L420-L421
[pre-cluster-timestamp]: https://github.com/pdeljanov/Symphonia/blob/fc02501e852af1de971982ae41d9e41b9ae14696/symphonia-format-mkv/src/demuxer.rs#L468-L471
[pre-cue-time]: https://github.com/pdeljanov/Symphonia/blob/fc02501e852af1de971982ae41d9e41b9ae14696/symphonia-format-mkv/src/segment.rs#L800-L804
[cue-seek-main]: https://github.com/pdeljanov/Symphonia/blob/a0fded45fa47152393f544ce1a65fa56c9b3a46a/symphonia-format-mkv/src/demuxer.rs#L440-L457
[cluster-timestamp-main]: https://github.com/pdeljanov/Symphonia/blob/a0fded45fa47152393f544ce1a65fa56c9b3a46a/symphonia-format-mkv/src/demuxer.rs#L495-L503
[cluster-ts-use-main]: https://github.com/pdeljanov/Symphonia/blob/a0fded45fa47152393f544ce1a65fa56c9b3a46a/symphonia-format-mkv/src/demuxer.rs#L512-L535
[block-pts-main]: https://github.com/pdeljanov/Symphonia/blob/a0fded45fa47152393f544ce1a65fa56c9b3a46a/symphonia-format-mkv/src/lacing.rs#L86-L99
[contributing]: https://github.com/pdeljanov/Symphonia/blob/a0fded45fa47152393f544ce1a65fa56c9b3a46a/CONTRIBUTING.md?plain=1#L74

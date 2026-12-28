# Symphonia 0.6.1 lands a backward Matroska seek without a usable cue far after the place

**Written by Claude** on 2026-12-27.

The fork [`Aquaticat/Symphonia`](https://github.com/Aquaticat/Symphonia) mends this fault on its `main`
([D195](../../package/music-player/design/decisions.md)).
Symphonia release 0.6.1 and the makers' `main` at commit `a0fded45fa47152393f544ce1a65fa56c9b3a46a` still have it.

## Symptom

In a Matroska or WebM file with no `Cues` element,
a backward seek lands on the next frame after the reader's current position instead of at or before the requested place.
The listener hears a much later place,
or the reader walks the rest of the file to answer the seek.
A seek to the frame just heard or inside that frame also lands on the next frame,
because the reader compares only that frame's end with the place.

## Root cause

In `symphonia-format-mkv` 0.6.1,
`MkvReader` stores no start state and no last seen frame span,
only the current iterator,
cluster,
and frame queue,
at [`symphonia-format-mkv/src/demuxer.rs:52-64`][reader-struct-061]:

```rust
// symphonia-format-mkv-0.6.1/src/demuxer.rs:52-64
pub struct MkvReader<'s> {
    /// Iterator over EBML element headers
    iter: EbmlIterator<MediaSourceStream<'s>, MkvSchema>,
    media_info: MediaInfo,
    tracks: Vec<Track>,
    track_states: HashMap<u32, TrackState>,
    attachments: Vec<Attachment>,
    chapters: Option<ChapterGroup>,
    metadata: MetadataLog,
    cues: Option<CuesElement>,
    current_cluster: Option<ClusterState>,
    frames: VecDeque<Frame>,
}
```

`seek_track_by_ts` moves the iterator only when `self.cues` is `Some`.
When there is no `Cues` element,
the whole cue block is skipped and the function always calls `seek_track_by_ts_forward(id, ts)`
at [`symphonia-format-mkv/src/demuxer.rs:393-462`][seek-track-061]:

```rust
// symphonia-format-mkv-0.6.1/src/demuxer.rs:396-416 and 458-462
        // If cues exist, seek to the nearest cue point.
        if let Some(cues) = &self.cues {
            let mut target_cue_point = None;

            // Cue points store timestamps in Matroska ticks while the timestamp being seeked to is
            // in signed Track ticks. Convert to unsigned Matroska ticks for iterating the cue
            // points. If the timestamp is negative, then this is an error because cue points only
            // contain unsigned Matroska ticks.
            let ts = SignedTrackTicks::from(ts)
                .try_into_matroska_ticks(tb)
                .ok_or(Error::SeekError(SeekErrorKind::OutOfRange))?;

            for cue_point in &cues.points {
                if cue_point.time > ts {
                    break;
                }
                target_cue_point = Some(cue_point);
            }

            let target_cue_point =
                target_cue_point.ok_or(Error::SeekError(SeekErrorKind::OutOfRange))?;
            // The cue seek block follows.
        }

        // Seek to exact block.
        self.seek_track_by_ts_forward(id, ts)
```

`seek_track_by_ts_forward` scans only forward from the frame queue and the iterator,
at [`symphonia-format-mkv/src/demuxer.rs:345-370`][seek-forward-061]:

```rust
// symphonia-format-mkv-0.6.1/src/demuxer.rs:345-370
fn seek_track_by_ts_forward(&mut self, track_id: u32, ts: Timestamp) -> Result<SeekedTo> {
    let actual_ts = 'out: loop {
        // Skip frames from the buffer until the given timestamp
        while let Some(frame) = self.frames.front() {
            let next_frame_pts = frame
                .pts
                .into_ts()
                .checked_add(frame.dur.into_dur())
                .ok_or(Error::SeekError(SeekErrorKind::OutOfRange))?;

            if next_frame_pts >= ts && frame.track_num == track_id {
                break 'out frame.pts.into_ts();
            }
            else {
                self.frames.pop_front();
            }
        }

        if !self.next_element()? {
            // There are no more elements.
            return Err(Error::SeekError(SeekErrorKind::OutOfRange));
        }
    };

    Ok(SeekedTo { track_id, required_ts: ts, actual_ts })
}
```

When the reader already stands past the place,
the front frame's `pts + dur` is greater than the requested `ts`,
so the condition holds and the function returns that later frame instead of going back.
`seek_track_by_ts_atomic` saves and restores only the current iterator and cluster on error,
and cannot return to the first cluster,
at [`symphonia-format-mkv/src/demuxer.rs:372-391`][seek-atomic-061]:

```rust
// symphonia-format-mkv-0.6.1/src/demuxer.rs:372-391
fn seek_track_by_ts_atomic(
    &mut self,
    id: u32,
    tb: TimeBase,
    ts: Timestamp,
) -> Result<SeekedTo> {
    // Save the iterator and cluster states to restore in-case of and error.
    let iter_state = self.iter.save_state();
    let cluster_state = self.current_cluster;

    match self.seek_track_by_ts(id, tb, ts) {
        Err(err) => {
            // Restore saved iterator and cluster states.
            self.iter.restore_state(iter_state)?;
            self.current_cluster = cluster_state;
            Err(err)
        }
        value => value,
    }
}
```

The makers' `main` at `a0fded45fa47152393f544ce1a65fa56c9b3a46a` has the same reader fields,
cue seek,
forward scan,
and atomic wrapper:
[reader fields][reader-struct-main],
[seek path][seek-track-main],
[forward scan][seek-forward-main],
and [atomic wrapper][seek-atomic-main].

## Verification

The code of Symphonia 0.6.1 at tag `v0.6.1`
(commit `ee35874b571a35a9a6e15d3bc9a3aaf8f11fbeee`) and of the makers' `main` at `a0fded45fa47152393f544ce1a65fa56c9b3a46a`
was read on 2026-12-27;
neither was built or run here.
The agents that wrote each mend ran the fork's tests on the fork's base:
red without the mend and green with it.

The fork's `main` carries the mend from branch `fix/mkv-seeking-back-without-cues`,
whose merge subject is `Merge the mend of seeking back in Matroska files without cues.`
The fork's tests in `symphonia-format-mkv/src/demuxer_tests.rs` are:

- `seeking_back_without_cues_lands_at_or_before_the_place`
- `seeking_back_with_incomplete_cues_lands_at_or_before_the_place`
- `a_place_before_the_first_usable_cue_starts_from_the_first_cluster`
- `a_laced_block_seeks_back_and_forward_without_cues`
- `seeking_to_the_last_frame_seen_lands_at_that_frame`
- `seeking_inside_the_last_frame_seen_lands_at_or_before_it`
- `a_queued_laced_frame_before_the_last_seen_frame_answers_without_reading`
- `a_forward_seek_without_cues_from_the_middle_does_not_reread_clusters` (control)
- `a_second_track_further_on_does_not_cloud_the_decision` (control)

The backward-seek tests were red without the mend and green with it on the fork's base.
The fork starts from the first cluster when no cue leads to the place,
keeps a last-frame span per track,
and answers a seek inside or at that frame from the queued frame.
Separately,
the fork's `main` mends the different cause of issue #690 (blocks without a duration),
in the merge whose subject is
`Merge the mend of seeking in Matroska files whose blocks state no duration.`;
it has no page of its own.

## Verified workarounds

### Remux with FFmpeg to write cues

This was run on a stream written without cues:

```sh
# from package/music-player/desktop-app
ffmpeg -i fixture/tone.wav -c:a flac -live 1 live.mka
ffmpeg -i live.mka -map 0 -c copy remux.mka
```

The live mux had no occurrence of the `Cues` element ID and was 4,636 bytes.
The remux had two occurrences of that ID (the `SeekHead` entry and the `Cues` element) and was 4,716 bytes,
with 48,000 Hz stereo sound.
FFmpeg's Matroska muxer therefore writes a `Cues` element,
which Symphonia 0.6.1 can use for seeks.
Tradeoff:
this is a full container rewrite into a new file,
the output can carry different tags,
chapters,
or attachments,
and the original file is left untouched.

## Workarounds not tried

### Open the reader again from the start before a backward seek

Not tried in this session.
A consumer of Symphonia 0.6.1 can detect that the file has no usable cue,
or retry after a late landing,
then take the byte stream back from the reader,
rewind it,
probe it again,
and seek forward from the first cluster.
Tradeoff:
the header and first clusters are read again,
the decoder state is reset,
and the consumer must know or learn that the file has no usable cue.
The desktop and Android players did this in their shared seek code
until they took Symphonia from the fork.

## What does not work

- Repeating the same backward seek while the reader stays ahead:
  `seek_track_by_ts` has no path back to the first cluster without cues,
  and `seek_track_by_ts_forward` returns the current later frame again.
- Choosing `SeekMode::Accurate`:
  the 0.6.1 `seek` method ignores its mode argument at [`symphonia-format-mkv/src/demuxer.rs:595`][seek-entry-061] and calls the same `seek_track_by_ts_atomic` path.

## Upstream filing decision

`.out-of-scope/` has no exemption for Symphonia or Matroska (checked 2026-12-27).
Symphonia's `CONTRIBUTING.md` forbids AI-written communications at [line 74][contributing],
including issue and comment text,
and takes no whole pull requests;
the owner writes reports in the owner's own words,
and issue [#7330](https://github.com/Aquaticats/Monochromatic/issues/7330) of this repository collects them.
This page therefore delivers facts only and drafts no issue text,
and nothing was posted anywhere.
A read-only search of the makers' tracker on 2026-12-27 with `matroska seek`,
`seek without cues`,
and `backward seek` found open issue [#690](https://github.com/pdeljanov/Symphonia/issues/690),
`Matroska seeks land late`,
which reports a different cause for blocks without a duration,
and open issue [#568](https://github.com/pdeljanov/Symphonia/issues/568)
with pull request [#662](https://github.com/pdeljanov/Symphonia/pull/662) for cue timestamps and queued frames,
recorded on [the Matroska cue seek page](symphonia-matroska-cue-seek-lands-at-zero-timestamp.md);
no issue or pull request was found for a backward seek without usable cues.
The makers' `main` at `a0fded45fa47152393f544ce1a65fa56c9b3a46a` still has the fault.

[reader-struct-061]: https://github.com/pdeljanov/Symphonia/blob/ee35874b571a35a9a6e15d3bc9a3aaf8f11fbeee/symphonia-format-mkv/src/demuxer.rs#L52-L64
[seek-track-061]: https://github.com/pdeljanov/Symphonia/blob/ee35874b571a35a9a6e15d3bc9a3aaf8f11fbeee/symphonia-format-mkv/src/demuxer.rs#L393-L462
[seek-forward-061]: https://github.com/pdeljanov/Symphonia/blob/ee35874b571a35a9a6e15d3bc9a3aaf8f11fbeee/symphonia-format-mkv/src/demuxer.rs#L345-L370
[seek-atomic-061]: https://github.com/pdeljanov/Symphonia/blob/ee35874b571a35a9a6e15d3bc9a3aaf8f11fbeee/symphonia-format-mkv/src/demuxer.rs#L372-L391
[seek-entry-061]: https://github.com/pdeljanov/Symphonia/blob/ee35874b571a35a9a6e15d3bc9a3aaf8f11fbeee/symphonia-format-mkv/src/demuxer.rs#L595
[reader-struct-main]: https://github.com/pdeljanov/Symphonia/blob/a0fded45fa47152393f544ce1a65fa56c9b3a46a/symphonia-format-mkv/src/demuxer.rs#L52-L64
[seek-track-main]: https://github.com/pdeljanov/Symphonia/blob/a0fded45fa47152393f544ce1a65fa56c9b3a46a/symphonia-format-mkv/src/demuxer.rs#L393-L462
[seek-forward-main]: https://github.com/pdeljanov/Symphonia/blob/a0fded45fa47152393f544ce1a65fa56c9b3a46a/symphonia-format-mkv/src/demuxer.rs#L345-L370
[seek-atomic-main]: https://github.com/pdeljanov/Symphonia/blob/a0fded45fa47152393f544ce1a65fa56c9b3a46a/symphonia-format-mkv/src/demuxer.rs#L372-L391
[contributing]: https://github.com/pdeljanov/Symphonia/blob/a0fded45fa47152393f544ce1a65fa56c9b3a46a/CONTRIBUTING.md?plain=1#L74

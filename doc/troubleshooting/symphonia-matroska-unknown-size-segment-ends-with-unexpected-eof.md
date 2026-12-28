# Symphonia 0.6.1 ends an unknown-size Matroska Segment with an unexpected-Eof error

**Written by Claude** on 2026-12-27.

The fork [`Aquaticat/Symphonia`](https://github.com/Aquaticat/Symphonia) mends this fault on its `main`,
in the merge whose subject is
`Merge the mends of seeking in ADPCM files, titles of Matroska files and unfinished recordings.`
([D195](../../package/music-player/design/decisions.md)).
Symphonia release 0.6.1 and the makers' `main` at commit `a0fded45fa47152393f544ce1a65fa56c9b3a46a` still have it.

## Symptom

A Matroska or WebM file whose `Segment` has an unknown size plays all its packets,
then `next_packet` returns `IoError(UnexpectedEof)` instead of `Ok(None)`.
This is the shape of a recording that was never finished,
or one written into a pipe with no known length,
and live WebM writers use it.
A player that treats the error as fatal takes a song that played to its end for a broken one.
A `Segment` with a known size that is cut off before its declared end still returns an error,
which is the intended difference.

## Root cause

In `symphonia-format-mkv` 0.6.1,
`EbmlIterator::next_header` computes `parent_end` from the current parent element
at [`symphonia-format-mkv/src/ebml.rs:480-483`][ebml-parent-end-061]:

```rust
// symphonia-format-mkv-0.6.1/src/ebml.rs:480-510
        // Get the parent element ID and end position for the current level of iteration. If there
        // is no parent element, then default the values to the document root.
        let (parent_id, parent_end) =
            self.stack.last().map(|parent| (parent.id, parent.end())).unwrap_or((0, self.len));

        // If the end of the parent element/document is known, check if the iterator has reached the
        // end or overrun it.
        if let Some(parent_end) = parent_end {
            let pos = self.reader.pos();

            if pos == parent_end {
                // Iteration of the current parent element is done.
                return Ok(None);
            }
            else if pos > parent_end {
                // The parent element was overrun.
                log::warn!("overran parent element by {} bytes", pos - parent_end);
                return Err(EbmlError::Overrun);
            }
            else if parent_end - pos < EbmlElementHeader::<S>::MIN_SIZE {
                // Remaing byte is not enough for EbmlElementHeader MIN_SIZE of 2 bytes
                // Iteration of the current parent element is done.
                return Ok(None);
            }
        }

        // Get the current depth in the EBML document.
        let depth = self.depth();

        // Read an EBML element header.
        let header = EbmlElementHeader::read(&mut self.reader, depth, &self.schema)?;
```

For a `Segment` whose size field is the unknown-size VINT,
`parent.end()` is `None`.
`parent_end` is therefore `None`,
so the end checks inside `if let Some(parent_end) = parent_end` are skipped,
and `EbmlElementHeader::read` runs while the reader is exactly at the end of the file.
The read then returns `UnexpectedEof`.

That error leaves `next_packet` because `next_element` propagates `next_header`'s error with `?`
at [`symphonia-format-mkv/src/demuxer.rs:464-465`][demuxer-next-element-061],
and `next_packet` returns `Ok(None)` only when `next_element` answers `Ok(false)`
at [`symphonia-format-mkv/src/demuxer.rs:634-648`][demuxer-next-packet-061]:

```rust
// symphonia-format-mkv-0.6.1/src/demuxer.rs:464-465
fn next_element(&mut self) -> Result<bool> {
    match self.iter.next_header()? {
```

```rust
// symphonia-format-mkv-0.6.1/src/demuxer.rs:634-648
fn next_packet(&mut self) -> Result<Option<Packet>> {
    loop {
        if let Some(frame) = self.frames.pop_front() {
            return Ok(Some(Packet::new(
                frame.track_num,
                frame.pts.into_ts(),
                frame.dur.into_dur(),
                frame.data,
            )));
        }

        if !self.next_element()? {
            // Reached the end of stream.
            return Ok(None);
        }
    }
}
```

The makers' `main` at `a0fded45fa47152393f544ce1a65fa56c9b3a46a` has the same `parent_end` code
at [the EBML iterator][ebml-parent-end-main],
the same error propagation at [the next-element call][demuxer-next-element-main],
and the same `next_packet` flow at [the next-packet loop][demuxer-next-packet-main].

## Verification

The code of Symphonia 0.6.1 at tag `v0.6.1`
(commit `ee35874b571a35a9a6e15d3bc9a3aaf8f11fbeee`) and of the makers' `main` at `a0fded45fa47152393f544ce1a65fa56c9b3a46a`
was read on 2026-12-27;
neither was built or run here.
The agent that wrote this mend ran the fork's tests on the fork's base:
red without the mend and green with it.

The fork's `main` carries the mend from branch `fix/seeking-in-adpcm-and-titles-of-matroska-files`,
in the merge whose subject is
`Merge the mends of seeking in ADPCM files, titles of Matroska files and unfinished recordings.`
The fork's tests in `symphonia-format-mkv/src/demuxer_tests.rs` include:

- `mkv_unknown_size_segment_ends_at_eof`
- `mkv_unknown_size_segment_ends_after_a_cut_off_last_block`
- `mkv_clusters_of_unknown_size_end_at_eof`
- `a_seek_back_after_an_unknown_size_segment_eof_lands`
- `a_place_after_the_end_of_an_unknown_size_segment_is_refused`
- `mkv_unknown_size_segment_on_a_sizeless_stream_ends_at_eof`
- `a_known_size_segment_cut_off_still_errors` (control)
- `mkv_unknown_size_segment_without_a_cluster_still_errors_at_eof` (control)

`mkv_unknown_size_segment_ends_at_eof` was red without the mend and green with it on the fork's base.
The mend ends iteration at the end of an unknown-size `Segment` once a cluster was seen,
warns once when the last element is truncated,
and leaves a known-size `Segment` that is cut off failing.

The makers' `symphonia-check` hides this fault from its comparisons.
Its `next_audio_buf` treats every `UnexpectedEof` from `next_packet` as the end of the stream
at [`symphonia-check/src/main.rs:188-196`][check-main-061],
and logs nothing:

```rust
// symphonia-check-0.6.1/src/main.rs:188-196
let packet = match self.format.next_packet() {
    Ok(Some(packet)) => packet,
    Ok(None) => return Ok(None),
    Err(Error::IoError(err)) if err.kind() == std::io::ErrorKind::UnexpectedEof => {
        // WavReader will always return an UnexpectedEof when it ends because the
        // reference decoder is piping the decoded audio and cannot write out the
        // actual length of the media. Treat UnexpectedEof as the end of the stream.
        return Ok(None);
    }
    Err(err) => return Err(err),
};
```

The makers' `main` has the same check at [the `symphonia-check` read][check-main-main].

## Workarounds not tried

### Decode or remux with FFmpeg

Not tried in this session.
A user with FFmpeg can decode the file through FFmpeg or remux it into a file with a known-size `Segment`:

```sh
# from a shell with FFmpeg installed
ffmpeg -i in.webm -map 0 -c copy out.mkv
```

Tradeoff:
the conversion makes a new container file,
can change tags,
chapters,
or attachments,
and decoding through FFmpeg at playback time adds an external process.

## What does not work

- Relying on `symphonia-check` to show the end error:
  it turns `UnexpectedEof` into success at [`symphonia-check/src/main.rs:188-196`][check-main-061].
- Expecting `Ok(None)` for a known-size `Segment` that stops before its declared end:
  the mend keeps that cut-off file an error,
  and the fork's control test `a_known_size_segment_cut_off_still_errors` checks it.

## Upstream filing decision

`.out-of-scope/` has no exemption for Symphonia or Matroska (checked 2026-12-27).
Symphonia's `CONTRIBUTING.md` forbids AI-written communications at [line 74][contributing],
including issue and comment text,
and takes no whole pull requests;
the owner writes reports in the owner's own words,
and issue [#7330](https://github.com/Aquaticats/Monochromatic/issues/7330) of this repository collects them.
This page therefore delivers facts only and drafts no issue text,
and nothing was posted anywhere.
A read-only search of the makers' tracker on 2026-12-27 found open pull request
[#623](https://github.com/pdeljanov/Symphonia/pull/623),
`mkv (ebml): End elements of unknown size at end of file`,
which reports the same unknown-size `Segment` EOF on live WebM and MediaRecorder output and changes `ebml.rs`;
closed issue
[#541](https://github.com/pdeljanov/Symphonia/issues/541),
`mkv: unknown-size Cluster is never terminated`,
was the different unknown-size nesting fault and is fixed;
no open issue was found for the unknown-size `Segment` end error alone.
The makers' `main` at `a0fded45fa47152393f544ce1a65fa56c9b3a46a` still has the fault.

[ebml-parent-end-061]: https://github.com/pdeljanov/Symphonia/blob/ee35874b571a35a9a6e15d3bc9a3aaf8f11fbeee/symphonia-format-mkv/src/ebml.rs#L480-L510
[demuxer-next-element-061]: https://github.com/pdeljanov/Symphonia/blob/ee35874b571a35a9a6e15d3bc9a3aaf8f11fbeee/symphonia-format-mkv/src/demuxer.rs#L464-L465
[demuxer-next-packet-061]: https://github.com/pdeljanov/Symphonia/blob/ee35874b571a35a9a6e15d3bc9a3aaf8f11fbeee/symphonia-format-mkv/src/demuxer.rs#L634-L648
[check-main-061]: https://github.com/pdeljanov/Symphonia/blob/ee35874b571a35a9a6e15d3bc9a3aaf8f11fbeee/symphonia-check/src/main.rs#L188-L196
[ebml-parent-end-main]: https://github.com/pdeljanov/Symphonia/blob/a0fded45fa47152393f544ce1a65fa56c9b3a46a/symphonia-format-mkv/src/ebml.rs#L480-L510
[demuxer-next-element-main]: https://github.com/pdeljanov/Symphonia/blob/a0fded45fa47152393f544ce1a65fa56c9b3a46a/symphonia-format-mkv/src/demuxer.rs#L464-L465
[demuxer-next-packet-main]: https://github.com/pdeljanov/Symphonia/blob/a0fded45fa47152393f544ce1a65fa56c9b3a46a/symphonia-format-mkv/src/demuxer.rs#L634-L648
[check-main-main]: https://github.com/pdeljanov/Symphonia/blob/a0fded45fa47152393f544ce1a65fa56c9b3a46a/symphonia-check/src/main.rs#L188-L196
[contributing]: https://github.com/pdeljanov/Symphonia/blob/a0fded45fa47152393f544ce1a65fa56c9b3a46a/CONTRIBUTING.md?plain=1#L74

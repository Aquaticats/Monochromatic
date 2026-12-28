# Symphonia 0.6.1 plays the AAC lead-in and tail padding of an MP4 or M4A file

**Written by Claude** on 2026-12-27.

The fork [`Aquaticat/Symphonia`](https://github.com/Aquaticat/Symphonia) mends this fault on its `main`
([D195](../../package/music-player/design/decisions.md)).
Symphonia release 0.6.1 and the makers' `main` at commit `a0fded45fa47152393f544ce1a65fa56c9b3a46a` still have it.

## Symptom

An AAC track in an MP4 or M4A file plays the encoder lead-in before its first kept sample,
and padding after its last kept sample,
without an error.
The file states the cut in an `elst` edit list or in an `iTunSMPB` iTunes freeform comment.
A track whose last `stts` entry is shorter than one AAC block also plays a full block after its last sample,
even when no edit cuts it.

Measured on 152 real files:
112 had an edit list in milliseconds and no `iTunSMPB`,
and 40 had `iTunSMPB` and no edit list.

## Root cause

The ISO MP4 reader parses the edit list and keeps it unused.
`ElstAtom` stores its entries in private fields and is marked `#[allow(dead_code)]`
at [`symphonia-format-isomp4/src/atoms/elst.rs:13-28`][elst-061]:

```rust
// symphonia-format-isomp4-0.6.1/src/atoms/elst.rs:13-28
/// Edit list entry.
#[allow(dead_code)]
#[derive(Debug)]
pub struct ElstEntry {
    segment_duration: u64,
    media_time: i64,
    media_rate_int: i16,
    media_rate_frac: i16,
}

/// Edit list atom.
#[allow(dead_code)]
#[derive(Debug)]
pub struct ElstAtom {
    entries: Vec<ElstEntry>,
}
```

`IsoMp4Reader::try_new` says that edits are not supported and takes the whole `stts` duration as the track duration
at [`symphonia-format-isomp4/src/demuxer.rs:307-316`][demuxer-edits-061]:

```rust
// symphonia-format-isomp4-0.6.1/src/demuxer.rs:307-316
else {
    // If non-fragmented, use the total duration (media timescale) from the track's
    // stts atom. Since edits are not currently supported, this is the duration of all
    // samples that will be yielded.
    //
    // TODO: Support edits. Once supported, prefer the tkhd duration.
    let duration = Duration::from(trak.mdia.minf.stbl.stts.total_duration);

    TimeSpan::new(trak.mdia.mdhd.timescale, duration)
};
```

`TrackState::make` then sets only the timebase,
duration,
and frame count,
and sets no `delay`,
`padding`,
or negative `start_ts`,
at [`symphonia-format-isomp4/src/demuxer.rs:60-75`][trackstate-061]:

```rust
// symphonia-format-isomp4-0.6.1/src/demuxer.rs:60-75
// Populate timing information.
track
    .with_time_base(TimeBase::from_recip(timespan.timescale))
    .with_duration(timespan.duration);

// If the track is an audio track, and the timescale is equal to the sample rate, then the
// number of frames is equal to the duration. This is the case for almost all audio tracks.
// If not, there is no generic, low overhead, & precise way to determine the number of
// frames.
if let Some(CodecParameters::Audio(audio)) = &track.codec_params {
    if let Some(sample_rate) = audio.sample_rate {
        if sample_rate == timespan.timescale.get() {
            track.with_num_frames(timespan.duration.get());
        }
    }
}
```

`iTunSMPB` is read only as a freeform metadata tag.
`add_freeform_tag` passes its value to the metadata builder at
[`symphonia-format-isomp4/src/atoms/ilst.rs:534-553`][ilst-freeform-061]:

```rust
// symphonia-format-isomp4-0.6.1/src/atoms/ilst.rs:534-553
fn add_freeform_tag<R: ReadAtom>(
    iter: &mut AtomIterator<R>,
    builder: &mut MetadataBuilder,
) -> Result<()> {
    let tag = iter.read_atom::<MetaTagAtom>()?;

    // A user-defined tag should only have 1 value.
    for value_atom in tag.values.iter() {
        // Parse the value atom data into a raw value, if possible.
        if let Some(value) = parse_tag_value(value_atom.data_type, &value_atom.data) {
            // Try to map iTunes freeform tags to standard tag keys.
            let _ = itunes::parse_itunes_tag(tag.full_name(), value, builder);
        }
        else {
            warn!("unsupported data type {:?} for freeform tag", value_atom.data_type);
        }
    }

    Ok(())
}
```

`IlstAtom` carries only a metadata revision at [`symphonia-format-isomp4/src/atoms/ilst.rs:734-739`][ilst-atom-061],
and `MetaAtom::read` keeps only that revision at [`symphonia-format-isomp4/src/atoms/meta.rs:39-50`][meta-061]:

```rust
// symphonia-format-isomp4-0.6.1/src/atoms/ilst.rs:734-739
/// User data atom.
#[allow(dead_code)]
pub struct IlstAtom {
    /// Metadata revision.
    pub metadata: MetadataRevision,
}
```

```rust
// symphonia-format-isomp4-0.6.1/src/atoms/meta.rs:39-50
let mut metadata = None;

while let Some(header) = it.next_header()? {
    match header.atom_type {
        AtomType::MetaList => {
            metadata = Some(it.read_atom::<IlstAtom>()?.metadata);
        }
        // TODO: Support country and language lists.
        _ => (),
    }
}

Ok(MetaAtom { metadata })
```

The last short `stts` sample reaches the decoder as a packet with that short duration,
at [`symphonia-format-isomp4/src/demuxer.rs:655-660`][next-packet-061]:

```rust
// symphonia-format-isomp4-0.6.1/src/demuxer.rs:655-660
Ok(Some(Packet::new(
    next_sample_info.track_id,
    next_sample_info.ts,
    next_sample_info.dur,
    data,
)))
```

The AAC decoder then ignores `AudioDecoderOptions` in `try_new`
at [`symphonia-codec-aac/src/aac/mod.rs:52-53`][aac-try-new-061] and returns the whole decoded block in `decode_ref`
at [`symphonia-codec-aac/src/aac/mod.rs:264-272`][aac-decode-ref-061]:

```rust
// symphonia-codec-aac-0.6.1/src/aac/mod.rs:52-53
impl AacDecoder {
    pub fn try_new(params: &AudioCodecParameters, _opts: &AudioDecoderOptions) -> Result<Self> {
```

```rust
// symphonia-codec-aac-0.6.1/src/aac/mod.rs:264-272
fn decode_ref(&mut self, packet: &PacketRef<'_>) -> Result<GenericAudioBufferRef<'_>> {
    if let Err(e) = self.decode_inner(packet) {
        self.buf.clear();
        Err(e)
    }
    else {
        Ok(self.buf.as_generic_audio_buffer_ref())
    }
}
```

The same blocks are on the makers' `main` at `a0fded45fa47152393f544ce1a65fa56c9b3a46a`:
[the edit list fields][elst-main],
[the duration without edits][demuxer-edits-main],
[the freeform tag][ilst-freeform-main],
[the packet construction][next-packet-main],
and [the AAC decoder options][aac-try-new-main].

## Verification

The code of Symphonia 0.6.1 at tag `v0.6.1`
(commit `ee35874b571a35a9a6e15d3bc9a3aaf8f11fbeee`) and of the makers' `main` at `a0fded45fa47152393f544ce1a65fa56c9b3a46a`
was read on 2026-12-27;
neither was built or run here.
The agents that wrote each mend ran the fork's tests on the fork's base:
red without the mend and green with it.

The fork's `main` carries the mend from branch `fix/mp4-lead-in-and-tail`,
whose merge subject is `Merge the mends of the lead-in and tail of AAC in MP4 files.`
The fork's tests in `symphonia-format-isomp4/src/demuxer.rs` include:

- `mp4_edit_list_cuts_start`
- `mp4_itunsmpb_cuts_without_edit_list`
- `mp4_edit_list_ignores_leading_empty_edit`
- `mp4_edit_list_takes_precedence_over_itunsmpb`
- `mp4_edit_list_with_two_real_edits_is_ignored` (control)
- `mp4_nonsense_edit_list_is_ignored` (control)
- `fragmented_mp4_edit_list_cuts_start_only`
- `fragmented_mp4_short_last_sample_trims_to_known_end`
- `mp4_coarse_edit_list_rounds_down_to_end_with_delay`
- `mp4_short_last_stts_sample_without_edit_list`
- `mp4_short_last_stts_sample_with_edit_list`
- `mp4_short_last_stts_sample_with_edit_list_of_open_end`
- `mp4_short_last_sample_of_alac_is_not_expanded` (control)
- `mp4_seek_to_short_last_sample_keeps_trim`

These tests were red without the mend and green with it on the fork's base.
The fork's `symphonia-codec-aac` test `aac_gapless_trims_packet` covers the decoder's trim application.

On 152 real files every compared sample after the mend matched FFmpeg.
96 files had FFmpeg's length exactly.
56 files kept up to 23 samples per channel more than FFmpeg,
because the edit list rounds the end down to a millisecond and FFmpeg cuts by that rounded value.

## Verified workarounds

### Decode with FFmpeg

The coordinating session ran this on `fixture/tone.aac.m4a`:

```sh
# from package/music-player/desktop-app
ffmpeg -i fixture/tone.aac.m4a out.flac
```

That run,
with FFmpeg n9.1,
gave 14,400 frames at 48,000 Hz,
the length of `fixture/tone.wav`.
A second run on a rented Ubuntu machine with FFmpeg 6.1.1-3ubuntu5 wrote 15,360 frames (duration 0.320 s)
from the same fixture,
while decoding `fixture/tone.wav` gave 14,400 frames there.
FFmpeg applies the edit list and `iTunSMPB` when it decodes,
but the 6.1.1 run did not cut this fixture to the length of `tone.wav`.
Tradeoffs:
the conversion makes a new,
usually larger file,
does not keep video unless video is mapped,
and decoding through FFmpeg at playback time adds an external process.
The desktop player's installed-FFmpeg fallback does not catch this fault on 0.6.1,
because AAC-LC opens without an error and only HE-AAC goes to FFmpeg.

## Workarounds not tried

### Cut decoded frames in the consumer

Not tried in this session.
A consumer of Symphonia 0.6.1 can read the `elst` or `iTunSMPB` numbers itself and drop the lead-in frames,
the tail frames,
or both from the decoded PCM.
Tradeoff:
the consumer must parse the MP4 atoms a second time,
must apply the same cut after every seek,
and cannot rely on `AudioDecoderOptions::gapless` on 0.6.1 because `AacDecoder::try_new` ignores
that option at [`symphonia-codec-aac/src/aac/mod.rs:53`][aac-try-new-061].

## What does not work

- Setting `AudioDecoderOptions::gapless(true)` alone on Symphonia 0.6.1:
  `AacDecoder::try_new` takes `_opts` unused at [`symphonia-codec-aac/src/aac/mod.rs:53`][aac-try-new-061],
  and `decode_ref` returns the block without applying packet trims at
  [`symphonia-codec-aac/src/aac/mod.rs:264-272`][aac-decode-ref-061].
- Reading the `iTunSMPB` tag through `reader.metadata()`:
  the tag stays a metadata value and is never turned into track delay,
  padding,
  or packet trims by the 0.6.1 ISO MP4 reader.

## Upstream filing decision

`.out-of-scope/` has no exemption for Symphonia or MP4 (checked 2026-12-27).
Symphonia's `CONTRIBUTING.md` forbids AI-written communications at [line 74][contributing],
including issue and comment text,
and takes no whole pull requests;
the owner writes reports in the owner's own words,
and issue [#7330](https://github.com/Aquaticats/Monochromatic/issues/7330) of this repository collects them.
This page therefore delivers facts only and drafts no issue text,
and nothing was posted anywhere.
A read-only search of the makers' tracker on 2026-12-27 found open issue
[#544](https://github.com/pdeljanov/Symphonia/issues/544),
`Support gapless playback for ISO MP4 formats`,
which reports the ignored edit list and `iTunSMPB` on 0.6.1 and carries a reproduction,
and open pull request [#574](https://github.com/pdeljanov/Symphonia/pull/574),
`feat(isomp4): Support edit lists with a single edit`,
which changes the edit-list side but is unmerged and does not change the AAC decoder's ignored trims;
closed issue [#363](https://github.com/pdeljanov/Symphonia/issues/363) is about metadata tags,
not these cuts.
The makers' `main` at `a0fded45fa47152393f544ce1a65fa56c9b3a46a` still has the fault.

[elst-061]: https://github.com/pdeljanov/Symphonia/blob/ee35874b571a35a9a6e15d3bc9a3aaf8f11fbeee/symphonia-format-isomp4/src/atoms/elst.rs#L13-L28
[demuxer-edits-061]: https://github.com/pdeljanov/Symphonia/blob/ee35874b571a35a9a6e15d3bc9a3aaf8f11fbeee/symphonia-format-isomp4/src/demuxer.rs#L307-L316
[trackstate-061]: https://github.com/pdeljanov/Symphonia/blob/ee35874b571a35a9a6e15d3bc9a3aaf8f11fbeee/symphonia-format-isomp4/src/demuxer.rs#L60-L75
[ilst-freeform-061]: https://github.com/pdeljanov/Symphonia/blob/ee35874b571a35a9a6e15d3bc9a3aaf8f11fbeee/symphonia-format-isomp4/src/atoms/ilst.rs#L534-L553
[ilst-atom-061]: https://github.com/pdeljanov/Symphonia/blob/ee35874b571a35a9a6e15d3bc9a3aaf8f11fbeee/symphonia-format-isomp4/src/atoms/ilst.rs#L734-L739
[meta-061]: https://github.com/pdeljanov/Symphonia/blob/ee35874b571a35a9a6e15d3bc9a3aaf8f11fbeee/symphonia-format-isomp4/src/atoms/meta.rs#L39-L50
[next-packet-061]: https://github.com/pdeljanov/Symphonia/blob/ee35874b571a35a9a6e15d3bc9a3aaf8f11fbeee/symphonia-format-isomp4/src/demuxer.rs#L655-L660
[aac-try-new-061]: https://github.com/pdeljanov/Symphonia/blob/ee35874b571a35a9a6e15d3bc9a3aaf8f11fbeee/symphonia-codec-aac/src/aac/mod.rs#L52-L53
[aac-decode-ref-061]: https://github.com/pdeljanov/Symphonia/blob/ee35874b571a35a9a6e15d3bc9a3aaf8f11fbeee/symphonia-codec-aac/src/aac/mod.rs#L264-L272
[elst-main]: https://github.com/pdeljanov/Symphonia/blob/a0fded45fa47152393f544ce1a65fa56c9b3a46a/symphonia-format-isomp4/src/atoms/elst.rs#L13-L28
[demuxer-edits-main]: https://github.com/pdeljanov/Symphonia/blob/a0fded45fa47152393f544ce1a65fa56c9b3a46a/symphonia-format-isomp4/src/demuxer.rs#L307-L316
[ilst-freeform-main]: https://github.com/pdeljanov/Symphonia/blob/a0fded45fa47152393f544ce1a65fa56c9b3a46a/symphonia-format-isomp4/src/atoms/ilst.rs#L534-L553
[next-packet-main]: https://github.com/pdeljanov/Symphonia/blob/a0fded45fa47152393f544ce1a65fa56c9b3a46a/symphonia-format-isomp4/src/demuxer.rs#L655-L660
[aac-try-new-main]: https://github.com/pdeljanov/Symphonia/blob/a0fded45fa47152393f544ce1a65fa56c9b3a46a/symphonia-codec-aac/src/aac/mod.rs#L52-L53
[contributing]: https://github.com/pdeljanov/Symphonia/blob/a0fded45fa47152393f544ce1a65fa56c9b3a46a/CONTRIBUTING.md?plain=1#L74

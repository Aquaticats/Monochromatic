# Symphonia 0.6.1 reads a Matroska or WebM Info title and never hands it on

**Written by Claude** on 2026-12-27.

The fork [`Aquaticat/Symphonia`](https://github.com/Aquaticat/Symphonia) mends this fault on its `main`,
in the merge whose subject is
`Merge the mends of seeking in ADPCM files, titles of Matroska files and unfinished recordings.`
Symphonia release 0.6.1 and the makers' `main` at commit `a0fded45fa47152393f544ce1a65fa56c9b3a46a` still have it.

## Symptom

A Matroska or WebM file whose only title is the `Title` element inside `Info` shows no `TITLE` metadata tag when
read with Symphonia.
`ffprobe` and `mkvinfo` show that title,
while a player using Symphonia falls back to the file name.
A file with a `TITLE` tag in a `Tags` element does show its title.

## Root cause

`InfoElement` declares a private `title` field and is marked `#[allow(dead_code)]`
at [`symphonia-format-mkv/src/segment.rs:966-974`][info-fields-061]:

```rust
// symphonia-format-mkv-0.6.1/src/segment.rs:966-974
#[allow(dead_code)]
#[derive(Debug)]
pub(crate) struct InfoElement {
    pub(crate) timestamp_scale: NonZeroU64,
    pub(crate) duration: Option<FloatingPointSegmentTicks>,
    title: Option<Box<str>>,
    muxing_app: Box<str>,
    writing_app: Box<str>,
}
```

`InfoElement::read` reads the `Title` element into that field at
[`symphonia-format-mkv/src/segment.rs:1004-1007`][info-read-061]
and stores it at [`symphonia-format-mkv/src/segment.rs:1027-1037`][info-store-061]:

```rust
// symphonia-format-mkv-0.6.1/src/segment.rs:1004-1007
MkvElement::Title => {
    // Non-mandatory element. No schema-defined default.
    title = Some(it.read_string_no_default()?);
}
```

```rust
// symphonia-format-mkv-0.6.1/src/segment.rs:1027-1037
Ok(Self {
    timestamp_scale,
    duration,
    title: title.map(|it| it.into_boxed_str()),
    muxing_app: muxing_app
        .ok_or(EbmlError::ElementError("mkv: missing info muxing app"))?
        .into_boxed_str(),
    writing_app: writing_app
        .ok_or(EbmlError::ElementError("mkv: missing info writing app"))?
        .into_boxed_str(),
})
```

`MkvReader::try_new` builds metadata only from `Tags` elements at
[`symphonia-format-mkv/src/demuxer.rs:250-258`][demuxer-tags-061],
and uses the `Info` element only for its timestamp scale and duration at
[`symphonia-format-mkv/src/demuxer.rs:322-329`][demuxer-info-061]:

```rust
// symphonia-format-mkv-0.6.1/src/demuxer.rs:250-258
// Begin with externally provided metadata and chapters.
let mut metadata = opts.external_data.metadata.unwrap_or_default();

// Post-process all tag elements into metadata revisions, while also collecting per-target
// tags.
let is_video = segment_tracks.tracks.as_ref().iter().any(|t| t.video.is_some());
for tag in tags {
    metadata.push(tag.into_metadata(&mut per_target_tags, is_video));
}
```

```rust
// symphonia-format-mkv-0.6.1/src/demuxer.rs:322-329
// Populate media information.
let mut media_info = MediaInfo::new();

media_info.with_time_base(time_base);

if let Some(duration) = info.duration {
    media_info.with_duration(Duration::new(duration.get().round() as u64));
}
```

Nothing reads `info.title`;
the field is private,
has no accessor,
and the dead-code allow hides that no code uses it.
A `MetadataRevision` for the `Info` title is never pushed,
so a caller of `reader.metadata()` cannot see it.

The makers' `main` at `a0fded45fa47152393f544ce1a65fa56c9b3a46a` has the same private field,
read,
store,
and metadata construction:
[Info fields][info-fields-main],
[Title read][info-read-main],
[Info construction][info-store-main],
and [tag revisions][demuxer-tags-main].

## Verification

The code of Symphonia 0.6.1 at tag `v0.6.1`
(commit `ee35874b571a35a9a6e15d3bc9a3aaf8f11fbeee`) and of the makers' `main` at `a0fded45fa47152393f544ce1a65fa56c9b3a46a`
was read on 2026-12-27;
neither was built or run here.
The agents that wrote each mend ran the fork's tests on the fork's base:
red without the mend and green with it.

The fork's `main` adds these tests to `symphonia-format-mkv/src/demuxer_tests.rs`:

- `mkv_info_title_alone_is_handed_on`
- `mkv_info_title_adds_nothing_when_a_title_tag_names_the_file`
- `mkv_info_title_adds_nothing_when_a_track_title_tag_names_the_track`
- `mkv_empty_info_title_is_none`

`mkv_info_title_alone_is_handed_on` was red without the mend and green with it on the fork's base.
The mend hands the `Info` title on as a track title tag in a metadata revision placed before the `Tags` revisions,
and leaves it out when a `Tags` `TITLE` already names the whole file,
when a track title tag names the track,
or when the `Info` title is empty.

## Verified workarounds

### Read the title outside Symphonia

The coordinating session ran this on `fixture/invented-matroska.mka`:

```sh
# from a shell with ffprobe installed
ffprobe -v error -show_entries format_tags=title -of default=nw=1 fixture/invented-matroska.mka
```

It printed `TAG:title=Invented title`.
Tradeoff:
this adds an external program and a second read of the file,
and the rest of playback still comes from Symphonia.
The title is only metadata,
so playback and seeking are unchanged.

## Workarounds not tried

### Copy the title into a Tags TITLE element

Not tried:
MKVToolNix is not installed on this computer.
A user with MKVToolNix can write a `Tags` element carrying `TITLE` in a copy of the file,
which Symphonia already hands on through its tag reader.
Tradeoff:
this modifies a copy of the container,
needs an external tool,
and leaves the original file as it was.

## What does not work

- Reading `reader.metadata()` in 0.6.1 for the `Info` title:
  `metadata` is built only from `Tags` elements at [`symphonia-format-mkv/src/demuxer.rs:250-258`][demuxer-tags-061],
  and `InfoElement::title` is never inserted into it.
- Reading the `InfoElement` directly through the public API:
  `InfoElement` is `pub(crate)` and its `title` field is private at
  [`symphonia-format-mkv/src/segment.rs:966-974`][info-fields-061].

## Upstream filing decision

`.out-of-scope/` has no exemption for Symphonia or Matroska (checked 2026-12-27).
Symphonia's `CONTRIBUTING.md` forbids AI-written communications at [line 74][contributing],
including issue and comment text,
and takes no whole pull requests;
the owner writes reports in the owner's own words,
and issue [#7330](https://github.com/Aquaticats/Monochromatic/issues/7330) of this repository collects them.
This page therefore delivers facts only and drafts no issue text,
and nothing was posted anywhere.
A read-only search of the makers' tracker on 2026-12-27 found open issue
[#273](https://github.com/pdeljanov/Symphonia/issues/273),
`[mkv] How to obtain InfoElement::title (mkv segment title)?`,
opened on 2024-03-24,
which reports the same missing title and carries a reproduction and a maintainer discussion of two possible designs;
closed issue #446 and closed issue #16 are unrelated metadata items,
and no pull request was found for the title.
The makers' `main` at `a0fded45fa47152393f544ce1a65fa56c9b3a46a` still has the fault.

[info-fields-061]: https://github.com/pdeljanov/Symphonia/blob/ee35874b571a35a9a6e15d3bc9a3aaf8f11fbeee/symphonia-format-mkv/src/segment.rs#L966-L974
[info-read-061]: https://github.com/pdeljanov/Symphonia/blob/ee35874b571a35a9a6e15d3bc9a3aaf8f11fbeee/symphonia-format-mkv/src/segment.rs#L1004-L1007
[info-store-061]: https://github.com/pdeljanov/Symphonia/blob/ee35874b571a35a9a6e15d3bc9a3aaf8f11fbeee/symphonia-format-mkv/src/segment.rs#L1027-L1037
[demuxer-tags-061]: https://github.com/pdeljanov/Symphonia/blob/ee35874b571a35a9a6e15d3bc9a3aaf8f11fbeee/symphonia-format-mkv/src/demuxer.rs#L250-L258
[demuxer-info-061]: https://github.com/pdeljanov/Symphonia/blob/ee35874b571a35a9a6e15d3bc9a3aaf8f11fbeee/symphonia-format-mkv/src/demuxer.rs#L322-L329
[info-fields-main]: https://github.com/pdeljanov/Symphonia/blob/a0fded45fa47152393f544ce1a65fa56c9b3a46a/symphonia-format-mkv/src/segment.rs#L966-L974
[info-read-main]: https://github.com/pdeljanov/Symphonia/blob/a0fded45fa47152393f544ce1a65fa56c9b3a46a/symphonia-format-mkv/src/segment.rs#L1004-L1007
[info-store-main]: https://github.com/pdeljanov/Symphonia/blob/a0fded45fa47152393f544ce1a65fa56c9b3a46a/symphonia-format-mkv/src/segment.rs#L1027-L1037
[demuxer-tags-main]: https://github.com/pdeljanov/Symphonia/blob/a0fded45fa47152393f544ce1a65fa56c9b3a46a/symphonia-format-mkv/src/demuxer.rs#L250-L258
[contributing]: https://github.com/pdeljanov/Symphonia/blob/a0fded45fa47152393f544ce1a65fa56c9b3a46a/CONTRIBUTING.md?plain=1#L74

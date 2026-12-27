# Symphonia 0.6.1 refuses WebM and Matroska files missing MuxingApp, WritingApp, or EditionUID

**Written by Claude** on 2026-12-26.

## Symptom

Symphonia 0.6.1 refuses two real files during probing while `ffprobe` reads them without an error:

- A WebM carrying VP9 video and Opus audio fails with `DecodeError("mkv: missing info muxing app")`.
- A Matroska file carrying only Vorbis audio and two attachments fails with `DecodeError("mkv: missing edition uid")`.

The first error comes from reading the `Info` element in `symphonia-format-mkv-0.6.1/src/segment.rs:1031-1036`;
the second comes from reading `EditionEntryElement` at `segment.rs:1851`.
Probing with a `Hint` that names the file extension and with an empty `Hint` returns the same error.
The two files are described only as two real files;
no owner folder was inspected.

## Root cause

`MkvReader::try_new` is the format reader returned when the probe finds the EBML marker.
It reads `Info` through `read_master_element::<InfoElement>()?` and `Chapters` through
`read_master_element::<ChaptersElement>()?` in
[`symphonia-format-mkv/src/demuxer.rs:126-157`][demuxer-read].
`ProbeableFormat::try_probe_new` returns that reader through `MkvReader::try_new` at
[`demuxer.rs:553-561`][demuxer-probe].
Every `EbmlError::ElementError` becomes an `Error::DecodeError` at
[`demuxer.rs:668-698`][demuxer-error].

### Info: MuxingApp and WritingApp

`InfoElement::read` reads both strings into `Option<String>` values at
[`segment.rs:1008-1015`][segment-info-read],
then refuses their absence in the returned struct at
[`segment.rs:1027-1037`][segment-info-ok]:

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

Both strings are stored in private fields declared at
[`segment.rs:966-974`][segment-info-fields].
A search of `symphonia-format-mkv-0.6.1` finds no other use of either field,
so neither carries
anything the reader or a player uses after parsing.
The reader's module conventions say that a mandatory element without a schema default that is absent
must return an error at [`segment.rs:90-101`][segment-conventions].
For these two elements the strictness is deliberate under that convention:
RFC 9559 makes them
mandatory,
while FFmpeg reads files without them.

### EditionUID

`EditionEntryElement::read` marks `EditionUID` mandatory in a comment at
[`segment.rs:1821-1825`][segment-edition-arm] and refuses its absence at
[`segment.rs:1850-1851`][segment-edition-ok]:

```rust
// symphonia-format-mkv-0.6.1/src/segment.rs:1821-1825
MkvElement::EditionUid => {
    // Mandatory element. Must not be 0.
    let val = NonZeroU64::new(it.read_u64_no_default()?)
        .ok_or(EbmlError::ElementError("mkv: invalid (0) edition uid"))?;

    uid = Some(val);
}
```

```rust
// symphonia-format-mkv-0.6.1/src/segment.rs:1850-1851
Ok(Self {
    uid: uid.ok_or(EbmlError::ElementError("mkv: missing edition uid"))?,
```

That `uid` is used afterwards only to look up tags that target an edition,
at
[`segment.rs:1861-1874`][segment-edition-use].
Nothing in decoding or playback needs it.
The premise in the comment is also wrong:
RFC 9559 makes `EditionUID` optional,
so a file without
it is valid and this error is a reader defect.

### What RFC 9559 says

RFC 9559 is the Matroska Media Container Format Specification.
Its section 5 says that schema attributes using their default value,
including `minOccurs`,
are
omitted from the element definitions ([RFC 9559, section 5][rfc9559-attrs]).
RFC 8794 defines the omitted `minOccurs` value as 0 and says that an element with a value greater
than 0 is mandatory ([RFC 8794, section 11.1.6.4][rfc8794-minoccurs]).

`MuxingApp` and `WritingApp` both state `minOccurs / maxOccurs: 1 / 1`,
so both are mandatory
([RFC 9559, section 5.1.2.13][rfc9559-muxing],
[RFC 9559, section 5.1.2.14][rfc9559-writing]):

```text
# RFC 9559, section 5.1.2.13 and section 5.1.2.14
id / type:  0x4D80 / utf-8
path:  \Segment\Info\MuxingApp
minOccurs / maxOccurs:  1 / 1
definition:  Muxing application or library (example: "libmatroska-0.4.3").

id / type:  0x5741 / utf-8
path:  \Segment\Info\WritingApp
minOccurs / maxOccurs:  1 / 1
definition:  Writing application (example: "mkvmerge-0.3.3").
```

`EditionUID` has only `maxOccurs:  1` and no `minOccurs` at all
([RFC 9559, section 5.1.7.1.1][rfc9559-editionuid]):

```text
# RFC 9559, section 5.1.7.1.1
id / type:  0x45BC / uinteger
range:  not 0 (1-18446744073709551615)
path:  \Segment\Chapters\EditionEntry\EditionUID
maxOccurs:  1
definition:  A UID that identifies the edition.  It's useful for tagging an edition.
```

**Written by Claude**:
the first case is a file that violates RFC 9559 and that this reader refuses
under its documented strictness;
the second case is a valid file that the reader refuses by mistake.

## Verification

Tested with `symphonia-format-mkv` 0.6.1,
crates.io checksum
`d015c5c0558864665894b3f4cbd95e10abb01b9c868e751c72670f326a56360e`,
at tag `v0.6.1`
(commit `ee35874b571a35a9a6e15d3bc9a3aaf8f11fbeee`).
The same checks are present on `main` at commit `a0fded45fa47152393f544ce1a65fa56c9b3a46a`
([Info checks on main][main-info],
[EditionUID check on main][main-edition]).
The runs used `ffmpeg` and `ffprobe` 6.1.1-3ubuntu5,
`mkvmerge` and `mkvpropedit` v82.0,
Python 3.12.3,
and `rustc` 1.103.0-nightly on a rented Ubuntu machine.

The harness consists of two companion files in this folder:

- [`symphonia-refuses-matroska-files-without-muxing-app-or-edition-uid-repro.rs`][repro-rs] probes
  each file with `symphonia` `=0.6.1` (`default-features = false`,
  feature `mkv`) and prints `OK` or
  the `Debug` error.
- [`symphonia-refuses-matroska-files-without-muxing-app-or-edition-uid-void-element.py`][void-py]
  lists EBML element IDs or replaces selected elements with an EBML Void element of the same total
  size,
  leaving every parent size and offset unchanged.

Invented fixtures,
free of any real music or owner file,
are made like this:

```sh
# harness setup, run from the repository root in an empty disposable folder
work=$(mktemp --directory)
repo=$PWD
cd "$work" || exit 1
printf 'invented attachment alpha\n' > attachment-a.txt
printf 'invented attachment beta\n' > attachment-b.txt
cat > chapters.xml <<'EOF'
<?xml version="1.0" encoding="UTF-8"?>
<Chapters>
  <EditionEntry>
    <EditionUID>42</EditionUID>
    <ChapterAtom>
      <ChapterUID>7</ChapterUID>
      <ChapterTimeStart>00:00:00.000000000</ChapterTimeStart>
      <ChapterDisplay>
        <ChapterString>Invented chapter</ChapterString>
        <ChapterLanguage>eng</ChapterLanguage>
      </ChapterDisplay>
    </ChapterAtom>
  </EditionEntry>
</Chapters>
EOF
cat > tags.xml <<'EOF'
<?xml version="1.0" encoding="UTF-8"?>
<Tags>
  <Tag>
    <Targets>
      <TargetTypeValue>50</TargetTypeValue>
    </Targets>
    <Simple>
      <Name>TITLE</Name>
      <String>Invented title</String>
    </Simple>
  </Tag>
</Tags>
EOF

ffmpeg -y -hide_banner -loglevel error \
  -f lavfi -i testsrc2=size=160x120:rate=10:duration=1 \
  -f lavfi -i sine=frequency=440:sample_rate=48000:duration=1 \
  -c:v libvpx-vp9 -b:v 50k -c:a libopus -shortest base.webm

ffmpeg -y -hide_banner -loglevel error \
  -f lavfi -i sine=frequency=440:sample_rate=44100:duration=1 \
  -c:a libvorbis vorbis.ogg

mkvmerge --output base.mkv --chapters chapters.xml --global-tags tags.xml \
  --attach-file attachment-a.txt --attach-file attachment-b.txt vorbis.ogg

python3 "$repo/doc/troubleshooting/symphonia-refuses-matroska-files-without-muxing-app-or-edition-uid-void-element.py" \
  base.webm broken-muxing.webm 4D80
python3 "$repo/doc/troubleshooting/symphonia-refuses-matroska-files-without-muxing-app-or-edition-uid-void-element.py" \
  base.webm broken-writing.webm 5741
python3 "$repo/doc/troubleshooting/symphonia-refuses-matroska-files-without-muxing-app-or-edition-uid-void-element.py" \
  base.mkv broken-edition-uid.mkv 45BC

mkdir -p repro/src
cp "$repo/doc/troubleshooting/symphonia-refuses-matroska-files-without-muxing-app-or-edition-uid-repro.rs" \
  repro/src/main.rs
printf '%s\n' \
  '[package]' \
  'name = "mkv-missing-elements-repro"' \
  'version = "0.0.0"' \
  'edition = "2021"' \
  '' \
  '[dependencies]' \
  'symphonia = { version = "=0.6.1", default-features = false, features = ["mkv"] }' \
  > repro/Cargo.toml
cargo build --release --quiet --manifest-path repro/Cargo.toml

repro/target/release/mkv-missing-elements-repro webm base.webm
repro/target/release/mkv-missing-elements-repro mkv base.mkv
repro/target/release/mkv-missing-elements-repro webm broken-muxing.webm
repro/target/release/mkv-missing-elements-repro webm broken-writing.webm
repro/target/release/mkv-missing-elements-repro mkv broken-edition-uid.mkv
repro/target/release/mkv-missing-elements-repro - broken-muxing.webm
```

`chapters.xml` carries one `EditionEntry` with `EditionUID` 42 and one chapter with
`ChapterUID` 7,
`ChapterTimeStart` zero,
and `ChapterString` `Invented chapter` for `ChapterLanguage` `eng`;
`tags.xml` carries a global `TITLE` tag with value `Invented title`.
Both files used mkvmerge's XML spellings (`ChapterString`,
`ChapterLanguage`).

### Working controls and failing variants

The base files are read cleanly by both `ffprobe` and the reproducer:

```text
# invented fixtures, control run
base.webm: OK tracks=2
base.mkv: OK tracks=1
ffprobe base.webm: vp9 video, opus audio, format matroska,webm, exit 0
ffprobe base.mkv: vorbis audio, two attachments, format matroska,webm, exit 0
```

The failing variants produce these results:

```text
# invented fixtures, missing-element variants
broken-muxing.webm: DecodeError("mkv: missing info muxing app")
broken-writing.webm: DecodeError("mkv: missing info writing app")
broken-both-apps.webm: DecodeError("mkv: missing info muxing app")
broken-edition-uid.mkv: DecodeError("mkv: missing edition uid")
```

`ffprobe` exits 0 and prints no error for `broken-muxing.webm`,
`broken-writing.webm`,
or
`broken-edition-uid.mkv`.
Its stream list for each is the same as for its base file.
The reproducer returns the same error with an empty hint as with the `.webm` or `.mkv` extension hint.

### Other missing-element refusals in `segment.rs` tried

Each tested variant replaced one element with a Void element and left the rest of the invented
fixture untouched.
`ffprobe` was run on every variant to see whether a player could still read the file.

- Element carrying nothing a player needs and refused while `ffprobe` stays silent:
  - `TrackUID` (`0x73C5`):
    `mkv: missing track uid`;
    RFC 9559 makes `TrackUID` mandatory,
    and
    Symphonia uses it only for tag targeting;
    `ffprobe` reads both the WebM and Matroska variants cleanly.
  - `SeekID` (`0x53AB`) and `SeekPosition` (`0x53AC`):
    `mkv: missing seek track id` and
    `mkv: missing seek track position`;
    RFC 9559 makes each mandatory inside an optional `SeekHead`;
    both are seek index fields and `ffprobe` reads the Matroska variants cleanly.
  - `CueTime` (`0xB3`),
    `CueTrackPositions` (`0xB7`),
    `CueTrack` (`0xF7`),
    and
    `CueClusterPosition` (`0xF1`):
    `mkv: missing time in cue`,
    `mkv: missing positions in cue`,
    `mkv: missing track in cue track positions`,
    and `mkv: missing position in cue track positions`;
    RFC 9559 makes each mandatory inside the optional `Cues` element;
    all are seek index fields and
    `ffprobe` reads the Matroska variants cleanly.
  - `TagName` (`0x45A3`):
    `mkv: missing tag name`;
    RFC 9559 makes it mandatory inside `SimpleTag`;
    it is metadata only,
    and `ffprobe` reads the Matroska variant cleanly.
  - `FileUID` (`0x46AE`):
    `mkv: missing attached file uid`;
    RFC 9559 makes it mandatory inside
    `AttachedFile`;
    attachments are not needed to play audio,
    and `ffprobe` reads the Matroska
    variant cleanly.
  - `ChapterUID` (`0x73C4`),
    `ChapterTimeStart` (`0x91`),
    and `ChapString` (`0x85`):
    `mkv: missing chapter uid`,
    `mkv: missing chapter atom time start`,
    and
    `mkv: missing chapter display name`;
    RFC 9559 makes each mandatory inside optional chapters;
    chapters are not needed to play the audio linearly,
    and `ffprobe` reads the Matroska variants
    cleanly.
- Element carrying metadata or attachment details where `ffprobe` still reads the audio but reports
  an error:
  - `FileName` (`0x466E`),
    `FileMediaType` (`0x4660`),
    and `FileData` (`0x465C`):
    `mkv: missing attached file name`,
    `mkv: missing attached file media-type`,
    and
    `mkv: missing attached file data`;
    RFC 9559 makes each mandatory inside `AttachedFile`;
    `ffprobe` exits 0,
    prints `incomplete attachment`,
    and omits the damaged attachment.
- Element that a player needs or that changes stream discovery:
  - `TrackNumber` (`0xD7`):
    `mkv: missing track number`;
    RFC 9559 makes it mandatory,
    and
    `ffprobe` prints `Invalid track number 1` or `Invalid track number 2` with exit 0.
  - `CodecID` (`0x86`):
    `mkv: missing codec id`;
    RFC 9559 makes it mandatory,
    and `ffprobe`
    exits 0 with no streams listed.
  - `PixelWidth` (`0xB0`) and `PixelHeight` (`0xBA`):
    `mkv: missing video width` and
    `mkv: missing video height`;
    RFC 9559 makes both mandatory inside `Video`,
    and `ffprobe`
    prints `Picture size 0x0 is invalid` while still listing the tracks.
- Not tried with invented fixtures:
  - `DocType` (`mkv: missing ebml doc type`;
    EBML header element,
    needed to identify Matroska/WebM).
  - `Block` inside `BlockGroup` (`mkv: missing block inside block group`;
    carries the audio data).
  - `EditionString` (`mkv: missing edition display name`;
    metadata only,
    inside the optional
    `EditionDisplay` element,
    which mkvmerge's chapter XML did not create).

This covers all 25 missing-element `ok_or` messages in `symphonia-format-mkv-0.6.1/src/segment.rs`;
22 were made and probed and the three listed above were not.

## Verified workarounds

All workarounds were tried on the invented fixtures.
Audio decoded to the same MD5 before and after each successful workaround in the same run
(`ed4b4b4d32c63f88343f369bde3865f7` for the Opus fixture and
`c07a6873ad70043242018f6580766e6e` for the Vorbis fixture).

### Restore MuxingApp or WritingApp

`mkvpropedit` has the editable properties `muxing-application` and `writing-application`
(reported by `mkvpropedit --list-property-names`).
Setting the missing property makes the WebM readable:

```sh
# restore the missing Info fields on the invented WebM
mkvpropedit broken-muxing.webm --edit info --set muxing-application=InventedMuxer
mkvpropedit broken-writing.webm --edit info --set writing-application=InventedWriter
mkvpropedit broken-both-apps.webm --edit info \
  --set muxing-application=InventedMuxer --set writing-application=InventedWriter
```

Each command exits 0 and the reproducer then reports `OK tracks=2`.
For the invented WebM,
element counts,
`ffprobe` tags,
duration,
and decoded audio MD5 stay the same;
only the missing field is added.
Tradeoff:
the caller writes the names now stored in the file,
so the original muxing or writing
application name cannot be recovered if it was not known.

### Restore EditionUID or remove chapters with mkvpropedit

`mkvpropedit` has no `edition-uid` property and no chapters edit selector;
its chapter operation
replaces or removes the whole chapter section.

```sh
# replace chapters with XML carrying EditionUID 42
mkvpropedit broken-edition-uid.mkv --chapters chapters.xml
# or remove chapters altogether
mkvpropedit broken-edition-uid.mkv --chapters ''
```

Both commands exit 0 and the reproducer then reports `OK tracks=1`.
Attachments,
tags,
audio MD5,
and duration stay intact in the invented fixture.
Tradeoff:
`--chapters chapters.xml` replaces every chapter in the file with the supplied XML,
so
original chapter titles,
times,
and hierarchy are lost unless the XML reproduces them;
`--chapters ''` deletes all chapters.
Neither command restores an existing edition UID in place.

### Remux with ffmpeg

```sh
# remux a WebM or Matroska file without re-encoding
ffmpeg -y -hide_banner -loglevel error -i in.webm -map 0 -codec copy out.webm
ffmpeg -y -hide_banner -loglevel error -i in.mkv -map 0 -codec copy out.mkv
```

For the WebM missing `MuxingApp`,
missing `WritingApp`,
or both,
the remux exits 0 and the
reproducer reports `OK tracks=2`.
In the invented fixture,
VP9 and Opus tracks,
tags,
and decoded audio MD5
(`ed4b4b4d32c63f88343f369bde3865f7`) stay the same,
while `ffmpeg` writes its own `MuxingApp` and
`WritingApp` and rewrites the container:
duration changed from 1.008 s to 1.028 s and two `Colour`
child elements (`0x55B0`,
`0x55B9`) appeared.
Tradeoff:
this is a full container rewrite:
original muxing and writing names are replaced,
timing
and `Cues` or `SeekHead` layout are recalculated,
and any container element FFmpeg's Matroska muxer
does not map can be dropped.

For the Matroska file missing `EditionUID`,
the same remux exits 0 and keeps the audio,
both attachments,
the chapter,
and the `TITLE` tag,
but drops `creation_time` and the track's `LanguageIETF` element (`0x22B59D`),
rewrites the tag structure and container,
and still does not write an `EditionUID`.
The reproducer still returns `DecodeError("mkv: missing edition uid")`.
Tradeoff:
none of the wanted fix was gained,
some metadata was lost,
and the container was rewritten anyway.

## What does not work

- Probing with a hint naming the extension (`.webm` or `.mkv`) or with no hint:
  same error.
- `mkvpropedit --edit info --set muxing-app=...` or `writing-app=...`:
  rejected with
  `Error: The name 'muxing-app' is not a valid property name...`;
  the property names are
  `muxing-application` and `writing-application`.
- `mkvpropedit --edit chapters --set edition-uid=42`:
  rejected with
  `Error: Invalid selector in '--edit chapters'`.
- `ffmpeg -i in.mkv -map 0 -codec copy out.mkv` for missing `EditionUID`:
  still refused by Symphonia.
- Leaving the missing elements absent and trying another hint or all Symphonia features:
  not tried
  beyond the `mkv` feature;
  the failure is in the `mkv` format reader before any codec is opened.

## What it means for the music player

Neither of the music player's extension allowlists contains `webm` or `mkv` today:

- The desktop player's `AUDIO_EXTENSIONS` in
  [`package/music-player/desktop-app/src/playback.rs:52-55`][desktop-extensions] lists FLAC,
  WAV,
  MP3,
  Ogg,
  Opus,
  MP4/AAC,
  and AIFF extensions only.
- The Android player's `AUDIO_EXTENSIONS` in
  [`package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/AudioExtensions.kt:114-131`][android-extensions]
  lists the same set.

Both players are built with Symphonia 0.6.1 and enable its `mkv` format feature
(`package/music-player/desktop-app/Cargo.toml:110`,
`package/music-player/android-app/rust/Cargo.toml:78`),
but no scan enqueues `.webm` or `.mkv`
files today,
so nobody meets these two refusals through the music player yet.
**Written by Claude**:
whoever adds `webm` or `mkv` to those allowlists has to deal with this
reader behavior first,
for example by requiring an upstream fix,
catching and explaining the probe
refusal,
or normalising files before enqueueing them.
The project's requirement for this work is recorded in this task's brief;
this document records
why the endings cannot simply be added while the reader still refuses these files.

## Upstream filing decision

`.out-of-scope/` contains no exemption for Symphonia,
Matroska,
or this failure class (checked
2026-12-26 in this worktree).

### Duplicate search and work in progress

On 2026-12-26,
`gh search issues` and `gh search prs` with `--repo pdeljanov/Symphonia` were run in
both open and closed states for `"missing info muxing app"`,
`"missing edition uid"`,
`"muxing_app"`,
`"writing_app"`,
`"EditionUID"`,
`"edition uid"`,
`"muxing app"`,
`"writing app"`,
`"missing mandatory"`,
`"missing element"`,
`"mandatory element"`,
`"strict mkv"`,
`"lenient mkv"`,
`"webm missing"`,
`"mkv missing"`,
`"matroska"`,
and `"mkv"`.
No issue or pull request reports either missing-element refusal.
The nearest Matroska reports are:
[issue #678](https://github.com/pdeljanov/Symphonia/issues/678),
about an omitted `FlagDefault` reading as not default and header-stripped frames not being restored,
and its open fix [pull request #691](https://github.com/pdeljanov/Symphonia/pull/691);
neither touches `MuxingApp`,
`WritingApp`,
or `EditionUID`.

The remote branches on 2026-12-26 were `main`,
`rel-0.5`,
`dev-0.6`,
and `0.6.1-no_std`;
no open or draft pull request on any of them was working on these elements.
Open pull requests touching `symphonia-format-mkv/src/segment.rs` are #691 (`FlagDefault`, open),
#694 (accurate seeks), #709 (`DiscardPadding`), #705 (standalone tags), and #662 (`CueTime` seek);
none changes the missing-element checks for the elements in this document.
The newest commit touching `segment.rs` on `main` was `6df5b35cc2ec` on 2026-07-15 (a clippy lint
cleanup); no fix is present on `main` at `a0fded45fa47152393f544ce1a65fa56c9b3a46a`.

### Check of the six constraints

1. **Is it really upstream's fault?**
   For `EditionUID`,
   yes:
   RFC 9559 makes the element optional and the reader rejects a valid file,
   so the defect is in the reader.
   For `MuxingApp` and `WritingApp`,
   no:
   RFC 9559 makes both mandatory,
   so the file violates the
   specification and Symphonia rejects it under its documented convention.
   A request to accept those two anyway would be a leniency change,
   not a bug fix.
2. **Can upstream fix it?**
   Yes.
   `EditionUID` can be stored as an optional value,
   and the tag target lookup can skip editions
   without a UID;
   this is a small local change in `EditionEntryElement` and `EditionUid` handling.
   No architectural limitation blocks it.
3. **Are they supporting this use case?**
   Yes for `EditionUID`:
   the README lists MKV/WebM support at status `Good`
   ([README.md on `v0.6.1`][readme]),
   and the demuxer reads chapters,
   tags,
   and attachments.
   The README says some streams may error;
   that does not make rejecting a valid optional element
   intended behavior.
4. **Would the repository welcome our contribution?**
   No for a communication written by this agent:
   `CONTRIBUTING.md` says
   `Do not use AI for any communications (e.g., issue or PR comments) unless it is being used for translation`
   ([CONTRIBUTING.md on `v0.6.1`][contributing]).
   AI-assisted code PRs are discussed with disclosure requirements,
   but AI-written issue or comment
   text is explicitly disallowed.
   Therefore the draft below is kept as a record and must not be filed as-is by this agent.
5. **Will they likely fix it?**
   No signal either way:
   no existing report,
   and no maintainer statement on this behavior was found.
   The repository's format table marks MKV/WebM as `Good` rather than a non-goal,
   and recent fixes in
   the same reader address other spec-default and seek defects,
   so this does not meet the
   "actively leaning no" bar.
6. **Have we prototyped a minimal fix compatible with their architecture?**
   Not run.
   The skill's auto-prototype trigger requires constraints 1 to 5 to hold or sorta-hold;
   constraint
   4 fails,
   so the trigger does not fire and no patch was prepared.

### Risk to the poster and draft

The repository has no Vouch or similar trust list found in its current tree or code search on
2026-12-26 (searched tree paths for `vouch`,
`block`,
`trust`,
`issue`,
`template`,
`contribut`,
and
`pull`;
code search for `VOUCHED` and `blocklist` returned no results;
`.github` holds only
`workflows/ci.yml`,
and there are no issue templates).
Even so,
filing or commenting is a public action under the poster's account;
a maintainer may judge
it unwelcome or low-effort,
and other projects sometimes share such lists.
Filing is the poster's decision.
No filing is recommended while constraint 4 fails for an AI-authored report.
Draft for a person who chooses to use the findings,
marked **do not file as-is**:

```markdown
Title: mkv: EditionUID is optional in RFC 9559 and should not reject the whole file

Labels: bug

**Description**

Symphonia 0.6.1 refuses a Matroska file whose `EditionEntry` has no `EditionUID` with
`DecodeError("mkv: missing edition uid")`.

RFC 9559 section 5 says schema attributes at their default value, including `minOccurs`, are omitted;
RFC 8794 section 11.1.6.4 says an absent `minOccurs` means 0.
RFC 9559 section 5.1.7.1.1 gives `EditionUID` only `maxOccurs: 1` and no `minOccurs`, so it is
optional and the file is valid.
The reader's comment at `symphonia-format-mkv/src/segment.rs:1822` calls it mandatory, and
`segment.rs:1851` returns the error when it is absent.

Reproduction with Symphonia 0.6.1:
- Build a Matroska file with one Vorbis track, two attachments, and chapters whose `EditionEntry`
  carries no `EditionUID`.
- Probe it with `symphonia = "=0.6.1"`, `default-features = false`, feature `mkv`.
- It returns `DecodeError("mkv: missing edition uid")`; `ffprobe` reads the file normally.

The same reader also treats `MuxingApp` and `WritingApp` as mandatory, but RFC 9559 does make those
mandatory, so that part is a file defect rather than a reader bug.

**Suggested fix**

Make `EditionEntryElement::uid` optional; keep the existing zero check when the element is present,
and skip edition tag targeting in `get_target_uids` and `into_chapter_group` when it is absent.
```

### Readiness record

Checked on 2026-12-26 against `v0.6.1` (commit `ee35874b571a35a9a6e15d3bc9a3aaf8f11fbeee`) and
`main` at `a0fded45fa47152393f544ce1a65fa56c9b3a46a`:

1. Reproduce on the latest release and other maintained lines:
   reproduced on `v0.6.1`;
   the same code
   is present on `main` at `a0fded45`;
   older 0.5 lines were not tested.
2. Read prior art in the touched code:
   read issue #678 and pull request #691;
   no prior decision on
   these fields.
3. Fit the target intake:
   no issue templates exist;
   `CONTRIBUTING.md` asks for disclosure of AI use,
   asks to raise an issue ahead for larger work,
   and forbids AI-written communications.
4. Automation:
   `.github/workflows/ci.yml` runs checks,
   tests,
   clippy,
   and rustfmt;
   no triage,
   auto-close,
   or trust-list automations were found.
5. Re-run duplicate and work-in-progress searches:
   run on 2026-12-26 as listed above;
   no duplicate
   or in-progress fix.
6. Run the draft's reproduction as written:
   this document's reproduction was run on a rented Ubuntu
   machine with the companion harness and the versions listed under Verification;
   the failing
   variants produced the quoted errors and the controls passed.
7. Make the reproduction runnable by others:
   the companion files and shell steps are in this
   document;
   no public reproduction repository was created because no filing is recommended.
8. Verdict:
   draft only,
   not fileable by this agent because constraint 4 fails for AI-written
   communications;
   filing is the poster's decision.

[android-extensions]: ../../package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/AudioExtensions.kt
[contributing]: https://github.com/pdeljanov/Symphonia/blob/ee35874b571a35a9a6e15d3bc9a3aaf8f11fbeee/CONTRIBUTING.md?plain=1#L63-L76
[desktop-extensions]: ../../package/music-player/desktop-app/src/playback.rs
[demuxer-error]: https://github.com/pdeljanov/Symphonia/blob/ee35874b571a35a9a6e15d3bc9a3aaf8f11fbeee/symphonia-format-mkv/src/demuxer.rs#L668-L698
[demuxer-probe]: https://github.com/pdeljanov/Symphonia/blob/ee35874b571a35a9a6e15d3bc9a3aaf8f11fbeee/symphonia-format-mkv/src/demuxer.rs#L553-L561
[demuxer-read]: https://github.com/pdeljanov/Symphonia/blob/ee35874b571a35a9a6e15d3bc9a3aaf8f11fbeee/symphonia-format-mkv/src/demuxer.rs#L126-L157
[main-edition]: https://github.com/pdeljanov/Symphonia/blob/a0fded45fa47152393f544ce1a65fa56c9b3a46a/symphonia-format-mkv/src/segment.rs#L1851
[main-info]: https://github.com/pdeljanov/Symphonia/blob/a0fded45fa47152393f544ce1a65fa56c9b3a46a/symphonia-format-mkv/src/segment.rs#L1031-L1036
[readme]: https://github.com/pdeljanov/Symphonia/blob/ee35874b571a35a9a6e15d3bc9a3aaf8f11fbeee/README.md?plain=1#L83
[repro-rs]: symphonia-refuses-matroska-files-without-muxing-app-or-edition-uid-repro.rs
[rfc8794-minoccurs]: https://www.rfc-editor.org/rfc/rfc8794.html#section-11.1.6.4:~:text=minOccurs%20value%20of%200
[rfc9559-attrs]: https://www.rfc-editor.org/rfc/rfc9559.html#section-5:~:text=Attributes%20using%20their%20default%20value
[rfc9559-editionuid]: https://www.rfc-editor.org/rfc/rfc9559.html#section-5.1.7.1.1:~:text=A%20UID%20that%20identifies%20the%20edition
[rfc9559-muxing]: https://www.rfc-editor.org/rfc/rfc9559.html#section-5.1.2.13:~:text=Muxing%20application%20or%20library
[rfc9559-writing]: https://www.rfc-editor.org/rfc/rfc9559.html#section-5.1.2.14:~:text=0x5741
[segment-conventions]: https://github.com/pdeljanov/Symphonia/blob/ee35874b571a35a9a6e15d3bc9a3aaf8f11fbeee/symphonia-format-mkv/src/segment.rs#L90-L101
[segment-edition-arm]: https://github.com/pdeljanov/Symphonia/blob/ee35874b571a35a9a6e15d3bc9a3aaf8f11fbeee/symphonia-format-mkv/src/segment.rs#L1821-L1825
[segment-edition-ok]: https://github.com/pdeljanov/Symphonia/blob/ee35874b571a35a9a6e15d3bc9a3aaf8f11fbeee/symphonia-format-mkv/src/segment.rs#L1850-L1851
[segment-edition-use]: https://github.com/pdeljanov/Symphonia/blob/ee35874b571a35a9a6e15d3bc9a3aaf8f11fbeee/symphonia-format-mkv/src/segment.rs#L1861-L1874
[segment-info-fields]: https://github.com/pdeljanov/Symphonia/blob/ee35874b571a35a9a6e15d3bc9a3aaf8f11fbeee/symphonia-format-mkv/src/segment.rs#L966-L974
[segment-info-ok]: https://github.com/pdeljanov/Symphonia/blob/ee35874b571a35a9a6e15d3bc9a3aaf8f11fbeee/symphonia-format-mkv/src/segment.rs#L1027-L1037
[segment-info-read]: https://github.com/pdeljanov/Symphonia/blob/ee35874b571a35a9a6e15d3bc9a3aaf8f11fbeee/symphonia-format-mkv/src/segment.rs#L1008-L1015
[void-py]: symphonia-refuses-matroska-files-without-muxing-app-or-edition-uid-void-element.py

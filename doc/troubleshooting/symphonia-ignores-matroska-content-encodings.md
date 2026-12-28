# Symphonia 0.6.1 ignores Matroska ContentEncodings and refuses or misreads valid files

**Written by Claude** on 2026-12-26.

Note added 2026-12-27 (**Written by Claude**):
partly mended in our fork:
its `main` undoes header removal and refuses content encodings it cannot undo
(lzo1x,
zlib,
bzlib and encryption) on their own track instead of decoding compressed bytes as sound;
lzo1x and the free bit-rate answer still have no support there,
and the makers' version has none of these mends.
The player's proven refusal list is gone (D190),
so these files are not sent to FFmpeg.

## Symptom

Symphonia 0.6.1 ignores Matroska `ContentEncodings` on a track,
so compressed or header-stripped frames reach the codec unchanged.
Three valid files from public test suites show three results while FFmpeg exits 0 with no error on each:

- `matroska-test-files/test_files/test3.mkv`,
  the official Matroska test suite file 3 with header removal on both tracks,
  fails with `decode error: unsupported feature: mpa: free bit-rate is not supported`,
  after 85 packets are skipped with `IoError(Custom { kind: UnexpectedEof, error: "buffer underrun" })`.
  FFmpeg decodes 2,354,688 frames.
- `fate/mkv/flac_channel_layouts.mka`,
  two 6-channel FLAC tracks with header removal and settings `ff f8`,
  fails with `unsupported: no packet of the track could be decoded`,
  after 12 skipped packets with `IoError(Custom { kind: UnexpectedEof, error: "buffer underrun" })`.
  FFmpeg decodes 48,128 frames at 48 kHz.
- `fate/mkv/lzo.mka`,
  a PCM track compressed with lzo1x,
  decodes without an error to 1,577 frames against FFmpeg's 16,384 frames.
  Its samples reach magnitude 1.0 while FFmpeg's PCM stays below 0.0044;
  after alignment the difference is larger than the signal,
  because Symphonia reads compressed bytes as PCM.

Separately,
a free-format MP3 in Matroska gives the same `decode error: unsupported feature: mpa: free bit-rate is not supported`
as `test3.mkv`,
without any ContentEncoding.
FFmpeg 6.1.1 does not read that file either:
with `-xerror` it exits 69 with `Header missing` and writes no frames.

## Root cause

Symphonia's Matroska schema declares every ContentEncoding element at
[`symphonia-format-mkv/src/schema.rs:184-191`][schema-elements] and [`schema.rs:521-528`][schema-ids]:

```rust
// symphonia-format-mkv-0.6.1/src/schema.rs:521-528
e.insert(0x6d80, E(MkvElement::ContentEncodings, EbmlDataType::Master, 3, 0xae));
e.insert(0x6240, E(MkvElement::ContentEncoding, EbmlDataType::Master, 4, 0x6d80));
e.insert(0x5034, E(MkvElement::ContentCompression, EbmlDataType::Master, 5, 0x6240));
e.insert(0x4254, E(MkvElement::ContentCompAlgo, EbmlDataType::Unsigned, 6, 0x5034));
e.insert(0x4255, E(MkvElement::ContentCompSettings, EbmlDataType::Binary, 6, 0x5034));
```

Nothing in the reader uses those elements.
`TrackElement::read` at [`segment.rs:372-512`][track-read] has no arm for `MkvElement::ContentEncodings`;
its fallback at [`segment.rs:508-511`][track-other] only logs `ignored {:?} child`.
`extract_frames` at [`lacing.rs:145-180`][lacing-extract]
copies each block's bytes into `Frame.data` without prepending `ContentCompSettings` or decompressing the block.
`demuxer.rs` passes those `Frame` bytes to the codec unchanged.

What RFC 9559 says:

Section 5.1.4.1.31.6 defines `ContentCompAlgo`
([RFC 9559, section 5.1.4.1.31.6][rfc9559-compalgo]).
Table 23 has value 0 zlib,
value 2 lzo1x,
and value 3 Header Stripping.
The same section says:

```text
# RFC 9559, section 5.1.4.1.31.6
usage notes:  Compression method "1" (bzlib) and "2" (lzo1x) lack
proper documentation on the format, which limits implementation
possibilities.  ...  A Matroska Reader MAY support methods "1" and
"2" and SHOULD support other methods.
```

Section 5.1.4.1.31.7 defines `ContentCompSettings` at [RFC 9559, section 5.1.4.1.31.7][rfc9559-compsettings]:

```text
# RFC 9559, section 5.1.4.1.31.7
definition:  Settings that might be needed by the decompressor.  For
Header Stripping (ContentCompAlgo=3), the bytes that were removed
from the beginning of each frame of the track.
```

`mkvinfo -v` confirms the files match those definitions:

```text
# mkvinfo -v test3.mkv (audio track 2)
+ Content compression
 + Algorithm: 3 (header removal)
 + Settings: length 2, data: 0xff 0xfb

# mkvinfo -v flac_channel_layouts.mka (both tracks)
+ Content compression
 + Algorithm: 3 (header removal)
 + Settings: length 2, data: 0xff 0xf8

# mkvinfo -v lzo.mka
+ Content compression
 + Algorithm: 2 (lzo1x)
```

Written by Claude:
for `test3.mkv`,
the MP3 decoder receives frames without their `ff fb` MPEG header,
falls out of sync,
and reports the misleading free-bit-rate error from `symphonia-bundle-mp3/src/header.rs:128`.
For `flac_channel_layouts.mka`,
the FLAC decoder receives frames without their `ff f8` sync code and fails each one.
For `lzo.mka`,
the PCM codec accepts every compressed byte and produces garbage without an error.

### Free-format MP3 gives the same answer without ContentEncoding

The MP3 header parser rejects MPEG audio bitrate index 0 at
[`symphonia-bundle-mp3/src/header.rs:125-128`][mp3-free-main]:

```rust
// symphonia-bundle-mp3 on main a0fded45, header.rs:125-128
let bitrate = match ((header & 0xf000) >> 12, version, layer) {
    // "Free" bit-rate. Note, this is NOT variable bit-rate and is not a mandatory feature of
    // MP3 decoders.
    (0b0000, _, _) => return unsupported_error("mpa: free bit-rate is not supported"),
```

The same check is in 0.6.1.
A 1-second 44.1 kHz mono 440 Hz sine encoded with `lame --freeformat -b 128`
(LAME 3.100) is a valid MP3 stream of 41 frames and 17,135 bytes with header `ff fb 00 c4`.
`mpg123` 1.32.5 decodes it to 44,100 frames.
A minimal Matroska wrapper with `A_MPEG/L3`
(`make_mp3_mka.py` in the task scratch `keep/` folder) contains the same frames and passes `mkvinfo`;
the same wrapper around a normal CBR LAME MP3 decodes in both Symphonia
(47,232 frames) and FFmpeg (47,232 frames).
On the free-format Matroska wrapper,
Symphonia 0.6.1 answers `decode error: unsupported feature: mpa: free bit-rate is not supported` with 0 frames decoded,
and FFmpeg 6.1.1 exits 69 with `Header missing`,
`Decode error rate 1 exceeds maximum 0.666667`,
and an empty output file,
with or without `-xerror`.
FFmpeg also rejects the raw free-format `.mp3` at its demuxer with
`Failed to read frame size: Could not seek to 18158.` **Written by Claude**:
this is a separate MP3 feature gap in both decoders,
not a ContentEncoding fault,
but it makes the answer words `mpa: free bit-rate is not supported` unsafe as a refusal-list key on their own.

## Verification

Tested with Symphonia 0.6.1 from crates.io
(tag `v0.6.1`,
commit `ee35874b571a35a9a6e15d3bc9a3aaf8f11fbeee`),
`mkvinfo` from MKVToolNix v82.0,
FFmpeg 6.1.1-3ubuntu5,
and the player-mirroring probe described in
[the planning page](../planning/which-files-symphonia-refuses-and-ffmpeg-reads.md).
The probe is `~/temp/agent/which-files-symphonia-refuses-and-ffmpeg-reads-scratch/keep/harness.rs`,
with `final_checks.py` in the same folder.

Working controls:
`matroska-test-files/test_files/test1.mkv`,
`test2.mkv`,
`test5.mkv`,
`test6.mkv`,
and `test8.mkv` open and decode in both Symphonia and FFmpeg,
and `ffmpeg -i test1.mkv -map 0:a:0 -f null -` exits 0.

Failing files:

```text
# probe results on the three failing files
test3.mkv:                 decode error: unsupported feature: mpa: free bit-rate is not supported
flac_channel_layouts.mka:  unsupported: no packet of the track could be decoded
lzo.mka:                   ok, 1,577 frames against 16,384 in FFmpeg

# FFmpeg exit status and stderr
ffmpeg -nostdin -v error -xerror -i test3.mkv -map 0:a:0 -f null -
ffmpeg -nostdin -v error -xerror -i lzo.mka -map 0:a:0 -f null -
ffmpeg -nostdin -v error -xerror -i flac_channel_layouts.mka -map 0:a:0 -f null -
# all three: exit 0, no stderr
```

Free-format MP3 in Matroska:

```text
# free.mka, Symphonia 0.6.1
 decode error: unsupported feature: mpa: free bit-rate is not supported
 inner: Decode(Unsupported("mpa: free bit-rate is not supported"))
 frames: 0
# free.mka, FFmpeg 6.1.1 with and without -xerror
exit 69
[mp3float] Header missing
Decode error rate 1 exceeds maximum 0.666667
Output file is empty
# free.mp3 raw, mpg123 1.32.5
MPEG 1.0 L III cbr128 44100 mono
Decoding of free.mp3 finished
```

## Verified workarounds

### Remux with FFmpeg

```sh
# remux with FFmpeg, which restores or decompresses ContentEncoding while reading
ffmpeg -y -hide_banner -loglevel error -i in.mkv -map 0 -codec copy out.mkv
```

On all three files the remux exits 0 and the same probe then reports success to the end:

```text
# probe results after the FFmpeg remux
test3.mkv:                 ok, 2,354,688 frames, 48 kHz, stereo
lzo.mka:                   ok, 16,384 frames, 44.1 kHz, stereo
flac_channel_layouts.mka:  ok, 48,128 frames, 48 kHz, 6 channels
```

Tradeoff:
this is a full container rewrite.
The output loses the original `ContentEncoding` elements,
and FFmpeg's Matroska muxer rewrites tracks,
tags,
chapters,
and attachments according to what it maps.
The original bytes are not kept.

### Decode with FFmpeg instead of Symphonia

Running FFmpeg directly on the original file plays all three cleanly
(exit 0,
empty stderr with `-xerror`).
Tradeoff:
the desktop player sends only HE-AAC files to FFmpeg;
the proven refusal list is gone (D190),
and two of these answers are generic enough not to key safely;
the `test3.mkv` answer is also unsafe as a key because a free-format MP3 in
Matroska gives the same words while FFmpeg fails on it with exit 69 and no frames.
No answer from this page is a safe refusal-list entry on its own today.

## What does not work

- Passing the extension in `Hint` or leaving the `Hint` empty:
  the probe fails the same way.
- Building with all Symphonia features:
  `all` is already the probe's feature set,
  and no feature enables ContentEncoding handling.
- Trying another decoder for the same track:
  the compressed bytes are wrong before the decoder sees them.
- `mkvpropedit`:
  not tried for ContentEncoding,
  which is not an editable Matroska property.
- Relying on FFmpeg's error log:
  `test4.mkv`,
  another file in the same Matroska suite,
  causes a different EBML error that FFmpeg logs while still exiting 0.

## Upstream filing decision

`.out-of-scope/` has no exemption for Symphonia,
Matroska,
or ContentEncoding
(checked 2026-12-26 in this worktree).

Duplicate search on 2026-12-26 with `gh search issues --repo pdeljanov/Symphonia` for `ContentEncoding`,
`ContentCompAlgo`,
`lzo`,
`header stripping`,
and `32 bit FLAC`,
and `gh search prs --repo pdeljanov/Symphonia "header stripping"`:

- Open issue #678,
  `MKV: missing FlagDefault reads as not default, and header-stripped frames aren't restored`,
  reports the header-stripping half on 0.6.1 and `main` at commit `a0fded45fa47152393f544ce1a65fa56c9b3a46a`,
  with `test3.mkv` as reproduction.
- Open pull request #691,
  `mkv: Honor the default value of an omitted FlagDefault`,
  is under review and touches this area.
- No issue or pull request was found for lzo1x compression
  (algorithm 2) or for `flac_channel_layouts.mka`.

The six-constraint check stops at constraint 4:
`CONTRIBUTING.md` in the v0.6.1 tree says
`Do not use AI for any communications (e.g., issue or PR comments) unless it is being used for translation`
([CONTRIBUTING.md on v0.6.1][contributing]).
This agent writes no issue or comment there and makes no new repository.

Written by Claude:
the owner files issues personally.
What is worth filing is an additive comment by the owner on issue #678 for
the two files beyond its header-stripping reproduction:
lzo1x compression (`lzo.mka`) and the FLAC channel-layout file with settings `ff f8`
(`flac_channel_layouts.mka`).
The 768 kHz FLAC case on the sibling page is already fixed on main and is not worth filing.
The 32-bit FLAC case on the sibling page is worth filing;
open issue #692 already reports it and #585 with pull request #587 covers the side channel.
The free-format MP3 answer is not worth filing as a ContentEncoding bug:
it occurs without any ContentEncoding and FFmpeg fails on the same file.

Facts for the owner's additive comment on issue #678:

- `lzo.mka` from FFmpeg FATE uses ContentCompAlgo 2 (lzo1x) on a PCM track.
  Symphonia 0.6.1 decodes without an error but outputs compressed bytes as PCM:
  1,577 frames against FFmpeg's 16,384,
  with samples at magnitude 1.0 against FFmpeg's below 0.0044.
- `flac_channel_layouts.mka` from FFmpeg FATE uses ContentCompAlgo 3 with
  settings `ff f8` on two 6-channel FLAC tracks.
  Symphonia skips all packets with `IoError(Custom { kind: UnexpectedEof, error: "buffer underrun" })`
  and reports `unsupported: no packet of the track could be decoded`;
  FFmpeg decodes 48,128 frames at 48 kHz.
- Both are still present on `main` at `a0fded45fa47152393f544ce1a65fa56c9b3a46a`.
- Remuxing each with `ffmpeg -codec copy` restores full Symphonia decoding:
  `lzo.mka` to 16,384 frames and `flac_channel_layouts.mka` to 48,128 frames.
- The same schema declaration and unhandled `TrackElement::read` arm cover all ContentEncoding values at
  `symphonia-format-mkv/src/schema.rs:184-191` and `521-528`.

[contributing]: https://github.com/pdeljanov/Symphonia/blob/ee35874b571a35a9a6e15d3bc9a3aaf8f11fbeee/CONTRIBUTING.md?plain=1#L63-L76
[mp3-free-main]: https://github.com/pdeljanov/Symphonia/blob/a0fded45fa47152393f544ce1a65fa56c9b3a46a/symphonia-bundle-mp3/src/header.rs#L125-L128
[rfc9559-compalgo]: https://www.rfc-editor.org/rfc/rfc9559.html#section-5.1.4.1.31.6
[rfc9559-compsettings]: https://www.rfc-editor.org/rfc/rfc9559.html#section-5.1.4.1.31.7
[schema-elements]: https://github.com/pdeljanov/Symphonia/blob/ee35874b571a35a9a6e15d3bc9a3aaf8f11fbeee/symphonia-format-mkv/src/schema.rs#L184-L191
[schema-ids]: https://github.com/pdeljanov/Symphonia/blob/ee35874b571a35a9a6e15d3bc9a3aaf8f11fbeee/symphonia-format-mkv/src/schema.rs#L521-L528
[track-read]: https://github.com/pdeljanov/Symphonia/blob/ee35874b571a35a9a6e15d3bc9a3aaf8f11fbeee/symphonia-format-mkv/src/segment.rs#L372-L512
[track-other]: https://github.com/pdeljanov/Symphonia/blob/ee35874b571a35a9a6e15d3bc9a3aaf8f11fbeee/symphonia-format-mkv/src/segment.rs#L508-L511
[lacing-extract]: https://github.com/pdeljanov/Symphonia/blob/ee35874b571a35a9a6e15d3bc9a3aaf8f11fbeee/symphonia-format-mkv/src/lacing.rs#L145-L180

# Symphonia 0.6.1 ignores Matroska ContentEncodings and refuses or misreads valid files

**Written by Claude** on 2026-12-26.

## Symptom

Symphonia 0.6.1 ignores Matroska `ContentEncodings` on a track,
so compressed or header-stripped frames reach the codec unchanged.
Three valid files from public test suites show three results while FFmpeg
exits 0 with no error on each:

- `matroska-test-files/test_files/test3.mkv`,
  the official Matroska test suite file 3 with header removal on both tracks,
  fails with
  `decode error: unsupported feature: mpa: free bit-rate is not supported`,
  after 85 packets are skipped with
  `IoError(Custom { kind: UnexpectedEof, error: "buffer underrun" })`.
  FFmpeg decodes 2,354,688 frames.
- `fate/mkv/flac_channel_layouts.mka`,
  two 6-channel FLAC tracks with header removal and settings `ff f8`,
  fails with
  `unsupported: no packet of the track could be decoded`,
  after 12 skipped packets with
  `IoError(Custom { kind: UnexpectedEof, error: "buffer underrun" })`.
  FFmpeg decodes 48,128 frames at 48 kHz.
- `fate/mkv/lzo.mka`,
  a PCM track compressed with lzo1x,
  decodes without an error to 1,577 frames against FFmpeg's 16,384 frames.
  Its samples reach magnitude 1.0 while FFmpeg's PCM stays below 0.0044;
  after alignment the difference is larger than the signal,
  because Symphonia reads compressed bytes as PCM.

## Root cause

Symphonia's Matroska schema declares every ContentEncoding element at
[`symphonia-format-mkv/src/schema.rs:184-191`][schema-elements] and
[`schema.rs:521-528`][schema-ids]:

```rust
// symphonia-format-mkv-0.6.1/src/schema.rs:521-528
e.insert(0x6d80, E(MkvElement::ContentEncodings, EbmlDataType::Master, 3, 0xae));
e.insert(0x6240, E(MkvElement::ContentEncoding, EbmlDataType::Master, 4, 0x6d80));
e.insert(0x5034, E(MkvElement::ContentCompression, EbmlDataType::Master, 5, 0x6240));
e.insert(0x4254, E(MkvElement::ContentCompAlgo, EbmlDataType::Unsigned, 6, 0x5034));
e.insert(0x4255, E(MkvElement::ContentCompSettings, EbmlDataType::Binary, 6, 0x5034));
```

Nothing in the reader uses those elements.
`TrackElement::read` at
[`segment.rs:372-512`][track-read]
has no arm for `MkvElement::ContentEncodings`;
its fallback at
[`segment.rs:508-511`][track-other] only logs
`ignored {:?} child`.
`extract_frames` at
[`lacing.rs:145-180`][lacing-extract]
copies each block's bytes into `Frame.data` without prepending
`ContentCompSettings` or decompressing the block.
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

Section 5.1.4.1.31.7 defines `ContentCompSettings` at
[RFC 9559, section 5.1.4.1.31.7][rfc9559-compsettings]:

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

**Written by Claude**:
for `test3.mkv`,
the MP3 decoder receives frames without their `ff fb` MPEG
header,
falls out of sync,
and reports the misleading free-bit-rate error from
`symphonia-bundle-mp3/src/header.rs:128`.
For `flac_channel_layouts.mka`,
the FLAC decoder receives frames without
their `ff f8` sync code and fails each one.
For `lzo.mka`,
the PCM codec accepts every compressed byte and produces
garbage without an error.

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
and `test8.mkv`
open and decode in both Symphonia and FFmpeg,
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

## Verified workarounds

### Remux with FFmpeg

```sh
# remux with FFmpeg, which restores or decompresses ContentEncoding while reading
ffmpeg -y -hide_banner -loglevel error -i in.mkv -map 0 -codec copy out.mkv
```

On all three files the remux exits 0 and the same probe then reports success
to the end:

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
the current desktop player sends a file to FFmpeg only for an answer on
D190's proven-refusal list,
and two of these answers are generic enough not to key safely,
so only the `test3.mkv` answer is a suitable list entry today.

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

Duplicate search on 2026-12-26 with
`gh search issues --repo pdeljanov/Symphonia` for
`ContentEncoding`,
`ContentCompAlgo`,
`lzo`,
`header stripping`,
and `32 bit FLAC`,
and `gh search prs --repo pdeljanov/Symphonia "header stripping"`:

- Open issue #678,
  `MKV: missing FlagDefault reads as not default, and header-stripped frames aren't restored`,
  reports the header-stripping half on 0.6.1 and `main` at commit
  `a0fded45fa47152393f544ce1a65fa56c9b3a46a`,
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
This agent writes no issue or comment there.
The findings beyond issue #678 (lzo1x and the FLAC channel-layout file) could
be an additive comment by a person;
no posting is made here.
**Written by Claude**:
no filing is recommended while constraint 4 fails.

Draft for a person who chooses to post an additive comment on issue #678,
marked **do not post as-is by an AI**:

```markdown
Two more valid files show the same missing ContentEncoding handling on 0.6.1:

- `lzo.mka` from FFmpeg FATE uses ContentCompAlgo 2 (lzo1x) on a PCM track.
  Symphonia decodes without an error but outputs compressed bytes as PCM:
  1,577 frames against FFmpeg's 16,384, with samples at magnitude 1.0 against
  FFmpeg's below 0.0044.
- `flac_channel_layouts.mka` from FFmpeg FATE uses ContentCompAlgo 3 with
  settings ff f8 on two 6-channel FLAC tracks. Symphonia skips all packets as
  IoError buffer underrun and the player reports no packet could be decoded;
  FFmpeg decodes 48,128 frames.

Remuxing each with `ffmpeg -codec copy` restores all three files to full
Symphonia decoding in my run.
```

[contributing]: https://github.com/pdeljanov/Symphonia/blob/ee35874b571a35a9a6e15d3bc9a3aaf8f11fbeee/CONTRIBUTING.md?plain=1#L63-L76
[rfc9559-compalgo]: https://www.rfc-editor.org/rfc/rfc9559.html#section-5.1.4.1.31.6
[rfc9559-compsettings]: https://www.rfc-editor.org/rfc/rfc9559.html#section-5.1.4.1.31.7
[schema-elements]: https://github.com/pdeljanov/Symphonia/blob/ee35874b571a35a9a6e15d3bc9a3aaf8f11fbeee/symphonia-format-mkv/src/schema.rs#L184-L191
[schema-ids]: https://github.com/pdeljanov/Symphonia/blob/ee35874b571a35a9a6e15d3bc9a3aaf8f11fbeee/symphonia-format-mkv/src/schema.rs#L521-L528
[track-read]: https://github.com/pdeljanov/Symphonia/blob/ee35874b571a35a9a6e15d3bc9a3aaf8f11fbeee/symphonia-format-mkv/src/segment.rs#L372-L512
[track-other]: https://github.com/pdeljanov/Symphonia/blob/ee35874b571a35a9a6e15d3bc9a3aaf8f11fbeee/symphonia-format-mkv/src/segment.rs#L508-L511
[lacing-extract]: https://github.com/pdeljanov/Symphonia/blob/ee35874b571a35a9a6e15d3bc9a3aaf8f11fbeee/symphonia-format-mkv/src/lacing.rs#L145-L180

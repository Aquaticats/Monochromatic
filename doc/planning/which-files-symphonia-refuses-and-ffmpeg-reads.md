# Which public test files Symphonia 0.6.1 refuses or decodes differently

State of 2026-12-26T23:45:27-05:00.
**Written by Claude**.

This page records a search for files that Symphonia refuses or decodes wrongly
while FFmpeg reads them.
It goes with D190 in [the desktop player decisions](../../package/music-player/design/decisions.md),
which makes the project rule that a file Symphonia refuses without good reason goes to an installed FFmpeg,
but only for cases that are proven.
D190 names one proven family so far,
the WebM and Matroska files missing `MuxingApp`,
`WritingApp`,
or `EditionUID`
([its proof](../troubleshooting/symphonia-refuses-matroska-files-without-muxing-app-or-edition-uid.md)).

Note added 2026-12-27 (**Written by Claude**):
the player's proven refusal list is empty now.
Our fork's Symphonia reads every file on the recommended list below
(Matroska missing elements and junk before Tracks,
WAV IMA ADPCM with 3 bits,
32-bit FLAC),
and 768 kHz FLAC too,
so `decode_refusals.rs`,
its FFmpeg fallback and the list's tests are gone;
the fixtures stay as tests that Symphonia reads those files.
The owner's decision for FFmpeg stands for everything Symphonia cannot decode,
such as HE-AAC.

## What was run

A rented Ubuntu machine,
destroyed after the run,
held the files and the harness.
No stranger file came to this computer or into the repository,
and this page names only file names,
sizes,
and results.

Collections downloaded on 2026-12-26:

- FFmpeg FATE samples,
  directories `wav`,
  `vorbis`,
  `opus`,
  `ogg-opus`,
  `ogg-vorbis`,
  `ogg-flac`,
  `ogg`,
  `aac`,
  `mp3-conformance`,
  `mpegaudio`,
  `lossless-audio`,
  `mkv`,
  `mov`,
  and `audio-reference` under `https://fate-suite.ffmpeg.org/`.
- IETF CELLAR FLAC decoder testbench,
  `https://github.com/ietf-wg-cellar/flac-test-files`,
  groups `subset`,
  `uncommon`,
  and `faulty`,
  CC0 per its `README.txt`.
- Matroska test files,
  `https://github.com/ietf-wg-cellar/matroska-test-files`,
  test files 1 to 8,
  whose `readme.md` calls them the minimum support a Matroska player should have.
- libwebm test data,
  `https://github.com/webmproject/libwebm`,
  `testing/testdata` WebM and Matroska files.
- FFmpeg public sample archive,
  `https://samples.ffmpeg.org/`,
  directories `flac`,
  `AIFF`,
  `ogg/Vorbis`,
  `ogg/flac-in-ogg`,
  `Matroska`,
  `A-codecs/AAC`,
  `A-codecs/MP3`,
  `MPEG-4`,
  and `opus`.
- Opus official test vectors,
  `https://opus-codec.org/static/testvectors/opus_testvectors.tar.gz`,
  whose 12 `.bit` files are raw Opus packets,
  plus the FATE `opus/testvector01.mka` to `testvector12.mka` wrappers and their `.dec` reference decodes.

Files were kept only for the desktop player's `AUDIO_EXTENSIONS`
(`package/music-player/desktop-app/src/playback.rs`) plus `.webm`,
`.mkv`,
and `.mka`,
which D190 adds to the player's list.
The run covered 342 media files:
147 from FATE,
86 from the FLAC testbench,
38 from libwebm,
8 from the Matroska test suite,
and 63 from the FFmpeg sample archive.
The 12 raw Opus `.bit` files were fetched too;
they are bare Opus packet streams with no container,
outside the player's container probe,
so they are not counted among the 342.
The same 12 test vectors were run through their FATE `.mka` Matroska wrappers,
and their official `.dec` files served as the sound reference.

Versions:

- Symphonia 0.6.1 from crates.io,
  tag `v0.6.1`,
  commit `ee35874b571a35a9a6e15d3bc9a3aaf8f11fbeee`.
- Symphonia `main` at commit `a0fded45fa47152393f544ce1a65fa56c9b3a46a`,
  read from a GitHub archive.
- FFmpeg and `ffprobe` 6.1.1-3ubuntu5.
- Reference `flac` 1.4.3 and `mkvinfo` from MKVToolNix v82.0.
- `rustc` 1.103.0-nightly (2026-12-22),
  Python 3.12 with NumPy 1.26.4.

The harness is in the task scratch folder
`~/temp/agent/which-files-symphonia-refuses-and-ffmpeg-reads-scratch/keep/harness.rs`.
It mirrors `package/music-player/desktop-app/src/decode.rs` and `opus.rs`:

- it probes with a `Hint` carrying the file extension,
  `FormatOptions::default()`,
  and `MetadataOptions::default()`;
- it takes `format.first_track_known_codec(TrackType::Audio)`;
- Opus tracks go to the `opus` crate at 48 kHz,
  mono or stereo only,
  with `track.delay` as pre-skip and the shared pre-skip slice step;
- other tracks go to `make_audio_decoder` with default `AudioDecoderOptions`;
- `DecodeError` and `IoError` packets are skipped and `ResetRequired` ends the track,
  as the player's decode loop does;
- `analyze.py` in the same folder ran FFprobe and `ffmpeg -map 0:a:0 -f f32le -acodec pcm_f32le` on every file,
  compared frame counts and PCM,
  and recorded FFmpeg stderr.
- FFmpeg was also run with `-xerror` on the cases named under "Cases for the player's refusal list";
  each exited 0,
  and the stderr messages are stated where they matter.

Limits of the run:
the harness did not invoke the player's existing FFmpeg fallback for HE-AAC profile tracks,
so a valid HE-AAC track whose Symphonia answer is `Unsupported` would already go to FFmpeg in the player;
and it did not measure seeking,
only opening and linear decoding to the end.

## Counts

Of the 342 files:

- 133 opened and decoded in both Symphonia and FFmpeg.
  Of these,
  132 were compared in PCM:
  95 were bit-exact,
  including every FLAC file that both decoded (72 files),
  and the rest differed only in lossy decoder rounding or tail padding.
- 83 were refused by Symphonia while FFmpeg exited 0.
- 90 failed in both.
  Most of these are video-only WebM files with no audio track,
  or codecs neither program has.
- 30 opened and decoded in both but differed in sound or length.
- 2 decoded in Symphonia without an error but differed in a lossless file.
- 3 decoded in Symphonia with some packets skipped by its decode loop.
- 1 opened and decoded in Symphonia while FFmpeg refused it:
  `flac-test-files/faulty/07`,
  whose metadata blocks precede its `STREAMINFO` block.
  The FLAC testbench lists it as faulty.

The counts by collection,
with the statuses in the order both ok,
Symphonia refused and FFmpeg played,
both failed,
Symphonia differed in lossy sound,
Symphonia differed in lossless sound,
Symphonia ok with skipped packets,
and Symphonia ok while FFmpeg failed:

- FATE:
  24,
  56,
  43,
  22,
  1,
  1, 0.
- FLAC testbench:
  72,
  7,
  5,
  0,
  1,
  0, 1.
- libwebm:
  0,
  1,
  35,
  2,
  0,
  0, 0.
- Matroska test suite:
  5,
  3,
  0,
  0,
  0,
  0, 0.
- FFmpeg sample archive:
  32,
  16,
  7,
  6,
  0,
  2, 0.

The 83 refusals group into 22 distinct Symphonia answers.
Many files share one answer and one cause,
so the sections below group them.

## What Symphonia main mends

All 342 files were run again against Symphonia `main` at `a0fded45fa47152393f544ce1a65fa56c9b3a46a`.
One file changed result:

- `flac-test-files/uncommon/06 - samplerate 768kHz.flac` was refused by 0.6.1 and opens on main,
  decoding 8,049,619 frames to the end.
  The fix is the 20-bit STREAMINFO bound in `symphonia-common/src/xiph/audio/flac/mod.rs`,
  which main checks only for zero instead of `> 655_350`.
  It is reported and closed upstream as issue #595.

No other file in the 342 changed its answer,
frame count,
or skipped-packet count.
The 32-bit FLAC file still decodes to different samples on main:
303,502 of 1,031,154 interleaved samples differ from the reference decode,
maximum absolute difference 1.01677,
RMS difference 0.07745.
Open upstream issue #692,
issue #585,
and pull request #587 cover that 32-bit stereo FLAC fault;
[the FLAC troubleshooting page][flac-page] records the two faults and a prototype patch.

The fork [`Aquaticat/Symphonia`](https://github.com/Aquaticat/Symphonia)
mends further faults beyond the makers' `main` (D195);
these pages record the new ones:

- [Symphonia 0.6.1 plays the AAC lead-in and tail padding of an MP4 or M4A file](../troubleshooting/symphonia-aac-in-mp4-plays-lead-in-and-tail-padding.md)
- [Symphonia 0.6.1 lands a backward Matroska seek without a usable cue far after the place](../troubleshooting/symphonia-matroska-backward-seek-without-cue-lands-far-after-the-place.md)
- [Symphonia 0.6.1 lands an ADPCM WAV or AIFF seek after the end of the file](../troubleshooting/symphonia-adpcm-seek-lands-after-the-end-of-a-wav-or-aiff.md)
- [Symphonia 0.6.1 reads a Matroska or WebM Info title and never hands it on](../troubleshooting/symphonia-matroska-info-title-is-not-handed-on.md)
- [Symphonia 0.6.1 ends an unknown-size Matroska Segment with an unexpected-Eof error](../troubleshooting/symphonia-matroska-unknown-size-segment-ends-with-unexpected-eof.md)
- [Symphonia 0.6.1 gives blocks the wrong times after a jump to a cue inside a Matroska cluster](../troubleshooting/symphonia-matroska-times-are-wrong-after-a-jump-to-a-cue-inside-a-cluster.md)

Two smaller mends have no page of their own.
The Matroska reader now takes the length of an Opus packet from the packet's own first bytes when neither the block nor the track states a duration (`symphonia-format-mkv/src/lacing.rs`),
where the fork had used 0 and left the padding at the end of a song uncut,
while 0.6.1 cuts nothing at all.
The Ogg Opus packet-length reader now reads all six bits of the number of frames of a code 3 packet in `symphonia-common/src/xiph/audio/opus/mod.rs`;
`symphonia-format-ogg/src/mappings/opus.rs` had masked `0b11111` instead of the six bits RFC 6716 section 3.2.5 requires,
so a packet of 32 or more frames had a wrong length,
and nobody met such a file.

## Symphonia is wrong or lacks a valid feature

### Matroska ContentEncodings are ignored

Files:

- `matroska-test-files/test_files/test3.mkv`:
  refused with `decode error: unsupported feature: mpa: free bit-rate is not supported`
  (`Decode(Unsupported("mpa: free bit-rate is not supported"))`),
  85 packets already skipped with `IoError(Custom { kind: UnexpectedEof, error: "buffer underrun" })`.
  FFmpeg exits 0 with no error and decodes 2,354,688 frames.
- `fate/mkv/flac_channel_layouts.mka`:
  refused with `unsupported: no packet of the track could be decoded`
  after 12 skipped packets with `IoError(Custom { kind: UnexpectedEof, error: "buffer underrun" })`.
  FFmpeg exits 0 with no error and decodes 48,128 frames at 48 kHz,
  six channels.
- `fate/mkv/lzo.mka`:
  decodes without an error but writes 1,577 frames of compressed bytes read as PCM instead of 16,384 frames.
  The samples reach magnitude 1.0 while FFmpeg's PCM stays below 0.0044;
  after alignment the difference is larger than the signal.
  FFmpeg exits 0 with no error.

Cause in Symphonia 0.6.1:
the schema declares `ContentEncodings`,
`ContentCompression`,
`ContentCompAlgo`,
and `ContentCompSettings`
([`schema.rs:184-191` and `schema.rs:521-528`][mkv-schema]),
but no code reads them.
`TrackElement::read` in [`segment.rs:372-512`][mkv-track-read] has no arm for `ContentEncodings`,
`extract_frames` passes block bytes through unchanged at [`lacing.rs:145-180`][mkv-lacing],
and `MkvReader` never prepends `ContentCompSettings` or decompresses a compressed frame.
`test7.mkv` has no ContentEncoding,
so this is not the cause of the damaged test 7 refusal.

What RFC 9559 says:
Section 5.1.4.1.31.6 defines `ContentCompAlgo` at [RFC 9559, section 5.1.4.1.31.6][rfc9559-compalgo].
Table 23 gives value 3 as Header Stripping,
and Section 5.1.4.1.31.7 says `ContentCompSettings` holds
"the bytes that were removed from the beginning of each frame of the track"
([RFC 9559, section 5.1.4.1.31.7][rfc9559-compsettings]).
The same section says a Matroska Reader SHOULD support methods other than bzlib and lzo1x,
which includes Header Stripping,
and MAY support lzo1x.
`test3.mkv` uses algorithm 3 with settings `ff fb` on the MP3 track and `00 00` on the video track;
`flac_channel_layouts.mka` use algorithm 3 with settings `ff f8` on two FLAC tracks;
`lzo.mka` uses algorithm 2 (lzo1x).

Upstream status:
open issue #678 reports the header-stripping half on 0.6.1 and `main`,
with `test3.mkv` as its reproduction,
and open pull request #691 is the fix under review.
No issue was found for algorithm 2 or for the FLAC channel-layout file.
A free-format MP3 in Matroska also answers `decode error: unsupported feature: mpa: free bit-rate is not supported`
without any ContentEncoding,
and FFmpeg 6.1.1 exits 69 with `Header missing` and writes 0 frames on it;
so that answer alone is not safe as a refusal-list key.
The web page for this case is
[the ContentEncodings troubleshooting page](../troubleshooting/symphonia-ignores-matroska-content-encodings.md).

### FLAC 32-bit samples decode to wrong values

File:
`flac-test-files/uncommon/05 - 32bps audio.flac`.
Symphonia reports success,
515,577 frames at 44.1 kHz stereo,
and writes different PCM from FFmpeg and from the reference decoder.
Of 1,031,154 interleaved samples,
303,502 differ from the reference on `main` at `a0fded45`;
maximum absolute difference is 1.01677,
RMS difference 0.07745,
with no length difference.
Only 97 differ by exactly 2^31.
The reference `flac` 1.4.3 decoder and FFmpeg agree bit for bit.
The first wrong frame is 16384,
where the file switches from `INDEPENDENT` to `MID_SIDE` stereo with LPC order 5.

Written by Claude:
there are two independent faults in the decoder,
not the predictor wrapping an earlier reading blamed.
First,
`decorrelate_mid_side` at [`decoder.rs:71-74` on main][flac-decorrelate-main]
computes `(*m << 1)` and the two additions in `i32`,
so 32-bit mid samples at or beyond half full scale lose the top bit.
A patch that only widens that combine to `i64` changes 1,331 samples of
`uncommon/05` by exactly 2^31 and leaves 303,405 wrong.
Second,
the side subframe is 33 bits wide for a 32-bit stream,
as RFC 9639 Section 4.2 requires one extra bit
([RFC 9639, section 4.2][rfc9639-decorrelation]),
but it is read with `bits_per_sample + 1` into `i32` at [`decoder.rs:201-215` on main][flac-side-main]
through `read_bits_leq32`.
In a debug build that panics at `bit.rs:569`;
in release it truncates side samples.
The full prototype patch on [the FLAC troubleshooting page][flac-page] decodes the side channel in `i64`,
makes `uncommon/05` and the invented 32-bit mid-side fixture bit-exact,
leaves all other FLAC testbench files unchanged,
and keeps 16-bit and 24-bit decode speed inside run-to-run noise.
RFC 9639 allows 4 to 32 bits per sample in Section 1 and lists 32 bits in Section 9.1.4
([RFC 9639, section 9.1.4][rfc9639-bitdepth]),
and its Appendix A says decoders must choose data types large enough not to overflow
([RFC 9639, appendix A.1][rfc9639-numerics]).
The file stays wrong on `main` at `a0fded45`;
open issue #692,
issue #585,
and pull request #587 report and fix the 32-bit side channel.
The reference testbench README lists it as a 32-bit uncommon file.

### FLAC STREAMINFO sample rates above 655350 Hz are refused

File:
`flac-test-files/uncommon/06 - samplerate 768kHz.flac`.
Answer from Symphonia 0.6.1:
`decode error: malformed stream: flac: stream sample rate out of bounds`
(`Decode(DecodeError("flac: stream sample rate out of bounds"))`),
after which FFmpeg decodes 8,049,619 frames.
Cause:
[`symphonia-common/src/xiph/audio/flac/mod.rs:147-151`][flac-rate-061]
rejects any STREAMINFO sample rate above `655_350`.
RFC 9639 Section 1 allows sample rates from 1 to 1,048,575 Hz,
and Section 8.2 stores the rate in a 20-bit field
([RFC 9639, section 8.2][rfc9639-streaminfo]).
Open issue #595 reported exactly this and it is fixed on `main`;
the 0.6.1 release still carries the check.
The web page for this case is [the FLAC valid-extremes troubleshooting page][flac-page].

### Matroska Opus codec delay and end trimming are not carried to the player

This is a length difference,
not a refusal.
`fate/mkv/codec_delay_opus.mkv` has a Matroska `CodecDelay` of 0.0065 s,
312 frames at 48 kHz.
Symphonia reports `Track::delay` as `None`,
so the player's `OpusSource` uses pre-skip 0 and outputs 49,920 frames against FFmpeg's 48,902.
After shifting by 312 frames the sound matches to -138.9 dB,
and the length difference is 706 frames.
The file's `CodecDelay` is read into `TrackState` at [`segment.rs:424-426`][mkv-codec-delay] and
[`demuxer.rs:295`][mkv-codec-delay-dstate],
but no code copies it into `Track.delay`;
`DiscardPadding` is read at [`segment.rs:1185`][mkv-discard-padding] and is not exposed as a packet trim.
RFC 9559 defines `CodecDelay` and `DiscardPadding` for exactly this
([RFC 9559, section 5.1.4.1.11][rfc9559-codecdelay]).
The same lag appears in `fate/opus/silk-lbrr-mono.mka`
(308 frames),
`fate/ogg/intro-partial.opus` (604 extra tail frames),
and `fate/mov/opus-timescale32000-trim.mp4` (120 extra frames).
`fate/mkv/opus-rate44100.mka` is silent on both sides and differs only by 864 frames.
Chained Ogg files
(`fate/ogg-opus/chained-meta.ogg`,
5,448 against 9,600 frames,
and `fate/ogg-vorbis/chained-meta.ogg`,
1,323 against 2,518) stop at the first link because the player treats `ResetRequired` as the end of the track,
which is a player choice rather than a Symphonia defect.
`libwebm/testing/testdata/discard_padding.webm` and `accurate_cluster_duration_two_tracks.webm`
differ in alignment by 6 and 8 frames with equal frame counts on both sides.

### FLAC file starting with an ID3v2 tag

File:
`samples/flac/starts_with_id3v2.flac`.
Symphonia probes it as FLAC,
decodes 720,896 frames,
then fails with `decode error: unexpected end of file`
(`IoError(Kind(UnexpectedEof))`).
FFmpeg exits 0 with 721,476 frames.
The sample's own text file says it is an Exact Audio Copy oddity that FFmpeg supports in its raw FLAC demuxer;
reference `flac -t` 1.4.3 also reports `ERROR during decoding` on it.
RFC 9639 Section 6 requires the `fLaC` marker at the beginning of the stream.
**Written by Claude**:
this is a legacy oddity rather than a valid file,
and the generic EOF answer is not a safe key for a fallback list.

### MP4 files without an `ftyp` atom

Files:
`samples/MPEG-4/CDR-Dinner_LAN_800k.mp4` and `samples/MPEG-4/Concession_LAN_800k.mp4`.
Symphonia's probe returns `decode error: unsupported feature: core (probe): no suitable format reader found`.
The ISO MP4 probe declares the top-level marker `ftyp`
([`demuxer.rs:599-604`][isomp4-probe]),
and these files begin with a `skip` atom followed by `mdat`,
with no `ftyp`.
FFmpeg exits 0 but logs AAC errors
(`Prediction is not allowed in AAC-LC`) on both,
so they are damaged legacy samples as well as missing `ftyp`.
ISO/IEC 14496-12 defines the File Type Box (`ftyp`) as the file-type declaration.

### AAC decoder features Symphonia lacks

Twenty-seven files in FATE `aac`,
`samples/A-codecs/AAC`,
and `Matroska` carry AAC or MPEG-4 ALS that Symphonia answers with `Unsupported`,
while FFmpeg exits 0 with no error unless noted:

- 13 files answer `decode error: unsupported feature: common (mp4a): program config element`
  (`Unsupported("common (mp4a): program config element")`).
  Three of them are HE-AAC profile
  (`al_sbr_cm_48_5.1.mp4`,
  `al_sbr_ps_04_new.mp4`,
  `al_sbr_ps_06_new.mp4`),
  which the player would already send to FFmpeg through its HE-AAC fallback.
  The rest include LC,
  Main,
  and 8-channel files such as `al22_chCfg0PCE_44.mp4`,
  `am00_88.mp4`,
  and `am05_44.mp4`.
  Source:
  [`symphonia-common/src/mpeg/audio/mod.rs:290`][aac-pce].
- 3 files answer `aac: aac too complex`
  ([`aac/mod.rs:96`][aac-complex]):
  `fate/aac/er_ad6000np_44_ep0.mp4`,
  `samples/A-codecs/AAC/8_Channel_ID.m4a`,
  `samples/Matroska/ticket-a_aac.mkv`.
- 3 files answer `common (mp4a): ELD config`
  ([`mpeg/audio/mod.rs:367`][aac-eld]):
  `er_eld1001np_44_ep0.mp4`,
  `er_eld2000np_48_ep0.mp4`,
  `er_eld2100np_48_ep0.mp4`.
- 1 file answers `aac: channels or channel layout is required`
  ([`aac/mod.rs:87`][aac-channels]):
  `fate/aac/ap05_48.mp4`.
- 7 files are MPEG-4 ALS in `fate/lossless-audio/als_*.mp4`,
  answered `common (mp4a): ALS config`
  ([`mpeg/audio/mod.rs:361`][aac-als]).
  `als_07_2ch192k32bF.mp4` also logs an FFmpeg decoding error.

ISO/IEC 14496-3 defines Program Config Element,
ER AAC ELD,
and MPEG-4 ALS as AAC/MPEG-4 Audio tools;
Symphonia 0.6.1 does not implement them.
**Written by Claude**:
these are codec features Symphonia does not have,
not refusals of a valid file by a strict reader,
so D190's refusal list does not cover them.
They are the same class as the HE-AAC fallback the player already has
for measurement and playback.

### Codecs Symphonia does not have in other containers

- `fate/mkv/wavpack_missing_codecprivate.mka`:
  `decode error: unsupported feature: core (codec): unsupported audio codec`
  ([`symphonia-core/src/codecs/registry.rs:339`][codec-unsupported]);
  the WavPack codec crate exists in the Symphonia tree but is not in the `all` feature set.
  FFmpeg exits 0 with 44,100 frames.
- `samples/AIFF/luckynight.aif` (IMA QuickTime ADPCM,
  `adpcm_ima_qt`) and `samples/AIFF/o2_726.aiff` (G.726 LE,
  `adpcm_g726le`):
  `decode error: unsupported feature: aifc: compression type not supported`
  ([`aiff/chunks.rs:287`][aifc-compression]).
  FFmpeg exits 0 on both.
  AIFF-C specifies compression identifiers in the `COMM` chunk;
  these use ADPCM compression types.
- `fate/wav/FLCL_Ending_My-short.wav`:
  `decode error: unsupported feature: wav: unsupported wave format`
  ([`wave/chunks.rs:472`][wav-format]);
  FFmpeg recognises WMAv2 and exits 0 with errors in stderr.
- `fate/mov/mov_neg_first_pts_discard_vorbis.mp4`:
  `unsupported: no audio track`,
  because the QuickTime sample entry `msVo` (Vorbis) is not mapped to a known codec by Symphonia's `stsd` reader;
  FFmpeg exits 0 with no error and decodes 238,592 frames.
  Vorbis in QuickTime uses the `msVo` sample description,
  which QuickTime defines as a sample entry.
- Four Opus files answer `unsupported: opus: 6 channels (only mono/stereo supported)`
  in `package/music-player/desktop-app/src/opus.rs`:
  `fate/mov/opus-timescale1000-full.mp4`,
  `fate/mov/opus-timescale1000-trim.mp4`,
  `fate/opus/tron.6ch.tinypkts.mka`,
  and `libwebm/testing/testdata/bbb_480p_vp9_opus_1second.webm`.
  RFC 7845 defines multichannel Opus through channel mapping families;
  the limit is the player's libopus wrapper,
  not Symphonia.

## Symphonia is too strict about a rule no player needs

### WAV whose RIFF length is 12 bytes short

File:
`fate/audio-reference/divertimenti_2ch_96kHz_s24.wav`.
Answer:
`decode error: malformed stream: riff: chunk length exceeds parent (list) chunk length`
(`DecodeError("riff: chunk length exceeds parent (list) chunk length")`) at [`common.rs:108`][riff-parent].
The RIFF header declares size 11,520,060 but the file is 11,520,080 bytes,
so the `data` chunk ends 12 bytes past the declared RIFF end.
The `fmt` chunk is a valid 40-byte `WAVE_FORMAT_EXTENSIBLE` with format `0xfffe`,
2 channels,
192 kHz,
24-bit,
the `fact` chunk is 4 bytes,
and `data` holds exactly 11,520,000 bytes,
10 seconds of 24-bit stereo.
FFmpeg exits 0 with no error and decodes 1,920,000 frames.
The WAVE specification (Microsoft Multimedia Programming Interface and Data Specifications 1.0,
mirrored by McGill's WAVE page) defines the master RIFF chunk size as the sum of its contents
([WAVE file format, master RIFF chunk][wave-riff]),
so the file breaks that field.
`package/music-player/desktop-app/src/decode.rs` never reads tags and needs only the audio frames;
a RIFF length 12 bytes short does not hide the audio.
**Written by Claude**:
the file breaks the RIFF length rule,
and FFmpeg proves the audio plays,
so this is a too-strict refusal of a rule no player needs.

### WAV IMA ADPCM with `wBitsPerSample` 3

File:
`fate/wav/IMAADPCM_3bits.wav`.
Answer:
`decode error: malformed stream: wav: bits per sample for fmt_adpcm must be 4 bits`
(`DecodeError("wav: bits per sample for fmt_adpcm must be 4 bits")`) at [`wave/chunks.rs:125`][wav-adpcm].
The `fmt` chunk has format tag 17 (IMA ADPCM),
2 channels,
44.1 kHz,
`nBlockAlign` 2048,
`nAvgBytesPerSec` 33192,
and `wBitsPerSample` 3.
FFmpeg exits 0 with no error and decodes 219,633 frames.
The WAVE format defines `wBitsPerSample` in the `fmt` chunk
([WAVE file format, fmt chunk][wave-fmt]);
the Microsoft IMA ADPCM format specification sets it to 4,
and the compressed data decodes in 4-bit nibbles regardless.
**Written by Claude**:
the 3 is a field violation that no player needs,
because the block align and the nibble width determine decoding;
FFmpeg plays the file to the end.

### FLAC with the old variable-block-size header

File:
`flac-test-files/subset/27 - old format variable blocksize file created with Flake 0.11.flac`.
Symphonia's probe returns `decode error: unexpected end of file`
(`IoError(Kind(UnexpectedEof))`),
while reference `flac -t` 1.4.3 passes and FFmpeg decodes 1,133,090 frames.
The file is 2,215,845 bytes with a normal `STREAMINFO`,
one Vorbis comment from `Flake0.11`,
and one 4,096-byte padding block.
`FlacReader::init_with_metadata` ends with `parser.resync(&mut reader)?`
([`demuxer.rs:181`][flac-resync]),
and `resync` rejects the old variable-block headers
([`parser.rs:514-552`][flac-resync-fn]),
scanning to EOF.
RFC 9639 Appendix B.1 records that variable block size streams made before
FLAC 1.2.0 were not marked by a blocking strategy bit
([RFC 9639, appendix B.1][rfc9639-appb1]),
and this file follows that old form.
**Written by Claude**:
the file is valid for the reference decoder and the IETF testbench lists it in the subset group,
but the answer is a generic EOF that other damaged files also produce,
so it cannot safely key a refusal list.

### Matroska with junk bytes after an unknown-size Segment header

File:
`matroska-test-files/test_files/test4.mkv`.
Answer:
`decode error: malformed stream: mkv: missing Tracks element`
(`DecodeError("mkv: missing Tracks element")`) at [`demuxer.rs:222`][mkv-missing-tracks].
The Matroska test suite's `readme.md` calls file 4 the live stream recording,
whose master elements have no known size,
and says the files represent the minimum support a player should have.
The file starts the Segment with the unknown-size VINT `ff`,
then has 134 bytes of `0x0a` starting at offset 35,
and `mkvinfo -v` says `Error in the Matroska file structure at position 35. Resyncing ...
Resyncing successful at position 169`.
FFmpeg exits 0 with that EBML error on stderr and decodes 3,283,200 frames.
Symphonia's scan loop `while let Ok(Some(header)) = it.next_header()`
([`demuxer.rs:112`][mkv-scan-loop]) stops when the first `0x0a` header is invalid,
so it never reaches `Tracks` at the resynchronised position.
RFC 9559 and RFC 8794 allow unknown-size master elements;
the `0x0a` padding is an EBML error that FFmpeg and `mkvinfo` skip.
**Written by Claude**:
the unknown-size Segment is valid and the junk bytes are not,
so this is a too-strict refusal in the EBML scanner;
the file is from the official Matroska suite.

## Files that are damaged and refusal is right

These files FFmpeg plays partially or with error logs,
but the file breaks a manifest rule:

- Damaged FLAC testbench files:
  `faulty/01 - wrong max blocksize.flac`,
  `faulty/04 - wrong number of channels.flac`,
  `faulty/10 - invalid vorbis comment metadata block.flac`.
  Answers:
  `decode error: unexpected end of file` for the first two,
  `decode error: out of bounds`
  (`IoError(Custom { kind: UnexpectedEof, error: "out of bounds" })`) for the third.
  RFC 9639 Section 8.2 leaves decoder behavior unspecified for incorrect
  STREAMINFO and Section 11 requires metadata length checks.
- FLAC streams not stored with a `fLaC` marker:
  `uncommon/10 - file starting at frame header.flac` answers
  `unsupported feature: core (probe): no suitable format reader found`,
  and `uncommon/11 - file starting with unparsable data.flac` answers `decode error: unexpected end of file`.
  RFC 9639 Section 6 requires the `fLaC` marker at the start of a stored file;
  the testbench README describes both as multicast stream simulations.
- Truncated Ogg files:
  19 files in `fate/vorbis` named `*_small.ogg` are each exactly 100,000 bytes,
  and every one is cut inside the body of its last Ogg page,
  with no EOS page.
  Symphonia answers `decode error: unexpected end of file`
  (`IoError(Kind(UnexpectedEof))`) after decoding all complete frames;
  FFmpeg exits 0 with no stderr and returns the same frame count.
  RFC 3533 requires complete pages and an EOS page on the last page
  ([RFC 3533, section 6][rfc3533-pages]).
  `samples/ogg/flac-in-ogg/old_flac_in_ogg_flac_1_0_4.ogg` is also cut inside
  its last page body (7,621,280 bytes against 7,622,350 needed).
- `fate/aac/foo.aac`:
  `decode error: unexpected end of file`,
  and FFmpeg also logs `Packet corrupt` and `decode_band_types: Input buffer exhausted` on it.
- Eight Matroska samples with `unsupported feature: mkv: missing segment element`:
  `fate/mkv/1242-small.mkv`,
  `fate/mkv/test7_cut.mkv`,
  `samples/Matroska/Mushishi24-head.mkv`,
  `samples/Matroska/RA_missing_timestamps.mkv`,
  `samples/Matroska/h264-TTA.mkv`,
  `samples/Matroska/mkv_no_stream_found.mkv`,
  `samples/A-codecs/AAC/Music Station Super Live - 2011.12.23.mkv`,
  `samples/A-codecs/AAC/faad2-fail.mkv`.
  FFmpeg logs `File ended prematurely` or `Invalid track number 87` on these,
  and several names say `small`,
  `cut`,
  or `head`.
  The `missing segment element` answer is [`demuxer.rs:96`][mkv-missing-segment].
- `matroska-test-files/test_files/test7.mkv`:
  `decode error: malformed stream: mkv: unvalid track number for block`
  ([`lacing.rs:154`][mkv-track-number]) after 49,152 frames.
  The Matroska readme calls it damaged,
  with an invalid element at offset 451417 to skip;
  FFmpeg logs `Invalid track number 87`.
- Two Matroska samples refuse with the already proven `decode error: malformed stream: mkv: missing info writing app`:
  `samples/Matroska/rm-in-mkv.mkv` and `samples/Matroska/sample_44_2_16_TTA.mka`.
  They belong to the existing family page,
  and FFmpeg also logs errors on both.
- `fate/wav/FLCL_Ending_My-short.wav`:
  `unsupported feature: wav: unsupported wave format`,
  WMAv2 in WAV;
  FFmpeg exits 0 but logs `Input packet size too small` and decoder errors.

## Refusals and differences that are not refusals of valid files

- Opus official test vectors:
  the 12 FATE `.mka` wrappers all decode in the player's libopus path to the
  same length as their official `.dec` reference files.
  Reference RMS error is 0 for test vectors 02,
  03,
  and 04,
  at most 0.00158 for the rest,
  and FFmpeg's native Opus decoder is farther from `.dec` on 10 of the 12
  (for example 0.00583 on vector 02 and 0.00488 on vector 12).
  The eight `symphonia_lossy_differs` results on these files came from comparing against FFmpeg's native decoder,
  not from a player defect.
- Vorbis files whose decode differs from FFmpeg:
  `fate/vorbis/6.ogg` (6 channels) has the same 257,411 frames but differs
  from FFmpeg's native Vorbis decoder by -11.57 dB after alignment.
  The FATE `6.pcm` reference decode was not downloaded,
  so which decoder is right is not proven here;
  this needs a follow-up.
  `samples/ogg/Vorbis/1sec.ogg` differs by 117 frames of tail
  (44,608 against 44,491) and matches to -138.1 dB after alignment.
- MP4 AAC priming:
  `fate/mov/440hz-10ms.m4a` and `fate/mov/mixed_two_mdats.mp4` decode 3,072 frames in Symphonia against 960 in FFmpeg;
  the first 2,112 frames are AAC priming,
  and Symphonia's remaining 960 frames match FFmpeg to 4.2e-7.
  Symphonia does not expose the MP4 edit list trim to the player;
  [the MP4 AAC lead-in and tail padding page](../troubleshooting/symphonia-aac-in-mp4-plays-lead-in-and-tail-padding.md)
  records that fault and the fork's mend.
- HE-AAC SBR:
  `fate/aac/al_sbr_cm_48_2.mp4`,
  `fate/aac/sbr_edit_end.mp4`,
  and `samples/A-codecs/AAC/ct_nero-heaac.mp4` decode in Symphonia at
  24,000 or 22,050 Hz while FFmpeg decodes at 48,000 or 44,100 Hz,
  and `fate/aac/al_sbr_sr_48_2_fsaac48.mp4` differs at 48 kHz.
  This is the existing HE-AAC SBR limitation recorded in [the HE-AAC page](../troubleshooting/symphonia-he-aac-sbr.md).
- MP3 files with FFmpeg and Symphonia tail or priming differences:
  `samples/A-codecs/MP3/Ed_Rush_-_Sabotage.mp3`,
  `ascii.mp3`,
  `broken-first-frame.mp3`,
  and `mp3_with_embedded_albumart.mp3` differ by one or two MP3 frames in length,
  around -120 dB when aligned.
  `SegvMPlayer0.90.mp3` skips one packet with `DecodeError("mpa: invalid block_type")`,
  which shifts the rest by one frame,
  so it differs by -8.9 dB with a 1,152-frame lag.
  `samples/A-codecs/MP3/Boot to the Head.MP3` skips 25 packets with
  `DecodeError("mpa: invalid audio buffer signal spec for packet")`,
  and FFmpeg logs `Header missing` errors on it.
  `fate/mpegaudio/packed_maindata.mp3.mp4` skips 278 packets with `mpa: invalid packet length`,
  and FFmpeg also logs `Header missing` and invalid-data errors;
  that file is not a clean MP3 stream.
- All other `symphonia_ok` differences in the run are one of:
  the Opus reference-vector case,
  the Matroska ContentEncoding case,
  the FLAC 32-bit case,
  the HE-AAC SBR case,
  the MP4 AAC priming case,
  the Matroska CodecDelay case,
  or the MP3 frame-length case listed in this section.

## Cases for the player's refusal list

D190 requires the format,
the exact words Symphonia answers with,
and a page that proves the file is valid or that the missing entry is not needed.
For a file that plays with the wrong sound,
D190 keys the entry by what the file says of itself
(format FLAC,
32 bits per sample) and not by an error,
because Symphonia reports success while writing wrong samples
(that part of D190 is **Written by Claude**).
**Written by Claude**:
the following entries meet that bar for the player's installed FFmpeg path
and are recommended for its list:

1. Format FLAC,
   32 bits per sample.
   Answer:
   none;
   Symphonia reports success with wrong samples on 0.6.1 and `main` at `a0fded45`.
   File:
   `flac-test-files/uncommon/05 - 32bps audio.flac`,
   and the invented companion fixture on the FLAC page.
   Proof:
   [the FLAC troubleshooting page][flac-page].
   Note:
   the player has to check the file's own format and bit depth before or
   after decoding;
   there is no error answer to key on.
2. Format FLAC.
   Answer:
   `decode error: malformed stream: flac: stream sample rate out of bounds`.
   File:
   `uncommon/06 - samplerate 768kHz.flac`.
   Proof:
   the FLAC troubleshooting page.
   Note:
   mended on Symphonia `main` at `a0fded45`,
   so this entry is for 0.6.1 only.
3. Format Matroska.
   Answer:
   `decode error: malformed stream: mkv: missing Tracks element`.
   File:
   `matroska-test-files/test_files/test4.mkv`.
   Proof:
   the "Matroska with junk bytes" section on this page.
   FFmpeg exits 0 and decodes 3,283,200 frames while logging one EBML error;
   it exits 0 with `-xerror` too.
4. Format WAV.
   Answer:
   `decode error: malformed stream: riff: chunk length exceeds parent (list) chunk length`.
   File:
   `fate/audio-reference/divertimenti_2ch_96kHz_s24.wav`.
   Proof:
   the "WAV whose RIFF length is 12 bytes short" section on this page.
   FFmpeg exits 0 with no error.
5. Format WAV.
   Answer:
   `decode error: malformed stream: wav: bits per sample for fmt_adpcm must be 4 bits`.
   File:
   `fate/wav/IMAADPCM_3bits.wav`.
   Proof:
   the "WAV IMA ADPCM with `wBitsPerSample` 3" section on this page.
   FFmpeg exits 0 with no error.

Written by Claude:
these areas do not belong on the refusal list:

- Matroska answer `decode error: unsupported feature: mpa: free bit-rate is not supported`:
  a free-format MP3 in Matroska gives the same words,
  and FFmpeg 6.1.1 exits 69 with `Header missing` and writes 0 frames on that file.
  That answer would send a valid file to FFmpeg that FFmpeg cannot read,
  so `matroska-test-files/test_files/test3.mkv` must not use that entry.
  The finding is on [the ContentEncodings page](../troubleshooting/symphonia-ignores-matroska-content-encodings.md).
- The Matroska ContentEncoding LZO file and the FLAC channel-layout file:
  the first decodes silently wrong with no error,
  and the second's player answer `unsupported: no packet of the track could be decoded`
  is generic and cannot distinguish it from other silent files.
  Upstream pull request #691 and issue #678 cover all three header-stripping files at the reader;
  no error answer from this family is a safe list entry on its own today.
- Codec features Symphonia lacks:
  AAC Program Config Element,
  ER AAC ELD,
  MP4 ALS,
  AIFF-C ADPCM,
  WMA in WAV,
  WavPack,
  Vorbis in QuickTime,
  and multichannel Opus.
  They are valid files and FFmpeg exits 0 on most,
  but Symphonia's answer is `Unsupported` for a codec tool it does not have,
  not strictness about a rule no player needs.
  **Written by Claude**:
  if the owner extends FFmpeg fallback beyond D190's refusal list,
  the AAC answers are specific enough to key on,
  and the four HE-AAC-profile files already use the HE-AAC fallback.
- Truncated or damaged files listed under "Files that are damaged and refusal is right":
  refusing is right,
  and FFmpeg only plays the complete prefix or logs errors.

[flac-page]: ../troubleshooting/symphonia-flac-refuses-768khz-and-decodes-32-bit-wrongly.md

## Sources and records

The raw results are in the task scratch folder,
`~/temp/agent/which-files-symphonia-refuses-and-ffmpeg-reads-scratch/keep/`:
`results2.jsonl`,
`main-compare.jsonl`,
`harness.rs`,
`analyze.py`,
`final_checks.py`,
`oggcheck.py`,
`check_wav.py`,
`make-invented-32bit-flac.py`,
`invented-32bit-midside.flac`,
and `make_mp3_mka.py`.
The prototype 32-bit FLAC patch is beside the FLAC page at
`doc/troubleshooting/symphonia-flac-refuses-768khz-and-decodes-32-bit-wrongly.patch`.

Links to Symphonia 0.6.1 source use commit `ee35874b571a35a9a6e15d3bc9a3aaf8f11fbeee`;
links to `main` use commit `a0fded45fa47152393f544ce1a65fa56c9b3a46a`.

[flac-rate-061]: https://github.com/pdeljanov/Symphonia/blob/ee35874b571a35a9a6e15d3bc9a3aaf8f11fbeee/symphonia-common/src/xiph/audio/flac/mod.rs#L147-L151
[flac-decorrelate-main]: https://github.com/pdeljanov/Symphonia/blob/a0fded45fa47152393f544ce1a65fa56c9b3a46a/symphonia-bundle-flac/src/decoder.rs#L71-L74
[flac-side-main]: https://github.com/pdeljanov/Symphonia/blob/a0fded45fa47152393f544ce1a65fa56c9b3a46a/symphonia-bundle-flac/src/decoder.rs#L201-L215
[flac-resync]: https://github.com/pdeljanov/Symphonia/blob/ee35874b571a35a9a6e15d3bc9a3aaf8f11fbeee/symphonia-bundle-flac/src/demuxer.rs#L181
[flac-resync-fn]: https://github.com/pdeljanov/Symphonia/blob/ee35874b571a35a9a6e15d3bc9a3aaf8f11fbeee/symphonia-bundle-flac/src/parser.rs#L514-L552
[mkv-schema]: https://github.com/pdeljanov/Symphonia/blob/ee35874b571a35a9a6e15d3bc9a3aaf8f11fbeee/symphonia-format-mkv/src/schema.rs#L521-L528
[mkv-track-read]: https://github.com/pdeljanov/Symphonia/blob/ee35874b571a35a9a6e15d3bc9a3aaf8f11fbeee/symphonia-format-mkv/src/segment.rs#L372-L512
[mkv-lacing]: https://github.com/pdeljanov/Symphonia/blob/ee35874b571a35a9a6e15d3bc9a3aaf8f11fbeee/symphonia-format-mkv/src/lacing.rs#L145-L180
[mkv-codec-delay]: https://github.com/pdeljanov/Symphonia/blob/ee35874b571a35a9a6e15d3bc9a3aaf8f11fbeee/symphonia-format-mkv/src/segment.rs#L424-L426
[mkv-codec-delay-dstate]: https://github.com/pdeljanov/Symphonia/blob/ee35874b571a35a9a6e15d3bc9a3aaf8f11fbeee/symphonia-format-mkv/src/demuxer.rs#L295
[mkv-discard-padding]: https://github.com/pdeljanov/Symphonia/blob/ee35874b571a35a9a6e15d3bc9a3aaf8f11fbeee/symphonia-format-mkv/src/segment.rs#L1185
[mkv-missing-tracks]: https://github.com/pdeljanov/Symphonia/blob/ee35874b571a35a9a6e15d3bc9a3aaf8f11fbeee/symphonia-format-mkv/src/demuxer.rs#L222
[mkv-missing-segment]: https://github.com/pdeljanov/Symphonia/blob/ee35874b571a35a9a6e15d3bc9a3aaf8f11fbeee/symphonia-format-mkv/src/demuxer.rs#L96
[mkv-scan-loop]: https://github.com/pdeljanov/Symphonia/blob/ee35874b571a35a9a6e15d3bc9a3aaf8f11fbeee/symphonia-format-mkv/src/demuxer.rs#L112
[mkv-track-number]: https://github.com/pdeljanov/Symphonia/blob/ee35874b571a35a9a6e15d3bc9a3aaf8f11fbeee/symphonia-format-mkv/src/lacing.rs#L154
[riff-parent]: https://github.com/pdeljanov/Symphonia/blob/ee35874b571a35a9a6e15d3bc9a3aaf8f11fbeee/symphonia-format-riff/src/common.rs#L108
[wav-adpcm]: https://github.com/pdeljanov/Symphonia/blob/ee35874b571a35a9a6e15d3bc9a3aaf8f11fbeee/symphonia-format-riff/src/wave/chunks.rs#L125
[wav-format]: https://github.com/pdeljanov/Symphonia/blob/ee35874b571a35a9a6e15d3bc9a3aaf8f11fbeee/symphonia-format-riff/src/wave/chunks.rs#L472
[aifc-compression]: https://github.com/pdeljanov/Symphonia/blob/ee35874b571a35a9a6e15d3bc9a3aaf8f11fbeee/symphonia-format-riff/src/aiff/chunks.rs#L287
[aac-pce]: https://github.com/pdeljanov/Symphonia/blob/ee35874b571a35a9a6e15d3bc9a3aaf8f11fbeee/symphonia-common/src/mpeg/audio/mod.rs#L290
[aac-als]: https://github.com/pdeljanov/Symphonia/blob/ee35874b571a35a9a6e15d3bc9a3aaf8f11fbeee/symphonia-common/src/mpeg/audio/mod.rs#L361
[aac-eld]: https://github.com/pdeljanov/Symphonia/blob/ee35874b571a35a9a6e15d3bc9a3aaf8f11fbeee/symphonia-common/src/mpeg/audio/mod.rs#L367
[aac-complex]: https://github.com/pdeljanov/Symphonia/blob/ee35874b571a35a9a6e15d3bc9a3aaf8f11fbeee/symphonia-codec-aac/src/aac/mod.rs#L96
[aac-channels]: https://github.com/pdeljanov/Symphonia/blob/ee35874b571a35a9a6e15d3bc9a3aaf8f11fbeee/symphonia-codec-aac/src/aac/mod.rs#L87
[codec-unsupported]: https://github.com/pdeljanov/Symphonia/blob/ee35874b571a35a9a6e15d3bc9a3aaf8f11fbeee/symphonia-core/src/codecs/registry.rs#L339
[isomp4-probe]: https://github.com/pdeljanov/Symphonia/blob/ee35874b571a35a9a6e15d3bc9a3aaf8f11fbeee/symphonia-format-isomp4/src/demuxer.rs#L599-L604
[rfc9639-decorrelation]: https://www.rfc-editor.org/rfc/rfc9639.html#section-4.2
[rfc9639-bitdepth]: https://www.rfc-editor.org/rfc/rfc9639.html#section-9.1.4
[rfc9639-streaminfo]: https://www.rfc-editor.org/rfc/rfc9639.html#section-8.2
[rfc9639-numerics]: https://www.rfc-editor.org/rfc/rfc9639.html#appendix-A.1
[rfc9639-appb1]: https://www.rfc-editor.org/rfc/rfc9639.html#appendix-B.1
[rfc9559-compalgo]: https://www.rfc-editor.org/rfc/rfc9559.html#section-5.1.4.1.31.6
[rfc9559-compsettings]: https://www.rfc-editor.org/rfc/rfc9559.html#section-5.1.4.1.31.7
[rfc9559-codecdelay]: https://www.rfc-editor.org/rfc/rfc9559.html#section-5.1.4.1.11
[rfc3533-pages]: https://www.rfc-editor.org/rfc/rfc3533.html#section-6
[wave-riff]: https://www-mmsp.ece.mcgill.ca/Documents/AudioFormats/WAVE/WAVE.html
[wave-fmt]: https://www-mmsp.ece.mcgill.ca/Documents/AudioFormats/WAVE/WAVE.html

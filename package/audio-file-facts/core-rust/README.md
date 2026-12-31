# monochromatic-audio-file-facts

Reads everything a sound file says about itself from its header,
its tags,
its pictures and its chapters,
and gives it to both music player apps as one ordered list of rows.
It never decodes sound.

The rows follow D188 in [`package/music-player/design/decisions.md`](../../music-player/design/decisions.md).

## Use

```rust monochromatic-lint-skip-rustdoc
// in an app
use monochromatic_audio_file_facts::{KnownByTheApp, ordered_groups, read_facts};

let facts = read_facts(file, Some("flac"));
let groups = ordered_groups(facts.as_ref(), &known_by_the_app);
```

`KnownByTheApp` carries what only the app knows:
size,
dates,
duration,
true peak and playback level.
`read_facts` reads bounded headers and metadata and returns `None` when the file cannot be read.
Both apps use this answer directly.
Files the reader cannot identify retain the details the app already knows.
Tests still read captured `ffprobe` answers to check earlier results.
The library does not launch a program.

## Header readers

The [probe](src/reading.rs) takes a readable,
seekable handle.
The reader checks the file signature,
collects ID3v2 and APEv2 fields before the sound and preserves ID3v1 and APEv2 fields at the end.
It distinguishes zero padding from the leading length bytes of an MP4 file type box.
MP4,
Matroska,
Ogg,
WAVE,
AIFF,
CAF,
FLAC and raw MPEG audio share the playback header readers.
The CAF summary reads the packet count and valid frame count without creating the playback index.
A FLAC stream written without a frame count can recover its duration from the last verified frame.
No player registry or audio decoder needs to be initialized.
The kinds of standard tags,
their words,
their groups and how their values are read live in one table in [src/standard_tag_table.rs](src/standard_tag_table.rs).
[Source notices](NOTICE.md) identify the tag kinds and raw names,
genre table and record types adapted from Symphonia.
The application distributes those files under the MPL.
No Symphonia crate is required.

Keep chapter starts in seconds until the ordering step removes the lead-out.
Keep ID3v1 as a last resort for fields without a value.
An unrecognized tag stays in Other tags.
A malformed picture does not remove the text fields.
Never follow a picture URL.

## Comparison including both film fixtures, 2026-12-31T13:31:34-05:00

Codex captured the new cases for [D188 and D202](../../music-player/design/decisions.md).
No owner review of this revision is recorded.
The two video fixtures replace the older `stretch.webm` test.
The captured reports cover every label,
value,
order and layout flag in the 55 current repository inputs.

Of 221 reports including the generated files and empty controls,
181 matched the previous reader exactly.
All previously recognized inputs still returned facts.
Every hardware configuration returned the same reports.
The added film with uncompressed video has an Opus stream that ends eight milliseconds after the picture.
Commit `72ff72a096f` keeps its exact `MOVIE@DURATION` value and puts the combined 1,577 kbps under File.
The audio stream alone has no declared bit rate.
The two other films also preserve the audio timestamp separately.

All 1,105 [header and display comparisons](header-times-with-both-films-2026-12-31.csv) met 1.00.
The highest median ratio was 0.951 on Ryzen for `generated/id3v1after-tone-aac.caf`.
Seven cases had a single round above the limit.
One delayed file comparison for `tone-short-2.5.mp4` was inconclusive at nine rounds.
The control medians differed by a factor of 1.171.
A [27-round run on all 55 fixtures](file-requests-with-both-films-2026-12-31.csv) measured 0.587 on that file.
The range of delayed median ratios was 0.210 to 0.743 on the same 100 microsecond delay per request.
The previous implementation made 374 reads,
267 seeks and 258 metadata queries in one pass.
The current reader made 187 reads,
245 seeks and no further metadata queries.
Total bytes read fell from 482,922 to 341,117.
The timings exclude UI rendering and the common time to obtain a handle in the in-memory comparisons.

## Row comparison, 2026-12-31T11:57:57-05:00

The owner requested the in-process migration in D202 and per-case timing parity in D203.
Codex implemented the readers and ran the comparison.
No owner review of these results is recorded.

The [recorded rows](src/fixture_rows.json) come from a separate consumer of the previous File details package.
The comparison ran both packages over the same complete bytes with a known file size,
unknown creation and modification dates,
and no duration override.
It compared the heading,
label,
value,
display flag and order of every row.
Of 54 reports,
51 matched exactly.
The same differences appeared on every device.

- `ticks.he-aac-v2.m4a` has a UTF-8 description in the selected audio track's `udta/meta/ilst/©des/data`.
  The new reader reports `audiotest wave`.
  The previous reader returned no description.
- `tone.mp2` reports 192 kbps and a duration under one second,
  displayed as `0:00`,
  where the previous reader returned Unknown.
- `tone-ima.caf` changed from `ADPCM_IMA_QT in CAF` to `IMA ADPCM in CAF, 4-bit`.
  The FFmpeg probe reports `codec_tag_string=ima4` and `bits_per_sample=4`.

[The regression test](src/fixture_rows_tests.rs) checks the recorded rows on every run.
It checks the directory against the captured names as well as the rows,
so adding a fixture without capturing its details fails the test.

### Parser and display costs

The [comparison results](header-times-2026-12-31.csv) cover the 54 fixtures,
the 161 [generated playback inputs](../../audio-decode/core-rust/fixture-audit.md) and five empty controls.
The empty files are the outputs of rejected format combinations in the initial generation run.
The `generated/` prefix distinguishes those inputs from repository fixtures of the same name.
The control uses the pinned Symphonia fork.
Its 33 source files match the active modules at the parent of `766af45086e`.
Both programs used the current WAVE reader for files outside the old container reader's coverage.
Both versions used the same bytes and the same app-supplied values.
The unit under test reads from an in-memory cursor and calls `ordered_groups`.
Each timed turn runs 128 complete queries.
The [comparison protocol](../../audio-decode/core-rust.bench/README.md) rotates two copies of the control
and one candidate over nine rounds after warm-up.
The unchanged Ryzen controls before migration gave median ratios of 0.982 to 1.008 over 42 original files.

All 1,100 comparisons passed the 1.00 median limit.
For the repository fixtures the measured ranges of new time divided by previous time were as follows.

- Ryzen 9 7950X with AVX2 measured 0.141 to 0.416.
- Apple M1 measured 0.155 to 0.448.
- Tensor G1 CPU 6 measured 0.149 to 0.520.
- Tensor G1 CPU 4 measured 0.151 to 0.547.
- Tensor G1 CPU 0 measured 0.159 to 0.588.

Across the wider set,
the highest ratio was 0.925 on Tensor CPU 0 for `generated/id3v1after-tone-aac.caf`.
Of 220 reports,
183 matched the previous reader exactly and 37 changed.
The previous reader returned unknown sound information for `generated/id3v1after-tone-aac.caf`.
The current one reports title,
genre,
rate,
channels and duration.
The other changed reports preserve additional information or use the encoded layout.
For example,
the player uses the actual PCM bit rate instead of including a WAVE or AIFF header.
An empty or unsupported input measures rejection.
The table includes repeated-control spread and the ranges of individual paired rounds.
It excludes storage delay,
native bridge overhead and window rendering.

### File access costs

The [storage comparison](file-requests-2026-12-31.csv) repeats the 54 application inputs with real files on Linux.
Each arm opens the same file once on its test thread and reads the header without writing or syncing the file.
A wrapper counts reads,
bytes,
repositioning and file metadata queries.
It requests a 100 microsecond delay before each such operation to expose excessive requests on a fast drive.
These counts are calls to the backing handle.
The delay is synthetic and excludes the common open.
The comparison includes opening the file in each timed turn.

Before buffering,
nine delayed comparisons were slower than the control and one was inconclusive.
The [header reader](src/header_input.rs) tracks the position and uses short relative seeks in a 512-byte window.
The previous reader made 368 reads,
262 seeks and 253 metadata queries across the fixtures.
The current reader made 183 reads,
240 seeks and no metadata queries.
Bytes read fell from 478,132 to 324,061.
All delayed median ratios were between 0.258 and 0.750.
The maximum repeated-control ratio was 1.011.
The [storage regression test](src/file_access_tests.rs) checks the sensitive inputs without adding artificial delays.
It caught 18 backing requests for `seek.mp3` before the change.
That input now uses five,
compared with nine for the old reader.

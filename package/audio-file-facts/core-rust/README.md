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
It inspects a file signature and any leading ID3 tags.
MP4,
Matroska,
Ogg,
WAVE,
AIFF,
FLAC and raw MPEG audio share the playback header readers.
No player registry or audio decoder needs to be initialized.
[Source notices](NOTICE.md) identify the tag dictionary,
genre table and record types adapted from Symphonia.
The application distributes those files under the MPL.
No Symphonia crate is required.

Keep chapter starts in seconds until the ordering step removes the lead-out.
Keep ID3v1 as a last resort for fields without a value.
An unrecognized tag stays in Other tags.
A malformed picture does not remove the text fields.
Never follow a picture URL.

## Row comparison, 2026-12-31T10:00:41-05:00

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
45 of 47 reports matched exactly.
Only verified additions were applied to the recording.

- `ticks.he-aac-v2.m4a` has a UTF-8 description in the selected audio track's `udta/meta/ilst/©des/data`.
  The new reader reports `audiotest wave`.
  The previous reader returned no description.
- `tone.mp2` reports 192 kbps and a duration under one second,
  displayed as `0:00`,
  where the previous reader returned Unknown.

[The regression test](src/fixture_rows_tests.rs) checks the recorded rows on every run.
The [performance results](header-times-2026-12-31.csv) record separate measurements for each fixture.
After warm-up the release build measured 128 reads plus calls to `ordered_groups` per turn,
with the previous implementation before and after the candidate.
Each comparison used nine rounds.
The unchanged Ryzen controls before migration gave median ratios of 0.982 to 1.008 over 42 original files.
The expanded set had the same two report differences on every processor.

- Ryzen 9 7950X median new/old costs ranged from 0.280 to 0.886.
- Apple M1 ranged from 0.308 to 0.936.
- Tensor G1 CPU 6 ranged from 0.241 to 0.794.
- Tensor G1 CPU 4 ranged from 0.241 to 0.759.
- Tensor G1 CPU 0 ranged from 0.263 to 0.754.

The CSV lists the repeated-control spread and individual round ranges,
calculated from the rounded turn times in the comparison output.
These measurements isolate header parsing and row construction on in-memory inputs.
They do not include a cold file open,
device latency,
bindings or rendering.

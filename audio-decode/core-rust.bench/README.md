# Compare Music Player decoder speed

Run `pants --no-pantsd export-codegen //package/audio-decode/core-rust.bench:test` for the sample,
count and rule checks on a build with no optimizations.
Run `pants --no-pantsd export-codegen //package/audio-decode/core-rust.bench:test.speed`
for the timing comparisons on the optimized build a release hands out.
A test that times something has a name that begins with `how_fast_`:
that is how the two tasks tell them apart.
The speed comparisons compare the optimized [shared decoder](../core-rust/README.md)
with the previously shipped Symphonia and C Opus paths.
Fixtures are in memory.
This isolates the time to open a stream and turn packets into sound from the storage device.

## What the test compares

[The previous player](src/previous_player.rs) opens an in-memory file with the project's Symphonia fork.
It sends Opus packets to the previous C decoder.
[The replacement](src/playback_tests.rs) must claim the same bytes through the shared player probe.
Each measurement includes a fresh open.
The first-chunk test ends when the source returns a nonempty buffer.
The whole-file test includes reading through the end.
The WAVE reader returns more frames in its first buffer than the old reader.

The PCM,
FLAC and Opus fixture comparison checks every audible sample in the ordinary test,
while `test.speed` measures the timed turns separately.
PCM and FLAC must match exactly.
Opus may differ by one signed 16-bit step.
For `seek.webm`,
`test-pattern-with-sound.webm` and `tone.mka`,
the old path retained 24 extra frames because it expressed the final 648 frames of padding in whole milliseconds.
The test separately checks FFmpeg's exact output size and compares the entire audible prefix.

[The PCM conversion gate](src/pcm_speed_tests.rs)
times signed 16,
24 and 32-bit integers,
32-bit floats and both G.711 tables against the old `Vec::with_capacity` and `push` form,
in the same turns on the same machine.
It includes the shared `core-rust/src/pcm.rs` source directly so reading a container cannot hide a slow converter,
and holds each conversion to a named bound taken from measurements on AMD,
Intel and ARM machines.
On x86-64 the AVX2 build measured 0.82 or less of the push form,
so the bound is below one and catches the push form coming back.
On ARM the signed 24-bit iterator form measured 1.052 of the push form on Neoverse-N1:
the x86-64 build sets `target-feature=+avx2`,
while the ARM build may use only the baseline NEON instructions,
so a listener on ARM gets the slightly slower iterator form.
The ARM bound for signed 24-bit admits that measurement,
while the other bounds stay below one.

[The desktop HE-AAC test](../../music-player/desktop-app/src/decode_he_aac_speed_tests.rs)
uses the original FFmpeg subprocess as the control.
It measures time to first sound and through EOF on the same run,
including process startup and pipe reads.
Run it with FFmpeg installed.

```sh
# package/music-player/desktop-app/BUILD
pants --no-pantsd run //package/music-player/desktop-app:test -- \
  --release --lib --run-ignored only --success-output immediate both_he_aac_profiles_match_or_beat_the_retired_source
```

## Reading the measurements

The speed task runs its tests one at a time,
so no comparison shares the machine with another test.
The Matroska turn check measured control medians within 1.4% of each other,
with the closest candidate median at 0.904 over turns of about 8 ms,
so its turns stay distinguishable from noise alone.
Each case rotates the new path and two copies of the old path through one warm-up and nine measured rounds.
The [sampling rule](src/compare_playback_cost.rs) keeps all original turns.
If the middle halves of the two timing distributions overlap,
or the controls disagree about the result,
it extends the sample to 27 rounds.
If the controls still bracket the new median,
it extends once to 81.
It uses the same rule for an apparent improvement or regression.
The new median must be at most both old medians for each case.
A remaining disagreement fails.
[Test clocks](src/compare_playback_cost_tests.rs) cover clear wins,
losses,
overlap and disagreement.

The [measurements after the clock repairs](player-after-clock-repairs-2026-12-31.csv) use the following columns.

- `median_ratio` divides the new median by the pooled control median.
  Values below one are faster.
- `control_spread` divides the slower control median by the quicker one.
- `paired_min` and `paired_max` give the range across rounds of new time divided by the mean control time.
- `control_min` and `control_max` compare the two old runs within each round.
  Round ranges use Nextest output rounded to hundredths of a millisecond.
  A single turn can be slower even when the medians pass.
- `measured_source` identifies the code that ran.
  The initial Pixel comparisons include unaffected operations from the first complete run.

## Playback after the library repairs, 2026-12-31T13:31:34-05:00

Codex implemented the changes under [D202 to D204](../../music-player/design/decisions.md).
The owner said “No need to recheck.”
The final Pixel repeat stopped at that point.
No owner review of the changes is recorded.

The [table](player-after-clock-repairs-2026-12-31.csv) uses the last complete run of each comparison group.
All 1,415 recorded case medians met 1.00.
The highest median was 0.997 for the `halves-aac.mka` peak scan on Tensor G1 CPU 0.
In 80 cases at least one individual round exceeded 1.00.
The maximum individual ratio was 4.312 and the maximum control median spread was 3.207.
An individual operation can take longer even when its median passes.

- Ryzen 9 7950X and Apple M1 each ran all 283 comparisons at `55ef59f9784`.
  Their largest ratios were 0.927 and 0.921.
- Pixel 6 ran 119 comparisons on CPU 4 and 101 on CPU 6 at that revision.
  The other rows came from prior runs.
  In particular CPU 0 ran the previous FLAC loop.
  Its first and whole ratios for `loud-32-bit-mid-side.flac` were 0.598 and 0.662.
  No timing for the final loop on that cluster is claimed.
- At `a880b4a3ef4` the 32-bit FLAC on CPU 4 exceeded the previous decoder at 1.093 and 1.035.
  Alternating that build and the paired Rice reader gave first sound ratios
  of 1.120,
  0.901,
  1.095 and 0.892.
  Whole-track ratios were 1.045,
  0.872,
  1.036 and 0.871.
  The committed code measured 0.899 and 0.878 on CPU 4,
  and 0.698 and 0.672 on CPU 6.
- [The real-library pass](../core-rust/fixture-audit.md) measures successful decoding and sample positions.
  [File details](../../audio-file-facts/core-rust/README.md) measures header reading and display rows separately.

## Complete player comparison, 2026-12-31T11:57:57-05:00

The owner required parity on each case in [D203](../../music-player/design/decisions.md).
Codex ran the release comparisons.
No owner review of this revision is recorded.

All 283 case medians met the 1.00 limit on each of five hardware configurations.
The [table](player-comparisons-2026-12-31.csv) contains all 1,415 results.
A case identifies the input and the measured phase.
The phases include the probe,
first sound,
complete playback,
seek,
held input,
peak scan and packet access where applicable.
The highest median ratios on each configuration were as follows.

- Ryzen 9 7950X with AVX2 measured 0.985 on first sound from `stretch.webm`,
  a noisier 15-second test film that `test-pattern-with-sound.webm` replaced on 2026-12-31.
- Apple M1 measured 0.917 on the `float32.mka` peak scan.
- Pixel 6 Tensor G1 cores 6,
  4 and 0 measured 0.940,
  0.959 and 0.994 on the `halves-aac.mka` peak scan.

The Ryzen and Mac runs used the full release suite.
The Pixel ran each test separately on one core in each frequency group with identical paired controls.
The final device runs repeated the Ogg and prefixed cases after `96e0b689468` added first-stream support.
The other Pixel rows cover operations unchanged by that patch.
The Android emulator tests establish functionality only.

### Interpreting the speed limit

The bound applies to medians.
Individual turns can be slower.
Of 1,415 cases,
52 had at least one paired round over 1.00.
The largest such ratio was 2.368.
The per-case medians include every measured turn of the comparison.
For example,
one concurrent Ryzen run measured `signed16.aiff peak` at 1.041.
The same case measured 0.987,
0.855 and 0.858 across three focused comparisons,
and 0.785 on the complete rerun.
A larger AIFF block was rejected because it increased first sound and held-input costs.
On the M1 the two copies of the previous player differed by up to 2.099 on the held picture probe.
The candidate still had to match or beat the faster copy.
The table retains the paired ranges so the reader can distinguish a close result from a large improvement.
These tests establish performance for the measured files and hosts.
They cannot guarantee the latency of every call on every supported processor.

### Decoder choices and controls

- With the default portable x86 flags an ALAC whole-track comparison measured 1.008.
  The desktop and this benchmark now use AVX2 on x86.
  The final full decode of `seek.alac.m4a` measured 0.829.
- Restoring the one preceding transform needed by AAC-LC brought the MOV seek ratio from 1.110 to 0.350 on Ryzen.
  [HE-AAC seeks](src/previous_seek_he_aac.rs) have separate cold and replay comparisons.
  They use the prior in-process HE decoder as the control.
- The Linux application’s separate comparison with an installed FFmpeg included process startup.
  First sound measured 0.003 for both HE profiles.
  Whole-file time measured 0.039 for `tone.he-aac.m4a` and 0.044 for `ticks.he-aac-v2.m4a`.
  These ratios include a different startup path from the in-process comparisons.
- See [File details](../../audio-file-facts/core-rust/README.md) for header and delayed-storage comparisons.

### Independent embedding check

A separate Rust consumer imported the public playback and metadata libraries.
It opened,
decoded and rewound 51 recordings in both complete and held modes.
It also read File details for all 54 repository fixtures and checked the README example.
The held wrapper refused end-relative seeks.
On Linux,
`strace --follow-forks --output-separately --trace=execve,execveat,clone,clone3,fork,vfork`
recorded the test harness thread and no child program for either playback test.
The positive control created a separate process and executed `/usr/bin/true`.
On the M1 an independent caller also used the desktop app's `decode::open` and `audio_file_facts::read_from_file`.
It checked 54 headers,
played all 51 audio files through the end and compared the first block after rewinding with the original.
The app dependencies were checked separately for both Linux ABIs,
both Windows MSVC architectures,
Apple silicon and both Android ABIs.

## Hardware check, 2026-12-31T07:39:02-05:00

The owner required equal or better speed on supported hardware in [D203](../../music-player/design/decisions.md).
Codex ran the same optimized Rust test on Linux on a Ryzen 9 7950X,
macOS on an Apple M1 and Android on a Pixel 6.
The phone ran the test executable in an isolated scratch folder with CPU affinity set only on the test.
Cores 0,
4 and 6 represent the Tensor G1 frequency groups reported by the device.
The HE-AAC comparison used the Linux desktop.
No review of this record by the owner has been recorded.

- Before the 16-bit PCM conversion stopped widening through 64 bits,
  opening `tone.wav` on Ryzen took 1.348 times the old time.
- Before the duration scan started borrowing buffered packets,
  the first sound in `tone-short-2.5.mka` took 1.375 times the old time on Ryzen and 1.289 on M1.
  Interleaved video in the removed `stretch.webm` also exposed a 1.045 ratio on Ryzen.
- On Pixel core 4,
  the `tone.flac` whole-file ratio was 1.104.
  Reading multiple unary codes per byte brought that to 1.062.
  Bounding prediction sums and using narrow arithmetic when proven safe brought it to 0.798.
- The [Opus packet measurements](opus-packets-2026-12-31.csv) isolate the codec.
  Each measured turn decodes 1,200 packets with the C decoder as the repeated control.
  The ratio is the median of 13 paired rounds and the limits give the range.
  The player fixtures cover ordinary stereo,
  mono and short stereo packets.
  Generated noise exercises 10,
  25 and 128 kbit/s.

These tests measure decoder work.
They do not establish storage latency,
battery life,
time through the hardware audio output,
all songs or the performance of untested CPUs.
This initial comparison covered the formats already migrated at the time.

## Initial WAVE, FLAC and Opus comparisons, 2026-12-31T07:41:17-05:00

Codex checked the code with the FLAC optimization from `be492254d93`.
Both phases of all 15 in-memory files passed on each target.
Each range gives the lowest to highest per-file median ratio in the [initial results](playback-times-2026-12-31.csv).

- Ryzen 9 7950X had first-chunk ratios of 0.142 to 0.925 and whole-file ratios of 0.157 to 0.891.
- Apple M1 had first-chunk ratios of 0.137 to 0.855 and whole-file ratios of 0.192 to 0.857.
- Pixel 6 core 6 had first-chunk ratios of 0.201 to 0.702 and whole-file ratios of 0.395 to 0.786.
- Pixel 6 core 4 had first-chunk ratios of 0.188 to 0.927 and whole-file ratios of 0.413 to 0.903.
- Pixel 6 core 0 had first-chunk ratios of 0.229 to 0.624 and whole-file ratios of 0.401 to 0.772.
- On Linux both HE-AAC profiles gave 0.013 for the first chunk.
  Whole-file ratios were 0.430 for HE-AAC and 0.501 for HE-AAC v2.

The largest spread between repeated control medians was 1.055.
Individual Ryzen rounds exceeded parity for opening `offset.opus` and decoding `tone.opus` and `tone-short-2.5.mka`.
The highest single paired ratio was 1.241 for `offset.opus`.
Its median ratio was 0.764.
The comparison checks medians and gives no worst-case latency guarantee.

The [Opus reference tests](../core-rust/src/opus_tests.rs) also compared 1,280 generated packets on each machine.
Frame counts and final entropy states agreed with C Opus.
The absolute sample error stayed below 0.0000005.
The release Android library built for AArch64 and both product notice files included `opus1` and the FLAC source credit.
The final focused checks passed 101 decoder tests,
117 desktop tests,
251 Android native host tests and 332 shared peak and library tests.
The earlier desktop run lost its library executable to a
[concurrent rebuild](../../../doc/troubleshooting/cargo-nextest-double-spawn-a-rebuilt-test-binary.md).
All 1,815 selected library tests passed in a separate run.
The other desktop binaries passed their selected tests during the original run.
The phone ran the benchmark binary without installing or replacing the app.

## MP4 clock audit, 2026-12-31T07:48:43-05:00

Codex implemented and checked `e601cf57052` under D202 and D203.
No owner edits to the comparison are recorded.
The [fixture check](src/mp4_clock_tests.rs) read the time scales from `mvhd` and `mdhd`,
the edit from `elst`,
the packet durations from `stts` and Opus pre-skip from `dOps`.
It checked every timestamp,
front trim,
end trim and audible packet duration against the player's Symphonia fork.
It mapped every audible frame back to its containing packet and checked the end boundary.

The comparison covered 302 packets and 319,480 audible frame positions.
FFmpeg's first audio stream decoded to interleaved `f32le` confirmed each length.
Divide the output byte count by the number of channels and the size of `f32`.

- `seek.aac.m4a` and `seek.alac.m4a` each gave 26,460 frames at 22,050 Hz.
- `tone.aac.m4a` and `tone-cover.m4a` both gave 14,400 frames at 48,000 Hz.
  The first declares 64 ticks for a final 1,024-frame AAC block.
  The second declares a full block and cuts 960 frames through its edit list.
- `tone.alac.m4a` also gave 14,400 frames.
  Its final packet contains 2,112 frames.
- `tone-opus.mp4` and `tone-short-2.5.mp4` each gave 14,400 frames.
  Their edits and pre-skip describe the same 312 and 120 frames respectively.
- `tone.he-aac.m4a` gave 88,064 frames at 44,100 Hz.
- `ticks.he-aac-v2.m4a` gave 106,496 frames at 48,000 Hz.
  The movie time scale is 1,800 ticks per second.
  Its 3,994-tick edit rounds beyond the end of the media by ten frames.

All 106 decoder tests and both release comparison tests passed on Linux.
The [clock tests](../core-rust/src/mp4_clock_tests.rs) include fractional time scales,
invalid tables,
wide offsets and conflicting iTunes metadata.
The clock test checks the in-memory clock alone without timing it;
speed comparisons for reading or decoding an MP4 file are in `test.speed`.

## Progressive MP4 release comparison, 2026-12-31T08:23:14-05:00

Codex checked [the player route](src/mp4_decode_for_comparison.rs)
and [the isolated reader](src/mp4_speed_tests.rs) against the previous player.
The owner required parity for every case in D203.
No owner review of this record is recorded.
Use the same Pants test command as for the WAVE,
FLAC and Ogg cases.

[The MP4 results](mp4-times-2026-12-31.csv) record ratios per fixture and operation.
The packet cases stop at the first packet or consume all compressed packets.
The decoded cases measure the first audible buffer or all PCM through EOF.
At this revision the AAC-LC and ALAC comparisons used the same underlying codecs on both sides.
The [shared decoder](../core-rust/README.md) now supplies both codecs independently of the control.
The HE-AAC reference uses the original registry release of `aac-decoder`.
The Opus reference uses C Opus.
The integration check requires exact PCM for AAC and ALAC and the existing one-step bound for Opus.

Each case has nine measured rounds.
If the two control medians disagree about parity,
the test includes another nine rounds in the same sample and judges all observations together.
A slow verdict fails without a retry.
An inconclusive final verdict also fails.
The `rounds` column counts the observations per arm.
The final Pixel rows for AAC-LC and ALAC come from the focused rerun of those codecs after
the interleaving optimization.
The other Pixel rows retain the full run on the same core.

All 180 MP4 reader and decoding medians passed on the measured targets.
Worst first-buffer and full-decoding ratios per target follow.

- Ryzen 9 7950X gave 0.987 and 0.989.
- Apple M1 gave 0.975 and 0.988.
- Pixel 6 core 6 gave 0.934 and 0.933.
- Pixel 6 core 4 gave 0.930 and 0.913.
- Pixel 6 core 0 gave 0.958 and 0.936.

The largest individual paired ratio was 1.148.
The largest control median spread was 1.067.
The additional Linux application tests compared both HE-AAC fixtures with the old FFmpeg process.
Whole-file ratios were 0.240 and 0.264.
These include FFmpeg startup.
The first-buffer ratios were 0.008 and 0.007.

## Embedding check, 2026-12-31T08:23:34-05:00

The owner required direct embedding in [D204](../../music-player/design/decisions.md).
Codex linked a standalone optimized Rust consumer to the decoder,
file facts and the player's AAC-LC and ALAC adapter.
The consumer called `read_facts` and `Opened::with_mp4` on ordinary files,
decoded through EOF,
checked the sample count and peak,
then sought to the midpoint and read sound again.

The inputs were the nine MP4 fixtures plus `tone.wav`,
`tone.flac`,
`tone.opus`,
`tone.mka` and `seek.webm`.
The Linux Nextest target runner was `strace` 7.4 with
`--follow-forks --output-separately --trace=execve,execveat,clone,clone3,fork,vfork`.
The positive control spawned `/usr/bin/true`.
Its trace contained a process creation and a separate `execve` of that program.
For all 14 media files the trace contained just the original test binary launch
and the test harness thread with `CLONE_THREAD`.
There was no child process or further executable launch.
The Android AArch64 library lists `libaaudio`,
`libc`,
`libdl`,
`liblog` and `libm` as its dynamic dependencies.
The process trace applies to the Linux consumer.
No owner review of these results is recorded.

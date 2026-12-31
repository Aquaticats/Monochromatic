# Compare Music Player decoder speed

Run `pants --no-pantsd export-codegen //package/audio-decode/core-rust.bench:test`.
It compares an optimized [shared decoder](../core-rust/README.md)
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

The test checks every sample before timing.
PCM and FLAC must match exactly.
Opus may differ by one signed 16-bit step.
For `seek.webm`,
`stretch.webm` and `tone.mka`,
the old path retained 24 extra frames because it expressed the final 648 frames of padding in whole milliseconds.
The test separately checks FFmpeg's exact output size and compares the entire audible prefix.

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

Each case rotates the new path and two copies of the old path through one warmup and nine measured rounds.
The new median must be at most the old median for each case.
If the two old medians disagree about the result,
the run cannot pass.
The [elapsed time ratios](playback-times-2026-12-31.csv) use the following columns.

- `median_ratio` divides the new median by the pooled control median.
  Values below one are faster.
- `control_spread` divides the slower control median by the quicker one.
- `paired_min` and `paired_max` give the range across rounds of new time divided by the mean control time.
- `control_min` and `control_max` compare the two old runs within each round.
  Round ranges use Nextest output rounded to hundredths of a millisecond.
  A single turn can be slower even when the medians pass.

## Hardware check, 2026-12-31T07:39:02-05:00

The owner required equal or better speed on supported hardware in
[D203](../../music-player/design/decisions.md).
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
  Interleaved video in `stretch.webm` also exposed a 1.045 ratio on Ryzen.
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
They also do not establish speed for formats that still go through the previous reader.

## Final comparisons, 2026-12-31T07:41:17-05:00

Codex checked the code with the FLAC optimization from `be492254d93`.
Both phases of all 15 in-memory files passed on each target.
Each range is the lowest to highest per-file median ratio in the CSV.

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
The reverse lookup timing measures the in-memory clock alone.
It does not establish a speed comparison for reading or decoding an MP4 file.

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
The AAC-LC and ALAC comparisons use the same underlying codecs on both sides.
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

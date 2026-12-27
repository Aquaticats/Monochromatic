# What the desktop volume slider does to the sound, measured

This record was **written by Claude** on 2026-12-27.

## How it was measured

All capture ran on a rented Google Cloud machine (now destroyed,
the prepared `mp-desktop-3` untouched).
The release desktop build of `19a8a8c32f5` (with the slider) and of `4bf3f927def` (before it) ran under the nested Wayland compositor 0.7.1 in headless mode.
Each ran against its own HOME,
private session bus,
PipeWire server and null sink `slider_sink`.
The library held the two 90 s stereo 48 kHz 16-bit tones:
440 Hz in `01 Sunrise of Copper.wav` and 660 Hz in `02 Moonlit Ledger.wav`.
The sink monitor was recorded as raw float32le 48 kHz stereo with `parec`.
The recording path was first proven with a 1000 Hz test WAV played to the sink and read to the end of the raw file:
92000 nonzero frames (1.99998 s),
peak 0.5,
RMS 0.35356,
measured about 999.76 Hz,
both channels equal.

The kept volume was set by writing `app_volume_percent` in the session file before the start.
Changes while playing were made with the Settings Volume row selected by keys:
Home gives 0%,
End gives 100%.
The new build's log timestamp for `changed the app volume while moving percent=0` marked the slider reaching 0.
Recordings were compared sample by sample,
phase aligned by the 440 Hz period (1200 frames).

## 3. 0% while playing

With 100% set,
the 440 Hz tone played and the slider was set to 0%.
The monitor recording held 811008 frames (16.9 s):
125197 nonzero frames only before the change (first 18433,
last 143838),
then 667169 frames with every sample zero in both channels.
After the change the track was jumped by +60 s and twice by +10 s,
then crossed the end of track 1 into track 2 while the recording stayed all zero.
The place went on:
accessibility text showed 1:03 then 1:24 after the jumps,
the frame title changed to `02 Moonlit Ledger`,
the position read 0:06 then 0:08,
and the log showed the next track following.

## 6. A start with 0% kept

With `app_volume_percent` set to 0 before the start,
the app started playing (`--start-playing`).
The monitor recording captured 172032 frames (3.584 s) and every sample of both channels was zero,
including the first sample.
The app was playing and advancing:
the position text read 0:01 then 0:04,
and the sink held its output stream.

## 1. 100% against the old build

Recorded 3 s each after playback settled:
old build twice (143104 frames each),
new build three runs (143232,
143104 and 142848 frames).
The two old recordings did not differ at all:
0 differing samples,
maximum absolute difference 0.
New against old also differed by nothing:
0 differing samples over the 143104-frame overlap,
maximum absolute difference 0;
peak 0.5,
RMS 0.3534088,
both channels equal.

## 2. 40%

With `app_volume_percent` kept at 40 before the start,
two recordings (each 143232 frames) were compared with the 100% recording over 141184 interior frames.
The derived gain ratio was 0.0640000031 against 0.4^3 = 0.064 (difference 3.1e-9,
float32 rounding),
the RMS ratio 0.0640000031,
and the level -23.8764 dB against -23.8764 dB expected (23.9 dB less).
Peak went from 0.5 to 0.0320000015 (ratio 0.064000003),
and the largest sample error from 0.064 times the 100% sample was 3.13e-9.

## 4. Slider reaching 0 to first silent sample

After settling at 100%,
the Volume row was cycled ten times with End then Home.
The monitor was recorded with `parec --latency-msec=1 --process-time-msec=1` (128-frame chunks,
arrival timestamped);
each first zero sample was mapped to time by its chunk arrival minus the frames after it in the chunk.
The ten delays from the log timestamp of percent=0 to the first silent sample were
12.1,
16.0,
19.1,
23.0,
30.0,
33.8,
37.0,
40.8,
44.0 and 47.7 ms:
smallest 12.1 ms,
median 31.9 ms,
largest 47.7 ms.
The stage's ramp itself takes 480 frames (10.0 ms);
the first zero sample sat 480 frames into a 1024-frame callback block in every run,
and the spread tracks the next callback block.

## 5. 100 to 0 and back while playing

After settling,
four cycles of Home (0%) and End (100%) were recorded (206080 frames,
4.29 s).
Each 0% stretch was all zero for about 460 to 502 ms and each return came back to peak 0.5.
Across both channels,
excluding the recorder's first pre-roll-to-tone edge,
the largest difference between two adjacent samples was 0.028809.
The tone and the 100% per second ramp allow at most
0.5 * 2 * sin(pi * 440 / 48000) + 0.5 * (100 / 48000) = 0.028794 + 0.001042 = 0.029836,
so no step exceeded what tone and ramp make.

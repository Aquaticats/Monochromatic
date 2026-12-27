# The music player with ffmpeg-next in place of Symphonia: size and speed

**Written by Claude** on 2026-12-26.

The owner asked on 2026-12-26:
"How much more bloated/slowed would our music player be if we migrate to ffmpeg-next everywhere?"

## The answer

The player would not grow,
and playing would cost about the same:
FFmpeg takes less processor time for every format but FLAC,
in amounts nobody notices.
Opening a file reads more from the drive,
for WAV very much more,
which a slow network share would make audible.
What a switch costs is work and safety,
not size or speed.

No switch was decided.
A file Symphonia refuses without good reason goes to an installed FFmpeg
(D190 in `package/music-player/design/decisions.md`).

## How it was measured

Two programs,
the same but for the library,
on the owner's computer (x86-64) on 2026-12-26:

- one with Symphonia 0.6.1 with every format,
  and libopus for Opus,
  as the player has it;
- one with `ffmpeg-next` 9.1.0 on FFmpeg 9.1,
  built with nothing but the readers and decoders for the formats the player lists,
  WebM and Matroska included,
  and with its assembler code.

Both decode a whole file to interleaved 32-bit samples and look for the highest one.
The files were songs of a real library,
up to 40 of each format,
all 13 of MP3.
Every pair ran five times in turns while other work ran on the computer,
so the ratio of a pair counts and not the time.
Processor time is that of the one thread that decodes.

## Size

- The program with Symphonia and libopus:
  3,011,408 bytes,
  packed with `xz` 1,046,364.
- The program with `ffmpeg-next`:
  2,974,536 bytes,
  packed 1,103,460.
- The same program without either:
  293,176 bytes,
  packed 125,020.

So each of the two brings 2.7 MB unpacked and about 1 MB packed.
The desktop player of 0.2.1-alpha.3 for Linux is 43 MB unpacked.
FFmpeg with everything in it was not built.

## Processor time for decoding

FFmpeg's time compared with today's,
the lowest and the highest of the five pairs:

- FLAC:
  4 to 11% more.
- Opus:
  9 to 16% less.
- AAC:
  25 to 33% less.
- MP3:
  15 to 24% less.
- WAV:
  18 to 43% less.

What that is in real life:
40 Opus songs,
two and a quarter hours of music,
took 10.4 seconds with today's decoder and 9.1 with FFmpeg.
Both are close to one thousandth of one processor core while a song plays.

## Opening a file

Bytes read from an invented song of four minutes until the first sound could be decoded:

- WAV:
  1,184 today,
  851,968 with FFmpeg.
- FLAC:
  15,520 today,
  65,536 with FFmpeg.
- MP3:
  3,232 today,
  65,536 with FFmpeg.
- AAC in M4A:
  78,203 today,
  107,739 with FFmpeg.
- Opus:
  96,187 today,
  130,843 with FFmpeg.

FFmpeg looks into the sound itself to learn what it holds.
Its options for that (`probesize`,
`analyzeduration`) were left as they are.
The time to open followed the bytes for WAV,
MP3 and AAC (longer with FFmpeg,
for WAV about thirty times and more)
and was shorter with FFmpeg for Opus and in four of five pairs for FLAC.

## What a switch would take

- 41 source files of the two apps and their packages name Symphonia.
- FFmpeg is C and has to be built for each of the ten targets of a release
  (three for Windows,
  four for Linux,
  two for Android,
  one for the Mac) and for the Flatpak,
  with an assembler on x86-64.
  Its licence (LGPL 2.1 or later as it was built here) fits the player's.
- A music file is data from strangers.
  Symphonia is written in Rust,
  where a broken file cannot write into memory that is not its own;
  FFmpeg is C,
  and its security fixes would have to reach the player's users with each release.
- `ffmpeg-next` says about itself that it is in maintenance mode.
- The player's own way of reading (held songs,
  measured pauses,
  a drive that leaves) can stay:
  `ffmpeg-next` takes a reader of the program (`format::input_from_stream`).
- What it would bring:
  HE-AAC and the files Symphonia wrongly refuses on every system,
  Android included,
  with nothing installed.

## Which way

1.  Symphonia,
    and the installed FFmpeg for proven refusals (D190).
    No new build,
    and strangers' files stay with Rust.
    It does nothing for a person without FFmpeg,
    and nothing on Android.
2.  Symphonia,
    and a small FFmpeg inside the player for the same cases.
    About 1 MB more to download.
    It works everywhere,
    and costs the build for every target and the care for FFmpeg's security fixes.
3.  `ffmpeg-next` everywhere.
    The same build and care,
    the rewriting of 41 files,
    every file handled by C,
    and more read from slow drives.

Ranking:
1 > 2 > 3.
The first is ahead of the second as long as the proven cases are as rare as today:
of 4,428 songs in a real library two were refused,
both in formats the player did not list.
The second is ahead of the third because it reaches the same files without giving up anything for all others.
What would change the order:
many proven cases in formats people have.
A comparison of both libraries over public test files looks for them.

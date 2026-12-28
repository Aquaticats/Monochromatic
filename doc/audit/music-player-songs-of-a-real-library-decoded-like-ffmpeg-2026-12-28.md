# Songs of a real library decoded by the player and by FFmpeg

This record was **written by Claude** on 2026-12-28.

It answers whether the player gives the same sound as FFmpeg
since it takes Symphonia from our own fork
([D195](../../package/music-player/design/decisions.md)),
and whether songs begin,
end and continue after a jump at the right sample.
The files are the owner's own songs.
They were read on the owner's computer and never copied anywhere;
only counts and differences were kept,
no name,
title or path.

## How it was measured

Two programs were built for it on a rented machine and run beside the library:

- `symphonia-check` of the fork compares every sample Symphonia decodes with what FFmpeg decodes.
  Symphonia has no Opus decoder,
  so it says nothing about Opus.
- A small program on the desktop app's own `decode::open` decodes a file to its end,
  compares it with `ffmpeg -i <file> -map 0:a:0 -f f32le -`,
  then opens it again,
  jumps to the middle and counts what is left.
  The middle was asked for in samples from the song's start.

The two programs on the player's decoder lie beside this page:
[one compares with FFmpeg](music-player-songs-of-a-real-library-decoded-like-ffmpeg-2026-12-28-player-against-ffmpeg.rs),
[one shows where a jump lands](music-player-songs-of-a-real-library-decoded-like-ffmpeg-2026-12-28-where-a-jump-lands.rs).
Each is built as an example of `package/music-player/desktop-app`
and reads paths from its standard input;
[a script](music-player-songs-of-a-real-library-decoded-like-ffmpeg-2026-12-28-paths.py) picks them from the player's own folders,
as many of each kind as its argument says.
Its output is private and goes straight into the program,
never to a screen or a file that stays.

FFmpeg was n9.1.
Songs were picked at random with a fixed seed where not all were read.
A sample means one sample of each channel here.

## The sound

By `symphonia-check`,
on the fork with its first eight branches:

- FLAC:
  160 of 1,573 read,
  every sample as in FFmpeg.
- FLAC behind an ID3 tag:
  all 53,
  every sample as in FFmpeg.
- WAV:
  all 53,
  every sample as in FFmpeg.
- MP3:
  all 13,
  every sample as in FFmpeg.
- M4A (AAC):
  all 152,
  every sample both have is the same.
  96 have the same length;
  56 are up to 23 samples longer:
  their edit list states the end in whole milliseconds and FFmpeg cuts there,
  while the player goes on to the last sample,
  less than a millisecond later.
- Matroska with Vorbis:
  the one there is,
  every sample as in FFmpeg.
  Symphonia 0.6.1 refused it.

HE-AAC in MP4 (one file) is what Symphonia cannot decode;
an installed FFmpeg plays it.

## Opus begins and ends at the same sample

By the player's own decoder,
400 of 2,578 Ogg Opus songs:

- All 400 have exactly as many samples as FFmpeg gives.
- The two decoders are different programs
  (the player uses libopus,
  FFmpeg its own),
  so single samples differ:
  by 0.107 of full scale at the most,
  and by 0.0006 on average over the song where they differ most.
- After a jump to the middle 399 give exactly the rest of the song.
  In the last one a page of the file states 1,254 samples more than its packets hold,
  so a piece was lost when it was made;
  a jump follows the file's clock there.

## Two faults this found

Both were in Matroska and WebM,
both are mended in the fork,
and neither had been noticed by ear.

The end of WebM songs:
four of five WebM files with Opus ended 8,
262,
430 and 534 samples after FFmpeg,
which is exactly what each says to cut at its end.
Their blocks state no duration,
the fork took that for a length of zero,
and it never cuts more than a packet lasts.
Now the length comes from the packet itself.
What is left is 0 to 46 samples,
less than the millisecond in which these files count.

The place after a jump:
in five of six WebM and Matroska files with Opus the packets after a jump had other times than in reading from the start,
and the sound began between 96 samples too late and 624 samples too early.
[The page about it](../troubleshooting/symphonia-matroska-times-are-wrong-after-a-jump-to-a-cue-inside-a-cluster.md)
tells why.
Since the mend every packet after a jump has the time it has in reading from the start,
and all twelve jumps in these six files begin within one millisecond of the place asked for,
which is as fine as the files count.
In the one Matroska file with Vorbis a jump begins 3 milliseconds early (144 and 160 samples),
before and after the mends:
its packets state times,
but the first one gives no sound,
so its clock and a count of samples differ by that much.

## What it does not say

- Jumps were tried to the middle of every file and to the first quarter of the WebM and Matroska files,
  not to every place.
- The Android app decodes with the same shared code and the same fork,
  but the library was not read on the phone.
- The library has no AIFF,
  CAF,
  ADPCM or ALAC;
  the tests of both apps and of the fork cover those with invented files.

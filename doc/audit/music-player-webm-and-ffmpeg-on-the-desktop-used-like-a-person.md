# Music player WebM, Matroska and installed FFmpeg on the desktop used like a person (2026-12-27)

**Written by Claude.**
The requirements are the project's own,
from D190 in [decisions](../../package/music-player/design/decisions.md)
and D188 for File details.
The audit ran on commit `3580e368f87` of the branch,
on one rented Google Cloud `c3-standard-8` machine,
destroyed at the end.
An earlier attempt on `fdee8f5449d` found that commit did not compile,
because `truepeak-core/src/inputs.rs` still called `At(reader)` after the field was named;
the branch had moved past that fix,
and `3580e368f87` built and ran.
All tests used invented media,
a private HOME,
a private D-Bus,
a PipeWire null sink and its monitor,
and `monochromatic-nested-wayland-session` 0.7.1 headless software rendering.
The two passes used separate copies of the library and separate HOMEs:
once with the installed `ffmpeg`,
once with every `ffmpeg` on PATH renamed aside.

The library was small and named for a person:
`01 Mixed` had ordinary songs between a 24 s WebM film (VP9 + Opus),
a 24 s Matroska film (H.264 + AAC,
111,951,459 bytes),
a 16 s Matroska film with two sound tracks,
a 10 s WebM film with no sound,
and an `.mka` song with tags and a cover.
`02 Mka` had six `.mka` songs with tags,
covers and an invented special name.
`03 Refused` had the fixture refusals (HE-AAC,
768 kHz FLAC,
3-bit IMA ADPCM WAV,
32-bit FLAC,
two picture-only files),
the fifteen missing-element Matroska variants and the missing Tracks variant from
`decode_proven_refusal_tests.rs`,
a 90 s Matroska song with its MuxingApp voided,
and the readable invented control.
`04 Film Only` had the big Matroska film,
`05 Ordinary` had eight ordinary songs.

## What is good

- The list showed both films,
  both `.mka` songs,
  and the silent film,
  in file order with their lengths and measured peaks
  ([with ffmpeg](music-player-webm-and-ffmpeg-on-the-desktop-used-like-a-person/with-ffmpeg-list.png),
  [without ffmpeg](music-player-webm-and-ffmpeg-on-the-desktop-used-like-a-person/without-ffmpeg-list.png)).
- Playback of the WebM film,
  the big Matroska film,
  the two-sound film and the `.mka` songs worked.
  The silent film was marked `Can't be played` on its row.
- Next and previous crossed song to film and film to song in both directions in 11 to 13 ms.
  Automatic playback went to the next track across song to WebM film,
  WebM film to song and Matroska film to song.
- Trash and Undo of the WebM film restored it in the same place with the same SHA-256,
  through the Undo message button reached with Tab
  ([message](music-player-webm-and-ffmpeg-on-the-desktop-used-like-a-person/film-trash-message.png)).
- Show in file manager selected the WebM film in Nautilus in 1.3 s,
  and the player showed its notice
  ([Nautilus](music-player-webm-and-ffmpeg-on-the-desktop-used-like-a-person/file-manager-film.png),
  [message](music-player-webm-and-ffmpeg-on-the-desktop-used-like-a-person/file-manager-message.png)).
- Directly opening the `.webm` with the installed binary worked while the player ran
  (handed over in 330 to 354 ms,
  selected and playing)
  and while it did not (folder open,
  selected and playing at 1.15 s),
  also from a fresh HOME
  ([fresh open](music-player-webm-and-ffmpeg-on-the-desktop-used-like-a-person/open-webm-fresh.png)).
- The film without sound was told once in a desktop notification,
  `Cannot play a file` and `08 Film No Sound.webm can't be played.`,
  and pressing it showed `08 Film No Sound.webm can't be played.` in the window 0.88 s later
  ([message](music-player-webm-and-ffmpeg-on-the-desktop-used-like-a-person/no-sound-message.png)).
  The player did not repeat the notification,
  and Next from the song before it skipped it and played the next song in 0.9 s.
- Files Symphonia refuses were handed to the installed FFmpeg.
  The log shows `opening track with installed FFmpeg` for the 768 kHz FLAC,
  3-bit IMA ADPCM WAV,
  32-bit FLAC,
  missing-MuxingApp Matroska variants and HE-AAC,
  and File details showed 32-bit FLAC as `FLAC, 32-bit`
  and HE-AAC as `AAC in MP4`.
- The film was measured:
  the 106.8 MiB Matroska film row and dialog showed `-14.4 dBTP`
  ([list](music-player-webm-and-ffmpeg-on-the-desktop-used-like-a-person/film-level.png),
  [dialog](music-player-webm-and-ffmpeg-on-the-desktop-used-like-a-person/file-details-mkv-film.png)).
  The isolated film sweep read 112.5 MB in about 0.43 s,
  took 0.51 s CPU and reached 180 MB RSS.
  Playing it for 3 s read 55 MB,
  took 0.47 s CPU and reached 254 MB RSS
  (135 MB anonymous).
  By comparison the eight ordinary songs swept in 21 to 23 ms,
  read 2.4 MB and reached 174 MB RSS.
- Quitting in the middle of the WebM film took 76.5 ms with FFmpeg installed
  and 70.7 ms without it,
  exit 0.
- File details of the ordinary song,
  the `.mka` covers and the WebM and Matroska films
  showed their formats and tags
  ([WebM film](music-player-webm-and-ffmpeg-on-the-desktop-used-like-a-person/file-details-webm-film.png),
  [Matroska film](music-player-webm-and-ffmpeg-on-the-desktop-used-like-a-person/file-details-mkv-film.png),
  [MKA cover](music-player-webm-and-ffmpeg-on-the-desktop-used-like-a-person/file-details-mka-cover.png),
  [two sound tracks](music-player-webm-and-ffmpeg-on-the-desktop-used-like-a-person/file-details-two-sounds.png)).

## What is wrong

### The Linux desktop entry claims no video MIME types, so a film opens in nothing

Steps:
install the installed binary and the shipped desktop file,
then ask the system what the files are and open the WebM film with `xdg-open`,
with the player running and without it.

What I saw:
`xdg-mime query filetype` answered `video/webm` for `02 Film WebM.webm`,
`video/x-matroska` for `04 Film Matroska.mkv`,
and also `video/x-matroska` for `01 Mka Opus Cover.mka`.
`gio mime video/webm` and `gio mime video/x-matroska` both said
`No default applications`,
while `audio/webm` and `audio/x-matroska` named `monochromatic.music-player.desktop`.
`xdg-open` exited status 4 with
`Failed to find default application for content type ‘video/webm’`,
left no new window and started no player process,
both while a player ran and on a bare compositor.

What a person expects:
a `.webm`,
`.mkv` or `.mka` the player lists opens in the player from the file manager.

Cause:
the `MimeType=` line of
`package/music-player/desktop-app/share/applications/monochromatic.music-player.desktop`
and its Flatpak twin lists `audio/webm` and `audio/x-matroska` only,
never `video/webm` or `video/x-matroska`.
The guard in `playback_tests.rs` only checks the two audio strings.

### File details says Format Unknown for files the installed FFmpeg plays

Steps:
open File details on `02 FLAC 768 kHz.flac`,
`03 WAV IMA ADPCM 3 bits.wav`,
`10 Refused muxing app.mka` and `Z1 Long Refused 90s.mka`
in the pass with FFmpeg installed,
then play them.

What I saw:
all four played and were measured,
yet each dialog showed `Format Unknown`,
`Sample rate Unknown`,
`Channels Unknown`
([768 kHz](music-player-webm-and-ffmpeg-on-the-desktop-used-like-a-person/file-details-refused-768k.png),
[missing MuxingApp](music-player-webm-and-ffmpeg-on-the-desktop-used-like-a-person/file-details-refused-muxing.png)).
The 32-bit FLAC and HE-AAC dialogs named their formats correctly.

What a person expects:
File details names the same format the player uses to play the file.

Cause:
`package/audio-file-facts/core-rust/src/reading.rs` probes only with Symphonia
and returns `None` on a refusal;
`package/music-player/desktop-app/src/ui_file_details.rs` then orders facts from `None`
without asking FFmpeg.

### A film's Bit rate in File details is the video bit rate, not the sound's

Steps:
open File details on the 24 s H.264 + AAC Matroska film.

What I saw:
`Bit rate 37,266 kbps` beside `AAC in Matroska`,
`44,100 Hz`,
`1 (mono)`.
The sound is 128 kbps and the rest is the video track
([dialog](music-player-webm-and-ffmpeg-on-the-desktop-used-like-a-person/file-details-mkv-film.png)).

What a person expects:
the bit rate of the sound the dialog describes,
or a label that says it is the whole file's.

Cause:
`package/audio-file-facts/core-rust/src/ordering.rs` computes the average bit rate
from `size_bytes` minus picture bytes only;
it subtracts no moving-picture track bytes.

## What was said, and what was not finished

- The words for both the silent film and the refused files are plain and told once.
  Without FFmpeg the Refused folder sweep posted
  `Cannot play a file` and `22 files can't be played, including 01 HE-AAC tone.m4a.`;
  the whole library sweep in the same pass posted
  `23 files can't be played, including 08 Film No Sound.webm.`
  Clicking a refused file's own notice was not completed by the driver after its row lookup broke.
- `with-ffmpeg` and `without-ffmpeg` were separate library copies;
  without FFmpeg the `.mka` cover songs still played and were measured,
  and the refused rows showed `Can't be played`.

## The second trial: processes, gaps and restarts

What the first trial could not measure was measured on 2026-12-27 on `1a42a517b23`,
again on a rented machine with invented files.
The first recordings were read wrongly,
not empty:
`parecord` writes a length of zero into a file it is still writing.
A known tone,
recorded and found again,
stands before the measurements.

**No FFmpeg process outlives the player.**
Counted by process number and parent,
not by file name:

- While a file played through FFmpeg and eleven more of its folder were measured,
  twelve processes ran one after another,
  at most three at once.
- Next and a jump in the file end the old process:
  it was gone at the first look after two milliseconds.
- Closing the window (102 ms) and Ctrl+Q (106 ms) end the player with code 0,
  and FFmpeg was gone at the first look.
- After `kill -9` of the player FFmpeg was still there after 2 ms and gone after 103 ms.

The driver failed before it could quit the player while a whole folder was measured.
Measuring starts FFmpeg through the same function as playing (`decode_ffmpeg.rs`)
and reads it through the same kind of pipe,
which is what ended it after `kill -9`,
so that case is concluded from the code and not measured (**Written by Claude**).

**No gap is heard.**
Each recording was looked at in windows of 20 ms;
a shorter gap would not be seen.
None had a silent window between its first and last sound:

- an ordinary song while all 37 files were measured with 8 threads in 10.5 s,
  the 106.8 MiB film among them;
- from a song to a WebM film and back,
  from a Matroska film to a song,
  and from a song to a file FFmpeg plays and back,
  each change by itself at the end of the track.

**The place comes back.**
Quit at 4.2 s of the WebM film,
the next start showed it at 4.0 s,
paused,
and played on from there;
the same with a file FFmpeg plays,
quit at 3.2 s and shown at 3.0 s.
Repeat went around the film twice,
and Search found it by name and played it.

## What became of the findings

The MIME types and the bit rate of a film are mended for the next alpha
([D193](../../package/music-player/design/decisions.md)).
"Unknown" in File details for files FFmpeg plays is being mended on
`fix/music-player-desktop-app-file-details-name-what-ffmpeg-plays`.

## Pictures

- [search-film-webm.png](music-player-webm-and-ffmpeg-on-the-desktop-used-like-a-person/search-film-webm.png)
- [with-ffmpeg-list.png](music-player-webm-and-ffmpeg-on-the-desktop-used-like-a-person/with-ffmpeg-list.png)
- [without-ffmpeg-list.png](music-player-webm-and-ffmpeg-on-the-desktop-used-like-a-person/without-ffmpeg-list.png)
- [file-details-webm-film.png](music-player-webm-and-ffmpeg-on-the-desktop-used-like-a-person/file-details-webm-film.png)
- [file-details-mkv-film.png](music-player-webm-and-ffmpeg-on-the-desktop-used-like-a-person/file-details-mkv-film.png)
- [file-details-mka-cover.png](music-player-webm-and-ffmpeg-on-the-desktop-used-like-a-person/file-details-mka-cover.png)
- [file-details-no-sound.png](music-player-webm-and-ffmpeg-on-the-desktop-used-like-a-person/file-details-no-sound.png)
- [file-details-two-sounds.png](music-player-webm-and-ffmpeg-on-the-desktop-used-like-a-person/file-details-two-sounds.png)
- [file-details-refused-768k.png](music-player-webm-and-ffmpeg-on-the-desktop-used-like-a-person/file-details-refused-768k.png)
- [file-details-refused-muxing.png](music-player-webm-and-ffmpeg-on-the-desktop-used-like-a-person/file-details-refused-muxing.png)
- [file-details-refused-32bit.png](music-player-webm-and-ffmpeg-on-the-desktop-used-like-a-person/file-details-refused-32bit.png)
- [no-sound-message.png](music-player-webm-and-ffmpeg-on-the-desktop-used-like-a-person/no-sound-message.png)
- [without-ffmpeg-refused-list.png](music-player-webm-and-ffmpeg-on-the-desktop-used-like-a-person/without-ffmpeg-refused-list.png)
- [film-level.png](music-player-webm-and-ffmpeg-on-the-desktop-used-like-a-person/film-level.png)
- [film-playing.png](music-player-webm-and-ffmpeg-on-the-desktop-used-like-a-person/film-playing.png)
- [webm-seek-near-end.png](music-player-webm-and-ffmpeg-on-the-desktop-used-like-a-person/webm-seek-near-end.png)
- [film-trash-message.png](music-player-webm-and-ffmpeg-on-the-desktop-used-like-a-person/film-trash-message.png)
- [file-manager-film.png](music-player-webm-and-ffmpeg-on-the-desktop-used-like-a-person/file-manager-film.png)
- [file-manager-message.png](music-player-webm-and-ffmpeg-on-the-desktop-used-like-a-person/file-manager-message.png)
- [open-webm-fresh.png](music-player-webm-and-ffmpeg-on-the-desktop-used-like-a-person/open-webm-fresh.png)
- [ordinary-playing.png](music-player-webm-and-ffmpeg-on-the-desktop-used-like-a-person/ordinary-playing.png)

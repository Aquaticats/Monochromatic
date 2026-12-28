# What TalkBack says on the mended Android player, point by point, 2026-12-28

Unapproved and non-final.
One agent run made and checked these observations;
nobody else has checked them,
and nobody has accepted or rejected them.
No player code was changed,
no issue was opened,
and no mend is proposed.
This is written by the agent (Pi writer pool).

## What ran

- Branch `docs/music-player-android-the-mends-heard-with-talkback`,
  commit `f52e293b9a36b851035a01cc0b30474beb9d4a7a`,
  which starts from `fix/music-player-android-everything-talkback-said-wrong`
  and holds all mends.
- The debug APK built from that commit with
  `pants --no-pantsd export-codegen //package/music-player/android-app:build`.
  Its SHA-256 was `df89ed8dbd6091965647cbc8b920ff25c81e0d3e5bf52b047e25f21f417ba21a`.
- A private copy of the owned Pixel 9 Pro Fold AVD,
  named `player-android-mends-heard-with-talkback`,
  under the run's scratch folder.
  The copy was booted headful on the host GPU
  as the systemd user unit `player-android-mends-heard-with-talkback-emulator.service`,
  with Android 17,
  4096 MiB,
  four cores,
  adb port 5085,
  console ports 5685 and 5686,
  and gRPC port 8585.
  The controller listened on `*:8585` and was used only from `127.0.0.1`.
  After the launch `adb emu avd path` answered the copy's path inside the run's scratch folder.
  The device was folded to state `0` for the cover captures
  and returned to unfolded state `2` before shutdown.
  Shutdown was `sync`,
  8 seconds,
  `sync`,
  `adb emu kill`;
  the adb server started for the run was then stopped.
  No unit or process started by this run is left.
- TalkBack `17.0.0.889642762` (version code `60201248`),
  enabled with `Display speech output` on
  and its `Log output level` set to `VERBOSE`.
  Speech lines were read from `logcat` under TalkBack's verbose `SpeechControllerImpl` lines.
  A spoken item is the final fragment with `subtype:TYPE_VIEW_ACCESSIBILITY_FOCUSED`,
  and every fragment was read through its closing quotation mark,
  so a text of two lines stays whole.
- Invented music:
  four FLAC files with invented names and metadata,
  longer than a minute each,
  under `/sdcard/Invented/Album One` and `/sdcard/Invented/Album Two`:
  `01 Aurora Drift` (1:15),
  `02 Cobalt Endless` (1:35),
  `01 Lantern Echo` (1:10),
  and `02 Paper Meridian` (1:25).
- Real swipes were injected through the emulator's gRPC `EmulatorController.sendTouch` controller,
  as
  [`android-emulator-37-talkback-speech-capture.md`](../troubleshooting/android-emulator-37-talkback-speech-capture.md)
  describes,
  and the positive control on Android's own Settings was not repeated
  because the same swipe method is the one the earlier record proved.
  Keyboard focus and `uiautomator` were not used for the recorded order.
- The two "Time to take action" settings
  (`accessibility_interactive_ui_timeout_ms` and `accessibility_non_interactive_ui_timeout_ms`)
  were set to 120000 only for the message with Undo pass,
  and both were deleted afterwards.
- `Auto-play on select` was on for the first search-result hint
  and was turned off for the second hint.
  The keyboard was hidden for every Search traversal.

Raw transcripts and filtered TalkBack log extracts from the walk are in
[`transcripts/`](music-player-android-the-mends-heard-with-talkback-2026-12-28/transcripts/) and
[`logcat/`](music-player-android-the-mends-heard-with-talkback-2026-12-28/logcat/).

## 1. The unfolded screen is read one region at a time

### Player with songs, current track

The order heard was the folder area,
the playback controls,
then the track pane with its header first:

```text
# transcripts/player-with-current-inner.txt
1. Invented. Heading
2. Open. Button
3. Selected. capital A. Radio button
4. capital A. Heading. In list. 2 items
5. Selected. Album One. Radio button. 1 of 2
6. Not selected. Album Two. Radio button. 2 of 2
7. Album One. Button. Out of list
8. 01 Aurora Drift. Button
9. 1 of 2 −18.0 dBTP
10. 0:29
11. 0:31 of 1:15. Track position. Slider
12. 1:15
13. Previous track. Button
14. Pause. Button
15. Next track. Button
16. Not selected. Repeat track. Radio button. 1 of 4. In list. 4 items
17. Selected. Play in order. Radio button. 2 of 4
18. Not selected. Shuffle Album One. Radio button. 3 of 4
19. Not selected. Shuffle all folders. Radio button. 4 of 4
20. Album One. Heading. Out of list
21. Search music. Button
22. Settings. Button
23. Current track. 01 Aurora Drift. 1:15 −18.0 dBTP. Button. In list. 2 items
24. 02 Cobalt Endless. 1:35 −18.0 dBTP. Button
```

The boundaries in the log are:

```text
12-28 08:53:51.273 V/talkback: SpeechControllerImpl( 8338): Speaking fragment text="Not selected. Album Two. Radio button. 2 of 2", utteranceId=talkback_7, TtsSpan=null, locale=null, event=type:EVENT_TYPE_ACCESSIBILITY subtype:TYPE_VIEW_ACCESSIBILITY_FOCUSED displayId:0 time:3518859
12-28 08:53:52.778 V/talkback: SpeechControllerImpl( 8338): Speaking fragment text="Album One. Button. Out of list", utteranceId=talkback_8, TtsSpan=null, locale=null, event=type:EVENT_TYPE_ACCESSIBILITY subtype:TYPE_VIEW_ACCESSIBILITY_FOCUSED displayId:0 time:3520366
12-28 08:54:11.062 V/talkback: SpeechControllerImpl( 8338): Speaking fragment text="Not selected. Shuffle all folders. Radio button. 4 of 4", utteranceId=talkback_20, TtsSpan=null, locale=null, event=type:EVENT_TYPE_ACCESSIBILITY subtype:TYPE_VIEW_ACCESSIBILITY_FOCUSED displayId:0 time:3538655
12-28 08:54:12.579 V/talkback: SpeechControllerImpl( 8338): Speaking fragment text="Album One. Heading. Out of list", utteranceId=talkback_21, TtsSpan=null, locale=null, event=type:EVENT_TYPE_ACCESSIBILITY subtype:TYPE_VIEW_ACCESSIBILITY_FOCUSED displayId:0 time:3540171
```

The same order was heard with songs open and no current track in
[`transcripts/player-with-songs-inner.txt`](music-player-android-the-mends-heard-with-talkback-2026-12-28/transcripts/player-with-songs-inner.txt),
whose log is
[`logcat/player-with-songs-inner-raw.logcat`](music-player-android-the-mends-heard-with-talkback-2026-12-28/logcat/player-with-songs-inner-raw.logcat).

![Player with songs and the current track on the inner screen](https://monochromatic-lfs.aquaticat.workers.dev/148dcabd26c769fb1459b12688b60444463099cd21d3ff003809c239c535867d/doc/audit/music-player-android-the-mends-heard-with-talkback-2026-12-28/pictures/02-player-with-songs-inner.png)

### Search with an empty query, with a result, and with no match

The empty query read Back,
the query field,
the status,
then the retained folder area,
then the controls:

```text
# transcripts/search-empty-inner.txt
1. Editing. Edit box. Search music
2. Back to player. Button
3. Editing. Edit box. Search music
4. Search your music
5. Type a name to explore your library.
6. Invented. Heading
7. Open. Button
8. Selected. capital A. Radio button
9. capital A. Heading. In list. 2 items
10. Selected. Album One. Radio button. 1 of 2
11. Not selected. Album Two. Radio button. 2 of 2
12. 0:00. Out of list
13. 0:00 of 0:00. Track position. Slider
14. 0:00
15. Previous track. Button
16. Play. Button
17. Next track. Button
18. Not selected. Repeat track. Radio button. 1 of 4. In list. 4 items
19. Selected. Play in order. Radio button. 2 of 4
20. Not selected. Shuffle Album One. Radio button. 3 of 4
21. Not selected. Shuffle all folders. Radio button. 4 of 4
```

With the word `Aurora`,
the result came before the folder area:

```text
# transcripts/search-results-inner.txt
1. Editing. Aurora. Edit box. Search music
2. Back to player. Button
3. Editing. Aurora. Edit box. Search music
4. Clear search. Button
5. Track. 01 Aurora Drift. Album One. Button
6. Invented. Heading
7. Open. Button
8. Selected. capital A. Radio button
9. capital A. Heading. In list. 2 items
10. Selected. Album One. Radio button. 1 of 2
11. Not selected. Album Two. Radio button. 2 of 2
12. 0:00. Out of list
13. 0:00 of 0:00. Track position. Slider
```

With the query `zzzz`,
the completed status came in the result's place:

```text
# transcripts/search-nomatch-inner.txt
1. Editing. zzzz. Edit box. Search music
2. Back to player. Button
3. Editing. zzzz. Edit box. Search music
4. Clear search. Button
5. No results for “zzzz”
6. Try another name.
7. Invented. Heading
8. Open. Button
9. Selected. capital A. Radio button
10. capital A. Heading. In list. 2 items
11. Selected. Album One. Radio button. 1 of 2
12. Not selected. Album Two. Radio button. 2 of 2
13. 0:00. Out of list
14. 0:00 of 0:00. Track position. Slider
```

The corresponding log lines are in
[`logcat/search-empty-inner-raw.logcat`](music-player-android-the-mends-heard-with-talkback-2026-12-28/logcat/search-empty-inner-raw.logcat),
[`logcat/search-results-inner-raw.logcat`](music-player-android-the-mends-heard-with-talkback-2026-12-28/logcat/search-results-inner-raw.logcat),
and
[`logcat/search-nomatch-inner-raw.logcat`](music-player-android-the-mends-heard-with-talkback-2026-12-28/logcat/search-nomatch-inner-raw.logcat).
For example,
the result line and the following folder line are:

```text
12-28 08:38:01.263 V/talkback: SpeechControllerImpl( 8338): Speaking fragment text="Track. 01 Aurora Drift. Album One. Button", utteranceId=talkback_7, TtsSpan=null, locale=null, event=type:EVENT_TYPE_ACCESSIBILITY subtype:TYPE_VIEW_ACCESSIBILITY_FOCUSED displayId:0 time:2568851
12-28 08:38:02.879 V/talkback: SpeechControllerImpl( 8338): Speaking fragment text="Invented. Heading", utteranceId=talkback_8, TtsSpan=null, locale=null, event=type:EVENT_TYPE_ACCESSIBILITY subtype:TYPE_VIEW_ACCESSIBILITY_FOCUSED displayId:0 time:2570471
```

![Search with an empty query on the inner screen](https://monochromatic-lfs.aquaticat.workers.dev/13a62d7676ad2372f39c2d6ce288375bc538ddf9844fa34f8febb3bc7eb2255c/doc/audit/music-player-android-the-mends-heard-with-talkback-2026-12-28/pictures/06-search-empty-inner.png)

![Search with a result on the inner screen](https://monochromatic-lfs.aquaticat.workers.dev/59c9c1c9e234b882d18dad86c87d0d7fc9c081855cb69e9c7c060715f3d8533c/doc/audit/music-player-android-the-mends-heard-with-talkback-2026-12-28/pictures/07-search-results-inner.png)

![Search with no match on the inner screen](https://monochromatic-lfs.aquaticat.workers.dev/aaabf301ccfb9cd9d626a75dcaaf0fb2bc521ee5c73d2c483437b555f8ad2e7c/doc/audit/music-player-android-the-mends-heard-with-talkback-2026-12-28/pictures/08-search-nomatch-inner.png)

### Settings

The whole left half came first,
then the whole right half with `Track rows. Heading` first:

```text
# transcripts/settings-inner.txt
1. Back to player. Button
2. Settings. Heading
3. Templates. Heading
4. Selected. Track rows. 1:15 −18.0 dBTP. Button
5. Not selected. Playing track. 1 of 2 −18.0 dBTP. Button
6. Playback. Heading
7. On. Auto-play on select. Select and play at once. Switch
8. Volume
9. 90%
10. 90%. Volume. Slider
11. Appearance. Heading
12. Off. Invert theme. Follow system theme. Switch
13. Memory. Heading
14. Memory for track levels
15. Automatic, up to 30 MB on this device
16. Smaller, 16 MB. Button
17. Memory for track levels, 30 MB. 30. MB
18. Larger, 32 MB. Button
19. Reset to Automatic. Button. disabled
20. About. Heading
21. Not selected. Permissions. Music and notifications. Button
22. Not selected. Licenses. Open-source libraries used by this app. Button
23. Track rows. Heading
24. Preview. Heading
25. 01 Aurora Drift
26. 1:15 −18.0 dBTP
27. 02 Cobalt Endless
28. 1:35 −18.0 dBTP
29. From your library.
30. $tf(mi(len), m:ss)$ $mi(peak)$. Edit box. Template
31. Fields. Heading
32. Title. 01 Aurora Drift. mi(title). Button
33. File name. 01 Aurora Drift. mi(file). Button
34. Extension. flac. mi(ext). Button
35. Folder. Album One. mi(folder). Button
36. Path. Album One/01 Aurora Drift.flac. mi(path). Button
37. Duration. 1:15. mi(len). Button
38. True peak. −18.0 dBTP. mi(peak). Button
```

The left-to-right boundary is:

```text
12-28 08:46:44.579 V/talkback: SpeechControllerImpl( 8338): Speaking fragment text="Not selected. Licenses. Open-source libraries used by this app. Button", utteranceId=talkback_24, TtsSpan=null, locale=null, event=type:EVENT_TYPE_ACCESSIBILITY subtype=TYPE_VIEW_ACCESSIBILITY_FOCUSED displayId:0 time:3092178
12-28 08:46:46.862 V/talkback: SpeechControllerImpl( 8338): Speaking fragment text="Track rows. Heading", utteranceId=talkback_25, TtsSpan=null, locale=null, event=type:EVENT_TYPE_ACCESSIBILITY subtype:TYPE_VIEW_ACCESSIBILITY_FOCUSED displayId:0 time:3094457
```

The log is
[`logcat/settings-inner-raw.logcat`](music-player-android-the-mends-heard-with-talkback-2026-12-28/logcat/settings-inner-raw.logcat).

![Settings on the inner screen](https://monochromatic-lfs.aquaticat.workers.dev/26c3eafcefca9a191e630e7f117f41e5dde505547a16188256a42ab585567042/doc/audit/music-player-android-the-mends-heard-with-talkback-2026-12-28/pictures/04-settings-inner.png)

### Folded cover

The cover kept its top-to-bottom order on the player,
Settings,
and Search.

```text
# transcripts/player-with-songs-cover.txt
1. Collapsed. Folder: Album One. Album One. Button
2. Search music. Button
3. Open. Button
4. Settings. Button
5. Current track. 01 Aurora Drift. 1:15 −18.0 dBTP. Button. In list. 2 items
6. 02 Cobalt Endless. 1:35 −18.0 dBTP. Button
7. Album One. Button. Out of list
8. 01 Aurora Drift. Button
9. 1 of 2 −18.0 dBTP
10. 1:00
11. 1:01 of 1:15. Track position. Slider
12. 1:15
13. Previous track. Button
14. Pause. Button
15. Next track. Button
16. Not selected. Repeat track. Radio button. 1 of 4. In list. 4 items
17. Selected. Play in order. Radio button. 2 of 4
18. Not selected. Shuffle Album One. Radio button. 3 of 4
19. Not selected. Shuffle all folders. Radio button. 4 of 4
```

Settings on the cover read `Back to player`,
`Settings. Heading`,
`Templates. Heading`,
the template rows,
`Playback` through `Memory` and `Reset to Automatic`,
`About`,
`Permissions`,
and `Licenses` in order in
[`transcripts/settings-cover.txt`](music-player-android-the-mends-heard-with-talkback-2026-12-28/transcripts/settings-cover.txt).
Search on the cover read `Back to player`,
the field,
then `Search your music` and `Type a name to explore your library.` in
[`transcripts/search-empty-cover.txt`](music-player-android-the-mends-heard-with-talkback-2026-12-28/transcripts/search-empty-cover.txt),
and its result read `Clear search`,
then `Track. 01 Aurora Drift. Album One. Button`.

![Player with songs on the folded cover](https://monochromatic-lfs.aquaticat.workers.dev/d588b370e68c3558194adde278f604345f42876a68b4c68c08e239fa2253fa8d/doc/audit/music-player-android-the-mends-heard-with-talkback-2026-12-28/pictures/03-player-with-songs-cover.png)

![Settings on the folded cover](https://monochromatic-lfs.aquaticat.workers.dev/23d27506b3fa56e6bb2320b0602211a500a0d4e7f295c9b0228aa066c85b8673/doc/audit/music-player-android-the-mends-heard-with-talkback-2026-12-28/pictures/05-settings-cover.png)

## 2. The position slider and the volume slider

The position slider was one stop:

```text
# logcat/slider-reach-raw.logcat line 81
12-28 08:55:54.913 V/talkback: SpeechControllerImpl( 8338): Speaking fragment text="0:41 of 1:15. Track position. Slider", utteranceId=talkback_12, TtsSpan=null, locale=null, event=type:EVENT_TYPE_ACCESSIBILITY subtype:TYPE_VIEW_ACCESSIBILITY_FOCUSED displayId:0 time:3642502
```

While TalkBack rested on the slider for ten seconds,
no `Speaking fragment` line appeared.
The filtered log has only the trailing stop of the previous announcement at
08:56:01.913 (`No next item, stopping speech queue`).

One TalkBack slider step said the new time once:

```text
# logcat/slider-step-up-raw.logcat line 3
12-28 08:56:12.246 V/talkback: SpeechControllerImpl( 8338): Speaking fragment text="1:02 of 1:15", utteranceId=talkback_14, TtsSpan=null, locale=null, event=type:EVENT_TYPE_ACCESSIBILITY subtype:TYPE_WINDOW_CONTENT_CHANGED displayId:0 time:3659865
```

The media Next key changed the song and said the new song's time once,
but it also said the old song's current time first,
on both runs:

```text
# logcat/slider-media-next-raw.logcat lines 3 and 6
12-28 08:56:15.437 V/talkback: SpeechControllerImpl( 8338): Speaking fragment text="1:05 of 1:15", utteranceId=talkback_15, TtsSpan=null, locale=null, event=type:EVENT_TYPE_ACCESSIBILITY subtype:TYPE_WINDOW_CONTENT_CHANGED displayId:0 time:3663047
12-28 08:56:17.359 V/talkback: SpeechControllerImpl( 8338): Speaking fragment text="0:00 of 1:35", utteranceId=talkback_16, TtsSpan=null, locale=null, event=type:EVENT_TYPE_ACCESSIBILITY subtype:TYPE_WINDOW_CONTENT_CHANGED displayId:0 time:3663118
# logcat/slider-media-next-2-raw.logcat lines 3 and 6
12-28 08:56:39.948 V/talkback: SpeechControllerImpl( 8338): Speaking fragment text="0:24 of 1:35", utteranceId=talkback_17, TtsSpan=null, locale=null, event=type:EVENT_TYPE_ACCESSIBILITY subtype:TYPE_WINDOW_CONTENT_CHANGED displayId:0 time:3687562
12-28 08:56:42.187 V/talkback: SpeechControllerImpl( 8338): Speaking fragment text="0:00 of 1:15", utteranceId=talkback_18, TtsSpan=null, locale=null, event=type:EVENT_TYPE_ACCESSIBILITY subtype:TYPE_WINDOW_CONTENT_CHANGED displayId:0 time:3687734
```

The volume slider in Settings was one stop,
with `Volume` and the percentage:

```text
# logcat/volume-slider-reach-raw.logcat line 53
12-28 08:45:32.612 V/talkback: SpeechControllerImpl( 8338): Speaking fragment text="100%. Volume. Slider", utteranceId=talkback_34, TtsSpan=null, locale=null, event=type:EVENT_TYPE_ACCESSIBILITY subtype:TYPE_VIEW_ACCESSIBILITY_FOCUSED displayId:0 time:3020199
```

Each step said the new percentage:

```text
# logcat/volume-slider-step-1-raw.logcat line 7
12-28 08:45:34.456 V/talkback: SpeechControllerImpl( 8338): Speaking fragment text="95%", utteranceId=talkback_35, TtsSpan=null, locale=null, event=type:EVENT_TYPE_ACCESSIBILITY subtype:TYPE_WINDOW_CONTENT_CHANGED displayId:0 time:3022069
# logcat/volume-slider-step-2-raw.logcat line 3
12-28 08:45:37.987 V/talkback: SpeechControllerImpl( 8338): Speaking fragment text="90%", utteranceId=talkback_36, TtsSpan=null, locale=null, event=type:EVENT_TYPE_ACCESSIBILITY subtype:TYPE_WINDOW_CONTENT_CHANGED displayId:0 time:3025601
```

![The position slider on the inner screen](https://monochromatic-lfs.aquaticat.workers.dev/0276a3bf45046c855dcb66ba34b815634b2e7ed64a084d0b13df41d274ff2eae/doc/audit/music-player-android-the-mends-heard-with-talkback-2026-12-28/pictures/10-position-slider-inner.png)

![The volume slider in Settings on the inner screen](https://monochromatic-lfs.aquaticat.workers.dev/defa84b0b007db56900cfe8744754efe5ac4d20e720112559d19978219a0e642/doc/audit/music-player-android-the-mends-heard-with-talkback-2026-12-28/pictures/11-volume-slider-inner.png)

## 3. The play orders

The four play orders said their places 1 to 4 of 4:

```text
# transcripts/player-with-current-inner.txt lines 16 to 19
16. Not selected. Repeat track. Radio button. 1 of 4. In list. 4 items
17. Selected. Play in order. Radio button. 2 of 4
18. Not selected. Shuffle Album One. Radio button. 3 of 4
19. Not selected. Shuffle all folders. Radio button. 4 of 4
```

The log lines are
[`logcat/player-with-current-inner-raw.logcat`](music-player-android-the-mends-heard-with-talkback-2026-12-28/logcat/player-with-current-inner-raw.logcat)
lines 112,
119,
126 and 133.
The same places appeared on the folded cover in
[`transcripts/player-with-songs-cover.txt`](music-player-android-the-mends-heard-with-talkback-2026-12-28/transcripts/player-with-songs-cover.txt).

## 4. The current song

The current row said its state,
title,
supporting line and role:

```text
# logcat/player-with-current-inner-raw.logcat line 161
12-28 08:54:17.165 V/talkback: SpeechControllerImpl( 8338): Speaking fragment text="Current track. 01 Aurora Drift. 1:15 −18.0 dBTP. Button. In list. 2 items", utteranceId=talkback_24, TtsSpan=null, locale=null, event=type:EVENT_TYPE_ACCESSIBILITY subtype:TYPE_VIEW_ACCESSIBILITY_FOCUSED displayId:0 time:3544753
```

The other row said no state before its title:

```text
# logcat/player-with-current-inner-raw.logcat line 168
12-28 08:54:18.679 V/talkback: SpeechControllerImpl( 8338): Speaking fragment text="02 Cobalt Endless. 1:35 −18.0 dBTP. Button", utteranceId=talkback_25, TtsSpan=null, locale=null, event=type:EVENT_TYPE_ACCESSIBILITY subtype:TYPE_VIEW_ACCESSIBILITY_FOCUSED displayId:0 time:3546264
```

![The current track row on the inner screen](https://monochromatic-lfs.aquaticat.workers.dev/148dcabd26c769fb1459b12688b60444463099cd21d3ff003809c239c535867d/doc/audit/music-player-android-the-mends-heard-with-talkback-2026-12-28/pictures/02-player-with-songs-inner.png)

## 5. The search field

The empty field said `Search music` once:

```text
# logcat/search-empty-inner-raw.logcat line 11
12-28 08:36:25.715 V/talkback: SpeechControllerImpl( 8338): Speaking fragment text="Editing. Edit box. Search music", utteranceId=talkback_2, TtsSpan=null, locale=null, event=type:EVENT_TYPE_ACCESSIBILITY subtype:TYPE_VIEW_ACCESSIBILITY_FOCUSED displayId:0 time:2469766
```

With a word in it,
the field said the word and the name once:

```text
# logcat/search-results-inner-raw.logcat line 11
12-28 08:37:52.027 V/talkback: SpeechControllerImpl( 8338): Speaking fragment text="Editing. Aurora. Edit box. Search music", utteranceId=talkback_2, TtsSpan=null, locale=null, event=type:EVENT_TYPE_ACCESSIBILITY subtype:TYPE_VIEW_ACCESSIBILITY_FOCUSED displayId:0 time:2555997
# logcat/search-nomatch-inner-raw.logcat line 11
12-28 08:39:36.021 V/talkback: SpeechControllerImpl( 8338): Speaking fragment text="Editing. zzzz. Edit box. Search music", utteranceId=talkback_2, TtsSpan=null, locale=null, event=type:EVENT_TYPE_ACCESSIBILITY subtype:TYPE_VIEW_ACCESSIBILITY_FOCUSED displayId:0 time:2660034
```

On the folded cover the field said `Editing. Edit box. Search music` empty and
`Editing. Cobalt. Edit box. Search music` with `Cobalt`.

![The search field empty on the inner screen](https://monochromatic-lfs.aquaticat.workers.dev/13a62d7676ad2372f39c2d6ce288375bc538ddf9844fa34f8febb3bc7eb2255c/doc/audit/music-player-android-the-mends-heard-with-talkback-2026-12-28/pictures/06-search-empty-inner.png)

![The search field with a word on the inner screen](https://monochromatic-lfs.aquaticat.workers.dev/59c9c1c9e234b882d18dad86c87d0d7fc9c081855cb69e9c7c060715f3d8533c/doc/audit/music-player-android-the-mends-heard-with-talkback-2026-12-28/pictures/07-search-results-inner.png)

## 6. The empty player

The message between the top bar and `Allow access` was one stop,
and the two physical log lines belong to one fragment:

```text
# logcat/player-empty-inner-raw.logcat lines 9 and 10
12-28 09:04:57.205 V/talkback: SpeechControllerImpl( 8338): Speaking fragment text="Choose your music
12-28 09:04:57.205 V/talkback: SpeechControllerImpl( 8338): This device's music library needs your permission; a folder needs none.", utteranceId=talkback_49, TtsSpan=null, locale=null, event=type:EVENT_TYPE_ACCESSIBILITY subtype:TYPE_WINDOW_CONTENT_CHANGED displayId:0 time:4182694
```

The focused stop is:

```text
# transcripts/player-empty-inner.txt lines 16 to 18
16. Choose your music
This device's music library needs your permission; a folder needs none.. Heading
17. Allow access. Button
18. Open a folder. Button
```

The double period before `Heading` is TalkBack's own punctuation after the message's visible final period.
The full order was folder area,
deck,
then top-bar controls and the message and buttons in the track pane.

![The empty player on the inner screen](https://monochromatic-lfs.aquaticat.workers.dev/aae84b1b0aaccf1fff5c6abb2b8ebd37754fc6f58e319b51947392c270d12421/doc/audit/music-player-android-the-mends-heard-with-talkback-2026-12-28/pictures/01-player-empty-inner.png)

## 7. A search result

With `Auto-play on select` on,
a result for the non-current song `01 Aurora Drift` said:

```text
# logcat/search-result-hint-inner-raw.logcat lines 27 and 31
12-28 08:39:03.746 V/talkback: SpeechControllerImpl( 8338): Speaking fragment text="Track. 01 Aurora Drift. Album One. Button", utteranceId=talkback_5, TtsSpan=null, locale=null, event=type:EVENT_TYPE_ACCESSIBILITY subtype:TYPE_VIEW_ACCESSIBILITY_FOCUSED displayId:0 time:2631342
12-28 08:39:07.812 V/talkback: SpeechControllerImpl( 8338): Speaking fragment text="Double-tap to Play track", utteranceId=talkback_6, TtsSpan=null, locale=null, event=null
```

With `Auto-play on select` off,
a result for the non-current song `02 Cobalt Endless` on the folded cover said:

```text
# logcat/search-result-hint-select-cover-raw.logcat lines 25 and 29
12-28 09:01:32.279 V/talkback: SpeechControllerImpl( 8338): Speaking fragment text="Track. 02 Cobalt Endless. Album One. Button", utteranceId=talkback_4, TtsSpan=null, locale=null, event=type:EVENT_TYPE_ACCESSIBILITY subtype:TYPE_VIEW_ACCESSIBILITY_FOCUSED displayId:0 time:3979871
12-28 09:01:36.524 V/talkback: SpeechControllerImpl( 8338): Speaking fragment text="Double-tap to Select track", utteranceId=talkback_5, TtsSpan=null, locale=null, event=null
```

The current paused track's result on the cover said `Current track, paused. Track. 01 Aurora Drift. Album One. Button`,
then `Double-tap to Play track`.

![A search result and its Play track hint on the inner screen](https://monochromatic-lfs.aquaticat.workers.dev/fbe9572b873e1389de4c52d0baef64fbae21670f5bdfa1dc3faa9d623abf4457/doc/audit/music-player-android-the-mends-heard-with-talkback-2026-12-28/pictures/12-search-result-hint-inner.png)

![A search result and its Select track hint on the folded cover](https://monochromatic-lfs.aquaticat.workers.dev/1202eee373a499640520a1b1dc2a1f65f0b85a4d57c0812f5ac1559fb6ff5dfe/doc/audit/music-player-android-the-mends-heard-with-talkback-2026-12-28/pictures/13-search-result-hint-select-cover.png)

## 8. The message with Undo

The message was announced once when it arrived,
as one fragment naming its text and both buttons:

```text
# logcat/undo-message-arrival-raw.logcat line 8
12-28 08:52:09.053 V/talkback: SpeechControllerImpl( 8338): Speaking fragment text="Moved 02 Cobalt Endless.flac to trash. Undo. Button. Dismiss Undo message. Button", utteranceId=talkback_11, TtsSpan=null, locale=null, event=type:EVENT_TYPE_ACCESSIBILITY subtype:TYPE_WINDOW_CONTENT_CHANGED displayId:0 time:3415256
```

Its place in the order was after the whole track pane and before the wrap to the folder area:

```text
# transcripts/undo-message-order.txt lines 17 to 24
17. Album One. Heading. Out of list
18. Search music. Button
19. Settings. Button
20. 01 Aurora Drift. 1:15 −18.0 dBTP. Button
21. Moved 02 Cobalt Endless.flac to trash
22. Undo. Button
23. Dismiss Undo message. Button
24. Invented. Heading
```

The log lines are
[`logcat/undo-message-order-raw.logcat`](music-player-android-the-mends-heard-with-talkback-2026-12-28/logcat/undo-message-order-raw.logcat)
lines 144,
151,
158,
165 and 172.
In the traversal the message was three stops:
its text,
`Undo. Button`,
and `Dismiss Undo message. Button`.

![The message with Undo on the inner screen](https://monochromatic-lfs.aquaticat.workers.dev/b2b5cde3cc75ac85c04559e08e9f286e19ec5eabe45089b561b8031c3e85a588/doc/audit/music-player-android-the-mends-heard-with-talkback-2026-12-28/pictures/14-undo-message-inner.png)

![The Undo message reached after the track pane](https://monochromatic-lfs.aquaticat.workers.dev/a32549465851c59544471773100c104c11ff1faa0b1a6a70afb18b26dc533f20/doc/audit/music-player-android-the-mends-heard-with-talkback-2026-12-28/pictures/15-undo-message-after-order.png)

## What did not match

One point did not say only what the brief asks for:
a media Next key press on the position slider said the old song's current time once before the new song's time.
The new song's time was said once.
The name of the next song reached the slider before its time and length,
and the slider took the name for another song.
It was mended after this run (`fix/music-player-android-talkback-says-only-the-time-of-the-next-song`):
only another length or a jump of the position makes the slider say the time.
Two window tests let a song arrive in that order;
TalkBack was not heard again for it.
Everything else in the eight points was heard as described above.

## Not tried

- The hint after an unfolded Search result with `Auto-play on select` off,
  which was tried on the folded cover only.
- A full cycle of the folded cover's Search page with a result:
  its field,
  `Clear search`,
  result and hint were captured,
  but not its wrap back to `Back to player`.
- Search result activation,
  Clear,
  and focus return afterwards.
- A rest on the volume slider;
  only its focus and two steps were captured.
- Speech audio itself;
  speech words were read from TalkBack's verbose logcat,
  not recorded as sound.
- A physical phone,
  a physical fold,
  a real music library,
  and sound.
- Licenses,
  permissions,
  file details,
  the folder picker,
  and the inner `Playing track` template editor,
  which these points do not ask for.

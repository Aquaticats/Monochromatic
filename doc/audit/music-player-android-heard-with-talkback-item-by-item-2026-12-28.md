# What TalkBack reads moving item by item through the Android player, on an emulator, 2026-12-28

Unapproved and non-final.
One run made and checked these observations.
The coordinating session read the transcripts,
the raw log and the code beside them on the same day,
and corrected what this record says of the action words of a search result.
Nothing was mended.

This is **written by Claude**.

## Correction: the empty player's message was reached

Written by Claude on 2026-12-28,
unapproved and non-final.
The transcripts omit the focused message of the empty player.
Their extraction took one logcat line per speech fragment,
while TalkBack writes that fragment over two lines because its text holds a newline.
The raw log holds the focus event between `Settings` and `Allow access`:
`logcat/player-empty-inner-swipe-raw.logcat` lines 39 to 40 (`utteranceId=talkback_67`),
`logcat/player-empty-inner-raw.logcat` lines 24 to 25 (`utteranceId=talkback_110`),
and `logcat/player-empty-cover-raw.logcat` lines 17 to 18 (`utteranceId=talkback_197`),
all with `TYPE_VIEW_ACCESSIBILITY_FOCUSED`.
The player already gives TalkBack one screen-reader-focusable heading node with the whole message and no child,
and `EmptyMessageSpeechWiringTest` in `package/music-player/android-app` pins that for every placeholder message.
Issue 7366's premise does not hold for the released `0.2.1-alpha.6` build,
and no player code changed for it.

## What ran

- The released APK `music-player-0.2.1-alpha.6-android-x86_64.apk`,
  checked against `SHA256SUMS` from the release
  `music-player-v0.2.1-alpha.6` (`sha256sum -c`:
  OK).
  The display size was read once with a read-only `wm size` command;
  `wm density` and any display size change were never run.
- A private copy of the owned Pixel 9 Pro Fold AVD,
  named `player-heard-with-talkback`,
  with its own `HOME`,
  systemd user unit,
  adb server port 5078 and console ports 5678 and 5679,
  headful on the host GPU,
  Android 17 (`google_apis_playstore_ps16k`,
  x86_64),
  4096 MiB and four cores.
  After the launch `adb emu avd path` answered the AVD path inside the run's scratch folder.
  The emulator was started first without and then with `-grpc 8565` for touch injection.
- TalkBack 17.0.0.889642762 (version code 60201248).
  Its own settings enabled `Display speech output`.
  Its `Log output level` was set to `VERBOSE` through
  TalkBack settings > Advanced settings > Developer settings,
  confirming the dialog `Enable verbose logging?`.
  `adb root` was not available on this Play Store image;
  the settings were changed through the TalkBack UI.
- Speech lines were read from `logcat` under TalkBack's verbose
  `SpeechControllerImpl` lines.
  A spoken item is the `TYPE_VIEW_ACCESSIBILITY_FOCUSED` fragment,
  which is the final of the two fragments TalkBack logs for one item.
- Music was invented:
  four short FLAC files with invented names and metadata under
  `/sdcard/Invented/Album One` and `/sdcard/Invented/Album Two`.
- TalkBack's own gestures moved focus.
  Real touch swipes were injected through the emulator's gRPC
  `EmulatorController.sendTouch` controller on `127.0.0.1:8565`,
  as the earlier record
  [`android-emulator-37-talkback-speech-capture.md`](../troubleshooting/android-emulator-37-talkback-speech-capture.md)
  describes.
  The controller listened on `*:8565` rather than loopback only
  (`ss --listening --tcp --numeric`),
  and was used only from this machine.
  The emulator process and its unit were shut down when the run ended.

### Ways of moving focus that did not serve this record

- Hardware `Tab` and `KEYCODE_DPAD_DOWN` did move focus one item at a time on
  Android's own Settings app and in the player.
  On the player they followed Compose's keyboard focus rather than TalkBack's
  reading order:
  the empty player showed only the top-bar controls and action buttons,
  and skipped the disabled deck and its slider,
  while TalkBack swipe traversal spoke those disabled controls.
  Keyboard focus is therefore not recorded as the page order.
- `adb shell input touchscreen swipe` opened Settings pages (`Apps`,
  `Default apps`) instead of moving focus,
  as the earlier record already found.
- `uiautomator dump` registers `UiTestAutomationService`,
  which unbinds and rebinds TalkBack and speaks `TalkBack off` and `TalkBack on`.
  It was used for static tree snapshots and coordinates only.

### Positive control on Android's own Settings

One right swipe moved TalkBack one item at a time on Android's Settings home,
starting from the search field and reaching each list row in order.
The first rows were:

```text
# transcripts/android-settings-positive-control.txt
1. Search Settings
2. Google. Services & preferences. 2 of 28. In list. 28 items, 6 ignored
3. Network & internet. Mobile, Wi‑Fi, hotspot. 4 of 28
4. Connected devices. Bluetooth, pairing. 5 of 28
5. Apps. Assistant, recent apps, default apps. 7 of 28
```

The same swipe moved focus through the full list to `Tips & support. Help articles, phone & chat. 28 of 28`,
then through `Search Settings. Out of list`,
so the method is TalkBack's own swipe traversal and not an app-specific key mapping.

### The Undo message timing setting

For the Undo message pass only,
the system accessibility timeouts
`accessibility_interactive_ui_timeout_ms` and
`accessibility_non_interactive_ui_timeout_ms`
were set to 120000 so the four-second pill could be traversed.
Both settings were deleted afterwards and read back as `null`.
The message's own live announcement was also captured.

## What was heard, page by page

The item lists below stop at the end of the page.
The raw logs and the transcripts from the script are in
[`transcripts/`](music-player-android-heard-with-talkback-item-by-item-2026-12-28/transcripts/)
and
[`logcat/`](music-player-android-heard-with-talkback-item-by-item-2026-12-28/logcat/).
Some raw transcripts keep the wrap into the next cycle after the page ended;
the lists below stop before the wrap.

### Player without songs, inner screen

```text
# transcripts/player-empty-inner.txt
1. Music library. Heading
2. Open. Button
3. Search music. Button
4. Settings. Button
5. Allow access. Button
6. Open a folder. Button
7. 0:00
8. 0.0. Slider. Track position. disabled
9. 0:00
10. Previous track. Button. disabled
11. Play. Button. disabled
12. Next track. Button. disabled
13. Not selected. Repeat track. Radio button. disabled. 1 of 4. In list. 4 items
14. Selected. Play in order. Radio button. disabled. 3 of 4
15. Not selected. Shuffle . Radio button. disabled. 1 of 4
16. Not selected. Shuffle all folders. Radio button. disabled. 3 of 4
17. Music library. Heading. Out of list
```

The headline and sentence are announced when the page opens,
as a content-change fragment,
but are not reached by moving focus forward:

```text
# logcat/player-empty-inner-open.logcat
V/talkback: SpeechControllerImpl: Speaking fragment text="Choose your music
This device's music library needs your permission; a folder needs none.", utteranceId=talkback_9, ... subtype:TYPE_WINDOW_CONTENT_CHANGED
```

The disabled deck controls are reached by swiping,
unlike with the keyboard method.

![Player without songs on the inner screen](https://monochromatic-lfs.aquaticat.workers.dev/9bcc745fcd6d14686bd2891af997d2f831ddda52a1c3090afe01f6560b75dab3/doc/audit/music-player-android-heard-with-talkback-item-by-item-2026-12-28/pictures/player-empty-inner.png)

### Player without songs, cover screen

```text
# transcripts/player-empty-cover.txt
1. Search music. Button
2. Open. Button
3. Settings. Button
4. Allow access. Button
5. Open a folder. Button
6. 0:00
7. 0.0. Slider. Track position. disabled
8. 0:00
9. Previous track. Button. disabled
10. Play. Button. disabled
11. Next track. Button. disabled
12. Not selected. Repeat track. Radio button. disabled. 1 of 4. In list. 4 items
13. Selected. Play in order. Radio button. disabled. 3 of 4
14. Not selected. Shuffle . Radio button. disabled. 1 of 4
15. Not selected. Shuffle all folders. Radio button. disabled. 3 of 4
16. Search music. Button. Out of list
```

The headline and sentence are again announced as a content change,
not reached by moving focus.
The cover's top bar has no folder title here,
so the first reachable item is `Search music. Button`.

![Player without songs on the cover screen](https://monochromatic-lfs.aquaticat.workers.dev/6a1cf10bad74e2f7cd14279ef1318ae810232f173cedcb4d3ccce96c56fa1e0e/doc/audit/music-player-android-heard-with-talkback-item-by-item-2026-12-28/pictures/player-empty-cover.png)

### Player with songs, inner screen

```text
# transcripts/player-with-songs-inner.txt
1. Invented. Heading
2. Open. Button
3. Album One. Heading
4. Search music. Button
5. Settings. Button
6. Selected. capital A. Radio button
7. capital A. Heading. In list. 2 items
8. Selected. Album One. Radio button. 1 of 2
9. Not selected. Album Two. Radio button. 2 of 2
10. Not selected. 01 Aurora Drift. 0:06 −18.0 dBTP. Button. In list. 2 items
11. Not selected. 02 Cobalt Endless. 0:08 −18.0 dBTP. Button
12. 0:00. Out of list
13. 0.0. Slider
14. Track position
15. 0:00
16. Previous track. Button
17. Play. Button
18. Next track. Button
19. Not selected. Repeat track. Radio button. 1 of 4. In list. 4 items
20. Selected. Play in order. Radio button. 3 of 4
21. Not selected. Shuffle Album One. Radio button. 1 of 4
22. Not selected. Shuffle all folders. Radio button. 3 of 4
23. Invented. Heading. Out of list
```

Compared with D39:

> Traverse the folder area first,
> the playback deck second,
> and the track pane last.
> Keep the two left-pane regions contiguous before moving to the track pane.

The order heard differs in three ways:
the track pane's heading `Album One. Heading` is item 3,
before the folder area and before the top bar's Search and Settings;
the track pane rows are items 10 and 11,
before the playback deck at items 12 to 22;
and focus jumps right to the track pane,
back to the top bar,
left to the folder area,
right to the track rows,
then left to the deck.
The playback deck is reached last,
after the track pane.

![Player with songs on the inner screen](https://monochromatic-lfs.aquaticat.workers.dev/f0351cf66642c055923b3500c38c3aabaf3b73bea0c3299677efb8be423a3101/doc/audit/music-player-android-heard-with-talkback-item-by-item-2026-12-28/pictures/player-with-songs-inner.png)

### Player with a current track, inner screen

Track `01 Aurora Drift` was selected in the `Album One` track pane.
The row and deck spoke:

```text
# transcripts/player-playing-inner.txt
10. Selected. 01 Aurora Drift. 0:06 −18.0 dBTP. Button. In list. 2 items
11. Not selected. 02 Cobalt Endless. 0:08 −18.0 dBTP. Button
12. Album One. Button. Out of list
13. 01 Aurora Drift. Button
14. 1 of 2 −18.0 dBTP
15. 0:00
16. 0.0. Slider
17. Track position
18. 0:06
19. Previous track. Button
20. Play. Button
21. Next track. Button
22. Not selected. Repeat track. Radio button. 1 of 4. In list. 4 items
23. Selected. Play in order. Radio button. 3 of 4
24. Not selected. Shuffle Album One. Radio button. 1 of 4
25. Not selected. Shuffle all folders. Radio button. 3 of 4
26. Invented. Heading. Out of list
```

Compared with D40:

> Announce `Current track. Another Xronixle. 4:35 · −1.2 dBTP. Button.` through a
> state description while retaining structured visible descendants.
> Do not repeat the title
> or replace row semantics with one hand-composed sentence.

The current track row is spoken as
`Selected. 01 Aurora Drift. 0:06 −18.0 dBTP. Button`,
not as `Current track. ...`.
The state word is `Selected`,
there is a space rather than `·` before the level,
and no `Current track` state description was heard on the row.
The deck itself speaks the folder and title as two separate buttons,
then the level separately.

![Player with a selected current track on the inner screen](https://monochromatic-lfs.aquaticat.workers.dev/933d6510c3798b6e3e3e6102049e8f2bd690ce1d79b17d3d21bb76853d187a36/doc/audit/music-player-android-heard-with-talkback-item-by-item-2026-12-28/pictures/player-playing-inner.png)

### Player with songs, cover screen

```text
# transcripts/player-with-songs-cover.txt
1. Collapsed. Folder: Album One. Album One. Button
2. Search music. Button
3. Open. Button
4. Settings. Button
5. Selected. 01 Aurora Drift. 0:06 −18.0 dBTP. Button. In list. 2 items
6. Not selected. 02 Cobalt Endless. 0:08 −18.0 dBTP. Button
7. Album One. Button. Out of list
8. 01 Aurora Drift. Button
9. 1 of 2 −18.0 dBTP
10. 0:00
11. 0.0. Slider
12. Track position
13. 0:06
14. Previous track. Button
15. Play. Button
16. Next track. Button
17. Not selected. Repeat track. Radio button. 1 of 4. In list. 4 items
18. Selected. Play in order. Radio button. 3 of 4
19. Not selected. Shuffle Album One. Radio button. 1 of 4
20. Not selected. Shuffle all folders. Radio button. 3 of 4
21. Collapsed. Folder: Album One. Album One. Button. Out of list
```

The cover has no folder rail or album tab list.
Its top folder button says `Album One` twice
and begins with `Collapsed` or `Expanded` state.
The track list comes before the deck.
D39's pane order is written for the unfolded screen,
so it is not tested on the cover.

![Player with songs on the cover screen](https://monochromatic-lfs.aquaticat.workers.dev/64d8a18e0fdb2b074887e1a1b3788ea11c68563e0cea5ff4e50583ddd4bbc322/doc/audit/music-player-android-heard-with-talkback-item-by-item-2026-12-28/pictures/player-with-songs-cover.png)

### Folder picker, inner screen at the device root

```text
# transcripts/folder-picker-inner-root.txt
1. Show roots. Button
2. sdk_gphone16k_x86_64
3. New folder. Button
4. Sort by.... Button
5. More options. Button
6. sdk_gphone16k_x86_64
7. Files on sdk_gphone16k_x86_64. Heading
8. List view. Button
9. Can’t use this folder. To protect your privacy, choose another folder. Row 1. In grid. 5 rows. 4 columns
10. CREATE NEW FOLDER. Button
11. Alarms. Row 2. Column 1
12. Android. Column 2
13. Audiobooks. Column 3
14. DCIM. Column 4
15. Documents. Row 3. Column 1
16. Download. Column 2
17. Invented. Column 3
18. Movies. Column 4
19. Music. Row 4. Column 1
20. Notifications. Column 2
21. Pictures. Column 3
22. Podcasts. Column 4
23. Recordings. Row 5. Column 1
24. Ringtones. Column 2
25. USE THIS FOLDER. Button. disabled. Out of grid
```

The device name `sdk_gphone16k_x86_64` is reached twice.
The root cannot be chosen,
so `USE THIS FOLDER` is read as `disabled`.
`Sort by....` and `Can’t use this folder. ...` carry double periods from
TalkBack's own punctuation after a trailing period or ellipsis in the visible text.

![Folder picker at the device root on the inner screen](https://monochromatic-lfs.aquaticat.workers.dev/6c6728e4600b348d81582c26537719b3980a2af34be883574e4e09e1407527dd/doc/audit/music-player-android-heard-with-talkback-item-by-item-2026-12-28/pictures/folder-picker-inner-root.png)

### Folder picker, cover screen at the device root

```text
# transcripts/folder-picker-cover.txt
1. Show roots. Button
2. Files on sdk_gphone16k_x86_64. Heading
3. List view. Button
4. sdk_gphone16k_x86_64
5. New folder. Button
6. Sort by.... Button
7. More options. Button
8. Can’t use this folder. To protect your privacy, choose another folder. Row 1. In grid. 8 rows. 2 columns
9. CREATE NEW FOLDER. Button
10. Alarms. Row 2. Column 1
11. Android. Column 2
12. Audiobooks. Row 3. Column 1
13. DCIM. Column 2
14. Documents. Row 4. Column 1
15. Download. Column 2
16. Invented. Row 5. Column 1
17. Movies. Column 2
18. Music. Row 6. Column 1
19. Notifications. Column 2
20. Pictures. Row 7. Column 1
21. Podcasts. Column 2
22. Recordings. Row 8. Column 1
23. Ringtones. Column 2
24. USE THIS FOLDER. Button. disabled. Out of grid
```

The cover root heading and `List view` come before the device name,
where the inner root had the device name first and then the heading.
The device name is again reached twice.
Inside `Invented` both screens read the same words in the same order
(`transcripts/folder-picker-inner.txt` and `transcripts/folder-picker-cover-current.txt`):

```text
# transcripts/folder-picker-inner.txt
1. Show roots. Button
2. Invented
3. New folder. Button
4. Sort by.... Button
5. More options. Button
6. sdk_gphone16k_x86_64. 1 of 2. In list. 2 items
7. Invented. 2 of 2
8. Files in Invented. Heading. Out of list
9. List view. Button
10. Album One. Column 1. In grid. 1 row. 2 columns
11. Album Two. Column 2
12. USE THIS FOLDER. Button. Out of grid
```

![Folder picker at the device root on the cover screen](https://monochromatic-lfs.aquaticat.workers.dev/bb81953cfd7485b85fb532695c12639bb979b7a41b43164a729a9490b12a90e3/doc/audit/music-player-android-heard-with-talkback-item-by-item-2026-12-28/pictures/folder-picker-cover-root.png)

### Search with an empty query, inner screen

The page opened with accessibility focus on the query field.
Moving left once from the query field reached Back,
which is the top of the page.
The traversal below starts there.
The keyboard was hidden with Back before the traversal.

```text
# transcripts/search-empty-inner-nokb.txt
1. Back to player. Button
2. Editing. Edit box. Search music. Search music
3. Selected. capital A. Radio button
4. capital A. Heading. In list. 2 items
5. Selected. Album One. Radio button. 1 of 2
6. Not selected. Album Two. Radio button. 2 of 2
7. Search your music. Out of list
8. Type a name to explore your library.
9. 0:00
10. 0.0. Slider
11. Track position
12. 0:00
13. Previous track. Button
14. Play. Button
15. Next track. Button
16. Not selected. Repeat track. Radio button. 1 of 4. In list. 4 items
17. Selected. Play in order. Radio button. 3 of 4
18. Not selected. Shuffle Album One. Radio button. 1 of 4
19. Not selected. Shuffle all folders. Radio button. 3 of 4
20. Invented. Heading. Out of list
21. Open. Button
```

D75 says:

> Initial accessibility focus goes to the query field on both Fold panels.
> Its accessible name remains “Search music”;
> the current value is separate from that name.
> Back remains the preceding reachable control in the header's reading order.

The initial focus on the query field and Back before it match D75.
When the field is empty,
TalkBack speaks `Search music` twice:
`Editing. Edit box. Search music. Search music`.
The visible placeholder and the accessible name carry the same words,
so the value is not heard as separate from the name.

D76 says:

> The linear Search region is Back,
> query,
> Clear when present,
> then the current results or status.
> On the inner panel,
> the retained folder region follows as a whole,
> including its header,
> alphabet rail and folder grid,
> then the complete playback deck.
> Do not interleave the left alphabet rail between the query and results.

The order heard here is:
Back,
query,
alphabet rail `capital A`,
folder names,
status `Search your music` and `Type a name to explore your library.`,
the deck,
then the retained folder header `Invented. Heading` and `Open. Button`.
The alphabet rail sits between the query and the status;
the status is after the folder names;
the folder header comes after the deck;
the folder region is not read as a whole;
the deck is not last.

With the keyboard open after opening Search,
the swipe traversal continued past
the app's status into keyboard items (`Open features menu`,
`This app does not support images here`,
twice),
so that run is kept only as the keyboard-open transcript
`transcripts/search-empty-inner.txt`;
the list above is the page without the keyboard.

### Search with results, inner screen

```text
# transcripts/search-results-inner.txt
1. Back to player. Button
2. Editing. Aurora. Edit box. Search music
3. Clear search. Button
4. Selected. capital A. Radio button
5. capital A. Heading. In list. 2 items
6. Selected. Album One. Radio button. 1 of 2
7. Not selected. Album Two. Radio button. 2 of 2
8. Track. 01 Aurora Drift. Album One. Button. Out of list
9. 0:00
10. 0.0. Slider
11. Track position
12. 0:00
13. Previous track. Button
14. Play. Button
15. Next track. Button
16. Not selected. Repeat track. Radio button. 1 of 4. In list. 4 items
17. Selected. Play in order. Radio button. 3 of 4
18. Not selected. Shuffle Album One. Radio button. 1 of 4
19. Not selected. Shuffle all folders. Radio button. 3 of 4
20. Invented. Heading. Out of list
21. Open. Button
```

The result is item 8,
after the alphabet rail and folder names,
not before the folder region as D76 says.
Its words are `Track. 01 Aurora Drift. Album One. Button. Out of list`.

D77 says:

> Expose each result as one actionable semantic unit:
> own filename/folder name once,
> track/folder kind,
> useful parent context and the real activation meaning.

And D127 says:

> The spoken action of a result for a track that is not current was "Play track" (D77),
> which no longer describes the action.
> It is now "Select track" on both platforms;

The heard result has the kind `Track`,
the name `01 Aurora Drift` once,
and the parent `Album One`,
and the role `Button`.

Whether TalkBack also names the action is not known from this run.
TalkBack says it as a hint after a pause ("Double-tap to" and the action),
and the run swiped on before a hint came.
`SearchPage.kt` gives each result its action name as the label of its click.

### Search with no match, inner screen

```text
# transcripts/search-nomatch-inner.txt
1. Back to player. Button
2. Editing. zzzz. Edit box. Search music
3. Clear search. Button
4. Selected. capital A. Radio button
5. capital A. Heading. In list. 2 items
6. Selected. Album One. Radio button. 1 of 2
7. Not selected. Album Two. Radio button. 2 of 2
8. No results for “zzzz”. Out of list
9. Try another name.
10. 0:00
11. 0.0. Slider
12. Track position
13. 0:00
14. Previous track. Button
15. Play. Button
16. Next track. Button
17. Not selected. Repeat track. Radio button. 1 of 4. In list. 4 items
18. Selected. Play in order. Radio button. 3 of 4
19. Not selected. Shuffle Album One. Radio button. 1 of 4
20. Not selected. Shuffle all folders. Radio button. 3 of 4
21. Invented. Heading. Out of list
22. Open. Button
```

The completed no-match status names the query,
which D78 allows:

> Completed no match may name the query;

The status is again after the folder names and before the deck,
and the folder header is again last.

### Search, cover screen

Empty query:

```text
# transcripts/search-empty-cover.txt
1. Back to player. Button
2. Editing. Edit box. Search music. Search music
3. Search your music
4. Type a name to explore your library.
```

With results:

```text
# transcripts/search-results-cover.txt
1. Back to player. Button
2. Editing. Aurora. Edit box. Search music
3. Clear search. Button
4. Current track, paused. Track. 01 Aurora Drift. Album One. Button
```

With no match:

```text
# transcripts/search-nomatch-cover.txt
1. Back to player. Button
2. Editing. Aurorazzzz. Edit box. Search music
3. Clear search. Button
4. No results for “Aurorazzzz”
5. Try another name.
```

The cover Search page is only its own region:
Back,
query,
Clear when present,
then the result or status.
There is no retained folder region and no deck on it,
which matches D76's cover sentence:

> The cover has only its full-width Search destination;
> do not add a cover Search deck to reproduce the inner layout.

The current-track result on the cover says
`Current track, paused. Track. 01 Aurora Drift. Album One. Button`.
It has `Current track, paused` as state,
and the player row on the inner screen said `Selected.` instead.
D77 says the current track offers `Pause track` while playing,
or `Play track` while paused;
that hint was not waited for.

![Search with results on the cover screen](https://monochromatic-lfs.aquaticat.workers.dev/f0e2662f289b61313c375b02b8c1f6c5788328ee7dc69497e39a09288041b2bf/doc/audit/music-player-android-heard-with-talkback-item-by-item-2026-12-28/pictures/search-results-cover.png)

### Track menu, inner screen

The menu was opened by a long press on `01 Aurora Drift` while TalkBack was off,
then TalkBack was enabled again and focus was placed on the menu title.

```text
# transcripts/track-menu-inner.txt
1. 01 Aurora Drift.flac
2. Play
3. Start shuffle from here
4. File details · −18.0 dBTP
5. Show in file manager
6. Copy filename
7. Move to trash
```

None of the menu rows carries the role word `Button` in its spoken fragment,
unlike the player's buttons.
The title includes the file extension `.flac`.

### File details, inner screen

```text
# transcripts/file-details-inner.txt
1. File details
2. 01 Aurora Drift.flac. In list. 13 items
3. Album One
4. Title
5. Artist
6. Aurora Drift
7. Invented Artist
8. Album
9. Album One
10. Sound
11. Format
12. Bit rate
13. FLAC, 16-bit
14. 134 kbps
15. Sample rate
16. Channels
17. 44,100 Hz
18. 1 (mono)
19. Duration
20. True peak
21. 0:06
22. −18.0 dBTP
23. Playback level
24. 0 dB
25. File
26. File size
27. Modified
28. 98.2 KB
29. 28 Dec 2026, 04:46
30. Encoder
31. Lavf63.16.100
32. Close. Button. Out of list
```

The cells are read as the pair of labels on one row,
then the pair of values,
not label and value together for one cell:
`Title`,
`Artist`,
`Aurora Drift`,
`Invented Artist`,
and so on.

![File details on the inner screen](https://monochromatic-lfs.aquaticat.workers.dev/d3c4052eee9d38948dab9bab712d9a372f0891ecfa7636a08996a715c7282b99/doc/audit/music-player-android-heard-with-talkback-item-by-item-2026-12-28/pictures/file-details-inner.png)

### Settings, inner screen

```text
# transcripts/settings-inner.txt
1. Back to player. Button
2. Settings. Heading
3. Track rows. Heading
4. Templates. Heading
5. Selected. Track rows. 0:06 −18.0 dBTP. Button
6. Not selected. Playing track. 1 of 2 −18.0 dBTP. Button
7. Playback. Heading
8. On. Auto-play on select. Select and play at once. Switch
9. Volume
10. 100%
11. 100%. Slider
12. Volume
13. Appearance. Heading
14. Off. Invert theme. Follow system theme. Switch
15. Memory. Heading
16. Memory for track levels
17. Automatic, up to 30 MB on this device
18. Smaller, 16 MB. Button
19. Memory for track levels, 30 MB. 30. MB
20. Larger, 32 MB. Button
21. Reset to Automatic. Button. disabled
22. About. Heading
23. Not selected. Permissions. Music and notifications. Button
24. Not selected. Licenses. Open-source libraries used by this app. Button
25. Preview. Heading
26. 01 Aurora Drift
27. 0:06 −18.0 dBTP
28. 02 Cobalt Endless
29. 0:08 −18.0 dBTP
30. From your library.
31. $tf(mi(len), m:ss)$ $mi(peak)$. Edit box. Template
32. Fields. Heading
33. Title. 01 Aurora Drift. mi(title). Button
34. File name. 01 Aurora Drift. mi(file). Button
35. Extension. flac. mi(ext). Button
36. Folder. Album One. mi(folder). Button
37. Path. Album One/01 Aurora Drift.flac. mi(path). Button
38. Duration. 0:06. mi(len). Button
39. True peak. −18.0 dBTP. mi(peak). Button
```

On the inner screen the template editor is the right pane of Settings.
The right pane's heading `Track rows. Heading` is read at item 3,
before the left pane's `Templates. Heading` and its rows;
the left Settings list is then read through `About`,
and the template editor's `Preview` and fields follow from item 25.
`Volume` is reached twice:
the row text `Volume` at item 9 and again at item 12 after the slider's
`100%. Slider` value.

![Settings with the embedded template editor on the inner screen](https://monochromatic-lfs.aquaticat.workers.dev/4890d03468dda941fba62a1163ba8683366ed006f6f1cd4c1071f371c6c38f89/doc/audit/music-player-android-heard-with-talkback-item-by-item-2026-12-28/pictures/settings-inner.png)

### Permissions, inner screen

The Permissions page replaces the right pane of Settings on the inner screen.
The left Settings list was scrolled to show the About group;
its rows from `Auto-play on select` to `Licenses` were still read.

```text
# transcripts/permissions-inner.txt
1. Back to player. Button
2. Settings. Heading
3. Permissions. Heading
4. On. Auto-play on select. Select and play at once. Switch
5. Volume
6. 100%
7. 100%. Slider
8. Volume
9. Appearance. Heading
10. Off. Invert theme. Follow system theme. Switch
11. Memory. Heading
12. Memory for track levels
13. Automatic, up to 30 MB on this device
14. Smaller, 16 MB. Button
15. Memory for track levels, 30 MB. 30. MB
16. Larger, 32 MB. Button
17. Reset to Automatic. Button. disabled
18. About. Heading
19. Selected. Permissions. Music and notifications. Button
20. Not selected. Licenses. Open-source libraries used by this app. Button
21. Music on this device. Shows this device's own music library. A folder you open works without this.. Not allowed. Button
22. Notifications. Tell you about measuring and about problems, such as a file that can't be played. The player works without them.. Allowed. Button
```

The right pane's heading `Permissions. Heading` is item 3,
before the left Settings rows;
the two permission items are last.
Each permission's supporting sentence ends with a period in its visible text,
and TalkBack's own sentence punctuation produces `..` in the spoken line.
`Notifications` is `Allowed` because the run allowed the app's notification prompt;
`Music on this device` is `Not allowed` because only a chosen folder was opened.

### Licenses, inner screen

TalkBack's list count in this page is `9831 items`.
The first items heard were:

```text
# transcripts/licenses-inner.txt
1. Back to player. Button
2. Settings. Heading
3. Licenses. Heading
4. On. Auto-play on select. Select and play at once. Switch
20. Selected. Licenses. Open-source libraries used by this app. Button
21. Music Player 0.2.1-alpha.6 for Android: license notices. Heading. In list. 9831 items
22. This file lists the licenses of Music Player for Android and of every third-party component built into the app: ...
23. Music Player is licensed under the GNU Lesser General Public License, version 3 or later. ...
24. Music Player: GNU Lesser General Public License, version 3 or later. Heading
```

The full recorded prefix (items 1 to 88 of the 9831-item list) is in
`transcripts/licenses-inner.txt`.
The rest of the list was not tried.
The left Settings list was scrolled to the About group for this pass,
so `Templates` and its rows are not among items 4 to 20 of this pass;
they were recorded on the Settings pass.

![Licenses on the inner screen](https://monochromatic-lfs.aquaticat.workers.dev/5c1bd551701e47b0594c649fd6f06bf36cf6b4eaf40162fa3fd19648ab7d1e6a/doc/audit/music-player-android-heard-with-talkback-item-by-item-2026-12-28/pictures/licenses-inner.png)

### Settings, cover screen

```text
# transcripts/settings-cover.txt
1. Back to player. Button
2. Settings. Heading
3. Templates. Heading
4. Track rows. 0:06 −18.0 dBTP. Button
5. Playing track. 1 of 2 −18.0 dBTP. Button
6. Playback. Heading
7. On. Auto-play on select. Select and play at once. Switch
8. Volume
9. 100%
10. 100%. Slider
11. Volume
12. Appearance. Heading
13. Off. Invert theme. Follow system theme. Switch
14. Memory. Heading
15. Memory for track levels
16. Automatic, up to 30 MB on this device
17. Smaller, 16 MB. Button
18. Memory for track levels, 30 MB. 30. MB
19. Larger, 32 MB. Button
20. Reset to Automatic. Button. disabled
21. About. Heading
22. Permissions. Music and notifications. Button
23. Licenses. Open-source libraries used by this app. Button
```

On the cover the template editor is not in this page.
The template rows say `Track rows. 0:06 ... Button` and
`Playing track. 1 of 2 ... Button`,
without the `Selected` or `Not selected` state words heard on the inner screen.
`Volume` is again reached twice.

![Settings on the cover screen](https://monochromatic-lfs.aquaticat.workers.dev/ea8657ae1c3f1bcfb654a7707d4f6501c88c14f23d3403e22d74b3f76f91b5a9/doc/audit/music-player-android-heard-with-talkback-item-by-item-2026-12-28/pictures/settings-cover.png)

### Template editor, cover screen

The `Playing track` template was opened from the Settings row.

```text
# transcripts/template-editor-cover.txt
1. Back to Settings. Button
2. Playing track. Heading
3. Preview. Heading
4. 01 Aurora Drift
5. 1 of 2 −18.0 dBTP
6. 02 Cobalt Endless
7. 2 of 2 −18.0 dBTP
8. From your library.
9. $mi(track)$ of $mi(total)$ $mi(peak)$. Edit box. Template
10. Fields. Heading
11. Title. 01 Aurora Drift. mi(title). Button
12. File name. 01 Aurora Drift. mi(file). Button
13. Extension. flac. mi(ext). Button
14. Folder. Album One. mi(folder). Button
15. Path. Album One/01 Aurora Drift.flac. mi(path). Button
16. Duration. 0:06. mi(len). Button
17. True peak. −18.0 dBTP. mi(peak). Button
18. Place in folder. 1. mi(track). Button
19. Tracks in folder. 2. mi(total). Button
```

The inner Settings pass showed the `Track rows` template's fields;
the `Playing track` template on the inner screen was not tried.
The `Track rows` template on the cover screen was not tried.

![Playing track template editor on the cover screen](https://monochromatic-lfs.aquaticat.workers.dev/5b4f57c96d42a91b7e80cf29a4b86ebcc789b08c3b5fd251ef639b92a005f379/doc/audit/music-player-android-heard-with-talkback-item-by-item-2026-12-28/pictures/template-editor-cover.png)

### Permissions, cover screen

```text
# transcripts/permissions-cover.txt
1. Back to Settings. Button
2. Permissions. Heading
3. Music on this device. Shows this device's own music library. A folder you open works without this.. Not allowed. Button
4. Notifications. Tell you about measuring and about problems, such as a file that can't be played. The player works without them.. Allowed. Button
```

The cover Permissions page is a full page with `Back to Settings` at the top.
Its words and states match the inner right pane.

### Licenses, cover screen

```text
# transcripts/licenses-cover.txt
1. Back to Settings. Button
2. Licenses. Heading
3. Music Player 0.2.1-alpha.6 for Android: license notices. Heading. In list. 9831 items
4. This file lists the licenses of Music Player for Android and of every third-party component built into the app: ...
5. Music Player is licensed under the GNU Lesser General Public License, version 3 or later. ...
6. Music Player: GNU Lesser General Public License, version 3 or later. Heading
```

The recorded prefix for the cover is in `transcripts/licenses-cover.txt`
(items 1 to 40 of the 9831-item list).
The rest of the list was not tried.

### Message with Undo, inner screen

Moving a track to trash posted one live announcement:

```text
# logcat/undo-message-inner-raw.logcat
V/talkback: SpeechControllerImpl: Speaking fragment text="Moved 02 Cobalt Endless.flac to trash. Undo. Button. Dismiss Undo message. Button", utteranceId=talkback_2, ... subtype:TYPE_WINDOW_STATE_CHANGED
```

With the message still on screen,
the page traversal from the top reached the message after the deck:

```text
# transcripts/undo-message-inner.txt
1. Invented. Heading
...
24. Not selected. Shuffle all folders. Radio button. 1 of 4. In list. 4 items
25. Moved 02 Cobalt Endless.flac to trash. Out of list
26. Undo. Button
27. Dismiss Undo message. Button
28. Invented. Heading
```

The message text,
`Undo. Button`,
and `Dismiss Undo message. Button` were reached in that order at the end of the page.
`Undo` was activated and restored `02 Cobalt Endless`.

![The Undo message on the inner screen](https://monochromatic-lfs.aquaticat.workers.dev/01463387a1e6ec2f752a6a24c1f502228ec9c98851a7908bd19a3db1718eb92c/doc/audit/music-player-android-heard-with-talkback-item-by-item-2026-12-28/pictures/undo-message-inner.png)

## Not tried

- The full list of the Licenses page beyond the recorded prefix
  (TalkBack reports 9831 items on both screens).
- The message with Undo on the cover screen.
- The track menu on the cover screen.
- The `Playing track` template editor on the inner screen,
  and the `Track rows` template editor on the cover screen.
- TalkBack's focus return and announcement behaviour after activating a
  Search result,
  a folder result,
  Clear,
  and a fold change (D78 to D80).
- The actual speech audio:
  speech words are read from TalkBack's own verbose
  logcat lines and its `Display speech output` overlay,
  not recorded as sound.
- A physical phone,
  a physical fold,
  a real music library,
  and sound.
- The focus order while TalkBack is in a different reading control granularity
  (character,
  word,
  line,
  paragraph,
  window).

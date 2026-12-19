# Music Player 0.1.19 cuts a folder with room left in the playback heading

## Symptom (2026-12-18T14:05:29-05:00)

On the desktop a long folder name ends in an ellipsis before the slash.
The whole heading looks centered and is much narrower than the seek row.
On a phone the folder can also wrap,
with different starting positions for its lines.
The owner said "And my pixel 6's 超 and P are not aligned."

## Root cause

The following paths are relative to `package/music-player` at `music-player-v0.1.19`.
The player limits the folder before it knows how much of the row the song will leave.
The desktop measures both names but uses the title measurement only after limiting the folder.
It centers the result,
so a title shorter than the remaining width leaves space on both sides.

```slint
// desktop-app/ui/deck.slint:374-385
property <length> folder-w: root.folder == "" ? 0px : min(m-folder.preferred-width, root.width * 0.4);
property <length> title-w: min(m-title.preferred-width, max(0px, root.avail - root.folder-w - root.sep-w));
property <length> title-line-w: root.folder-w + root.sep-w + root.title-w;
property <length> title-line-x: root.pad-x + max(0px, (root.avail - root.title-line-w) / 2);
```

Android chooses a limit from the number of lines.
The following paths start at `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer`.

```kotlin
// core/DeckLayoutRules.kt:24-27
internal const val LARGE_TEXT_FONT_SCALE: Float = 1.5f
internal fun headingLineBudget(fontScale: Float): Int = if (fontScale >= LARGE_TEXT_FONT_SCALE) 2 else 1
```

```kotlin
// TransportDeck.kt:243-254, 880 and 897
private const val FOLDER_MAX_WIDTH_FRACTION: Float = 0.4f
private const val LARGE_TEXT_FOLDER_FRACTION: Float = 0.5f
val lines: Int = headingLineBudget(LocalDensity.current.fontScale)
val folderMaxWidth: Dp = maxWidth * if (lines > 1) LARGE_TEXT_FOLDER_FRACTION else FOLDER_MAX_WIDTH_FRACTION
```

The folder lines share an end on this left-to-right screen.
The song starts at the other side of the slash and can leave some of its allocation unused.
The text cuts at the end.

```kotlin
// TransportDeck.kt:910-913, 930, 933 and 991-993
modifier = Modifier.widthIn(max = folderMaxWidth),
lines = lines,
alignment = Alignment.CenterEnd,
textAlign = TextAlign.End,
// Title
modifier = Modifier.weight(1f, fill = false),
textAlign = if (folder.isNotEmpty()) TextAlign.Start else TextAlign.Center,
// Both names
textAlign = textAlign,
maxLines = lines,
overflow = TextOverflow.Ellipsis,
```

The middle cut in [the Shuffle decision](../../package/music-player/design/decisions.md) (D135)
belongs to the playback mode button.
The [large-text correction](music-player-android-deck-heading-at-large-text.md) measured vertical centering.
Neither check establishes that a long folder gets spare width or that its lines share a start.

## Verification (2026-12-18T14:09:11-05:00)

Codex checked the desktop screenshot and the running Linux executable.
The 640 logical pixel pane at scale 3 occupies 1,920 px.
At a minimum RGB component above 129,
excluding colored annotations,
the visible heading had insets of 245 and 246 px.
The clock digits were 96 px from each edge,
and the mode control 93 px.
The 768 px folder limit left the heading centered within a pixel.

Codex checked the focused player and two settled captures on the USB Pixel 6 at 1080 by 2400,
356 dpi,
three-button navigation,
API 37 and 150% text.
The folder text box began at x = 36 px.
The two lines of visible text began at x = 99 and 154 px on both captures.
The first and second lines ended at x = 530 and 528 px.
The physical captures stay private.

To reproduce,
open a library and select a track inside a folder.
Try a short pair,
then a long folder and a short track,
then a short folder and a long track.
Use a folder such as `超銀河鉄道 (Cosmic Polaris Express)` with a long track at 150% on the phone.
Compare the first visible glyph of each wrapped line,
the complete names,
the slash and both clocks.
For a single-display phone with the player in front,
run the following commands.

```sh
# Repository root
adb -d shell settings get system font_scale
adb -d shell settings get secure display_density_forced
adb -d shell dumpsys package dev.monochromatic.musicplayer | rg versionName
adb -d shell dumpsys window | rg mCurrentFocus
```

Short pairs fit.
A long title after a short folder can use the remaining row.
A long folder before a short title loses text at the cap.
A wrapped folder with unequal line lengths shows the difference between the starts.

## Correction (2026-12-18T17:56:29-05:00)

The owner approved [the design study](../../package/music-player/design/questions/deck-heading-edges.html)
with "Approved.
Go implement."
The owner asked to extract the difficult text logic.
Codex implemented [paired text](../../package/music-player/paired-text/README.md)
and the desktop and Android adapters in `5a97a25c1ae`.
The decision is [D136](../../package/music-player/design/decisions.md).
The library measures both names before sharing the width.
It tries a second line before cutting either middle.
The slash is measured from the ink of each column.
The clickable regions keep their own widths,
and the two original strings remain available for accessibility.

Codex replayed the report on the installed 0.1.19 executable with a disposable library.
The 3× desktop render reproduced the 245 and 246 px outer margins.
The gap was 41 px to the left of the slash and 18 to its right.
On the reconnected Pixel 6,
the installed APK matched the public arm64 release byte for byte.
The same folder starts were 99 and 154 px.
The slash occupied x = 549 to 566 with 18 and 23 px beside it.
See [the implementation measurements](../../package/music-player/design/HANDOFF.md)
for the comparisons against the approved renders.

## Installed verification (2026-12-18T18:33:30-05:00)

Codex installed the public [0.1.20 release](https://github.com/Aquaticats/Monochromatic/releases/tag/music-player-v0.1.20)
and checked the running Linux executable and the installed Pixel APK against the downloads.
The owner approved the design.
No separate review of these installed results is recorded.

### Linux at 3×

The reported folder now kept its entire final volume name.
Its outside margins changed from 245 and 246 px to 129 and 130 px.
The 41 and 18 px gaps around the slash became 18 and 18 px.
The same gap held across all 14 cases,
including the 13 examples from the study.
Six wrapped.
The 3 and 0 of `vol.3 / 05` both spanned y = 59 to 94.
All six pairs captured on both releases had identical pixels beneath the title after bottom alignment.
A wrapped heading added 72 physical pixels above those controls.

With 25 disposable tracks and track 12 selected,
a click on either line of the wrapped folder revealed the first row.
Either line of the title brought track 12 to the top.
Selection,
the paused position and mode did not change.
Check the painted list because the last logged scroll offset can predate a programmatic reveal.

The installed player exited normally and saved Repeat mode and 63.213514739229026 seconds.
The launcher initially placed the window on another output.
The settled window was back at its original 1280 by 672 logical pixels and position.
The initial play-state log showed zero before the layout report showed the exact saved position.
The session file matched the shutdown save byte for byte.
During playback,
the visible wrapped heading had 260 px on each outside edge and 18 px on each side of the slash.

### Pixel 6 at 150%

On the same song,
the settings still showed 356 dpi and 150% text.
The first frame after startup lacked a title.
Codex waited for the saved library to return and checked matching populated frames.
With the minimum of the RGB channels greater than 129,
`超` and `P` began at x = 37 and 36 instead of 99 and 154.
This leaves one physical pixel between the starts,
within the one-pixel allowance in `DeckHeadingWiringTest.kt`.
The partially covered preceding columns peaked at 122 and 118 respectively.
Both folder lines ended at x = 480.
The slash occupied 500 through 517.
Both title lines extended from 537 through 1043,
so the gaps on either side of the slash were both 19 px.
The final dot and the closing parenthesis met the rightmost mode outline pixel.
The pixels from y = 1706 to the bottom matched the 0.1.19 capture exactly.
The phone captures stay private.

## Verified workarounds

The owner requested design rounds first.
Their authored breaks illustrated the desired appearance.
Those examples alone could not correct the installed copies.

## What does not work

Checking the midpoint alone misses premature shortening.
Checking only text boxes misses the start of each line.
The phone's navigation setting matters.
The emulator reserved 73 px at both sides in gesture mode and zero with three buttons.
Codex discarded the gesture comparison and captured new images at the matching width.

## Upstream filing decision

The limits,
alignment and overflow behavior are application choices.
No defect or fix in Slint or Compose has been established.
Upstream support,
contribution policy,
acceptance prospects and an upstream prototype do not apply.
Nothing to file.

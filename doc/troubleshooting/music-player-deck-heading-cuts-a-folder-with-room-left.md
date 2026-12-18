# Music Player 0.1.19 cuts a folder with room left in the playback heading

## Symptom (2026-12-18T14:05:29-05:00)

On the desktop a long folder name ends in an ellipsis before the slash.
The whole heading looks centered and is much narrower than the seek row.
On a phone the folder can also wrap, with different starting positions for its lines.
The owner said "And my pixel 6's 超 and P are not aligned."

## Root cause

The following paths are relative to `package/music-player` at `music-player-v0.1.19`.
The player limits the folder before it knows how much of the row the song will leave.
The desktop measures both names but uses the title measurement only after limiting the folder.
It centers the result, so a title shorter than the remaining width leaves space on both sides.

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
At a minimum RGB component above 129, excluding colored annotations,
the visible heading had insets of 245 and 246 px.
The clock digits were 96 px from each edge, and the mode control 93 px.
The 768 px folder limit left the heading centered within a pixel.

Codex checked the focused player and two settled captures on the USB Pixel 6 at 1080 by 2400,
356 dpi, three-button navigation, API 37 and 150% text.
The folder text box began at x = 36 px.
The two lines of visible text began at x = 99 and 154 px on both captures.
The first and second lines ended at x = 530 and 528 px.
The physical captures stay private.

To reproduce, open a library and select a track inside a folder.
Try a short pair, then a long folder and a short track, then a short folder and a long track.
Use a folder such as `超銀河鉄道 (Cosmic Polaris Express)` with a long track at 150% on the phone.
Compare the first visible glyph of each wrapped line, the complete names, the slash and both clocks.
For a single-display phone with the player in front, run the following commands.

```sh
# Repository root
adb -d shell settings get system font_scale
adb -d shell settings get secure display_density_forced
adb -d shell dumpsys package dev.monochromatic.musicplayer | rg versionName
adb -d shell dumpsys window | rg mCurrentFocus
```

Short pairs fit. A long title after a short folder can use the remaining row.
A long folder before a short title loses text at the cap.
A wrapped folder with unequal line lengths shows the difference between the starts.

## Verified workarounds

No change to the installed apps. The owner asked for design rounds first.
The candidate images show invented names using the reported geometry.
They establish the appearance of these examples only.

## What does not work

Checking the midpoint alone misses premature shortening.
Checking only text boxes misses the start of each line.
The phone's navigation setting matters.
The emulator reserved 73 px at both sides in gesture mode and zero with three buttons.
Codex discarded the gesture comparison and captured new images at the matching width.

## Upstream filing decision

The limits, alignment and overflow behavior are application choices.
No defect or fix in Slint or Compose has been established.
Upstream support, contribution policy, acceptance prospects and an upstream prototype do not apply.
Nothing to file.

# Music Player 0.1.16 on Android offsets the folder and title at 150% text

## Symptom

The owner asked "The dir/title in the deck looks uncentered and too huge on my phone?"
On the Pixel 6 a short directory sat high beside the slash.
The long title wrapped to three lines to its right and still ended in an ellipsis.
The centered count and the rest of the deck did not share that offset.

## Root cause

The paths here are relative to
`package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer` at `music-player-v0.1.16`.
In `core/DeckLayoutRules.kt:24-49` the line counts diverge at the phone's exact scale.

```kotlin
// core/DeckLayoutRules.kt
internal const val LARGE_TEXT_FONT_SCALE: Float = 1.5f
internal fun headingLineBudget(fontScale: Float): Int = if (fontScale >= LARGE_TEXT_FONT_SCALE) 2 else 1
internal fun titleLineBudget(fontScale: Float): Int =
    headingLineBudget(fontScale) + if (fontScale >= LARGE_TEXT_FONT_SCALE) 1 else 0
```

In `TransportDeck.kt:878-922`,
`deckHeading` centers the cells in a row.
Both use `titleMedium`.
The folder uses the heading budget and the title gets the extra line.
When a folder is present,
each title line starts beside the folder column.

```kotlin
// TransportDeck.kt, title
lines = titleLineBudget(LocalDensity.current.fontScale),
alignment = if (folder.isNotEmpty()) Alignment.CenterStart else Alignment.Center,
textAlign = if (folder.isNotEmpty()) TextAlign.Start else TextAlign.Center,
```

In `TransportDeck.kt:969-984` the text itself reserves the unused lines.
Centering its box puts the blank line under a short folder and leaves the word above the slash.

```kotlin
// TransportDeck.kt, deckHeadingPart
maxLines = lines,
minLines = lines,
overflow = TextOverflow.Ellipsis,
```

## Verification on the phone (2026-12-17T02:40:01-05:00)

Codex read the focused player window,
package version and settings over USB and measured the settled screen.
To reproduce,
open a folder with a short name and select a track with a long mixed Japanese and Latin title.
Use Android API 37 in portrait at 1080 by 2400,
356 dpi and font scale 1.5.
With the track paused,
compare the folder and separator to the centered queue count.

```sh
# From the repository root, with the player visible on the USB phone
adb -d shell settings get system font_scale
adb -d shell dumpsys package dev.monochromatic.musicplayer | rg 'versionName|versionCode'
adb -d exec-out screencap -p > "$HOME/temp/agent/player-screen.png"
```

In version code 116 the folder ink occupied y [1532, 1570) and the slash y [1571,
1610),
a 39.5 px difference in their centers at a grayscale threshold of 100.
The title occupied x [238, 1020) and y [1490,
1700).
The subtitle spanned x [350,
731),
centered within one pixel of the 540 px axis.
The screen capture stays private.

## Reproduction and change on the emulator (2026-12-17T10:40:47-05:00)

The owner said "Do it,
release."
Codex repeated the interaction in the public 0.1.17 app on a 1080 by 2424 cover display at 356 dpi.
Use a short folder called Music and alternate a short title with a long mixed Japanese and Latin title.
Also try a folder long enough to wrap.
Compare each pair at the same system text scale.
The visible folder,
slash and title have separate centers.

In `2980760c8a3` and `71a27d5e544`,
`TransportDeck.kt:878` to `897` switches to `titleSmall` at 150%,
gives the folder and title a common two-line limit and reserves the measured height on the row.
Reserving the nominal line height alone moved the subtitle by 25 px in the Compose test.
`rememberTextMeasurer()` measures the paragraph using the same style as the text.
The two independent 48 dp reveal targets remain.

In the dark emulator captures Codex measured the midpoint of the first and last rows
with green above 146 in each of the visible folder,
slash and title regions.
At 150% the folder and slash centers were 40 px apart in 0.1.17 and 1 px apart after the change.
At 200% they went from 49.5 px to 2 px.
The 130% comparison remained 2 px apart.
At all three scales the subtitle and slider kept their vertical positions across track changes.
The [Shuffle label check](music-player-android-shuffle-cjk-alignment.md) covers different text in the same deck.
These checks used a debug build beside the public APK.

## Verification after publication (2026-12-17T16:17:05-05:00)

Codex repeated the checks on the [published 0.1.18 APK][published].
The 150% and 200% measurements matched the corrected build.
The UI code and resources in both public 0.1.19 APKs matched the tested APK byte for byte.
The owner said "I can confirm #7020 works."
Codex [closed issue 7020][closed] as completed.
The confirmation did not specify a build number.

[published]: ../runbook/release-the-music-player.md#published-music-player-0118-2026-12-17t121341-0500
[closed]: https://github.com/Aquaticats/Monochromatic/issues/7020#issuecomment-7821243804

## What does not work

Centering the existing row leaves the reserved empty lines in place.
The outer edge check for issue 6942 does not measure the vertical centers of the glyphs.
The owner confirmed that issue is resolved.
No workaround was applied to the phone.

## Upstream filing decision

The player chooses the alignment and line counts.
There is no upstream defect to attribute,
fix or check for supported use.
Contribution policy,
likelihood of acceptance and a prototype for an upstream change do not apply.
Nothing to file.

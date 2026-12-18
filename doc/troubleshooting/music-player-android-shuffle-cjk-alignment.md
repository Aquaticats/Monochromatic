# Android shows the folder lower than Shuffle

## Symptom and reproduction (2026-12-17T10:36:18-05:00)

The owner reported "The CJK characters sit higher or lower than “Shuffle”."
Codex reproduced this with a synthetic track in a folder called 花譜.
On the cover display of the Android emulator at 356 dpi,
select the folder,
wait for the deck to settle and switch between In order and Shuffle 花譜.
Compare the centers of the visible glyphs in both states,
excluding the check.
The desktop control was outside the report.

## Cause

In the 0.1.17 Android app,
`TransportDeck.kt` in `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer`
draws the verb and name separately.
That lets the name use a middle ellipsis without losing the verb.
`ModeLabelRow` centered the two boxes with `verticalAlignment = Alignment.CenterVertically`.
The fallback font has different vertical metrics.
The failing `DeckHeadingWiringTest` measured the first baselines at 649 and 652 px at 130%.

## Verification

Codex changed `TransportDeck.kt` in `71a27d5e544`.
The row passes its scope to the label and its two text runs use `Modifier.alignByBaseline()`
at lines 1333 and 1347.
The check keeps its own vertical centering.
The folder still uses its reserved width and its middle ellipsis.
The Compose test reads actual text layout results for the placed controls.

Codex compared the public 0.1.17 APK with a side-by-side debug build at matching settings.
For each word use the first and last rows with a green component above 146 in the dark deck.
Separate the runs at the gap between them,
excluding the check and borders.
At 130%,
150% and 200%,
both selected and unselected,
the letter centers differed by 4 to 5 px.
They now differ by 0 to 0.5 px.
This measures 花譜 on this device.
Other fonts have different shapes.
This record cites no owner acceptance of the new build.

## Keep the deck steady across folders (2026-12-17T10:59:37-05:00)

Claude Sonnet's release review identified a possible height change with the shared baseline.
Codex verified it on the emulator,
with 200% text and the same track paused.
Browsing from Music to 花譜 and back put the deck top at 275,
270 and 275 px
inside a crop starting at y 1210.
The title,
queue count,
slider and buttons all moved by 5 px.
The Robolectric test passed before this correction,
so it cannot prove the fix on this device.

Codex changed the label slot in `4af363a7f8b`.
`TransportDeck.kt:1337` uses the larger of the measured verb height and the check's height,
then centers the baseline-aligned content with `wrapContentHeight(unbounded = true)`.
The visible lines use the button's padding without changing its measured height.
The emulator now shows the deck top at 275 px in all cases and the slider at rows 572 to 669.
The word centers still agree within half a pixel across the original scales and check states.
This record cites no owner acceptance.

## Scope

The player chose the alignment.
An upstream issue and a workaround for the Android framework are unnecessary.

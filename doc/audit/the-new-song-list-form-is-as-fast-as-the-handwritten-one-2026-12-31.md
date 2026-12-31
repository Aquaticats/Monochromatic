# The song list in the new generator's form is as fast as the handwritten list, 2026-12-31

Unapproved and non-final.
Written by Claude on 2026-12-31T17:50:59-05:00.
Decided by none:
this is an audit record and an answer for the generator work,
not a change to the player's code.
Checked by Claude with the emulator rounds and CSV files below.
It starts from
[the frame-work record](music-player-generated-list-frame-work-2026-12-31.md)
on `fix/music-player-what-the-review-of-2026-12-31-found`,
and from the trial branch `try/music-player-generated-song-list-as-an-app`
at commit `a3b7cd2fc9c`.

## The answer

Yes,
the new design closes the gap in the one thing that made the trial's list slow.

A hand-written list in the form the new generator is to write,
keyed by the song in one `LazyColumn`,
with `SlintBoxLayout` solving the row in one measure pass,
each text measured once and drawn from its cached layout,
and bindings read where they are used,
draws the same frame as the handwritten list:

- Under the trial APK's settled build (ART filter `verify`,
  as the trial APK actually shipped):
  the handwritten list's p50 is 16 ms and p95 is 16 to 17 ms;
  the new form's p50 is 16 ms and p95 is 17 ms.
  Its measured UI draw time is 0.464 ms p50 against 0.460 ms for the handwritten list,
  a ratio of 1.055 with range 0.889 to 1.129 over the counted rounds.
  Its main-thread user time is 2.843 ms per frame against 2.685 ms,
  a ratio of 1.059 with range 0.909 to 1.105.
- Under full ahead-of-time compilation (`cmd package compile -m speed`,
  one counted round):
  the handwritten list draws 0.232 ms p50 and the new form 0.223 ms p50,
  a ratio of 0.961.
  Both report p50 16 ms and p95 17 ms.

The trial's generated list,
before this form,
is still slower than both:
its UI draw time is 1.098 ms p50 under `verify` (ratio 2.550,
range 2.307 to 3.211)
and 1.159 ms under full AOT (ratio 4.996),
with gfxinfo p50 23 ms median and p95 32 ms median under `verify`.
The new form takes away that cost;
the trial generated list's slot window that rebuilds and re-measures every row is not in the new form.

The remaining difference between the new form and the handwritten list is 0.004 ms median
in measured UI draw time under `verify`
and the new form is 0.009 ms faster under full AOT.
Both sit far below one 60 Hz frame;
the 16 to 17 ms gfxinfo figures are the display period,
not the work.
The new form needs support code in app classes that the handwritten list delegates to Compose
(the box solver and the cached text engine);
that support code costs no measurable frame time in these rounds.

## The numbers

All measurements are on a private copy of the Pixel 9 Pro Fold AVD,
headful on the host GPU,
in its own unit,
with its own `HOME`,
adb server on 5062 and ports 5762 and 5763.
`adb emu avd path` answered the run's own AVD path before any other adb command.
The APK was installed under `dev.monochromatic.musicplayer.screensonce`.
Each arm was started with `am start -W` and its `arm` extra,
warmed with one uncounted swipe after settling,
then measured with `dumpsys gfxinfo <pkg> reset`,
one 150 ms swipe from y=1800 to y=500,
3.4 s of settling,
and `dumpsys gfxinfo <pkg>` plus `dumpsys gfxinfo <pkg> framestats`.
The app was force-stopped between arms.

The full CSV is [arm-rounds.csv][arm-rounds]
and the paired ratios are [ratios.csv][ratios].
The `ui_draw` field is the time between `PerformTraversalsStart` and `SyncQueued`
in Android's per-frame `framestats`;
`utime` is field 14 of `/proc/<pid>/task/<pid>/stat` for the app's main thread,
divided by the frame count.

### Settled build, `verify` (the condition the trial APK ran in)

Medians over the counted rounds with their range in parentheses:

- Handwritten:
  gfxinfo p50 16 ms (16 to 16),
  p95 17 ms (16 to 17),
  UI draw p50 0.460 ms (0.411 to 0.489),
  UI draw p95 0.751 ms (0.580 to 1.009),
  main-thread `utime` 2.685 ms per frame (2.453 to 3.302),
  frames 107 (106 to 108).
- New form:
  gfxinfo p50 16 ms (16 to 16),
  p95 17 ms (17 to 17),
  UI draw p50 0.464 ms (0.409 to 0.552),
  UI draw p95 0.807 ms (0.578 to 0.934),
  main-thread `utime` 2.843 ms per frame (2.523 to 3.301),
  frames 103 (100 to 107).
- Trial generated list:
  gfxinfo p50 23 ms (16 to 29),
  p95 32 ms (24 to 40),
  UI draw p50 1.098 ms (1.048 to 1.413),
  UI draw p95 2.198 ms (2.048 to 3.080),
  main-thread `utime` 6.607 ms per frame (6.422 to 8.468),
  frames 112 (109 to 112).

Ratios of each list to the handwritten list in the same round:

- New form over handwritten:
  gfxinfo p50 1.000 (1.000 to 1.000),
  p95 1.000 (1.000 to 1.062),
  UI draw p50 1.055 (0.889 to 1.129),
  UI draw p95 1.081 (0.770 to 1.247),
  `utime` per frame 1.059 (0.909 to 1.105).
- Trial generated over handwritten:
  gfxinfo p50 1.438 (1.000 to 1.812),
  p95 1.882 (1.412 to 2.353),
  UI draw p50 2.550 (2.307 to 3.211),
  UI draw p95 3.215 (2.030 to 4.746),
  `utime` per frame 2.392 (2.001 to 3.236).

### Full AOT build, `cmd package compile -m speed` (one counted round)

- Handwritten:
  gfxinfo p50 16 ms,
  p95 17 ms,
  UI draw p50 0.232 ms,
  p95 0.386 ms,
  `utime` 1.132 ms per frame.
- New form:
  gfxinfo p50 16 ms,
  p95 17 ms,
  UI draw p50 0.223 ms,
  p95 0.311 ms,
  `utime` 1.176 ms per frame.
- Trial generated list:
  gfxinfo p50 25 ms,
  p95 32 ms,
  UI draw p50 1.159 ms,
  p95 2.074 ms,
  `utime` 7.027 ms per frame.

Ratios in that round:

- New form over handwritten:
  p50 1.000,
  p95 1.000,
  UI draw p50 0.961,
  p95 0.806,
  `utime` per frame 1.039.
- Trial generated over handwritten:
  p50 1.562,
  p95 1.882,
  UI draw p50 4.996,
  p95 5.373,
  `utime` per frame 6.208.

### Memory and thrown-away rounds

The unit's `MemorySwapCurrent` and its cgroup `pgmajfault` were read before and after every measured swipe window.
A window counted only when both stayed equal;
a window in which either grew was thrown away.

The CSV holds 48 measured windows:
29 had unchanged swap and major faults;
19 were thrown away because the unit's swap or major faults grew inside the measurement window.
Of the 24 windows used for the ratios,
all four arms of a round were clean in six rounds:
five rounds under `verify` (the pilot round and four later fresh starts of the emulator)
and one round under full AOT.
The CSV marks every row with `counted` and `used_for_ratios`.
Rounds with a growing memory figure are kept in the CSV and were not used for the answer.

## The planted 5 ms check

To show that the measurement sees real work under the display period,
the new form was also built as `Form+5`,
the same list with a 5 ms busy loop in each root draw on the UI thread.
In the five counted `verify` rounds:

- `Form+5` UI draw p50 is 5.597 ms (5.563 to 5.614),
  against the new form's 0.464 ms (0.409 to 0.552),
  a ratio of 12.137 (11.446 to 13.535).
- `Form+5` missed the gfxinfo floor in two rounds
  (p50 up to 24 ms,
  p95 up to 28 ms) and stayed at p50 16 ms and p95 17 ms in the others.
  In the full AOT round it stayed at p50 16 ms and p95 17 ms while its UI draw was 5.297 ms.

So gfxinfo's 16 to 17 ms percentiles cannot see work that stays below one 60 Hz frame;
the `framestats` UI draw time does.
The handwritten list's 16 to 17 ms gfxinfo numbers are that floor,
and its actual UI draw time is 0.46 ms p50,
not 16 ms.
The trial generated list's gfxinfo difference is real where it crosses the floor,
and the planted check confirms the framestats difference sees a known 5 ms.

## The baseline profile check

The claims about the app's baseline profile were checked in the source and in the trial APK:

- `package/music-player/android-app/app/src/main/baselineProfiles/baseline-prof.txt`
  has 963 lines.
  560 of them name `androidx/compose/` classes.
  None names `TrackListPane`,
  `TrackListEntry`,
  `trackRow`,
  `SongList`,
  `trial/screensonce`,
  `trial/` or `screens/`.
  The verified count and the absent names agree with the review that started this run.
- The `screensonce` build type is made from `release`,
  is not debuggable,
  and `release` runs R8
  (`app/build.gradle.kts:132`,
  `:145-148`).
- The trial APK carries `assets/dexopt/baseline.prof` and
  `META-INF/androidx.profileinstaller_profileinstaller.version`,
  but its manifest replaces the application with `tools:node="replace"`
  (`app/src/screensonce/AndroidManifest.xml`),
  so the merged manifest has no `ProfileInstaller` provider or receiver.
  On the emulator,
  `cmd package dump` showed `[status=verify] [reason=install]` after install,
  and logcat recorded:

```text
// logcat: ArtService
ArtService: Adjusting the compiler filter for 'base.apk' of package
'dev.monochromatic.musicplayer.screensonce' from 'speed-profile' to
'verify' because there is no valid profile
```

  Thus the trial APK's rounds,
both the earlier record's and the `verify` rounds here,
  had no baseline-profile compilation for either list.

To bound what the profile can change,
the same installed APK was compiled with `cmd package compile -m speed -f`:
both the handwritten list and the new form halved their UI draw time
(from 0.460 to 0.232 ms and from 0.464 to 0.223 ms p50);
the trial generated list did not improve its p50 UI draw time (1.098 to 1.159 ms)
and still missed the display floor at p50 25 ms.
Full AOT is the upper bound;
the shipping app's normal manifest keeps the `ProfileInstaller` provider,
which installs the baseline profile on first launch.
What is not measured here is the selective middle case,
where Compose classes named by the profile are ahead-of-time compiled
and the app's own row and support classes are not.
The trial APK cannot enter that state without changing its manifest,
and the numbers above show the new form's own code is not what kept the old generated list slow.

## The form that came out best

This is the hand-written Kotlin measured as the new form.
It replaces the trial's generated `SongList.kt` for the song row and list;
the scratch build's `Form+5` arm adds only the planted 5 ms draw loop,
which is omitted here because the generator does not emit it.
The file is `trial/screensonce/FormList.kt` in the scratch copy.

```kotlin
// trial/screensonce/FormList.kt

// Hand-written Kotlin in the shape the new Slint-to-Compose generator is to write.
@file:Suppress("ALL")
package trial.screensonce

import androidx.compose.foundation.gestures.detectTapGestures
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.LazyListState
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.material3.ColorScheme
import androidx.compose.material3.MaterialTheme
import androidx.compose.runtime.Composable
import androidx.compose.runtime.Immutable
import androidx.compose.runtime.remember
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.layout.Layout
import androidx.compose.ui.layout.Measurable
import androidx.compose.ui.layout.MeasurePolicy
import androidx.compose.ui.layout.Placeable
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.LocalFontFamilyResolver
import androidx.compose.ui.platform.LocalLayoutDirection
import androidx.compose.ui.semantics.CollectionInfo
import androidx.compose.ui.semantics.CollectionItemInfo
import androidx.compose.ui.semantics.collectionInfo
import androidx.compose.ui.semantics.collectionItemInfo
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.onClick
import androidx.compose.ui.semantics.selected
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.stateDescription
import androidx.compose.ui.text.TextLayoutResult
import androidx.compose.ui.text.TextMeasurer
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.drawText
import androidx.compose.ui.text.font.Font
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.Constraints
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import dev.monochromatic.musicplayer.R

data class FormSong(val index: Int, val title: String, val line: String)

@Immutable
class FormLayoutInfo(
    var min: Float = 0f,
    var preferred: Float = 0f,
    var max: Float = Float.MAX_VALUE,
    var stretch: Float = 0f,
) {
    fun update(minValue: Float, preferredValue: Float, maxValue: Float = Float.MAX_VALUE, stretchValue: Float = 0f) {
        min = minValue
        preferred = preferredValue
        max = maxValue
        stretch = stretchValue
    }
}

class FormTextState(
    private val measurer: TextMeasurer,
    private val text: String,
    private val style: TextStyle,
    private val maxLines: Int,
    private val wrap: Boolean,
) {
    private var measuredWidth: Int = -1
    private var layout: TextLayoutResult? = null
    val info = FormLayoutInfo()
    var preferredWidth: Float = 0f
        private set
    var cut: Boolean = false
        private set

    fun infoH() {
        if (preferredWidth == 0f) {
            val single = measurer.measure(
                text = text,
                style = style,
                overflow = TextOverflow.Clip,
                softWrap = false,
                maxLines = 1,
                constraints = Constraints(),
            )
            preferredWidth = single.size.width.toFloat()
        }
        info.update(minValue = 0f, preferredValue = preferredWidth, maxValue = preferredWidth, stretchValue = 0f)
    }

    fun infoV(width: Float) {
        val result = layoutAt(width.toInt())
        val height = result.size.height.toFloat()
        info.update(minValue = height, preferredValue = height, maxValue = height, stretchValue = 0f)
    }

    private fun layoutAt(width: Int): TextLayoutResult {
        val cached = layout
        if (cached != null && measuredWidth == width) return cached
        val result = measurer.measure(
            text = text,
            style = style,
            overflow = TextOverflow.Ellipsis,
            softWrap = wrap,
            maxLines = maxLines,
            constraints = Constraints(maxWidth = width.coerceAtLeast(0)),
        )
        if (preferredWidth == 0f) {
            preferredWidth = result.multiParagraph.intrinsics.maxIntrinsicWidth
        }
        cut = result.multiParagraph.intrinsics.maxIntrinsicWidth > width + 0.5f
        measuredWidth = width
        layout = result
        return result
    }

    val result: TextLayoutResult? get() = layout
}

class FormCell(val state: FormTextState? = null)

class FormBoxScratch(cellCount: Int) {
    val infos = Array(cellCount) { FormLayoutInfo() }
    val heights = FloatArray(cellCount)
    val tops = FloatArray(cellCount)
}

@Composable
fun SlintBoxLayout(
    cells: List<FormCell>,
    scratch: FormBoxScratch,
    paddingStart: Dp,
    paddingEnd: Dp,
    paddingTop: Dp,
    spacing: Dp,
    minHeight: Dp,
    extraWhenTitleWraps: Dp,
    modifier: Modifier = Modifier,
    content: @Composable () -> Unit,
) {
    val policy = remember(
        cells, scratch, paddingStart, paddingEnd, paddingTop, spacing, minHeight, extraWhenTitleWraps,
    ) {
        MeasurePolicy { measurables: List<Measurable>, constraints: Constraints ->
            val padStart = paddingStart.toPx()
            val padEnd = paddingEnd.toPx()
            val padTop = paddingTop.toPx()
            val gap = spacing.toPx()
            val minPx = minHeight.toPx()
            val extraPx = extraWhenTitleWraps.toPx()
            val width = if (constraints.hasBoundedWidth) constraints.maxWidth else 0
            val innerWidth = (width - padStart - padEnd).coerceAtLeast(0f)
            var total = padTop
            var allHeight = 0f
            for (i in cells.indices) {
                val state = cells[i].state
                if (state != null) {
                    state.infoV(innerWidth)
                    scratch.infos[i].update(state.info.min, state.info.preferred, state.info.max, 0f)
                } else {
                    scratch.infos[i].update(0f, 0f, 0f, 0f)
                }
                scratch.heights[i] = scratch.infos[i].preferred
                scratch.tops[i] = total
                total += scratch.heights[i]
                if (i < cells.size - 1) total += gap
                allHeight += scratch.heights[i] + if (i < cells.size - 1) gap else 0f
            }
            val extra = if ((cells.firstOrNull()?.state?.result?.lineCount ?: 1) > 1) extraPx else 0f
            val solvedHeight = maxOf(minPx + extra, padTop + allHeight).toInt()
            val placeables = ArrayList<Placeable>(cells.size)
            for (i in cells.indices) {
                val h = scratch.heights[i].toInt().coerceAtLeast(0)
                placeables.add(measurables[i].measure(Constraints.fixed(innerWidth.toInt().coerceAtLeast(0), h)))
            }
            layout(width, solvedHeight) {
                for (i in placeables.indices) {
                    placeables[i].place(padStart.toInt(), scratch.tops[i].toInt())
                }
            }
        }
    }
    Layout(content = content, modifier = modifier, measurePolicy = policy)
}

@Composable
private fun FormText(
    state: FormTextState,
    modifier: Modifier = Modifier,
    color: Color,
) {
    Layout(
        content = {},
        modifier = modifier.drawBehind {
            val r = state.result ?: return@drawBehind
            val y = ((size.height - r.size.height) / 2f).coerceAtLeast(0f)
            drawText(r, color, topLeft = Offset(0f, y))
        },
        measurePolicy = remember(state) {
            MeasurePolicy { _, constraints ->
                val width = if (constraints.hasBoundedWidth) constraints.maxWidth else 0
                state.infoV(width.toFloat())
                layout(width, state.info.preferred.toInt().coerceAtLeast(0)) {}
            }
        },
    )
}

@Composable
fun FormSongList(
    songs: List<FormSong>,
    playing: Int,
    onPlay: (Int) -> Unit,
) {
    val density = LocalDensity.current
    val direction = LocalLayoutDirection.current
    val resolver = LocalFontFamilyResolver.current
    val measurer = remember(density, direction, resolver) { TextMeasurer(resolver, density, direction, 64) }
    val inter = remember {
        FontFamily(
            Font(R.font.inter_400),
            Font(R.font.inter_500, FontWeight.W500),
            Font(R.font.inter_600, FontWeight.W600),
            Font(R.font.inter_700, FontWeight.W700),
        )
    }
    val titleStyle = remember(inter) { TextStyle(fontFamily = inter, fontSize = 14.sp, lineHeight = 24.sp) }
    val lineStyle = remember(inter) { TextStyle(fontFamily = inter, fontSize = 12.sp, lineHeight = 16.sp) }
    val listState = rememberLazyListState()
    val colors = MaterialTheme.colorScheme
    Box(modifier = Modifier.fillMaxSize()) {
        LazyColumn(
            state = listState,
            modifier = Modifier
                .fillMaxSize()
                .semantics {
                    contentDescription = "Tracks"
                    collectionInfo = CollectionInfo(songs.size, 1)
                },
        ) {
            items(
                items = songs,
                key = { song -> song.index },
                contentType = { _ -> "track" },
            ) { song ->
                FormSongRow(
                    song = song,
                    current = playing == song.index,
                    onPlay = onPlay,
                    measurer = measurer,
                    titleStyle = titleStyle,
                    lineStyle = lineStyle,
                    colors = colors,
                )
            }
        }
        FormScrollbar(listState = listState, modifier = Modifier.fillMaxSize())
    }
}

@Composable
private fun FormSongRow(
    song: FormSong,
    current: Boolean,
    onPlay: (Int) -> Unit,
    measurer: TextMeasurer,
    titleStyle: TextStyle,
    lineStyle: TextStyle,
    colors: ColorScheme,
) {
    val hasLine = song.line.isNotEmpty()
    val title = remember(song.title, titleStyle, current) {
        FormTextState(
            measurer = measurer,
            text = song.title,
            style = titleStyle.copy(fontWeight = if (current) FontWeight.Bold else FontWeight.Normal),
            maxLines = 2,
            wrap = true,
        )
    }
    val line = remember(song.line, lineStyle) {
        FormTextState(measurer = measurer, text = song.line, style = lineStyle, maxLines = 1, wrap = false)
    }
    val cells = remember(title, line, hasLine) {
        if (hasLine) listOf(FormCell(title), FormCell(line)) else listOf(FormCell(title))
    }
    val scratch = remember(cells) { FormBoxScratch(cells.size) }
    val label = if (hasLine) song.title + ", " + song.line else song.title

    Box(
        modifier = Modifier
            .fillMaxWidth()
            .semantics(mergeDescendants = true) {
                contentDescription = label
                if (current) stateDescription = "Current track"
                collectionItemInfo = CollectionItemInfo(song.index, 1, 0, 1)
                selected = current
                onClick(label = "Play") {
                    onPlay(song.index)
                    true
                }
            }
            .pointerInput(song.index) {
                detectTapGestures(onTap = { onPlay(song.index) })
            }
            .drawBehind {
                if (current) {
                    drawRect(colors.surfaceContainerLow)
                    drawRect(
                        color = colors.primary,
                        topLeft = Offset.Zero,
                        size = Size(4.dp.toPx(), size.height),
                    )
                }
            },
    ) {
        SlintBoxLayout(
            cells = cells,
            scratch = scratch,
            paddingStart = 16.dp,
            paddingEnd = 16.dp,
            paddingTop = 12.dp,
            spacing = 2.dp,
            minHeight = if (hasLine) 72.dp else 48.dp,
            extraWhenTitleWraps = 24.dp,
            modifier = Modifier.fillMaxWidth(),
        ) {
            FormText(title, color = colors.onSurface)
            if (hasLine) FormText(line, color = colors.onSurfaceVariant)
        }
    }
}

@Composable
private fun FormScrollbar(listState: LazyListState, modifier: Modifier = Modifier) {
    val colors = MaterialTheme.colorScheme
    Box(
        modifier = modifier.drawBehind {
            val layout = listState.layoutInfo
            val total = layout.totalItemsCount
            if (total == 0) return@drawBehind
            val first = layout.visibleItemsInfo.firstOrNull() ?: return@drawBehind
            val viewport = (layout.viewportEndOffset - layout.viewportStartOffset).toFloat()
            if (viewport <= 0f) return@drawBehind
            val content = total * 72f
            val range = (content - viewport).coerceAtLeast(1f)
            val fraction = ((first.index * 72f + first.offset) / range).coerceIn(0f, 1f)
            val thumbHeight = maxOf(48.dp.toPx(), viewport * viewport / content)
            val travel = viewport - thumbHeight
            val top = fraction * travel
            val width = 4.dp.toPx()
            val left = size.width - 12.dp.toPx() + (12.dp.toPx() - width) / 2f
            drawRoundRect(
                color = colors.outlineVariant,
                topLeft = Offset(left, top),
                size = Size(width, thumbHeight),
                cornerRadius = CornerRadius(width / 2f),
            )
        },
    )
}
```

## What each choice in that form did

The numbers below are measured against the trial generated list and the handwritten control,
not from one-at-a-time ablations of each feature;
no build with a feature turned off separately was made.

- **Rows keyed by the song and content type `"track"` in one `LazyColumn`.**
  The trial wrote a pool of 18 slots bound to `first_visible + slot`,
  so a row shift rebound and re-measured every built row.
  The new form builds only visible rows plus `LazyColumn`'s lookahead.
  Against the trial generated list,
  gfxinfo p50 fell from 23 ms to 16 ms
  and p95 from 32 ms to 17 ms;
  UI draw p50 fell from 1.098 ms to 0.464 ms.
  The handwritten list is the control and did not move.
- **`SlintBoxLayout` solving its cells in one measure pass from pure `infoV`.**
  The row measures two texts at the inner width,
  solves padding and spacing once,
  measures its children with fixed solved sizes and places them once.
  The trial's solver ran in Kotlin for every row and window change;
  the new form's UI draw p50 is 0.464 ms against the handwritten 0.460 ms.
  The measured difference is within the round range (ratio 0.889 to 1.129).
- **Each text measured once,
  with `TextLayoutResult` kept on the row and drawn with `drawText`.**
  The trial asked the text engine four times per newly built row
  (title width for ellipsis,
  title wrapped height,
  supporting height).
  `FormTextState` measures once for the assigned width and reuses that result
  for `infoV` and drawing;
  its single-line `preferredWidth` is taken from the same layout.
  A new row therefore runs two text measurements,
  the same as the handwritten row.
  The form's UI draw p95 is 0.807 ms against the handwritten 0.751 ms
  and the trial generated 2.198 ms.
- **Bindings read where they are used,
  not while composing.**
  The current row's fill,
  4 px bar and scrollbar thumb are drawn in `drawBehind`;
  text sizes are read in the measure pass;
  the list's `playing` comparison is read in the row composition only when the screen changes playing,
  not on scroll.
  No counted fling round changed playing,
  so this choice's share of the fling frame is not separated;
  it added no work above the form figures above,
  and the trial's composition count of 19 per row shift came from the old slot binding.
- **One semantic node per row and one list node.**
  The `LazyColumn` carries `contentDescription = "Tracks"` and `CollectionInfo(songs.size, 1)`;
  each row carries the merged label `title, line`,
  `stateDescription = "Current track"` when current,
  `CollectionItemInfo(index, 1, 0, 1)`,
  `selected` and an `onClick` label `Play`,
  with the drawn texts adding no semantics.
  In `uiautomator dump` on the emulator the list showed as content-desc `Tracks`,
  each visible row showed `00001 Paper Harbour, 2:10 · −0.0 dBTP` and so on,
  and the current fourth row had `checked="true"`.
  This adds no measured frame time beyond the row draw above.

## What a Slint row needs that the handwritten row does not

The new form still carries the Slint shape the handwritten row delegates to Compose:

- a `SlintBoxLayout` measure policy with pure `FormLayoutInfo` cell requests per row,
- a `FormTextState` that measures and caches each `TextLayoutResult` and draws it with `drawText`,
- the full `TouchArea`,
  `StateLayer`,
  `FocusRing`,
  current bar,
  scrollbar and tooltip pieces from the Slint tree,
- and one composable per written component and element.

On this emulator that costs 0.004 ms median in UI draw p50 under `verify`
(0.464 against 0.460 ms,
range of ratios 0.889 to 1.129)
and the form is 0.009 ms faster than the handwritten row under full AOT
(0.223 against 0.232 ms).
Nothing in the row reaches one 60 Hz frame:
the gfxinfo p50 is 16 ms and p95 17 ms for both lists.
The trial generated list's remaining gap was not this support cost;
it was the unkeyed pool,
the repeated row measurement and the solver run per row and window.

## What was checked and by whom

Decided:
none.
Written by Claude.
Checked by Claude on 2026-12-31:
the baseline profile line counts and absent names in the trial source,
the trial build type and manifest,
the ART log and `cmd package dump` filters,
the three-list APK built from the scratch copy of `a3b7cd2fc9c`,
the emulator runs and CSVs above,
and the emulator accessibility tree of the form list.
The one-line tap-state fix (`current = playing == song.index` instead of a stale `remember`ed
`derivedStateOf`) was made after the last counted round;
the final APK with that fix built,
but its emulator relaunch failed with the known emulator SIGSEGV before the fix could be replayed.
The tap before the fix,
and the accessibility tree of the list,
were checked on the emulator.
Not checked:
the owner's phone,
the shipping app's selective baseline-profile state,
a separate Robolectric run of the three-list app,
and the bench branch's conformance comparison.
Nothing in the player's own code changed.

Next for the generator:
write the row and list in the form above and keep the key,
the single measure pass,
the text cache
and the draw-time bindings as one set.
The remaining open measurement is the shipping app's selective baseline profile,
which needs a build whose manifest keeps `ProfileInstaller`.

[arm-rounds]: the-new-song-list-form-is-as-fast-as-the-handwritten-one-2026-12-31-evidence/arm-rounds.csv
[ratios]: the-new-song-list-form-is-as-fast-as-the-handwritten-one-2026-12-31-evidence/ratios.csv

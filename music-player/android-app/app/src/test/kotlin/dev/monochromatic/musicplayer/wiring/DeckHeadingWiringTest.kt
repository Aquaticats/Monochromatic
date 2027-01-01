// Reproduce issue 7020 by reading the folder, slash and track ink in a real Compose deck.
package dev.monochromatic.musicplayer.wiring

import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.material3.LocalContentColor
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Typography
import androidx.compose.material3.darkColorScheme
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.mutableStateOf
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.toPixelMap
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.semantics.SemanticsActions
import androidx.compose.ui.semantics.getOrNull
import androidx.compose.ui.test.assertHeightIsAtLeast
import androidx.compose.ui.test.assertWidthIsAtLeast
import androidx.compose.ui.test.captureToImage
import androidx.compose.ui.test.hasContentDescription
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.onAllNodesWithTag
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.compose.ui.text.TextLayoutResult
import androidx.compose.ui.unit.Density
import androidx.compose.ui.unit.dp
import dev.monochromatic.musicplayer.SHUFFLE_PREFIX
import dev.monochromatic.musicplayer.TransportDeckActions
import dev.monochromatic.musicplayer.TransportDeckModel
import dev.monochromatic.musicplayer.queue.PlaybackMode
import dev.monochromatic.musicplayer.transportDeck
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

/** Rounded-up width of a 1080 px screen at the reporting Pixel's 356 dpi. */
private const val PHONE = "w486dp-h1080dp-356dpi"

/** Short, single-line name in the report. */
private const val FOLDER = "Music"

/** A short title that previously had two empty lines beneath the visible letters. */
private const val SHORT = "01 Snow"

/** A mixed-script name that still needs an ellipsis at two lines. */
private const val LONG = "02 Through the Night 【春の光】 Galaxy Ensemble 光あふれる空の下で " +
    "(Festival performance with the Astral Orchestra)"

/** Distinct text underneath the heading makes the layout observable across track changes. */
private const val COUNT = "2 of 8"

/** A folder drawn with the platform CJK fallback font. */
private const val CJK = "花譜"

/** The system text scale from the report and the scales on either side. */
private val SCALES = listOf(1.3f, 1.5f, 2f)

/** Android minimum size of each separate button. */
private val TARGET = 48.dp

/** Renders the actual deck with the two independent reveal actions enabled. */
@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(qualifiers = PHONE)
class DeckHeadingWiringTest {
    /** The test uses the Android font engine and native drawing. */
    @get:Rule
    val compose = createComposeRule()

    /** Mutable input so selecting a track does not replace the whole composition. */
    private val track = mutableStateOf(FOLDER to SHORT)

    /** The player's configuration follows Android's text setting. */
    private val scale = mutableStateOf(SCALES.first())

    /** The current folder changes independently while the selected track stays put. */
    private val browsing = mutableStateOf(CJK)

    /** Selecting Shuffle changes the check slot but must preserve the common text baseline. */
    private val mode = mutableStateOf(PlaybackMode.IN_ORDER)

    /** Reveal actions, recorded separately to distinguish folder and track clicks. */
    private val clicks = mutableListOf<String>()

    /** Color only the relevant text, so the ink test ignores the background and button hit areas. */
    private fun show() {
        compose.setContent {
            MaterialTheme(colorScheme = darkColorScheme(onSurfaceVariant = Color.Magenta, onSurface = Color.Magenta)) {
                CompositionLocalProvider(
                    LocalDensity provides Density(LocalDensity.current.density, scale.value),
                    LocalContentColor provides Color.Magenta,
                ) {
                    transportDeck(
                        model = TransportDeckModel(
                            title = track.value.second,
                            folderLabel = track.value.first,
                            subtitle = COUNT,
                            positionSec = 0.0,
                            durationSec = 80.0,
                            playing = false,
                            mode = mode.value,
                            shuffleFolderLabel = browsing.value,
                        ),
                        actions = TransportDeckActions(
                            onSeek = {},
                            onPrevious = {},
                            onTogglePlay = {},
                            onNext = {},
                            onSelectMode = {},
                            onRevealFolder = { clicks.add("folder") },
                            onRevealPlaying = { clicks.add("track") },
                        ),
                        modifier = Modifier.fillMaxWidth(),
                    )
                }
            }
        }
    }

    /** A contributing pixel has more magenta than green, as in PhoneBarsWiringTest. */
    private fun inkCenterY(text: String): Float {
        val node = if (text == "/") compose.onNodeWithTag("deck-heading-Separator", useUnmergedTree = true)
            else compose.onNodeWithText(text)
        val top = node.fetchSemanticsNode().boundsInRoot.top
        val pixels = node.captureToImage().toPixelMap()
        val rows = (0 until pixels.height).filter { y ->
            (0 until pixels.width).any { x ->
                val color = pixels[x, y]
                minOf(color.red, color.blue) - color.green > 0.5f
            }
        }
        assertTrue("No visible text for $text", rows.isNotEmpty())
        return top + (rows.first() + rows.last()) / 2f
    }

    /** The visible runs have native layouts. The action exposes the original unabridged string. */
    private fun titleLines(): List<TextLayoutResult> =
        compose.onAllNodesWithTag("deck-heading-Title", useUnmergedTree = true).fetchSemanticsNodes().map { node ->
            val results = mutableListOf<TextLayoutResult>()
            val read = node.config.getOrNull(SemanticsActions.GetTextLayoutResult)?.action
            assertTrue("Missing visible title line", read?.invoke(results) == true)
            results.single()
        }

    /** The space for wrapping belongs to the row, never below a single line of text. */
    @Test
    fun visibleFolderAndTrackStayCenteredOnTheSeparator() {
        show()
        for (fontScale in SCALES) {
            scale.value = fontScale
            for ((folder, title) in listOf(FOLDER to SHORT, FOLDER to LONG, LONG to SHORT)) {
                track.value = folder to title
                compose.waitForIdle()
                val slash = inkCenterY("/")
                // Latin and Japanese glyphs differ in their natural ascenders and descenders.
                val tolerance = with(compose.density) { 4.dp.toPx() }
                assertEquals("folder ink at $fontScale", slash, inkCenterY(folder), tolerance)
                assertEquals("title ink at $fontScale", slash, inkCenterY(title), tolerance)
            }
        }
    }

    /** Compact, scaled typography and a common line limit keep the controls steady. */
    @Test
    fun aLongNameWrapsOnceAtEverySizeAndSwitchingTracksKeepsTheDeckSteady() {
        show()
        for (fontScale in SCALES) {
            scale.value = fontScale
            track.value = FOLDER to SHORT
            compose.waitForIdle()
            val before = compose.onNodeWithText(COUNT).fetchSemanticsNode().boundsInRoot.top
            val short = titleLines().single()
            assertEquals(1, short.lineCount)
            assertFalse(short.isLineEllipsized(0))
            track.value = FOLDER to LONG
            compose.waitForIdle()
            val long = titleLines()
            val large = fontScale >= 1.5f
            val style = if (large) Typography().titleSmall else Typography().titleMedium
            assertEquals("text role at $fontScale", style.fontSize, long.first().layoutInput.style.fontSize)
            assertEquals("visible lines at $fontScale", 2, long.size)
            val visible = long.joinToString("") { it.layoutInput.text.text }
            assertTrue("missing beginning at $fontScale: $visible", visible.startsWith("02"))
            assertTrue("missing ending at $fontScale: $visible", visible.endsWith(")"))
            assertTrue("middle cut at $fontScale: $visible", visible.contains("…"))
            assertTrue("unintended clipping", long.none { it.hasVisualOverflow })
            val after = compose.onNodeWithText(COUNT).fetchSemanticsNode().boundsInRoot.top
            assertEquals("subtitle moved at $fontScale", before, after, 1f)
        }
    }

    /** Clicks reveal different things, and a track without a directory has no slash or stray folder action. */
    @Test
    fun revealTargetsStayIndependentAndKeepTheFullNames() {
        show()
        for (fontScale in SCALES) {
            scale.value = fontScale
            track.value = FOLDER to LONG
            compose.waitForIdle()
            clicks.clear()
            for (name in listOf(FOLDER, LONG)) {
                compose.onNodeWithText(name).assertHeightIsAtLeast(TARGET).assertWidthIsAtLeast(TARGET).performClick()
            }
            assertEquals(listOf("folder", "track"), clicks)
            track.value = "" to SHORT
            compose.waitForIdle()
            compose.onNodeWithText("/").assertDoesNotExist()
            compose.onNodeWithText(FOLDER).assertDoesNotExist()
            compose.onNodeWithText(SHORT).assertHeightIsAtLeast(TARGET).performClick()
            assertEquals(listOf("folder", "track", "track"), clicks)
        }
    }

    /** Compare both edges so the test covers a top-anchored host as well as a bottom-anchored deck. */
    private fun verticalSpan(): Pair<Float, Float> {
        val first = compose.onNodeWithText(COUNT).fetchSemanticsNode().boundsInRoot
        val last = compose.onAllNodes(hasContentDescription("Shuffle all folders"), useUnmergedTree = true)
            .fetchSemanticsNodes().single { it.layoutInfo.isPlaced }.boundsInRoot
        return first.top to last.bottom
    }

    /** Browsing names with different scripts must not move the library's lower edge or the deck. */
    @Test
    fun browsingBetweenLatinAndJapaneseKeepsTheDeckStill() {
        show()
        for (fontScale in SCALES) {
            scale.value = fontScale
            for (selected in listOf(PlaybackMode.IN_ORDER, PlaybackMode.SHUFFLE_PAGE)) {
                mode.value = selected
                browsing.value = FOLDER
                compose.waitForIdle()
                val latin = verticalSpan()
                browsing.value = CJK
                compose.waitForIdle()
                val japanese = verticalSpan()
                assertEquals("deck moved at $fontScale in $selected", latin, japanese)
            }
        }
    }

    /** Read the actual line baseline of the visible part, ignoring unplaced sizing probes. */
    private fun baseline(text: String): Float {
        val node = compose.onAllNodes(hasText(text), useUnmergedTree = true)
            .fetchSemanticsNodes().single { it.layoutInfo.isPlaced }
        val results = mutableListOf<TextLayoutResult>()
        val read = node.config.getOrNull(SemanticsActions.GetTextLayoutResult)?.action
        assertTrue("Missing baseline for $text", read?.invoke(results) == true)
        return node.boundsInRoot.top + results.single().firstBaseline
    }

    /** Fallback glyphs can have different metrics even for identical font sizes. */
    @Test
    fun cjkFolderSharesTheShuffleBaselineWithAndWithoutACheck() {
        show()
        for (fontScale in SCALES) {
            scale.value = fontScale
            for (selected in listOf(PlaybackMode.IN_ORDER, PlaybackMode.SHUFFLE_PAGE)) {
                mode.value = selected
                compose.waitForIdle()
                assertEquals("baseline at $fontScale in $selected", baseline(SHUFFLE_PREFIX), baseline(CJK), 1f)
            }
        }
    }

    /** Read the actual magenta glyph mask in window pixels, excluding advances and blank bearings. */
    private fun visibleInk(role: String): List<androidx.compose.ui.unit.IntRect> {
        val tag = "deck-heading-$role"
        val matches = compose.onAllNodesWithTag(tag, useUnmergedTree = true)
        return matches.fetchSemanticsNodes().mapIndexed { index, node ->
            val origin = node.boundsInRoot
            val pixels = matches[index].captureToImage().toPixelMap()
            var left = pixels.width
            var right = -1
            var top = pixels.height
            var bottom = -1
            for (y in 0 until pixels.height) {
                for (x in 0 until pixels.width) {
                    val color = pixels[x, y]
                    if (minOf(color.red, color.blue) - color.green <= 0.5f) continue
                    left = minOf(left, x)
                    right = maxOf(right, x)
                    top = minOf(top, y)
                    bottom = maxOf(bottom, y)
                }
            }
            assertTrue("$role line $index must be painted", left <= right && top <= bottom)
            androidx.compose.ui.unit.IntRect(
                origin.left.toInt() + left, origin.top.toInt() + top,
                origin.left.toInt() + right + 1, origin.top.toInt() + bottom + 1,
            )
        }
    }

    /** A narrow folder must not donate its unused tap width to just one gap beside the slash. */
    @Test
    fun gapsMatchForShortAndMixedScriptNamesAtEverySize() {
        show()
        val samples = listOf(
            "Sun" to "08 星の降る街 (Over the Moon) Live at Orion Hall, 2026",
            "夜明けのランタン LANTERN ALBUM vol.3" to "05 Tide",
            "summerNightRecordings" to "09_midnightRadioSignal_liveMix_v3",
            "超銀河鉄道 (Cosmic Polaris Express)" to "Air-Chronicle (Star-Canvas) (月見ユメ (Yume Tsukimi) ver.)",
        )
        for (fontScale in listOf(1f, 1.5f, 2f)) {
            scale.value = fontScale
            for (sample in samples) {
                track.value = sample
                compose.waitForIdle()
                val folder = visibleInk("Folder")
                val title = visibleInk("Title")
                val slash = visibleInk("Separator").single()
                val before = slash.left - folder.maxOf { it.right }
                val after = title.minOf { it.left } - slash.right
                val label = "$sample at $fontScale"
                assertTrue("names lost at $label", folder.size in 1..2 && title.size in 1..2)
                assertTrue("overlap at $label", minOf(before, after) > 0)
                // Software rasterization may round a partial-coverage edge differently from the window.
                assertEquals("slash gaps at $label", before.toFloat(), after.toFloat(), 1f)
                if (fontScale == 1f) {
                    val value = titleLines().joinToString("") { it.layoutInput.text.text }
                    assertEquals("lost words at $label", sample.second.replace(" ", ""), value.replace(" ", ""))
                }
                if (folder.size == 2) {
                    assertEquals("folder starts at $label", folder[0].left.toFloat(), folder[1].left.toFloat(), 1f)
                }
                if (title.size == 2) {
                    assertEquals("title starts at $label", title[0].left.toFloat(), title[1].left.toFloat(), 1f)
                }
            }
        }
    }

    /** The Latin digits in the folder and title must share a baseline despite a Japanese fallback run. */
    @Test
    fun aMixedFolderAndLatinTitleHaveTheSameBaseline() {
        show()
        scale.value = 1f
        track.value = "夜明けのランタン LANTERN ALBUM vol.3" to "05 Tide"
        compose.waitForIdle()
        fun lineBaseline(role: String): Float {
            val node = compose.onNodeWithTag("deck-heading-$role", useUnmergedTree = true).fetchSemanticsNode()
            val results = mutableListOf<TextLayoutResult>()
            val read = node.config.getOrNull(SemanticsActions.GetTextLayoutResult)?.action
            assertTrue("Missing layout for $role", read?.invoke(results) == true)
            return node.boundsInRoot.top + results.single().firstBaseline
        }
        assertEquals(lineBaseline("Folder"), lineBaseline("Title"), 1f)
        assertEquals(lineBaseline("Separator"), lineBaseline("Title"), 1f)
    }
}

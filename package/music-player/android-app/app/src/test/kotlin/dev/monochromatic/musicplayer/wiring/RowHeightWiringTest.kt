// Wiring cases that every song row and heading row of the app's track list is as tall as what it draws, in the
// one-pane and the two-pane layout, at normal, 130 and 200 percent text, for the playing row, another row, a row
// without a second line, a name that wraps to two lines and a subfolder heading.

// What:     `package ...wiring` groups the Robolectric Compose tests, which share the fixtures of this package.
// Why:      The cases render the real player host over the app's controller and read the drawn bounds of its rows.
package dev.monochromatic.musicplayer.wiring

// What:     `import androidx.compose.ui.text.TextStyle` names a Material text role.
// Why:      The height of a line is worked out from the role's size and line height.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { TextStyle } from '@compose/ui/text';
// ```
import androidx.compose.ui.text.TextStyle

import android.content.Context
import androidx.compose.material3.MaterialTheme
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.ui.geometry.Rect
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.semantics.SemanticsNode
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.semantics.getOrNull
import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.hasAnyAncestor
import androidx.compose.ui.test.hasClickAction
import androidx.compose.ui.test.hasContentDescription
import androidx.compose.ui.test.hasTestTag
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.unit.Density
import androidx.compose.ui.unit.dp
import androidx.test.core.app.ApplicationProvider
import dev.monochromatic.musicplayer.FeedbackHostState
import dev.monochromatic.musicplayer.PlayerController
import dev.monochromatic.musicplayer.ReportingAudioEngine
import dev.monochromatic.musicplayer.SessionStore
import dev.monochromatic.musicplayer.SweepProgress
import dev.monochromatic.musicplayer.TRACK_LIST_TAG
import dev.monochromatic.musicplayer.Track
import dev.monochromatic.musicplayer.core.TemplateKind
import dev.monochromatic.musicplayer.core.TrackMeasure
import dev.monochromatic.musicplayer.core.measureFormatPeakDbtp
import dev.monochromatic.musicplayer.playerHost
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

/** Qualifiers of the wide two-pane tablet window: 2560 by 1600 pixels at 320 dpi, 1280 by 800 dp. */
private const val TWO_PANE_WINDOW: String = "w1280dp-h800dp-xhdpi"

/** Qualifiers of the narrow one-pane cover window, tall enough to show every invented row at 200 percent text. */
private const val ONE_PANE_WINDOW: String = "w480dp-h1600dp-mdpi"

/** Top and bottom padding of a song row in dp, from `package/music-player/desktop-app/ui/song_row.slint`. */
private const val ROW_PADDING_DP: Float = 12f

/** Gap between a song row's title and its supporting line in dp, from `song_row.slint`. */
private const val ROW_GAP_DP: Float = 2f

/** Least height in dp of a song row without a second line, from `song_row.slint`'s `least-height`. */
private const val ROW_ONE_LINE_FLOOR_DP: Float = 48f

/** Top padding of a subfolder heading in dp, from `package/music-player/desktop-app/ui/heading_row.slint`. */
private const val HEADING_TOP_PADDING_DP: Float = 16f

/** Bottom padding of a subfolder heading in dp, from `heading_row.slint`. */
private const val HEADING_BOTTOM_PADDING_DP: Float = 4f

/** Gap between a heading's name and its count line in dp, from `heading_row.slint`. */
private const val HEADING_GAP_DP: Float = 2f

/** Least height in dp of a subfolder heading, from `heading_row.slint`'s `least-height`. */
private const val HEADING_FLOOR_DP: Float = 58f

/** Slack in dp for two edges that must meet, as layout rounds each edge to a pixel. */
private const val EDGE_SLACK_DP: Float = 0.6f

/** Invented library folder of the tracks the cases draw. */
private const val FOLDER: String = "Alpha"

/** Invented long song title, long enough to take two lines in either pane width. */
private const val LONG_TRACK_TITLE: String =
    "An invented song title that keeps going across the pane and needs a second line to show every one of its many words " +
        "and then keeps going a little further so a wide pane still gives it a second line"

/** Invented long subfolder name, long enough to take two lines in either pane width. */
private const val LONG_HEADING: String =
    "An invented album folder name that keeps going across the pane and needs a second line to show every word of it " +
        "and then keeps going a little further so a wide pane still gives it a second line"

/** Invented short title of the row that receives no measure and so draws no second line. */
private const val UNMEASURED_TITLE: String = "Quiet Lantern Stone"

/** Invented short title of the row under the long subfolder heading. */
private const val SUBFOLDER_TITLE: String = "Amber Meadow Song"

/** Seconds of the playing track's invented measure. */
private const val PLAYING_DURATION_SEC: Double = 90.0

/** True peak of the playing track's invented measure, in dBTP. */
private const val PLAYING_PEAK_DBTP: Double = -77.7

/** Seconds of the subfolder track's invented measure. */
private const val SUBFOLDER_DURATION_SEC: Double = 125.0

/** True peak of the subfolder track's invented measure, in dBTP. */
private const val SUBFOLDER_PEAK_DBTP: Double = -3.2

// What: `rowHeightWiringTest` draws the real player host and asserts every drawn row holds its lines and padding.
// Why: the rows read their second line after their first drawing and their height must follow, at every text scale
//      and in both window layouts.
/** Checks the drawn heights of the track list's song rows and heading rows at three text scales. */
@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(qualifiers = TWO_PANE_WINDOW)
class RowHeightWiringTest {
    /** Compose test rule that hosts each case's real player host in an empty activity. */
    @get:Rule
    val composeTestRule = createComposeRule()

    /** Test engine that records loads and reports play changes without a native library or audio device. */
    private val engine = ReportingAudioEngine()

    /** Controller over [engine] that holds the invented library. */
    private val controller = PlayerController(engine)

    /** Height in dp of one title line at the case's text scale, read from the Material role the row uses. */
    private var titleLineDp: Float = 0f

    /** Height in dp of one supporting line at the case's text scale. */
    private var smallLineDp: Float = 0f

    /** Height in dp of one heading name line at the case's text scale. */
    private var headingLineDp: Float = 0f

    /** Height in dp of one heading count line at the case's text scale. */
    private var headingSmallLineDp: Float = 0f

    /** Saves the default track-rows template and resets the process-wide sweep state before each case. */
    @Before
    fun resetProcessState() {
        /** Application context the host reads the saved templates through. */
        val context: Context = ApplicationProvider.getApplicationContext()
        SessionStore.saveTemplate(context, TemplateKind.TRACK_ROWS, TemplateKind.TRACK_ROWS.defaultTemplate)
        SessionStore.saveAutoPlayOnSelect(context, enabled = false)
        SweepProgress.reset()
    }

    /** Invented library of the cases: a long playing title, an unmeasured title and a title under a long subfolder. */
    private fun inventedLibrary(): List<Track> = listOf(
        Track(uri = "content://media/invented/0", displayPath = "Music/$FOLDER/$LONG_TRACK_TITLE.mp3"),
        Track(uri = "content://media/invented/1", displayPath = "Music/$FOLDER/$UNMEASURED_TITLE.mp3"),
        Track(uri = "content://media/invented/2", displayPath = "Music/$FOLDER/$LONG_HEADING/$SUBFOLDER_TITLE.mp3"),
    )

    /**
     * Height in dp of one line of [role] in [scaled]: its size on Android's text curve, on which large text grows less
     * than small text, times the role's own ratio of line to size.
     */
    private fun lineAt(role: TextStyle, scaled: Density): Float =
        with(scaled) { role.fontSize.toDp().value } * (role.lineHeight.value / role.fontSize.value)

    /** Shows the real player host at [fontScale] and waits for its first frames to settle. */
    private fun showHost(fontScale: Float) {
        composeTestRule.setContent {
            /** Density and text scale of the window. */
            val density = LocalDensity.current
            MaterialTheme {
                /** Material type roles the generated rows and headings take their line heights from. */
                val typography = MaterialTheme.typography
                /** The window's density at the case's text scale, which follows Android's text curve. */
                val scaled = Density(density.density, fontScale)
                titleLineDp = lineAt(typography.bodyLarge, scaled)
                smallLineDp = lineAt(typography.bodySmall, scaled)
                headingLineDp = lineAt(typography.titleSmall, scaled)
                headingSmallLineDp = lineAt(typography.bodySmall, scaled)
                CompositionLocalProvider(
                    LocalDensity provides scaled,
                ) {
                    playerHost(controller = controller, feedback = FeedbackHostState(), onChooseFolder = { })
                }
            }
        }
        composeTestRule.waitForIdle()
    }

    /** Runs [change] on the UI thread, where the controller expects it, and waits for the frames it causes. */
    private fun change(change: () -> Unit) {
        composeTestRule.runOnIdle(change)
        composeTestRule.waitForIdle()
    }

    /** Matches nodes inside the app's track list, so the transport deck's copy of a title is never read as a row. */
    private fun inTrackList(): SemanticsMatcher = hasAnyAncestor(hasTestTag(TRACK_LIST_TAG))

    /** Count of rows in the track list whose one spoken name contains [text], read from the merged tree. */
    private fun textNodeCount(text: String): Int =
        composeTestRule.rowsNamed(text)

    /** Waits until both measured rows have drawn their invented supporting lines. */
    private fun awaitSupportingLines(playingLine: String, subfolderLine: String) {
        composeTestRule.waitUntil(timeoutMillis = WAIT_LIMIT_MS) { textNodeCount(playingLine) >= 1 }
        composeTestRule.waitUntil(timeoutMillis = WAIT_LIMIT_MS) { textNodeCount(subfolderLine) >= 1 }
    }

    /** Bounds in root pixels of the drawn text node whose words are [text], read through its Slint id. */
    private fun textBounds(text: String): Rect {
        /** The drawn text node whose bounds the case reads. */
        val node: SemanticsNode = when {
            text == LONG_HEADING -> composeTestRule.drawnTextNode("header-text")
            text == "1 track" -> composeTestRule.drawnTextNode("header-count")
            composeTestRule.rowsTitled(text) > 0 -> composeTestRule.drawnTextNode("title-text", text)
            else -> composeTestRule.drawnTextNode("supporting-text", text)
        }
        return node.boundsInRoot
    }

    /** Bounds in root pixels of the clickable song row whose one spoken name holds [title]. */
    private fun songRowBounds(title: String): Rect =
        composeTestRule.onNode(hasClickAction() and rowNamed(title))
            .fetchSemanticsNode().boundsInRoot

    /** Bounds in root pixels of the subfolder heading row whose one spoken name holds [name]. */
    private fun headingRowBounds(name: String): Rect {
        /** The drawn heading name, under the list's one heading row. */
        val text: SemanticsNode = composeTestRule.drawnTextNode("header-text")
        check(text.config.getOrNull(SemanticsProperties.Text)?.any { part -> part.text == name } == true) {
            "the drawn heading is not $name"
        }
        /** Highest ancestor that carries the heading role, which is the heading row's box. */
        var box: SemanticsNode = text
        /** Parent walked up from the heading name. */
        var parent: SemanticsNode? = text.parent
        while (parent != null) {
            if (parent.config.contains(SemanticsProperties.Heading)) {
                box = parent
            }
            parent = parent.parent
        }
        return box.boundsInRoot
    }

    /** Layout result of the drawn text whose words are [text], read from the real Compose layout. */
    private fun lineCountOf(text: String): Int =
        if (text == LONG_HEADING) {
            composeTestRule.drawnTextLayout("header-text").lineCount
        } else {
            composeTestRule.drawnTextLayout("title-text", text).lineCount
        }

    /**
     * Asserts the song row titled [title] holds [lines] inside its box with the row's bottom padding and asks for
     * at least [leastHeightDp].
     */
    private fun assertSongRowHoldsItsLines(
        title: String,
        lines: List<String>,
        leastHeightDp: Float,
    ) {
        /** Density of the test window, which turns dp padding into root pixels. */
        val density: Float = composeTestRule.density.density
        /** Bounds of the row's box in root pixels. */
        val row: Rect = songRowBounds(title)
        /** Bottom edge in root pixels of the lowest line the row draws. */
        val lastLineBottom: Float = lines.maxOf { line -> textBounds(line).bottom }
        /** Bottom padding of the row in root pixels. */
        val bottomPaddingPx: Float = with(composeTestRule.density) { ROW_PADDING_DP.dp.toPx() }
        /** Height of the row's box in dp. */
        val rowHeightDp: Float = row.height / density
        assertTrue(
            "row $title draws its last line ${lastLineBottom / density} dp down and row bottom " +
                "${row.bottom / density} dp leaves less than $ROW_PADDING_DP dp",
            row.bottom + EDGE_SLACK_DP * density >= lastLineBottom + bottomPaddingPx,
        )
        assertTrue(
            "row $title is $rowHeightDp dp tall, under its least height $leastHeightDp dp",
            rowHeightDp + EDGE_SLACK_DP >= leastHeightDp,
        )
    }

    /** Asserts the subfolder heading [name] holds its name and count line with the heading's bottom padding. */
    private fun assertHeadingRowHoldsItsLines(name: String) {
        /** Density of the test window, which turns dp padding into root pixels. */
        val density: Float = composeTestRule.density.density
        /** Bounds of the heading row's box in root pixels. */
        val row: Rect = headingRowBounds(name)
        /** Bottom edge in root pixels of the lowest line the heading draws. */
        val lastLineBottom: Float = maxOf(textBounds(name).bottom, textBounds("1 track").bottom)
        /** Bottom padding of the heading in root pixels. */
        val bottomPaddingPx: Float = with(composeTestRule.density) { HEADING_BOTTOM_PADDING_DP.dp.toPx() }
        /** Height of the heading row's box in dp. */
        val rowHeightDp: Float = row.height / density
        assertTrue(
            "heading $name draws its last line ${lastLineBottom / density} dp down and row bottom " +
                "${row.bottom / density} dp leaves less than $HEADING_BOTTOM_PADDING_DP dp",
            row.bottom + EDGE_SLACK_DP * density >= lastLineBottom + bottomPaddingPx,
        )
        /** Least height in dp the heading file asks for at this text scale. */
        val leastDp: Float = maxOf(
            HEADING_FLOOR_DP,
            HEADING_TOP_PADDING_DP + headingLineDp + HEADING_GAP_DP + headingSmallLineDp + HEADING_BOTTOM_PADDING_DP,
        )
        assertTrue(
            "heading $name is $rowHeightDp dp tall, under its least height $leastDp dp",
            rowHeightDp + EDGE_SLACK_DP >= leastDp,
        )
    }

    /**
     * Draws the app's list at [fontScale], merges the invented measures after its first drawing and asserts every
     * row holds its lines.
     */
    private fun assertRowsHoldTheirLinesAt(fontScale: Float) {
        controller.openLibrary(inventedLibrary())
        controller.playIndex(0)
        showHost(fontScale)
        assertTrue(
            "no supporting line is drawn before its measure arrives",
            textNodeCount(measureLine(PLAYING_DURATION_SEC, PLAYING_PEAK_DBTP)) == 0 &&
                textNodeCount(measureLine(SUBFOLDER_DURATION_SEC, SUBFOLDER_PEAK_DBTP)) == 0,
        )
        /** Supporting line of the playing track after its measure arrives. */
        val playingLine: String = measureLine(PLAYING_DURATION_SEC, PLAYING_PEAK_DBTP)
        /** Supporting line of the subfolder track after its measure arrives. */
        val subfolderLine: String = measureLine(SUBFOLDER_DURATION_SEC, SUBFOLDER_PEAK_DBTP)
        change {
            controller.mergeMeasures(
                mapOf(
                    controller.uriAt(0)!! to TrackMeasure(
                        durationSec = PLAYING_DURATION_SEC,
                        peakDbtp = PLAYING_PEAK_DBTP,
                        peakExact = true,
                    ),
                    controller.uriAt(2)!! to TrackMeasure(
                        durationSec = SUBFOLDER_DURATION_SEC,
                        peakDbtp = SUBFOLDER_PEAK_DBTP,
                        peakExact = true,
                    ),
                ),
            )
        }
        awaitSupportingLines(playingLine, subfolderLine)
        assertEquals("the long playing title takes two lines", 2, lineCountOf(LONG_TRACK_TITLE))
        assertEquals("the long heading takes two lines", 2, lineCountOf(LONG_HEADING))
        /** Least height in dp of a song row with a supporting line at this text scale. */
        val supportingLeastDp: Float = 2 * ROW_PADDING_DP + titleLineDp + ROW_GAP_DP + smallLineDp
        /** Least height in dp of a song row without a supporting line at this text scale. */
        val oneLineLeastDp: Float = maxOf(ROW_ONE_LINE_FLOOR_DP, titleLineDp + 2 * ROW_PADDING_DP)
        assertSongRowHoldsItsLines(LONG_TRACK_TITLE, listOf(LONG_TRACK_TITLE, playingLine), supportingLeastDp)
        assertSongRowHoldsItsLines(SUBFOLDER_TITLE, listOf(SUBFOLDER_TITLE, subfolderLine), supportingLeastDp)
        assertSongRowHoldsItsLines(UNMEASURED_TITLE, listOf(UNMEASURED_TITLE), oneLineLeastDp)
        assertHeadingRowHoldsItsLines(LONG_HEADING)
    }

    /** Formats the default template's invented supporting line for [durationSec] and [peakDbtp]. */
    private fun measureLine(durationSec: Double, peakDbtp: Double): String {
        /** Whole seconds of the invented duration. */
        val totalSeconds: Int = durationSec.toInt()
        /** Minutes of the invented duration. */
        val minutes: Int = totalSeconds / 60
        /** Seconds within the minute, padded to two digits. */
        val seconds: Int = totalSeconds % 60
        return "$minutes:${seconds.toString().padStart(2, '0')} ${measureFormatPeakDbtp(peakDbtp)}"
    }

    /** The two-pane list at normal text holds both lines of every row and the heading inside their boxes. */
    @Test(timeout = CASE_LIMIT_MS)
    fun twoPaneRowsHoldTheirLinesAtNormalText() {
        assertRowsHoldTheirLinesAt(fontScale = 1f)
    }

    /** The two-pane list at 130 percent text holds both lines of every row and the heading inside their boxes. */
    @Test(timeout = CASE_LIMIT_MS)
    fun twoPaneRowsHoldTheirLinesAtOnePointThreeText() {
        assertRowsHoldTheirLinesAt(fontScale = 1.3f)
    }

    /** The two-pane list at 200 percent text holds both lines of every row and the heading inside their boxes. */
    @Test(timeout = CASE_LIMIT_MS)
    fun twoPaneRowsHoldTheirLinesAtDoubleText() {
        assertRowsHoldTheirLinesAt(fontScale = 2f)
    }

    /** The one-pane list at normal text holds both lines of every row and the heading inside their boxes. */
    @Test(timeout = CASE_LIMIT_MS)
    @Config(qualifiers = ONE_PANE_WINDOW)
    fun onePaneRowsHoldTheirLinesAtNormalText() {
        assertRowsHoldTheirLinesAt(fontScale = 1f)
    }

    /** The one-pane list at 130 percent text holds both lines of every row and the heading inside their boxes. */
    @Test(timeout = CASE_LIMIT_MS)
    @Config(qualifiers = ONE_PANE_WINDOW)
    fun onePaneRowsHoldTheirLinesAtOnePointThreeText() {
        assertRowsHoldTheirLinesAt(fontScale = 1.3f)
    }

    /** The one-pane list at 200 percent text holds both lines of every row and the heading inside their boxes. */
    @Test(timeout = CASE_LIMIT_MS)
    @Config(qualifiers = ONE_PANE_WINDOW)
    fun onePaneRowsHoldTheirLinesAtDoubleText() {
        assertRowsHoldTheirLinesAt(fontScale = 2f)
    }
}

// What:     `package ...wiring` places this test beside the app's other Robolectric wiring tests.
// Why:      the File details route is opened and checked as a listener meets it, without a phone or tablet.
package dev.monochromatic.musicplayer.wiring

import android.app.Application
import android.graphics.Rect as AndroidRect
import android.provider.Settings
import androidx.activity.ComponentActivity
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.mutableStateOf
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.toArgb
import androidx.compose.ui.platform.LocalLayoutDirection
import androidx.compose.ui.graphics.toPixelMap
import androidx.compose.ui.input.key.Key
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.SemanticsActions
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.semantics.getOrNull
import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.assertHeightIsAtLeast
import androidx.compose.ui.test.captureToImage
import androidx.compose.ui.test.click
import androidx.compose.ui.test.down
import androidx.compose.ui.test.hasContentDescription
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.junit4.v2.createAndroidComposeRule
import androidx.compose.ui.test.onAllNodesWithTag
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performKeyInput
import androidx.compose.ui.test.performTouchInput
import androidx.compose.ui.test.pressKey
import androidx.compose.ui.unit.LayoutDirection
import androidx.compose.ui.unit.dp
import androidx.test.core.app.ApplicationProvider
import dev.monochromatic.musicplayer.FILE_DETAILS_DIALOG_TAG
import dev.monochromatic.musicplayer.LimitedProviderCalls
import dev.monochromatic.musicplayer.Track
import dev.monochromatic.musicplayer.core.CREASE_FLOOR_WIDTH_PX
import dev.monochromatic.musicplayer.core.CreaseSource
import dev.monochromatic.musicplayer.core.CreaseState
import dev.monochromatic.musicplayer.core.FoldReading
import dev.monochromatic.musicplayer.core.TabletopBand
import dev.monochromatic.musicplayer.fileDetailsDialog
import dev.monochromatic.musicplayer.loadPlayerLibrary
import dev.monochromatic.musicplayer.playerTheme
import java.io.File
import kotlin.math.ceil
import kotlin.math.floor
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.Robolectric
import org.robolectric.RobolectricTestRunner
import org.robolectric.RuntimeEnvironment
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode
import org.robolectric.shadows.ShadowDialog

private const val DETAILS_AUTHORITY: String = "invented.real.file.details"
private const val DETAILS_TRACK_NAME: String = "Lantern Keeper.flac"
private const val DETAILS_FOLDER: String = "Alpha"
private const val CARD_TAG: String = "card"
private const val CLOSE_TAG: String = "close-stop"
private const val CLOSE_DESCRIPTION: String = "Close file details"
private val TOUCH_TARGET = 48.dp

private val FLAT_CREASE: CreaseState = CreaseState(
    present = false,
    reportedWidthPx = 0f,
    fold = null,
    source = CreaseSource.FOLDING_FEATURE,
    tabletopBand = null,
)

@RunWith(RobolectricTestRunner::class)
@Config(qualifiers = COVER_LIGHT)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
class FileDetailsWiringTest {
    @get:Rule
    val composeTestRule = createAndroidComposeRule<ComponentActivity>()

    private val context: Application = ApplicationProvider.getApplicationContext()
    private val provider: FileDetailsTestProvider = Robolectric.setupContentProvider(
        FileDetailsTestProvider::class.java,
        DETAILS_AUTHORITY,
    )
    private lateinit var file: File
    private val track: Track = Track(
        uri = "content://$DETAILS_AUTHORITY/document/$DETAILS_TRACK_NAME",
        displayPath = "$DETAILS_FOLDER/$DETAILS_TRACK_NAME",
    )
    private val open = mutableStateOf(false)
    private val crease = mutableStateOf(FLAT_CREASE)
    private val direction = mutableStateOf(LayoutDirection.Ltr)

    @Before
    fun setUp() {
        loadPlayerLibrary()
        file = File(context.cacheDir, "real-file-details-wiring.bin")
        file.writeText("not an audio file")
        provider.targetFile = file
        provider.openGate = null
        LimitedProviderCalls.limitMs = 30_000L
        Settings.Global.putFloat(context.contentResolver, Settings.Global.ANIMATOR_DURATION_SCALE, 1f)
    }

    @After
    fun tearDown() {
        provider.openGate?.countDown()
        provider.openGate = null
        provider.targetFile = null
        LimitedProviderCalls.resetForTests()
        RuntimeEnvironment.setFontScale(1f)
        Settings.Global.putFloat(context.contentResolver, Settings.Global.ANIMATOR_DURATION_SCALE, 1f)
        file.delete()
    }

    private fun countShown(text: String): Int = composeTestRule
        .onAllNodes(
            hasText(text, substring = true) or hasContentDescription(text, substring = true),
            useUnmergedTree = true,
        )
        .fetchSemanticsNodes()
        .size

    private fun waitForShown(text: String) {
        composeTestRule.waitUntil(timeoutMillis = WAIT_LIMIT_MS) { countShown(text) > 0 }
    }

    private fun showRoute() {
        composeTestRule.setContent {
            CompositionLocalProvider(LocalLayoutDirection provides direction.value) {
                playerTheme {
                    if (open.value) {
                        fileDetailsDialog(track, null, crease.value) { open.value = false }
                    }
                }
            }
        }
    }

    private fun openDetails() {
        composeTestRule.runOnIdle { open.value = true }
        waitForShown("Close")
        composeTestRule.waitForIdle()
    }

    private fun openThroughRoute() {
        showRoute()
        openDetails()
    }

    /** Lets composition, layout and effects run for a few frames. */
    private fun settleFrames() {
        repeat(times = 5) {
            composeTestRule.mainClock.advanceTimeByFrame()
            Thread.sleep(10L)
            composeTestRule.waitForIdle()
        }
    }

    private fun cardNode() = composeTestRule.onNodeWithTag(CARD_TAG, useUnmergedTree = true).fetchSemanticsNode()
    private fun closeNode() = composeTestRule.onNodeWithTag(CLOSE_TAG, useUnmergedTree = true).fetchSemanticsNode()

    private fun assertDialogClosed() {
        composeTestRule.waitUntil(timeoutMillis = WAIT_LIMIT_MS) {
            composeTestRule.onAllNodesWithTag(CARD_TAG, useUnmergedTree = true).fetchSemanticsNodes().isEmpty()
        }
    }

    @Test(timeout = CASE_LIMIT_MS)
    fun openSaysWhatItIsAndClosesWithItsButton() {
        openThroughRoute()
        val card = cardNode()
        val spoken = card.config.getOrNull(SemanticsProperties.ContentDescription).orEmpty()
        assertTrue("card group name: $spoken", spoken.contains("File details"))
        assertTrue("card song name: $spoken", spoken.contains(DETAILS_TRACK_NAME))
        val close = closeNode()
        assertEquals(listOf(CLOSE_DESCRIPTION), close.config.getOrNull(SemanticsProperties.ContentDescription))
        assertEquals(Role.Button, close.config.getOrNull(SemanticsProperties.Role))
        assertTrue("close has click action", close.config.contains(SemanticsActions.OnClick))
        composeTestRule.onNodeWithContentDescription(CLOSE_DESCRIPTION, useUnmergedTree = true)
            .assertHeightIsAtLeast(TOUCH_TARGET)
        assertTrue("facts shown in cells", countShown("Format, Unknown") > 0)
        composeTestRule.onNodeWithTag("close-touch", useUnmergedTree = true).performTouchInput { click() }
        assertDialogClosed()
    }

    @Test(timeout = CASE_LIMIT_MS)
    fun backAndTapOutsideDismiss() {
        openThroughRoute()
        composeTestRule.runOnUiThread {
            ShadowDialog.getLatestDialog().onBackPressed()
        }
        assertDialogClosed()
        openDetails()
        composeTestRule.onNodeWithTag(FILE_DETAILS_DIALOG_TAG, useUnmergedTree = true)
            .performTouchInput { click(Offset(2f, 2f)) }
        assertDialogClosed()
    }

    @Test(timeout = CASE_LIMIT_MS)
    @Config(qualifiers = "w411dp-h240dp-xxhdpi")
    fun keyboardScrollsFactsAndClosesWithEscapeReturnAndSpace() {
        openThroughRoute()
        settleFrames()
        fun scrollRange() = composeTestRule.onNodeWithTag("short-body", useUnmergedTree = true)
            .fetchSemanticsNode().config.getOrNull(SemanticsProperties.VerticalScrollAxisRange)
            ?: error("the scrolling body does not report its range")
        assertEquals("the list starts at the top", 0f, scrollRange().value(), 0.5f)
        assertTrue("the list can scroll", scrollRange().maxValue() > 0f)
        composeTestRule.onNodeWithTag(CLOSE_TAG, useUnmergedTree = true)
            .performKeyInput { pressKey(Key.PageDown) }
        settleFrames()
        assertTrue("PageDown scrolls the rows", scrollRange().value() > 0f)
        composeTestRule.onNodeWithTag(CLOSE_TAG, useUnmergedTree = true)
            .performKeyInput { pressKey(Key.DirectionDown) }
        settleFrames()
        val afterArrow = scrollRange().value()
        assertTrue("DownArrow scrolls one more step", afterArrow > 0f)
        composeTestRule.onNodeWithTag(CLOSE_TAG, useUnmergedTree = true)
            .performKeyInput { pressKey(Key.MoveEnd) }
        settleFrames()
        assertTrue("End reaches near the bottom", scrollRange().value() >= scrollRange().maxValue() - 40f)
        composeTestRule.onNodeWithTag(CLOSE_TAG, useUnmergedTree = true)
            .performKeyInput { pressKey(Key.MoveHome) }
        settleFrames()
        assertEquals("Home returns to the top", 0f, scrollRange().value(), 0.5f)
        composeTestRule.onNodeWithTag(CLOSE_TAG, useUnmergedTree = true)
            .performKeyInput { pressKey(Key.Escape) }
        assertDialogClosed()
        openDetails()
        composeTestRule.onNodeWithTag(CLOSE_TAG, useUnmergedTree = true)
            .performKeyInput { pressKey(Key.Enter) }
        assertDialogClosed()
        openDetails()
        composeTestRule.onNodeWithTag(CLOSE_TAG, useUnmergedTree = true)
            .performKeyInput { pressKey(Key.Spacebar) }
        assertDialogClosed()
    }

    @Test(timeout = CASE_LIMIT_MS)
    @Config(qualifiers = "w851dp-h883dp-390dpi")
    fun uprightFoldKeepsTheCardInTheRightPaneAndLyingFoldMovesRowsOffTheBand() {
        val density = context.resources.displayMetrics.density
        val widthPx = context.resources.displayMetrics.widthPixels
        val heightPx = context.resources.displayMetrics.heightPixels
        val centrePx = widthPx / 2
        val creasePx = 12
        crease.value = CreaseState(
            present = true,
            reportedWidthPx = creasePx.toFloat(),
            fold = FoldReading(
                vertical = true,
                separating = false,
                occluding = false,
                leftPx = centrePx - creasePx / 2,
                rightPx = centrePx + creasePx / 2,
                topPx = 0,
                bottomPx = heightPx,
            ),
            source = CreaseSource.FOLDING_FEATURE,
            tabletopBand = null,
        )
        openThroughRoute()
        val card = cardNode().boundsInRoot
        val clearancePx = maxOf(CREASE_FLOOR_WIDTH_PX, creasePx.toFloat()) / 2f
        val widthDp = widthPx / density
        val splitDp = kotlin.math.round(minOf(widthDp, centrePx / density))
        val expectedLeftPx = (splitDp + maxOf(16f, clearancePx / density)) * density
        assertTrue(
            "card starts at ${card.left}, expected at least $expectedLeftPx",
            card.left >= expectedLeftPx - 1f,
        )
        assertTrue("card stays inside the window", card.right <= widthPx - 16f * density + 1f)
        composeTestRule.onNodeWithTag(CLOSE_TAG, useUnmergedTree = true)
            .performKeyInput { pressKey(Key.Escape) }
        assertDialogClosed()
        crease.value = CreaseState(
            present = false,
            reportedWidthPx = 0f,
            fold = null,
            source = CreaseSource.FOLDING_FEATURE,
            tabletopBand = null,
        )
        openDetails()
        val fact = composeTestRule.onNode(hasContentDescription("Format", substring = true), useUnmergedTree = true)
            .fetchSemanticsNode().boundsInRoot
        val middlePx = (fact.top + fact.bottom) / 2f
        val foldTopPx = (middlePx - 12f).toInt()
        val foldBottomPx = (middlePx + 12f).toInt()
        crease.value = CreaseState(
            present = false,
            reportedWidthPx = 0f,
            fold = null,
            source = CreaseSource.FOLDING_FEATURE,
            tabletopBand = TabletopBand(topPx = foldTopPx, bottomPx = foldBottomPx),
            horizontalFold = FoldReading(
                vertical = false,
                separating = true,
                occluding = true,
                leftPx = 0,
                rightPx = widthPx,
                topPx = foldTopPx,
                bottomPx = foldBottomPx,
            ),
        )
        composeTestRule.waitForIdle()
        val centreDp = (foldTopPx + foldBottomPx) / 2f / density
        val floorDp = CREASE_FLOOR_WIDTH_PX / density
        val halfDp = maxOf(floorDp, (foldBottomPx - foldTopPx) / density) / 2f
        val topDp = floor(centreDp - halfDp)
        val bottomDp = ceil(centreDp + halfDp)
        for (tag in listOf("header-title", "close-label")) {
            val bounds = composeTestRule.onNodeWithTag(tag, useUnmergedTree = true)
                .fetchSemanticsNode().boundsInRoot
            val top = bounds.top / density
            val bottom = bounds.bottom / density
            assertTrue("$tag at $top..$bottom lies in band $topDp..$bottomDp", bottom <= topDp + 0.5f || top >= bottomDp - 0.5f)
        }
        val rows = composeTestRule.onAllNodes(
            SemanticsMatcher("carries text or description") { node ->
                node.config.getOrNull(SemanticsProperties.Text)?.isNotEmpty() == true ||
                    node.config.getOrNull(SemanticsProperties.ContentDescription)?.isNotEmpty() == true
            },
            useUnmergedTree = true,
        ).fetchSemanticsNodes()
        for (node in rows) {
            val spoken = node.config.getOrNull(SemanticsProperties.ContentDescription).orEmpty()
            if (spoken.contains("File details")) {
                continue
            }
            val top = node.boundsInRoot.top / density
            val bottom = node.boundsInRoot.bottom / density
            assertTrue("row $spoken at $top..$bottom lies in band $topDp..$bottomDp", bottom <= topDp + 0.5f || top >= bottomDp - 0.5f)
        }
    }

    @Test(timeout = CASE_LIMIT_MS)
    fun rightToLeftMirrorsTheCellsAndStillPresses() {
        direction.value = LayoutDirection.Rtl
        openThroughRoute()
        val first = composeTestRule.onNode(hasContentDescription("Format", substring = true), useUnmergedTree = true)
            .fetchSemanticsNode().boundsInRoot
        val second = composeTestRule.onNode(hasContentDescription("Bit rate", substring = true), useUnmergedTree = true)
            .fetchSemanticsNode().boundsInRoot
        assertTrue("first cell mirrors to the right: $first vs $second", first.left > second.left)
        composeTestRule.onNodeWithContentDescription(CLOSE_DESCRIPTION, useUnmergedTree = true).performClick()
        assertDialogClosed()
    }

    @Test(timeout = CASE_LIMIT_MS)
    fun reducedMotionKeepsThePressedCloseColorImmediate() {
        Settings.Global.putFloat(context.contentResolver, Settings.Global.ANIMATOR_DURATION_SCALE, 0f)
        openThroughRoute()
        composeTestRule.mainClock.autoAdvance = false
        composeTestRule.onNodeWithTag("close-touch", useUnmergedTree = true)
            .performTouchInput { down(center) }
        composeTestRule.mainClock.advanceTimeByFrame()
        val button = composeTestRule.onNodeWithTag("close-button", useUnmergedTree = true)
        val immediate = button.captureToImage().toPixelMap().let { pixels -> pixels[8, pixels.height / 2].toArgb() }
        composeTestRule.mainClock.advanceTimeBy(200)
        val settled = button.captureToImage().toPixelMap().let { pixels -> pixels[8, pixels.height / 2].toArgb() }
        assertEquals("no pressed color animation with reduced motion", settled, immediate)
        composeTestRule.mainClock.autoAdvance = true
    }

    @Test(timeout = CASE_LIMIT_MS)
    fun twoHundredPercentTextKeepsTheDialogReadableAndPressable() {
        RuntimeEnvironment.setFontScale(2f)
        openThroughRoute()
        val cardHeight = cardNode().boundsInRoot.height / composeTestRule.density.density
        assertTrue("card grows at 200 percent text: $cardHeight dp", cardHeight > 200f)
        assertTrue("facts still stand", countShown("Format, Unknown") > 0)
        composeTestRule.onNodeWithContentDescription(CLOSE_DESCRIPTION, useUnmergedTree = true)
            .assertHeightIsAtLeast(TOUCH_TARGET)
            .performClick()
        assertDialogClosed()
    }
}

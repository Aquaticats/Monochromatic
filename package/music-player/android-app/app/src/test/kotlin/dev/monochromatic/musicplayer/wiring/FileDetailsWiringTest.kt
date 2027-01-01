// What:     `package ...wiring` places this test beside the app's other Robolectric wiring tests.
// Why:      the File details dialog is opened through the real player host and checked as a listener meets it.
package dev.monochromatic.musicplayer.wiring

import android.app.Activity
import android.app.Application
import android.content.Context
import android.graphics.Bitmap
import android.graphics.Rect as AndroidRect
import android.provider.Settings
import androidx.activity.ComponentActivity
import androidx.compose.material3.MaterialTheme
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.asAndroidBitmap
import androidx.compose.ui.graphics.toArgb
import androidx.compose.ui.graphics.toPixelMap
import androidx.compose.ui.platform.LocalLayoutDirection
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.semantics.getOrNull
import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.assert
import androidx.compose.ui.test.assertHeightIsAtLeast
import androidx.compose.ui.test.captureToImage
import androidx.compose.ui.test.click
import androidx.compose.ui.test.down
import androidx.compose.ui.test.hasClickAction
import androidx.compose.ui.test.hasContentDescription
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.junit4.v2.createAndroidComposeRule
import androidx.compose.ui.test.longClick
import androidx.compose.ui.test.onAllNodesWithTag
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.onRoot
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performKeyInput
import androidx.compose.ui.test.performTouchInput
import androidx.compose.ui.test.pressKey
import androidx.compose.ui.input.key.Key
import androidx.compose.ui.unit.LayoutDirection
import androidx.compose.ui.unit.dp
import androidx.test.core.app.ApplicationProvider
import androidx.window.layout.FoldingFeature
import androidx.window.layout.WindowInfoTracker
import androidx.window.layout.WindowInfoTrackerDecorator
import androidx.window.layout.WindowLayoutInfo
import dev.monochromatic.musicplayer.FILE_DETAILS_DIALOG_TAG
import dev.monochromatic.musicplayer.FeedbackHostState
import dev.monochromatic.musicplayer.LimitedProviderCalls
import dev.monochromatic.musicplayer.PlayerController
import dev.monochromatic.musicplayer.ReportingAudioEngine
import dev.monochromatic.musicplayer.SessionStore
import dev.monochromatic.musicplayer.SweepProgress
import dev.monochromatic.musicplayer.Track
import dev.monochromatic.musicplayer.core.CREASE_FLOOR_WIDTH_PX
import dev.monochromatic.musicplayer.core.TemplateKind
import dev.monochromatic.musicplayer.loadPlayerLibrary
import dev.monochromatic.musicplayer.playerHost
import dev.monochromatic.musicplayer.playerTheme
import java.io.File
import java.util.concurrent.CountDownLatch
import kotlin.math.abs
import kotlin.math.ceil
import kotlin.math.floor
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.flowOf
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

private const val DETAILS_AUTHORITY: String = "invented.real.file.details"
private const val DETAILS_TRACK_NAME: String = "Lantern Keeper.flac"
private const val DETAILS_FOLDER: String = "Alpha"
private const val DETAILS_READING_TEXT: String = "Reading the file…"
private const val CARD_TAG: String = "card"
private const val CLOSE_TAG: String = "close-stop"
private const val CLOSE_DESCRIPTION: String = "Close file details"
private const val MAX_TABS: Int = 10
private val TOUCH_TARGET = 48.dp

private val FLAT_CREASE: dev.monochromatic.musicplayer.core.CreaseState =
    dev.monochromatic.musicplayer.core.CreaseState(
        present = false,
        reportedWidthPx = 0f,
        fold = null,
        source = dev.monochromatic.musicplayer.core.CreaseSource.FOLDING_FEATURE,
        tabletopBand = null,
    )

@RunWith(RobolectricTestRunner::class)
@Config(qualifiers = COVER_LIGHT)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
class FileDetailsWiringTest {
    @get:Rule
    val composeTestRule = createAndroidComposeRule<ComponentActivity>()

    private val context: Application = ApplicationProvider.getApplicationContext()
    private val engine = ReportingAudioEngine()
    private val controller = PlayerController(engine)
    private val feedback = FeedbackHostState()
    private val provider: FileDetailsTestProvider = Robolectric.setupContentProvider(
        FileDetailsTestProvider::class.java,
        DETAILS_AUTHORITY,
    )
    private lateinit var file: File
    private val track: Track = Track(
        uri = "content://$DETAILS_AUTHORITY/document/$DETAILS_TRACK_NAME",
        displayPath = "$DETAILS_FOLDER/$DETAILS_TRACK_NAME",
    )

    @Before
    fun setUp() {
        loadPlayerLibrary()
        file = File(context.cacheDir, "real-file-details-wiring.bin")
        file.writeText("not an audio file")
        provider.targetFile = file
        provider.openGate = null
        LimitedProviderCalls.limitMs = 30_000L
        SessionStore.saveTemplate(context, TemplateKind.TRACK_ROWS, "\$mi(ext)\$")
        SessionStore.saveAutoPlayOnSelect(context, enabled = false)
        SweepProgress.reset()
        Settings.Global.putFloat(context.contentResolver, Settings.Global.ANIMATOR_DURATION_SCALE, 1f)
        WindowInfoTracker.reset()
    }

    @After
    fun tearDown() {
        provider.openGate?.countDown()
        provider.openGate = null
        provider.targetFile = null
        LimitedProviderCalls.resetForTests()
        RuntimeEnvironment.setFontScale(1f)
        Settings.Global.putFloat(context.contentResolver, Settings.Global.ANIMATOR_DURATION_SCALE, 1f)
        WindowInfoTracker.reset()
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

    private fun waitForNoShown(text: String) {
        composeTestRule.waitUntil(timeoutMillis = WAIT_LIMIT_MS) { countShown(text) == 0 }
    }

    private fun showHost() {
        controller.openLibrary(listOf(track))
        composeTestRule.setContent {
            MaterialTheme {
                playerTheme {
                    playerHost(controller = controller, feedback = feedback, onChooseFolder = { })
                }
            }
        }
        composeTestRule.waitForIdle()
    }

    private fun openDetails() {
        composeTestRule.onNode(hasText("Lantern Keeper", substring = true))
            .performTouchInput { longClick() }
        composeTestRule.waitForIdle()
        composeTestRule.onNode(hasText("File details", substring = true)).performClick()
        composeTestRule.waitForIdle()
        waitForShown("Close")
        composeTestRule.waitForIdle()
    }

    private fun openThroughHost() {
        showHost()
        openDetails()
    }

    private fun cardNode() = composeTestRule.onNodeWithTag(CARD_TAG, useUnmergedTree = true).fetchSemanticsNode()
    private fun closeNode() = composeTestRule.onNodeWithTag(CLOSE_TAG, useUnmergedTree = true).fetchSemanticsNode()

    private fun assertDialogClosed() {
        composeTestRule.waitUntil(timeoutMillis = WAIT_LIMIT_MS) {
            composeTestRule.onAllNodesWithTag(CARD_TAG, useUnmergedTree = true).fetchSemanticsNodes().isEmpty()
        }
    }

    @Test(timeout = CASE_LIMIT_MS)
    fun openThroughTrackMenuSaysWhatItIsAndClosesWithItsButton() {
        openThroughHost()
        val card = cardNode()
        val spoken = card.config.getOrNull(SemanticsProperties.ContentDescription).orEmpty()
        assertTrue("card group name: $spoken", spoken.contains("File details"))
        assertTrue("card song name: $spoken", spoken.contains(DETAILS_TRACK_NAME))
        val close = closeNode()
        assertEquals(listOf(CLOSE_DESCRIPTION), close.config.getOrNull(SemanticsProperties.ContentDescription))
        assertEquals(Role.Button, close.config.getOrNull(SemanticsProperties.Role))
        assertTrue("close has click action", close.config.contains(androidx.compose.ui.semantics.SemanticsActions.OnClick))
        composeTestRule.onNodeWithContentDescription(CLOSE_DESCRIPTION, useUnmergedTree = true)
            .assertHeightIsAtLeast(TOUCH_TARGET)
        assertTrue("facts shown in cells", countShown("Format, Unknown") > 0)
        composeTestRule.onNodeWithTag("close-touch", useUnmergedTree = true).performTouchInput { click() }
        assertDialogClosed()
    }

    @Test(timeout = CASE_LIMIT_MS)
    fun backAndTapOutsideDismiss() {
        openThroughHost()
        composeTestRule.runOnUiThread { composeTestRule.activity.onBackPressedDispatcher.onBackPressed() }
        assertDialogClosed()
        openDetails()
        composeTestRule.onNodeWithTag(FILE_DETAILS_DIALOG_TAG, useUnmergedTree = true)
            .performTouchInput { click(Offset(2f, 2f)) }
        assertDialogClosed()
    }

    @Test(timeout = CASE_LIMIT_MS)
    @Config(qualifiers = "w411dp-h240dp-xxhdpi")
    fun keyboardScrollsFactsAndClosesWithEscapeReturnAndSpace() {
        openThroughHost()
        val firstTop = composeTestRule.onNode(hasContentDescription("Format", substring = true), useUnmergedTree = true)
            .fetchSemanticsNode().boundsInRoot.top
        composeTestRule.onNodeWithTag(CLOSE_TAG, useUnmergedTree = true)
            .performKeyInput { pressKey(Key.PageDown) }
        composeTestRule.waitForIdle()
        val afterPage = composeTestRule.onNode(hasContentDescription("Format", substring = true), useUnmergedTree = true)
            .fetchSemanticsNode().boundsInRoot.top
        assertTrue("PageDown moves the rows up: $firstTop -> $afterPage", afterPage < firstTop)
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
        val vertical = object : FoldingFeature {
            override val bounds: AndroidRect = AndroidRect(centrePx - creasePx / 2, 0, centrePx + creasePx / 2, heightPx)
            override val isSeparating: Boolean = false
            override val occlusionType: FoldingFeature.OcclusionType = FoldingFeature.OcclusionType.NONE
            override val orientation: FoldingFeature.Orientation = FoldingFeature.Orientation.VERTICAL
            override val state: FoldingFeature.State = FoldingFeature.State.FLAT
        }
        val reports = MutableStateFlow(WindowLayoutInfo(listOf(vertical)))
        WindowInfoTracker.overrideDecorator(object : WindowInfoTrackerDecorator {
            override fun decorate(tracker: WindowInfoTracker): WindowInfoTracker = object : WindowInfoTracker {
                override fun windowLayoutInfo(context: Context): Flow<WindowLayoutInfo> = reports
                override fun windowLayoutInfo(activity: Activity): Flow<WindowLayoutInfo> = reports
            }
        })
        openThroughHost()
        val card = cardNode().boundsInRoot
        val clearancePx = maxOf(CREASE_FLOOR_WIDTH_PX, creasePx.toFloat()) / 2f
        assertTrue(
            "card starts at ${card.left}, inside crease clearance ${centrePx + clearancePx}",
            card.left >= centrePx + clearancePx - 1f,
        )
        assertTrue("card stays inside the window", card.right <= widthPx - 16f * density + 1f)
        composeTestRule.onNodeWithTag(CLOSE_TAG, useUnmergedTree = true)
            .performKeyInput { pressKey(Key.Escape) }
        assertDialogClosed()
        reports.value = WindowLayoutInfo(emptyList())
        composeTestRule.waitForIdle()
        openDetails()
        val fact = composeTestRule.onNode(hasContentDescription("Format", substring = true), useUnmergedTree = true)
            .fetchSemanticsNode().boundsInRoot
        val middlePx = (fact.top + fact.bottom) / 2f
        val foldTopPx = (middlePx - 12f).toInt()
        val foldBottomPx = (middlePx + 12f).toInt()
        val horizontal = object : FoldingFeature {
            override val bounds: AndroidRect = AndroidRect(0, foldTopPx, widthPx, foldBottomPx)
            override val isSeparating: Boolean = true
            override val occlusionType: FoldingFeature.OcclusionType = FoldingFeature.OcclusionType.FULL
            override val orientation: FoldingFeature.Orientation = FoldingFeature.Orientation.HORIZONTAL
            override val state: FoldingFeature.State = FoldingFeature.State.HALF_OPENED
        }
        reports.value = WindowLayoutInfo(listOf(horizontal))
        composeTestRule.waitForIdle()
        val centreDp = (foldTopPx + foldBottomPx) / 2f / density
        val floorDp = CREASE_FLOOR_WIDTH_PX / density
        val halfDp = maxOf(floorDp, (foldBottomPx - foldTopPx) / density) / 2f
        val topDp = floor(centreDp - halfDp)
        val bottomDp = ceil(centreDp + halfDp)
        val tags = listOf("header-title", "close-label")
        for (tag in tags) {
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
    @Config(qualifiers = "ldrtl-w411dp-h891dp-xxhdpi")
    fun rightToLeftMirrorsTheCellsAndStillPresses() {
        openThroughHost()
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
        openThroughHost()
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
        openThroughHost()
        val cardHeight = cardNode().boundsInRoot.height / composeTestRule.density.density
        assertTrue("card grows at 200 percent text: $cardHeight dp", cardHeight > 200f)
        assertTrue("facts still stand", countShown("Format, Unknown") > 0)
        composeTestRule.onNodeWithContentDescription(CLOSE_DESCRIPTION, useUnmergedTree = true)
            .assertHeightIsAtLeast(TOUCH_TARGET)
            .performClick()
        assertDialogClosed()
    }
}

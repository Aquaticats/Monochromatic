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
import androidx.compose.ui.test.performScrollTo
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
import java.io.ByteArrayOutputStream
import java.io.File
import kotlin.math.ceil
import kotlin.math.floor
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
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

    /** Every semantics node showing [text] as drawn text or as a spoken description. */
    private fun nodesShowing(text: String) = composeTestRule
        .onAllNodes(
            hasText(text, substring = true) or hasContentDescription(text, substring = true),
            useUnmergedTree = true,
        )
        .fetchSemanticsNodes()

    /** What a screen reader says for one node: its drawn text joined, else its spoken descriptions joined. */
    private fun spokenOf(node: androidx.compose.ui.semantics.SemanticsNode): String = node.config
        .getOrNull(SemanticsProperties.Text)
        ?.joinToString(separator = "") { item -> item.text }
        .orEmpty()
        .ifEmpty {
            node.config.getOrNull(SemanticsProperties.ContentDescription)
                ?.joinToString(separator = " ")
                .orEmpty()
        }

    /** Writes a minimal invented FLAC file with [comments] in its Vorbis comment block. */
    private fun writeInventedFlac(target: File, comments: List<String>) {
        /** Bytes of the file being built. */
        val out = ByteArrayOutputStream()
        out.write("fLaC".toByteArray(Charsets.US_ASCII))
        /** 34-byte STREAMINFO body: block sizes, frame sizes, packed rate and count, then the MD5. */
        val streamInfo = ByteArrayOutputStream()
        streamInfo.write(byteArrayOf(0x10, 0x00, 0x10, 0x00))
        streamInfo.write(ByteArray(6))
        /** 48,000 Hz, one channel, 16 bits, 96,000 samples, as the packed STREAMINFO word. */
        val packed: Long = (48_000L shl 44) or (1L shl 41) or (15L shl 36) or 96_000L
        for (shift in 56 downTo 0 step 8) {
            streamInfo.write(((packed ushr shift) and 0xFFL).toInt())
        }
        streamInfo.write(ByteArray(16))
        out.write(byteArrayOf(0x00, 0x00, 0x00, 34))
        out.write(streamInfo.toByteArray())
        /** Vorbis comment payload: vendor name, comment count and each length-prefixed comment. */
        val commentsPayload = ByteArrayOutputStream()
        /** Vendor name bytes, the invented producer the test names. */
        val vendor = "invented".toByteArray(Charsets.UTF_8)
        commentsPayload.writeLittleEndianInt(vendor.size)
        commentsPayload.write(vendor)
        commentsPayload.writeLittleEndianInt(comments.size)
        for (comment in comments) {
            /** UTF-8 bytes of this comment. */
            val bytes = comment.toByteArray(Charsets.UTF_8)
            commentsPayload.writeLittleEndianInt(bytes.size)
            commentsPayload.write(bytes)
        }
        /** Length of the Vorbis comment block body, big-endian in the three length bytes. */
        val payload = commentsPayload.toByteArray()
        out.write(0x84)
        out.write(
            byteArrayOf(
                ((payload.size shr 16) and 0xFF).toByte(),
                ((payload.size shr 8) and 0xFF).toByte(),
                (payload.size and 0xFF).toByte(),
            ),
        )
        out.write(payload)
        /** One short frame header and its CRC-8 plus six bytes, so the audio side has a frame. */
        val frame = byteArrayOf(0xFF.toByte(), 0xF8.toByte(), 0xCA.toByte(), 0x18, 0x00)
        /** CRC-8 running value over the frame header. */
        var crc: Int = 0
        for (byte in frame) {
            crc = crc xor (byte.toInt() and 0xFF)
            repeat(times = 8) {
                crc = if ((crc and 0x80) != 0) ((crc shl 1) xor 0x07) and 0xFF else (crc shl 1) and 0xFF
            }
        }
        out.write(frame)
        out.write(crc)
        out.write(ByteArray(6))
        target.writeBytes(out.toByteArray())
    }

    /** Writes an int in little-endian order, as Vorbis comments store their lengths. */
    private fun ByteArrayOutputStream.writeLittleEndianInt(value: Int) {
        write(value and 0xFF)
        write((value ushr 8) and 0xFF)
        write((value ushr 16) and 0xFF)
        write((value ushr 24) and 0xFF)
    }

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
        composeTestRule.waitUntil(timeoutMillis = WAIT_LIMIT_MS) {
            closeNode().config.getOrNull(SemanticsProperties.Focused) == true
        }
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
        assertEquals("End reaches the bottom", scrollRange().maxValue(), scrollRange().value(), 0.5f)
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
    @Config(qualifiers = "w411dp-h240dp-xxhdpi")
    fun aLongCommentIsSpokenInPiecesAndEndReachesTheLastPiece() {
        /** First line of the invented lyrics, under the 2,000-character piece limit. */
        val firstLine = "FirstPieceMarker " + "first invented words ".repeat(80)
        /** Second line of the invented lyrics, under the piece limit while the two together exceed it. */
        val secondLine = "second invented words ".repeat(80) + "SecondPieceMarker"
        writeInventedFlac(file, listOf("TITLE=Long Comment Song", "LYRICS=$firstLine\n$secondLine"))
        openThroughRoute()
        waitForShown("FirstPieceMarker")
        waitForShown("SecondPieceMarker")
        val firstNode = nodesShowing("FirstPieceMarker").single()
        val secondNode = nodesShowing("SecondPieceMarker").single()
        assertTrue("different pieces are different screen-reader texts", firstNode.id != secondNode.id)
        assertTrue("the first piece keeps its label", spokenOf(firstNode).contains("Lyrics, "))
        assertFalse("the later piece repeats no label", spokenOf(secondNode).contains("Lyrics, "))
        composeTestRule.onNodeWithTag(CLOSE_TAG, useUnmergedTree = true)
            .performKeyInput { pressKey(Key.MoveEnd) }
        settleFrames()
        val body = composeTestRule.onNodeWithTag("short-body", useUnmergedTree = true)
            .fetchSemanticsNode().boundsInRoot
        val lastPiece = nodesShowing("SecondPieceMarker").single().boundsInRoot
        assertTrue(
            "End scrolls the last piece into view: piece=$lastPiece body=$body",
            lastPiece.top >= body.top - 1f && lastPiece.bottom <= body.bottom + 1f,
        )
        composeTestRule.onNodeWithTag(CLOSE_TAG, useUnmergedTree = true)
            .performKeyInput { pressKey(Key.Escape) }
        assertDialogClosed()
    }

    /** The last lyrics piece stands whole in view after scrolling to it in a short narrow window. */
    @Test(timeout = CASE_LIMIT_MS)
    @Config(qualifiers = "w411dp-h240dp-xxhdpi")
    fun theLastFactStaysWholeInViewInAShortNarrowWindow() {
        writeInventedFlac(file, listOf("TITLE=Long Comment Song", "LYRICS=FirstPieceMarker short\nSecondPieceMarker last"))
        openThroughRoute()
        settleFrames()
        composeTestRule.onNode(hasText("SecondPieceMarker", substring = true) or hasContentDescription("SecondPieceMarker", substring = true), useUnmergedTree = true).performScrollTo()
        assertWholeInView(composeTestRule.onNode(hasText("SecondPieceMarker", substring = true) or hasContentDescription("SecondPieceMarker", substring = true), useUnmergedTree = true))
        composeTestRule.onNodeWithTag(CLOSE_TAG, useUnmergedTree = true)
            .performKeyInput { pressKey(Key.Escape) }
        assertDialogClosed()
    }

    /** The same last piece, whole in view after scrolling in a short wide window. */
    @Test(timeout = CASE_LIMIT_MS)
    @Config(qualifiers = "w851dp-h240dp-xxhdpi")
    fun theLastFactStaysWholeInViewInAShortWideWindow() {
        writeInventedFlac(file, listOf("TITLE=Long Comment Song", "LYRICS=FirstPieceMarker short\nSecondPieceMarker last"))
        openThroughRoute()
        settleFrames()
        composeTestRule.onNode(hasText("SecondPieceMarker", substring = true) or hasContentDescription("SecondPieceMarker", substring = true), useUnmergedTree = true).performScrollTo()
        assertWholeInView(composeTestRule.onNode(hasText("SecondPieceMarker", substring = true) or hasContentDescription("SecondPieceMarker", substring = true), useUnmergedTree = true))
        composeTestRule.onNodeWithTag(CLOSE_TAG, useUnmergedTree = true)
            .performKeyInput { pressKey(Key.Escape) }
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
        // The layer of a pressed control is composed only now, so Compose first has to notice the press; no time passes here.
        composeTestRule.waitForIdle()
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

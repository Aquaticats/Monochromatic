// Wiring cases of the File details dialog: a quick read opens with its rows, a slow read opens tall with the reading
// line and keeps that height, a fold rebuild keeps the list place, closing releases the facts, and a level update
// changes only its two values.

package dev.monochromatic.musicplayer.wiring

import android.app.Application
import android.content.ContentProvider
import android.content.ContentValues
import android.database.Cursor
import android.database.MatrixCursor
import android.net.Uri
import android.os.ParcelFileDescriptor
import android.provider.DocumentsContract
import android.provider.OpenableColumns
import androidx.compose.runtime.mutableStateOf
import androidx.compose.ui.geometry.Rect
import androidx.compose.ui.semantics.SemanticsNode
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.semantics.getOrNull
import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.hasContentDescription
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.junit4.StateRestorationTester
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performTouchInput
import androidx.compose.ui.test.swipeUp
import androidx.test.core.app.ApplicationProvider
import dev.monochromatic.musicplayer.LimitedProviderCalls
import dev.monochromatic.musicplayer.Track
import dev.monochromatic.musicplayer.core.CreaseSource
import dev.monochromatic.musicplayer.core.CreaseState
import dev.monochromatic.musicplayer.core.TrackFileInfo
import dev.monochromatic.musicplayer.core.fileDetailRows
import dev.monochromatic.musicplayer.core.fileDetailsTruePeakText
import dev.monochromatic.musicplayer.core.playbackLevelText
import dev.monochromatic.musicplayer.core.TrackMeasure
import dev.monochromatic.musicplayer.fileDetailsDialog
import dev.monochromatic.musicplayer.loadPlayerLibrary
import dev.monochromatic.musicplayer.playerTheme
import java.io.File
import java.util.concurrent.CountDownLatch
import java.util.concurrent.TimeUnit
import java.util.concurrent.atomic.AtomicBoolean
import java.util.concurrent.atomic.AtomicReference
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.Robolectric
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config

/** Authority of the invented provider the slow-read cases use. */
private const val FILE_DETAILS_AUTHORITY: String = "invented.file.details.wiring"

/** Window qualifiers of cases that scroll the File details list. */
private const val SHORT_WINDOW: String = "w411dp-h240dp-xxhdpi"

/** Shortest wait for the dialog's slow-read height, in pixels; a short dialog is much smaller. */
private const val TALL_FRACTION: Float = 0.7f

/** Slack in physical pixels when comparing the two measured surface heights. */
private const val HEIGHT_SLACK_PX: Float = 0.5f

/** Slack in physical pixels when comparing a row's place before and after a rebuild. */
private const val PLACE_SLACK_PX: Float = 1f

/** Text of the File details reading line. */
private const val READING_TEXT: String = "Reading the file…"

/** Test tag of the generated card. */
private const val CARD_TAG: String = "card"

/** Test tag of the generated Close focus stop. */
private const val CLOSE_TAG: String = "close-stop"

/** Spoken name of the generated Close button. */
private const val CLOSE_DESCRIPTION: String = "Close file details"

/** Loading wait of one bounded provider call in these cases. */
private const val READ_LIMIT_MS: Long = 30_000L

/** How long the dialog waits for a quick answer before opening tall, as D188 and the desktop dialog set. */
private const val FILE_DETAILS_OPEN_WAIT_MS: Long = 120L

/** Name the dialog draws for the invented track's file. */
private const val TRACK_FILE_NAME: String = "Track 01.flac"

/** Folder the dialog draws for the invented track's file. */
private const val TRACK_FOLDER: String = "Alpha"

/** Provider whose File details reads either answer at once or wait at the test's gate. */
internal class FileDetailsTestProvider : ContentProvider() {
    /** Gate the open waits at, when set. */
    var openGate: CountDownLatch? = null

    /** File the open returns a descriptor of, when set. */
    var targetFile: File? = null

    override fun onCreate(): Boolean = true

    override fun query(
        uri: Uri,
        projection: Array<out String>?,
        selection: String?,
        selectionArgs: Array<out String>?,
        sortOrder: String?,
    ): Cursor {
        /** One invented row with the app-known size and modification time. */
        val cursor = MatrixCursor(arrayOf(OpenableColumns.SIZE, DocumentsContract.Document.COLUMN_LAST_MODIFIED))
        cursor.addRow(arrayOf(1536L, 1_710_690_000_000L))
        return cursor
    }

    override fun openFile(uri: Uri, mode: String): ParcelFileDescriptor? {
        openGate?.await()
        /** File the provider opens, or null when the case set none. */
        val file: File = targetFile ?: return null
        return ParcelFileDescriptor.open(file, ParcelFileDescriptor.MODE_READ_ONLY)
    }

    override fun getType(uri: Uri): String? = null

    override fun insert(uri: Uri, values: ContentValues?): Uri? = null

    override fun delete(uri: Uri, selection: String?, selectionArgs: Array<out String>?): Int = 0

    override fun update(
        uri: Uri,
        values: ContentValues?,
        selection: String?,
        selectionArgs: Array<out String>?,
    ): Int = 0
}

/** Fresh state of one File details wiring case. */
private val FLAT_CREASE: CreaseState = CreaseState(
    present = false,
    reportedWidthPx = 0f,
    fold = null,
    source = CreaseSource.FOLDING_FEATURE,
    tabletopBand = null,
)

/** One visible text node of the dialog and its rectangle in root pixels. */
private data class DialogText(
    /** Text the node draws. */
    val text: String,
    /** Rectangle of the node in root pixels. */
    val bounds: Rect,
)

/** Drives the File details dialog through its open, slow-read, rebuild, close and level-update paths. */
@RunWith(RobolectricTestRunner::class)
@Config(qualifiers = COVER_LIGHT)
class FileDetailsOpenRestoreCloseWiringTest {
    /** Compose test rule that hosts each case's content in an empty activity. */
    @get:Rule
    val composeTestRule = createComposeRule()

    /** Application context that provides the cache file and resolver. */
    private val context: Application = ApplicationProvider.getApplicationContext()

    /** Invented provider registered for the slow-read cases. */
    private val provider: FileDetailsTestProvider = Robolectric.setupContentProvider(
        FileDetailsTestProvider::class.java,
        FILE_DETAILS_AUTHORITY,
    )

    /** Gates started by a case, all opened when it ends so no worker stays blocked. */
    private val gates: MutableList<CountDownLatch> = mutableListOf()

    /** Invalid audio file the reads open; the reader still answers its unreadable facts with Sound and File rows. */
    private lateinit var file: File

    /** Invented track whose address and path name the dialog. */
    private val track: Track = Track(
        uri = "content://$FILE_DETAILS_AUTHORITY/document/$TRACK_FILE_NAME",
        displayPath = "$TRACK_FOLDER/$TRACK_FILE_NAME",
    )

    @Before
    fun setUp() {
        gates.clear()
        loadPlayerLibrary()
        file = File(context.cacheDir, "file-details-wiring.bin")
        file.writeText("not an audio file")
        provider.targetFile = file
        provider.openGate = null
        LimitedProviderCalls.limitMs = READ_LIMIT_MS
    }

    @After
    fun tearDown() {
        gates.forEach { gate -> gate.countDown() }
        provider.openGate = null
        provider.targetFile = null
        LimitedProviderCalls.resetForTests()
        file.delete()
    }

    /** Makes a gate this case can wait on or open; [tearDown] opens it if the case leaves early. */
    private fun gate(): CountDownLatch = CountDownLatch(1).also { gate -> gates.add(gate) }

    /** Number of nodes showing [text] as drawn text or as a spoken description. */
    private fun countShown(text: String): Int = composeTestRule
        .onAllNodes(
            hasText(text, substring = true) or hasContentDescription(text, substring = true),
            useUnmergedTree = true,
        )
        .fetchSemanticsNodes()
        .size

    /** Waits until some node shows [text] as drawn text or as a spoken description. */
    private fun waitForText(text: String) {
        composeTestRule.waitUntil(timeoutMillis = WAIT_LIMIT_MS) { countShown(text) > 0 }
    }

    /** Waits until no node shows [text] as drawn text or as a spoken description. */
    private fun waitForNoText(text: String) {
        composeTestRule.waitUntil(timeoutMillis = WAIT_LIMIT_MS) { countShown(text) == 0 }
    }

    /** Every visible drawn text or spoken description and its bounds, in reading order. */
    private fun dialogTexts(): List<DialogText> = composeTestRule
        .onAllNodes(
            SemanticsMatcher("carries text or description") { node ->
                node.config.getOrNull(SemanticsProperties.Text)?.isNotEmpty() == true ||
                    node.config.getOrNull(SemanticsProperties.ContentDescription)?.isNotEmpty() == true
            },
            useUnmergedTree = true,
        )
        .fetchSemanticsNodes()
        .mapNotNull { node ->
            /** Drawn text lines, or the spoken descriptions joined when no text is drawn. */
            val text: String = node.config.getOrNull(SemanticsProperties.Text)
                ?.joinToString(separator = "") { item -> item.text }
                .orEmpty()
                .ifEmpty {
                    node.config.getOrNull(SemanticsProperties.ContentDescription)
                        ?.joinToString(separator = " ")
                        .orEmpty()
                }
            if (text.isEmpty() || node.boundsInRoot.width <= 0f || node.boundsInRoot.height <= 0f) {
                null
            } else {
                DialogText(text = text, bounds = node.boundsInRoot)
            }
        }
        .sortedWith(compareBy<DialogText> { item -> item.bounds.top }.thenBy { item -> item.bounds.left })

    /** Lets composition, effects and snapshot collectors run for a few frames. */
    private fun settleFrames() {
        repeat(times = 5) {
            composeTestRule.mainClock.advanceTimeByFrame()
            Thread.sleep(10L)
            composeTestRule.waitForIdle()
        }
    }

    /** Scrolls the dialog's list down by a finger once its first effects have settled. */
    private fun scrollList() {
        settleFrames()
        composeTestRule.onNodeWithTag("short-fold", useUnmergedTree = true)
            .performTouchInput { swipeUp() }
        settleFrames()
    }

    /** Visible rows without the fixed title, file name, folder, card group and Close. */
    private fun rowTexts(): List<DialogText> {
        /** Texts outside the scrolling rows. */
        val fixed = setOf("File details", TRACK_FILE_NAME, TRACK_FOLDER, "Close", CLOSE_DESCRIPTION)
        return dialogTexts().filter { item ->
            item.text !in fixed &&
                !item.text.contains("File details") &&
                !item.text.contains(CLOSE_DESCRIPTION)
        }
    }

    /** Height in pixels of the generated card. */
    private fun dialogHeight(): Float = composeTestRule
        .onNodeWithTag(CARD_TAG, useUnmergedTree = true)
        .fetchSemanticsNode()
        .boundsInRoot
        .height

    /** Presses the generated Close button through its spoken name. */
    private fun clickClose() {
        composeTestRule.onNodeWithContentDescription(CLOSE_DESCRIPTION, useUnmergedTree = true).performClick()
    }

    /** Whether the generated Close focus stop holds the keyboard. */
    private fun closeHasFocus(): Boolean = composeTestRule.onNodeWithTag(CLOSE_TAG, useUnmergedTree = true)
        .fetchSemanticsNode().config.getOrNull(SemanticsProperties.Focused) == true


    /** Shows the dialog over the invented track, handing in the optional test doors. */
    private fun showDialog(
        measure: TrackMeasure? = null,
        beforeRowsPrepared: suspend () -> Unit = {},
        onInfoRead: (TrackFileInfo) -> Unit = {},
    ) {
        composeTestRule.setContent {
            playerTheme {
                fileDetailsDialog(
                    track = track,
                    measure = measure,
                    crease = FLAT_CREASE,
                    beforeRowsPrepared = beforeRowsPrepared,
                    onInfoRead = onInfoRead,
                ) { }
            }
        }
    }

    /** Shows the dialog with Close wired to take it out of composition, as the host does. */
    private fun showClosableDialog(
        beforeRowsPrepared: suspend () -> Unit = {},
        onInfoRead: (TrackFileInfo) -> Unit = {},
    ) {
        /** Whether the case still shows the dialog. */
        val open = mutableStateOf(true)
        composeTestRule.setContent {
            playerTheme {
                if (open.value) {
                    fileDetailsDialog(
                        track = track,
                        measure = null,
                        crease = FLAT_CREASE,
                        beforeRowsPrepared = beforeRowsPrepared,
                        onInfoRead = onInfoRead,
                    ) { open.value = false }
                }
            }
        }
    }

    /** Asserts both visible row lists hold the same texts at the same places. */
    private fun assertSamePlaces(before: List<DialogText>, after: List<DialogText>, message: String) {
        assertEquals("$message: row count\nbefore=$before\nafter=$after", before.size, after.size)
        before.indices.forEach { index ->
            assertEquals("$message: row $index text", before[index].text, after[index].text)
            assertEquals("$message: row $index top", before[index].bounds.top, after[index].bounds.top, PLACE_SLACK_PX)
            assertEquals("$message: row $index left", before[index].bounds.left, after[index].bounds.left, PLACE_SLACK_PX)
        }
    }

    /** A quick read opens only when its rows stand, with no reading line at the first dialog frame. */
    @Test(timeout = CASE_LIMIT_MS)
    fun aQuickReadOpensOnlyWhenItsRowsStand() {
        /** Gate the row preparation waits at while the case inspects the first frames. */
        val rowsGate: CountDownLatch = gate()
        /** Counts down when row preparation begins. */
        val rowsEntered: CountDownLatch = gate()
        /** Counts down when the read hands its facts to the observer. */
        val readSeen: CountDownLatch = CountDownLatch(1)
        /** Whether the read produced facts before a possible cancellation. */
        val readHadFacts = AtomicBoolean(false)
        composeTestRule.mainClock.autoAdvance = false
        showDialog(
            beforeRowsPrepared = {
                rowsEntered.countDown()
                rowsGate.await()
            },
            onInfoRead = { read ->
                readHadFacts.set(read.hasFacts())
                readSeen.countDown()
            },
        )
        composeTestRule.mainClock.advanceTimeByFrame()
        assertTrue("the read answered", readSeen.await(WAIT_LIMIT_MS, TimeUnit.MILLISECONDS))
        // Pump a few frames under the short wait so the answered read and its row preparation can start.
        var frames = 0
        while (rowsEntered.count > 0L && frames < 5) {
            composeTestRule.mainClock.advanceTimeByFrame()
            Thread.sleep(10L)
            frames += 1
        }
        assertTrue("rows preparation started", rowsEntered.count == 0L)
        composeTestRule.mainClock.advanceTimeByFrame()
        // With the dialog opening on "answered" it stands now with the reading line; it must not.
        if (countShown("Close") > 0) {
            assertEquals("a standing dialog already shows its rows, not the reading line", 0, countShown(READING_TEXT))
            assertTrue("a standing dialog shows its rows", countShown("Sound") > 0)
        }
        composeTestRule.mainClock.autoAdvance = true
        rowsGate.countDown()
        waitForText("Close")
        assertEquals("the first dialog frame has no reading line", 0, countShown(READING_TEXT))
        assertTrue("its Sound heading stands", countShown("Sound") > 0)
        assertTrue("its facts stand", countShown("Format") > 0)
        assertTrue("the read produced facts", readHadFacts.get())
        /** The generated card group and its spoken song description. */
        val card = composeTestRule.onNodeWithTag(CARD_TAG, useUnmergedTree = true)
            .fetchSemanticsNode()
        /** Spoken descriptions of the card group. */
        val cardSpoken = card.config.getOrNull(SemanticsProperties.ContentDescription).orEmpty()
        assertTrue("the card is a group named File details: $cardSpoken", cardSpoken.contains("File details"))
        assertTrue("the card describes the song: $cardSpoken", cardSpoken.contains(TRACK_FILE_NAME))
        /** The generated Close focus stop a screen reader meets. */
        val close = composeTestRule.onNodeWithTag(CLOSE_TAG, useUnmergedTree = true)
            .fetchSemanticsNode()
        assertEquals(
            "the Close button carries its spoken name",
            listOf(CLOSE_DESCRIPTION),
            close.config.getOrNull(SemanticsProperties.ContentDescription),
        )
        assertEquals(
            "the Close button is a button",
            androidx.compose.ui.semantics.Role.Button,
            close.config.getOrNull(SemanticsProperties.Role),
        )
    }

    /** A read longer than the short wait opens tall with the reading line, then rows replace it at the same height. */
    @Test(timeout = CASE_LIMIT_MS)
    fun aReadLongerThanTheWaitOpensTallAndKeepsItsHeight() {
        /** Gate the provider's open waits at until the slow dialog has opened. */
        val readGate: CountDownLatch = gate()
        provider.openGate = readGate
        /** Counts down when the read hands its facts to the observer. */
        val readSeen: CountDownLatch = CountDownLatch(1)
        showDialog(onInfoRead = { readSeen.countDown() })
        waitForText(READING_TEXT)
        assertTrue("the dialog stands with Close", countShown("Close") > 0)
        composeTestRule.waitUntil(timeoutMillis = WAIT_LIMIT_MS) { closeHasFocus() }
        /** Height of the tall dialog while the read is still under way. */
        val tallHeight: Float = dialogHeight()
        /** Whole display height in pixels, to show the dialog really opened tall. */
        val windowHeight: Int = context.resources.displayMetrics.heightPixels
        assertTrue("the dialog opened tall", tallHeight >= windowHeight * TALL_FRACTION)
        readGate.countDown()
        assertTrue("the slow read answered", readSeen.await(WAIT_LIMIT_MS, TimeUnit.MILLISECONDS))
        waitForText("Sound")
        waitForNoText(READING_TEXT)
        assertTrue("its facts stand", countShown("Format") > 0)
        assertTrue("Close keeps the keyboard after the rows arrive", closeHasFocus())
        /** Height after rows replaced the reading line. */
        val rowsHeight: Float = dialogHeight()
        assertEquals("the surface keeps its height when rows replace the reading line", tallHeight, rowsHeight, HEIGHT_SLACK_PX)
    }

    /** A read still held after the wait opens tall with the reading line, not before the wait ends. */
    @Test(timeout = CASE_LIMIT_MS)
    fun aSlowReadOpensTallOnlyAfterTheWaitEnds() {
        /** Gate the provider's open waits at until the case ends. */
        val readGate: CountDownLatch = gate()
        provider.openGate = readGate
        composeTestRule.mainClock.autoAdvance = false
        showDialog()
        composeTestRule.mainClock.advanceTimeBy(FILE_DETAILS_OPEN_WAIT_MS - 10L)
        assertEquals("no dialog stands before the wait ends", 0, countShown("Close"))
        assertEquals("no reading line stands before the wait ends", 0, countShown(READING_TEXT))
        composeTestRule.mainClock.advanceTimeBy(30L)
        assertTrue("the reading line stands after the wait ends", countShown(READING_TEXT) > 0)
        assertTrue("the tall dialog stands with Close", countShown("Close") > 0)
        composeTestRule.mainClock.autoAdvance = true
        readGate.countDown()
    }

    /** After a rebuild the rows are ready before the saved list place is restored, so the same row stays on top. */
    @Test(timeout = CASE_LIMIT_MS)
    @Config(qualifiers = SHORT_WINDOW)
    fun aFoldRebuildKeepsTheSameRowOnTop() {
        /** Gate the restored composition's row preparation waits at until the saved-place effect would run. */
        val restoreGate: CountDownLatch = gate()
        /** Counts down when the restored composition's row preparation begins. */
        val restoreEntered: CountDownLatch = gate()
        /** Whether the case is in the restored composition, where row preparation is held. */
        val holdRows = AtomicBoolean(false)
        /** Tester that saves and restores the dialog's saveable state like a fold rebuild. */
        val restoration = StateRestorationTester(composeTestRule)
        restoration.setContent {
            playerTheme {
                fileDetailsDialog(
                    track = track,
                    measure = null,
                    crease = FLAT_CREASE,
                    beforeRowsPrepared = {
                        if (holdRows.get()) {
                            restoreEntered.countDown()
                            restoreGate.await()
                        }
                    },
                ) { }
            }
        }
        waitForText("Sound")
        scrollList()
        /** Visible rows and their places before the rebuild. */
        val before: List<DialogText> = rowTexts()
        holdRows.set(true)
        restoration.emulateSavedInstanceStateRestore()
        composeTestRule.waitUntil(timeoutMillis = WAIT_LIMIT_MS) { restoreEntered.count == 0L }
        // While rows are held, a rebuild that restores the place too early would settle on the reading-line list.
        settleFrames()
        restoreGate.countDown()
        composeTestRule.waitUntil(timeoutMillis = WAIT_LIMIT_MS) {
            countShown("Close") > 0 && countShown(READING_TEXT) == 0
        }
        composeTestRule.waitForIdle()
        /** Visible rows and their places after the rebuild. */
        val after: List<DialogText> = rowTexts()
        assertSamePlaces(before, after, "the same row stays on top over a rebuild")
    }

    /** Closing the dialog while the read is under way closes the facts when the late answer arrives. */
    @Test(timeout = CASE_LIMIT_MS)
    fun closingWhileTheReadIsUnderWayClosesTheFacts() {
        /** Gate the provider's open waits at until the dialog has been dismissed. */
        val readGate: CountDownLatch = gate()
        provider.openGate = readGate
        /** Facts the read produced, captured before the cancelled handoff releases them. */
        val captured = AtomicReference<TrackFileInfo?>()
        /** Whether the read had a live facts object when it answered. */
        val readHadFacts = AtomicBoolean(false)
        /** Counts down when the read hands its facts to the observer. */
        val readSeen: CountDownLatch = CountDownLatch(1)
        showClosableDialog(
            onInfoRead = { read ->
                captured.set(read)
                readHadFacts.set(read.hasFacts())
                readSeen.countDown()
            },
        )
        waitForText(READING_TEXT)
        clickClose()
        waitForNoText("Close")
        readGate.countDown()
        assertTrue("the late read answered", readSeen.await(WAIT_LIMIT_MS, TimeUnit.MILLISECONDS))
        composeTestRule.waitUntil(timeoutMillis = WAIT_LIMIT_MS) {
            captured.get()?.hasFacts() == false
        }
        /** Facts object the cancelled read returned. */
        val info: TrackFileInfo = captured.get()!!
        assertTrue("the read had a facts object to close", readHadFacts.get())
        assertTrue("the dialog closed its facts object", !info.hasFacts())
        assertTrue("rows after close are empty", fileDetailRows(info, measure = null).isEmpty())
        composeTestRule.waitForIdle()
    }

    /** Closing the dialog while rows are under way closes the facts and the late row pass reads no closed handle. */
    @Test(timeout = CASE_LIMIT_MS)
    fun closingWhileTheRowsAreUnderWayClosesTheFacts() {
        /** Gate the row preparation waits at until the dialog has been dismissed. */
        val rowsGate: CountDownLatch = gate()
        /** Counts down when row preparation begins. */
        val rowsEntered: CountDownLatch = gate()
        /** Counts down after the released row preparation passed its gate. */
        val rowsPassed: CountDownLatch = gate()
        /** Facts the read produced. */
        val captured = AtomicReference<TrackFileInfo?>()
        /** Whether the read had a live facts object when it answered. */
        val readHadFacts = AtomicBoolean(false)
        showClosableDialog(
            beforeRowsPrepared = {
                rowsEntered.countDown()
                rowsGate.await()
                rowsPassed.countDown()
            },
            onInfoRead = { read ->
                captured.set(read)
                readHadFacts.set(read.hasFacts())
            },
        )
        composeTestRule.waitUntil(timeoutMillis = WAIT_LIMIT_MS) { rowsEntered.count == 0L }
        waitForText(READING_TEXT)
        clickClose()
        waitForNoText("Close")
        composeTestRule.waitUntil(timeoutMillis = WAIT_LIMIT_MS) { captured.get()?.hasFacts() == false }
        rowsGate.countDown()
        assertTrue("the row pass passed its gate", rowsPassed.await(WAIT_LIMIT_MS, TimeUnit.MILLISECONDS))
        Thread.sleep(100L)
        composeTestRule.waitForIdle()
        /** Facts object the dialog read and disposed. */
        val info: TrackFileInfo = captured.get()!!
        assertTrue("the read had a facts object to close", readHadFacts.get())
        assertTrue("the dialog closed its facts object", !info.hasFacts())
        assertTrue("rows after close are empty", fileDetailRows(info, measure = null).isEmpty())
    }

    /** A level arriving while the dialog is open changes only its two values and keeps the list place. */
    @Test(timeout = CASE_LIMIT_MS)
    @Config(qualifiers = SHORT_WINDOW)
    fun aLevelArrivingWhileOpenChangesOnlyItsValuesAndKeepsThePlace() {
        /** Measure the dialog starts with. */
        val measure = mutableStateOf(
            TrackMeasure(durationSec = 84.0, peakDbtp = -0.4, peakExact = true),
        )
        composeTestRule.setContent {
            playerTheme {
                fileDetailsDialog(
                    track = track,
                    measure = measure.value,
                    crease = FLAT_CREASE,
                ) { }
            }
        }
        waitForText("Sound")
        scrollList()
        /** Peak text before the level arrives. */
        val oldPeak: String = fileDetailsTruePeakText(measure.value)
        /** Playback level text before the level arrives. */
        val oldLevel: String = playbackLevelText(measure.value)
        assertTrue("the true peak stands before the update", countShown(oldPeak) > 0)
        assertTrue("the playback level stands before the update", countShown(oldLevel) > 0)
        /** All visible dialog texts and places before the level arrives. */
        val beforeTexts: List<DialogText> = rowTexts()
        /** Measure after the true peak reading arrives. */
        val updated = measure.value.copy(peakDbtp = -3.0)
        measure.value = updated
        /** Peak text after the level arrives. */
        val newPeak: String = fileDetailsTruePeakText(updated)
        /** Playback level text after the level arrives. */
        val newLevel: String = playbackLevelText(updated)
        composeTestRule.waitUntil(timeoutMillis = WAIT_LIMIT_MS) {
            countShown(oldPeak) == 0 &&
                countShown(oldLevel) == 0 &&
                countShown(newPeak) > 0 &&
                countShown(newLevel) > 0
        }
        composeTestRule.waitForIdle()
        /** All visible dialog texts and places after the level arrives. */
        val afterTexts: List<DialogText> = rowTexts()
        /** Rows other than the two changed values before the update. */
        val beforeOthers: List<DialogText> = beforeTexts.filter { item ->
            !item.text.contains(oldPeak) && !item.text.contains(oldLevel)
        }
        /** Rows other than the two changed values after the update. */
        val afterOthers: List<DialogText> = afterTexts.filter { item ->
            !item.text.contains(newPeak) && !item.text.contains(newLevel)
        }
        assertSamePlaces(beforeOthers, afterOthers, "only the level's two values changed")
        assertTrue("the true peak changed", oldPeak != newPeak)
        assertTrue("the playback level changed", oldLevel != newLevel)
    }

}

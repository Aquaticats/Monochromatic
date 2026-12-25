// The message about a track that never opened comes only after the chosen folder was asked whether it is still there,
// off the main thread. A provider that is slow to answer holds it back, here for as long as the case likes.
package dev.monochromatic.musicplayer.wiring

import android.app.Application
import android.content.ContentProvider
import android.content.ContentValues
import android.content.Intent
import android.database.Cursor
import android.database.MatrixCursor
import android.net.Uri
import android.provider.DocumentsContract
import androidx.compose.ui.geometry.Rect
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onAllNodesWithTag
import androidx.compose.ui.test.onAllNodesWithText
import androidx.test.core.app.ApplicationProvider
import dev.monochromatic.musicplayer.FeedbackHostState
import dev.monochromatic.musicplayer.HeldOpenEngine
import dev.monochromatic.musicplayer.LibraryRoot
import dev.monochromatic.musicplayer.LimitedProviderCalls
import dev.monochromatic.musicplayer.PlayerController
import dev.monochromatic.musicplayer.Track
import dev.monochromatic.musicplayer.core.TRACK_LOAD_ERROR_ID
import dev.monochromatic.musicplayer.feedbackPartTag
import dev.monochromatic.musicplayer.playerHost
import dev.monochromatic.musicplayer.playerTheme
import java.util.concurrent.CountDownLatch
import java.util.concurrent.TimeUnit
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
import org.robolectric.annotation.GraphicsMode

/** Authority of the stand-in provider. */
private const val HELD_AUTHORITY: String = "test.held.documents"

/** Name of the row whose file fails to open. */
private const val FAILED_ROW: String = "Pz silent"

/** Real time a message that was let go is given to show itself. */
private const val LATE_MESSAGE_WINDOW_MS: Long = 1_000L

/** Real time between two frames while that window passes. */
private const val FRAME_PAUSE_MS: Long = 10L

/** A folder provider that answers nothing until the case lets it, and then with no rows. */
private class HeldFolderProvider : ContentProvider() {
    val asked: CountDownLatch = CountDownLatch(1)

    val release: CountDownLatch = CountDownLatch(1)

    override fun onCreate(): Boolean = true

    override fun query(
        uri: Uri,
        projection: Array<out String>?,
        selection: String?,
        selectionArgs: Array<out String>?,
        sortOrder: String?,
    ): Cursor {
        asked.countDown()
        release.await(WAIT_LIMIT_MS, TimeUnit.MILLISECONDS)
        // No rows. The tap's failure is a timed-out one, whose message names the track and no folder either way.
        return MatrixCursor(projection.orEmpty())
    }

    override fun getType(uri: Uri): String? = null

    override fun insert(uri: Uri, values: ContentValues?): Uri? = null

    override fun delete(uri: Uri, selection: String?, selectionArgs: Array<out String>?): Int = 0

    override fun update(uri: Uri, values: ContentValues?, selection: String?, selectionArgs: Array<out String>?): Int = 0
}

@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(qualifiers = "w411dp-h891dp-xxhdpi")
class LateLoadFailureMessageWiringTest {
    @get:Rule
    val composeTestRule = createComposeRule()

    private val app: Application = ApplicationProvider.getApplicationContext()

    private val tree: Uri = DocumentsContract.buildTreeDocumentUri(HELD_AUTHORITY, "music:Card Album")

    private val engine = HeldOpenEngine()

    private val controller = PlayerController(engine)

    private lateinit var provider: HeldFolderProvider

    @Before
    fun chooseTheFolder() {
        provider = Robolectric.setupContentProvider(HeldFolderProvider::class.java, HELD_AUTHORITY)
        LibraryRoot.save(app, tree)
        app.contentResolver.takePersistableUriPermission(tree, Intent.FLAG_GRANT_READ_URI_PERMISSION)
        LimitedProviderCalls.limitMs = WAIT_LIMIT_MS
    }

    @After
    fun putBack() {
        provider.release.countDown()
        LimitedProviderCalls.resetForTests()
        LibraryRoot.clear(app)
    }

    /** A tapped row failed with nothing loaded, and the host is still asking the folder before it words that. */
    private fun showFailureStillBeingWorded() {
        engine.holdsFromSilence = true
        controller.openLibrary(
            listOf(
                Track(uri = "$tree/document/a", displayPath = "Alpha/Playing.mp3"),
                Track(uri = "$tree/document/b", displayPath = "Alpha/$FAILED_ROW.mp3"),
            ),
        )
        controller.activateRow(1, autoPlayOnSelect = true)
        engine.fail()
        composeTestRule.setContent {
            playerTheme {
                playerHost(controller = controller, feedback = FeedbackHostState(), onChooseFolder = { })
            }
        }
        composeTestRule.waitForIdle()
        assertTrue("the folder was not asked", provider.asked.await(WAIT_LIMIT_MS, TimeUnit.MILLISECONDS))
        assertEquals("the message did not wait for the folder", false, messageShown())
    }

    private fun messageShown(): Boolean = composeTestRule
        .onAllNodesWithTag(feedbackPartTag(TRACK_LOAD_ERROR_ID), useUnmergedTree = true)
        .fetchSemanticsNodes()
        .isNotEmpty()

    /** Every text that holds the failed row's name, a message's included. */
    private fun textsNamingTheRow(): List<Rect> = composeTestRule
        .onAllNodesWithText(FAILED_ROW, substring = true, useUnmergedTree = true)
        .fetchSemanticsNodes()
        .map { node -> node.boundsInRoot }

    /** Plays frames while real time passes, for what was let go on another thread to arrive. */
    private fun playFramesForTheWindow() {
        val end: Long = System.nanoTime() + TimeUnit.MILLISECONDS.toNanos(LATE_MESSAGE_WINDOW_MS)
        while (System.nanoTime() < end) {
            composeTestRule.mainClock.advanceTimeByFrame()
            Thread.sleep(FRAME_PAUSE_MS)
        }
    }

    @Test(timeout = CASE_LIMIT_MS)
    fun aFailureWordedAfterPlayWasPressedAgainIsNotShown() {
        showFailureStillBeingWorded()
        val textsBefore: List<Rect> = textsNamingTheRow()
        composeTestRule.mainClock.autoAdvance = false
        composeTestRule.runOnUiThread { controller.togglePlay() }
        provider.release.countDown()
        playFramesForTheWindow()
        assertEquals("texts naming the row", textsBefore, textsNamingTheRow())
        assertEquals("the failed attempt's message came over the new one", false, messageShown())
    }

    /** Temporary diagnosis: the old test's comparison with the message come before the rows are read. */
    @Test(timeout = CASE_LIMIT_MS)
    fun diagnosisTheMessageComesEarly() {
        showFailureStillBeingWorded()
        composeTestRule.mainClock.autoAdvance = false
        provider.release.countDown()
        playFramesForTheWindow()
        val textsBefore: List<Rect> = textsNamingTheRow()
        println("DIAGNOSIS early: $textsBefore")
        composeTestRule.runOnUiThread { controller.togglePlay() }
        playFramesForTheWindow()
        println("DIAGNOSIS early after: ${textsNamingTheRow()}")
        assertEquals("the row moved", textsBefore, textsNamingTheRow())
    }

    /** The control: the same held message does arrive when nothing was asked since. */
    @Test(timeout = CASE_LIMIT_MS)
    fun aFailureWordedLateIsStillShownWhenNothingWasAskedSince() {
        showFailureStillBeingWorded()
        composeTestRule.mainClock.autoAdvance = false
        provider.release.countDown()
        playFramesForTheWindow()
        assertEquals(true, messageShown())
    }
}

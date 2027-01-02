// The second lines of the track rows stay while a chosen folder that comes back is read again: what is known about a
// track does not go away and come back.
package dev.monochromatic.musicplayer

import android.content.Context
import android.content.Intent
import android.net.Uri
import android.provider.DocumentsContract
import androidx.compose.ui.semantics.SemanticsActions
import androidx.compose.ui.semantics.SemanticsNode
import androidx.compose.ui.semantics.getOrNull
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onAllNodesWithTag
import androidx.compose.ui.text.TextLayoutResult
import androidx.test.core.app.ApplicationProvider
import dev.monochromatic.musicplayer.core.FolderWalkResult
import dev.monochromatic.musicplayer.core.TemplateKind
import dev.monochromatic.musicplayer.core.libraryDisplayName
import java.util.concurrent.CountDownLatch
import java.util.concurrent.LinkedBlockingQueue
import java.util.concurrent.Semaphore
import java.util.concurrent.TimeUnit
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.launch
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

/** Longest wait for the screen or the folder, and for the whole case. */
private const val WAIT_MS: Long = 10_000L

private const val CASE_MS: Long = 90_000L

/** Frames looked at after the folder is back. */
private const val FRAMES_AFTER: Int = 30

/** How many tasks the input and output dispatcher runs at once. */
private const val IO_THREADS: Int = 64

/** What every row's second line holds once the folder's levels are known. */
private const val LINE_UNIT: String = "dBTP"

/** Test tag of a song row's drawn second line in the generated list. */
private const val SUPPORTING_TEXT_TAG: String = "supporting-text"

private const val TRACKS: Int = 3

/** The line's level for a peak amplitude of a quarter: twenty times its base ten logarithm, in decibels. */
private const val NEW_PEAK: String = "12.0 dBTP"

/** A folder that answers its opening with a level for every track, and then nothing until it is closed. */
private class AnsweringFolder(private val answer: MusicFolderAnswer.Opened, private val root: String) :
    MusicFolderFacade {
    private val answers: LinkedBlockingQueue<Any> = LinkedBlockingQueue(listOf<Any>(answer))

    override fun start() = Unit

    override fun nextEvent(): MusicFolderAnswer? = answers.take() as? MusicFolderAnswer

    override fun look(walk: FolderWalkResult) = Unit

    override fun trackUriOf(path: String): String = "$root/document/$path"

    override fun keepPlace(trackUri: String, positionSecs: Double, writtenAtNanos: Long) = Unit

    override fun close() {
        answers.put(Unit)
    }
}

@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(qualifiers = "w411dp-h891dp-xxhdpi")
class LevelsStayOverFolderReturnTest {
    @get:Rule
    val composeTestRule = createComposeRule()

    private val context: Context = ApplicationProvider.getApplicationContext()

    private val tree: Uri =
        DocumentsContract.buildTreeDocumentUri("com.android.externalstorage.documents", "0000-0000:Music")

    private val folder: String = tree.toString()

    private val controller = PlayerController(ReportingAudioEngine())

    /** One permit for each time the folder told of changed tracks. */
    private val told = Semaphore(0)

    private val names: List<String> = (1..TRACKS).map { number -> "Track $number.flac" }

    private val opened = MusicFolderAnswer.Opened(
        paths = names,
        levels = names.map { name -> MusicFolderLevel(path = name, gain = 0.5f, kind = 2, peak = 0.5f) },
        seconds = names.associateWith { 100.0 },
    )

    private val owner: MusicFolderOwner = MusicFolderOwner(
        facadeFor = { _ -> AnsweringFolder(opened, folder) },
        gains = object : MusicFolderGains {
            override fun set(levels: List<Pair<String, MusicFolderLevel>>) = Unit

            override fun forget(uris: List<String>) = Unit
        },
        writes = object : MusicFolderWrites {
            override fun switched(folder: String?) = Unit

            override fun failed(folder: String, report: MusicFolderWriteFailureReport) = Unit

            override fun worked(folder: String) = Unit
        },
        control = { task -> task.run() },
        known = MusicFolderKnownLevels(later = { action -> action() }),
    )

    @After
    fun putBack() {
        owner.follow { null }
        MusicFolderProcessOwner.replaceForTests(null)
        LibraryRoot.clear(context)
        MeasureInvalidation.take()
    }

    private fun linesShown(): Int = shownWith(LINE_UNIT)

    /**
     * Rows whose drawn second line holds [text]. A song row says one name now and its drawn texts are no longer
     * texts of their own in the semantics tree, so the count reads each drawn `supporting-text` node's own
     * layout instead of searching for a text node.
     */
    private fun shownWith(text: String): Int = composeTestRule
        .onAllNodesWithTag(SUPPORTING_TEXT_TAG, useUnmergedTree = true)
        .fetchSemanticsNodes()
        .count { node -> node.layoutInfo.isPlaced && drawnTextOf(node).contains(text) }

    /** The characters a drawn text node lays out, or empty when it reports no layout. */
    private fun drawnTextOf(node: SemanticsNode): String {
        /** Results the node's layout action fills. */
        val results: MutableList<TextLayoutResult> = mutableListOf()
        /** The node's layout action, which every generated measured text reports. */
        val action = node.config.getOrNull(SemanticsActions.GetTextLayoutResult)?.action ?: return ""
        if (!action.invoke(results)) {
            return ""
        }
        return results.firstOrNull()?.layoutInput?.text?.text.orEmpty()
    }

    /** Opens the folder in the player and waits until every row shows the level the folder answered with. */
    private fun showTheFolder() {
        SessionStore.saveTemplate(context, TemplateKind.TRACK_ROWS, "\$mi(peak)\$")
        LibraryRoot.save(context, tree)
        context.contentResolver.takePersistableUriPermission(tree, Intent.FLAG_GRANT_READ_URI_PERMISSION)
        owner.known.changed = { uris ->
            MeasureInvalidation.report(uris)
            told.release()
        }
        MusicFolderProcessOwner.replaceForTests(owner)
        composeTestRule.setContent {
            playerTheme {
                playerHost(
                    controller = controller,
                    feedback = FeedbackHostState(),
                    onChooseFolder = { },
                    firstRunMessage = null,
                    libraryName = libraryDisplayName(folder),
                    folderOpen = true,
                )
            }
        }
        composeTestRule.runOnIdle {
            owner.follow { folder }
            controller.openLibrary(names.map { name -> Track(uri = "$folder/document/$name", displayPath = name) })
        }
        assertTrue("the folder never answered", told.tryAcquire(WAIT_MS, TimeUnit.MILLISECONDS))
        composeTestRule.waitUntil(WAIT_MS) { linesShown() == TRACKS && MeasureInvalidation.pending.isEmpty() }
        composeTestRule.waitForIdle()
    }

    @Test(timeout = CASE_MS)
    fun aLevelMeasuredAgainTakesThePlaceOfTheShownOne() {
        showTheFolder()
        composeTestRule.runOnIdle {
            owner.known.answered(
                folder,
                mapOf("$folder/document/${names.first()}" to KnownTrack(peak = 0.25f, gain = 0.5f, kind = 2, seconds = 100.0)),
                gone = emptyList(),
                looked = false,
                failed = false,
                worked = true,
            )
        }
        composeTestRule.waitForIdle()
        composeTestRule.waitUntil(WAIT_MS) { MeasureInvalidation.pending.isEmpty() && shownWith(NEW_PEAK) == 1 }
        assertEquals("rows with a second line", TRACKS, linesShown())
    }

    @Test(timeout = CASE_MS)
    fun theSecondLinesStayWhileTheReturnedFolderIsReadAgain() {
        showTheFolder()
        composeTestRule.mainClock.autoAdvance = false
        // Reading a page happens on the input and output threads. Holding all of them shows every frame the window
        // draws while the folder is being read again, however fast this machine reads.
        val release = CountDownLatch(1)
        val busy = CoroutineScope(Dispatchers.IO)
        val held = CountDownLatch(IO_THREADS)
        repeat(IO_THREADS) {
            busy.launch {
                held.countDown()
                release.await()
            }
        }
        assertTrue("the threads were not held", held.await(WAIT_MS, TimeUnit.MILLISECONDS))
        // The card goes and comes back: the folder is left, then opened afresh, and tells of every track again.
        composeTestRule.runOnUiThread {
            owner.follow { null }
            owner.follow { folder }
        }
        assertTrue("the returned folder never answered", told.tryAcquire(WAIT_MS, TimeUnit.MILLISECONDS))
        val shown: MutableList<Int> = mutableListOf()
        for (frame in 0 until FRAMES_AFTER) {
            composeTestRule.mainClock.advanceTimeByFrame()
            shown += linesShown()
        }
        release.countDown()
        composeTestRule.mainClock.autoAdvance = true
        composeTestRule.waitUntil(WAIT_MS) { MeasureInvalidation.pending.isEmpty() && linesShown() == TRACKS }
        assertEquals("rows with a second line, frame by frame", List(FRAMES_AFTER) { TRACKS }, shown)
    }
}

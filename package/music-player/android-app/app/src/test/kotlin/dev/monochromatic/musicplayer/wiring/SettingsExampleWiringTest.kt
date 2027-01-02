// Wiring cases of the Settings examples over a chosen folder whose levels are already in its file: with another
// folder open, with one example known, with none known yet and then measured while Settings are open, and after
// the library replaces the two songs.

// What:     `package ...wiring` groups the Robolectric Compose tests, which share the fixtures of this package.
// Why:      The cases drive the real player host and read the texts it draws.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer.wiring

// What:     Android imports bring in the context, URI, document contract and permission constants.
// Why:      The chosen folder is a real persisted tree grant that the measure read asks about.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Context, Uri } from "android";
// ```
import android.content.Context
import android.content.Intent
import android.net.Uri
import android.provider.DocumentsContract
import androidx.compose.material3.MaterialTheme
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.semantics.getOrNull
import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.hasClickAction
import androidx.compose.ui.test.hasContentDescription
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performScrollTo
import androidx.test.core.app.ApplicationProvider
// What:     The app's classes are the real host, controller, folder owner and level holders the cases drive.
// Why:      The cases stand in only for the folder's provider and the private cache's native calls.
//
// In TS you'd write (pseudocode):
// ```ts
// import { PlayerController, playerHost, MusicFolderOwner } from "dev/monochromatic/musicplayer";
// ```
import dev.monochromatic.musicplayer.FeedbackHostState
import dev.monochromatic.musicplayer.KnownTrack
import dev.monochromatic.musicplayer.LibraryRoot
import dev.monochromatic.musicplayer.MeasureInvalidation
import dev.monochromatic.musicplayer.MusicFolderAnswer
import dev.monochromatic.musicplayer.MusicFolderFacade
import dev.monochromatic.musicplayer.MusicFolderGains
import dev.monochromatic.musicplayer.MusicFolderKnownLevels
import dev.monochromatic.musicplayer.MusicFolderLevel
import dev.monochromatic.musicplayer.MusicFolderOwner
import dev.monochromatic.musicplayer.MusicFolderProcessOwner
import dev.monochromatic.musicplayer.MusicFolderWriteFailureReport
import dev.monochromatic.musicplayer.MusicFolderWrites
import dev.monochromatic.musicplayer.PlayerController
import dev.monochromatic.musicplayer.PrivateCacheCalls
import dev.monochromatic.musicplayer.ReportingAudioEngine
import dev.monochromatic.musicplayer.SessionStore
import dev.monochromatic.musicplayer.SweepProgress
import dev.monochromatic.musicplayer.Track
import dev.monochromatic.musicplayer.core.FolderWalkResult
import dev.monochromatic.musicplayer.core.TemplateKind
import dev.monochromatic.musicplayer.playerHost
import java.util.concurrent.LinkedBlockingQueue
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Rule
import org.junit.Test
import org.junit.rules.TestRule
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

// What:     `private const val PEAK_HALF` is the dBTP text of a peak amplitude of one half.
// Why:      A folder answer carries a linear peak, and the screen shows the decibels it converts to.
//
// In TS you'd write (pseudocode):
// ```ts
// const PEAK_HALF = "\u22126.0 dBTP";
// ```
private const val PEAK_HALF: String = "\u22126.0 dBTP"

// What:     `private const val PEAK_QUARTER` is the dBTP text of a peak amplitude of one quarter.
// Why:      A second known track needs a different peak so the case can tell the rows apart.
//
// In TS you'd write (pseudocode):
// ```ts
// const PEAK_QUARTER = "\u221212.0 dBTP";
// ```
private const val PEAK_QUARTER: String = "\u221212.0 dBTP"

// What:     `private const val SAMPLE_TITLE` is the stand-in title D138 keeps only for an empty library.
// Why:      A library with tracks must never draw it.
//
// In TS you'd write (pseudocode):
// ```ts
// const SAMPLE_TITLE = "Track title";
// ```
private const val SAMPLE_TITLE: String = "Track title"

// What:     `private const val SAMPLE_UNANALYSED` is the second stand-in title of an empty library.
// Why:      A library with tracks must never draw it.
//
// In TS you'd write (pseudocode):
// ```ts
// const SAMPLE_UNANALYSED = "Track not analyzed yet";
// ```
private const val SAMPLE_UNANALYSED: String = "Track not analyzed yet"

/** A folder that answers its opening with one answer and then nothing until it is closed. */
private class AnsweringFolder(private val answer: MusicFolderAnswer.Opened, private val root: String) :
    MusicFolderFacade {
    /** Answers waiting to be read; the closing unit ends the answer loop. */
    private val answers: LinkedBlockingQueue<Any> = LinkedBlockingQueue(listOf<Any>(answer))

    /** Opens no provider. */
    override fun start() = Unit

    /** Answers the opening once, then waits for the close. */
    override fun nextEvent(): MusicFolderAnswer? = answers.take() as? MusicFolderAnswer

    /** Ignores walks of this folder. */
    override fun look(walk: FolderWalkResult) = Unit

    /** Names each path below the tree by its document URI. */
    override fun trackUriOf(path: String): String = "$root/document/$path"

    /** Ignores the saved listening place. */
    override fun keepPlace(trackUri: String, positionSecs: Double, writtenAtNanos: Long) = Unit

    /** Ends the answer loop. */
    override fun close() {
        answers.put(Unit)
    }
}

// What:     `class SettingsExampleWiringTest` renders the real host over a chosen folder's levels.
// Why:      The screen must show the two examples' real lengths and peaks with another folder open, also when the
//           values arrive later or the library replaces the songs.
//
// In TS you'd write (pseudocode):
// ```ts
// describe("Settings examples wiring", () => { /* cases rendered with a test renderer */ });
// ```
@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(qualifiers = COVER_LIGHT)
class SettingsExampleWiringTest {
    /** Compose test rule that hosts each case's content in an empty activity. */
    @get:Rule
    val composeTestRule = createComposeRule()

    /**
     * What:     The cleanup rule that wraps [composeTestRule] and puts the owner, stand-ins and stored folder back
     *           after the composition has stopped.
     * Why:      a page read still in the host's background when the case ends would otherwise call the native library
     *           after the stand-ins were restored, which the host test lacks.
     *
     * In TS you'd write (pseudocode):
     * ```ts
     * const cleanupAfterHost = cleanupAfterHostStops(() => { /* reset owner, stand-ins and folder */ });
     * ```
     */
    @get:Rule(order = HOST_CLEANUP_RULE_ORDER)
    val cleanupAfterHost: TestRule = cleanupAfterHostStops {
        owner?.follow { null }
        owner = null
        MusicFolderProcessOwner.replaceForTests(null)
        LibraryRoot.clear(context)
        MeasureInvalidation.take()
        PrivateCacheCalls.resetForTests()
    }

    /** Application context that the host reads the folder grant and settings through. */
    private val context: Context = ApplicationProvider.getApplicationContext()

    /** Tree URI of the invented chosen folder. */
    private val tree: Uri =
        DocumentsContract.buildTreeDocumentUri("com.android.externalstorage.documents", "0000-0000:Music")

    /** Folder string the owner and the measure read compare against. */
    private val folder: String = tree.toString()

    /** Controller over a test engine, so no native audio library is involved. */
    private val controller = PlayerController(ReportingAudioEngine())

    /** Owner put in the process for the current case, or null before it is made. */
    private var owner: MusicFolderOwner? = null

    /** Puts the process-wide settings and test calls into a known shape before each case. */
    @Before
    fun setUp() {
        SessionStore.saveTemplate(
            context = context,
            kind = TemplateKind.TRACK_ROWS,
            text = TemplateKind.TRACK_ROWS.defaultTemplate,
        )
        SessionStore.saveAutoPlayOnSelect(context, enabled = false)
        SweepProgress.reset()
        MeasureInvalidation.take()
        PrivateCacheCalls.peekOne = { _, _ -> null }
        PrivateCacheCalls.peekPage = { _, request -> FloatArray(request.names.size * 3 + 1) { Float.NaN } }
        PrivateCacheCalls.warm = { _, _, _ -> 0f }
        PrivateCacheCalls.store = { _, _, _, _ -> }
        PrivateCacheCalls.giveWayOnThisThread = { }
    }

    /** Document URI of the invented track at [path] below the chosen folder. */
    private fun uriOf(path: String): String = "$folder/document/$path"

    /** One invented library track at [path] below the chosen folder. */
    private fun trackOf(path: String): Track = Track(uri = uriOf(path), displayPath = path)

    /** The opening answer of the folder for [paths], with a level and length for each path in [known]. */
    private fun opened(
        paths: List<String>,
        known: Map<String, Pair<Double, Float>>,
    ): MusicFolderAnswer.Opened = MusicFolderAnswer.Opened(
        paths = paths,
        levels = known.map { (path, facts) ->
            MusicFolderLevel(path = path, gain = 0.5f, kind = 2, peak = facts.second)
        },
        seconds = known.mapValues { (_, facts) -> facts.first },
    )

    /** Makes an owner whose folder answers [answer] and turns changed tracks into measure reports. */
    private fun ownerAnswering(answer: MusicFolderAnswer.Opened): MusicFolderOwner {
        /** The owner under the test, with its callbacks run at once. */
        val made = MusicFolderOwner(
            facadeFor = { _ -> AnsweringFolder(answer, folder) },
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
        made.known.changed = { uris -> MeasureInvalidation.report(uris) }
        return made
    }

    /** Shows the real host over the chosen folder with [tracks] and [selectedPage] open. */
    private fun showFolder(
        answer: MusicFolderAnswer.Opened,
        tracks: List<Track>,
        selectedPage: Int,
    ) {
        /** The owner whose opening answer gives the folder's levels. */
        val made = ownerAnswering(answer)
        owner = made
        MusicFolderProcessOwner.replaceForTests(made)
        LibraryRoot.save(context, tree)
        context.contentResolver.takePersistableUriPermission(tree, Intent.FLAG_GRANT_READ_URI_PERMISSION)
        composeTestRule.setContent {
            MaterialTheme {
                playerHost(
                    controller = controller,
                    feedback = FeedbackHostState(),
                    onChooseFolder = { },
                    folderOpen = true,
                )
            }
        }
        composeTestRule.waitForIdle()
        composeTestRule.runOnIdle {
            made.follow { folder }
            controller.openLibrary(tracks)
            controller.selectPage(selectedPage)
        }
        composeTestRule.waitUntil(WAIT_LIMIT_MS) { made.known.wasRead(folder) }
        composeTestRule.waitForIdle()
    }

    /**
     * Counts drawn nodes whose text is exactly [text] or holds it when [substring] is set.
     * What:     In the generated window a Settings row's line stands only in its spoken name, "label, line", so a
     *           description that ends with the sought words counts as the same drawn line.
     * Why:      The case checks what a listener meets in either frame, without letting a longer name such as
     *           "Track titles" count as the stand-in title "Track title".
     *
     * In TS you'd write (pseudocode):
     * ```ts
     * const shown = (text, substring=false) => nodes.filter(n => n.textMatches(text, substring) || n.description?.endsWith(", " + text)).length;
     * ```
     */
    private fun shown(text: String, substring: Boolean = false): Int =
        composeTestRule.onAllNodes(
            SemanticsMatcher("shown text") { node ->
                /** Drawn text entries of this node. */
                val texts: List<String> = node.config.getOrNull(SemanticsProperties.Text)
                    ?.map { part -> part.text }.orEmpty()
                /** Spoken names of this node. */
                val spoken: List<String> = node.config.getOrNull(SemanticsProperties.ContentDescription).orEmpty()
                texts.any { entry -> if (substring) entry.contains(text) else entry == text } ||
                    spoken.any { entry ->
                        if (substring) entry.contains(text) else entry == text || entry.endsWith(", " + text)
                    }
            },
            useUnmergedTree = true,
        ).fetchSemanticsNodes().count { node -> node.layoutInfo.isPlaced }

    /**
     * The clickable Settings row of one template, as either frame gives it to a listener.
     * What:     The hand-written list gives the row its label as text; the generated window gives the row one spoken
     *           name, the label and its line together.
     * Why:      The case must find the same row by the name a listener hears in both frames.
     *
     * In TS you'd write (pseudocode):
     * ```ts
     * const templateRow = (label) => hasText(label).and(clickable).or(hasDescriptionStartsWith(label + ", ").and(clickable));
     * ```
     */
    private fun templateRow(label: String): SemanticsMatcher =
        (hasText(label) and hasClickAction()) or
            (hasContentDescription(label + ", ", substring = true) and hasClickAction())

    /** Opens the Track rows editor from the Settings page and waits for its first frames. */
    private fun openTrackRowsFromSettings() {
        composeTestRule.onNode(templateRow("Track rows")).performScrollTo().performClick()
        composeTestRule.waitForIdle()
    }

    /** Fails unless no stand-in title is drawn while the library holds tracks. */
    private fun assertNoSampleTexts() {
        assertEquals("the stand-in title must not show with tracks", 0, shown(SAMPLE_TITLE))
        assertEquals("the unanalysed stand-in title must not show with tracks", 0, shown(SAMPLE_UNANALYSED))
    }

    /** Both example songs are known in the folder's file while another folder is open. */
    @Test(timeout = CASE_LIMIT_MS)
    fun anotherFolderOpenShowsBothKnownExampleSongs() {
        /** Length and peak of each invented track in the folder's answer. */
        val facts: Map<String, Pair<Double, Float>> = mapOf(
            "Alpha/One.flac" to (100.0 to 0.5f),
            "Alpha/Two.flac" to (200.0 to 0.25f),
            "Beta/One.flac" to (300.0 to 0.5f),
            "Beta/Two.flac" to (400.0 to 0.25f),
        )
        showFolder(
            answer = opened(paths = facts.keys.toList(), known = facts),
            tracks = listOf(
                trackOf("Alpha/One.flac"),
                trackOf("Alpha/Two.flac"),
                trackOf("Beta/One.flac"),
                trackOf("Beta/Two.flac"),
            ),
            selectedPage = 1,
        )
        assertNull(
            "examples are not in the open folder's measures",
            controller.uiState.measures[uriOf("Alpha/One.flac")],
        )
        composeTestRule.openSettings()
        composeTestRule.waitUntil(WAIT_LIMIT_MS) {
            composeTestRule.onAllNodes(
                hasClickAction() and hasContentDescription("Track rows, 1:40 $PEAK_HALF", substring = true),
            ).fetchSemanticsNodes().isNotEmpty()
        }
        assertNoSampleTexts()
        openTrackRowsFromSettings()
        composeTestRule.waitUntil(WAIT_LIMIT_MS) { shown("One") >= 1 && shown("Two") >= 1 }
        assertTrue("the first example's length and level show", shown("1:40 $PEAK_HALF") >= 1)
        assertTrue("the second example's length and level show", shown("3:20 $PEAK_QUARTER") >= 1)
        assertNoSampleTexts()
    }

    /** One example has values in the folder's file and the other has none yet. */
    @Test(timeout = CASE_LIMIT_MS)
    fun oneKnownExampleShowsItsValuesAndTheOtherAsNoValue() {
        /** Length and peak of the one known invented track. */
        val facts: Map<String, Pair<Double, Float>> = mapOf(
            "Alpha/Two.flac" to (200.0 to 0.25f),
            "Beta/One.flac" to (300.0 to 0.5f),
            "Beta/Two.flac" to (400.0 to 0.25f),
        )
        showFolder(
            answer = opened(
                paths = listOf("Alpha/One.flac", "Alpha/Two.flac", "Beta/One.flac", "Beta/Two.flac"),
                known = facts,
            ),
            tracks = listOf(
                trackOf("Alpha/One.flac"),
                trackOf("Alpha/Two.flac"),
                trackOf("Beta/One.flac"),
                trackOf("Beta/Two.flac"),
            ),
            selectedPage = 1,
        )
        composeTestRule.openSettings()
        openTrackRowsFromSettings()
        composeTestRule.waitUntil(WAIT_LIMIT_MS) { shown("3:20 $PEAK_QUARTER") >= 1 }
        assertTrue("the unknown real example still shows its title", shown("One") >= 1)
        assertTrue("the known real example shows its title", shown("Two") >= 1)
        assertTrue("the known example's length and level show", shown("3:20 $PEAK_QUARTER") >= 1)
        composeTestRule.onNode(hasContentDescription("Insert mi(len)")).performScrollTo()
        composeTestRule.waitForIdle()
        assertTrue("a field with no value says none for this track", shown("None for this track") >= 1)
        assertNoSampleTexts()
    }

    /** Neither example has values yet, and the folder's answer measures them while Settings are open. */
    @Test(timeout = CASE_LIMIT_MS)
    fun examplesMeasuredWhileSettingsAreOpenShowTheirValues() {
        /** Every invented track with no level or length yet. */
        val paths: List<String> = listOf("Alpha/One.flac", "Alpha/Two.flac", "Beta/One.flac", "Beta/Two.flac")
        showFolder(
            answer = opened(paths = paths, known = emptyMap()),
            tracks = listOf(
                trackOf("Alpha/One.flac"),
                trackOf("Alpha/Two.flac"),
                trackOf("Beta/One.flac"),
                trackOf("Beta/Two.flac"),
            ),
            selectedPage = 1,
        )
        composeTestRule.openSettings()
        openTrackRowsFromSettings()
        composeTestRule.waitUntil(WAIT_LIMIT_MS) { shown("One") >= 1 && shown("Two") >= 1 }
        assertTrue("the preview names the open library", shown("From your library.") >= 1)
        assertNoSampleTexts()
        /** The two examples as the folder now holds them. */
        val measured: Map<String, KnownTrack> = mapOf(
            uriOf("Alpha/One.flac") to KnownTrack(gain = 0.5f, kind = 2, peak = 0.5f, seconds = 100.0),
            uriOf("Alpha/Two.flac") to KnownTrack(gain = 0.5f, kind = 2, peak = 0.25f, seconds = 200.0),
        )
        composeTestRule.runOnIdle {
            owner?.known?.answered(folder, measured, gone = emptyList(), looked = false, failed = false, worked = true)
        }
        composeTestRule.waitUntil(WAIT_LIMIT_MS) {
            shown("1:40 $PEAK_HALF") >= 1 && shown("3:20 $PEAK_QUARTER") >= 1
        }
        assertNoSampleTexts()
    }

    /** The library changes while Settings are open and the first two example songs leave. */
    @Test(timeout = CASE_LIMIT_MS)
    fun changedLibraryShowsItsNewExamples() {
        /** Length and peak of every invented track of both library lists. */
        val facts: Map<String, Pair<Double, Float>> = mapOf(
            "Alpha/One.flac" to (100.0 to 0.5f),
            "Alpha/Two.flac" to (200.0 to 0.25f),
            "Beta/One.flac" to (300.0 to 0.5f),
            "Beta/Two.flac" to (400.0 to 0.25f),
            "Alpha/Three.flac" to (300.0 to 0.25f),
            "Alpha/Four.flac" to (400.0 to 0.5f),
        )
        showFolder(
            answer = opened(paths = facts.keys.toList(), known = facts),
            tracks = listOf(
                trackOf("Alpha/One.flac"),
                trackOf("Alpha/Two.flac"),
                trackOf("Beta/One.flac"),
                trackOf("Beta/Two.flac"),
            ),
            selectedPage = 1,
        )
        composeTestRule.openSettings()
        openTrackRowsFromSettings()
        composeTestRule.waitUntil(WAIT_LIMIT_MS) { shown("One") >= 1 && shown("1:40 $PEAK_HALF") >= 1 }
        composeTestRule.runOnIdle {
            controller.reconcileLibrary(
                listOf(
                    trackOf("Alpha/Three.flac"),
                    trackOf("Alpha/Four.flac"),
                    trackOf("Beta/One.flac"),
                    trackOf("Beta/Two.flac"),
                ),
            )
        }
        composeTestRule.waitUntil(WAIT_LIMIT_MS) {
            shown("Three") >= 1 && shown("Four") >= 1 && shown("5:00 $PEAK_QUARTER") >= 1
        }
        assertTrue("the second new example's length and level show", shown("6:40 $PEAK_HALF") >= 1)
        assertEquals("the first old example title is gone", 0, shown("One"))
        assertEquals("the second old example title is gone", 0, shown("Two"))
        assertNoSampleTexts()
    }
}

// Moving a playing song to the trash leaves the player as it was. Undo puts the file and the song back at the second
// where it stopped, paused, shown in the deck and marked in its row, and Play goes on from that second.

// What:     `package ...wiring` groups the Robolectric Compose tests, which share the fixtures of this package.
// Why:      The cases drive the real player host through its screen, as a listener does.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer.wiring

// What:     `import android.app.Application` gives the Robolectric application to the store and resolver.
// Why:      The folder grant and the temporary provider files live on that application.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Application } from "android/app";
// ```
import android.app.Application

// What:     `import android.content.Intent` carries the read and write URI permission flags.
// Why:      The picked folder's test grant needs both flags for the copy-back trash route.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Intent } from "android/content";
// ```
import android.content.Intent

// What:     `import android.net.Uri` addresses the test tree and its documents.
// Why:      The library rows and the provider fixtures are keyed by URI strings.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Uri } from "android/net";
// ```
import android.net.Uri
// What:     `import android.view.ViewConfiguration` reads the platform long-press time.
// Why:      the shared row's hold timer runs on the frame clock, so the test advances it for the platform hold.
import android.view.ViewConfiguration

// What:     `import android.provider.DocumentsContract` builds tree document addresses.
// Why:      The test tracks sit under the granted tree in the same form the folder walk produces.
//
// In TS you'd write (pseudocode):
// ```ts
// import { DocumentsContract } from "android/provider";
// ```
import android.provider.DocumentsContract

// What:     `import androidx.compose.ui.semantics.SemanticsProperties` reads the screen reader's slider state.
// Why:      The case checks what TalkBack is given for the seek bar as well as what the listener sees.
//
// In TS you'd write (pseudocode):
// ```ts
// import { SemanticsProperties } from "compose/ui/semantics";
// ```
import androidx.compose.ui.semantics.SemanticsProperties

// What:     `import androidx.compose.ui.test.SemanticsMatcher` builds the seek bar's expected state matcher.
// Why:      The spoken position is checked through the accessibility state description.
//
// In TS you'd write (pseudocode):
// ```ts
// import { SemanticsMatcher } from "compose/ui/test";
// ```
import androidx.compose.ui.test.SemanticsMatcher

// What:     `import androidx.compose.ui.test.junit4.v2.createComposeRule` gives each case an empty activity to render in.
// Why:      The wiring cases render the real host in the Compose test harness, which owns the activity.
//
// In TS you'd write (pseudocode):
// ```ts
// import { createComposeRule } from "compose/ui/test/junit4";
// ```
import androidx.compose.ui.test.assert
import androidx.compose.ui.test.hasAnyAncestor
import androidx.compose.ui.test.hasClickAction
import androidx.compose.ui.test.hasContentDescription
import androidx.compose.ui.test.hasTestTag
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.down
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onAllNodesWithContentDescription
import androidx.compose.ui.test.onFirst
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performTouchInput
import androidx.compose.ui.test.up
import androidx.test.core.app.ApplicationProvider
// What:     `ChosenFolderWalks` is the app-wide receiver that hears every finished folder walk.
// Why:      The case holds the trash flow's own walk at this point, after it read the folder and before its list
//           is taken in, so the Undo's walk can finish first.
//
// In TS you'd write (pseudocode):
// ```ts
// import { ChosenFolderWalks } from "dev/monochromatic/musicplayer/ChosenFolderWalks";
// ```
import dev.monochromatic.musicplayer.ChosenFolderWalks
import dev.monochromatic.musicplayer.FakeDocument
import dev.monochromatic.musicplayer.FeedbackHostState
import dev.monochromatic.musicplayer.LibraryRoot
import dev.monochromatic.musicplayer.MusicFolderTestProvider
import dev.monochromatic.musicplayer.PlayerController
import dev.monochromatic.musicplayer.PrivateCacheCalls
import dev.monochromatic.musicplayer.ReportingAudioEngine
import dev.monochromatic.musicplayer.SessionStore
import dev.monochromatic.musicplayer.SweepProgress
import dev.monochromatic.musicplayer.TRACK_LIST_TAG
import dev.monochromatic.musicplayer.TRANSPORT_DECK_TAG
import dev.monochromatic.musicplayer.Track
import dev.monochromatic.musicplayer.TrashUndoStore
import dev.monochromatic.musicplayer.TruePeakGain
import dev.monochromatic.musicplayer.core.EXTERNAL_STORAGE_DOCUMENTS_AUTHORITY
import dev.monochromatic.musicplayer.core.FeedbackKind
// What:     `FolderWalkResult` is what one finished walk of a folder answers.
// Why:      The saved receiver and the latch stand-in both name the walk result they receive.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { FolderWalkResult } from "dev/monochromatic/musicplayer/core/FolderWalkResult";
// ```
import dev.monochromatic.musicplayer.core.FolderWalkResult
import dev.monochromatic.musicplayer.core.TemplateKind
import dev.monochromatic.musicplayer.loadPlayerLibrary
import dev.monochromatic.musicplayer.playerHost
import dev.monochromatic.musicplayer.playerTheme
import java.io.File
import java.io.FileNotFoundException
// What:     `IOException` is the failure the invented provider throws for one existence question.
// Why:      a trash that deleted its file but fails to confirm it is the error path the case checks.
//
// In TS you'd write (pseudocode):
// ```ts
// // class IOException extends Error {}
// ```
import java.io.IOException
// What:     `CountDownLatch` is a one-shot gate a thread waits on until another thread counts it down.
// Why:      A latch holds the trash walk after it read the folder and releases it only when the case says so, with
//           no sleep in the case.
//
// In TS you'd write (pseudocode):
// ```ts
// import { CountDownLatch } from "java/util/concurrent";
// ```
import java.util.concurrent.CountDownLatch
// What:     `AtomicInteger` counts walks across the threads that hand them over.
// Why:      the receiver runs on each folder read's own worker thread.
//
// In TS you'd write (pseudocode):
// ```ts
// // // Built in: `let count = 0;` guarded, as JS runs one thread.
// ```
import java.util.concurrent.atomic.AtomicInteger
// What:     `TimeUnit` names the unit of a bounded latch wait.
// Why:      The latch waits have a deadline so a missing walk fails the case rather than hangs Gradle.
//
// In TS you'd write (pseudocode):
// ```ts
// import { TimeUnit } from "java/util/concurrent";
// ```
import java.util.concurrent.TimeUnit
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Rule
import org.junit.Test
import org.junit.rules.TestRule
import org.junit.runner.RunWith
import org.robolectric.Robolectric
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode
// What:     `ShadowLog` is Robolectric's capture of the log lines the app wrote in the case.
// Why:      The host logs after a folder read is taken in, so the case waits for each read's own log line before it
//           checks what the listener sees.
//
// In TS you'd write (pseudocode):
// ```ts
// import { ShadowLog } from "robolectric/shadows";
// ```
import org.robolectric.shadows.ShadowLog

/** Tree root document id of the invented picked folder. */
private const val ROOT_ID: String = "primary:Music"

/** Folder document id holding the invented songs. */
private const val ALBUM_ID: String = "$ROOT_ID/Album"

/** Display path of the song moved to the trash. */
private const val TRASHED_PATH: String = "Album/Track 03.mp3"

/** Title the trashed song's row and the deck show. */
private const val TRASHED_TITLE: String = "Track 03"

/** File name of the trashed song. */
private const val TRASHED_NAME: String = "$TRASHED_TITLE.mp3"

/** Title the restored document carries when the provider chooses another name. */
private const val RENAMED_TITLE: String = "Track 03 (1)"

/** File name the provider gives the restored document when it chooses another name. */
private const val RENAMED_NAME: String = "$RENAMED_TITLE.mp3"

/** Display path of the other invented song that stays in the library. */
private const val OTHER_PATH: String = "Album/Track 01.mp3"

/** Title of the other invented song. */
private const val OTHER_TITLE: String = "Track 01"

/** File name of the other invented song. */
private const val OTHER_NAME: String = "$OTHER_TITLE.mp3"

/** Length the reporting engine gives every loaded song, in seconds. */
private const val SONG_LENGTH_SEC: Double = 120.0

/** Second at which the playing song stopped. */
private const val STOPPED_AT_SEC: Double = 12.0

/** Second at which the chosen paused song stood. */
private const val CHOSEN_AT_SEC: Double = 30.0

/** Spoken state of the seek bar at [STOPPED_AT_SEC] of [SONG_LENGTH_SEC]. */
private const val STOPPED_STATE: String = "0:12 of 2:00"

/** Spoken state of the seek bar at [CHOSEN_AT_SEC] of [SONG_LENGTH_SEC]. */
private const val CHOSEN_STATE: String = "0:30 of 2:00"

/** Bytes stored in each invented song file. */
private val SONG_BYTES: ByteArray = "invented song bytes".toByteArray()

/** Row template showing the file extension, so the test names the same rows the app draws. */
private const val EXTENSION_TEMPLATE: String = "\$mi(ext)\$"

/** Playing-track template showing the place and folder count. */
private const val PLACING_TEMPLATE: String = "\$mi(track)\$ of \$mi(total)\$"

/** Label of the track menu's trash entry. */
private const val MOVE_TO_TRASH_LABEL: String = "Move to trash"

/** Label of the trash message's Undo control. */
private const val UNDO_LABEL: String = "Undo"

/** Spoken name of the position slider. */
private const val POSITION_SLIDER_LABEL: String = "Track position"

/** Spoken name of the deck's play button while paused. */
private const val PLAY_LABEL: String = "Play"

/**
 * Start of the line `PlayerHost.kt` logs after taking one folder read in, copied from its
 * `player host library reconciled tracks=` message; the case appends the track count it saw.
 */
private const val RECONCILED_LOG_START: String = "player host library reconciled tracks="

/**
 * What:     `class UndoTrashedSongWiringTest` groups the cases of Undo after moving a song to the trash.
 * Why:      The behaviour crosses the trash flow, the library rescan and the player screen, and only a rendered
 *           host with real clicks shows what a listener meets.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * describe("undo after trash", () => { /* rendered cases */ });
 * ```
 */
@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(qualifiers = "w411dp-h891dp-xxhdpi")
class UndoTrashedSongWiringTest {
    /** Compose test rule that hosts each case's content in an empty activity. */
    @get:Rule
    val composeTestRule = createComposeRule()

    /**
     * What:     The cleanup rule that wraps [composeTestRule] and puts the host's stand-ins and fixtures back after
     *           the composition has stopped.
     * Why:      a read still in the host's background when the case ends would otherwise call the native library
     *           after the stand-ins were restored, which the host test lacks.
     *
     * In TS you'd write (pseudocode):
     * ```ts
     * const cleanupAfterHost = cleanupAfterHostStops(() => { /* reset stand-ins and fixtures */ });
     * ```
     */
    @get:Rule(order = HOST_CLEANUP_RULE_ORDER)
    val cleanupAfterHost: TestRule = cleanupAfterHostStops {
        ChosenFolderWalks.receiver = savedFolderWalksReceiver
        TruePeakGain.registerViewsForTests = null
        PrivateCacheCalls.resetForTests()
        TrashUndoStore.replace(null)
        app.contentResolver.releasePersistableUriPermission(
            tree,
            Intent.FLAG_GRANT_READ_URI_PERMISSION or Intent.FLAG_GRANT_WRITE_URI_PERMISSION,
        )
        LibraryRoot.clear(app)
        baseDir.deleteRecursively()
    }

    /** Application context whose resolver reaches the invented document provider. */
    private val app: Application = ApplicationProvider.getApplicationContext()

    /** Engine that reports load and playing changes like the real one. */
    private val engine = ReportingAudioEngine()

    /** Controller over [engine], which owns the library the host draws. */
    private val controller = PlayerController(engine)

    /** Feedback queue the host draws and the case reads. */
    private val feedback = FeedbackHostState()

    /** Disposable folder holding the provider's backing files. */
    private lateinit var baseDir: File

    /** Provider holding the invented picked folder and its songs. */
    private lateinit var provider: MusicFolderTestProvider

    /** Tree URI of the granted picked folder. */
    private val tree: Uri = DocumentsContract.buildTreeDocumentUri(EXTERNAL_STORAGE_DOCUMENTS_AUTHORITY, ROOT_ID)

    /**
     * What:     The finished-walk receiver that was installed before the case, put back after it.
     * Why:      A case may stand in the receiver to hold a walk with a latch; restoring it leaves every other case
     *           with the app's own receiver.
     *
     * In TS you'd write (pseudocode):
     * ```ts
     * let savedFolderWalksReceiver: ((folder: string, walk: FolderWalkResult) => void) | null = null;
     * ```
     */
    private var savedFolderWalksReceiver: ((String, FolderWalkResult) -> Unit)? = null

    /** Folder-walk gate held open by a case so a background read waits while the stand-ins are put back. */
    private var heldFolderWalk: CountDownLatch? = null

    /** Prepares the provider, the picked-folder grant, and fresh settings before each case. */
    @Before
    fun setUp() {
        loadPlayerLibrary()
        LibraryRoot.clear(app)
        TrashUndoStore.replace(null)
        savedFolderWalksReceiver = ChosenFolderWalks.receiver
        baseDir = File(app.filesDir, "undo-trash-test-" + System.nanoTime())
        baseDir.mkdirs()
        provider = Robolectric.setupContentProvider(
            MusicFolderTestProvider::class.java,
            EXTERNAL_STORAGE_DOCUMENTS_AUTHORITY,
        )
        provider.baseDir = baseDir
        addFolder(id = ROOT_ID, parentId = "", name = "Music")
        addFolder(id = ALBUM_ID, parentId = ROOT_ID, name = "Album")
        addFile(id = "$ALBUM_ID/$TRASHED_NAME", parentId = ALBUM_ID, name = TRASHED_NAME)
        addFile(id = "$ALBUM_ID/$OTHER_NAME", parentId = ALBUM_ID, name = OTHER_NAME)
        LibraryRoot.save(app, tree)
        val flags: Int = Intent.FLAG_GRANT_READ_URI_PERMISSION or Intent.FLAG_GRANT_WRITE_URI_PERMISSION
        app.contentResolver.takePersistableUriPermission(tree, flags)
        SessionStore.saveTemplate(app, TemplateKind.TRACK_ROWS, EXTENSION_TEMPLATE)
        SessionStore.saveTemplate(app, TemplateKind.PLAYING_TRACK, PLACING_TEMPLATE)
        SessionStore.saveAutoPlayOnSelect(app, enabled = false)
        SweepProgress.reset()
        TruePeakGain.registerViewsForTests = { _, _, _ -> }
        PrivateCacheCalls.peekOne = { _, _ -> null }
        PrivateCacheCalls.peekPage = { _, request -> FloatArray(request.names.size * 3 + 1) { Float.NaN } }
        PrivateCacheCalls.warm = { _, _, _ -> 0f }
        PrivateCacheCalls.store = { _, _, _, _ -> }
        PrivateCacheCalls.giveWayOnThisThread = {}
    }

    /** Releases a folder walk a case holds before the host stops and its fixtures are taken away. */
    @After
    fun releaseHeldFolderWalk() {
        provider.entered = null
        provider.hangLatch = null
        /** Gate released for a held folder walk, or null when no case held one. */
        val held: CountDownLatch? = heldFolderWalk
        heldFolderWalk = null
        held?.countDown()
        if (held != null) {
            composeTestRule.waitForIdle()
        }
    }

    /** Adds one folder document backed by a directory. */
    private fun addFolder(id: String, parentId: String, name: String) {
        val file = File(baseDir, "dir-" + id.hashCode())
        file.mkdirs()
        provider.documents[id] = FakeDocument(
            id = id,
            parentId = parentId,
            name = name,
            mime = DocumentsContract.Document.MIME_TYPE_DIR,
            flags = DocumentsContract.Document.FLAG_DIR_SUPPORTS_CREATE.toLong(),
            file = file,
        )
    }

    /** Adds one song document backed by a file holding the invented bytes. */
    private fun addFile(id: String, parentId: String, name: String) {
        val file = File(baseDir, "file-" + id.hashCode())
        file.writeBytes(SONG_BYTES)
        provider.documents[id] = FakeDocument(
            id = id,
            parentId = parentId,
            name = name,
            mime = "audio/mpeg",
            flags = DocumentsContract.Document.FLAG_SUPPORTS_WRITE.toLong(),
            file = file,
        )
    }

    /** URI string of the invented song at [id] under the granted tree. */
    private fun uriOf(id: String): String = DocumentsContract.buildDocumentUriUsingTree(tree, id).toString()

    /** The two invented library rows in the order the folder walk lists them. */
    private fun library(): List<Track> = listOf(
        Track(uri = uriOf("$ALBUM_ID/$OTHER_NAME"), displayPath = OTHER_PATH),
        Track(uri = uriOf("$ALBUM_ID/$TRASHED_NAME"), displayPath = TRASHED_PATH),
    )

    /** Shows the real host over [controller] and waits for its first frames. */
    private fun showHost() {
        composeTestRule.setContent {
            playerTheme {
                playerHost(controller = controller, feedback = feedback, onChooseFolder = { })
            }
        }
        composeTestRule.waitForIdle()
    }

    /** Holds the row titled [title] for the platform long-press time to open its menu. */
    private fun openMenuFor(title: String) {
        /** Row node the finger rests on, found by the name TalkBack says for it. */
        val row = composeTestRule.onNode(
            hasContentDescription(title, substring = true) and hasAnyAncestor(hasTestTag(TRACK_LIST_TAG)),
        )
        row.performTouchInput { down(center) }
        composeTestRule.waitForIdle()
        // The shared row's timer waits on frame time, so a hold advances the test clock as a real phone does.
        composeTestRule.mainClock.advanceTimeBy(ViewConfiguration.getLongPressTimeout().toLong() + 100L)
        composeTestRule.waitForIdle()
        row.performTouchInput { up() }
        composeTestRule.waitForIdle()
    }

    /** Chooses Move to trash in the open track menu and waits for its Undo message. */
    private fun trashFromOpenMenu() {
        composeTestRule.onNode(
            hasContentDescription(MOVE_TO_TRASH_LABEL, substring = true) and hasClickAction(),
        ).performClick()
        composeTestRule.waitUntil(timeoutMillis = WAIT_LIMIT_MS) {
            composeTestRule.onAllNodesWithContentDescription(UNDO_LABEL).fetchSemanticsNodes().isNotEmpty()
        }
        composeTestRule.waitForIdle()
    }

    /** Presses the Undo button of the trash message and waits for its frame to leave. */
    private fun pressUndo() {
        composeTestRule.onNodeWithContentDescription(UNDO_LABEL).performClick()
        composeTestRule.waitUntil(timeoutMillis = WAIT_LIMIT_MS) {
            feedback.queue.visible().none { message -> message.actionLabel == UNDO_LABEL }
        }
        composeTestRule.waitForIdle()
    }

    /** Waits until the feedback overlay shows an error message. */
    private fun awaitErrorShown() {
        composeTestRule.waitUntil(timeoutMillis = WAIT_LIMIT_MS) {
            feedback.queue.visible().any { message -> message.kind == FeedbackKind.ERROR }
        }
        composeTestRule.waitForIdle()
    }

    /** Waits until the library once again holds both songs. */
    private fun awaitTwoSongs() {
        composeTestRule.waitUntil(timeoutMillis = WAIT_LIMIT_MS) {
            controller.uiState.queueSize == 2
        }
        composeTestRule.waitForIdle()
    }

    /** Finds whether [text] is drawn inside the deck or one of its descendants. */
    private fun deckHas(text: String): Boolean {
        /** Names of the deck in both frames: the hand-written wrapper and the generated window's own decks. */
        val deckTags: List<String> = listOf(TRANSPORT_DECK_TAG, "deck", "side-deck", "card-deck")
        /** Matcher for any of those deck names as an ancestor. */
        val inDeck: SemanticsMatcher = deckTags
            .map { tag -> hasAnyAncestor(hasTestTag(tag)) }
            .reduce { all, next -> all or next }
        return composeTestRule.onAllNodes(
            (hasText(text) or hasContentDescription(text, substring = true)) and inDeck,
            useUnmergedTree = true,
        ).fetchSemanticsNodes().isNotEmpty()
    }

    /** Waits until [title] is the marked current row of the track list. */
    private fun awaitChosenRow(title: String) {
        composeTestRule.waitUntil(timeoutMillis = WAIT_LIMIT_MS) {
            composeTestRule.onAllNodes(
                hasContentDescription(title, substring = true) and currentTrackRowState() and
                    hasAnyAncestor(hasTestTag(TRACK_LIST_TAG)),
            ).fetchSemanticsNodes().size == 1
        }
        composeTestRule.waitForIdle()
    }

    /** State description spoken for the position slider now, or null when the slider is not drawn. */
    private fun sliderState(): String? {
        /** Configuration of the drawn position slider, or null when it is absent. */
        val config = composeTestRule.onAllNodes(
            hasContentDescription(POSITION_SLIDER_LABEL),
            useUnmergedTree = true,
        ).fetchSemanticsNodes().firstOrNull()?.config ?: return null
        if (!config.contains(SemanticsProperties.StateDescription)) {
            return null
        }
        return config[SemanticsProperties.StateDescription]
    }

    /** Waits until the seek bar's spoken state is [state]. */
    private fun awaitSliderState(state: String) {
        composeTestRule.waitUntil(timeoutMillis = WAIT_LIMIT_MS) { sliderState() == state }
        composeTestRule.waitForIdle()
    }

    /** Plays the trashed song at [STOPPED_AT_SEC] before the host is shown. */
    private fun startTrashedSongAtStoppedSecond() {
        controller.openLibrary(library())
        controller.playIndex(1)
        engine.durationSecValue = SONG_LENGTH_SEC
        engine.positionSecValue = STOPPED_AT_SEC
    }

    /** Asserts the deck shows [title] paused at [state], its row is marked, and Play starts it from there. */
    private fun assertRestoredPausedAt(title: String, state: String, expectedUri: String, expectedSeek: Double) {
        awaitChosenRow(title)
        assertTrue("the deck names $title", deckHas(title))
        assertTrue("the deck line names its place", deckHas("2 of 2"))
        awaitSliderState(state)
        composeTestRule.onNode(
            hasContentDescription(POSITION_SLIDER_LABEL),
            useUnmergedTree = true,
        ).assert(SemanticsMatcher.expectValue(SemanticsProperties.StateDescription, state))
        assertFalse("Undo leaves the song paused", engine.playing)
        assertEquals(expectedUri, engine.loadedUri)
        composeTestRule.onAllNodesWithContentDescription(PLAY_LABEL).onFirst().performClick()
        composeTestRule.waitForIdle()
        assertTrue("Play goes on after Undo", engine.playing)
        assertEquals(expectedSeek, engine.positionSec(), 0.0)
    }

    /** Undo of the playing song puts it back chosen at the stopped second, paused, and Play goes on from there. */
    @Test(timeout = CASE_LIMIT_MS)
    fun undoOfThePlayingSongChoosesItAgainPausedAtItsSecond() {
        startTrashedSongAtStoppedSecond()
        showHost()
        openMenuFor(TRASHED_TITLE)
        trashFromOpenMenu()
        composeTestRule.waitUntil(timeoutMillis = WAIT_LIMIT_MS) {
            composeTestRule.onAllNodes(hasContentDescription(TRASHED_TITLE, substring = true) and hasAnyAncestor(hasTestTag(TRACK_LIST_TAG))).fetchSemanticsNodes().isEmpty()
        }
        pressUndo()
        awaitTwoSongs()
        assertRestoredPausedAt(
            title = TRASHED_TITLE,
            state = STOPPED_STATE,
            expectedUri = uriOf("$ALBUM_ID/$TRASHED_NAME"),
            expectedSeek = STOPPED_AT_SEC,
        )
    }

    /** Undo of a chosen paused song puts it back chosen at its second, still paused, and Play goes on from there. */
    @Test(timeout = CASE_LIMIT_MS)
    fun undoOfAChosenPausedSongChoosesItAgainPausedAtItsSecond() {
        controller.openLibrary(library())
        controller.selectIndex(1)
        engine.durationSecValue = SONG_LENGTH_SEC
        controller.seek(CHOSEN_AT_SEC)
        showHost()
        openMenuFor(TRASHED_TITLE)
        trashFromOpenMenu()
        pressUndo()
        awaitTwoSongs()
        assertRestoredPausedAt(
            title = TRASHED_TITLE,
            state = CHOSEN_STATE,
            expectedUri = uriOf("$ALBUM_ID/$TRASHED_NAME"),
            expectedSeek = CHOSEN_AT_SEC,
        )
    }

    /** Undo of the chosen song stops another song that plays now and chooses the restored one paused. */
    @Test(timeout = CASE_LIMIT_MS)
    fun undoOfTheChosenSongStopsTheSongPlayingNow() {
        startTrashedSongAtStoppedSecond()
        showHost()
        openMenuFor(TRASHED_TITLE)
        trashFromOpenMenu()
        composeTestRule.waitUntil(timeoutMillis = WAIT_LIMIT_MS) {
            composeTestRule.onAllNodes(hasContentDescription(TRASHED_TITLE, substring = true) and hasAnyAncestor(hasTestTag(TRACK_LIST_TAG))).fetchSemanticsNodes().isEmpty()
        }
        composeTestRule.runOnIdle { controller.playIndex(0) }
        composeTestRule.waitForIdle()
        awaitChosenRow(OTHER_TITLE)
        assertTrue("the other song plays before Undo", engine.playing)
        pressUndo()
        awaitTwoSongs()
        assertRestoredPausedAt(
            title = TRASHED_TITLE,
            state = STOPPED_STATE,
            expectedUri = uriOf("$ALBUM_ID/$TRASHED_NAME"),
            expectedSeek = STOPPED_AT_SEC,
        )
    }

    /** Undo chooses the restored song under the new name and identity the provider gave it. */
    @Test(timeout = CASE_LIMIT_MS)
    fun undoChoosesTheRestoredSongUnderItsNewIdentity() {
        startTrashedSongAtStoppedSecond()
        showHost()
        openMenuFor(TRASHED_TITLE)
        trashFromOpenMenu()
        composeTestRule.waitUntil(timeoutMillis = WAIT_LIMIT_MS) {
            composeTestRule.onAllNodes(hasContentDescription(TRASHED_TITLE, substring = true) and hasAnyAncestor(hasTestTag(TRACK_LIST_TAG))).fetchSemanticsNodes().isEmpty()
        }
        provider.renamedOnCreate = RENAMED_NAME
        pressUndo()
        awaitTwoSongs()
        assertRestoredPausedAt(
            title = RENAMED_TITLE,
            state = STOPPED_STATE,
            expectedUri = uriOf("$ALBUM_ID/$RENAMED_NAME"),
            expectedSeek = STOPPED_AT_SEC,
        )
        assertTrue("the provider created the renamed document", provider.documents.containsKey("$ALBUM_ID/$RENAMED_NAME"))
        assertFalse("the old document is still gone", provider.documents.containsKey("$ALBUM_ID/$TRASHED_NAME"))
    }

    /** Undo of another song while one plays puts the file back and leaves the playing song alone. */
    @Test(timeout = CASE_LIMIT_MS)
    fun undoOfAnotherSongLeavesThePlayingSongAlone() {
        controller.openLibrary(library())
        controller.playIndex(1)
        engine.durationSecValue = SONG_LENGTH_SEC
        engine.positionSecValue = STOPPED_AT_SEC
        showHost()
        openMenuFor(OTHER_TITLE)
        trashFromOpenMenu()
        pressUndo()
        awaitTwoSongs()
        awaitChosenRow(TRASHED_TITLE)
        assertTrue("the other song's dance continues", engine.playing)
        assertTrue("the deck still names the playing song", deckHas(TRASHED_TITLE))
        assertEquals(uriOf("$ALBUM_ID/$TRASHED_NAME"), engine.loadedUri)
    }

    /** When the file cannot be put back, the song chosen now and its place stay as they were. */
    @Test(timeout = CASE_LIMIT_MS)
    fun aFailedUndoLeavesTheChosenSongAlone() {
        startTrashedSongAtStoppedSecond()
        showHost()
        openMenuFor(TRASHED_TITLE)
        trashFromOpenMenu()
        composeTestRule.waitUntil(timeoutMillis = WAIT_LIMIT_MS) {
            composeTestRule.onAllNodes(hasContentDescription(TRASHED_TITLE, substring = true) and hasAnyAncestor(hasTestTag(TRACK_LIST_TAG))).fetchSemanticsNodes().isEmpty()
        }
        composeTestRule.runOnIdle {
            controller.selectIndex(0)
            controller.seek(CHOSEN_AT_SEC)
        }
        composeTestRule.waitForIdle()
        awaitChosenRow(OTHER_TITLE)
        provider.createFailure = FileNotFoundException("invented restore refusal")
        pressUndo()
        awaitErrorShown()
        awaitChosenRow(OTHER_TITLE)
        assertTrue("the deck still names the chosen song", deckHas(OTHER_TITLE))
        assertFalse("nothing starts playing", engine.playing)
        assertEquals(uriOf("$ALBUM_ID/$OTHER_NAME"), engine.loadedUri)
        assertEquals(CHOSEN_AT_SEC, engine.positionSec(), 0.0)
        assertFalse("the refused restore left no song back", provider.documents.containsKey("$ALBUM_ID/$TRASHED_NAME"))
    }

    /**
     * Undo pressed while the trash's folder read is still running keeps the restored song listed after that older
     * read is taken in.
     */
    @Test(timeout = CASE_LIMIT_MS)
    fun undoPressedWhileTheTrashReadIsStillRunningLeavesBothSongsListed() {
        startTrashedSongAtStoppedSecond()
        showHost()
        // What:     `trashWalkRead` is signalled when the trash flow's walk has read the folder, and `releaseTrashWalk`
        //           is the gate that lets that walk hand its older list to the controller.
        // Why:      The case has to press Undo after the older read exists and before its answer is taken in.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const trashWalkRead = new CountDownLatch(1);
        // const releaseTrashWalk = new CountDownLatch(1);
        // ```
        val trashWalkRead: CountDownLatch = CountDownLatch(1)
        val releaseTrashWalk: CountDownLatch = CountDownLatch(1)
        /** Number of finished walks the receiver has seen in this case. */
        var walksSeen: Int = 0
        // What:     The stand-in receiver counts finished walks and holds the first, the trash flow's walk, on the gate.
        // Why:      The restore's walk is the second and goes through at once, so only the older read waits.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // ChosenFolderWalks.receiver = () => { walksSeen += 1; if (walksSeen === 1) { trashWalkRead.countDown(); releaseTrashWalk.await(); } };
        // ```
        ChosenFolderWalks.receiver = { _, _ ->
            walksSeen += 1
            if (walksSeen == 1) {
                trashWalkRead.countDown()
                releaseTrashWalk.await(WAIT_LIMIT_MS, TimeUnit.MILLISECONDS)
            }
        }
        ShadowLog.clear()
        /** Number of songs the library holds before anything is trashed. */
        val bothSongs: Int = library().size
        /** Number of songs left after the trash's older read. */
        val oneSong: Int = bothSongs - 1
        openMenuFor(OTHER_TITLE)
        composeTestRule.onNode(
            hasContentDescription(MOVE_TO_TRASH_LABEL, substring = true) and hasClickAction(),
        ).performClick()
        composeTestRule.waitUntil(timeoutMillis = WAIT_LIMIT_MS) {
            composeTestRule.onAllNodesWithContentDescription(UNDO_LABEL).fetchSemanticsNodes().isNotEmpty()
        }
        composeTestRule.waitUntil(timeoutMillis = WAIT_LIMIT_MS) { trashWalkRead.count == 0L }
        pressUndo()
        // The Undo's walk and its install finish while the trash's older read is still held.
        composeTestRule.waitUntil(timeoutMillis = WAIT_LIMIT_MS) {
            ShadowLog.getLogs().any { line -> line.msg == RECONCILED_LOG_START + bothSongs.toString() }
        }
        releaseTrashWalk.countDown()
        composeTestRule.waitUntil(timeoutMillis = WAIT_LIMIT_MS) {
            ShadowLog.getLogs().any { line -> line.msg == RECONCILED_LOG_START + oneSong.toString() }
        }
        // What:     The list still holds both songs after the older read's answer arrives.
        // Why:      A listener who pressed Undo must keep the song the restore put back, not see it vanish until the
        //           folder is read again.
        assertEquals(bothSongs, controller.uiState.queueSize)
        awaitChosenRow(TRASHED_TITLE)
        assertTrue("the other song's dance continues", engine.playing)
        assertTrue("the deck still names the playing song", deckHas(TRASHED_TITLE))
        assertEquals(uriOf("$ALBUM_ID/$TRASHED_NAME"), engine.loadedUri)
    }

    /**
     * Undo pressed while the trash's folder read is still running keeps both songs when the trash's read answers
     * before Undo's own read.
     */
    @Test(timeout = CASE_LIMIT_MS)
    fun undoPressedWhileTheTrashReadRunsKeepsBothSongsWhenTheTrashReadAnswersFirst() {
        startTrashedSongAtStoppedSecond()
        showHost()
        // What:     The two walks each have their own arrival and release gate.
        // Why:      both reads run at once and the case answers the trash's read first, then Undo's read.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const trashWalkRead = latch(); const releaseTrashWalk = latch();
        // const undoWalkRead = latch(); const releaseUndoWalk = latch();
        // ```
        val trashWalkRead: CountDownLatch = CountDownLatch(1)
        val releaseTrashWalk: CountDownLatch = CountDownLatch(1)
        val undoWalkRead: CountDownLatch = CountDownLatch(1)
        val releaseUndoWalk: CountDownLatch = CountDownLatch(1)
        /** Number of walks the receiver has seen so far. */
        val walksSeen = AtomicInteger(0)
        // What:     The stand-in receiver holds the trash's walk on one gate and Undo's walk on another.
        // Why:      the case can let either answer reach the controller first, with no sleep.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // ChosenFolderWalks.receiver = () => {
        //   if (walksSeen++ === 0) { trashWalkRead.countDown(); releaseTrashWalk.await(); }
        //   else { undoWalkRead.countDown(); releaseUndoWalk.await(); }
        // };
        // ```
        ChosenFolderWalks.receiver = { _, _ ->
            if (walksSeen.getAndIncrement() == 0) {
                trashWalkRead.countDown()
                releaseTrashWalk.await(WAIT_LIMIT_MS, TimeUnit.MILLISECONDS)
            } else {
                undoWalkRead.countDown()
                releaseUndoWalk.await(WAIT_LIMIT_MS, TimeUnit.MILLISECONDS)
            }
        }
        /** Number of songs the library holds before anything is trashed. */
        val bothSongs: Int = library().size
        /** Number of songs left after the trash's older read. */
        val oneSong: Int = bothSongs - 1
        openMenuFor(OTHER_TITLE)
        composeTestRule.onNode(
            hasContentDescription(MOVE_TO_TRASH_LABEL, substring = true) and hasClickAction(),
        ).performClick()
        composeTestRule.waitUntil(timeoutMillis = WAIT_LIMIT_MS) {
            composeTestRule.onAllNodesWithContentDescription(UNDO_LABEL).fetchSemanticsNodes().isNotEmpty()
        }
        composeTestRule.waitUntil(timeoutMillis = WAIT_LIMIT_MS) { trashWalkRead.count == 0L }
        pressUndo()
        composeTestRule.waitUntil(timeoutMillis = WAIT_LIMIT_MS) { undoWalkRead.count == 0L }
        releaseTrashWalk.countDown()
        composeTestRule.waitUntil(timeoutMillis = WAIT_LIMIT_MS) {
            ShadowLog.getLogs().any { line -> line.msg == RECONCILED_LOG_START + oneSong.toString() }
        }
        releaseUndoWalk.countDown()
        composeTestRule.waitUntil(timeoutMillis = WAIT_LIMIT_MS) {
            ShadowLog.getLogs().any { line -> line.msg == RECONCILED_LOG_START + bothSongs.toString() }
        }
        // What:     The list still holds both songs after both answers arrived, in this order.
        // Why:      a listener who pressed Undo keeps the restored song whichever read answers first.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // assertEquals(2, controller.uiState.queueSize);
        // ```
        assertEquals(bothSongs, controller.uiState.queueSize)
        awaitChosenRow(TRASHED_TITLE)
        assertTrue("the other song's dance continues", engine.playing)
        assertTrue("the deck still names the playing song", deckHas(TRASHED_TITLE))
        assertEquals(uriOf("$ALBUM_ID/$TRASHED_NAME"), engine.loadedUri)
    }

    /**
     * A read that began before a trash that removed the file and then errored does not bring the trashed song back.
     */
    @Test(timeout = CASE_LIMIT_MS)
    fun aReadBegunBeforeATrashThatErroredDoesNotBringTheTrashedSongBack() {
        controller.openLibrary(library())
        showHost()
        openMenuFor(OTHER_TITLE)
        composeTestRule.onNode(
            hasContentDescription(MOVE_TO_TRASH_LABEL, substring = true) and hasClickAction(),
        ).performClick()
        composeTestRule.waitUntil(timeoutMillis = WAIT_LIMIT_MS) {
            composeTestRule.onAllNodesWithContentDescription(UNDO_LABEL).fetchSemanticsNodes().isNotEmpty()
        }
        composeTestRule.waitUntil(timeoutMillis = WAIT_LIMIT_MS) {
            composeTestRule.onAllNodes(hasContentDescription(OTHER_TITLE, substring = true) and hasAnyAncestor(hasTestTag(TRACK_LIST_TAG))).fetchSemanticsNodes().isEmpty()
        }
        composeTestRule.waitForIdle()
        // What:     The receiver holds only Undo's read, which begins before the next move to the trash.
        // Why:      that read must not put the song the later trash removed back into the list.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const undoWalkRead = latch(); const releaseUndoWalk = latch();
        // ChosenFolderWalks.receiver = () => {
        //   if (walksSeen++ === 0) { undoWalkRead.countDown(); releaseUndoWalk.await(); }
        // };
        // ```
        val undoWalkRead: CountDownLatch = CountDownLatch(1)
        val releaseUndoWalk: CountDownLatch = CountDownLatch(1)
        /** Number of walks the receiver has seen so far. */
        val walksSeen = AtomicInteger(0)
        ChosenFolderWalks.receiver = { _, _ ->
            if (walksSeen.getAndIncrement() == 0) {
                undoWalkRead.countDown()
                releaseUndoWalk.await(WAIT_LIMIT_MS, TimeUnit.MILLISECONDS)
            }
        }
        pressUndo()
        composeTestRule.waitUntil(timeoutMillis = WAIT_LIMIT_MS) { undoWalkRead.count == 0L }
        openMenuFor(TRASHED_TITLE)
        // What:     The provider removes the file on delete, fails the delete call, and fails the next question.
        // Why:      the trash flow then reports DELETE_FAILED although the file is gone, which is the error path.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // provider.deleteRemovesThenFails = new IOException("invented existence read failure");
        // ```
        provider.deleteRemovesThenFails = IOException("invented existence read failure")
        composeTestRule.onNode(
            hasContentDescription(MOVE_TO_TRASH_LABEL, substring = true) and hasClickAction(),
        ).performClick()
        awaitErrorShown()
        releaseUndoWalk.countDown()
        /** Number of songs the library holds before anything is trashed. */
        val bothSongs: Int = library().size
        /** Number of songs left after one song is trashed. */
        val oneSong: Int = bothSongs - 1
        composeTestRule.waitUntil(timeoutMillis = WAIT_LIMIT_MS) {
            ShadowLog.getLogs().any { line -> line.msg == RECONCILED_LOG_START + bothSongs.toString() }
        }
        // What:     The other song is drawn again once Undo's restore and the trash's error read settled.
        // Why:      the restored song is the only one left in the folder.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // awaitChosenRow(OTHER_TITLE);
        // ```
        composeTestRule.waitUntil(timeoutMillis = WAIT_LIMIT_MS) {
            composeTestRule.onAllNodes(hasContentDescription(OTHER_TITLE, substring = true))
                .fetchSemanticsNodes().isNotEmpty()
        }
        composeTestRule.waitForIdle()
        assertEquals(oneSong, controller.uiState.queueSize)
        assertEquals(
            "the trashed song is not listed",
            0,
            composeTestRule.onAllNodes(
                hasContentDescription(TRASHED_TITLE, substring = true) and
                    hasAnyAncestor(hasTestTag(TRACK_LIST_TAG)),
            ).fetchSemanticsNodes().size,
        )
    }

    /** A folder read still in the host's background when the case ends keeps the host-test stand-ins until it stops. */
    @Test(timeout = CASE_LIMIT_MS)
    fun aFolderReadStillRunningWhenTheHostStopsNeverCallsTheNativeCache() {
        controller.openLibrary(library())
        showHost()
        // What:     The receiver holds the next trash's folder read until after the stand-ins are put back.
        // Why:      The read still runs in the host's background when the case's tear-down runs.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const entered = latch(); const release = latch();
        // ChosenFolderWalks.receiver = () => { entered.countDown(); release.await(); };
        // openMenuFor(TRASHED_TITLE);
        // composeTestRule.onNodeWithText(MOVE_TO_TRASH_LABEL).performClick();
        // assertTrue(entered.await());
        // ```
        val readEntered: CountDownLatch = CountDownLatch(1)
        val releaseRead: CountDownLatch = CountDownLatch(1)
        ChosenFolderWalks.receiver = { _, _ ->
            readEntered.countDown()
            releaseRead.await(WAIT_LIMIT_MS, TimeUnit.MILLISECONDS)
        }
        heldFolderWalk = releaseRead
        openMenuFor(TRASHED_TITLE)
        composeTestRule.onNode(
            hasContentDescription(MOVE_TO_TRASH_LABEL, substring = true) and hasClickAction(),
        ).performClick()
        composeTestRule.waitUntil(timeoutMillis = WAIT_LIMIT_MS) { readEntered.count == 0L }
    }
}

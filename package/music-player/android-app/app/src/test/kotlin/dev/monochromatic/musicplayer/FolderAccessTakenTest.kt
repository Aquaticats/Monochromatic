// Cases for a chosen folder whose access was taken away in Android's settings, and for messages that leave when
// what they told of has ended.
package dev.monochromatic.musicplayer
import dev.monochromatic.musicplayer.core.playSession

import android.Manifest
import android.app.Application
import android.app.NotificationManager
import android.content.Context
import android.content.Intent
import android.net.Uri
import android.provider.DocumentsContract
import androidx.test.core.app.ApplicationProvider
import dev.monochromatic.musicplayer.core.FirstRunInputs
import dev.monochromatic.musicplayer.core.FirstRunState
import dev.monochromatic.musicplayer.core.ReadOnlyFolderSituation
import dev.monochromatic.musicplayer.core.Session
import dev.monochromatic.musicplayer.core.buildLibrary
import dev.monochromatic.musicplayer.core.firstRunCopy
import dev.monochromatic.musicplayer.core.firstRunDecisionFor
import dev.monochromatic.musicplayer.core.readOnlyFolderFingerprint
import java.util.concurrent.Executor
import kotlinx.coroutines.runBlocking
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.Shadows.shadowOf

/** Name the invented chosen folder goes by. */
private const val FOLDER_NAME: String = "Card Album"

/** Longest one case may take. */
private const val CASE_MS: Long = 30_000L

/** Holds nothing and records which folder's list it was told to keep. */
private class KeptLists : MusicFolderHeldLists {
    /** Every folder named to [keepOnly], in order. */
    val kept: MutableList<String?> = mutableListOf()

    override fun keeps(folder: String): Boolean = false

    override fun read(folder: String): HeldList = HeldList(emptyList(), sealed = false)

    override fun write(folder: String, tracks: List<Pair<String, String>>, sealed: Boolean): Boolean = false

    override fun deleteClear(folder: String): Boolean = false

    override fun keepOnly(folder: String?) {
        kept.add(folder)
    }
}

/** Pins that nothing is concluded from a folder the app may no longer read. */
@RunWith(RobolectricTestRunner::class)
class FolderAccessTakenTest {
    private val app: Application = ApplicationProvider.getApplicationContext()

    private val tree: Uri =
        DocumentsContract.buildTreeDocumentUri("com.android.externalstorage.documents", "0000-0000:$FOLDER_NAME")

    private val tracks: List<Track> = listOf(Track(uri = "$tree/document/a", displayPath = "a.flac"))

    private var earlierWorker: Executor? = null

    @Before
    fun prepare() {
        earlierWorker = ReadOnlyFolderNotificationWorker.executor
        ReadOnlyFolderNotificationWorker.executor = Executor { task -> task.run() }
    }

    @After
    fun putBack() {
        earlierWorker?.let { worker -> ReadOnlyFolderNotificationWorker.executor = worker }
        LibraryRoot.clear(app)
    }

    /** Chooses the folder and holds its grant, then lets Android take the grant away. */
    private fun chooseAndTakeAccessAway() {
        LibraryRoot.save(app, tree)
        app.contentResolver.takePersistableUriPermission(tree, Intent.FLAG_GRANT_READ_URI_PERMISSION)
        assertEquals(tree, LibraryRoot.heldRoot(app))
        assertNull(LibraryRoot.folderAccessTaken(app))
        app.contentResolver.releasePersistableUriPermission(tree, Intent.FLAG_GRANT_READ_URI_PERMISSION)
    }

    @Test(timeout = CASE_MS)
    fun theFolderStaysChosenAndTheDeviceLibraryDoesNotTakeItsPlace() {
        shadowOf(app).grantPermissions(Manifest.permission.READ_MEDIA_AUDIO, Manifest.permission.READ_EXTERNAL_STORAGE)
        chooseAndTakeAccessAway()
        assertNull(LibraryRoot.heldRoot(app))
        assertEquals(tree, LibraryRoot.rememberedRoot(app))
        assertEquals(tree, LibraryRoot.folderAccessTaken(app))
        /** What a load answers. */
        val walk = runBlocking { LibrarySource.load(app) }
        assertFalse("nothing was listed, so nothing is concluded", walk.complete)
        assertEquals(emptyList<Track>(), walk.tracks)
    }

    @Test(timeout = CASE_MS)
    fun aPlayKeyResumesNothingFromTheFolderAndKeepsTheSelection() {
        chooseAndTakeAccessAway()
        /** What was saved while the folder could be read. */
        val read = StoredSessionRead(session = playSession(selected = tracks.first().uri), sealedSelection = null)
        /** What a play request is offered. */
        val outcome = runBlocking { ContextSavedSessionSource(app).chooseOfFolder(read) }
        assertNull(outcome.session)
        assertTrue(outcome.keepStoredSelection)
    }

    @Test(timeout = CASE_MS)
    fun aTrackThatFailsToOpenThenIsToldOfTheFolderNotOfTheFile() {
        chooseAndTakeAccessAway()
        assertEquals(FOLDER_NAME, nameOfFolderNotThere(app, "$tree/document/a"))
    }

    @Test(timeout = CASE_MS)
    fun closingTheLibraryTellsOfNoRemovedTrack() {
        /** Removed tracks told of. */
        val told: MutableList<String> = mutableListOf()
        /** Player with a selected track, as after a folder was opened. */
        val controller = PlayerController(ReportingAudioEngine())
        controller.onSelectedTrackRemoved = { path, _ -> told.add(path) }
        controller.openLibrary(tracks)
        controller.selectIndex(0)
        controller.closeLibrary()
        assertEquals(emptyList<String>(), told)
        assertEquals(0, controller.uiState.queueSize)
        assertNull(controller.currentSession().selected)
        // The same emptying by way of a listing does tell, so the probe above can see a removal.
        controller.openLibrary(tracks)
        controller.selectIndex(0)
        controller.reconcileBuilt(buildLibrary(emptyList()), feedSearch = false)
        assertEquals(listOf("a.flac"), told)
    }

    @Test(timeout = CASE_MS)
    fun thePlayerSaysTheFolderMayNoLongerBeReadRatherThanThatItIsEmpty() {
        /** Facts of an emptied player whose folder's grant is gone. */
        val inputs = FirstRunInputs(
            permissionGranted = false,
            heldFolderName = FOLDER_NAME,
            loading = false,
            trackCount = 0,
            canPromptForPermission = true,
            askedBefore = false,
            folderAccessTaken = true,
        )
        assertEquals(FirstRunState.FOLDER_ACCESS_TAKEN, firstRunDecisionFor(inputs).state)
        assertEquals(
            FirstRunState.FOLDER_NO_AUDIO,
            firstRunDecisionFor(inputs.copy(folderAccessTaken = false)).state,
        )
        /** Words of the state. */
        val copy = firstRunCopy(state = FirstRunState.FOLDER_ACCESS_TAKEN, folderName = FOLDER_NAME)
        assertTrue(copy.title.contains(FOLDER_NAME))
        assertEquals(dev.monochromatic.musicplayer.core.OPEN_FOLDER_LABEL, copy.primaryAction)
    }

    @Test(timeout = CASE_MS)
    fun theHeldListOfAFolderOutOfReachStays() {
        /** Lists the owner is given. */
        val lists = KeptLists()
        /** Owner that runs everything on this thread and opens no folder. */
        val owner = MusicFolderOwner(
            facadeFor = { _ -> error("no folder is opened") },
            gains = object : MusicFolderGains {
                override fun set(levels: List<Pair<String, MusicFolderLevel>>) = Unit

                override fun forget(uris: List<String>) = Unit
            },
            writes = object : MusicFolderWrites {
                override fun switched(folder: String?) = Unit

                override fun failed(folder: String, report: MusicFolderWriteFailureReport) = Unit

                override fun worked(folder: String) = Unit
            },
            control = Executor { task -> task.run() },
            heldLists = lists,
        )
        owner.follow(kept = { tree.toString() }) { null }
        owner.follow { null }
        assertEquals(listOf(tree.toString(), null), lists.kept)
    }

    @Test(timeout = CASE_MS)
    fun theFullDriveMessageLeavesWhenAWriteWorks() {
        shadowOf(app).grantPermissions(Manifest.permission.POST_NOTIFICATIONS)
        /** The system's notifications. */
        val manager: NotificationManager = app.getSystemService(Context.NOTIFICATION_SERVICE) as NotificationManager
        SessionStore.clearReadOnlyFolderNoticeSituation(app, readOnlyFolderFingerprint(tree.toString()))
        postReadOnlyFolderNotification(app, tree.toString(), ReadOnlyFolderSituation.FULL_DRIVE)
        assertEquals(1, manager.activeNotifications.size)
        /** Notices that decide on this thread. */
        val notices = MusicFolderNotices(context = app, decider = Executor { task -> task.run() })
        notices.worked(tree.toString())
        assertEquals(0, manager.activeNotifications.size)
    }
}

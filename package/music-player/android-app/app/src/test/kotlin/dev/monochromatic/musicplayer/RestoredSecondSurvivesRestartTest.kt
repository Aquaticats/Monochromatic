// Every saved value survives two restores and the saves those restores make.

package dev.monochromatic.musicplayer

import android.content.Context
import androidx.test.core.app.ApplicationProvider
import dev.monochromatic.musicplayer.core.FolderPlace
import dev.monochromatic.musicplayer.core.LastPlaceKeeper
import dev.monochromatic.musicplayer.core.PlaybackMode
import dev.monochromatic.musicplayer.core.Session
import dev.monochromatic.musicplayer.core.libraryMark
import kotlinx.coroutines.CompletableDeferred
import kotlinx.coroutines.runBlocking
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner

private const val FOLDER: String = "content://invented/tree/restart"
private const val TRACK_URI: String = "$FOLDER/document/one"
private const val TRACK_DISPLAY: String = "Restart/One.flac"
private const val SAVED_SECOND: Double = 11.0
private const val FOLDER_TIME: Long = 100L
private const val LATER_TIME: Long = 500L
private const val SAVED_VOLUME: Float = 0.4f
private val SAVED_MODE: PlaybackMode = PlaybackMode.SHUFFLE_PAGE

@RunWith(RobolectricTestRunner::class)
class RestoredSecondSurvivesRestartTest {
    private val context: Context = ApplicationProvider.getApplicationContext()
    private val tracks: List<Track> = listOf(Track(uri = TRACK_URI, displayPath = TRACK_DISPLAY))
    private val plaintext: ByteArray = "$TRACK_URI\n$TRACK_DISPLAY".toByteArray(Charsets.UTF_8)
    private var previousSeal: ((Context, ByteArray) -> ByteArray?)? = null
    private var previousOpen: ((Context, ByteArray) -> ByteArray?)? = null

    @Before
    fun startFromAnEmptyStore() {
        context.getSharedPreferences("session", Context.MODE_PRIVATE).edit().clear().commit()
        previousSeal = SessionStore.sealBytes
        previousOpen = SessionStore.openBytes
        SessionStore.sealBytes = { _, plain -> plain.reversedArray() }
        SessionStore.openBytes = { _, sealed -> sealed.reversedArray() }
    }

    @After
    fun putTheHooksBack() {
        previousSeal?.let { hook -> SessionStore.sealBytes = hook }
        previousOpen?.let { hook -> SessionStore.openBytes = hook }
    }

    /** Restores the chosen folder's place on one launch, as the service's folder restore does. */
    private fun restoreFolder(
        controller: PlayerController,
        keeper: LastPlaceKeeper,
        read: StoredSessionRead,
    ) = runBlocking {
        controller.applySettings(read.session)
        controller.beginLoad()
        controller.finishLoad(tracks, read.session.copy(selected = null, selectedDisplay = null))
        keeper.awaiting = true
        FolderPlaceRestore(
            controller = controller,
            keeper = keeper,
            walkEnded = { true },
        ).apply(
            FolderPlaceQuestion(
                folder = FOLDER,
                read = read,
                answer = CompletableDeferred(FolderPlace(null, TRACK_DISPLAY, SAVED_SECOND, FOLDER_TIME)),
                openNow = { SelectionOpen.Opened(plaintext) },
                awaitOpen = { SelectionOpen.Opened(plaintext) },
                requestNumber = controller.requestNumber,
            ),
        )
    }

    @Test(timeout = 30_000L)
    fun everySavedValueSurvivesTwoRestoresAndTheirSaves() {
        SessionStore.save(
            context = context,
            session = Session(
                selected = TRACK_URI,
                selectedDisplay = TRACK_DISPLAY,
                positionSecs = SAVED_SECOND,
                volume = SAVED_VOLUME,
                playbackMode = SAVED_MODE,
                placeLibrary = libraryMark(TRACK_URI),
                placeWrittenAtNanos = FOLDER_TIME,
            ),
        )
        assertTrue("the seed session was written", SessionStore.awaitPendingSaves(limitMs = 5_000L))
        assertEquals(SAVED_MODE, SessionStore.read(context).session.playbackMode)

        for (launch in 1..2) {
            val engine = ReportingAudioEngine()
            val controller = PlayerController(engine)
            val folderWrites: MutableList<Triple<String, Double, Long>> = mutableListOf()
            val keeper = LastPlaceKeeper(
                keepInFolder = { _, track, position, time -> folderWrites.add(Triple(track, position, time)) },
                nowNanos = { LATER_TIME },
                later = { _, _ -> },
                saveAgain = {},
            )
            var restored: Boolean = false
            runBlocking { restoreFolder(controller, keeper, SessionStore.read(context)) }
            restored = true
            controller.onPersist = {
                if (restored) {
                    SessionStore.save(
                        context = context,
                        session = keeper.stamp(controller.currentSession(), controller.uiState.playing, false),
                    )
                }
            }
            controller.onPersist?.invoke()
            assertEquals("launch $launch seeks the saved second", listOf(SAVED_SECOND), engine.seeks)
            assertTrue("launch $launch wrote its save", SessionStore.awaitPendingSaves(limitMs = 5_000L))

            val stored: Session = SessionStore.read(context).session
            assertEquals("launch $launch keeps the second", SAVED_SECOND, stored.positionSecs, 0.0)
            assertEquals("launch $launch keeps the folder's time", FOLDER_TIME, stored.placeWrittenAtNanos)
            assertEquals("launch $launch keeps the volume", SAVED_VOLUME, stored.volume, 0.0f)
            assertEquals("launch $launch keeps the playback mode", SAVED_MODE, stored.playbackMode)
            assertEquals("launch $launch did not write the folder", emptyList<Triple<String, Double, Long>>(), folderWrites)
            val opened: Session = SessionStore.load(context)
            assertEquals("launch $launch keeps the track", TRACK_URI, opened.selected)
            assertEquals("launch $launch keeps the track's name", TRACK_DISPLAY, opened.selectedDisplay)
        }
    }
}

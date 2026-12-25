// The restored place survives repeated restarts: the save that follows a finished load keeps the restored
// second, its folder time and every other saved value.

package dev.monochromatic.musicplayer

import android.content.Context
import androidx.test.core.app.ApplicationProvider
import dev.monochromatic.musicplayer.core.FolderPlace
import dev.monochromatic.musicplayer.core.LastPlaceKeeper
import dev.monochromatic.musicplayer.core.PlaybackMode
import dev.monochromatic.musicplayer.core.Session
import dev.monochromatic.musicplayer.core.libraryMark
import java.util.concurrent.atomic.AtomicBoolean
import kotlinx.coroutines.CompletableDeferred
import kotlinx.coroutines.runBlocking
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Before
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner

/** Invented chosen folder. */
private const val FOLDER: String = "content://invented/tree/restart"

/** Invented address of the saved track below [FOLDER]. */
private const val TRACK_URI: String = "$FOLDER/document/one"

/** Invented display path of the saved track. */
private const val TRACK_DISPLAY: String = "Restart/One.flac"

/** The saved second a person paused at. */
private const val SAVED_SECOND: Double = 11.0

/** Time the folder's place was written, in nanoseconds. */
private const val FOLDER_TIME: Long = 100L

/** Time the test's clock reads on every later save, newer than [FOLDER_TIME]. */
private const val LATER_TIME: Long = 500L

/** Volume kept beside the place. */
private const val SAVED_VOLUME: Float = 0.4f

/** Playback mode kept beside the place. */
private val SAVED_MODE: PlaybackMode = PlaybackMode.SHUFFLE_PAGE

/**
 * Stand-in for the engine's report, which the Rust test `a_sought_second_is_reported_as_soon_as_it_is_asked_and_until_the_worker_applies_it`
 * pins: a load opening reports the second it was asked for, and after its descriptor opens the engine still reports
 * that second while the worker applies the seek. No claim about the real engine rests on this stand-in alone.
 */
private class RestoredSecondEngine : AudioEngine {
    /** Track the engine was asked to load, or null when none was. */
    var loadedUri: String? = null

    /** Load still opening its descriptor, or null after [finishOpening]. */
    private var pending: PendingLoad? = null

    /** Second the engine reports after the descriptor opened, held while the worker applies the seek. */
    private var heldSecond: Double = 0.0

    /** Every seek asked of this engine, in order. */
    val seeks: MutableList<Double> = mutableListOf()

    private var onOpenedFromSilence: (() -> Unit)? = null

    private var onPlayingChanged: ((Boolean) -> Unit)? = null

    private var playing: Boolean = false

    override fun load(uri: String, play: Boolean, savedSessionGain: Float?) {
        loadedUri = uri
        pending = PendingLoad(generation = 1, uri = uri, play = play)
        heldSecond = 0.0
        playing = play
    }

    override fun seekTo(positionSec: Double) {
        seeks += positionSec
        val opening: PendingLoad? = pending
        if (opening != null) {
            opening.seekSec = positionSec
        } else {
            heldSecond = positionSec
        }
    }

    /** The descriptor open finished; the load's seek is still on its way, as in the real engine. */
    fun finishOpening() {
        val opening: PendingLoad = pending ?: error("no load is opening")
        pending = null
        heldSecond = opening.seekSec ?: 0.0
        onOpenedFromSilence?.invoke()
    }

    override fun positionSec(): Double = when {
        loadedUri == null -> 0.0
        pending != null -> pending?.seekSec ?: 0.0
        else -> heldSecond
    }

    override fun keepsCurrentWhileOpening(): Boolean = loadedUri != null

    override fun loadBehindCurrent(uri: String, play: Boolean, savedSessionGain: Float?) {
        load(uri, play, savedSessionGain)
    }

    override fun opensFromSilence(): Boolean = pending != null

    override fun setOnOpenedFromSilence(callback: () -> Unit) {
        onOpenedFromSilence = callback
    }

    override fun setOnOpened(callback: (String) -> Unit) {
    }

    override fun setOnPlayingChanged(callback: (Boolean) -> Unit) {
        onPlayingChanged = callback
    }

    override fun setOnTrackEnded(callback: () -> Unit) {
    }

    override fun setOnLoadFailed(callback: (uri: String, reason: LoadFailure) -> Unit) {
    }

    override fun setOnReadFailed(callback: () -> Unit) {
    }

    override fun setOnPausedByPhone(callback: () -> Unit) {
    }

    override fun setOnOutputReturned(callback: () -> Unit) {
    }

    override fun play() {
        playing = true
        onPlayingChanged?.invoke(true)
    }

    override fun pause() {
        playing = false
        onPlayingChanged?.invoke(false)
    }

    override fun unload() {
        loadedUri = null
        pending = null
        heldSecond = 0.0
    }

    override fun setVolume(volume: Float) {
    }

    override fun knownGain(uri: String): Float? = null

    override fun durationSec(): Double = 0.0

    override fun playWhenReady(): Boolean = playing

    override fun needsFilesUnder(folder: String): Boolean = false

    override fun playOpening() {
    }

    override fun seekOpening(positionSec: Double) {
        seekTo(positionSec)
    }

    override fun cancelOpening(): LeftBehind? = null

    override fun loadInPlaceOfUnplayable(load: () -> Unit) {
        load()
    }

    override fun release() {
    }
}

/** One launch's controller, engine and keeper, with the service's save gate. */
private class Launch(private val context: Context) {
    /** Whether the service's session gate lets a save through, false until the load finished. */
    private val restored: AtomicBoolean = AtomicBoolean(false)

    /** Folder writes asked of this launch. */
    val folderWrites: MutableList<Triple<String, Double, Long>> = mutableListOf()

    /** Engine reporting the same seconds the real one reports. */
    val engine: RestoredSecondEngine = RestoredSecondEngine()

    /** Controller wired to [engine]. */
    val controller: PlayerController = PlayerController(engine)

    /** Keeper with a clock newer than the stored place. */
    val keeper: LastPlaceKeeper = LastPlaceKeeper(
        keepInFolder = { _, track, position, time -> folderWrites.add(Triple(track, position, time)) },
        nowNanos = { LATER_TIME },
        later = { _, _ -> },
        saveAgain = {},
    )

    init {
        controller.onPersist = {
            if (restored.get()) {
                save()
            }
        }
    }

    /** Saves the stamped session the way the service does. */
    fun save() {
        SessionStore.save(
            context = context,
            session = keeper.stamp(
                session = controller.currentSession(),
                playing = controller.uiState.playing,
                leavingFront = false,
            ),
        )
    }

    /** Lets saves through once the library load delivered, as the service does. */
    fun openTheSaveGate() {
        restored.set(true)
    }
}

/** The restored second and the other saved values survive the save that follows the restore. */
@RunWith(RobolectricTestRunner::class)
class RestoredSecondSurvivesRestartTest {
    /** Application context whose preference file the store reads and writes. */
    private val context: Context = ApplicationProvider.getApplicationContext()

    /** The library holding the saved track. */
    private val tracks: List<Track> = listOf(Track(uri = TRACK_URI, displayPath = TRACK_DISPLAY))

    /** Plaintext bytes the sealed selection opens to. */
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
    private fun restoreFolder(launch: Launch, read: StoredSessionRead) = runBlocking {
        launch.controller.applySettings(read.session)
        launch.controller.beginLoad()
        launch.controller.finishLoad(tracks, read.session.copy(selected = null, selectedDisplay = null))
        launch.keeper.awaiting = true
        launch.openTheSaveGate()
        FolderPlaceRestore(
            controller = launch.controller,
            keeper = launch.keeper,
            walkEnded = { true },
        ).apply(
            FolderPlaceQuestion(
                folder = FOLDER,
                read = read,
                answer = CompletableDeferred(FolderPlace(null, TRACK_DISPLAY, SAVED_SECOND, FOLDER_TIME)),
                openNow = { SelectionOpen.Opened(plaintext) },
                awaitOpen = { SelectionOpen.Opened(plaintext) },
                requestNumber = launch.controller.requestNumber,
            ),
        )
    }

    @Test(timeout = 30_000L)
    fun anOpenedLoadKeepsTheRestoredSecondAndEveryOtherSavedValue() {
        // The place a person left: paused at SAVED_SECOND in the chosen folder, at FOLDER_TIME.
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
        // First launch: restore the folder's place, then the engine's descriptor opens while the seek is on its way.
        val first: Launch = Launch(context)
        restoreFolder(first, SessionStore.read(context))
        first.engine.finishOpening()
        assertEquals("the first launch seeks the saved second", listOf(SAVED_SECOND), first.engine.seeks)
        SessionStore.awaitPendingSaves(limitMs = 5_000L)
        val afterFirst: Session = SessionStore.read(context).session
        assertEquals("the restore's save kept the second", SAVED_SECOND, afterFirst.positionSecs, 0.0)
        assertEquals("the app's place kept the folder's time", FOLDER_TIME, afterFirst.placeWrittenAtNanos)
        assertEquals("the volume stayed", SAVED_VOLUME, afterFirst.volume, 0.0f)
        assertEquals("the playback mode stayed", SAVED_MODE, afterFirst.playbackMode)
        val openedAfterFirst: Session = SessionStore.load(context)
        assertEquals("the track stayed", TRACK_URI, openedAfterFirst.selected)
        assertEquals("the track's name stayed", TRACK_DISPLAY, openedAfterFirst.selectedDisplay)
        assertEquals("the app did not write the folder", emptyList<Triple<String, Double, Long>>(), first.folderWrites)

        // Second launch, opened again with no touch in between: the place is still the saved second.
        val second: Launch = Launch(context)
        restoreFolder(second, SessionStore.read(context))
        assertEquals("the second launch seeks the saved second", listOf(SAVED_SECOND), second.engine.seeks)
        second.engine.finishOpening()
        SessionStore.awaitPendingSaves(limitMs = 5_000L)
        val afterSecond: Session = SessionStore.read(context).session
        assertEquals("the second launch's save kept the second", SAVED_SECOND, afterSecond.positionSecs, 0.0)
        assertEquals("the app's place still keeps the folder's time", FOLDER_TIME, afterSecond.placeWrittenAtNanos)
        assertEquals(
            "the app wrote no folder place again",
            emptyList<Triple<String, Double, Long>>(),
            second.folderWrites,
        )
    }
}

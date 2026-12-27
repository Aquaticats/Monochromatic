package dev.monochromatic.musicplayer

import android.content.Context
import android.content.Intent
import android.net.Uri
import android.provider.DocumentsContract
import dev.monochromatic.musicplayer.core.FolderWalkResult
import java.util.concurrent.CountDownLatch
import java.util.concurrent.Executors
import java.util.concurrent.LinkedBlockingQueue
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.runBlocking
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.RuntimeEnvironment
import org.robolectric.Shadows.shadowOf

/** Limit of one case. */
private const val CASE_MS: Long = 20_000L

/** Tracks of the invented large library. */
private const val LARGE_LIBRARY: Int = 5_000

/** Nanoseconds in one microsecond. */
private const val NANOS_PER_MICRO: Long = 1_000L

/** Stand-in library: hands out what the case queues and records what is sent; [hang] keeps every call inside. */
private class Library(private val hang: CountDownLatch? = null) : MusicFolderFacade {
    val answers: LinkedBlockingQueue<Any> = LinkedBlockingQueue()
    val recorded: MutableList<MusicFolderMeasuredLevel> = mutableListOf()
    var flushes: Int = 0

    override fun start() {
        hang?.await()
    }

    override fun nextEvent(): MusicFolderAnswer? = answers.take() as? MusicFolderAnswer

    override fun look(walk: FolderWalkResult) {
        hang?.await()
    }

    override fun trackUriOf(path: String): String = path

    override fun recordMeasured(level: MusicFolderMeasuredLevel) {
        recorded.add(level)
    }

    override fun flush() {
        flushes += 1
    }

    override fun keepPlace(trackUri: String, positionSecs: Double, writtenAtNanos: Long) = Unit

    override fun close() {
        hang?.await()
    }
}

/** What is measured for a folder that holds its own levels, and where it goes. */
@RunWith(RobolectricTestRunner::class)
class MusicFolderMeasuringTest {
    private val context: Context = RuntimeEnvironment.getApplication()

    private val tree: Uri =
        DocumentsContract.buildTreeDocumentUri("com.android.externalstorage.documents", "primary:Music")

    private val folder: String = tree.toString()

    private val track: String = "$folder/document/One.flac"

    private val library = Library()

    /** Levels that reached the table of gains. */
    private val table: MutableList<String> = mutableListOf()

    /** Tracks reported as not written. */
    private val notWritten: LinkedBlockingQueue<List<String>> = LinkedBlockingQueue()

    /** Stands for the table and the teller of writes. */
    private val listener = object : MusicFolderGains, MusicFolderWrites {
        override fun set(levels: List<Pair<String, MusicFolderLevel>>) {
            table.addAll(levels.map { (uri, _) -> uri })
        }

        override fun forget(uris: List<String>) = Unit

        override fun switched(folder: String?) = Unit

        override fun failed(folder: String, report: MusicFolderWriteFailureReport) = Unit

        override fun worked(folder: String) = Unit
    }

    private val owner = MusicFolderOwner(
        facadeFor = { _ -> library },
        gains = listener,
        writes = listener,
        control = { task -> task.run() },
        notWritten = { uris -> notWritten.put(uris) },
    )

    /** Music files the measurer opened. */
    private val opened: MutableList<String> = mutableListOf()

    @Before
    fun chooseTheFolder() {
        LibraryRoot.save(context, tree)
        context.contentResolver.takePersistableUriPermission(tree, Intent.FLAG_GRANT_READ_URI_PERMISSION)
        MusicFolderProcessOwner.replaceForTests(owner)
        MusicFolderMeasuring.stampOf = { _, _ -> FileStamp("One.flac", 10L, 1_000L) }
        MusicFolderMeasuring.measureFile = { _, uri, _, _ ->
            opened.add(uri.toString())
            doubleArrayOf(0.5, 2.0, 0.25, 180.0)
        }
    }

    @After
    fun putBack() {
        library.answers.put(Unit)
        MusicFolderProcessOwner.replaceForTests(null)
        MusicFolderMeasuring.resetForTests()
    }

    /** Opens the folder and answers its first look with [levels] held in the file. */
    private fun answerFirstLook(levels: List<MusicFolderLevel> = emptyList()) {
        owner.follow { folder }
        library.answers.put(
            MusicFolderAnswer.Written(levels, emptyList(), recordsWritten = 0, failure = null, looked = true),
        )
        runBlocking { owner.known.await(folder) }
    }

    /** A film without sound is its own outcome, neither measured nor a failure. */
    @Test(timeout = CASE_MS)
    fun aFileWithoutSoundIsNeitherMeasuredNorAFailure() {
        answerFirstLook()
        MusicFolderMeasuring.measureFile = { _, _, _, _ -> doubleArrayOf(1.0) }
        assertEquals(SweepOutcome.NO_SOUND, runBlocking { measureAndCache(context, Uri.parse(track), Dispatchers.IO) })
        assertTrue(library.recorded.isEmpty())
    }

    /** A measured level goes to the folder with the size and time the file had before it was read. */
    @Test(timeout = CASE_MS)
    fun aMeasuredLevelCarriesTheSizeAndTimeFromBeforeTheRead() {
        answerFirstLook()
        /** Size the invented file has; it grows while it is read. */
        var size = 10L
        MusicFolderMeasuring.stampOf = { _, _ -> FileStamp("One.flac", size, 1_000L) }
        MusicFolderMeasuring.measureFile = { _, _, _, _ ->
            size = 20L
            doubleArrayOf(0.5, 2.0, 0.25, 180.0)
        }
        assertEquals(SweepOutcome.MEASURED, runBlocking { measureAndCache(context, Uri.parse(track), Dispatchers.IO) })
        assertEquals(10L, library.recorded.single().sizeBytes)
        assertEquals(listOf(track), table)
        assertTrue(owner.known.measuredWhole(track))
    }

    /** A track that starts playing takes the file's level and opens nothing. */
    @Test(timeout = CASE_MS)
    fun aLevelInTheFileIsPlayedWithoutOpeningTheTrack() {
        answerFirstLook(listOf(MusicFolderLevel(path = track, gain = 0.75f, kind = 2)))
        /** What a start of the track is told. */
        val gain: Float? = runBlocking {
            MusicFolderMeasuring.gainForPlayback(context, track) { error("the private cache was asked") }
        }
        assertEquals(0.75f, gain)
        assertEquals(emptyList<String>(), opened)
    }

    /** A track the full gain table has no room for starts with the file's level, which nobody waits for. */
    @Test(timeout = CASE_MS)
    fun aLevelTheTableHasNoRoomForStandsInMemoryAtTheStart() {
        answerFirstLook(listOf(MusicFolderLevel(path = track, gain = 0.75f, kind = 2)))
        assertEquals(0.75f, MusicFolderMeasuring.gainInMemory(context, track, table = { null }))
        assertEquals("the table goes first", 0.25f, MusicFolderMeasuring.gainInMemory(context, track, table = { 0.25f }))
        assertEquals(null, MusicFolderMeasuring.gainInMemory(context, "$track.unknown", table = { null }))
    }

    /** A played track the file lacks is measured into the folder and written at once. */
    @Test(timeout = CASE_MS)
    fun aPlayedTrackTheFileLacksIsMeasuredIntoIt() {
        answerFirstLook()
        runBlocking { MusicFolderMeasuring.gainForPlayback(context, track) { error("the private cache was asked") } }
        assertEquals(1, library.recorded.size)
        assertEquals(1, library.flushes)
    }

    /** After a failed write what was kept goes to the private cache once, and later tracks take that way. */
    @Test(timeout = CASE_MS)
    fun aFailedWriteKeepsTheLevelPrivatelyOnce() {
        answerFirstLook()
        /** Levels stored privately. */
        val stored: MutableList<String> = mutableListOf()
        MusicFolderMeasuring.keepPrivately = { _, _, level -> stored.add(level.trackUri) }
        runBlocking { measureAndCache(context, Uri.parse(track), Dispatchers.IO) }
        library.answers.put(
            MusicFolderAnswer.Written(
                levels = emptyList(),
                noLongerCounting = emptyList(),
                recordsWritten = 0,
                failure = MusicFolderWriteFailureReport(4, null, false, null),
                kept = listOf(track),
            ),
        )
        /** The tracks the owner reported. */
        val kept: List<String> = notWritten.take()
        MusicFolderMeasuring.keepNotWritten(context, kept)
        MusicFolderMeasuring.keepNotWritten(context, kept)
        assertEquals(listOf(track), stored)
        assertEquals(MusicFolderPlace.PRIVATE, owner.known.placeOf(folder))
        /** What a later start of a track is told. */
        val later: Float? = runBlocking {
            MusicFolderMeasuring.gainForPlayback(context, "$folder/document/Two.flac") { 0.125f }
        }
        assertEquals(0.125f, later)
    }

    /**
     * The order an emulator saw every track decoded again in: levels in the folder's file, a card pulled while
     * measuring so that a write fails, the card back. The folder still counts as refusing writes until one works,
     * and what its file holds is measured already all the same.
     */
    @Test(timeout = CASE_MS)
    fun aFailedWriteDoesNotMakeTheFileHeldTracksUnmeasuredAgain() {
        PeakSweepService.resetStartStateForTests()
        /** Tracks the file holds whole measurements of. */
        val held: List<String> = listOf("$folder/document/Two.flac", "$folder/document/Three.flac")
        answerFirstLook(held.map { uri -> MusicFolderLevel(path = uri, gain = 0.5f, kind = 2) })
        MusicFolderMeasuring.keepPrivately = { _, _, _ -> }
        runBlocking { measureAndCache(context, Uri.parse(track), Dispatchers.IO) }
        library.answers.put(
            MusicFolderAnswer.Written(
                levels = emptyList(),
                noLongerCounting = emptyList(),
                recordsWritten = 0,
                failure = MusicFolderWriteFailureReport(4, null, false, null),
                kept = listOf(track),
            ),
        )
        notWritten.take()
        assertEquals(MusicFolderPlace.PRIVATE, owner.known.placeOf(folder))
        PeakSweepService.startIfNeeded(context, held + track)
        assertNull("nothing is left to measure", startedService())
        PeakSweepService.startIfNeeded(context, held + "$folder/document/New.flac")
        assertNotNull("a track the file lacks starts the service", startedService())
    }

    /** A file that changed after it was measured gets no private entry with the old level. */
    @Test(timeout = CASE_MS)
    fun aChangedFileIsNotKeptPrivately() {
        answerFirstLook()
        /** Levels stored privately. */
        val stored: MutableList<String> = mutableListOf()
        MusicFolderMeasuring.keepPrivately = { _, _, level -> stored.add(level.trackUri) }
        runBlocking { measureAndCache(context, Uri.parse(track), Dispatchers.IO) }
        MusicFolderMeasuring.stampOf = { _, _ -> FileStamp("One.flac", 11L, 1_000L) }
        MusicFolderMeasuring.keepNotWritten(context, listOf(track))
        assertEquals(emptyList<String>(), stored)
    }

    /** A library that could not be opened sends measuring to the private cache. */
    @Test(timeout = CASE_MS)
    fun aLibraryThatCannotBeOpenedLeavesThePrivateWay() {
        owner.follow { folder }
        library.answers.put(MusicFolderAnswer.Opened(emptyList(), emptyList(), failed = true))
        assertEquals(MusicFolderPlace.PRIVATE, runBlocking { owner.known.await(folder) })
    }

    /** So does one that ends without a word. */
    @Test(timeout = CASE_MS)
    fun aLibraryThatEndsLeavesThePrivateWay() {
        owner.follow { folder }
        library.answers.put(Unit)
        assertEquals(MusicFolderPlace.PRIVATE, runBlocking { owner.known.await(folder) })
    }

    /** With the folder hanging in every call, what the screen, the cache and a track's start ask returns. */
    @Test(timeout = CASE_MS)
    fun aHangingFolderHoldsNobodyWhoAsks() {
        /** Never released until the case ends. */
        val gate = CountDownLatch(1)
        /** The owner with its real kind of thread. */
        val hanging = MusicFolderOwner(
            facadeFor = { _ -> Library(gate) },
            gains = listener,
            writes = listener,
            control = Executors.newSingleThreadExecutor(),
        )
        MusicFolderProcessOwner.replaceForTests(hanging)
        hanging.follow { folder }
        hanging.offerWalk(folder, FolderWalkResult(emptyList(), emptyList(), true)) { folder }
        hanging.listOf(folder)
        hanging.flush()
        assertTrue(MusicFolderPrivateViews.holdBack(context, listOf(Track(uri = track, displayPath = "One.flac"))))
        assertEquals(MusicFolderPlace.ASKING, hanging.known.placeOf(folder))
        assertEquals(emptyList<String>(), opened)
        gate.countDown()
    }

    /** The service a start asked for, or null when none was started. */
    private fun startedService(): Intent? =
        shadowOf(RuntimeEnvironment.getApplication()).nextStartedService

    /** A launch asks whether there is work only once the folder answered, and finds none. */
    @Test(timeout = CASE_MS)
    fun aLaunchStartsNoMeasuringForWhatTheFileHolds() {
        PeakSweepService.resetStartStateForTests()
        owner.follow { folder }
        /** Invented tracks, all of them measured in the file. */
        val tracks: List<String> = (0 until LARGE_LIBRARY).map { number -> "$folder/document/$number.flac" }
        PeakSweepService.startIfNeeded(context, tracks)
        assertNull("nothing is known yet", startedService())
        library.answers.put(
            MusicFolderAnswer.Written(
                tracks.map { uri -> MusicFolderLevel(path = uri, gain = 0.5f, kind = 2) },
                emptyList(),
                recordsWritten = 0,
                failure = null,
                looked = true,
            ),
        )
        runBlocking { owner.known.await(folder) }
        PeakSweepService.startIfNeeded(context, tracks)
        assertNull(startedService())
        PeakSweepService.startIfNeeded(context, tracks + "$folder/document/New.flac")
        assertNotNull("a track the file lacks starts the service", startedService())
    }

    /** With 5,000 levels in the file a launch and a background check open no music file. */
    @Test(timeout = CASE_MS)
    fun aLargeLibraryWithEveryLevelOpensNoMusicFile() {
        /** The invented tracks. */
        val tracks: List<String> = (0 until LARGE_LIBRARY).map { number -> "$folder/document/$number.flac" }
        answerFirstLook(tracks.map { uri -> MusicFolderLevel(path = uri, gain = 0.5f, kind = 2) })
        /** Start of the timed part. */
        val started: Long = System.nanoTime()
        /** Tracks the service would measure. */
        val missing: List<String> = tracks.filterNot(owner.known::measuredWhole)
        /** Time the question took. */
        val micros: Long = (System.nanoTime() - started) / NANOS_PER_MICRO
        println("unchanged plan of " + LARGE_LIBRARY + " tracks: " + micros + " us")
        assertEquals(emptyList<String>(), missing)
        assertEquals(emptyList<String>(), opened)
        assertEquals(0, library.recorded.size)
    }
}

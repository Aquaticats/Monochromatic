// Cases of the measuring service's list and worker count: it walks only when the app holds no list, measures a song
// a rescan just added from the app's held list, and measures with one thread while another app is visible and with
// several while the player is alone in front, changing while the run goes on.

package dev.monochromatic.musicplayer

import android.Manifest
import android.app.Application
import android.app.KeyguardManager
import android.content.ComponentName
import android.content.Intent
import android.content.Context
import android.net.Uri
import android.os.Looper
import android.os.PowerManager
import android.os.Process
import android.provider.DocumentsContract
import android.provider.DocumentsContract.Document
import android.provider.MediaStore
import androidx.test.core.app.ApplicationProvider
import dev.monochromatic.musicplayer.core.FolderWalkGate
import dev.monochromatic.musicplayer.core.FolderWalkResult
import dev.monochromatic.musicplayer.core.MediaStoreMark
import dev.monochromatic.musicplayer.core.SweepLedger
import dev.monochromatic.musicplayer.core.SweepLook
import dev.monochromatic.musicplayer.core.TrackSignatures
import java.io.File
import java.util.Collections
import java.util.concurrent.LinkedBlockingQueue
import java.util.concurrent.Semaphore
import java.util.concurrent.TimeUnit
import java.util.concurrent.atomic.AtomicInteger
import java.util.concurrent.ConcurrentHashMap
import kotlinx.coroutines.runBlocking
import kotlinx.coroutines.withContext
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.Robolectric
import org.robolectric.RobolectricTestRunner
import org.robolectric.Shadows.shadowOf
import org.robolectric.android.controller.ActivityController
import org.robolectric.android.controller.ServiceController

/** Authority of the storage provider the chosen folder lies on. */
private const val STORAGE_AUTHORITY: String = "com.android.externalstorage.documents"

/** Songs one concurrency case measures: several times the foreground worker count. */
private val SONGS: Int = FOREGROUND_SWEEP_WORKERS * 4

/** How long a case waits for something that should happen, in seconds. */
private const val PATIENCE_SECONDS: Long = 30L

/** Longest one case may take in milliseconds. */
private const val CASE_LIMIT_MS: Long = 120_000L

/** Preference file holding the stored look, cleared before each case. */
private const val SWEEP_LOOK_PREFS: String = "sweep_look"

/** File of the sealed sweep ledger, cleared before each case. */
private const val LEDGER_FILE: String = "sweep-ledger.bin"

/** Stand-in folder's library: waits for the answers the case queues and records nothing. */
private class AnsweringLibrary : MusicFolderFacade {
    // Answers the folder's answer thread takes in order.
    private val answers: LinkedBlockingQueue<Any> = LinkedBlockingQueue()

    // Hands one answer to the answer thread.
    fun answer(answer: MusicFolderAnswer) {
        answers.put(answer)
    }

    // Does nothing on start.
    override fun start() = Unit

    // Waits for the next answer, or null once closed.
    override fun nextEvent(): MusicFolderAnswer? = answers.take() as? MusicFolderAnswer

    // Ignores a look.
    override fun look(walk: FolderWalkResult) = Unit

    // Names a path as written.
    override fun trackUriOf(path: String): String = path

    // Ignores the place.
    override fun keepPlace(trackUri: String, positionSecs: Double, writtenAtNanos: Long) = Unit

    // Ends the answer thread.
    override fun close() {
        answers.put(Unit)
    }
}

@RunWith(RobolectricTestRunner::class)
class PeakSweepServiceListTest {
    // The test's application.
    private val application: Application = ApplicationProvider.getApplicationContext()

    // Context handed to the folder's owner.
    private val context: Context = application

    // Chosen folder's tree URI.
    private val tree: Uri = DocumentsContract.buildTreeDocumentUri(STORAGE_AUTHORITY, "primary:Music")

    // Text of the chosen folder used as its key.
    private val folder: String = tree.toString()

    // What is known of the folder's file.
    private val known: MusicFolderKnownLevels = MusicFolderKnownLevels(later = { action -> action() })

    // Stand-in folder library.
    private val library = AnsweringLibrary()

    // Every song the measuring seam measured, in the order it ended.
    private val measured: MutableList<String> = Collections.synchronizedList(mutableListOf())

    // Decodes running now.
    private val running = AtomicInteger(0)

    // Priority of this thread when it started each decode, in the order the decodes started.
    private val startedPriorities: MutableList<Int> = Collections.synchronizedList(mutableListOf())

    // Threads that asked the native library to read behind the playing song.
    private val gaveWay: MutableSet<String> = ConcurrentHashMap.newKeySet()

    // Decodes that ran without their thread having asked to read behind the playing song.
    private val decodedWithoutGivingWay = AtomicInteger(0)

    // Lets one decode end for each permit, the one that waits longest first. Without that order a worker that ended
    // its song takes the permit of one that still waits, whose decode then never ends.
    private val finish = Semaphore(0, true)

    // Service built by the case, destroyed after it.
    private var service: ServiceController<PeakSweepService>? = null

    // Activity the player opened, paused or closed by the case.
    private var player: ActivityController<MainActivity>? = null

    // Whether the case already paused the player, so teardown pauses it once.
    private var playerPaused: Boolean = false

    // Puts the owner, seams and process state in place before each case.
    @Before
    fun setUp() {
        TrackSignatures.clear()
        TrackCacheMetadata.clear()
        HeldTrackFacts.clear()
        MeasureInvalidation.take()
        LibraryRoot.clear(context)
        LibraryRoot.save(context, tree)
        context.contentResolver.takePersistableUriPermission(tree, Intent.FLAG_GRANT_READ_URI_PERMISSION)
        ClearedFiles.clear(context)
        shadowOf(application).grantPermissions(
            Manifest.permission.READ_MEDIA_AUDIO,
            Manifest.permission.READ_EXTERNAL_STORAGE,
        )
        known.switched(folder)
        val owner = MusicFolderOwner(
            facadeFor = { _ -> library },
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
            known = known,
        )
        MusicFolderProcessOwner.replaceForTests(owner)
        owner.follow { folder }
        library.answer(MusicFolderAnswer.Written(emptyList(), emptyList(), recordsWritten = 0, failure = null, looked = true))
        runBlocking { known.await(folder) }
        MusicFolderMeasuring.stampOf = { _, uri -> FileStamp(uri.toString(), 10L, 1_000L) }
        PrivateCacheCalls.giveWayOnThisThread = { gaveWay.add(Thread.currentThread().toString()) }
        MusicFolderMeasuring.measureFile = { _, uri, stamp, _ ->
            if (Thread.currentThread().toString() !in gaveWay) {
                decodedWithoutGivingWay.incrementAndGet()
            }
            startedPriorities.add(Process.getThreadPriority(Process.myTid()))
            running.incrementAndGet()
            try {
                check(finish.tryAcquire(PATIENCE_SECONDS, TimeUnit.SECONDS)) { "the case never let a decode end" }
                measured.add(stamp.name)
            } finally {
                running.decrementAndGet()
            }
            doubleArrayOf(0.5, 2.0, 0.25, 180.0)
        }
        screen(awake = true, locked = false)
        thermal(PowerManager.THERMAL_STATUS_NONE)
        PlayerInFront.resetForTests()
        PeakSweepService.resetStartStateForTests()
        ProcessStartCacheGate.resetForTests()
        FolderWalkGate.clear()
    }

    // Puts back the process's owner, seams and service.
    @After
    fun tearDown() {
        finish.release(SONGS * 4)
        service?.destroy()
        player?.let { open ->
            if (!playerPaused) {
                open.pause()
            }
            open.stop()
            open.destroy()
        }
        library.close()
        MusicFolderProcessOwner.replaceForTests(null)
        MusicFolderMeasuring.resetForTests()
        PrivateCacheCalls.resetForTests()
        PlayerInFront.resetForTests()
        PeakSweepService.resetStartStateForTests()
        ProcessStartCacheGate.resetForTests()
        FolderWalkGate.clear()
        HeldTrackFacts.clear()
    }

    // Clears the stored look and ledger so no earlier case plans away a song.
    private object ClearedFiles {
        fun clear(context: Context) {
            context.getSharedPreferences(SWEEP_LOOK_PREFS, Context.MODE_PRIVATE).edit().clear().commit()
            File(context.filesDir, LEDGER_FILE).delete()
            File(context.filesDir, "$LEDGER_FILE.tmp").delete()
        }
    }

    // Sets the screen's power and lock state.
    private fun screen(awake: Boolean, locked: Boolean) {
        shadowOf(context.getSystemService(PowerManager::class.java)).turnScreenOn(awake)
        shadowOf(context.getSystemService(PowerManager::class.java)).setIsInteractive(awake)
        shadowOf(context.getSystemService(KeyguardManager::class.java)).setKeyguardLocked(locked)
    }

    // Sets what Android says about the phone's heat.
    private fun thermal(status: Int) {
        shadowOf(context.getSystemService(PowerManager::class.java)).setCurrentThermalStatus(status)
    }

    // Opens the player's screen and leaves its playback service unbound.
    private fun openPlayer(): ActivityController<MainActivity> {
        shadowOf(application).declareComponentUnbindable(ComponentName(application, PlaybackService::class.java))
        val open = Robolectric.buildActivity(MainActivity::class.java).create().start().resume()
        player = open
        return open
    }

    // Starts the measuring service through Android's start command, with an optional mark seam.
    private fun startService(mark: MediaStoreMark? = null) {
        /** Service built and attached, before its first start command. */
        val build: ServiceController<PeakSweepService> = Robolectric.buildService(PeakSweepService::class.java)
            .create()
        if (mark != null) {
            build.get().markOf = { _, _ -> mark }
        }
        build.get().registerViews = { _, _ -> }
        service = build.startCommand(0, 1)
    }

    // Waits until `condition` holds, letting the main looper work meanwhile; the message names what was missing.
    private fun await(what: String, missing: () -> String = { "" }, condition: () -> Boolean) {
        val end: Long = System.nanoTime() + TimeUnit.SECONDS.toNanos(PATIENCE_SECONDS)
        while (!condition()) {
            check(System.nanoTime() < end) {
                "$what: running=${running.get()} measured=${measured.size} ${missing()}"
            }
            shadowOf(Looper.getMainLooper()).idle()
            Thread.sleep(5)
        }
    }

    // Fails when the number of running decodes leaves `expected` within the time a closed seat takes to look.
    private fun staysAt(expected: Int) {
        val end: Long = System.nanoTime() + TimeUnit.MILLISECONDS.toNanos(SEAT_LOOK_MS + SEAT_LOOK_MS / 2)
        while (System.nanoTime() < end) {
            assertEquals("decodes at once", expected, running.get())
            Thread.sleep(20)
        }
    }

    // Waits until the service's pass has returned.
    private fun awaitFinished() {
        await(
            what = "the service pass finished",
            missing = {
                "serviceWants=${SweepTurn.shared.serviceWants} activeTotal=${AnalysisControl.activeTotal.value}"
            },
        ) { !SweepTurn.shared.serviceWants && AnalysisControl.activeTotal.value == 0 }
    }

    // One row of a media index listing of the chosen folder.
    private fun audioRow(name: String, relativePath: String): Map<String, Any?> = mapOf(
        MediaStore.Audio.Media.DISPLAY_NAME to name,
        MediaStore.Audio.Media.SIZE to 100L,
        MediaStore.Audio.Media.DATE_MODIFIED to 1_700_000_000L,
        MediaStore.Audio.Media.RELATIVE_PATH to relativePath,
        MediaStore.Audio.Media.IS_PENDING to 0,
        MediaStore.MediaColumns.IS_TRASHED to 0,
    )

    // One document row of the folder walk.
    private fun documentRow(id: String, name: String, mime: String): Map<String, Any?> = mapOf(
        Document.COLUMN_DOCUMENT_ID to id,
        Document.COLUMN_DISPLAY_NAME to name,
        Document.COLUMN_MIME_TYPE to mime,
        Document.COLUMN_SIZE to 10L,
        Document.COLUMN_LAST_MODIFIED to 1_000L,
    )

    // A list of held rows for every numbered song of the invented folder.
    private fun heldSongs(songs: Int): PackedTracks {
        val builder = PackedTracksBuilder()
        for (song in 0 until songs) {
            val name: String = "Song %04d.flac".format(song)
            val uri: String = DocumentsContract.buildDocumentUriUsingTree(tree, "primary:Music/$name").toString()
            builder.add(
                uri = uri,
                displayPath = name,
                sizeBytes = 1_000L + song,
                modifiedMs = 1_700_000_000_000L + song,
                name = name,
                unit = folder,
            )
        }
        return builder.snapshot()
    }

    /** With no held list the service walks the chosen folder, as a service started alone must. */
    @Test(timeout = CASE_LIMIT_MS)
    fun theServiceWalksWhenTheAppHoldsNoList() {
        val documents: WalkDocumentsProvider =
            Robolectric.setupContentProvider(WalkDocumentsProvider::class.java, STORAGE_AUTHORITY)
        documents.answers = mapOf(
            "primary:Music" to FolderAnswer.Rows(
                listOf(documentRow("primary:Music/One.flac", "One.flac", "audio/flac")),
            ),
        )
        assertTrue("the app holds no list", known.listHeld() == null)
        finish.release(SONGS)
        startService()
        await("the walked song was measured") { measured.size == 1 }
        awaitFinished()
        assertTrue("the service walked the chosen folder", documents.askedFolders.contains("primary:Music"))
        assertEquals(
            DocumentsContract.buildDocumentUriUsingTree(tree, "primary:Music/One.flac").toString(),
            measured.single(),
        )
    }

    /** A song the media index rescan just added is measured from the app's held list, without a second walk. */
    @Test(timeout = CASE_LIMIT_MS)
    fun aSongAddedByTheRescanJustBeforeIsMeasured() {
        val media: FolderIndexMediaProvider =
            Robolectric.setupContentProvider(FolderIndexMediaProvider::class.java, MediaStore.AUTHORITY)
        val documents: WalkDocumentsProvider =
            Robolectric.setupContentProvider(WalkDocumentsProvider::class.java, STORAGE_AUTHORITY)
        media.rows = listOf(audioRow("One.flac", "Music/"))
        val first: List<Track> = runBlocking { FolderIndexSource.query(application, tree)!! }
        val firstRows: PackedTracks = first.packedRows()!!
        known.adopt(firstRows)
        media.rows = listOf(audioRow("One.flac", "Music/"), audioRow("Two.flac", "Music/"))
        val rescanned: List<Track> = runBlocking { FolderIndexSource.query(application, tree, firstRows)!! }
        known.adopt(rescanned.packedRows()!!)
        val one: String = DocumentsContract.buildDocumentUriUsingTree(tree, "primary:Music/One.flac").toString()
        val two: String = DocumentsContract.buildDocumentUriUsingTree(tree, "primary:Music/Two.flac").toString()
        known.measured(one, KnownTrack(gain = 0.5f, kind = 2, peak = 0.9f, seconds = 60.0))
        finish.release(SONGS)
        startService()
        await("the added song was measured") { measured.isNotEmpty() }
        awaitFinished()
        assertEquals(listOf(two), measured.toList())
        assertEquals("the service walked no folder", emptyList<String>(), documents.askedFolders)
    }

    /**
     * A held list of two songs is not a whole look at a folder mark with a third song in it: the pass does not
     * record that mark, and after the rescan adopts the three songs the end of the rescan starts a pass that
     * measures the third.
     */
    @Test(timeout = CASE_LIMIT_MS)
    fun aHeldListFromBeforeTheNewSongDoesNotRecordTheNewMark() {
        /** Old stored look of the folder, from before the third song arrived. */
        val oldMark = MediaStoreMark(version = "v", generation = 1L)
        /** Mark of the folder with the third song in it, read by the pass. */
        val newMark = MediaStoreMark(version = "v", generation = 2L)
        writeSweepLook(context, folder, oldMark, trackCount = 2)
        known.adopt(heldSongs(2))
        finish.release(SONGS)
        startService(mark = newMark)
        await("the two held songs were measured") { measured.size == 2 }
        awaitFinished()
        assertEquals("the pass kept the old mark", SweepLook(folder, "v", 1L), readSweepLook(context))
        // The rescan ends after the pass: it adopts the three songs and asks for another pass.
        heldSongs(3).also { three ->
            known.adopt(three)
            PeakSweepService.startIfNeeded(application, sweepAddressesOf(LibraryRows(three)))
        }
        assertNotNull("the rescan end starts the service", shadowOf(application).nextStartedService)
        startService(mark = newMark)
        await("the third song was measured") { measured.size == 3 }
        awaitFinished()
        /** Address of the third song, the one only the rescan found. */
        val third: String = DocumentsContract.buildDocumentUriUsingTree(
            tree,
            "primary:Music/Song 0002.flac",
        ).toString()
        assertEquals("the third song measured", third, measured.last())
        assertEquals("the pass still kept the old mark", SweepLook(folder, "v", 1L), readSweepLook(context))
    }

    /** A whole look the app's own finished walk recorded at the mark read now makes the held rows it left whole. */
    @Test(timeout = CASE_LIMIT_MS)
    fun aWalkTheAppRecordedMakesTheHeldListWhole() {
        /** Mark of the folder the finished walk observed. */
        val walkedMark = MediaStoreMark(version = "v", generation = 2L)
        known.adopt(heldSongs(2))
        FolderWalkGate.recordFinishedWalk(folder, walkedMark, 0L, heldRows = known.listHeld())
        finish.release(SONGS)
        startService(mark = walkedMark)
        await("the two held songs were measured") { measured.size == 2 }
        awaitFinished()
        assertEquals("the pass recorded the walked mark", SweepLook(folder, "v", 2L), readSweepLook(context))
    }

    /** An unconfirmed held list is not whole and registers no views, so the views keep what they had. */
    @Test(timeout = CASE_LIMIT_MS)
    fun anUnconfirmedHeldListIsNotWholeAndRegistersNoViews() {
        known.adopt(heldSongs(2))
        /** Views the preparing registered; a non-empty list would overwrite what they had. */
        val registered: MutableList<List<String>> = mutableListOf()
        /** What the preparing answered for the held list. */
        val prepared: PreparedSweep? = runBlocking {
            prepareSweep(
                context = application,
                holder = Any(),
                retryFailed = false,
                chosenRoot = tree,
                heldList = { _ -> known.listHeld() },
                markOf = { _, _ -> MediaStoreMark("v", 2L) },
                readLook = { _ -> SweepLook(folder, "v", 1L) },
                placeOfFolder = { _, _ -> MusicFolderPlace.PRIVATE },
                settleFolder = { _, _ -> },
                readLedger = { SweepLedgerRead.Loaded(ledger = SweepLedger.EMPTY) },
                registerViews = { _, tracks -> registered.add(tracks.map { track -> track.uri }) },
                measuredInFolder = { _, _ -> false },
            )
        }
        assertNotNull("the held rows were prepared", prepared)
        assertEquals("an unconfirmed held list is not whole", false, prepared!!.complete)
        assertTrue("no views were registered", registered.isEmpty())
    }

    /**
     * The service measures one song at once while another app is visible, opens every worker while the player is
     * alone in front, and closes them again when another app's screen comes back, all during one run.
     */
    @Test(timeout = CASE_LIMIT_MS)
    fun theServiceWorkerCountFollowsWhoIsVisible() {
        assertTrue("the case needs a computer with several cores", FOREGROUND_SWEEP_WORKERS > 1)
        /** Priority of a thread while several may measure: one step above the background priority. */
        val severalPriority: Int = Process.THREAD_PRIORITY_BACKGROUND - 1
        known.adopt(heldSongs(SONGS))
        startService()
        await("a decode starts") { running.get() >= 1 }
        Thread.sleep(300)
        staysAt(1)
        assertEquals(
            "the one thread at first measures at the lowest priority",
            listOf(Process.THREAD_PRIORITY_LOWEST),
            startedPriorities.toList(),
        )
        val open: ActivityController<MainActivity> = openPlayer()
        await("every foreground worker") { running.get() == FOREGROUND_SWEEP_WORKERS }
        assertEquals(
            "the workers that joined measure at the several-thread priority",
            FOREGROUND_SWEEP_WORKERS - 1,
            startedPriorities.count { it == severalPriority },
        )
        assertEquals(
            "the first thread keeps the lowest priority it started with",
            1,
            startedPriorities.count { it == Process.THREAD_PRIORITY_LOWEST },
        )
        open.pause()
        playerPaused = true
        finish.release(FOREGROUND_SWEEP_WORKERS)
        await("back to one") { measured.size == FOREGROUND_SWEEP_WORKERS && running.get() == 1 }
        staysAt(1)
        assertEquals("the one thread is at the lowest priority again", Process.THREAD_PRIORITY_LOWEST, startedPriorities.last())
        /** Where the priorities of the songs measured with one thread again begin. */
        val oneAgainFrom: Int = startedPriorities.size - 1
        finish.release(SONGS)
        await("every song measured") { measured.size == SONGS }
        awaitFinished()
        assertEquals("every song measured", SONGS, measured.toSet().size)
        assertEquals("no song measured twice", SONGS, measured.size)
        assertTrue(
            "every song measured with one thread ran at the lowest priority",
            startedPriorities.drop(oneAgainFrom).all { it == Process.THREAD_PRIORITY_LOWEST },
        )
    }

    /**
     * Every thread the service decodes on asks that its reads take turns behind the playing song, so a playing song
     * waits behind one measuring read at most (`rust/src/measuring_reads_take_turns_tests.rs` shows the turns).
     */
    @Test(timeout = CASE_LIMIT_MS)
    fun theServiceReadsBehindThePlayingSong() {
        assertTrue("the case needs a computer with several cores", FOREGROUND_SWEEP_WORKERS > 1)
        known.adopt(heldSongs(SONGS))
        val open: ActivityController<MainActivity> = openPlayer()
        try {
            startService()
            await("a decode starts") { running.get() >= 1 }
            finish.release(SONGS)
            await("every song measured") { measured.size == SONGS }
            awaitFinished()
        } finally {
            if (!playerPaused) {
                open.pause()
                playerPaused = true
            }
        }
        assertEquals("every service decode read behind the playing song", 0, decodedWithoutGivingWay.get())
    }

    /** Both measuring jobs measure on the one kind of thread the one maker makes. */
    @Test(timeout = CASE_LIMIT_MS)
    fun theMeasuringThreadsAreMadeByOneMaker() {
        /** Class name of the thread the service measures on. */
        val foregroundName: String = runBlocking {
            withContext(foregroundSweepDispatcher) { Thread.currentThread()::class.java.name }
        }
        /** Class name of the thread the charging job measures on. */
        val chargingName: String = runBlocking {
            withContext(chargingSweepDispatcher) { Thread.currentThread()::class.java.name }
        }
        assertEquals("both jobs measure on the one kind of measuring thread", foregroundName, chargingName)
    }

    /** The service measures with every worker in mild warmth and with one thread at moderate heat or above. */
    @Test(timeout = CASE_LIMIT_MS)
    fun theServiceWorkerCountFallsWhenThePhoneIsHot() {
        assertTrue("the case needs a computer with several cores", FOREGROUND_SWEEP_WORKERS > 1)
        /** Priority of a thread while several may measure: one step above the background priority. */
        val severalPriority: Int = Process.THREAD_PRIORITY_BACKGROUND - 1
        screen(awake = false, locked = false)
        thermal(PowerManager.THERMAL_STATUS_LIGHT)
        known.adopt(heldSongs(SONGS))
        startService()
        await("every foreground worker") { running.get() == FOREGROUND_SWEEP_WORKERS }
        assertTrue("every core measures at the several-thread priority", startedPriorities.all { it == severalPriority })
        thermal(PowerManager.THERMAL_STATUS_MODERATE)
        finish.release(FOREGROUND_SWEEP_WORKERS)
        await("back to one") { measured.size == FOREGROUND_SWEEP_WORKERS && running.get() == 1 }
        staysAt(1)
        assertEquals("the one thread is at the lowest priority again", Process.THREAD_PRIORITY_LOWEST, startedPriorities.last())
        /** Where the priorities of the songs measured with one thread again begin. */
        val oneAgainFrom: Int = startedPriorities.size - 1
        finish.release(SONGS)
        await("every song measured") { measured.size == SONGS }
        awaitFinished()
        assertEquals("every song measured", SONGS, measured.toSet().size)
        assertEquals("no song measured twice", SONGS, measured.size)
        assertTrue(
            "every song measured with one thread ran at the lowest priority",
            startedPriorities.drop(oneAgainFrom).all { it == Process.THREAD_PRIORITY_LOWEST },
        )
    }
}

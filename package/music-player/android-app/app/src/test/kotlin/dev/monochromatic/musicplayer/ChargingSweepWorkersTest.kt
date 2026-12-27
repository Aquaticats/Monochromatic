package dev.monochromatic.musicplayer

import android.app.Application
import android.app.KeyguardManager
import android.content.ComponentName
import android.content.ContentProvider
import android.content.ContentValues
import android.content.Context
import android.database.Cursor
import android.database.MatrixCursor
import android.net.Uri
import android.os.Looper
import android.os.ParcelFileDescriptor
import android.os.PowerManager
import android.os.Process
import androidx.test.core.app.ApplicationProvider
import androidx.work.Configuration
import androidx.work.WorkInfo
import androidx.work.WorkManager
import androidx.work.testing.SynchronousExecutor
import androidx.work.testing.WorkManagerTestInitHelper
import dev.monochromatic.musicplayer.core.MediaStoreMark
import dev.monochromatic.musicplayer.core.SweepLedger
import dev.monochromatic.musicplayer.core.TrackSignatures
import java.io.File
import java.util.Collections
import java.util.concurrent.ConcurrentHashMap
import java.util.concurrent.CountDownLatch
import java.util.concurrent.Semaphore
import java.util.concurrent.TimeUnit
import java.util.concurrent.atomic.AtomicBoolean
import java.util.concurrent.atomic.AtomicInteger
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.Job
import kotlinx.coroutines.launch
import kotlinx.coroutines.runBlocking
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.Robolectric
import org.robolectric.RobolectricTestRunner
import org.robolectric.Shadows.shadowOf
import org.robolectric.android.controller.ActivityController
import org.robolectric.shadows.ShadowDisplayManager

/** Authority of the invented provider that serves the songs. */
private const val SONGS_AUTHORITY: String = "dev.monochromatic.musicplayer.test.songs"

/** Songs of one case: more than the workers of any phone the tests run on, several times over. */
private val SONGS: Int = CHARGING_SWEEP_WORKERS * 4

/** Name of the preferences the stored look lives in (`SweepLookStore.kt`). */
private const val SWEEP_LOOK_PREFS: String = "sweep_look"

/** How long a case waits for something that should happen. */
private const val PATIENCE_SECONDS: Long = 30L

/** How long one case may take. */
private const val CASE_LIMIT_MS: Long = 120_000L

/** Serves every song as a small file with a size. */
private class SongsProvider : ContentProvider() {
    lateinit var file: File

    override fun onCreate(): Boolean = true

    override fun query(
        uri: Uri,
        projection: Array<out String>?,
        selection: String?,
        selectionArgs: Array<out String>?,
        sortOrder: String?,
    ): Cursor {
        val columns: Array<String> = projection?.map { column -> column }?.toTypedArray() ?: arrayOf("_size")
        return MatrixCursor(columns).apply { addRow(Array<Any>(columns.size) { 100L }) }
    }

    override fun openFile(uri: Uri, mode: String): ParcelFileDescriptor =
        ParcelFileDescriptor.open(file, ParcelFileDescriptor.MODE_READ_ONLY)

    override fun getType(uri: Uri): String? = null

    override fun insert(uri: Uri, values: ContentValues?): Uri? = null

    override fun delete(uri: Uri, selection: String?, selectionArgs: Array<out String>?): Int = 0

    override fun update(uri: Uri, values: ContentValues?, selection: String?, selectionArgs: Array<out String>?): Int = 0
}

/**
 * The charging job's rules, on the JVM with a fake decoder: the native measure and the cache lookup are replaced,
 * everything between WorkManager and them is the app's.
 */
@RunWith(RobolectricTestRunner::class)
class ChargingSweepWorkersTest {
    private val application: Application = ApplicationProvider.getApplicationContext()
    private val context: Context = application

    /** Songs the fake cache holds. */
    private val cached: MutableSet<String> = ConcurrentHashMap.newKeySet()

    /** Every decode, by song name, in the order they ended. */
    private val decoded: MutableList<String> = Collections.synchronizedList(mutableListOf())

    /** Decodes running now. */
    private val running = AtomicInteger(0)

    /** Priority of this thread when it started each decode, in the order the decodes started. */
    private val startedPriorities: MutableList<Int> = Collections.synchronizedList(mutableListOf())

    /**
     * Lets one decode end for each permit, the one that waits longest first. Without that order a worker that ended
     * its song takes the permit of one that still waits, whose decode then never ends.
     */
    private val finish = Semaphore(0, true)

    /** Threads that asked the native library to read behind the playing song. */
    private val gaveWay: MutableSet<String> = ConcurrentHashMap.newKeySet()

    /** Decodes that ran without their thread having asked. */
    private val decodedWithoutGivingWay = AtomicInteger(0)

    private var ledger: SweepLedger = SweepLedger.EMPTY

    /** Ends the invented service's sweep; counted down after every case, also a failed one, so no turn is left held. */
    private val serviceEnds = CountDownLatch(1)

    @Before
    fun setUp() {
        TrackSignatures.clear()
        TrackCacheMetadata.clear()
        LibraryRoot.clear(context)
        context.getSharedPreferences(SWEEP_LOOK_PREFS, Context.MODE_PRIVATE).edit().clear().commit()
        shadowOf(application).grantPermissions(
            android.Manifest.permission.READ_MEDIA_AUDIO,
            android.Manifest.permission.READ_EXTERNAL_STORAGE,
        )
        val songs: SongsProvider = Robolectric.setupContentProvider(SongsProvider::class.java, SONGS_AUTHORITY)
        songs.file = File(context.cacheDir, "song").apply { writeBytes(ByteArray(100)) }
        PrivateCacheCalls.giveWayOnThisThread = { gaveWay.add(Thread.currentThread().toString()) }
        PrivateCacheCalls.peekOne = { _, meta ->
            // Peak, the code for an exact one, seconds.
            if (meta.name in cached) floatArrayOf(-1f, 1f, 60f) else null
        }
        PrivateCacheCalls.warm = { _, _, meta ->
            if (Thread.currentThread().toString() !in gaveWay) {
                decodedWithoutGivingWay.incrementAndGet()
            }
            startedPriorities.add(Process.getThreadPriority(Process.myTid()))
            running.incrementAndGet()
            try {
                check(finish.tryAcquire(PATIENCE_SECONDS, TimeUnit.SECONDS)) { "the case never let a decode end" }
                decoded.add(meta.name)
                cached.add(meta.name)
            } finally {
                running.decrementAndGet()
            }
            1f
        }
        PeakSweepWorker.runFor = { appContext, limit, stopped -> runWith(appContext, limit, stopped) }
        screen(awake = true, locked = false)
        shadowOf(context.getSystemService(PowerManager::class.java))
            .setCurrentThermalStatus(PowerManager.THERMAL_STATUS_NONE)
        PlayerInFront.resetForTests()
    }

    /** The player's screen, resumed; its playback service is left unbound, since the native library is not here. */
    private fun openPlayer(): ActivityController<MainActivity> {
        shadowOf(application).declareComponentUnbindable(ComponentName(application, PlaybackService::class.java))
        return Robolectric.buildActivity(MainActivity::class.java).create().start().resume()
    }

    @After
    fun tearDown() {
        finish.release(SONGS * 4)
        serviceEnds.countDown()
        PeakSweepWorker.resetForTests()
        PrivateCacheCalls.resetForTests()
        ProcessStartCacheGate.resetForTests()
    }

    /** The app's run, with the library, the ledger and the folder invented. */
    private fun runWith(appContext: Context, limit: Int, stopped: () -> Boolean): BackgroundSweepRun =
        BackgroundSweepRun(
            context = appContext,
            maxTracks = limit,
            stopped = stopped,
            folderOf = { Uri.parse("content://$SONGS_AUTHORITY/tree/Music") },
            markOf = { _, _ -> MediaStoreMark(version = "v", generation = 1L) },
            listIndex = { _, _, _ ->
                (0 until SONGS).map { number ->
                    Track("content://$SONGS_AUTHORITY/Music/$number.flac", "Music/$number.flac")
                }
            },
            heldList = { null },
            readLedger = { SweepLedgerRead.Loaded(ledger = ledger) },
            writeLedger = { _, next -> ledger = next },
            placeOfFolder = { _, _ -> MusicFolderPlace.PRIVATE },
            registerViews = { _, _ -> },
            exactPeaks = { _, _, _ -> emptySet() },
            viewLookupsDone = { _, _ -> },
            reportFailures = { _, _ -> },
            needCache = {},
            accessTaken = { false },
            withdrawNotice = {},
        )

    private fun screen(awake: Boolean, locked: Boolean) {
        shadowOf(context.getSystemService(PowerManager::class.java)).turnScreenOn(awake)
        shadowOf(context.getSystemService(PowerManager::class.java)).setIsInteractive(awake)
        shadowOf(context.getSystemService(KeyguardManager::class.java)).setKeyguardLocked(locked)
    }

    /** Waits until `condition` holds, letting the main looper work meanwhile. */
    private fun await(what: String, condition: () -> Boolean) {
        val end: Long = System.nanoTime() + TimeUnit.SECONDS.toNanos(PATIENCE_SECONDS)
        while (!condition()) {
            check(System.nanoTime() < end) { "$what: running=${running.get()} decoded=${decoded.size}" }
            shadowOf(Looper.getMainLooper()).idle()
            Thread.sleep(5)
        }
    }

    /** Fails when the number of running decodes leaves `expected` within the time a closed seat takes to look. */
    private fun staysAt(expected: Int) {
        val end: Long = System.nanoTime() + TimeUnit.MILLISECONDS.toNanos(SEAT_LOOK_MS + SEAT_LOOK_MS / 2)
        while (System.nanoTime() < end) {
            assertEquals("decodes at once", expected, running.get())
            Thread.sleep(20)
        }
    }

    private fun startRun(): Job = CoroutineScope(Dispatchers.Default).launch {
        runWith(context, Int.MAX_VALUE) { false }.run()
    }

    private fun everySongOnce() {
        assertEquals("every song measured", SONGS, decoded.toSet().size)
        assertEquals("no song measured twice", SONGS, decoded.size)
    }

    /** One decode at a time or one for every core, as the phone is while the run starts. */
    private fun decodesAtOnce(): Int {
        val job: Job = startRun()
        await("a decode starts") { running.get() >= 1 }
        Thread.sleep(300)
        val atOnce: Int = running.get()
        finish.release(SONGS)
        runBlocking { job.join() }
        everySongOnce()
        return atOnce
    }

    @Test(timeout = CASE_LIMIT_MS)
    fun aDarkScreenMeasuresWithEveryCore() {
        assertTrue("the case needs a computer with several cores", CHARGING_SWEEP_WORKERS > 1)
        screen(awake = false, locked = false)
        assertEquals(CHARGING_SWEEP_WORKERS, decodesAtOnce())
        assertEquals("every decode read behind the playing song", 0, decodedWithoutGivingWay.get())
    }

    @Test(timeout = CASE_LIMIT_MS)
    fun aLockedScreenMeasuresWithEveryCore() {
        screen(awake = true, locked = true)
        assertEquals(CHARGING_SWEEP_WORKERS, decodesAtOnce())
    }

    @Test(timeout = CASE_LIMIT_MS)
    fun aPhoneInUseElsewhereMeasuresWithOne() {
        assertEquals(1, decodesAtOnce())
    }

    @Test(timeout = CASE_LIMIT_MS)
    fun thePlayerAloneInFrontMeasuresWithEveryCore() {
        val player = openPlayer()
        try {
            assertEquals(CHARGING_SWEEP_WORKERS, decodesAtOnce())
        } finally {
            player.pause().stop().destroy()
        }
    }

    /** Light warmth still uses every core; moderate heat or above lets one thread measure. */
    @Test(timeout = CASE_LIMIT_MS)
    fun aHotPhoneMeasuresWithOneThread() {
        assertTrue("the case needs a computer with several cores", CHARGING_SWEEP_WORKERS > 1)
        screen(awake = false, locked = false)
        /** What Android's power service tells about the phone's heat. */
        val power = shadowOf(context.getSystemService(PowerManager::class.java))
        for (status in intArrayOf(PowerManager.THERMAL_STATUS_NONE, PowerManager.THERMAL_STATUS_LIGHT)) {
            power.setCurrentThermalStatus(status)
            assertTrue("thermal status $status still uses every core", severalMayMeasure(context))
        }
        for (
            status in intArrayOf(
                PowerManager.THERMAL_STATUS_MODERATE,
                PowerManager.THERMAL_STATUS_SEVERE,
                PowerManager.THERMAL_STATUS_CRITICAL,
                PowerManager.THERMAL_STATUS_EMERGENCY,
                PowerManager.THERMAL_STATUS_SHUTDOWN,
            )
        ) {
            power.setCurrentThermalStatus(status)
            assertFalse("thermal status $status lets one thread measure", severalMayMeasure(context))
        }
        power.setCurrentThermalStatus(PowerManager.THERMAL_STATUS_MODERATE)
        assertEquals(1, decodesAtOnce())
        assertTrue(
            "every song measured with one thread ran at the lowest priority",
            startedPriorities.isNotEmpty() && startedPriorities.all { it == Process.THREAD_PRIORITY_LOWEST },
        )
    }

    /** Each way the player is not the only app visible gives one decode at a time. */
    @Test(timeout = CASE_LIMIT_MS)
    fun thePlayerNotAloneMeasuresWithOne() {
        val player = openPlayer()
        try {
            assertTrue(severalMayMeasure(context))
            shadowOf(player.get()).setInMultiWindowMode(true)
            assertFalse("split screen or a window of its own", severalMayMeasure(context))
            shadowOf(player.get()).setInMultiWindowMode(false)
            player.topActivityResumed(false)
            assertFalse("another screen beside it is the one in use", severalMayMeasure(context))
            player.topActivityResumed(true)
            assertTrue(severalMayMeasure(context))
            ShadowDisplayManager.addDisplay("w800dp-h600dp")
            assertFalse("a second display", severalMayMeasure(context))
        } finally {
            player.pause()
            assertFalse("the player left the front", PlayerInFront.alone())
            player.stop().destroy()
        }
    }

    @Test(timeout = CASE_LIMIT_MS)
    fun theCountChangesWhileARunGoesOn() {
        /** Priority of a thread while several may measure: one step above the background priority. */
        val severalPriority: Int = Process.THREAD_PRIORITY_BACKGROUND - 1
        val job: Job = startRun()
        await("one decode") { running.get() == 1 }
        staysAt(1)
        assertEquals(
            "the one thread at first measures at the lowest priority",
            listOf(Process.THREAD_PRIORITY_LOWEST),
            startedPriorities.toList(),
        )
        screen(awake = false, locked = false)
        await("every core") { running.get() == CHARGING_SWEEP_WORKERS }
        assertEquals(
            "the cores that joined measure at the several-thread priority",
            CHARGING_SWEEP_WORKERS - 1,
            startedPriorities.count { it == severalPriority },
        )
        assertEquals(
            "the first thread keeps the lowest priority it started with",
            1,
            startedPriorities.count { it == Process.THREAD_PRIORITY_LOWEST },
        )
        screen(awake = true, locked = false)
        // The decodes that run finish; only one is started in their place, at the lowest priority again.
        finish.release(CHARGING_SWEEP_WORKERS)
        await("back to one") { decoded.size == CHARGING_SWEEP_WORKERS && running.get() == 1 }
        staysAt(1)
        assertEquals("the one thread is at the lowest priority again", Process.THREAD_PRIORITY_LOWEST, startedPriorities.last())
        /** Where the priorities of the songs measured with one thread again begin. */
        val oneAgainFrom: Int = startedPriorities.size - 1
        finish.release(SONGS)
        runBlocking { job.join() }
        everySongOnce()
        assertTrue(
            "every song measured with one thread ran at the lowest priority",
            startedPriorities.drop(oneAgainFrom).all { it == Process.THREAD_PRIORITY_LOWEST },
        )
    }

    @Test(timeout = CASE_LIMIT_MS)
    fun aRunThatWorkManagerStopsLosesNothingAndNothingIsMeasuredTwice() {
        screen(awake = false, locked = false)
        WorkManagerTestInitHelper.initializeTestWorkManager(
            context,
            Configuration.Builder().setExecutor(SynchronousExecutor()).build(),
        )
        val manager: WorkManager = WorkManager.getInstance(context)
        val driver = checkNotNull(WorkManagerTestInitHelper.getTestDriver(context))
        PeakSweepScheduler.enqueue(context)
        val first: WorkInfo = manager.getWorkInfosForUniqueWork("peak-sweep").get().single()
        assertEquals("waits for the charger", 0, running.get())
        driver.setAllConstraintsMet(first.id)
        driver.setPeriodDelayMet(first.id)
        await("every core") { running.get() == CHARGING_SWEEP_WORKERS }
        finish.release(CHARGING_SWEEP_WORKERS)
        await("the next songs") { decoded.size == CHARGING_SWEEP_WORKERS && running.get() == CHARGING_SWEEP_WORKERS }
        manager.cancelUniqueWork("peak-sweep").result.get()
        finish.release(CHARGING_SWEEP_WORKERS)
        await("the stopped run's decodes end") { running.get() == 0 }
        finish.release(SONGS)
        // The stopped run gives the turn back when its coroutine has ended.
        await("the next run") { runBlocking { runWith(context, Int.MAX_VALUE) { false }.run() } != BackgroundSweepResult.SERVICE_MEASURES }
        everySongOnce()
    }

    @Test(timeout = CASE_LIMIT_MS)
    fun aKilledRunIsTakenUpWhereItWas() {
        screen(awake = false, locked = false)
        val job: Job = startRun()
        await("every core") { running.get() == CHARGING_SWEEP_WORKERS }
        finish.release(CHARGING_SWEEP_WORKERS)
        await("the next songs") { decoded.size == CHARGING_SWEEP_WORKERS && running.get() == CHARGING_SWEEP_WORKERS }
        // Killed first: after it no worker takes another song, whose decode nothing here would let end.
        job.cancel()
        finish.release(CHARGING_SWEEP_WORKERS)
        runBlocking { job.join() }
        assertEquals("a killed run writes no ledger", SweepLedger.EMPTY, ledger)
        finish.release(SONGS)
        runBlocking { runWith(context, Int.MAX_VALUE) { false }.run() }
        everySongOnce()
    }

    /** A card that leaves: its songs are passed over, not held as failed, and measured once when it is back. */
    @Test(timeout = CASE_LIMIT_MS)
    fun songsPassedOverAreMeasuredOnceLater() {
        screen(awake = false, locked = false)
        val gone = AtomicBoolean(true)
        val answer = PrivateCacheCalls.warm
        PrivateCacheCalls.warm = { appContext, fd, meta ->
            if (gone.get() && meta.name.startsWith("1")) {
                throw FileNotReached("the card left")
            }
            answer(appContext, fd, meta)
        }
        finish.release(SONGS)
        assertEquals(BackgroundSweepResult.SWEPT_PARTIAL, runBlocking { runWith(context, Int.MAX_VALUE) { false }.run() })
        gone.set(false)
        finish.release(SONGS)
        assertEquals(BackgroundSweepResult.SWEPT_COMPLETE, runBlocking { runWith(context, Int.MAX_VALUE) { false }.run() })
        everySongOnce()
    }

    @Test(timeout = CASE_LIMIT_MS)
    fun theServiceAndTheChargingRunNeverMeasureSideBySide() {
        screen(awake = false, locked = false)
        val turn = SweepTurn.shared
        val serviceRuns = AtomicBoolean(false)
        val serviceRunningAlone = AtomicBoolean(false)
        val job: Job = startRun()
        await("every core") { running.get() == CHARGING_SWEEP_WORKERS }
        val service: Job = CoroutineScope(Dispatchers.IO).launch {
            turn.forService {
                serviceRunningAlone.set(running.get() == 0)
                serviceRuns.set(true)
                serviceEnds.await()
            }
        }
        await("the service waits") { turn.serviceWants }
        assertFalse("the service waits for the songs in hand", serviceRuns.get())
        finish.release(SONGS)
        await("the service has the turn") { serviceRuns.get() }
        assertTrue("no decode of the charging run is left", serviceRunningAlone.get())
        assertEquals("the charging run took no further song", CHARGING_SWEEP_WORKERS, decoded.size)
        assertEquals(
            BackgroundSweepResult.SERVICE_MEASURES,
            runBlocking { runWith(context, Int.MAX_VALUE) { false }.run() },
        )
        serviceEnds.countDown()
        runBlocking { service.join(); job.join() }
        runBlocking { runWith(context, Int.MAX_VALUE) { false }.run() }
        everySongOnce()
    }

    /** The foreground service asks for the turn before it measures. */
    @Test(timeout = CASE_LIMIT_MS)
    fun theServiceWaitsForTheTurn() {
        val ends = CountDownLatch(1)
        val holds = AtomicBoolean(false)
        val charging: Job = CoroutineScope(Dispatchers.IO).launch {
            SweepTurn.shared.forCharging {
                holds.set(true)
                ends.await()
            }
        }
        await("the charging run holds the turn") { holds.get() }
        val service = Robolectric.buildService(PeakSweepService::class.java).create().startCommand(0, 1)
        try {
            await("the service waits for it") { SweepTurn.shared.serviceWants }
        } finally {
            service.destroy()
            ends.countDown()
            runBlocking { charging.join() }
        }
        await("the service gave up its wish") { !SweepTurn.shared.serviceWants }
    }

    /** A file the private cache cannot measure because it has no sound is its own outcome, not a failure. */
    @Test(timeout = CASE_LIMIT_MS)
    fun aFileWithNoSoundInThePrivateCacheIsItsOwnOutcome() {
        PrivateCacheCalls.warm = { _, _, _ -> Float.NaN }
        val outcome: SweepOutcome =
            runBlocking {
                measureAndCache(
                    context,
                    Uri.parse("content://$SONGS_AUTHORITY/Music/one.flac"),
                    Dispatchers.IO,
                )
            }
        assertEquals(SweepOutcome.NO_SOUND, outcome)
    }

    /** The measuring of a file of the chosen folder reads behind the playing song on the charging job's threads. */
    @Test(timeout = CASE_LIMIT_MS)
    fun theFolderMeasuringReadsBehindThePlayingSong() {
        val gaveWayFirst = AtomicBoolean(false)
        MusicFolderMeasuring.measureDescriptor = { _, _, _, _ ->
            gaveWayFirst.set(Thread.currentThread().toString() in gaveWay)
            null
        }
        try {
            runBlocking(chargingSweepDispatcher) {
                MusicFolderMeasuring.measure(
                    context,
                    "folder",
                    Uri.parse("content://$SONGS_AUTHORITY/Music/one.flac"),
                    full = true,
                )
            }
        } finally {
            MusicFolderMeasuring.resetForTests()
        }
        assertTrue(gaveWayFirst.get())
    }
}

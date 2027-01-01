// Host tests of the memory limit runtime and the single applier function: the saved choice is applied once at
// start, each changed choice is applied and saved once, an unchanged choice applies nothing, and the applier logs
// what it was given (D144).

package dev.monochromatic.musicplayer

import android.content.Context
import androidx.test.core.app.ApplicationProvider
import dev.monochromatic.musicplayer.core.TrackLevelMemoryLimit
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertSame
import org.junit.Before
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.shadows.ShadowLog

/** Pins when the memory limit is applied and what the one applier logs. */
@RunWith(RobolectricTestRunner::class)
class TrackLevelMemoryLimitRuntimeTest {
    /** Application context passed to the runtime and the applier. */
    private val context: Context = ApplicationProvider.getApplicationContext()

    /** Starts every case with no process runtime, no memory key and no earlier log lines. */
    @Before
    fun resetState() {
        TrackLevelMemoryLimitProcess.resetForTests()
        context.getSharedPreferences(PREFS_NAME, Context.MODE_PRIVATE).edit()
            .remove(MEMORY_KEY)
            .commit()
        ShadowLog.clear()
    }

    /** Leaves no process runtime, memory key or walk receiver for the next case. */
    @After
    fun clearState() {
        TrackLevelMemoryLimitProcess.resetForTests()
        ChosenFolderWalks.receiver = null
        context.getSharedPreferences(PREFS_NAME, Context.MODE_PRIVATE).edit()
            .remove(MEMORY_KEY)
            .commit()
    }

    /** Log lines of the applier function, in order. */
    private fun applyLogLines(): List<String> = ShadowLog.getLogs()
        .filter { line -> line.msg.startsWith("apply track level memory limit given=") }
        .map { line -> line.msg }

    /** A runtime applies its saved initial choice once when it is constructed. */
    @Test
    fun theStartChoiceIsAppliedOnceAtStart() {
        /** Limits the applier was given during the case. */
        val applied = mutableListOf<TrackLevelMemoryLimit>()
        /** Limits saved during the case. */
        val saved = mutableListOf<TrackLevelMemoryLimit>()
        TrackLevelMemoryLimitRuntime(
            initial = TrackLevelMemoryLimit.Automatic,
            applyLimit = { limit -> applied += limit },
            saveLimit = { limit -> saved += limit },
        )
        assertEquals(listOf<TrackLevelMemoryLimit>(TrackLevelMemoryLimit.Automatic), applied)
        assertEquals("starting saves nothing", emptyList<TrackLevelMemoryLimit>(), saved)
    }

    /** Each changed choice is saved and applied once, and choosing the same value applies nothing. */
    @Test
    fun eachChangedChoiceIsSavedAndAppliedOnceAndAnEqualChoiceDoesNothing() {
        /** Limits the applier was given during the case. */
        val applied = mutableListOf<TrackLevelMemoryLimit>()
        /** Limits saved during the case. */
        val saved = mutableListOf<TrackLevelMemoryLimit>()
        /** Runtime under test. */
        val runtime = TrackLevelMemoryLimitRuntime(
            initial = TrackLevelMemoryLimit.Automatic,
            applyLimit = { limit -> applied += limit },
            saveLimit = { limit -> saved += limit },
        )
        runtime.choose(TrackLevelMemoryLimit.Chosen(megabytes = 32))
        runtime.choose(TrackLevelMemoryLimit.Chosen(megabytes = 32))
        runtime.choose(TrackLevelMemoryLimit.Automatic)
        runtime.choose(TrackLevelMemoryLimit.Automatic)
        assertEquals(
            listOf(
                TrackLevelMemoryLimit.Automatic,
                TrackLevelMemoryLimit.Chosen(megabytes = 32),
                TrackLevelMemoryLimit.Automatic,
            ),
            applied,
        )
        assertEquals(
            listOf(
                TrackLevelMemoryLimit.Chosen(megabytes = 32),
                TrackLevelMemoryLimit.Automatic,
            ),
            saved,
        )
        assertEquals(TrackLevelMemoryLimit.Automatic, runtime.limit)
    }

    /** The process runtime starts once, applies once, and every later caller shares it without a second apply. */
    @Test
    fun theProcessRuntimeAppliesOnceAcrossEveryCaller() {
        /** Limits the applier was given during the case. */
        val applied = mutableListOf<TrackLevelMemoryLimit>()
        SessionStore.saveTrackLevelMemoryLimit(context, TrackLevelMemoryLimit.Chosen(megabytes = 64))
        /** First caller's runtime. */
        val first = TrackLevelMemoryLimitProcess.ensureStarted(
            context = context,
            deviceMemoryMb = 2048,
            applyLimit = { limit -> applied += limit },
            saveLimit = { },
        )
        /** Second caller's runtime, which must be the same object. */
        val second = TrackLevelMemoryLimitProcess.ensureStarted(
            context = context,
            deviceMemoryMb = 2048,
            applyLimit = { limit -> applied += limit },
            saveLimit = { },
        )
        assertSame(first, second)
        assertEquals(listOf<TrackLevelMemoryLimit>(TrackLevelMemoryLimit.Chosen(megabytes = 64)), applied)
    }

    /** The applier function logs automatic when given Automatic and the number in MB when given a size. */
    @Test
    fun theApplierLogsWhatItWasGiven() {
        applyTrackLevelMemoryLimit(limit = TrackLevelMemoryLimit.Automatic)
        applyTrackLevelMemoryLimit(limit = TrackLevelMemoryLimit.Chosen(megabytes = 64))
        /** Logged lines of the applier, in order. */
        val lines = applyLogLines()
        assertEquals(2, lines.size)
        assertEquals("apply track level memory limit given=automatic", lines[0])
        assertEquals("apply track level memory limit given=64 MB", lines[1])
    }

    /** The applier hands the cache null for Automatic and the number of megabytes for a chosen size. */
    @Test
    fun theApplierHandsTheCacheWhatItWasGiven() {
        /** Values the cache was handed, in order. */
        val handed = mutableListOf<Int?>()
        applyTrackLevelMemoryLimit(
            limit = TrackLevelMemoryLimit.Automatic,
            setLimit = { megabytes -> handed += megabytes },
        )
        applyTrackLevelMemoryLimit(
            limit = TrackLevelMemoryLimit.Chosen(megabytes = 64),
            setLimit = { megabytes -> handed += megabytes },
        )
        assertEquals(listOf(null, 64), handed)
    }

    /** The application's warm-up applies the saved limit once at process start. */
    @Test
    fun theApplicationWarmUpAppliesTheSavedLimitOnceAtStart() {
        SessionStore.saveTrackLevelMemoryLimit(context, TrackLevelMemoryLimit.Chosen(megabytes = 64))
        /** Application that reports its native library unavailable in the host test. */
        val application = ExposedApplication()
        application.attach(context)
        application.onCreate()
        /** Deadline in nanoseconds after which the wait fails. */
        val deadline = System.nanoTime() + WAIT_LIMIT_MS * NANOS_PER_MILLI
        while (System.nanoTime() < deadline && applyLogLines().isEmpty()) {
            Thread.sleep(POLL_MS)
        }
        assertEquals(listOf("apply track level memory limit given=64 MB"), applyLogLines())
        TrackLevelMemoryLimitProcess.ensureStarted(context = context, deviceMemoryMb = 2048)
        assertEquals(listOf("apply track level memory limit given=64 MB"), applyLogLines())
    }

    /** Application whose native library load fails on the host, so the warm-up still reaches the preferences. */
    private class ExposedApplication : MusicPlayerApplication() {
        /** Fails the native library load instead of loading the Android library in the host JVM. */
        override fun loadNativeBridge() {
            throw UnsatisfiedLinkError("invented host fixture library")
        }

        /** Attaches [base] so the warm-up can reach the preference files. */
        fun attach(base: Context) {
            attachBaseContext(base)
        }
    }

    /** Names of the preference file and key, constant fixture values. */
    private companion object {
        /** Name of the preference file of the settings. */
        const val PREFS_NAME: String = "settings"

        /** Key of the memory limit setting. */
        const val MEMORY_KEY: String = "track_level_memory_limit"

        /** Longest wait, in milliseconds, for the warm-up log line. */
        const val WAIT_LIMIT_MS: Long = 10_000

        /** Poll interval, in milliseconds, of the warm-up wait. */
        const val POLL_MS: Long = 10

        /** Nanoseconds in one millisecond. */
        const val NANOS_PER_MILLI: Long = 1_000_000L
    }
}

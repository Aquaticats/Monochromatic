package dev.monochromatic.musicplayer

import android.content.Context
import android.content.ContextWrapper
import android.content.SharedPreferences
import androidx.test.core.app.ApplicationProvider
import org.junit.After
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.shadows.ShadowLog

/** The application's warm-up thread must report a native load failure and still read both preference files. */
@RunWith(RobolectricTestRunner::class)
class MusicPlayerApplicationWarmUpTest {
    /** Context the application attaches to, so preference reads work under Robolectric. */
    private val context: Context = ApplicationProvider.getApplicationContext()

    /** Context that fails one preference file's open while letting the other through. */
    private class FailingPreferencesContext(base: Context, private val failingName: String) : ContextWrapper(base) {
        /** Keeps this wrapper as the application context so the preference opener reaches this override. */
        override fun getApplicationContext(): Context = this

        /** Throws when [name] is the file under test and delegates otherwise. */
        override fun getSharedPreferences(name: String, mode: Int): SharedPreferences {
            if (name == failingName) {
                throw IllegalStateException("invented broken $name preferences")
            }
            return super.getSharedPreferences(name, mode)
        }
    }

    /** Application whose protected `attachBaseContext` is reachable from the test. */
    private class ExposedApplication(private val unavailable: Boolean = false) : MusicPlayerApplication() {
        /** Test failure independently of the native libraries present on the machine. */
        override fun loadNativeBridge() {
            if (unavailable) throw UnsatisfiedLinkError("missing fixture library")
            super.loadNativeBridge()
        }

        /** Attaches [base] so the warm-up can reach the preference files. */
        fun attach(base: Context) {
            attachBaseContext(base)
        }
    }

    /** Starts every case with no earlier log lines. */
    @Before
    fun clearLogs() {
        ProcessStartCacheGate.resetForTests()
        ShadowLog.clear()
    }

    /** Drops the walk receiver `MusicPlayerApplication.onCreate` set on a case's own application. */
    @After
    fun clearWalkReceiver() {
        ChosenFolderWalks.receiver = null
    }

    /** Waits until [ready] holds or the deadline passes, checking log lines without a busy loop. */
    private fun awaitLogs(ready: () -> Boolean) {
        val deadline = System.nanoTime() + WAIT_LIMIT_MS * NANOS_PER_MILLI
        while (System.nanoTime() < deadline) {
            if (ready()) return
            Thread.sleep(POLL_MS)
        }
    }

    /** A failed native load is logged under the warm-up tag and does not skip either preference warm-up. */
    @Test
    fun nativeLoadFailureStillWarmsThePreferencesAndLogsTaggedFailure() {
        val app = ExposedApplication(unavailable = true)
        app.attach(context)
        app.onCreate()
        awaitLogs {
            val logs = ShadowLog.getLogs()
            logs.any { line -> line.tag == "LibraryRoot" && line.msg.contains("warm-up read") } &&
                logs.any { line -> line.tag == "MusicPlayer" && line.msg.contains("warm-up read") } &&
                logs.any { line -> line.tag == "AppWarmUp" && line.msg.contains("native") }
        }
        val logs = ShadowLog.getLogs()
        assertTrue(
            "native failure line missing: " + logs.joinToString(separator = "\n") { line -> line.tag + ": " + line.msg },
            logs.any { line -> line.tag == "AppWarmUp" && line.msg.contains("native") && line.msg.contains("failed") },
        )
        assertTrue(
            "LibraryRoot warm-up did not run",
            logs.any { line -> line.tag == "LibraryRoot" && line.msg.contains("warm-up read") },
        )
        assertTrue(
            "SessionStore warm-up did not run",
            logs.any { line -> line.tag == "MusicPlayer" && line.msg.contains("warm-up read") },
        )
    }

    /** A library preference failure is logged under the warm-up tag and the session warm-up still runs. */
    @Test
    fun libraryPreferenceFailureStillRunsTheSessionWarmUp() {
        val app = ExposedApplication()
        app.attach(FailingPreferencesContext(context, "library_root"))
        app.onCreate()
        awaitLogs {
            val logs = ShadowLog.getLogs()
            logs.any { line -> line.tag == "AppWarmUp" && line.msg.contains("library preferences read failed") } &&
                logs.any { line -> line.tag == "MusicPlayer" && line.msg.contains("warm-up read") }
        }
        val logs = ShadowLog.getLogs()
        assertTrue(
            "library failure line missing: " + logs.joinToString(separator = "\n") { line -> line.tag + ": " + line.msg },
            logs.any { line -> line.tag == "AppWarmUp" && line.msg.contains("library preferences read failed") },
        )
        assertTrue(
            "SessionStore warm-up did not run after the library failure",
            logs.any { line -> line.tag == "MusicPlayer" && line.msg.contains("warm-up read") },
        )
    }

    /** A session preference failure is logged under the warm-up tag after the library warm-up ran. */
    @Test
    fun sessionPreferenceFailureIsLoggedAfterTheLibraryWarmUp() {
        val app = ExposedApplication()
        app.attach(FailingPreferencesContext(context, "session"))
        app.onCreate()
        awaitLogs {
            val logs = ShadowLog.getLogs()
            logs.any { line -> line.tag == "AppWarmUp" && line.msg.contains("session preferences read failed") } &&
                logs.any { line -> line.tag == "LibraryRoot" && line.msg.contains("warm-up read") }
        }
        val logs = ShadowLog.getLogs()
        assertTrue(
            "session failure line missing: " + logs.joinToString(separator = "\n") { line -> line.tag + ": " + line.msg },
            logs.any { line -> line.tag == "AppWarmUp" && line.msg.contains("session preferences read failed") },
        )
        assertTrue(
            "LibraryRoot warm-up did not run before the session failure",
            logs.any { line -> line.tag == "LibraryRoot" && line.msg.contains("warm-up read") },
        )
    }

    private companion object {
        /** Longest wait for the daemon warm-up thread to log its steps. */
        const val WAIT_LIMIT_MS: Long = 5_000L

        /** Nanoseconds in a millisecond. */
        const val NANOS_PER_MILLI: Long = 1_000_000L

        /** Pause between log checks while the daemon thread runs. */
        const val POLL_MS: Long = 10L
    }
}

package dev.monochromatic.musicplayer

import android.content.Context
import androidx.test.core.app.ApplicationProvider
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

    /** Application whose protected `attachBaseContext` is reachable from the test. */
    private class ExposedApplication : MusicPlayerApplication() {
        /** Attaches [base] so the warm-up can reach the preference files. */
        fun attach(base: Context) {
            attachBaseContext(base)
        }
    }

    /** Starts every case with no earlier log lines. */
    @Before
    fun clearLogs() {
        ShadowLog.clear()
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
        val app = ExposedApplication()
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

    private companion object {
        /** Longest wait for the daemon warm-up thread to log its steps. */
        const val WAIT_LIMIT_MS: Long = 5_000L

        /** Nanoseconds in a millisecond. */
        const val NANOS_PER_MILLI: Long = 1_000_000L

        /** Pause between log checks while the daemon thread runs. */
        const val POLL_MS: Long = 10L
    }
}

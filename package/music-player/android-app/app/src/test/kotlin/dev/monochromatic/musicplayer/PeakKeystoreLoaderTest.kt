// What:     `package dev.monochromatic.musicplayer` places these host tests beside the quiet keystore loader.
// Why:      the loader's bound, shared in-flight call and seal reporting decide whether a slow phone keystore loses its answer.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer

// What:     `CountDownLatch` holds a scripted slow keystore call until the case releases it.
// Why:      the timeout and the joined second call need a call that is still running after the bound.
//
// In TS you'd write (pseudocode):
// ```ts
// import { CountDownLatch } from "java/util/concurrent";
// ```
import java.util.concurrent.CountDownLatch
import java.util.concurrent.TimeUnit
// What:     `AtomicInteger` and `AtomicReference` record calls and answers across the loader's worker thread.
// Why:      the case checks that a timed-out call is joined rather than started a second time.
//
// In TS you'd write (pseudocode):
// ```ts
// let calls = 0; let reported = [];
// ```
import java.util.concurrent.atomic.AtomicInteger
// What:     JUnit assertions and Robolectric logging tools check the loader's result codes and log lines.
// Why:      the loader's logging is part of what a phone run relies on.
//
// In TS you'd write (pseudocode):
// ```ts
// import { assertEquals, assertTrue } from "node:assert";
// ```
import org.junit.Assert.assertArrayEquals
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test
// What:     `RobolectricTestRunner` supplies `android.util.Log` on the host JVM.
// Why:      the loader logs every answer and duration through Android's Log.
//
// In TS you'd write (pseudocode):
// ```ts
// // Choose the host runtime that provides platform globals.
// ```
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.shadows.ShadowLog

/** Short bound the slow-call cases exceed before the scripted call is released. */
private const val TEST_CALL_BOUND_MS: Long = 60L

/** Longest a scripted slow call may hold before the case fails instead of hanging. */
private const val SCRIPTED_CALL_HOLD_SECONDS: Long = 2L

/** Secret bytes the scripted opened answer carries. */
private val TEST_SECRET_BYTES: ByteArray = ByteArray(32) { index -> (0x61 + index).toByte() }

/** Log tag the loader writes its call and seal lines under. */
private const val LOADER_LOG_TAG: String = "PeakKeystore"

/** Host cases of the loader's bounded call, shared slow call, seal reporting and logs. */
@RunWith(RobolectricTestRunner::class)
class PeakKeystoreLoaderTest {
    /** A call past its bound returns the timed-out kind, and the next call joins the same worker and gets its answer. */
    @Test(timeout = 5_000L)
    fun aCallLongerThanItsBoundIsJoinedByTheNextCallInsteadOfBeingLost() {
        ShadowLog.clear()
        /** Number of times the scripted keystore call body ran. */
        val calls = AtomicInteger(0)
        /** Gate that keeps the scripted keystore call running past the test bound. */
        val release = CountDownLatch(1)
        /** Loader under test with a scripted slow call. */
        val loader = PeakKeystoreLoader(
            loadAnswer = {
                calls.incrementAndGet()
                release.await(SCRIPTED_CALL_HOLD_SECONDS, TimeUnit.SECONDS)
                PeakKeystoreAnswer.Opened(TEST_SECRET_BYTES)
            },
            reportAnswer = { _ -> },
            callTimeoutMs = TEST_CALL_BOUND_MS,
        )
        assertEquals(KEYSTORE_KIND_TIMED_OUT, loader.loadQuietly())
        assertEquals(1, calls.get())
        assertTrue(
            "the timeout line says the call still runs",
            ShadowLog.getLogsForTag(LOADER_LOG_TAG).any { line -> line.msg.contains("still_running=true") },
        )
        release.countDown()
        assertEquals(KEYSTORE_KIND_OPENED, loader.loadQuietly())
        assertEquals("the next call joined the same worker", 1, calls.get())
        assertArrayEquals(TEST_SECRET_BYTES, loader.takeSecret())
        assertTrue(
            "the completed line names the answer and duration",
            ShadowLog.getLogsForTag(LOADER_LOG_TAG).any { line ->
                line.msg.contains("answer=Opened") && line.msg.contains("elapsed_ms=")
            },
        )
    }

    /** A timed-out call reports Unreachable once and stores no secret until its answer arrives. */
    @Test(timeout = 5_000L)
    fun aTimedOutCallReportsUnreachableAndHoldsNoSecretYet() {
        /** Gate that keeps the scripted call running past the test bound. */
        val release = CountDownLatch(1)
        /** Answers the loader reported to the notice decision. */
        val reported = mutableListOf<PeakKeystoreAnswer>()
        /** Loader under test with a scripted slow call. */
        val loader = PeakKeystoreLoader(
            loadAnswer = {
                release.await(SCRIPTED_CALL_HOLD_SECONDS, TimeUnit.SECONDS)
                PeakKeystoreAnswer.Opened(TEST_SECRET_BYTES)
            },
            reportAnswer = { answer -> reported.add(answer) },
            callTimeoutMs = TEST_CALL_BOUND_MS,
        )
        assertEquals(KEYSTORE_KIND_TIMED_OUT, loader.loadQuietly())
        assertEquals(listOf<PeakKeystoreAnswer>(PeakKeystoreAnswer.Unreachable), reported)
        assertEquals(null, loader.takeSecret())
        release.countDown()
        assertEquals(KEYSTORE_KIND_OPENED, loader.loadQuietly())
        assertArrayEquals(TEST_SECRET_BYTES, loader.takeSecret())
    }

    /** Sealing reports whether the platform wrote a new seal and logs its duration and outcome. */
    @Test
    fun sealSecretReportsAndLogsWhetherTheSealWasWritten() {
        ShadowLog.clear()
        /** Loader whose seal body returns the supplied result. */
        val loader = PeakKeystoreLoader(
            loadAnswer = { PeakKeystoreAnswer.Lost },
            reportAnswer = { _ -> },
            sealAnswer = { secret -> secret.contentEquals(TEST_SECRET_BYTES) },
        )
        assertTrue(loader.sealSecret(TEST_SECRET_BYTES))
        assertFalse(loader.sealSecret(ByteArray(1)))
        assertTrue(
            "a written seal is logged",
            ShadowLog.getLogsForTag(LOADER_LOG_TAG).any { line -> line.msg.contains("seal written=true") },
        )
        assertTrue(
            "a failed seal is logged",
            ShadowLog.getLogsForTag(LOADER_LOG_TAG).any { line -> line.msg.contains("seal written=false") },
        )
    }

    /** A seal body that throws logs its class and returns false without exposing the secret. */
    @Test
    fun aThrowingSealBodyLogsItsClassAndReturnsFalse() {
        ShadowLog.clear()
        /** Loader whose seal body throws the scripted failure. */
        val loader = PeakKeystoreLoader(
            loadAnswer = { PeakKeystoreAnswer.Lost },
            reportAnswer = { _ -> },
            sealAnswer = { _ -> throw IllegalStateException("failed") },
        )
        assertFalse(loader.sealSecret(TEST_SECRET_BYTES))
        assertTrue(
            "the failure class is logged",
            ShadowLog.getLogsForTag(LOADER_LOG_TAG).any { line ->
                line.msg.contains("keystore seal failed") && line.msg.contains("class=java.lang.IllegalStateException")
            },
        )
        assertTrue(
            "the log never holds the secret bytes",
            ShadowLog.getLogsForTag(LOADER_LOG_TAG).none { line -> line.msg.contains("aaaa") },
        )
    }
}

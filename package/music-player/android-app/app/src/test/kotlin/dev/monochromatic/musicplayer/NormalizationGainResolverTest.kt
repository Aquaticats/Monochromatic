// Unit cases of resolving one track's normalization gain through a time-limited descriptor open.

// What:     `package dev.monochromatic.musicplayer` places this test beside the resolver it checks.
// Why:      The resolver is internal to this package and the test drives it with fake callbacks.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer

// What:     `import java.io.Closeable` is the descriptor contract the fake descriptor implements.
// Why:      The resolver closes every opened descriptor with `use`.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Closeable } from "java/io";
// ```
import java.io.Closeable

// What:     `import java.util.concurrent.CountDownLatch` coordinates a stalled opener with the test.
// Why:      The case must see the timeout before releasing the opener.
//
// In TS you'd write (pseudocode):
// ```ts
// import { CountDownLatch } from "java/util/concurrent";
// ```
import java.util.concurrent.CountDownLatch

// What:     `import java.util.concurrent.TimeUnit` bounds every wait in the cases.
// Why:      A stalled test thread fails instead of hanging the suite.
//
// In TS you'd write (pseudocode):
// ```ts
// import { TimeUnit } from "java/util/concurrent";
// ```
import java.util.concurrent.TimeUnit

// What:     `import java.util.concurrent.atomic.AtomicInteger` counts descriptor closes.
// Why:      The late descriptor case proves the opener closes a descriptor nobody received.
//
// In TS you'd write (pseudocode):
// ```ts
// import { AtomicInteger } from "java/util/concurrent/atomic";
// ```
import java.util.concurrent.atomic.AtomicInteger

// What:     `import java.util.concurrent.atomic.AtomicReference` carries the thread or exception observed.
// Why:      The assembly cases read those values after the suspend call returns.
//
// In TS you'd write (pseudocode):
// ```ts
// import { AtomicReference } from "java/util/concurrent/atomic";
// ```
import java.util.concurrent.atomic.AtomicReference

// What:     `import kotlinx.coroutines.Dispatchers` provides the IO pool the resolver uses.
// Why:      Production opens descriptors on Dispatchers.IO.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Dispatchers } from "kotlinx/coroutines";
// ```
import kotlinx.coroutines.Dispatchers
// `launch` starts the stalled resolution beside the test so it can be closed and then cancelled.
import kotlinx.coroutines.launch

// What:     `import kotlinx.coroutines.runBlocking` runs each suspend call on the test thread.
// Why:      The caller thread check needs to compare the test thread with the opener's thread.
//
// In TS you'd write (pseudocode):
// ```ts
// // top-level await
// ```
import kotlinx.coroutines.runBlocking

// What:     `import org.junit.Assert.*` brings in the assertion helpers.
// Why:      Each case compares the returned gain, the close count and the observed thread.
//
// In TS you'd write (pseudocode):
// ```ts
// import { expect } from "test";
// ```
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNotEquals
import org.junit.Assert.assertNull
import org.junit.Assert.assertSame
import org.junit.Assert.assertTrue

// What:     `import org.junit.Test` marks the case as a JUnit test.
// Why:      Gradle runs only annotated methods.
//
// In TS you'd write (pseudocode):
// ```ts
// import { test } from "test";
// ```
import org.junit.Test

/** Longest run of one case in milliseconds. */
private const val CASE_LIMIT_MS: Long = 10_000L

/** Time limit of the resolver's open in the fast cases, long enough for the IO pool to start. */
private const val OPEN_TIMEOUT_MS: Long = 2_000L

/** Time limit of the stalled case, short so its timeout is observed quickly. */
private const val STALLED_TIMEOUT_MS: Long = 100L

/** Longest wait of one latch in the stalled case, in seconds. */
private const val LATCH_WAIT_SECONDS: Long = 5L

/** Poll interval in milliseconds while waiting for a late descriptor's close. */
private const val CLOSE_POLL_MS: Long = 10L

/** Fingerprint the fake callback returns. */
private const val FAKE_FINGERPRINT: Long = 1234L

/** Gain the fake native call returns. */
private const val FAKE_GAIN: Float = 0.731f

// What:     `private class FakeDescriptor` counts its closes.
// Why:      Every opened descriptor must be closed exactly once, including a late one.
//
// In TS you'd write (pseudocode):
// ```ts
// class FakeDescriptor { closes = 0; close() { this.closes += 1; } }
// ```
private class FakeDescriptor : Closeable {
    /** Number of times this descriptor was closed. */
    val closes: AtomicInteger = AtomicInteger(0)

    /** Opens once the descriptor has been closed, so a case can wait on the close event. */
    val closed: CountDownLatch = CountDownLatch(1)

    /** Counts one close. */
    override fun close() {
        closes.incrementAndGet()
        closed.countDown()
    }
}

// What:     `class NormalizationGainResolverTest` holds the resolver's cases.
// Why:      The resolver's timeout and thread placement are what keep a stalled provider from pinning a compute thread.
//
// In TS you'd write (pseudocode):
// ```ts
// describe("NormalizationGainResolver", () => { /* cases */ });
// ```
class NormalizationGainResolverTest {
    /** An opened descriptor returns the resolved gain and is closed after use. */
    @Test(timeout = CASE_LIMIT_MS)
    fun anOpenedDescriptorReturnsTheResolvedGainAndCloses() = runBlocking {
        /** Descriptor the fake opener hands back. */
        val descriptor = FakeDescriptor()
        /** Resolver under test with a fast opener and a recording native call. */
        val resolver: NormalizationGainResolver<FakeDescriptor> = NormalizationGainResolver(
            dispatcher = Dispatchers.IO,
            timeoutMs = OPEN_TIMEOUT_MS,
            fingerprintOf = { FAKE_FINGERPRINT },
            openDescriptor = { descriptor },
            resolveGain = { open, fingerprint ->
                assertSame(descriptor, open)
                assertEquals(FAKE_FINGERPRINT, fingerprint)
                FAKE_GAIN
            },
            report = { _, _ -> },
        )
        /** Resolved gain. */
        val gain: Float? = resolver.resolve("content://invented/1")
        assertEquals(FAKE_GAIN, gain)
        assertEquals("the descriptor is closed after use", 1, descriptor.closes.get())
    }

    /** A track with no fingerprint returns null without opening anything. */
    @Test(timeout = CASE_LIMIT_MS)
    fun aMissingFingerprintSkipsTheOpen() = runBlocking {
        /** Whether the opener was called. */
        val opened = AtomicInteger(0)
        /** Resolver whose fingerprint callback reports no key. */
        val resolver: NormalizationGainResolver<FakeDescriptor> = NormalizationGainResolver(
            dispatcher = Dispatchers.IO,
            timeoutMs = OPEN_TIMEOUT_MS,
            fingerprintOf = { null },
            openDescriptor = {
                opened.incrementAndGet()
                FakeDescriptor()
            },
            resolveGain = { _, _ -> FAKE_GAIN },
            report = { _, _ -> },
        )
        assertNull(resolver.resolve("content://invented/1"))
        assertEquals("no descriptor open is attempted without a key", 0, opened.get())
    }

    /** A refused open reports null. */
    @Test(timeout = CASE_LIMIT_MS)
    fun aRefusedOpenReturnsNull() = runBlocking {
        /** Resolver whose opener returns null. */
        val resolver: NormalizationGainResolver<FakeDescriptor> = NormalizationGainResolver(
            dispatcher = Dispatchers.IO,
            timeoutMs = OPEN_TIMEOUT_MS,
            fingerprintOf = { FAKE_FINGERPRINT },
            openDescriptor = { null },
            resolveGain = { _, _ -> FAKE_GAIN },
            report = { _, _ -> },
        )
        assertNull(resolver.resolve("content://invented/1"))
    }

    /** An opener that throws is reported and returns null. */
    @Test(timeout = CASE_LIMIT_MS)
    fun aThrowingOpenerIsReportedAndReturnsNull() = runBlocking {
        /** Exception captured by the report callback. */
        val reported = AtomicReference<Exception>()
        /** Resolver whose opener throws instead of answering. */
        val resolver: NormalizationGainResolver<FakeDescriptor> = NormalizationGainResolver(
            dispatcher = Dispatchers.IO,
            timeoutMs = OPEN_TIMEOUT_MS,
            fingerprintOf = { FAKE_FINGERPRINT },
            openDescriptor = { throw IllegalStateException("invented provider failure") },
            resolveGain = { _, _ -> FAKE_GAIN },
            report = { _, failure -> reported.set(failure) },
        )
        assertNull(resolver.resolve("content://invented/1"))
        assertEquals("invented provider failure", reported.get().message)
    }

    /** The blocking open runs on the resolver's background dispatcher, not on the calling thread. */
    @Test(timeout = CASE_LIMIT_MS)
    fun theOpenRunsOnTheBackgroundDispatcher() = runBlocking {
        /** Thread that entered the resolver. */
        val callerThread = AtomicReference<Thread>()
        /** Thread that ran the blocking opener. */
        val openerThread = AtomicReference<Thread>()
        /** Resolver whose opener records its thread and opens at once. */
        val resolver: NormalizationGainResolver<FakeDescriptor> = NormalizationGainResolver(
            dispatcher = Dispatchers.IO,
            timeoutMs = OPEN_TIMEOUT_MS,
            fingerprintOf = { FAKE_FINGERPRINT },
            openDescriptor = {
                openerThread.set(Thread.currentThread())
                FakeDescriptor()
            },
            resolveGain = { _, _ -> FAKE_GAIN },
            report = { _, _ -> },
        )
        callerThread.set(Thread.currentThread())
        assertEquals(FAKE_GAIN, resolver.resolve("content://invented/1"))
        assertNotEquals("the open must not run on the caller's thread", callerThread.get(), openerThread.get())
    }

    /** A stalled open returns null at the time limit and closes the descriptor that arrives late. */
    @Test(timeout = CASE_LIMIT_MS)
    fun aStalledOpenReturnsNullAtTheTimeLimitAndClosesTheLateDescriptor() = runBlocking {
        /** Signal that the blocking opener began. */
        val started = CountDownLatch(1)
        /** Release for the stalled opener; held until after the timeout is observed. */
        val release = CountDownLatch(1)
        /** Descriptor the stalled opener eventually returns. */
        val late = FakeDescriptor()
        /** Resolver whose opener waits for [release] before returning [late]. */
        val resolver: NormalizationGainResolver<FakeDescriptor> = NormalizationGainResolver(
            dispatcher = Dispatchers.IO,
            timeoutMs = STALLED_TIMEOUT_MS,
            fingerprintOf = { FAKE_FINGERPRINT },
            openDescriptor = {
                started.countDown()
                release.await(LATCH_WAIT_SECONDS, TimeUnit.SECONDS)
                late
            },
            resolveGain = { _, _ -> FAKE_GAIN },
            report = { _, _ -> },
        )
        /** Gain reported for the stalled open. */
        val gain: Float? = resolver.resolve("content://invented/1")
        assertNull("a stalled open resolves no gain", gain)
        assertTrue("the opener started", started.await(LATCH_WAIT_SECONDS, TimeUnit.SECONDS))
        release.countDown()
        /** Deadline in nanoseconds for the late descriptor's close. */
        val deadline: Long = System.nanoTime() + TimeUnit.SECONDS.toNanos(LATCH_WAIT_SECONDS)
        while (late.closes.get() == 0 && System.nanoTime() < deadline) {
            Thread.sleep(CLOSE_POLL_MS)
        }
        assertEquals("the late descriptor is closed", 1, late.closes.get())
    }

    /** Closing the resolver closes a descriptor that arrives after the close and resolves no gain. */
    @Test(timeout = CASE_LIMIT_MS)
    fun closeClosesALateDescriptorAndResolvesNoGain() = runBlocking {
        /** Signal that the blocking opener began. */
        val started = CountDownLatch(1)
        /** Release for the stalled opener, held until after the resolver is closed. */
        val release = CountDownLatch(1)
        /** Descriptor the stalled opener eventually returns. */
        val late = FakeDescriptor()
        /** Number of native gain calls made. */
        val gainReads = AtomicInteger(0)
        /** Resolver whose opener waits for [release] before returning [late]. */
        val resolver: NormalizationGainResolver<FakeDescriptor> = NormalizationGainResolver(
            dispatcher = Dispatchers.IO,
            timeoutMs = CASE_LIMIT_MS,
            fingerprintOf = { FAKE_FINGERPRINT },
            openDescriptor = {
                started.countDown()
                release.await(LATCH_WAIT_SECONDS, TimeUnit.SECONDS)
                late
            },
            resolveGain = { _, _ ->
                gainReads.incrementAndGet()
                FAKE_GAIN
            },
            report = { _, _ -> },
        )
        /** Coroutine waiting for the stalled resolution, on another thread because this one blocks on [started]. */
        val resolution = launch(Dispatchers.IO) { resolver.resolve("content://invented/close") }
        assertTrue("the opener started", started.await(LATCH_WAIT_SECONDS, TimeUnit.SECONDS))
        resolver.close()
        release.countDown()
        assertTrue("the late descriptor is closed", late.closed.await(LATCH_WAIT_SECONDS, TimeUnit.SECONDS))
        resolution.cancel()
        resolution.join()
        assertEquals("no gain is read after close", 0, gainReads.get())
    }
}

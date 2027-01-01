package dev.monochromatic.musicplayer.core

import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.async
import kotlinx.coroutines.cancelAndJoin
import kotlinx.coroutines.launch
import kotlinx.coroutines.runBlocking
import kotlinx.coroutines.withTimeout
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test
import java.util.concurrent.atomic.AtomicInteger

/** Verifies the pause gate on its own: fast path, blocking, resume, cancellation and the observable flag. */
class SweepPauseGateTest {
    /** Confirms a gate that was never paused lets a worker straight through. */
    @Test
    fun openGateReturnsImmediately() = runBlocking {
        /** Gate that was never paused. */
        val gate = SweepPauseGate()
        withTimeout(WAIT_MS) { gate.awaitResumed() }
        assertFalse(gate.paused.value)
    }

    /** Confirms a paused gate holds a worker until resume, and then lets it through. */
    @Test
    fun pausedGateHoldsUntilResume() = runBlocking {
        /** Gate that starts paused. */
        val gate = SweepPauseGate()
        gate.pause()
        /** Count of workers that passed the gate. */
        val passed = AtomicInteger(0)
        /** Worker waiting at the gate. */
        val worker = launch(Dispatchers.Default) {
            gate.awaitResumed()
            passed.incrementAndGet()
        }
        waitUntil("the worker to wait at the gate") { gate.waitingWorkers == 1 }
        assertEquals("a paused gate must hold the worker", 0, passed.get())
        gate.resume()
        withTimeout(WAIT_MS) { worker.join() }
        assertEquals(1, passed.get())
        assertEquals("the resumed worker left the gate", 0, gate.waitingWorkers)
    }

    /** Confirms cancelling a worker that waits at a paused gate ends it instead of hanging. */
    @Test
    fun cancelWhilePausedDoesNotHang() = runBlocking {
        /** Gate that stays paused for the whole test. */
        val gate = SweepPauseGate()
        gate.pause()
        /** Worker that waits at the gate. */
        val worker = launch(Dispatchers.Default) { gate.awaitResumed() }
        waitUntil("the worker to wait at the gate") { gate.waitingWorkers == 1 }
        withTimeout(WAIT_MS) { worker.cancelAndJoin() }
        assertTrue(worker.isCancelled)
        assertEquals("the cancelled worker left the gate", 0, gate.waitingWorkers)
    }

    /** Confirms pause and resume are idempotent and the observable flag follows them. */
    @Test
    fun pauseAndResumeAreIdempotent() {
        /** Gate under test. */
        val gate = SweepPauseGate()
        gate.pause()
        gate.pause()
        assertTrue(gate.paused.value)
        gate.resume()
        gate.resume()
        assertFalse(gate.paused.value)
    }

    /** Confirms every one of several waiting workers is released by one resume. */
    @Test
    fun resumeReleasesEveryWaitingWorker() = runBlocking {
        /** Gate that starts paused. */
        val gate = SweepPauseGate()
        gate.pause()
        /** Workers that wait at the gate, started without delay so they all reach it. */
        val workers = List(WORKERS) { async(Dispatchers.Default) { gate.awaitResumed() } }
        waitUntil("every worker to wait at the gate") { gate.waitingWorkers == WORKERS }
        gate.resume()
        withTimeout(WAIT_MS) { workers.forEach { worker -> worker.await() } }
        assertEquals("all released workers left the gate", 0, gate.waitingWorkers)
    }

    private companion object {
        /** Number of waiting workers in the release test. */
        private const val WORKERS = 6

        /** Upper bound for something that must finish, in milliseconds. */
        private const val WAIT_MS = 5_000L
    }
}

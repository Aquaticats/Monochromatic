package dev.monochromatic.musicplayer

import dev.monochromatic.musicplayer.core.SweepPauseGate
import dev.monochromatic.musicplayer.core.waitUntil
import kotlinx.coroutines.CompletableDeferred
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.cancelAndJoin
import kotlinx.coroutines.launch
import kotlinx.coroutines.runBlocking
import kotlinx.coroutines.withTimeout
import org.junit.Assert.assertEquals
import org.junit.Assert.assertThrows
import org.junit.Assert.assertTrue
import org.junit.Test
import java.util.concurrent.ConcurrentHashMap
import java.util.concurrent.atomic.AtomicInteger

/**
 * Fast JVM unit tests for [sweepTracksInParallel], the concurrency skeleton shared by the foreground
 * [PeakSweepService] and the background [PeakSweepWorker]. Everything Android (the per-track decode,
 * the cache flush, the progress notification) is injected, so these run off-device with fakes and
 * deterministically exercise the cursor, the flushes, the bound, the tallies, and cancellation,
 * none of which an on-device run could cover once the device cache is already warm.
 */
class PeakSweepCoordinatorTest {
    /** The lock-free cursor must hand each index to exactly one worker: no skips, no duplicates. */
    @Test
    fun parallelWorkersProcessEveryItemExactlyOnce() = runBlocking {
        val items = (0 until ITEM_COUNT).toList()
        val seen = ConcurrentHashMap.newKeySet<Int>()
        val calls = AtomicInteger(0)
        val tally = sweepTracksInParallel(
            items = items,
            workers = MANY_WORKERS,
            dispatcher = Dispatchers.Default,
            notifyEvery = NOTIFY_EVERY,
            maxTracks = Int.MAX_VALUE,
            process = { item ->
                calls.incrementAndGet()
                seen.add(item)
                SweepOutcome.MEASURED
            },
            onFlush = { },
            onProgress = { _, _ -> },
        )
        assertEquals("every item is claimed once", ITEM_COUNT, calls.get())
        assertEquals("the same set of items is covered", items.toSet(), seen)
        assertEquals(ITEM_COUNT, tally.processed)
        assertEquals(ITEM_COUNT, tally.measured)
        assertEquals(ITEM_COUNT, tally.total)
    }

    /** maxTracks caps the sweep to a slice (how a test or a bounded run stays short). */
    @Test
    fun honorsMaxTracksBound() = runBlocking {
        val seen = ConcurrentHashMap.newKeySet<Int>()
        val tally = sweepTracksInParallel(
            items = (0 until ITEM_COUNT).toList(),
            workers = FEW_WORKERS,
            dispatcher = Dispatchers.Default,
            notifyEvery = NOTIFY_EVERY,
            maxTracks = SLICE,
            process = { item ->
                seen.add(item)
                SweepOutcome.MEASURED
            },
            onFlush = { },
            onProgress = { _, _ -> },
        )
        assertEquals(SLICE, tally.processed)
        assertEquals(SLICE, seen.size)
        assertEquals(ITEM_COUNT, tally.total)
    }

    /** Each outcome kind lands in its own tally counter. */
    @Test
    fun talliesEachOutcomeKind() = runBlocking {
        val cycle = listOf(
            SweepOutcome.MEASURED,
            SweepOutcome.CACHED,
            SweepOutcome.UNFINGERPRINTABLE,
            SweepOutcome.FAILED,
            SweepOutcome.NO_SOUND,
        )
        val tally = sweepTracksInParallel(
            items = (0 until OUTCOME_ITEMS).toList(),
            workers = FEW_WORKERS,
            dispatcher = Dispatchers.Default,
            notifyEvery = Int.MAX_VALUE,
            maxTracks = Int.MAX_VALUE,
            process = { item -> cycle[item % cycle.size] },
            onFlush = { },
            onProgress = { _, _ -> },
        )
        val perKind = OUTCOME_ITEMS / cycle.size
        assertEquals(perKind, tally.measured)
        assertEquals(perKind, tally.cached)
        assertEquals(perKind, tally.unfingerprintable)
        assertEquals(perKind, tally.failed)
        assertEquals(perKind, tally.noSound)
        assertEquals(OUTCOME_ITEMS, tally.processed)
    }

    /** Writing while measuring is the folder owner's: the sweep asks for one only at its end. */
    @Test
    fun asksForAWriteOnlyAtTheEndOfAnUnpausedSweep() = runBlocking {
        val flushes = AtomicInteger(0)
        sweepTracksInParallel(
            items = (0 until ITEM_COUNT).toList(),
            workers = FEW_WORKERS,
            dispatcher = Dispatchers.Default,
            notifyEvery = Int.MAX_VALUE,
            maxTracks = Int.MAX_VALUE,
            process = { SweepOutcome.MEASURED },
            onFlush = { flushes.incrementAndGet() },
            onProgress = { _, _ -> },
        )
        assertEquals(1, flushes.get())
    }

    /** Cancelling the calling scope stops the workers promptly and still runs the final flush. */
    @Test
    fun cancellationStopsWorkAndStillRunsFinalFlush() = runBlocking {
        val started = AtomicInteger(0)
        val flushes = AtomicInteger(0)
        /** Never completed, so every worker stays on its claimed item until cancelled. */
        val held = CompletableDeferred<Unit>()
        val job = launch {
            sweepTracksInParallel(
                items = (0 until HUGE_COUNT).toList(),
                workers = FEW_WORKERS,
                dispatcher = Dispatchers.Default,
                notifyEvery = Int.MAX_VALUE,
                maxTracks = Int.MAX_VALUE,
                process = {
                    started.incrementAndGet()
                    held.await()
                    SweepOutcome.MEASURED
                },
                onFlush = { flushes.incrementAndGet() },
                onProgress = { _, _ -> },
            )
        }
        waitUntil("every worker to claim its first item") { started.get() == FEW_WORKERS }
        val before = started.get()
        job.cancelAndJoin()
        assertEquals("workers must stop claiming after cancel", before, started.get())
        assertTrue("the final flush must run even on cancellation", flushes.get() >= 1)
    }

    /** A single worker is the serial upkeep sweep: it still covers everything, in order. */
    @Test
    fun singleWorkerSerialCoversAllInOrder() = runBlocking {
        val seen = mutableListOf<Int>()
        val tally = sweepTracksInParallel(
            items = (0 until SERIAL_COUNT).toList(),
            workers = 1,
            dispatcher = Dispatchers.Default,
            notifyEvery = Int.MAX_VALUE,
            maxTracks = Int.MAX_VALUE,
            process = { item ->
                seen.add(item)
                SweepOutcome.MEASURED
            },
            onFlush = { },
            onProgress = { _, _ -> },
        )
        assertEquals(SERIAL_COUNT, tally.processed)
        assertEquals((0 until SERIAL_COUNT).toList(), seen)
    }

    /** While the gate is paused no worker claims a track; resuming completes every item exactly once. */
    @Test
    fun pausedGateStopsClaimsAndResumeFinishesEveryItemOnce() = runBlocking {
        val gate = SweepPauseGate()
        gate.pause()
        val seen = ConcurrentHashMap.newKeySet<Int>()
        val calls = AtomicInteger(0)
        val sweep = launch(Dispatchers.Default) {
            sweepTracksInParallel(
                items = (0 until PAUSE_ITEMS).toList(),
                workers = FEW_WORKERS,
                dispatcher = Dispatchers.Default,
                notifyEvery = Int.MAX_VALUE,
                maxTracks = Int.MAX_VALUE,
                process = { item ->
                    calls.incrementAndGet()
                    seen.add(item)
                    SweepOutcome.MEASURED
                },
                onFlush = { },
                onProgress = { _, _ -> },
                pauseGate = gate,
            )
        }
        waitUntil("every worker to wait at the paused gate") { gate.waitingWorkers == FEW_WORKERS }
        assertEquals("a paused gate must stop every claim", 0, calls.get())
        gate.resume()
        withTimeout(WAIT_MS) { sweep.join() }
        assertEquals("resume continues the same sweep", PAUSE_ITEMS, calls.get())
        assertEquals((0 until PAUSE_ITEMS).toSet(), seen)
    }

    /** Pausing mid-sweep holds the claims at the current count, and a resumed sweep still covers each item once. */
    @Test
    fun pauseMidSweepHoldsClaimsThenResumes() = runBlocking {
        val gate = SweepPauseGate()
        val calls = AtomicInteger(0)
        val seen = ConcurrentHashMap.newKeySet<Int>()
        /** Released once the gate is paused, so each worker stays on its first claim until then. */
        val firstClaims = CompletableDeferred<Unit>()
        val sweep = launch(Dispatchers.Default) {
            sweepTracksInParallel(
                items = (0 until PAUSE_ITEMS).toList(),
                workers = FEW_WORKERS,
                dispatcher = Dispatchers.Default,
                notifyEvery = Int.MAX_VALUE,
                maxTracks = Int.MAX_VALUE,
                process = { item ->
                    val claimed = calls.incrementAndGet()
                    seen.add(item)
                    if (claimed <= FEW_WORKERS) {
                        firstClaims.await()
                    }
                    SweepOutcome.MEASURED
                },
                onFlush = { },
                onProgress = { _, _ -> },
                pauseGate = gate,
            )
        }
        waitUntil("every worker to claim its first item") { calls.get() == FEW_WORKERS }
        gate.pause()
        firstClaims.complete(Unit)
        waitUntil("every worker to wait at the paused gate") { gate.waitingWorkers == FEW_WORKERS }
        val atPause = calls.get()
        assertEquals("no claims while paused", FEW_WORKERS, atPause)
        assertTrue("the sweep must not have finished while paused", atPause < PAUSE_ITEMS)
        gate.resume()
        withTimeout(WAIT_MS) { sweep.join() }
        assertEquals(PAUSE_ITEMS, calls.get())
        assertEquals((0 until PAUSE_ITEMS).toSet(), seen)
    }

    /** Cancelling the scope while the gate is paused ends the sweep instead of hanging, and still flushes. */
    @Test
    fun cancelWhilePausedDoesNotHangAndStillFlushes() = runBlocking {
        val gate = SweepPauseGate()
        gate.pause()
        val flushes = AtomicInteger(0)
        val sweep = launch(Dispatchers.Default) {
            sweepTracksInParallel(
                items = (0 until PAUSE_ITEMS).toList(),
                workers = FEW_WORKERS,
                dispatcher = Dispatchers.Default,
                notifyEvery = Int.MAX_VALUE,
                maxTracks = Int.MAX_VALUE,
                process = { SweepOutcome.MEASURED },
                onFlush = { flushes.incrementAndGet() },
                onProgress = { _, _ -> },
                pauseGate = gate,
            )
        }
        waitUntil("every worker to wait at the paused gate") { gate.waitingWorkers == FEW_WORKERS }
        withTimeout(WAIT_MS) { sweep.cancelAndJoin() }
        assertTrue("the final flush must run even when cancelled while paused", flushes.get() >= 1)
    }

    /** A sweep with no gate is unaffected: it runs to the end exactly as before. */
    @Test
    fun noGateMeansNoPause() = runBlocking {
        val calls = AtomicInteger(0)
        val tally = sweepTracksInParallel(
            items = (0 until PAUSE_ITEMS).toList(),
            workers = FEW_WORKERS,
            dispatcher = Dispatchers.Default,
            notifyEvery = Int.MAX_VALUE,
            maxTracks = Int.MAX_VALUE,
            process = {
                calls.incrementAndGet()
                SweepOutcome.MEASURED
            },
            onFlush = { },
            onProgress = { _, _ -> },
        )
        assertEquals(PAUSE_ITEMS, calls.get())
        assertEquals(PAUSE_ITEMS, tally.processed)
    }

    /** Zero workers must be refused at entry, not report an empty finished sweep. */
    @Test
    fun zeroWorkersIsRefused() {
        val error = assertThrows(IllegalArgumentException::class.java) {
            runBlocking {
                sweepTracksInParallel(
                    items = (0 until PAUSE_ITEMS).toList(),
                    workers = NO_WORKERS,
                    dispatcher = Dispatchers.Default,
                    notifyEvery = NOTIFY_EVERY,
                    maxTracks = Int.MAX_VALUE,
                    process = { SweepOutcome.MEASURED },
                    onFlush = { },
                    onProgress = { _, _ -> },
                )
            }
        }
        assertTrue(error.message.orEmpty().contains("workers"))
    }

    private companion object {
        private const val ITEM_COUNT = 500
        private const val MANY_WORKERS = 8
        private const val FEW_WORKERS = 4
        private const val NOTIFY_EVERY = 16
        private const val SLICE = 50
        private const val OUTCOME_ITEMS = 400
        private const val HUGE_COUNT = 10_000
        private const val SERIAL_COUNT = 30
        private const val PAUSE_ITEMS = 60
        private const val WAIT_MS = 5_000L
        private const val NO_WORKERS = 0
    }
}

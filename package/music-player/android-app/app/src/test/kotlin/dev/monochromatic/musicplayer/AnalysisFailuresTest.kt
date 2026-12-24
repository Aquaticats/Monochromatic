package dev.monochromatic.musicplayer

import java.util.concurrent.CountDownLatch
import java.util.concurrent.TimeUnit
import java.util.concurrent.atomic.AtomicReference
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

/** Longest wait of one test step, in seconds. */
private const val WAIT_SECONDS: Long = 30L

/**
 * A URI collection whose iterator waits until the test releases it, so a report pauses after reading the pending set
 * and before writing the merged set back.
 */
private class SlowUriCollection(
    private val started: CountDownLatch,
    private val release: CountDownLatch,
    private val uris: List<String>,
) : Collection<String> by uris {
    override fun iterator(): Iterator<String> {
        started.countDown()
        if (!release.await(WAIT_SECONDS, TimeUnit.SECONDS)) {
            error("the test did not release the slow report")
        }
        return uris.iterator()
    }
}

/** D113: the measures of freshly analyzed tracks reach the host once; failure reports are in the notification tests. */
class AnalysisFailuresTest {
    @Test
    fun measuredTracksAreHandedToTheHostOnceSoItReadsTheirNewMeasures() {
        MeasureInvalidation.take()
        MeasureInvalidation.report(listOf("content://a/1", "content://a/2"))
        MeasureInvalidation.report(listOf("content://a/2"))
        assertEquals(setOf("content://a/1", "content://a/2"), MeasureInvalidation.take())
        assertTrue(MeasureInvalidation.take().isEmpty())
        MeasureInvalidation.report(emptyList())
        assertTrue(MeasureInvalidation.pending.isEmpty())
    }

    @Test
    fun aReadEndsTheStalenessOfWhatItAnswersButNotOfALaterReport() {
        MeasureInvalidation.take()
        MeasureInvalidation.report(listOf("content://a/1", "content://a/2", "content://a/3"))
        val asked: Map<String, Long> = MeasureInvalidation.pending
        // Reported again while its read runs, so that read may have missed the newer measure.
        MeasureInvalidation.report(listOf("content://a/2"))
        MeasureInvalidation.settle(asked = asked, read = setOf("content://a/1", "content://a/2"))
        assertEquals(setOf("content://a/2", "content://a/3"), MeasureInvalidation.take())
    }

    @Test(timeout = 60_000)
    fun twoReportsThatOverlapKeepBothSets() {
        MeasureInvalidation.take()
        MeasureInvalidation.report(listOf("seed"))
        val started = CountDownLatch(1)
        val release = CountDownLatch(1)
        val slow = SlowUriCollection(started = started, release = release, uris = listOf("first"))
        val first = Thread { MeasureInvalidation.report(slow) }
        first.start()
        assertTrue("the first report began", started.await(WAIT_SECONDS, TimeUnit.SECONDS))
        val secondStarted = CountDownLatch(1)
        val second = Thread {
            secondStarted.countDown()
            MeasureInvalidation.report(listOf("second"))
        }
        second.start()
        assertTrue("the second report was launched", secondStarted.await(WAIT_SECONDS, TimeUnit.SECONDS))
        // Let the second report finish while the first is still copying its input; a locked report waits instead.
        second.join(500L)
        release.countDown()
        first.join(WAIT_SECONDS * 1000L)
        second.join(WAIT_SECONDS * 1000L)
        assertEquals(setOf("seed", "first", "second"), MeasureInvalidation.take())
    }

    @Test(timeout = 60_000)
    fun aTakeDuringAReportHandsOverTheReportAndLeavesNothingPending() {
        MeasureInvalidation.take()
        MeasureInvalidation.report(listOf("seed"))
        val started = CountDownLatch(1)
        val release = CountDownLatch(1)
        val slow = SlowUriCollection(started = started, release = release, uris = listOf("fresh"))
        val reporter = Thread { MeasureInvalidation.report(slow) }
        reporter.start()
        assertTrue("the slow report began", started.await(WAIT_SECONDS, TimeUnit.SECONDS))
        val taken = AtomicReference<Set<String>?>(null)
        val taker = Thread { taken.set(MeasureInvalidation.take()) }
        taker.start()
        // Let the take finish while the report is held; a locked take waits for the report instead.
        taker.join(500L)
        release.countDown()
        reporter.join(WAIT_SECONDS * 1000L)
        taker.join(WAIT_SECONDS * 1000L)
        assertEquals(setOf("seed", "fresh"), taken.get())
        assertTrue(MeasureInvalidation.take().isEmpty())
    }
}

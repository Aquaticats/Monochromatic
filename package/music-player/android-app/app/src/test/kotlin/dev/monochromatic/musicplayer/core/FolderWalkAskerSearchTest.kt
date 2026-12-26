// The folder walk's asker search over made-up answer rates.

package dev.monochromatic.musicplayer.core

import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

/** Runs the search for [windows] windows and answers the askers allowed in each. */
private fun search(most: Int, windows: Int, rate: (Int) -> Double): List<Int> {
    /** The search under test. */
    val count = FolderWalkAskerSearch.forRatesThatJump(most = most)
    /** Allowed askers, the first before any window. */
    val allowed: MutableList<Int> = mutableListOf(count.allowed())
    repeat(windows) {
        /** Askers allowed in this window. */
        val now: Int = count.allowed()
        allowed.add(count.next(rate = rate(now)))
    }
    return allowed
}

/** How many of the last hundred windows allowed [readers] askers. */
private fun share(allowed: List<Int>, readers: Int): Int =
    allowed.takeLast(100).count { now -> now == readers }

/** Pins the folder walk's carried-over reader-count rule. */
class FolderWalkAskerSearchTest {
    /** A drive that answers one request at a time settles back to one asker. */
    @Test
    fun aDriveThatAnswersOneAtATimeKeepsOneAsker() {
        /** Askers allowed over many windows of a constant rate. */
        val allowed: List<Int> = search(most = 8, windows = 300) { _ -> 30.0 }
        assertTrue("kept one asker in ${share(allowed, 1)} windows", share(allowed, 1) >= 85)
        assertTrue("tried at most four askers once: $allowed", allowed.max() <= 4)
        assertEquals(1, allowed.last())
    }

    /** A drive that answers many requests at once reaches the most askers by doubling. */
    @Test
    fun aFastDriveDoublesUpToTheMostAskers() {
        /** Askers allowed over the first windows of a fast drive. */
        val allowed: List<Int> = search(most = 8, windows = 20) { now -> 100.0 * now }
        assertEquals(listOf(1, 2, 4, 8), allowed.take(4))
        assertEquals(8, allowed.last())
    }

    /** Two askers that bring nothing on a slow drive are followed by one trial of four, which settles back to one. */
    @Test
    fun twoThatBringNothingTryFourOnceAndThenSettleBackToOne() {
        /** Askers allowed over many windows of a slow constant-rate drive. */
        val allowed: List<Int> = search(most = 8, windows = 300) { _ -> 20.0 }
        assertTrue("four were tried: $allowed", 4 in allowed)
        assertEquals(1, allowed.last())
    }

    /** A drive whose rate falls as askers are added keeps fewer askers. */
    @Test
    fun aDriveThatGetsSlowerWithMoreAskersKeepsOne() {
        /** Askers allowed over windows where more askers lower the rate. */
        val allowed: List<Int> = search(most = 8, windows = 300) { now ->
            if (now == 1) 150.0 else 60.0
        }
        assertTrue("kept one asker in ${share(allowed, 1)} windows", share(allowed, 1) >= 85)
        assertTrue("never more than two askers: $allowed", allowed.all { now -> now <= 2 })
    }
}

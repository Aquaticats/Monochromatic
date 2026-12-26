package dev.monochromatic.musicplayer

import dev.monochromatic.musicplayer.core.MEASURES_HELD
import dev.monochromatic.musicplayer.core.MeasureStep
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner

/** Cases of what the page refresh is told was measured since it asked last. */
@RunWith(RobolectricTestRunner::class)
class SweepProgressStepTest {
    /** Takes what an earlier case left in the process-wide holder. */
    @Before
    fun begin() {
        SweepProgress.takeStep()
    }

    /** Leaves nothing for the next case. */
    @After
    fun end() {
        SweepProgress.reset()
        SweepProgress.takeStep()
    }

    @Test
    fun reportedSongsWaitTogetherUntilTheyAreTakenOnce() {
        SweepProgress.report(done = 1, total = 3, song = "a")
        SweepProgress.report(done = 2, total = 3, song = "b")
        assertEquals(listOf("a", "b"), SweepProgress.takeStep()?.songs?.toList())
        assertNull("nothing waits any more", SweepProgress.takeStep())
    }

    @Test
    fun aReportWithoutASongConcernsAnyPage() {
        SweepProgress.report(done = 1, total = 3, song = "a")
        SweepProgress.report(done = 3, total = 3)
        assertEquals(MeasureStep(), SweepProgress.takeStep())
    }

    @Test
    fun moreSongsThanTheWindowHoldsConcernAnyPage() {
        for (song in 0..MEASURES_HELD) {
            SweepProgress.report(done = song, total = MEASURES_HELD, song = "song-$song")
        }
        assertTrue("no song is named", SweepProgress.takeStep()?.namesNoSongs == true)
    }

    @Test
    fun aSweepThatStopsLetsThePageBeReadOnceMore() {
        SweepProgress.report(done = 1, total = 3, song = "a")
        SweepProgress.reset()
        assertEquals(SWEEP_PROGRESS_IDLE, SweepProgress.snapshot)
        assertEquals(MeasureStep(), SweepProgress.takeStep())
    }
}

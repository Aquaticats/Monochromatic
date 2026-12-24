package dev.monochromatic.musicplayer

import dev.monochromatic.musicplayer.core.MEASURES_HELD
import dev.monochromatic.musicplayer.core.MEASURE_READ_SONGS
import dev.monochromatic.musicplayer.core.TrackMeasure
import dev.monochromatic.musicplayer.core.pageMeasurePasses
import kotlinx.coroutines.flow.flowOf
import kotlinx.coroutines.runBlocking
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner

/** Songs of a page that is many reads long. */
private const val PAGE_SONGS: Int = MEASURE_READ_SONGS * 20

/** The window's measures, and what a read asks about, do not grow with the library. */
@RunWith(RobolectricTestRunner::class)
class MeasureBoundsTest {
    private val measure = TrackMeasure(durationSec = 1.0, peakDbtp = -1.0, peakExact = true)

    private fun page(): List<Track> = List(PAGE_SONGS) { song -> Track(uri = "u$song", displayPath = "$song.flac") }

    @Test
    fun theWindowHoldsNoMoreThanItsBoundHoweverMuchIsRead() {
        val controller = PlayerController(FakeAudioEngine())
        for (read in 0 until 20) {
            controller.mergeMeasures(List(MEASURE_READ_SONGS) { at -> "u${read * MEASURE_READ_SONGS + at}" to measure }.toMap())
        }
        assertEquals(MEASURES_HELD, controller.uiState.measures.size)
        assertTrue("the last read stays", "u${PAGE_SONGS - 1}" in controller.uiState.measures)
        controller.release()
    }

    @Test
    fun oneReadOfALongPageAsksAboutARunAroundTheScreen() {
        val asked: MutableList<Int> = mutableListOf()
        val screen: Int = PAGE_SONGS / 2
        runBlocking {
            val run: PageRun = PageRun.of(page(), screen)
            asked.add(run.songs.size)
            assertEquals("u$screen", run.songs[run.screenStart].uri)
            pageMeasurePasses(
                steps = flowOf(0),
                tracks = page(),
                known = { emptyMap() },
                firstVisibleUri = { "u$screen" },
                read = { _, _, _ -> emptyMap() },
                publish = { _ -> },
                log = { _ -> },
            )
        }
        assertEquals(listOf(MEASURE_READ_SONGS), asked)
    }

    @Test
    fun manySmallReportsKeepNoMoreAddressesThanTheirBound() {
        MeasureInvalidation.take()
        val before: Long = MeasureInvalidation.everything
        for (read in 0 until 20) {
            MeasureInvalidation.report(List(MEASURE_READ_SONGS) { at -> "u${read * MEASURE_READ_SONGS + at}" })
        }
        assertTrue("${MeasureInvalidation.pending.size} kept", MeasureInvalidation.pending.size <= PENDING_MEASURES_HELD)
        assertTrue("the window is told to report itself", MeasureInvalidation.everything > before)
        MeasureInvalidation.take()
    }

    @Test
    fun aSongWhoseMeasureIsNotShownIsNotKeptAsStale() {
        MeasureInvalidation.take()
        MeasureInvalidation.report(listOf("shown", "unshown"))
        MeasureInvalidation.forgetUnheld(setOf("shown", "another"))
        assertEquals(setOf("shown"), MeasureInvalidation.take())
    }

    @Test
    fun aReportOfAWholeLibraryKeepsNoAddressOfIt() {
        MeasureInvalidation.take()
        val before: Long = MeasureInvalidation.everything
        MeasureInvalidation.report(List(PAGE_SONGS) { song -> "u$song" })
        assertTrue(MeasureInvalidation.pending.isEmpty())
        assertEquals(before + 1, MeasureInvalidation.everything)
    }
}

package dev.monochromatic.musicplayer

import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Test

/** The loaded track's second, length and wish, which a load behind it leaves alone. */
private const val ENGINE_SEC: Double = 26.0

private const val ENGINE_LENGTH_SEC: Double = 600.0

private const val SEEK_SEC: Double = 3.0

/** Which track the engine answers for while another file is still opening. */
class OpeningBehindTest {
    private fun load(keepsCurrent: Boolean): PendingLoad =
        PendingLoad(generation = 1, uri = "content://invented/next", play = false, keepsCurrent = keepsCurrent)

    @Test
    fun aLoadBehindTheTrackLeavesItsSecondLengthAndWish() {
        val behind: PendingLoad = load(keepsCurrent = true)
        assertEquals(ENGINE_SEC, shownPositionSec(unloaded = false, pending = behind) { ENGINE_SEC }, 0.0)
        assertEquals(ENGINE_LENGTH_SEC, shownDurationSec(false, behind) { ENGINE_LENGTH_SEC }, 0.0)
        assertEquals(true, shownPlayWhenReady(behind) { true })
        val moved: MutableList<Double> = mutableListOf()
        seekShown(behind, SEEK_SEC) { second -> moved += second }
        assertEquals(listOf(SEEK_SEC), moved)
        assertNull(behind.seekSec)
    }

    @Test
    fun aLoadWithNothingBehindItStandsAtItsOwnStart() {
        val alone: PendingLoad = load(keepsCurrent = false)
        assertEquals(0.0, shownPositionSec(unloaded = false, pending = alone) { ENGINE_SEC }, 0.0)
        assertEquals(0.0, shownDurationSec(false, alone) { ENGINE_LENGTH_SEC }, 0.0)
        assertEquals(false, shownPlayWhenReady(alone) { true })
        seekShown(alone, SEEK_SEC) { error("the loaded track was moved") }
        assertEquals(SEEK_SEC, shownPositionSec(unloaded = false, pending = alone) { ENGINE_SEC }, 0.0)
    }

    @Test
    fun onlyALoadWithNothingBehindItOpensFromSilence() {
        assertEquals(true, opensFromSilence(load(keepsCurrent = false)))
        assertEquals(false, opensFromSilence(load(keepsCurrent = true)))
        assertEquals(false, opensFromSilence(null))
    }

    @Test
    fun withNothingLoadedNoSecondOfAnEarlierTrackIsRead() {
        assertEquals(0.0, shownPositionSec(unloaded = true, pending = null) { ENGINE_SEC }, 0.0)
        assertEquals(0.0, shownDurationSec(true, null) { ENGINE_LENGTH_SEC }, 0.0)
    }
}

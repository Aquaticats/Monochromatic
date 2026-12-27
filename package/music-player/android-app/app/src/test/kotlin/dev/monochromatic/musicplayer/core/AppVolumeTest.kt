package dev.monochromatic.musicplayer.core

import org.junit.Assert.assertEquals
import org.junit.Test

/** Pins the app-volume slider's pure percentage words and its whole-percent mapping (D194). */
class AppVolumeTest {
    private companion object {
        /** Zero zone of a device whose drags start 8 dp late. */
        const val ZERO_ZONE_DP: Float = APP_VOLUME_FINGER_ZONE_DP + 8f
    }

    /** The percentage text is plain for values above zero and names silence at zero. */
    @Test
    fun theTextNamesEachPercentageAndSilenceAtZero() {
        assertEquals("100%", appVolumePercentText(100))
        assertEquals("40%", appVolumePercentText(40))
        assertEquals("0%, silent", appVolumePercentText(0))
    }

    /** Up to the end of the zero zone a position is 0%, and from there to the right end the percentages are even. */
    @Test
    fun theSliderMapsToWholePercentagesFromTheEndOfTheZeroZone() {
        val width = 300f
        val evenPart = width - ZERO_ZONE_DP
        fun percentAt(xDp: Float): Int = appVolumePercentForSlider(xDp / width * 100f, width, ZERO_ZONE_DP)
        assertEquals(0, percentAt(0f))
        assertEquals(0, percentAt(ZERO_ZONE_DP))
        assertEquals(1, percentAt(ZERO_ZONE_DP + evenPart / 100f))
        assertEquals(50, percentAt(ZERO_ZONE_DP + evenPart / 2f))
        assertEquals(100, percentAt(width))
        assertEquals(0, percentAt(-width))
        assertEquals(100, percentAt(2f * width))
    }

    /** Every whole percentage maps back to itself through the slider position. */
    @Test
    fun everyPercentageIsReachableAndRoundTripsThroughTheSliderPosition() {
        for (percent in 1..100) {
            val raw = appVolumeSliderPositionForPercent(percent, 300f, ZERO_ZONE_DP)
            assertEquals(percent, appVolumePercentForSlider(raw, 300f, ZERO_ZONE_DP))
        }
        assertEquals(0f, appVolumeSliderPositionForPercent(0, 300f, ZERO_ZONE_DP), 0f)
    }

    /** On a narrow track the same zero zone keeps every low percentage reachable. */
    @Test
    fun aNarrowTrackKeepsItsLowPercentagesReachable() {
        assertEquals(0, appVolumePercentForSlider(5f, 102f, ZERO_ZONE_DP))
        for (percent in 1..100) {
            val raw = appVolumeSliderPositionForPercent(percent, 102f, ZERO_ZONE_DP)
            assertEquals(percent, appVolumePercentForSlider(raw, 102f, ZERO_ZONE_DP))
        }
    }
}

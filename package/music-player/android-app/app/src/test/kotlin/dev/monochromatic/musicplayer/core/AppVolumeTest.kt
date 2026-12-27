package dev.monochromatic.musicplayer.core

import org.junit.Assert.assertEquals
import org.junit.Test

/** Pins the app-volume slider's pure percentage words and its whole-percent mapping (D194). */
class AppVolumeTest {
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
        val evenPart = width - APP_VOLUME_ZERO_ZONE_DP
        fun percentAt(xDp: Float): Int = appVolumePercentForSlider(rawPercent = xDp / width * 100f, trackWidthDp = width)
        assertEquals(0, percentAt(0f))
        assertEquals(0, percentAt(APP_VOLUME_ZERO_ZONE_DP))
        assertEquals(1, percentAt(APP_VOLUME_ZERO_ZONE_DP + evenPart / 100f))
        assertEquals(50, percentAt(APP_VOLUME_ZERO_ZONE_DP + evenPart / 2f))
        assertEquals(100, percentAt(width))
        assertEquals(0, percentAt(-width))
        assertEquals(100, percentAt(2f * width))
    }

    /** Every whole percentage maps back to itself through the slider position. */
    @Test
    fun everyPercentageIsReachableAndRoundTripsThroughTheSliderPosition() {
        for (percent in 1..100) {
            val raw = appVolumeSliderPositionForPercent(percent, trackWidthDp = 300f)
            assertEquals(percent, appVolumePercentForSlider(rawPercent = raw, trackWidthDp = 300f))
        }
        assertEquals(0f, appVolumeSliderPositionForPercent(0, trackWidthDp = 300f), 0f)
    }

    /** On a narrow track the same zero zone keeps every low percentage reachable. */
    @Test
    fun aNarrowTrackKeepsItsLowPercentagesReachable() {
        assertEquals(0, appVolumePercentForSlider(rawPercent = 5f, trackWidthDp = 102f))
        for (percent in 1..100) {
            val raw = appVolumeSliderPositionForPercent(percent, trackWidthDp = 102f)
            assertEquals(percent, appVolumePercentForSlider(rawPercent = raw, trackWidthDp = 102f))
        }
    }
}

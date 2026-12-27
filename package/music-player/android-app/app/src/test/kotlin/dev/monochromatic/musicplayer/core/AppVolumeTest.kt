package dev.monochromatic.musicplayer.core

import org.junit.Assert.assertEquals
import org.junit.Test

/** Pins the app-volume slider's pure percentage words and its whole-percent mapping (D194). */
class AppVolumeTest {
    private companion object {
        /** End zone of a device whose drags start 8 dp late. */
        const val END_ZONE_DP: Float = APP_VOLUME_FINGER_ZONE_DP + 8f
    }

    /** The percentage text is plain for values above zero and names silence at zero. */
    @Test
    fun theTextNamesEachPercentageAndSilenceAtZero() {
        assertEquals("100%", appVolumePercentText(100))
        assertEquals("40%", appVolumePercentText(40))
        assertEquals("0%, silent", appVolumePercentText(0))
    }

    /** A position in the zone of an end is that end, and between the zones the percentages are even. */
    @Test
    fun theSliderMapsToWholePercentagesBetweenTheZonesOfItsEnds() {
        val width = 300f
        val evenPart = width - 2f * END_ZONE_DP
        fun percentAt(xDp: Float): Int = appVolumePercentForSlider(xDp / width * 100f, width, END_ZONE_DP)
        assertEquals(0, percentAt(0f))
        assertEquals(0, percentAt(END_ZONE_DP - 0.1f))
        assertEquals(1, percentAt(END_ZONE_DP + evenPart / 100f))
        assertEquals(50, percentAt(width / 2f))
        assertEquals(99, percentAt(width - END_ZONE_DP - evenPart / 100f))
        assertEquals(100, percentAt(width - END_ZONE_DP + 0.1f))
        assertEquals(100, percentAt(width))
        assertEquals(0, percentAt(-width))
        assertEquals(100, percentAt(2f * width))
    }

    /** Every whole percentage maps back to itself through the slider position. */
    @Test
    fun everyPercentageIsReachableAndRoundTripsThroughTheSliderPosition() {
        for (percent in 1..100) {
            val raw = appVolumeSliderPositionForPercent(percent, 300f, END_ZONE_DP)
            assertEquals(percent, appVolumePercentForSlider(raw, 300f, END_ZONE_DP))
        }
        assertEquals(0f, appVolumeSliderPositionForPercent(0, 300f, END_ZONE_DP), 0f)
        assertEquals(100f, appVolumeSliderPositionForPercent(100, 300f, END_ZONE_DP), 0f)
    }

    /** On a narrow track the same zones keep every percentage reachable. */
    @Test
    fun aNarrowTrackKeepsEveryPercentageReachable() {
        assertEquals(0, appVolumePercentForSlider(5f, 102f, END_ZONE_DP))
        for (percent in 1..100) {
            val raw = appVolumeSliderPositionForPercent(percent, 102f, END_ZONE_DP)
            assertEquals(percent, appVolumePercentForSlider(raw, 102f, END_ZONE_DP))
        }
    }
}

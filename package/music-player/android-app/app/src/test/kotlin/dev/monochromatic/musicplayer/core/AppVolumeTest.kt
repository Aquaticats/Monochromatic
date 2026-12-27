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

    /** A position on the track maps to whole percentages, with the first 12 dp counting as zero. */
    @Test
    fun theSliderMapsToWholePercentagesWithTwelveDpAtZero() {
        assertEquals(0, appVolumePercentForSlider(rawPercent = 0f, trackWidthDp = 300f))
        assertEquals(0, appVolumePercentForSlider(rawPercent = 2f, trackWidthDp = 300f))
        assertEquals(0, appVolumePercentForSlider(rawPercent = 4f, trackWidthDp = 300f))
        assertEquals(6, appVolumePercentForSlider(rawPercent = 10f, trackWidthDp = 300f))
        assertEquals(38, appVolumePercentForSlider(rawPercent = 40f, trackWidthDp = 300f))
        assertEquals(100, appVolumePercentForSlider(rawPercent = 100f, trackWidthDp = 300f))
        assertEquals(0, appVolumePercentForSlider(rawPercent = -5f, trackWidthDp = 300f))
        assertEquals(100, appVolumePercentForSlider(rawPercent = 120f, trackWidthDp = 300f))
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

    /** On a narrow track the same 12 dp zero end keeps every low percentage reachable. */
    @Test
    fun aNarrowTrackKeepsItsLowPercentagesReachable() {
        assertEquals(0, appVolumePercentForSlider(rawPercent = 5f, trackWidthDp = 102f))
        assertEquals(9, appVolumePercentForSlider(rawPercent = 20f, trackWidthDp = 102f))
        for (percent in 1..100) {
            val raw = appVolumeSliderPositionForPercent(percent, trackWidthDp = 102f)
            assertEquals(percent, appVolumePercentForSlider(rawPercent = raw, trackWidthDp = 102f))
        }
    }
}

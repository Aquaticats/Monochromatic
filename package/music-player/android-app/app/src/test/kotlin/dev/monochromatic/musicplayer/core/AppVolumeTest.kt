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

    /** A position on the track maps to whole percentages, with the last piece of the way counting as zero. */
    @Test
    fun theSliderMapsToWholePercentagesAndTheLeftEndCountsAsZero() {
        assertEquals(0, appVolumePercentForSlider(rawPercent = 0f, trackWidthDp = 300f))
        assertEquals(0, appVolumePercentForSlider(rawPercent = 1f, trackWidthDp = 300f))
        assertEquals(0, appVolumePercentForSlider(rawPercent = 2f, trackWidthDp = 300f))
        assertEquals(40, appVolumePercentForSlider(rawPercent = 40f, trackWidthDp = 300f))
        assertEquals(41, appVolumePercentForSlider(rawPercent = 40.6f, trackWidthDp = 300f))
        assertEquals(100, appVolumePercentForSlider(rawPercent = 100f, trackWidthDp = 300f))
        assertEquals(0, appVolumePercentForSlider(rawPercent = -5f, trackWidthDp = 300f))
        assertEquals(100, appVolumePercentForSlider(rawPercent = 120f, trackWidthDp = 300f))
    }

    /** On a narrow list pane the finger-width zero zone is capped so low percentages stay settable. */
    @Test
    fun aNarrowTrackKeepsItsLowPercentagesUsable() {
        assertEquals(0, appVolumePercentForSlider(rawPercent = 5f, trackWidthDp = 102f))
        assertEquals(10, appVolumePercentForSlider(rawPercent = 10f, trackWidthDp = 102f))
        assertEquals(40, appVolumePercentForSlider(rawPercent = 40f, trackWidthDp = 102f))
    }
}

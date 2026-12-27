package dev.monochromatic.musicplayer.core

import org.junit.Assert.assertEquals
import org.junit.Test

/** Pins the gain rule for a short interruption that allows ducking (D134). */
class FocusDuckTest {
    /** Without a duck the engine plays at full gain. */
    @Test
    fun anUnduckedPlayerPlaysAtFullGain() {
        assertEquals(1.0f, gainWhileDucked(ducked = false), 0.0f)
    }

    /** A duck lowers the gain to a fifth, the level Android's own ducking reaches. */
    @Test
    fun aDuckedPlayerPlaysAtAFifthOfFullGain() {
        assertEquals(0.2f, gainWhileDucked(ducked = true), 1e-6f)
    }

    /** Ending the duck raises the gain back to full, the amount it lowered to a fifth. */
    @Test
    fun endingTheDuckPutsFullGainBack() {
        assertEquals(0.2f, gainWhileDucked(ducked = true), 1e-6f)
        assertEquals(1.0f, gainWhileDucked(ducked = false), 0.0f)
    }

    /** The app volume and a duck multiply, and ending the duck returns to the app volume rather than 100%. */
    @Test
    fun theAppVolumeAndDuckMultiplyAndDuckEndReturnsToTheAppVolume() {
        /** A quiet app-volume factor, standing for forty percent through the shared Rust rule. */
        val appVolumeGain: Float = 0.064f
        assertEquals(0.0128f, gainWhileDucked(ducked = true, appVolumeGain = appVolumeGain), 1e-6f)
        assertEquals(appVolumeGain, gainWhileDucked(ducked = false, appVolumeGain = appVolumeGain), 0.0f)
    }

    /** The factor is the framework's duck level, so a change to it fails here and is noticed. */
    @Test
    fun theFactorIsTheFrameworkDuckLevel() {
        assertEquals(0.2f, DUCKED_GAIN_FACTOR, 0.0f)
    }
}

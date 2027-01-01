package dev.monochromatic.musicplayer

import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Test

/** Pins that the app-volume factor comes from the shared Rust rule through the native bridge. */
class AppVolumeNativeTest {
    /** Loads the host library copy before any native call. */
    @Before
    fun loadLibrary() {
        loadPlayerLibrary()
    }

    /** The endpoints and a middle percentage match the shared cube rule. */
    @Test
    fun theFactorComesFromTheSharedRustFunction() {
        assertEquals(1.0f, gainOfAppVolume(100), 0.0f)
        assertEquals(0.0f, gainOfAppVolume(0), 0.0f)
        assertEquals(0.125f, gainOfAppVolume(50), 1e-6f)
        assertEquals(0.064f, gainOfAppVolume(40), 1e-6f)
    }

    /** Every percentage is louder than the one before it. */
    @Test
    fun everyPercentageIsLouderThanTheOneBefore() {
        var previous = gainOfAppVolume(0)
        for (percent in 1..100) {
            val next = gainOfAppVolume(percent)
            assertTrue("percentage $percent is louder than ${percent - 1}", next > previous)
            previous = next
        }
    }
}

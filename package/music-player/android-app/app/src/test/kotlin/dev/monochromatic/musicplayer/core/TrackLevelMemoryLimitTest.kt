// Host tests of the pure memory limit rules (D144): Automatic's size, the chosen size, clamping to the device's
// memory, the next power-of-two steps, the typed field's parse rule, the supporting line and the spoken button names.

package dev.monochromatic.musicplayer.core

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

/** Verifies every pure rule of the Memory for track levels setting. */
class TrackLevelMemoryLimitTest {
    /** Automatic is the smaller of 100 MB and a hundred twenty-eighth of the device's memory, never below 1 MB. */
    @Test
    fun automaticIsTheSmallerOfOneHundredMegabytesAndAOneHundredTwentyEighth() {
        assertEquals(16, automaticTrackLevelMemoryLimitMb(deviceMemoryMb = 2048))
        assertEquals(32, automaticTrackLevelMemoryLimitMb(deviceMemoryMb = 4096))
        assertEquals(96, automaticTrackLevelMemoryLimitMb(deviceMemoryMb = 12288))
        assertEquals(100, automaticTrackLevelMemoryLimitMb(deviceMemoryMb = 16384))
        assertEquals(100, automaticTrackLevelMemoryLimitMb(deviceMemoryMb = 65536))
        assertEquals(1, automaticTrackLevelMemoryLimitMb(deviceMemoryMb = 64))
        assertEquals(1, automaticTrackLevelMemoryLimitMb(deviceMemoryMb = 0))
    }

    /** The range's top is the device's memory, with a one-megabyte floor for a failed or zero read. */
    @Test
    fun theRangeTopIsTheDeviceMemoryWithAOneMegabyteFloor() {
        assertEquals(2048, memoryRangeMaxMb(deviceMemoryMb = 2048))
        assertEquals(1, memoryRangeMaxMb(deviceMemoryMb = 0))
        assertEquals(1, memoryRangeMaxMb(deviceMemoryMb = -12))
    }

    /** A number outside the range becomes the nearest allowed one. */
    @Test
    fun clampingPullsAnyNumberIntoTheRange() {
        assertEquals(1, clampTrackLevelMemoryLimitMb(megabytes = -5, deviceMemoryMb = 2048))
        assertEquals(1, clampTrackLevelMemoryLimitMb(megabytes = 0, deviceMemoryMb = 2048))
        assertEquals(1, clampTrackLevelMemoryLimitMb(megabytes = 1, deviceMemoryMb = 2048))
        assertEquals(64, clampTrackLevelMemoryLimitMb(megabytes = 64, deviceMemoryMb = 2048))
        assertEquals(2048, clampTrackLevelMemoryLimitMb(megabytes = 2049, deviceMemoryMb = 2048))
        assertEquals(2048, clampTrackLevelMemoryLimitMb(megabytes = Int.MAX_VALUE, deviceMemoryMb = 2048))
    }

    /** Automatic resolves to its computed size, and a chosen size is clamped to the device. */
    @Test
    fun theEffectiveSizeIsAutomaticsSizeOrTheClampedChosenSize() {
        assertEquals(16, effectiveTrackLevelMemoryLimitMb(TrackLevelMemoryLimit.Automatic, deviceMemoryMb = 2048))
        assertEquals(
            64,
            effectiveTrackLevelMemoryLimitMb(TrackLevelMemoryLimit.Chosen(megabytes = 64), deviceMemoryMb = 2048),
        )
        assertEquals(
            2048,
            effectiveTrackLevelMemoryLimitMb(TrackLevelMemoryLimit.Chosen(megabytes = 4096), deviceMemoryMb = 2048),
        )
        assertEquals(
            1,
            effectiveTrackLevelMemoryLimitMb(TrackLevelMemoryLimit.Chosen(megabytes = 0), deviceMemoryMb = 2048),
        )
    }

    /** Minus goes to the next smaller power of two in MB, and one megabyte has no smaller size. */
    @Test
    fun theSmallerStepIsTheNextSmallerPowerOfTwo() {
        assertNull(nextSmallerPowerOfTwoMb(megabytes = 1))
        assertNull(nextSmallerPowerOfTwoMb(megabytes = 0))
        assertEquals(1, nextSmallerPowerOfTwoMb(megabytes = 2))
        assertEquals(2, nextSmallerPowerOfTwoMb(megabytes = 3))
        assertEquals(2, nextSmallerPowerOfTwoMb(megabytes = 4))
        assertEquals(4, nextSmallerPowerOfTwoMb(megabytes = 5))
        assertEquals(8, nextSmallerPowerOfTwoMb(megabytes = 16))
        assertEquals(32, nextSmallerPowerOfTwoMb(megabytes = 50))
        assertEquals(1024, nextSmallerPowerOfTwoMb(megabytes = 2048))
    }

    /** Plus goes to the next larger power of two in MB, clamped to the device's memory. */
    @Test
    fun theLargerStepIsTheNextLargerPowerOfTwoClampedToTheDevice() {
        assertNull(nextLargerPowerOfTwoMb(megabytes = 2048, deviceMemoryMb = 2048))
        assertNull(nextLargerPowerOfTwoMb(megabytes = 4096, deviceMemoryMb = 2048))
        assertEquals(2, nextLargerPowerOfTwoMb(megabytes = 1, deviceMemoryMb = 2048))
        assertEquals(4, nextLargerPowerOfTwoMb(megabytes = 2, deviceMemoryMb = 2048))
        assertEquals(4, nextLargerPowerOfTwoMb(megabytes = 3, deviceMemoryMb = 2048))
        assertEquals(32, nextLargerPowerOfTwoMb(megabytes = 16, deviceMemoryMb = 2048))
        assertEquals(2048, nextLargerPowerOfTwoMb(megabytes = 1024, deviceMemoryMb = 2048))
        assertEquals(2048, nextLargerPowerOfTwoMb(megabytes = 1500, deviceMemoryMb = 2048))
        assertEquals(6000, nextLargerPowerOfTwoMb(megabytes = 4096, deviceMemoryMb = 6000))
        assertEquals(50, nextLargerPowerOfTwoMb(megabytes = 33, deviceMemoryMb = 50))
        assertNull(nextLargerPowerOfTwoMb(megabytes = 1, deviceMemoryMb = 1))
    }

    /** A step press from Automatic chooses the next power of two from Automatic's shown size. */
    @Test
    fun steppingFromAutomaticChoosesTheNextPowerOfTwoFromItsShownSize() {
        assertEquals(
            TrackLevelMemoryLimit.Chosen(megabytes = 8),
            stepTrackLevelMemoryLimit(TrackLevelMemoryLimit.Automatic, larger = false, deviceMemoryMb = 2048),
        )
        assertEquals(
            TrackLevelMemoryLimit.Chosen(megabytes = 32),
            stepTrackLevelMemoryLimit(TrackLevelMemoryLimit.Automatic, larger = true, deviceMemoryMb = 2048),
        )
    }

    /** A step press stops at the ends of the range and steps from a mid-range chosen size. */
    @Test
    fun steppingStopsAtTheRangeEnds() {
        assertNull(
            stepTrackLevelMemoryLimit(TrackLevelMemoryLimit.Chosen(megabytes = 1), larger = false, deviceMemoryMb = 2048),
        )
        assertEquals(
            TrackLevelMemoryLimit.Chosen(megabytes = 2),
            stepTrackLevelMemoryLimit(TrackLevelMemoryLimit.Chosen(megabytes = 1), larger = true, deviceMemoryMb = 2048),
        )
        assertNull(
            stepTrackLevelMemoryLimit(
                TrackLevelMemoryLimit.Chosen(megabytes = 2048),
                larger = true,
                deviceMemoryMb = 2048,
            ),
        )
        assertEquals(
            TrackLevelMemoryLimit.Chosen(megabytes = 1024),
            stepTrackLevelMemoryLimit(
                TrackLevelMemoryLimit.Chosen(megabytes = 2048),
                larger = false,
                deviceMemoryMb = 2048,
            ),
        )
        assertEquals(
            TrackLevelMemoryLimit.Chosen(megabytes = 64),
            stepTrackLevelMemoryLimit(
                TrackLevelMemoryLimit.Chosen(megabytes = 50),
                larger = true,
                deviceMemoryMb = 2048,
            ),
        )
        assertEquals(
            TrackLevelMemoryLimit.Chosen(megabytes = 32),
            stepTrackLevelMemoryLimit(
                TrackLevelMemoryLimit.Chosen(megabytes = 50),
                larger = false,
                deviceMemoryMb = 2048,
            ),
        )
    }

    /** Only ASCII digits and the empty text are accepted by the typed field's digit rule. */
    @Test
    fun theDigitRuleAcceptsOnlyAsciiDigitsAndEmptyText() {
        assertTrue(isTrackLevelMemoryDigits(""))
        assertTrue(isTrackLevelMemoryDigits("0"))
        assertTrue(isTrackLevelMemoryDigits("0064"))
        assertTrue(isTrackLevelMemoryDigits("2048"))
        assertFalse(isTrackLevelMemoryDigits("1a"))
        assertFalse(isTrackLevelMemoryDigits("-1"))
        assertFalse(isTrackLevelMemoryDigits(" 1"))
        assertFalse(isTrackLevelMemoryDigits("1.5"))
        assertFalse(isTrackLevelMemoryDigits("١٢"))
    }

    /** A typed number is clamped into range, an empty or non-digit text keeps the old value, and huge text clamps. */
    @Test
    fun parsingClampsAndKeepsTheOldValueForEmptyOrNonDigitText() {
        assertEquals(16, parseTypedTrackLevelMemoryMb(text = "", oldValueMb = 16, deviceMemoryMb = 2048))
        assertEquals(16, parseTypedTrackLevelMemoryMb(text = "1a", oldValueMb = 16, deviceMemoryMb = 2048))
        assertEquals(16, parseTypedTrackLevelMemoryMb(text = "-4", oldValueMb = 16, deviceMemoryMb = 2048))
        assertEquals(1, parseTypedTrackLevelMemoryMb(text = "0", oldValueMb = 16, deviceMemoryMb = 2048))
        assertEquals(1, parseTypedTrackLevelMemoryMb(text = "1", oldValueMb = 16, deviceMemoryMb = 2048))
        assertEquals(64, parseTypedTrackLevelMemoryMb(text = "0064", oldValueMb = 16, deviceMemoryMb = 2048))
        assertEquals(2048, parseTypedTrackLevelMemoryMb(text = "4096", oldValueMb = 16, deviceMemoryMb = 2048))
        assertEquals(
            2048,
            parseTypedTrackLevelMemoryMb(text = "9".repeat(80), oldValueMb = 16, deviceMemoryMb = 2048),
        )
        assertEquals(5, parseTypedTrackLevelMemoryMb(text = "5", oldValueMb = 4096, deviceMemoryMb = 2048))
        assertEquals(2048, parseTypedTrackLevelMemoryMb(text = "", oldValueMb = 4096, deviceMemoryMb = 2048))
    }

    /** Automatic's line names its computed size on this device, and a chosen size says up to its number. */
    @Test
    fun theSupportingLineNamesAutomaticOrTheChosenSize() {
        assertEquals(
            "Automatic, up to 16 MB on this device",
            trackLevelMemorySupportingLine(TrackLevelMemoryLimit.Automatic, deviceMemoryMb = 2048),
        )
        assertEquals(
            "Automatic, up to 100 MB on this device",
            trackLevelMemorySupportingLine(TrackLevelMemoryLimit.Automatic, deviceMemoryMb = 16384),
        )
        assertEquals(
            "Up to 64 MB",
            trackLevelMemorySupportingLine(TrackLevelMemoryLimit.Chosen(megabytes = 64), deviceMemoryMb = 2048),
        )
        assertEquals(
            "Up to 2048 MB",
            trackLevelMemorySupportingLine(TrackLevelMemoryLimit.Chosen(megabytes = 4096), deviceMemoryMb = 2048),
        )
    }

    /** A button names its action and the size it leads to, and names the boundary when it is disabled there. */
    @Test
    fun aStepButtonNamesItsActionAndTargetOrTheRangeEnd() {
        assertEquals(
            "Smaller, 32 MB",
            trackLevelMemoryStepDescription(larger = false, targetMb = 32, deviceMemoryMb = 2048),
        )
        assertEquals(
            "Larger, 32 MB",
            trackLevelMemoryStepDescription(larger = true, targetMb = 32, deviceMemoryMb = 2048),
        )
        assertEquals(
            "Smaller, at the smallest size of 1 MB",
            trackLevelMemoryStepDescription(larger = false, targetMb = null, deviceMemoryMb = 2048),
        )
        assertEquals(
            "Larger, at the largest size of 2048 MB",
            trackLevelMemoryStepDescription(larger = true, targetMb = null, deviceMemoryMb = 2048),
        )
    }

    /** The reset line says Automatic already holds, or names the automatic size a reset restores. */
    @Test
    fun theResetLineNamesAutomaticOrWhatResetRestores() {
        assertEquals(
            "Automatic is already in use",
            trackLevelMemoryResetLine(TrackLevelMemoryLimit.Automatic, deviceMemoryMb = 2048),
        )
        assertEquals(
            "Use the automatic limit, up to 16 MB on this device",
            trackLevelMemoryResetLine(TrackLevelMemoryLimit.Chosen(megabytes = 64), deviceMemoryMb = 2048),
        )
        assertEquals(
            "Use the automatic limit, up to 100 MB on this device",
            trackLevelMemoryResetLine(TrackLevelMemoryLimit.Chosen(megabytes = 64), deviceMemoryMb = 16384),
        )
    }

    /** The announced step follows the power-of-two targets, falling back to the smaller one at the top. */
    @Test
    fun theAnnouncedStepFollowsThePowerOfTwoTargets() {
        assertEquals(16, trackLevelMemoryStepMb(TrackLevelMemoryLimit.Automatic, deviceMemoryMb = 2048))
        assertEquals(16, trackLevelMemoryStepMb(TrackLevelMemoryLimit.Chosen(megabytes = 16), deviceMemoryMb = 2048))
        assertEquals(32, trackLevelMemoryStepMb(TrackLevelMemoryLimit.Chosen(megabytes = 32), deviceMemoryMb = 2048))
        assertEquals(1024, trackLevelMemoryStepMb(TrackLevelMemoryLimit.Chosen(megabytes = 2048), deviceMemoryMb = 2048))
        assertEquals(1, trackLevelMemoryStepMb(TrackLevelMemoryLimit.Chosen(megabytes = 1), deviceMemoryMb = 2048))
    }
}

// Host-JVM cases of a track's starting gain and of where a late gain belongs.
// Every URI and gain here is invented.

// What:     `package dev.monochromatic.musicplayer.core` places this test beside the rules it checks.
// Why:      The rules and `CEILING` are `internal` in the same package and need no Android runtime.
//
// In TS you'd write (pseudocode):
// ```ts
// // File path supplies the test module namespace.
// ```
package dev.monochromatic.musicplayer.core

// What:     `import org.junit.Assert.assertEquals` brings in JUnit's equality assertion.
// Why:      Each case compares a decided gain or delivery against its expected value.
//
// In TS you'd write (pseudocode):
// ```ts
// import { expect } from "test";
// ```
import org.junit.Assert.assertEquals

// What:     `import org.junit.Assert.assertTrue` brings in JUnit's boolean assertion.
// Why:      The no-gain cases assert the ceiling is below full level.
//
// In TS you'd write (pseudocode):
// ```ts
// import { expect } from "test";
// ```
import org.junit.Assert.assertTrue

// What:     `import org.junit.Test` marks a method as a JUnit case.
// Why:      Gradle runs only annotated methods.
//
// In TS you'd write (pseudocode):
// ```ts
// import { test } from "test";
// ```
import org.junit.Test

/** A saved table gain the invented test track has. */
private const val TABLE_GAIN: Float = 0.625f

/** A gain an invented lookup resolves while the file opens. */
private const val OPENING_GAIN: Float = 0.75f

/** A gain an invented lookup resolves later for a track. */
private const val LATE_GAIN: Float = 0.5f

/** Generation number of an invented first load. */
private const val FIRST_GENERATION: Int = 1

/** Generation number of an invented second load. */
private const val SECOND_GENERATION: Int = 2

/** Generation number meaning no track is loaded yet. */
private const val NO_LOADED_GENERATION: Int = 0

/** Cases of the starting gain and the ownership of a late gain. */
class StartingGainTest {
    /** A gain saved in the shared table is the starting gain. */
    @Test
    fun aGainInTheTableIsTheStartingGain() {
        /** Starting gain chosen from the table and no opening answer. */
        val gain: Float = startingGain(tableGain = TABLE_GAIN, gainFoundWhileOpening = null)
        assertEquals(TABLE_GAIN, gain, 0.0f)
        assertTrue("a table hit asks nothing more", !gainLookupNeeded(tableGain = TABLE_GAIN))
    }

    /** A miss that finds its saved gain in the cache while the file opens starts at that gain. */
    @Test
    fun aMissThatFindsTheSavedGainInTheCacheWhileTheFileOpensStartsAtThatGain() {
        // What:     A table miss starts the lookup while the file opens; the cache answer belongs to that opening.
        // Why:      The saved gain is used before the native load when the cache answers in time.
        assertTrue("a table miss asks the cache", gainLookupNeeded(tableGain = null))
        /** Action chosen for the cache's answer while the file opens. */
        val delivery: GainDelivery = gainDelivery(
            generation = FIRST_GENERATION,
            pendingGeneration = FIRST_GENERATION,
            loadedGeneration = NO_LOADED_GENERATION,
            gain = OPENING_GAIN,
        )
        assertEquals(GainDelivery.ForOpening(OPENING_GAIN), delivery)
        /** Gain stored on the opening load when the cache answer arrived. */
        val stored: Float = (delivery as GainDelivery.ForOpening).gain
        assertEquals(OPENING_GAIN, startingGain(tableGain = null, gainFoundWhileOpening = stored), 0.0f)
        assertEquals(
            "cache-while-opening",
            startingGainSourceLabel(tableGain = null, gainFoundWhileOpening = stored),
        )
    }

    /** The start log's source label names the table, the opening cache answer, or none. */
    @Test
    fun theStartSourceLabelNamesTheTableTheOpeningCacheAnswerOrNone() {
        // What:     `assertEquals` compares each branch of the pure label rule with its expected log word.
        // Why:      The emulator check reads the source label from the start line.
        assertEquals("table", startingGainSourceLabel(tableGain = TABLE_GAIN, gainFoundWhileOpening = OPENING_GAIN))
        assertEquals("cache-while-opening", startingGainSourceLabel(tableGain = null, gainFoundWhileOpening = OPENING_GAIN))
        assertEquals("none", startingGainSourceLabel(tableGain = null, gainFoundWhileOpening = null))
    }

    /** A gain resolved while the file opens is stored for that opening load and becomes its starting gain. */
    @Test
    fun aGainThatArrivesWhileTheFileOpensIsUsedAtTheStart() {
        /** Action chosen for an answer for the opening load. */
        val delivery: GainDelivery = gainDelivery(
            generation = FIRST_GENERATION,
            pendingGeneration = FIRST_GENERATION,
            loadedGeneration = NO_LOADED_GENERATION,
            gain = OPENING_GAIN,
        )
        assertEquals(GainDelivery.ForOpening(OPENING_GAIN), delivery)
        /** Gain the opening load starts at once its opening answer is known. */
        val stored: Float = (delivery as GainDelivery.ForOpening).gain
        assertEquals(OPENING_GAIN, startingGain(tableGain = null, gainFoundWhileOpening = stored), 0.0f)
    }

    /** With no table gain and no answer yet, the track starts at the ceiling and never at full level. */
    @Test
    fun noGainStartsAtTheCeiling() {
        /** Starting gain with no saved and no opening answer. */
        val gain: Float = startingGain(tableGain = null, gainFoundWhileOpening = null)
        assertEquals(CEILING, gain, 0.0f)
        assertTrue("the ceiling stays below full level", gain < 1.0f)
        assertTrue("a table miss asks the cache", gainLookupNeeded(tableGain = null))
    }

    /** A lookup that could not run changes no track, so the track stays at its ceiling start. */
    @Test
    fun aFailedLookupChangesNothing() {
        /** Action chosen for a null answer while the file opens. */
        val opening: GainDelivery = gainDelivery(
            generation = FIRST_GENERATION,
            pendingGeneration = FIRST_GENERATION,
            loadedGeneration = NO_LOADED_GENERATION,
            gain = null,
        )
        assertEquals(GainDelivery.Ignore, opening)
        /** Action chosen for a null answer after the track loaded. */
        val loaded: GainDelivery = gainDelivery(
            generation = FIRST_GENERATION,
            pendingGeneration = null,
            loadedGeneration = FIRST_GENERATION,
            gain = null,
        )
        assertEquals(GainDelivery.Ignore, loaded)
    }

    /** A failed open leaves the old track loaded with its own gain, including a gain that arrived meanwhile. */
    @Test
    fun aFailedOpenKeepsTheOldTracksGainIncludingOneThatArrivedMeanwhile() {
        /** Action for the old track's gain arriving while the new file is opening. */
        val meanwhile: GainDelivery = gainDelivery(
            generation = FIRST_GENERATION,
            pendingGeneration = SECOND_GENERATION,
            loadedGeneration = FIRST_GENERATION,
            gain = LATE_GAIN,
        )
        assertEquals(GainDelivery.ForLoadedTrack(LATE_GAIN), meanwhile)
        /** Action for another gain of the old track after the new open failed and its pending load is gone. */
        val afterFailure: GainDelivery = gainDelivery(
            generation = FIRST_GENERATION,
            pendingGeneration = null,
            loadedGeneration = FIRST_GENERATION,
            gain = TABLE_GAIN,
        )
        assertEquals(GainDelivery.ForLoadedTrack(TABLE_GAIN), afterFailure)
        /** Action for the failed load's own gain after the failure. */
        val failedTrack: GainDelivery = gainDelivery(
            generation = SECOND_GENERATION,
            pendingGeneration = null,
            loadedGeneration = FIRST_GENERATION,
            gain = OPENING_GAIN,
        )
        assertEquals(GainDelivery.Ignore, failedTrack)
    }

    /** A second tap while the first file is still opening drops the first tap's gain and keeps the second's. */
    @Test
    fun aSecondTapWhileTheFirstFileOpensKeepsOnlyTheLastGains() {
        /** Action for the replaced first load's gain while the second file opens. */
        val firstTap: GainDelivery = gainDelivery(
            generation = FIRST_GENERATION,
            pendingGeneration = SECOND_GENERATION,
            loadedGeneration = NO_LOADED_GENERATION,
            gain = LATE_GAIN,
        )
        assertEquals(GainDelivery.Ignore, firstTap)
        /** Action for the second load's gain while its file is still opening. */
        val secondTap: GainDelivery = gainDelivery(
            generation = SECOND_GENERATION,
            pendingGeneration = SECOND_GENERATION,
            loadedGeneration = NO_LOADED_GENERATION,
            gain = OPENING_GAIN,
        )
        assertEquals(GainDelivery.ForOpening(OPENING_GAIN), secondTap)
    }
}

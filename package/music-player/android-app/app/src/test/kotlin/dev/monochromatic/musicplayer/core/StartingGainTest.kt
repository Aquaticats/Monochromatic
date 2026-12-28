// Host-JVM cases of a track's starting gain and of where a late gain belongs.
// Every URI and gain here is invented.

// What:     `package dev.monochromatic.musicplayer.core` places this test beside the rules it checks.
// Why:      The rules and the gain constants are `internal` in the same package and need no Android runtime.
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
// Why:      The no-gain cases assert the unknown-level start gain is below full level.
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

/** A gain invented as sealed with the saved track's address in the session. */
private const val SAVED_GAIN: Float = 0.5f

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

    /** With no table gain and no answer yet, the track starts at the unknown-level gain and never at full level. */
    @Test
    fun noGainStartsAtTheUnknownLevelStartGain() {
        /** Starting gain with no saved and no opening answer. */
        val gain: Float = startingGain(tableGain = null, gainFoundWhileOpening = null)
        assertEquals(UNMEASURED_START_GAIN, gain, 0.0f)
        assertTrue("the unknown level stays below full level", gain < 1.0f)
        assertTrue("a table miss asks the cache", gainLookupNeeded(tableGain = null))
    }

    /** A lookup that could not run changes no track, so the track stays at its unknown-level start. */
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

    /** The table is read once more before the native load when the load's first read found nothing. */
    @Test
    fun theTableIsReadAgainWhenTheLoadFoundNothingAndFilledBeforeTheNativeLoad() {
        /** Number of fresh table reads the resolution made. */
        var tableReads: Int = 0
        /** Resolution whose load-time table read missed and whose fresh read found the filled table. */
        val resolved: StartGainResolution = resolveStartGain(
            tableGainAtLoad = null,
            readTableGain = {
                tableReads += 1
                TABLE_GAIN
            },
            savedGain = null,
            gainFoundWhileOpening = null,
        )
        assertEquals("the table is read once more", 1, tableReads)
        assertEquals(TABLE_GAIN, resolved.gain, 0.0f)
        assertEquals("table", resolved.source)
        assertEquals(TABLE_GAIN, resolved.knownGain ?: 0.0f, 0.0f)
        assertEquals(null, resolved.lateGain)
    }

    /** A table hit at load reads the table no second time and asks the cache nothing further. */
    @Test
    fun aTableHitAtLoadReadsTheTableNoSecondTime() {
        /** Number of fresh table reads the resolution made. */
        var tableReads: Int = 0
        /** Resolution whose load-time table read already found the gain. */
        val resolved: StartGainResolution = resolveStartGain(
            tableGainAtLoad = TABLE_GAIN,
            readTableGain = {
                tableReads += 1
                OPENING_GAIN
            },
            savedGain = SAVED_GAIN,
            gainFoundWhileOpening = OPENING_GAIN,
        )
        assertEquals("a table hit asks nothing further", 0, tableReads)
        assertEquals(TABLE_GAIN, resolved.gain, 0.0f)
        assertEquals("table", resolved.source)
        assertTrue("a table hit asks the cache nothing further", !gainLookupNeeded(tableGain = TABLE_GAIN))
    }

    /** The sources rank table, then saved session, then opening answer, then the unknown-level start. */
    @Test
    fun theSourcesRankTableThenSavedSessionThenOpeningThenNone() {
        assertEquals("table", startingGainSourceLabel(TABLE_GAIN, SAVED_GAIN, OPENING_GAIN))
        assertEquals(TABLE_GAIN, startingGain(TABLE_GAIN, SAVED_GAIN, OPENING_GAIN), 0.0f)
        assertEquals("saved-session", startingGainSourceLabel(null, SAVED_GAIN, OPENING_GAIN))
        assertEquals(SAVED_GAIN, startingGain(null, SAVED_GAIN, OPENING_GAIN), 0.0f)
        assertEquals("cache-while-opening", startingGainSourceLabel(null, null, OPENING_GAIN))
        assertEquals(OPENING_GAIN, startingGain(null, null, OPENING_GAIN), 0.0f)
        assertEquals("none", startingGainSourceLabel(null, null, null))
        assertEquals(UNMEASURED_START_GAIN, startingGain(null, null, null), 0.0f)
    }

    /** A start from the saved session still asks the cache, and a table miss reads the table once more. */
    @Test
    fun aSavedSessionStartStillAsksTheCache() {
        assertTrue("a saved gain without a table entry asks the cache", gainLookupNeeded(tableGain = null))
        /** Number of fresh table reads the resolution made. */
        var tableReads: Int = 0
        /** Resolution of a saved-session start whose cache attempt found no table entry. */
        val resolved: StartGainResolution = resolveStartGain(
            tableGainAtLoad = null,
            readTableGain = {
                tableReads += 1
                null
            },
            savedGain = SAVED_GAIN,
            gainFoundWhileOpening = null,
        )
        assertEquals(1, tableReads)
        assertEquals(SAVED_GAIN, resolved.gain, 0.0f)
        assertEquals("saved-session", resolved.source)
    }

    /** A track that plays at the unknown-level start because it is unmeasured is known to have no gain. */
    @Test
    fun anUnmeasuredTrackIsKnownToHaveNoGain() {
        assertEquals(null, knownStartingGain(tableGain = null, savedGain = null, gainFoundWhileOpening = null))
        assertEquals(UNMEASURED_START_GAIN, startingGain(tableGain = null, savedGain = null, gainFoundWhileOpening = null), 0.0f)
        assertEquals("none", startingGainSourceLabel(tableGain = null, savedGain = null, gainFoundWhileOpening = null))
        /** Resolution of a load with no gain from any source. */
        val resolved: StartGainResolution = resolveStartGain(
            tableGainAtLoad = null,
            readTableGain = { null },
            savedGain = null,
            gainFoundWhileOpening = null,
        )
        assertEquals(null, resolved.knownGain)
    }

    /** A replaced file's new gain differs from the saved gain and arrives as a late gain after the saved start. */
    @Test
    fun aReplacedFilesNewGainIsALateGainAfterASavedSessionStart() {
        /** Resolution whose saved gain differs from the cache's answer during the open. */
        val resolved: StartGainResolution = resolveStartGain(
            tableGainAtLoad = null,
            readTableGain = { null },
            savedGain = SAVED_GAIN,
            gainFoundWhileOpening = OPENING_GAIN,
        )
        assertEquals("the start keeps the saved gain", SAVED_GAIN, resolved.gain, 0.0f)
        assertEquals("saved-session", resolved.source)
        assertEquals(SAVED_GAIN, resolved.knownGain ?: 0.0f, 0.0f)
        assertEquals("the differing answer is the late gain", OPENING_GAIN, resolved.lateGain ?: 0.0f, 0.0f)
        /** Resolution whose cache answer agrees with the saved gain. */
        val unchanged: StartGainResolution = resolveStartGain(
            tableGainAtLoad = null,
            readTableGain = { null },
            savedGain = SAVED_GAIN,
            gainFoundWhileOpening = SAVED_GAIN,
        )
        assertEquals("an agreeing answer is no late gain", null, unchanged.lateGain)
        assertEquals(
            GainDelivery.ForLoadedTrack(OPENING_GAIN),
            gainDelivery(
                generation = FIRST_GENERATION,
                pendingGeneration = null,
                loadedGeneration = FIRST_GENERATION,
                gain = OPENING_GAIN,
            ),
        )
    }
}

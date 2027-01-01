// Cases of `resumptionFor` and `resumesLoadedTrack`: what a Play request that reached a session holding nothing
// resumes, and when Play resumes the track the engine already holds (D86 keeps resume always on, with no setting).

// What:     `package ...core` places the test beside `PlaybackResumption.kt`, which declares both functions.
// Why:      The test reaches them and `Session` with no imports, and needs no Android runtime.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer.core

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

// What:     `class PlaybackResumptionTest` groups the cases of the resumption decision.
// Why:      The decision is read by the media session callback and the log line beside it, so every branch is pinned
//           here once rather than through the Android layer.
//
// In TS you'd write (pseudocode):
// ```ts
// describe("resumptionFor", () => { /* cases */ });
// ```
/** Verifies which saved track a Play request resumes, and that a decision never invents one. */
class PlaybackResumptionTest {
    /** The invented content URI of a saved track, which no case opens. */
    private val savedUri: String = "content://invented/beta/3"

    /** A saved session holding [savedUri] at [positionSecs] seconds. */
    private fun saved(positionSecs: Double = 12.5): Session =
        playSession(selected = savedUri, positionSecs = positionSecs)

    /** A library that holds the saved track and one other. */
    private val libraryWithSaved: List<String> = listOf("content://invented/alpha/1", savedUri)

    /** A library that finished scanning and does not hold the saved track. */
    private val libraryWithoutSaved: List<String> = listOf("content://invented/alpha/1")

    /** A saved track the library lists resumes at the saved second. */
    @Test
    fun aSavedTrackInTheLibraryResumesAtItsSavedPosition() {
        assertEquals(Resumption.Resume(savedUri, 12.5), resumptionFor(saved(), libraryWithSaved))
    }

    /** The scan has not delivered a list yet, so the saved track is tried rather than called gone. */
    @Test
    fun aLibraryThatHasNotArrivedStillResumesTheSavedTrack() {
        assertEquals(Resumption.Resume(savedUri, 12.5), resumptionFor(saved(), libraryUris = null))
    }

    /** A finished scan that does not list the saved track means its file is gone. */
    @Test
    fun aSavedTrackTheLibraryNoLongerListsIsNotResumed() {
        assertEquals(Resumption.SavedTrackGone(savedUri), resumptionFor(saved(), libraryWithoutSaved))
    }

    /** An empty library is a finished scan too, so the saved track is gone rather than unknown. */
    @Test
    fun anEmptyLibraryDoesNotResumeTheSavedTrack() {
        assertEquals(Resumption.SavedTrackGone(savedUri), resumptionFor(saved(), listOf()))
    }

    /** A session that names no track resumes nothing, whatever the library holds. */
    @Test
    fun aSessionWithoutASelectedTrackResumesNothing() {
        assertEquals(
            Resumption.NothingSaved,
            resumptionFor(playSession(selected = null), libraryWithSaved),
        )
    }

    /** A saved position of zero starts the track from its beginning, which is what the engine sees as no seek. */
    @Test
    fun aSavedPositionOfZeroStartsTheTrackAtTheBeginning() {
        assertEquals(Resumption.Resume(savedUri, 0.0), resumptionFor(saved(positionSecs = 0.0), libraryWithSaved))
    }

    /** A negative position is not a time any track has, so the saved track starts from the beginning. */
    @Test
    fun aNegativeSavedPositionStartsTheTrackAtTheBeginning() {
        assertEquals(Resumption.Resume(savedUri, 0.0), resumptionFor(saved(positionSecs = -4.0), libraryWithSaved))
    }

    /** A not-a-number position, which a damaged preference file can hold, starts the track from the beginning. */
    @Test
    fun anUnreadableSavedPositionStartsTheTrackAtTheBeginning() {
        assertEquals(
            Resumption.Resume(savedUri, 0.0),
            resumptionFor(saved(positionSecs = Double.NaN), libraryWithSaved),
        )
    }

    /** A stopped engine has nothing to resume, so Play loads a track. */
    @Test
    fun nothingLoadedIsNotResumed() {
        assertFalse(resumesLoadedTrack(loadedUri = null, currentUri = null))
    }

    /** A track loaded before the scan delivered one is resumed by Play, which is the resume request's own state. */
    @Test
    fun aTrackLoadedWithoutACurrentTrackIsResumed() {
        assertTrue(resumesLoadedTrack(loadedUri = savedUri, currentUri = null))
    }

    /** The current track is the loaded one, so Play resumes it rather than loading it again. */
    @Test
    fun theLoadedCurrentTrackIsResumed() {
        assertTrue(resumesLoadedTrack(loadedUri = savedUri, currentUri = savedUri))
    }

    /** A loaded track that is no longer the current one is not resumed; Play loads the current track. */
    @Test
    fun aLoadedTrackThatIsNoLongerCurrentIsNotResumed() {
        assertFalse(resumesLoadedTrack(loadedUri = savedUri, currentUri = "content://invented/alpha/1"))
    }
}

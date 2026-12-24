package dev.monochromatic.musicplayer

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

/** The last word on playing or pausing reaches the load still opening as well as the engine. */
class TransportWishTest {
    private var opening: PendingLoad? = null
    private var enginePlaying: Boolean = false
    private val wish = TransportWish(
        opening = { opening },
        engineWishesToPlay = { enginePlaying },
        enginePlay = { enginePlaying = true },
        enginePause = { enginePlaying = false },
    )

    private fun openingLoad(): PendingLoad {
        val load = PendingLoad(generation = 1, uri = "a", play = true)
        opening = load
        return load
    }

    @Test
    fun pulledHeadphonesPauseALoadStillOpening() {
        val load: PendingLoad = openingLoad()
        wish.pauseForGood()
        assertFalse(load.play)
        wish.resumeAfterInterruption()
        assertFalse(load.play)
    }

    @Test
    fun aCallThatEndsBeforeTheFileArrivesLeavesTheLoadPlaying() {
        val load: PendingLoad = openingLoad()
        wish.pauseForAWhile()
        assertFalse(load.play)
        wish.resumeAfterInterruption()
        assertTrue(load.play)
    }

    @Test
    fun aCallDuringALoadBehindThePlayingTrackGivesBothBack() {
        enginePlaying = true
        val load = PendingLoad(generation = 1, uri = "a", play = false, keepsCurrent = true)
        opening = load
        wish.pauseForAWhile()
        assertFalse(enginePlaying)
        wish.resumeAfterInterruption()
        assertTrue("the track that was heard goes on", enginePlaying)
    }

    private fun openingBehind(play: Boolean): PendingLoad {
        val load = PendingLoad(generation = 1, uri = "b", play = play, keepsCurrent = true)
        opening = load
        return load
    }

    @Test
    fun aCallDoesNotStartATrackChosenToStayPaused() {
        enginePlaying = true
        val load: PendingLoad = openingBehind(play = false)
        wish.pauseForAWhile()
        wish.resumeAfterInterruption()
        assertFalse(load.play)
        assertTrue(enginePlaying)
    }

    @Test
    fun aTrackChosenPausedThatArrivesDuringACallStaysPaused() {
        enginePlaying = true
        openingBehind(play = false)
        wish.pauseForAWhile()
        opening = null
        wish.openingTookOver()
        wish.resumeAfterInterruption()
        assertFalse(enginePlaying)
    }

    @Test
    fun aCallDoesNotStartAPausedTrackBecauseTheNextOneWasAskedToPlay() {
        val load: PendingLoad = openingBehind(play = true)
        wish.pauseForAWhile()
        wish.resumeAfterInterruption()
        assertFalse(enginePlaying)
        assertTrue(load.play)
    }

    @Test
    fun aTrackAskedToPlayThatArrivesDuringACallPlaysAfterIt() {
        openingBehind(play = true)
        wish.pauseForAWhile()
        wish.pauseForAWhile()
        opening = null
        wish.openingTookOver()
        wish.resumeAfterInterruption()
        assertTrue(enginePlaying)
    }

    /** A call falls into the skip past an unreadable file: its end still starts the replacement. */
    @Test
    fun aCallThatFallsIntoASkipPastAnUnreadableFileStillResumes() {
        openingLoad()
        wish.pauseForAWhile()
        opening = null
        wish.stopForFailedOpen()
        wish.carryToReplacement(keepsCurrent = false)
        // The replacement gets its file while the call lasts, is refused the focus and takes over paused.
        openingLoad()
        opening = null
        wish.openingTookOver()
        wish.resumeAfterInterruption()
        assertTrue(enginePlaying)
    }

    /** The same for a track that was heard when the read of it failed during the call. */
    @Test
    fun aReplacementOfTheHeardTrackInheritsItsWish() {
        enginePlaying = true
        wish.pauseForAWhile()
        wish.carryToReplacement(keepsCurrent = false)
        openingLoad()
        opening = null
        wish.openingTookOver()
        wish.resumeAfterInterruption()
        assertTrue(enginePlaying)
    }

    @Test
    fun aSecondInterruptionKeepsWhatTheFirstNoted() {
        enginePlaying = true
        wish.pauseForAWhile()
        wish.pauseForAWhile()
        wish.resumeAfterInterruption()
        assertEquals(true, enginePlaying)
    }

    @Test
    fun aPauseGivenDuringAnInterruptionIsNotUndoneByItsEnd() {
        enginePlaying = true
        wish.pauseForAWhile()
        wish.pauseForGood()
        wish.resumeAfterInterruption()
        assertFalse(enginePlaying)
    }

    @Test
    fun aPersonsNewRequestDropsTheInterruptedWish() {
        enginePlaying = true
        wish.pauseForAWhile()
        wish.personSpoke()
        wish.resumeAfterInterruption()
        assertFalse(enginePlaying)
    }

    @Test
    fun anInterruptionOfAPausedPlayerResumesNothing() {
        wish.pauseForAWhile()
        wish.resumeAfterInterruption()
        assertFalse(enginePlaying)
    }
}

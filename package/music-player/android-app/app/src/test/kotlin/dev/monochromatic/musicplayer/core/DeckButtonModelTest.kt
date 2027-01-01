//! The rules of the round button: the limit of a short window, the arc, the circle, and the shared spoken sentence.
package dev.monochromatic.musicplayer.core

// What:     JUnit's annotation and assertions.
// Why:      These rules are plain functions and need no Android.
//
// In TS you'd write (pseudocode):
// ```ts
// import { test, expect } from 'vitest';
// ```
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

// What:     `import dev.monochromatic.musicplayer.generated.DeckAsAButtonState` is the generated screen's state.
// Why:      The shared `.slint` file makes the spoken sentence, so the test reads it there and not an old helper.
//
// In TS you'd write (pseudocode):
// ```ts
// import { DeckAsAButtonState } from '../generated/DeckAsAButton';
// ```
import dev.monochromatic.musicplayer.generated.DeckAsAButtonState

// What:     `import dev.monochromatic.musicplayer.generated.E_DeckStatus` is the generated enum of the face's status.
// Why:      The generated state takes that enum, which the host fills from the app's own status.
//
// In TS you'd write (pseudocode):
// ```ts
// import { E_DeckStatus } from '../generated/DeckAsAButton';
// ```
import dev.monochromatic.musicplayer.generated.E_DeckStatus

/** Room for comparing 32-bit results. */
private const val TOLERANCE: Float = 0.01f

class DeckButtonModelTest {
    @Test
    fun aWindowIsShortUnderTwoRowsAndTallAgainOnlyWithSlack() {
        val row = 56
        val slack = 8
        val limit: Int = DeckButtonValues.ROWS_KEPT * row
        assertTrue(isShortWindow(listRoomPx = limit - 1, rowPx = row, slackPx = slack, wasShort = false))
        assertFalse(isShortWindow(listRoomPx = limit, rowPx = row, slackPx = slack, wasShort = false))
        // At the limit and just over it, a short window stays short, so the two cannot alternate.
        assertTrue(isShortWindow(listRoomPx = limit, rowPx = row, slackPx = slack, wasShort = true))
        assertTrue(isShortWindow(listRoomPx = limit + slack - 1, rowPx = row, slackPx = slack, wasShort = true))
        assertFalse(isShortWindow(listRoomPx = limit + slack, rowPx = row, slackPx = slack, wasShort = true))
    }

    @Test
    fun theArcRunsFromTheButtonToTheDeckSidewaysFirst() {
        val button = DeckPoint(300f, 400f)
        val deck = DeckPoint(180f, 260f)
        val start: DeckPoint = arcCentre(button, deck, 0f)
        val end: DeckPoint = arcCentre(button, deck, 1f)
        val half: DeckPoint = arcCentre(button, deck, 0.5f)
        assertEquals(button.x, start.x, TOLERANCE)
        assertEquals(button.y, start.y, TOLERANCE)
        assertEquals(deck.x, end.x, TOLERANCE)
        assertEquals(deck.y, end.y, TOLERANCE)
        val sideways: Float = (button.x - half.x) / (button.x - deck.x)
        val upwards: Float = (button.y - half.y) / (button.y - deck.y)
        assertTrue("sideways $sideways, upwards $upwards", sideways > upwards)
    }

    @Test
    fun theCircleGrowsFromTheButtonToTheDecksCorners() {
        assertEquals(40f, revealRadius(40f, 300f, 400f, 0f), TOLERANCE)
        assertEquals(250f, revealRadius(40f, 300f, 400f, 1f), TOLERANCE)
    }

    @Test
    fun theStatusTellsTheCaseThatSaysMost() {
        fun status(
            hasTracks: Boolean = true,
            outputMissing: Boolean = false,
            failed: Boolean = false,
            chosen: Boolean = true,
            playing: Boolean = false,
        ): DeckStatus = deckStatus(hasTracks, outputMissing, failed, chosen, playing)
        assertEquals(DeckStatus.PAUSED, status())
        assertEquals(DeckStatus.PLAYING, status(playing = true))
        assertEquals(DeckStatus.PLAYING, status(playing = true, failed = true))
        assertEquals(DeckStatus.CANNOT_BE_PLAYED, status(failed = true))
        assertEquals(DeckStatus.NOTHING_CHOSEN, status(chosen = false))
        assertEquals(DeckStatus.NO_SOUND_OUTPUT, status(outputMissing = true, playing = true))
        assertEquals(DeckStatus.NO_TRACKS, status(hasTracks = false, outputMissing = true, chosen = false))
    }

    @Test
    fun theSharedScreenSaysWhatPlaysWhetherItDoesTheModeAndWhatAPressDoes() {
        /** The generated screen's state, filled as the host fills it. */
        val screen = DeckAsAButtonState()
        screen.album.value = "Harbour"
        screen.track.value = "Night Tide"
        screen.status.value = E_DeckStatus.Playing
        screen.mode.value = 1
        assertEquals(
            "Playback controls. Playing: Harbour, Night Tide. Play in order.",
            screen.buttonStop.spokenName.value,
        )
        assertEquals("Opens the playback controls", screen.buttonStop.accessibleDescription.value)
    }

}

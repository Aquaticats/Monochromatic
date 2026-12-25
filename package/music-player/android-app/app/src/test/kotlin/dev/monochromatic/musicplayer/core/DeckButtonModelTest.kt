//! The rules of the round button: the limit of a short window, the arc, the circle, and what is said.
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
    fun theArcRunsFromTheButtonToTheCardSidewaysFirst() {
        val button = DeckPoint(300f, 400f)
        val card = DeckPoint(180f, 260f)
        val start: DeckPoint = arcCentre(button, card, 0f)
        val end: DeckPoint = arcCentre(button, card, 1f)
        val half: DeckPoint = arcCentre(button, card, 0.5f)
        assertEquals(button.x, start.x, TOLERANCE)
        assertEquals(button.y, start.y, TOLERANCE)
        assertEquals(card.x, end.x, TOLERANCE)
        assertEquals(card.y, end.y, TOLERANCE)
        val sideways: Float = (button.x - half.x) / (button.x - card.x)
        val upwards: Float = (button.y - half.y) / (button.y - card.y)
        assertTrue("sideways $sideways, upwards $upwards", sideways > upwards)
    }

    @Test
    fun theCircleGrowsFromTheButtonToTheCardsCorners() {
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
    fun theButtonSaysWhatPlaysWhetherItDoesTheModeAndWhatAPressDoes() {
        assertEquals(
            "Night Tide. Playing. Mode: In order. Opens the playback controls.",
            deckButtonDescription("Night Tide", DeckStatus.PLAYING, "In order"),
        )
        assertEquals(
            "No track. No tracks. Mode: Repeat. Opens the playback controls.",
            deckButtonDescription("", DeckStatus.NO_TRACKS, "Repeat"),
        )
    }
}

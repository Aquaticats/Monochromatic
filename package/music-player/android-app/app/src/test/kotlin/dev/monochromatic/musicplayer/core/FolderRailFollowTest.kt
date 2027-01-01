//! The letter rail's follow rule: the shortest rail offset showing each line of a table of drawn cell positions
package dev.monochromatic.musicplayer.core

import dev.monochromatic.musicplayer.rail.RailLetterPlace
import dev.monochromatic.musicplayer.rail.railOffsetShowingLetters
import org.junit.Assert.assertEquals
import org.junit.Test

/** One cell's drawn top and bottom in rail content pixels. */
private data class Span(val topPx: Int, val bottomPx: Int)

/** One table row of the rail follow rule. */
private data class RailFollowCase(
    /** Name of the case, shown if its answer differs. */
    val name: String,
    /** Drawn vertical edges of every rail cell in rail order. */
    val places: List<Span>,
    /** First letter whose heading or names are in view. */
    val firstInView: Int,
    /** Last letter whose heading or names are in view. */
    val lastInView: Int,
    /** Rail offset before the names moved. */
    val railOffsetPx: Int,
    /** Height of the rail's visible part. */
    val railHeightPx: Int,
    /** Offset the rule must return. */
    val expectedPx: Int,
)

/** Cells of 48 px each, the ordinary one-column rail with no hairline. */
private fun cells(count: Int): List<Span> = List(count) { at -> Span(topPx = at * 48, bottomPx = (at + 1) * 48) }

/**
 * The cases another platform copies into its own test of the same rule.
 *
 * Each row names its rail cell spans explicitly so the same numbers make the same cases in Rust.
 */
private val CASES: List<RailFollowCase> = listOf(
    RailFollowCase(
        name = "letters already whole stay still",
        places = cells(4),
        firstInView = 1,
        lastInView = 2,
        railOffsetPx = 0,
        railHeightPx = 144,
        expectedPx = 0,
    ),
    RailFollowCase(
        name = "letters below scroll down by the shortest distance",
        places = cells(4),
        firstInView = 2,
        lastInView = 3,
        railOffsetPx = 0,
        railHeightPx = 144,
        expectedPx = 48,
    ),
    RailFollowCase(
        name = "letters above scroll up by the shortest distance",
        places = cells(4),
        firstInView = 1,
        lastInView = 2,
        railOffsetPx = 144,
        railHeightPx = 144,
        expectedPx = 48,
    ),
    RailFollowCase(
        name = "an already whole letter with room above and below stays still",
        places = cells(5),
        firstInView = 2,
        lastInView = 2,
        railOffsetPx = 50,
        railHeightPx = 144,
        expectedPx = 50,
    ),
    RailFollowCase(
        name = "the last letter clamps to the rail's greatest offset",
        places = cells(4),
        firstInView = 3,
        lastInView = 3,
        railOffsetPx = 0,
        railHeightPx = 144,
        expectedPx = 48,
    ),
    RailFollowCase(
        name = "a range taller than the rail shows its upper letters",
        places = cells(4),
        firstInView = 1,
        lastInView = 3,
        railOffsetPx = 0,
        railHeightPx = 96,
        expectedPx = 48,
    ),
    RailFollowCase(
        name = "a range taller than the rail moves the first visible letter to the top",
        places = cells(4),
        firstInView = 2,
        lastInView = 3,
        railOffsetPx = 0,
        railHeightPx = 96,
        expectedPx = 96,
    ),
    RailFollowCase(
        name = "a section hairline is part of the cell places",
        places = listOf(
            Span(topPx = 0, bottomPx = 48),
            Span(topPx = 48, bottomPx = 96),
            Span(topPx = 97, bottomPx = 145),
            Span(topPx = 145, bottomPx = 193),
        ),
        firstInView = 2,
        lastInView = 3,
        railOffsetPx = 0,
        railHeightPx = 96,
        expectedPx = 97,
    ),
    RailFollowCase(
        name = "a tabletop strip moves the cells it shifts",
        places = listOf(
            Span(topPx = 0, bottomPx = 48),
            Span(topPx = 60, bottomPx = 108),
            Span(topPx = 108, bottomPx = 156),
        ),
        firstInView = 1,
        lastInView = 1,
        railOffsetPx = 0,
        railHeightPx = 96,
        expectedPx = 12,
    ),
    RailFollowCase(
        name = "no letter in view keeps the rail offset",
        places = cells(4),
        firstInView = 2,
        lastInView = 1,
        railOffsetPx = 50,
        railHeightPx = 144,
        expectedPx = 50,
    ),
    RailFollowCase(
        name = "an index past the rail keeps the rail offset",
        places = cells(4),
        firstInView = 4,
        lastInView = 4,
        railOffsetPx = 50,
        railHeightPx = 144,
        expectedPx = 50,
    ),
    RailFollowCase(
        name = "a rail taller than its cells stays at the top",
        places = listOf(Span(topPx = 0, bottomPx = 48), Span(topPx = 48, bottomPx = 96)),
        firstInView = 0,
        lastInView = 1,
        railOffsetPx = 0,
        railHeightPx = 200,
        expectedPx = 0,
    ),
    RailFollowCase(
        name = "a rail with no visible height keeps the rail offset",
        places = cells(4),
        firstInView = 2,
        lastInView = 3,
        railOffsetPx = 50,
        railHeightPx = 0,
        expectedPx = 50,
    ),
)

/** Checks the shared table of the rail follow rule. */
class FolderRailFollowTest {
    /** Every row of the shared table answers its expected rail offset. */
    @Test
    fun theSharedTableAnswersEachRailOffset() {
        for (case in CASES) {
            /** Offset the rule answers for this row of the table. */
            val answer: Int = railOffsetShowingLetters(
                firstInView = case.firstInView,
                lastInView = case.lastInView,
                places = case.places.map { span -> RailLetterPlace(topPx = span.topPx, bottomPx = span.bottomPx) },
                railOffsetPx = case.railOffsetPx,
                railHeightPx = case.railHeightPx,
            )
            assertEquals(case.name, case.expectedPx, answer)
        }
    }
}

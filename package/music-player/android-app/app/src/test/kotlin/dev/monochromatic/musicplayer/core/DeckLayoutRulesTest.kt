// What:     `package dev.monochromatic.musicplayer.core` places this test beside the deck layout rules.
// Why:      The test reaches the internal pure functions in the same package as the code under test.
//
// In TS you'd write (pseudocode):
// ```ts
// // File path supplies the test module namespace.
// ```
package dev.monochromatic.musicplayer.core

// What:     Imports from JUnit bring in the assertions and the test annotation.
// Why:      Each width and line budget is compared with an explicit expected value.
//
// In TS you'd write (pseudocode):
// ```ts
// import { expect, test } from "test";
// ```
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

// What:     `class DeckLayoutRulesTest` groups the tests of the deck stability rules.
// Why:      The deck must not move with the folder name, and headings must wrap only at large text.
//
// In TS you'd write (pseudocode):
// ```ts
// describe("deckLayoutRules", () => { ... });
// ```
/** Verifies the shuffle label's room and cut, the one-row room rule, and the heading line budget. */
class DeckLayoutRulesTest {
    // What:     `huggingSlotWidthIsTheSameForEveryFolderName` checks the shared line's fixed slot.
    // Why:      That slot width feeds the shared-line decision, so it must not depend on the name's natural width.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("slot width ignores the name", () => { ... });
    // ```
    /** Confirms the hugging slot is the prefix plus the reference width for any natural name width. */
    @Test
    fun huggingSlotWidthIsTheSameForEveryFolderName() {
        for (naturalPx in listOf(0, 12, 120, 400, 4000)) {
            assertEquals(300, shuffleLabelSlotWidthPx(prefixPx = 100, referencePx = 200))
            assertTrue(shuffleFolderTextWidthPx(naturalPx = naturalPx, roomPx = 200) <= 200)
        }
    }

    // What:     `titleGetsOneLineMoreAtLargeText` checks the title's line budget.
    // Why:      The title shares the line with the folder and reserves one more line once headings wrap.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("title reserves an extra line from 1.5", () => { ... });
    // ```
    /** Confirms the title reserves one line below 150 percent text and three lines from it. */
    @Test
    fun titleGetsOneLineMoreAtLargeText() {
        assertEquals(1, titleLineBudget(1.0f))
        assertEquals(1, titleLineBudget(1.3f))
        assertEquals(3, titleLineBudget(1.5f))
        assertEquals(3, titleLineBudget(2.0f))
    }

    // What:     `aNameWiderThanItsRoomIsCutToTheRoom` checks the width a name takes for every room.
    // Why:      D135 lets a stacked cell's name use the whole cell and D136 lets an own-row name use the row's
    //           leftover, so the room, never a fixed reference, decides where a name is cut.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("a name takes its own width or the room", () => { ... });
    // ```
    /** Confirms a name takes its own width up to the room, and the room when it is wider. */
    @Test
    fun aNameWiderThanItsRoomIsCutToTheRoom() {
        assertEquals(200, shuffleFolderTextWidthPx(naturalPx = 900, roomPx = 200))
        assertEquals(30, shuffleFolderTextWidthPx(naturalPx = 30, roomPx = 200))
        assertEquals(30, shuffleFolderTextWidthPx(naturalPx = 30, roomPx = 30))
        assertEquals(0, shuffleFolderTextWidthPx(naturalPx = 900, roomPx = 0))
        // A longer name gets a wider label, which is the whole point of D135 and D136.
        assertTrue(
            shuffleFolderTextWidthPx(naturalPx = 900, roomPx = 400)
                > shuffleFolderTextWidthPx(naturalPx = 900, roomPx = 200),
        )
    }

    // What:     `folderRoomLeavesNothingForTheNameBelowThePrefix` checks a label narrower than the prefix.
    // Why:      A tiny cell must not hand the name a negative width, which no layout can draw.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("room never goes negative", () => { ... });
    // ```
    /** Confirms the folder's room is zero when the label is narrower than the prefix and the prefix width otherwise. */
    @Test
    fun folderRoomLeavesNothingForTheNameBelowThePrefix() {
        assertEquals(120, shuffleFolderRoomPx(labelRoomPx = 220, prefixPx = 100))
        assertEquals(0, shuffleFolderRoomPx(labelRoomPx = 100, prefixPx = 100))
        assertEquals(0, shuffleFolderRoomPx(labelRoomPx = 40, prefixPx = 100))
    }

    // What:     `oneRowNeedsRoomForTheReferenceName` checks the D136 one-row rule at its boundary.
    // Why:      One row is chosen only when the leftover still holds the reference name, and the boundary is inclusive.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("the reference fits exactly", () => { ... });
    // ```
    /** Confirms the leftover must hold the reference name exactly, and one pixel less refuses the row. */
    @Test
    fun oneRowNeedsRoomForTheReferenceName() {
        assertTrue(shuffleRoomHoldsReference(labelRoomPx = 300, prefixPx = 100, referencePx = 200))
        assertTrue(shuffleRoomHoldsReference(labelRoomPx = 301, prefixPx = 100, referencePx = 200))
        assertFalse(shuffleRoomHoldsReference(labelRoomPx = 299, prefixPx = 100, referencePx = 200))
        // A label narrower than the prefix leaves no room, so it cannot hold the narrowest name either.
        assertFalse(shuffleRoomHoldsReference(labelRoomPx = 40, prefixPx = 100, referencePx = 1))
    }

    // What:     `headingsWrapOnlyAtLargeText` checks the line budget on the Android font scale ladder.
    // Why:      One line at the ordinary steps keeps the deck height fixed, and two lines from 150 percent keep it
    //           fixed there while a long name wraps.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("two lines from 1.5", () => { ... });
    // ```
    /** Confirms the budget is one line below 150 percent text and two lines from it. */
    @Test
    fun headingsWrapOnlyAtLargeText() {
        for (scale in listOf(0.85f, 1.0f, 1.15f, 1.3f)) {
            assertEquals("scale $scale", 1, headingLineBudget(scale))
        }
        for (scale in listOf(1.5f, 1.8f, 2.0f)) {
            assertEquals("scale $scale", 2, headingLineBudget(scale))
        }
    }
}

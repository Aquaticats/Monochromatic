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

    /** Both labels can wrap at every scale. Large text still uses the compact style. */
    @Test
    fun theTwoLineBudgetDoesNotDependOnCompactTypography() {
        assertEquals(2, HEADING_MAX_LINES)
        for (scale in listOf(0.85f, 1.0f, 1.15f, 1.3f)) {
            assertEquals("scale $scale", false, compactHeading(scale))
        }
        for (scale in listOf(1.5f, 1.8f, 2.0f)) {
            assertEquals("scale $scale", true, compactHeading(scale))
        }
    }

    /** The Sun study at 356 dpi has a 107 px minimum hit target, a 36 px inset and a 19 px gap. */
    @Test
    fun theTapTargetCanUseTheMarginWithoutPushingTheSlash() {
        val sun = headingTarget(36, 94, 0, 113, 107)
        assertEquals(6 until 113, sun)
        assertEquals(145 until 1044, headingTarget(145, 1044, 126, 1080, 107))
        assertEquals(126 until 233, headingTarget(145, 155, 126, 1080, 107))
        assertEquals(0 until 40, headingTarget(2, 10, 0, 40, 107))
        assertEquals(IntRange.EMPTY, headingTarget(0, 0, 0, 0, 107))
    }
}

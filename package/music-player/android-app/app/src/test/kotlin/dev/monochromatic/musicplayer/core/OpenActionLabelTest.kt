// What:     `package dev.monochromatic.musicplayer.core` places this test beside the rule it checks.
// Why:      The rule lives in this package, so the test reaches it without imports.
//
// In TS you'd write (pseudocode):
// ```ts
// // File path supplies the test module namespace.
// ```
package dev.monochromatic.musicplayer.core

// What:     `import org.junit.Assert` brings in the assertions and the test annotation.
// Why:      Every branch of the D139 rule is compared with an explicit expected value.
//
// In TS you'd write (pseudocode):
// ```ts
// import { expect, test } from "test";
// ```
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

// What:     `private const val TITLE_ROOM_WITH_LABEL_PX: Int` is the room a title has beside the labelled action.
// Why:      The cases differ only in the title's width and the room the icon-only action leaves, so the shared room is
//           named once.
//
// In TS you'd write (pseudocode):
// ```ts
// const TITLE_ROOM_WITH_LABEL_PX = 120;
// ```
/** Room in pixels the folder title has beside the Open action while that action shows its label. */
private const val TITLE_ROOM_WITH_LABEL_PX: Int = 120

// What:     `private const val TITLE_ROOM_WITHOUT_LABEL_PX: Int` is the room beside the icon-only action.
// Why:      D139 allows dropping the label only when that room is enough for the whole title.
//
// In TS you'd write (pseudocode):
// ```ts
// const TITLE_ROOM_WITHOUT_LABEL_PX = 156;
// ```
/** Room in pixels the folder title has beside the Open action once that action keeps only its icon. */
private const val TITLE_ROOM_WITHOUT_LABEL_PX: Int = 156

// What:     `class OpenActionLabelTest` groups the cases of the D139 rule.
// Why:      The rule decides between the labelled and the icon-only Open action, so every branch is checked here.
//
// In TS you'd write (pseudocode):
// ```ts
// describe("openActionHidesLabel", () => { ... });
// ```
/** Verifies when the Open action shows its icon alone, which D139 ties to the folder title fitting. */
class OpenActionLabelTest {
    // What:     `titleThatFitsKeepsTheLabel()` checks a title narrower than the labelled room.
    // Why:      Nothing is gained by dropping the label when the title already shows whole beside it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("a fitting title keeps the label", () => expect(openActionHidesLabel(80, 120, 156)).toBe(false));
    // ```
    /** A title that fits beside the labelled action leaves the label in place. */
    @Test
    fun titleThatFitsKeepsTheLabel() {
        assertFalse(
            openActionHidesLabel(
                triggerWidthPx = 80,
                triggerRoomWithLabelPx = TITLE_ROOM_WITH_LABEL_PX,
                triggerRoomWithoutLabelPx = TITLE_ROOM_WITHOUT_LABEL_PX,
            ),
        )
    }

    // What:     `titleThatOnlyFitsWithoutTheLabelDropsIt()` checks the case D139 asks for.
    // Why:      The title is cut beside the label and shows whole beside the icon alone, which is the one case that
    //           hides the label.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("a title that needs the room drops the label", () => expect(openActionHidesLabel(130, 120, 156)).toBe(true));
    // ```
    /** A title wider than the labelled room and no wider than the icon-only room hides the label. */
    @Test
    fun titleThatOnlyFitsWithoutTheLabelDropsIt() {
        assertTrue(
            openActionHidesLabel(
                triggerWidthPx = 130,
                triggerRoomWithLabelPx = TITLE_ROOM_WITH_LABEL_PX,
                triggerRoomWithoutLabelPx = TITLE_ROOM_WITHOUT_LABEL_PX,
            ),
        )
    }

    // What:     `titleTooWideForEitherRoomKeepsTheLabel()` checks the case the owner settled on 2026-12-02.
    // Why:      Hiding the label would leave the title cut and lose the word that names the action, so it stays.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("a title that fits nowhere keeps the label", () => expect(openActionHidesLabel(200, 120, 156)).toBe(false));
    // ```
    /** A title too wide for either room keeps the label, which was the owner's choice over hiding it always. */
    @Test
    fun titleTooWideForEitherRoomKeepsTheLabel() {
        assertFalse(
            openActionHidesLabel(
                triggerWidthPx = 200,
                triggerRoomWithLabelPx = TITLE_ROOM_WITH_LABEL_PX,
                triggerRoomWithoutLabelPx = TITLE_ROOM_WITHOUT_LABEL_PX,
            ),
        )
    }

    // What:     `bothRoomBoundariesAreInclusive()` checks the two edges of the comparison.
    // Why:      A title exactly as wide as its room is shown whole, so the room that it fills exactly must not count as
    //           a cut in either direction.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("boundaries", () => { expect(openActionHidesLabel(120, 120, 156)).toBe(false);
    //   expect(openActionHidesLabel(156, 120, 156)).toBe(true); });
    // ```
    /** A title filling the labelled room exactly is not cut, and one filling the icon-only room exactly is hidden. */
    @Test
    fun bothRoomBoundariesAreInclusive() {
        assertFalse(
            openActionHidesLabel(
                triggerWidthPx = TITLE_ROOM_WITH_LABEL_PX,
                triggerRoomWithLabelPx = TITLE_ROOM_WITH_LABEL_PX,
                triggerRoomWithoutLabelPx = TITLE_ROOM_WITHOUT_LABEL_PX,
            ),
        )
        assertTrue(
            openActionHidesLabel(
                triggerWidthPx = TITLE_ROOM_WITHOUT_LABEL_PX,
                triggerRoomWithLabelPx = TITLE_ROOM_WITH_LABEL_PX,
                triggerRoomWithoutLabelPx = TITLE_ROOM_WITHOUT_LABEL_PX,
            ),
        )
    }

    // What:     `labelThatWinsNoRoomNeverHides()` checks rooms that are equal.
    // Why:      An action whose label takes no room cannot make the title fit, so nothing justifies hiding the word.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("no gain, no hiding", () => expect(openActionHidesLabel(200, 120, 120)).toBe(false));
    // ```
    /** With equal rooms a cut title keeps the label, because hiding it would gain nothing. */
    @Test
    fun labelThatWinsNoRoomNeverHides() {
        assertFalse(
            openActionHidesLabel(
                triggerWidthPx = 200,
                triggerRoomWithLabelPx = TITLE_ROOM_WITH_LABEL_PX,
                triggerRoomWithoutLabelPx = TITLE_ROOM_WITH_LABEL_PX,
            ),
        )
    }
}

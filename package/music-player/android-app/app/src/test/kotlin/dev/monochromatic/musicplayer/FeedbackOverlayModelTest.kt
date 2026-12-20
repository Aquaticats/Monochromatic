// What:     `package dev.monochromatic.musicplayer` places this test beside the feedback overlay it verifies.
// Why:      The test reaches the module-internal pure helpers without exposing them publicly.
//
// In TS you'd write (pseudocode):
// ```ts
// // File path supplies the test module namespace.
// ```
package dev.monochromatic.musicplayer

// What:     Imports from `androidx.compose.material3` bring in the color scheme the overlay reads its roles from.
// Why:      The pill's colours are Material roles, so the test builds the same scheme the app hands to Compose.
//
// In TS you'd write (pseudocode):
// ```ts
// import { ColorScheme } from "material3";
// ```
import androidx.compose.material3.ColorScheme

// What:     Imports from `androidx.compose.ui.graphics` bring in the Color type the roles are held as.
// Why:      The three colours of a message are compared as whole values, not as channel numbers.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Color } from "compose/ui";
// ```
import androidx.compose.ui.graphics.Color

// What:     `import androidx.compose.ui.text.style.TextOverflow` brings in how text ends when it exceeds its width.
// Why:      The overlay's two-line kinds end in an ellipsis while keystore notices clip without one.
//
// In TS you'd write (pseudocode):
// ```ts
// import { TextOverflow } from "compose/ui/text";
// ```
import androidx.compose.ui.text.style.TextOverflow

// What:     Imports from `dev.monochromatic.musicplayer.core` bring in the feedback kind type.
// Why:      The dismiss label tests enumerate the kinds the overlay draws.
//
// In TS you'd write (pseudocode):
// ```ts
// import { FeedbackKind } from "core/FeedbackQueue";
// ```
import dev.monochromatic.musicplayer.core.FeedbackKind
import dev.monochromatic.musicplayer.core.FocusRingPlacement
import dev.monochromatic.musicplayer.core.Srgb8
import dev.monochromatic.musicplayer.core.ThemePalette
import dev.monochromatic.musicplayer.core.deriveRoles

// What:     Imports from JUnit bring in the assertions and the test annotation.
// Why:      Each helper outcome is compared with an explicit expected value.
//
// In TS you'd write (pseudocode):
// ```ts
// import { expect, test } from "test";
// ```
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertThrows
import org.junit.Assert.assertTrue
import org.junit.Test

// What:     `class FeedbackOverlayModelTest` groups the pure helper tests for the feedback overlay.
// Why:      The dismiss label and the two-line rule can be verified on the host JVM without a Compose runtime.
//
// In TS you'd write (pseudocode):
// ```ts
// describe("FeedbackOverlay helpers", () => { ... });
// ```
/** Verifies the pure helpers behind the feedback overlay without a Compose runtime. */
class FeedbackOverlayModelTest {
    // What:     `dismissDescriptionForError` checks the label of the error dismiss control.
    // Why:      Screen readers must name the message that the control closes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("error dismiss label", () => { ... });
    // ```
    /** Confirms the dismiss control for an error message is labeled as a message dismissal. */
    @Test
    fun dismissDescriptionForError() {
        assertEquals("Dismiss message", feedbackDismissDescription(FeedbackKind.ERROR))
    }

    // What:     `dismissDescriptionForUndo` checks the label of the Undo dismiss control.
    // Why:      The Undo dismiss label names the Undo message so it is not confused with the error control.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("undo dismiss label", () => { ... });
    // ```
    /** Confirms the dismiss control for an Undo message names the Undo message. */
    @Test
    fun dismissDescriptionForUndo() {
        assertEquals("Dismiss Undo message", feedbackDismissDescription(FeedbackKind.UNDO))
    }

    // What:     `oneLineIsWithinTextLimit` checks that a single measured line needs no log direction.
    // Why:      Short messages must keep their text rather than redirecting the user to logs.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("one line is within the limit", () => { ... });
    // ```
    /** Confirms a one-line message without overflow stays within the text limit. */
    @Test
    fun oneLineIsWithinTextLimit() {
        assertFalse(feedbackExceedsTextLimit(lineCount = 1, hasVisualOverflow = false))
    }

    // What:     `twoLinesAreWithinTextLimit` checks that exactly two lines is still allowed.
    // Why:      D83 says messages target two visible lines, so the limit is inclusive at two.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("two lines are within the limit", () => { ... });
    // ```
    /** Confirms a two-line message without overflow stays within the text limit. */
    @Test
    fun twoLinesAreWithinTextLimit() {
        assertFalse(feedbackExceedsTextLimit(lineCount = 2, hasVisualOverflow = false))
    }

    // What:     `threeLinesExceedTextLimit` checks that a third line triggers the log direction.
    // Why:      A message that needs a third line must be redirected to Android logs, not grown.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("three lines exceed the limit", () => { ... });
    // ```
    /** Confirms a three-line message exceeds the text limit. */
    @Test
    fun threeLinesExceedTextLimit() {
        assertTrue(feedbackExceedsTextLimit(lineCount = 3, hasVisualOverflow = false))
    }

    // What:     `overflowWithTwoLinesExceedsTextLimit` checks that clipped text counts as exceeding the limit.
    // Why:      A two-line layout that still clips its text hides detail, so it must not pass as fitting.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("overflow exceeds the limit", () => { ... });
    // ```
    /** Confirms a two-line message with visual overflow exceeds the text limit. */
    @Test
    fun overflowWithTwoLinesExceedsTextLimit() {
        assertTrue(feedbackExceedsTextLimit(lineCount = 2, hasVisualOverflow = true))
    }

    // What:     `zeroLinesRejected` checks that an unmeasured layout is refused.
    // Why:      A zero line count is not evidence that the text fits, so the rule must not answer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("zero lines throw", () => { ... });
    // ```
    /** Confirms a line count below one throws rather than reporting that the text fits. */
    @Test
    fun zeroLinesRejected() {
        assertThrows(IllegalArgumentException::class.java) {
            feedbackExceedsTextLimit(lineCount = 0, hasVisualOverflow = false)
        }
    }

    /** Keystore notices keep their whole text while every other kind keeps the two-line ellipsis. */
    @Test
    fun onlyKeystoreNoticesKeepTheirWholeText() {
        for (kind in FeedbackKind.entries) {
            /** Whether this kind is one of the two keystore notices. */
            val keystore: Boolean = kind == FeedbackKind.KEYSTORE_NOTICE || kind == FeedbackKind.KEYSTORE_LINE
            /** Line cap this kind must take. */
            val expectedLines: Int = if (keystore) Int.MAX_VALUE else FEEDBACK_TEXT_MAX_LINES
            /** Overflow behavior this kind must take. */
            val expectedOverflow: TextOverflow = if (keystore) TextOverflow.Clip else TextOverflow.Ellipsis
            assertEquals("$kind line cap", expectedLines, feedbackTextMaxLines(kind))
            assertEquals("$kind overflow", expectedOverflow, feedbackTextOverflow(kind))
        }
    }

    /** Roots the colour tests derive: the baseline, a vivid blue and a gray. */
    private val roots: List<Srgb8?> = listOf(
        null, Srgb8.fromRgbInt(0x6060C0), Srgb8.fromRgbInt(0x808080),
    )

    // What:     `theUndoAndNoticePillTakeTheInverseRoles` compares the pill's three colours with the scheme's inverse roles.
    // Why:      D8 as amended on 2026-12-04 says the pill takes the inverse surface, its text the inverse on-surface and
    //           its Undo action the inverse primary, in both appearances and under every accent.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("the pill takes the inverse roles", () => { ... });
    // ```
    /** Confirms the Undo and notice pill draws the theme's inverse surface, on-surface and primary. */
    @Test
    fun theUndoAndNoticePillTakeTheInverseRoles() {
        for (root in roots) {
            /** Roles derived from this root. */
            val palette: ThemePalette = deriveRoles(root)
            for (dark in listOf(true, false)) {
                /** Material scheme of this appearance, as the app builds it. */
                val scheme: ColorScheme = playerColorScheme(palette, dark)
                for (kind in listOf(FeedbackKind.UNDO, FeedbackKind.NOTICE)) {
                    /** Colours the overlay gives this kind. */
                    val colors: FeedbackColors = feedbackColors(kind, scheme)
                    assertEquals("$kind dark=$dark container for ${root?.toHex()}", scheme.inverseSurface, colors.container)
                    assertEquals("$kind dark=$dark content for ${root?.toHex()}", scheme.inverseOnSurface, colors.content)
                    assertEquals("$kind dark=$dark action for ${root?.toHex()}", scheme.inversePrimary, colors.action)
                }
            }
        }
    }

    // What:     `theErrorMessageKeepsItsErrorContainer` compares the error message's colours with the error roles.
    // Why:      D83 keeps the two-line error message on its error container, and this change covers the pill only.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("the error message keeps its container", () => { ... });
    // ```
    /** Confirms the error message keeps the error container and the content on it. */
    @Test
    fun theErrorMessageKeepsItsErrorContainer() {
        for (root in roots) {
            /** Roles derived from this root. */
            val palette: ThemePalette = deriveRoles(root)
            for (dark in listOf(true, false)) {
                /** Material scheme of this appearance, as the app builds it. */
                val scheme: ColorScheme = playerColorScheme(palette, dark)
                /** Colours the overlay gives an error message. */
                val colors: FeedbackColors = feedbackColors(FeedbackKind.ERROR, scheme)
                /** The three colours D83 asks for. */
                val expected: List<Color> = listOf(
                    scheme.errorContainer, scheme.onErrorContainer, scheme.onErrorContainer,
                )
                assertEquals("error dark=$dark for ${root?.toHex()}", expected, listOf(colors.container, colors.content, colors.action))
            }
        }
    }

    // What:     `thePillRingsInsideItsEdgeInTheInversePair` pins where the pill's focus ring is drawn and in which roles.
    // Why:      D117's pair in `primary` reaches only 1.73 to 1 on the light pill, so the ring must be the pill's own
    //           surface pair drawn inside the control, where every pixel of it lies on the pill.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("the pill rings inside its edge in the inverse pair", () => { ... });
    // ```
    /** Confirms the pill's controls draw the inverse ring pair inside their edge and the error keeps the theme's pair. */
    @Test
    fun thePillRingsInsideItsEdgeInTheInversePair() {
        for (kind in listOf(FeedbackKind.UNDO, FeedbackKind.NOTICE)) {
            /** Ring settings of this kind. */
            val ring: FeedbackRing = feedbackRing(kind)
            assertEquals("$kind ring placement", FocusRingPlacement.INSIDE, ring.placement)
            assertEquals("$kind ring colours", FocusRingColors.INVERSE, ring.colors)
        }
        /** Ring settings of the error message. */
        val errorRing: FeedbackRing = feedbackRing(FeedbackKind.ERROR)
        assertEquals(FocusRingPlacement.OUTSIDE, errorRing.placement)
        assertEquals(FocusRingColors.SURFACE, errorRing.colors)
    }

    // What:     `theInverseRingPairIsTheInversePrimaryNearAndThePillAroundIt` resolves the two named ring pairs.
    // Why:      D117 as amended on 2026-12-04 gives the pill's controls the inverse primary near and the inverse surface
    //           around it, and a test of the name alone cannot see which roles a name resolves to.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("the inverse ring pair", () => { ... });
    // ```
    /** Confirms the inverse pair is the inverse primary near and the inverse surface around it, in both appearances. */
    @Test
    fun theInverseRingPairIsTheInversePrimaryNearAndThePillAroundIt() {
        for (root in roots) {
            /** Roles derived from this root. */
            val palette: ThemePalette = deriveRoles(root)
            for (dark in listOf(true, false)) {
                /** Material scheme of this appearance, as the app builds it. */
                val scheme: ColorScheme = playerColorScheme(palette, dark)
                /** The pair the pill's controls draw. */
                val inverse: FocusRingRolePair = focusRingRolePair(FocusRingColors.INVERSE, scheme)
                assertEquals("inverse near ring dark=$dark for ${root?.toHex()}", scheme.inversePrimary, inverse.near)
                assertEquals("inverse outer ring dark=$dark for ${root?.toHex()}", scheme.inverseSurface, inverse.outer)
                /** The pair every other control draws. */
                val surface: FocusRingRolePair = focusRingRolePair(FocusRingColors.SURFACE, scheme)
                assertEquals("surface near ring dark=$dark for ${root?.toHex()}", scheme.primary, surface.near)
                assertEquals("surface outer ring dark=$dark for ${root?.toHex()}", scheme.onPrimary, surface.outer)
            }
        }
    }
}

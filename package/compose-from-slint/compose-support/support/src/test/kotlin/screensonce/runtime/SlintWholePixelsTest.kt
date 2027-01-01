// Checks that a text height is rounded up to whole pixels as Slint does, without adding a pixel for an arithmetic error.
package screensonce.runtime

// What: `import org.junit.Assert.assertEquals` compares an expected number with the one the code returned.
// Why: each case names the height in whole pixels it wants.
//
// In TS you'd write (pseudocode):
// ```ts
// import { expect } from 'vitest';
// ```
import org.junit.Assert.assertEquals

// What: `import org.junit.Test` marks a method as a test.
// Why: JUnit runs the marked methods.
//
// In TS you'd write (pseudocode):
// ```ts
// import { it } from 'vitest';
// ```
import org.junit.Test

// What: `SlintWholePixelsTest` groups the cases of `wholePixelsUp`.
// Why: no screen has to be drawn to check the arithmetic.
//
// In TS you'd write (pseudocode):
// ```ts
// describe('wholePixelsUp', () => { ... });
// ```
class SlintWholePixelsTest {
    // What: `aRealFractionTakesAWholePixel` rounds the heights measured in Slint.
    // Why: a 12 pixel Roboto Flex line is 14.0625 high and Slint gives it 15.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // it('gives a real fraction a whole pixel', () => { expect(wholePixelsUp(14.0625)).toBe(15); });
    // ```
    @Test
    fun aRealFractionTakesAWholePixel() {
        assertEquals(15f, wholePixelsUp(14.0625f), 0f)
        assertEquals(20f, wholePixelsUp(19.359375f), 0f)
        assertEquals(0f, wholePixelsUp(0f), 0f)
    }

    // What: `aLineHeightOfAndroidStaysWhole` computes Android's line heights as a generated screen does.
    // Why: 20 sp at 130 percent is 26 pixels; the same numbers in 32-bit arithmetic give 26.000002.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // it('keeps a line height of Android whole', () => { ... });
    // ```
    @Test
    fun aLineHeightOfAndroidStaysWhole() {
        // Roboto Flex's own line height as a share of its text size.
        val naturalRatio = 2400f / 2048f
        // The body text of Android: its size and its line height in sp.
        val size = 14f
        val lineHeight = 20f
        // The factor the app passes, so that the font's own height becomes Android's.
        val factor = lineHeight / (size * naturalRatio)
        // The text scale of the system settings, and paragraphs of one to four lines.
        val scale = 1.3f
        for (lines in 1..4) {
            val fractional = size * scale * naturalRatio * factor * lines
            assertEquals("$lines lines from $fractional", 26f * lines, wholePixelsUp(fractional), 0f)
        }
    }
}

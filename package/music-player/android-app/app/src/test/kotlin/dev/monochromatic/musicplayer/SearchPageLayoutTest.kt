// Cases for the pure computation behind the generated Search page: converting the reported crease to logical pixels.

// What:     `package dev.monochromatic.musicplayer` places these tests beside the page they cover.
// Why:      The tests reach the module-internal helper in SearchAccess.kt without exposing it publicly.
//
// In TS you'd write (pseudocode):
// ```ts
// // File path supplies the test module namespace.
// ```
package dev.monochromatic.musicplayer

// What:     JUnit's assertions and test annotation register each case.
// Why:      Each case compares one computed value, so the boundary and branch are checked exactly.
//
// In TS you'd write (pseudocode):
// ```ts
// import { expect, test } from "test";
// ```
import org.junit.Assert.assertEquals
import org.junit.Assert.assertThrows
import org.junit.Test

// What:     `class SearchPageLayoutTest` groups the crease cases.
// Why:      The page's only pure layout computation is the crease conversion, so its boundaries live here.
//
// In TS you'd write (pseudocode):
// ```ts
// describe("SearchPage layout", () => { /* cases */ });
// ```
/** Verifies the crease conversion of the generated Search page. */
class SearchPageLayoutTest {
    // What:     `@Test fun creaseHalfMatchesPhysicalPixelsAtUnitDensity()` checks the crease at density one.
    // Why:      At one pixel per dp the half crease equals its physical pixel count, which fixes the conversion.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("half crease at unit density", () => { /* ... */ });
    // ```
    /** At one pixel per dp, the half crease is the physical pixel half-width of 7.5mm on the 2076px panel. */
    @Test
    fun creaseHalfMatchesPhysicalPixelsAtUnitDensity() {
        /** Expected half crease in physical pixels from the published panel width. */
        val expected: Float = 7.5f / 141.08f * 2076f / 2f
        assertEquals(expected, searchCreaseHalfDp(1f, creaseWidthPx = 0f), 0.001f)
    }

    // What:     `@Test fun creaseHalfShrinksInDpAsDensityGrows()` checks the density scaling.
    // Why:      A denser display fits more pixels in each dp, so the same physical crease takes fewer dp.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("half crease scales with density", () => { /* ... */ });
    // ```
    /** Doubling the density halves the crease in dp, so the clear zone is physical, not fixed in dp (E2). */
    @Test
    fun creaseHalfShrinksInDpAsDensityGrows() {
        assertEquals(
            searchCreaseHalfDp(1f, creaseWidthPx = 0f) / 2f,
            searchCreaseHalfDp(2f, creaseWidthPx = 0f),
            0.001f,
        )
    }

    /** A window without a crease keeps no clearance, and a wider reported crease governs over the 7.5 mm floor. */
    @Test
    fun creaseHalfIsZeroWithoutACreaseAndFollowsAWiderReportedOne() {
        assertEquals(0f, searchCreaseHalfDp(1f, creaseWidthPx = null), 0f)
        assertEquals(150f, searchCreaseHalfDp(1f, creaseWidthPx = 300f), 0.001f)
        assertEquals(75f, searchCreaseHalfDp(2f, creaseWidthPx = 300f), 0.001f)
    }

    // What:     `@Test fun creaseHalfRejectsNonPositiveDensity()` checks the failure path.
    // Why:      A zero density has no meaningful dp conversion, so the function must throw.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("zero density throws", () => { expect(() => halfCrease(0)).toThrow(); });
    // ```
    /** A zero density throws the page's layout exception instead of returning a garbage crease. */
    @Test
    fun creaseHalfRejectsNonPositiveDensity() {
        assertThrows(SearchLayoutException::class.java) {
            searchCreaseHalfDp(0f, creaseWidthPx = 0f)
        }
    }
}

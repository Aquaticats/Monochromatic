// What:     `package dev.monochromatic.musicplayer.core` places this test beside the theme roles it measures.
// Why:      The test reads the derived roles and the contrast rule, which are internal to the core package.
//
// In TS you'd write (pseudocode):
// ```ts
// // File path supplies the test module namespace.
// ```
package dev.monochromatic.musicplayer.core

// What:     Imports from JUnit bring in the assertions and the test annotation.
// Why:      Each ring contrast must reach the 3 to 1 minimum for user interface parts.
//
// In TS you'd write (pseudocode):
// ```ts
// import { expect, test } from "test";
// ```
import org.junit.Assert.assertTrue
import org.junit.Test

// What:     `private const val RING_MINIMUM_RATIO: Double = 3.0` is the minimum contrast of a user interface part.
// Why:      The review asked every focus indicator for 3 to 1 or better against the surface it sits on.
//
// In TS you'd write (pseudocode):
// ```ts
// const RING_MINIMUM_RATIO = 3;
// ```
/** Least contrast of the focus ring against any surface it can sit on. */
private const val RING_MINIMUM_RATIO: Double = 3.0

// What:     `class FocusRingContrastTest` measures the ring color against every surface in both appearances.
// Why:      The ring is drawn in the primary role, so the derived primary must stay 3 to 1 away from the canvas,
//           the deck, the playing row, the menu surface and the selected fill, for the baseline root and for a sweep
//           of accent roots. Focus adds no fill (D117), so the surfaces are measured as they are.
//
// In TS you'd write (pseudocode):
// ```ts
// describe("focus ring contrast", () => { /* cases */ });
// ```
/** Checks that the primary role, which the focus ring uses, reaches 3 to 1 on every surface. */
class FocusRingContrastTest {
    /** Accent roots: the baseline, six hues at medium lightness and chroma, and the grays and extremes. */
    private fun roots(): List<Srgb8?> {
        /** Roots collected for the sweep, starting with the null root that stands for the baseline. */
        val roots = mutableListOf<Srgb8?>(null, BASELINE_ROOT)
        for (hue in 0 until FULL_CIRCLE step HUE_STEP) {
            roots += oklchToSrgb8(Oklch(0.55, 0.15, hue.toDouble()))
            roots += oklchToSrgb8(Oklch(0.80, 0.10, hue.toDouble()))
            roots += oklchToSrgb8(Oklch(0.30, 0.10, hue.toDouble()))
        }
        for (value in listOf(0xFF0000, 0xFFFF00, 0x00FF00, 0x0000FF, 0x000000, 0xFFFFFF, 0x808080)) {
            roots += Srgb8.fromRgbInt(value)
        }
        return roots
    }

    /** A surface a focused control or row can sit on, with the name and the two roles its focus ring draws. */
    private class RingedSurface(
        /** Name of the surface, for the failure message. */
        val name: String,
        /** Color of the surface the ring is drawn on. */
        val surface: Srgb8,
        /** Color of the near ring, the 2 dp band flush against the control. */
        val near: Srgb8,
        /** Color of the outer ring, the 1 dp band around the near ring. */
        val outer: Srgb8,
    )

    // What:     `surfaces(set, other)` lists every surface of one scheme a ring is drawn on, with the role pair it
    //           draws.
    // Why:      D117 draws the near ring in `primary` and the outer ring in `on-primary`, which reaches 3 to 1 on every
    //           surface the window lays out; the Undo and notice pill is the inverse surface (D8 as amended on
    //           2026-12-04), where `primary` reaches only 1.73 to 1 in the light scheme and 1.36 to 1 in the dark one, so
    //           its controls draw the inverse primary near and the pill's own fill around it, inside their edge (D117 as
    //           amended on 2026-12-04). The inverse primary is [other]'s primary, so the list needs both schemes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const surfaces = (set: RoleSet, other: RoleSet): RingedSurface[] => [
    //   { name: "canvas", surface: set.canvas, near: set.primary, outer: set.onPrimary },
    //   /* ... deck, current-row, surface-high, selected-fill ... */
    //   { name: "inverse surface", surface: set.onSurface, near: other.primary, outer: set.onSurface },
    // ];
    // ```
    /** Surfaces of one scheme a focused control or row can sit on, whose inverse primary is [other]'s primary. */
    private fun surfaces(set: RoleSet, other: RoleSet): List<RingedSurface> = listOf(
        RingedSurface("canvas", set.canvas, set.primary, set.onPrimary),
        RingedSurface("deck", set.deck, set.primary, set.onPrimary),
        RingedSurface("current-row", set.currentRow, set.primary, set.onPrimary),
        RingedSurface("surface-high", set.surfaceHigh, set.primary, set.onPrimary),
        RingedSurface("selected-fill", set.secondaryContainer, set.primary, set.onPrimary),
        RingedSurface("inverse surface", set.onSurface, other.primary, set.onSurface),
    )

    // What:     `assertRingContrast(label, set, other)` checks the near ring on every surface of one scheme and the
    //           outer ring against the near ring it surrounds.
    // Why:      D117 asks a user interface part for 3 to 1 against what it sits on, for every surface a ring can reach,
    //           and the pill's near ring is the other scheme's primary.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const ringed of surfaces(set, other)) {
    //   assert(contrastRatio(ringed.near, ringed.surface) >= 3);
    //   assert(contrastRatio(ringed.outer, ringed.near) >= 3);
    // }
    // ```
    /** Checks the near ring on every surface of one scheme and the outer ring against the near ring. */
    private fun assertRingContrast(label: String, set: RoleSet, other: RoleSet) {
        for (ringed in surfaces(set, other)) {
            /** Contrast of the near ring against the surface it is drawn on. */
            val ratio: Double = contrastRatio(ringed.near, ringed.surface)
            assertTrue("$label near ring on the ${ringed.name}: $ratio", ratio >= RING_MINIMUM_RATIO)
            /** Contrast of the outer ring against the near ring it surrounds. */
            val outerRatio: Double = contrastRatio(ringed.outer, ringed.near)
            assertTrue("$label outer ring on the near ring of the ${ringed.name}: $outerRatio", outerRatio >= RING_MINIMUM_RATIO)
        }
    }

    /** The ring reaches 3 to 1 on every surface for the baseline root, in light and in dark. */
    @Test
    fun ringReachesThreeToOneForTheBaselineRoot() {
        /** Palette derived from the baseline root. */
        val palette: ThemePalette = deriveRoles(null)
        assertRingContrast("baseline light", palette.light, palette.dark)
        assertRingContrast("baseline dark", palette.dark, palette.light)
    }

    /** The ring reaches 3 to 1 on every surface for every swept accent root, in light and in dark. */
    @Test
    fun ringReachesThreeToOneForSweptAccentRoots() {
        for (root in roots()) {
            /** Palette derived from this root. */
            val palette: ThemePalette = deriveRoles(root)
            assertRingContrast("root ${root?.toHex()} light", palette.light, palette.dark)
            assertRingContrast("root ${root?.toHex()} dark", palette.dark, palette.light)
        }
    }

    /** Degrees in a full turn of the hue circle. */
    private companion object {
        /** Full turn in degrees. */
        const val FULL_CIRCLE: Int = 360

        /** Hue spacing of the sweep in degrees. */
        const val HUE_STEP: Int = 45
    }
}

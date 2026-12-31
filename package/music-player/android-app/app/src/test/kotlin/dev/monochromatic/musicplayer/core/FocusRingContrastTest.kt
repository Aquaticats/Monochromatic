// What:     `package dev.monochromatic.musicplayer.core` places this test beside the theme roles it measures.
// Why:      The test reads the derived roles and the contrast rule, which are internal to the core package.
//
// In TS you'd write (pseudocode):
// ```ts
// // File path supplies the test module namespace.
// ```
package dev.monochromatic.musicplayer.core

// What:     Imports from the generated theme package bring in the shared crate's role types and contrast check.
// Why:      The ring contrast is measured against the same roles and ratios the shared crate derives.
//
// In TS you'd write (pseudocode):
// ```ts
// import { RoleSet, Srgb8, ThemePalette, contrastRatio, deriveRoles } from "dev.monochromatic.musicplayer.theme";
// ```
import dev.monochromatic.musicplayer.theme.RoleSet
import dev.monochromatic.musicplayer.theme.Srgb8
import dev.monochromatic.musicplayer.theme.ThemePalette
import dev.monochromatic.musicplayer.theme.contrastRatio
import dev.monochromatic.musicplayer.theme.deriveRoles
import dev.monochromatic.musicplayer.theme.fromRgbInt
import dev.monochromatic.musicplayer.theme.toHex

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
    /** Roots of the shared fixture, plus the null root that stands for the baseline. */
    private fun roots(): List<Srgb8?> {
        /** Stream of the committed shared vector. */
        val stream = javaClass.classLoader!!.getResourceAsStream(VECTOR_RESOURCE)
            ?: error("The shared vector $VECTOR_RESOURCE is missing from the test resources.")
        /** Distinct fixture roots in file order. */
        val values = LinkedHashSet<Int>()
        stream.bufferedReader().lineSequence()
            .filter { line -> line.isNotBlank() && !line.startsWith("#") }
            .forEach { line ->
                val parts: List<String> = line.split(" ")
                values.add(parts[ROOT_PART_INDEX].toInt(HEX_RADIX))
            }
        assertTrue("the fixture has too few roots: ${values.size}", values.size >= MINIMUM_ROOTS)
        return listOf<Srgb8?>(null) + values.map { value -> Srgb8.fromRgbInt(value) }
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

    /** Fixture and indexing constants. */
    private companion object {
        /** Resource path of the shared theme vector. */
        const val VECTOR_RESOURCE: String = "theme-roles-vector.txt"

        /** Position of the root color in a vector line. */
        const val ROOT_PART_INDEX: Int = 1

        /** Radix of the hexadecimal root colors. */
        const val HEX_RADIX: Int = 16

        /** Fewest distinct roots the fixture must carry. */
        const val MINIMUM_ROOTS: Int = 52
    }
}

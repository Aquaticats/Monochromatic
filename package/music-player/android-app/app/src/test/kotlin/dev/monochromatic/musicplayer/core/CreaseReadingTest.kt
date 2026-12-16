// What:     `package dev.monochromatic.musicplayer.core` places this test beside the crease rule.
// Why:      The test reaches the internal pure function in the same package as the code under test.
//
// In TS you'd write (pseudocode):
// ```ts
// // File path supplies the test module namespace.
// ```
package dev.monochromatic.musicplayer.core

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

/// Verifies how the folding features of a window layout become the crease the layout dodges (D110, E2) and the hinge
/// band of tabletop posture (E3).
class CreaseReadingTest {
    /** A flat unfolded Fold as the platform reports it: vertical, not separating, no occlusion, a zero-width line. */
    private val flatFold = FoldReading(
        vertical = true,
        separating = false,
        occluding = false,
        leftPx = 1038,
        rightPx = 1038,
        topPx = 0,
        bottomPx = 2152,
    )

    /** A half-opened Fold as the platform reports it: horizontal, separating, an occluding hinge across the window. */
    private val tabletopFold = FoldReading(
        vertical = false,
        separating = true,
        occluding = true,
        leftPx = 0,
        rightPx = 2076,
        topPx = 1018,
        bottomPx = 1134,
    )

    /** Confirms a vertical feature that is not separating still counts as a crease, with its reported width. */
    @Test
    fun aFlatVerticalFoldIsACreaseEvenWhenNotSeparating() {
        val state: CreaseState = resolveCrease(listOf(flatFold), hingeSensorPresent = true)
        assertTrue(state.present)
        assertEquals(0f, state.reportedWidthPx, 0f)
        assertEquals(CreaseSource.FOLDING_FEATURE, state.source)
        assertEquals(0f, state.widthPxOrNull!!, 0f)
    }

    /** Confirms an occluding hinge reports the width of its bounds. */
    @Test
    fun anOccludingHingeReportsItsBoundsWidth() {
        val hinge = flatFold.copy(separating = true, occluding = true, leftPx = 980, rightPx = 1096)
        val state: CreaseState = resolveCrease(listOf(hinge), hingeSensorPresent = false)
        assertTrue(state.present)
        assertEquals(116f, state.reportedWidthPx, 0f)
    }

    /** Confirms the widest vertical fold wins when a layout lists several. */
    @Test
    fun theWidestVerticalFoldIsTheCrease() {
        val wide = flatFold.copy(separating = true, occluding = true, leftPx = 900, rightPx = 1000)
        assertEquals(100f, resolveCrease(listOf(flatFold, wide), hingeSensorPresent = false).reportedWidthPx, 0f)
    }

    /** Confirms a vertical crease leaves no hinge band, so the track list has nothing to keep its text out of. */
    @Test
    fun aVerticalCreaseLeavesNoTabletopBand() {
        assertNull(resolveCrease(listOf(flatFold), hingeSensorPresent = false).tabletopBand)
    }

    // What:     `aHorizontalFoldIsTheTabletopBandAndNotASidewaysCrease` checks the answer tabletop posture gets.
    // Why:      The half-opened Fold reports a horizontal separating hinge, and the rule used to call that no fold at
    //           all; the band must come out with the platform's two edges and height while the sideways crease stays
    //           absent, because text has to dodge a crease sideways and a band vertically (E3, D130).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("a horizontal separating fold is a band", () => {
    //   const state = resolveCrease([tabletopFold], false);
    //   expect(state.present).toBe(false);
    //   expect(state.tabletopBand).toEqual({ topPx: 1018, bottomPx: 1134 });
    // });
    // ```
    /** Confirms a horizontal separating fold is the hinge band, with its edges in window pixels, and no crease. */
    @Test
    fun aHorizontalFoldIsTheTabletopBandAndNotASidewaysCrease() {
        val state: CreaseState = resolveCrease(listOf(tabletopFold), hingeSensorPresent = true)
        assertFalse(state.present)
        assertNull(state.widthPxOrNull)
        assertEquals(TabletopBand(topPx = 1018, bottomPx = 1134), state.tabletopBand)
        assertEquals(116, state.tabletopBand!!.heightPx)
        assertEquals(CreaseSource.FOLDING_FEATURE, state.source)
    }

    // What:     `aHorizontalFoldThatSeparatesNothingIsNotTabletopPosture` checks the separating flag's part in the rule.
    // Why:      A flip opened flat reports a horizontal line across a window it does not split, and text over that line
    //           stays readable; calling it tabletop posture would withhold a row's text for nothing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("a flat flip is no band", () => {
    //   expect(resolveCrease([{ ...tabletopFold, separating: false }], false).tabletopBand).toBeNull();
    // });
    // ```
    /** Confirms a horizontal fold that separates nothing leaves the list alone. */
    @Test
    fun aHorizontalFoldThatSeparatesNothingIsNotTabletopPosture() {
        val flatFlip = tabletopFold.copy(separating = false)
        val state: CreaseState = resolveCrease(listOf(flatFlip), hingeSensorPresent = false)
        assertNull(state.tabletopBand)
        assertFalse(state.present)
    }

    /** Confirms the tallest horizontal separating fold is the band when a layout lists several. */
    @Test
    fun theTallestHorizontalFoldIsTheBand() {
        val narrow = tabletopFold.copy(topPx = 1000, bottomPx = 1050)
        val state: CreaseState = resolveCrease(listOf(narrow, tabletopFold), hingeSensorPresent = false)
        assertEquals(TabletopBand(topPx = 1018, bottomPx = 1134), state.tabletopBand)
    }

    /** Confirms the hinge-sensor fallback places no band, because only a layout report can say where one lies. */
    @Test
    fun theHingeSensorFallbackPlacesNoBand() {
        assertNull(resolveCrease(null, hingeSensorPresent = true).tabletopBand)
    }

    /** Confirms a layout report with no features means no crease even on a device that declares a hinge sensor. */
    @Test
    fun anEmptyReportMeansNoCreaseDespiteTheHingeSensor() {
        val state: CreaseState = resolveCrease(emptyList(), hingeSensorPresent = true)
        assertFalse(state.present)
        assertEquals(CreaseSource.FOLDING_FEATURE, state.source)
        assertNull(state.fold)
        assertNull(state.tabletopBand)
    }

    /** Confirms the hinge-sensor fallback applies only before the first report. */
    @Test
    fun theHingeSensorStandsInOnlyBeforeTheFirstReport() {
        val withHinge: CreaseState = resolveCrease(null, hingeSensorPresent = true)
        assertTrue(withHinge.present)
        assertEquals(0f, withHinge.reportedWidthPx, 0f)
        assertEquals(CreaseSource.HINGE_SENSOR, withHinge.source)
        assertFalse(resolveCrease(null, hingeSensorPresent = false).present)
    }

    /** Confirms the fold width is the horizontal extent of its bounds, which a vertical fold reports as its crease. */
    @Test
    fun theWidthIsTheHorizontalExtent() {
        assertEquals(50, tabletopFold.copy(leftPx = 10, rightPx = 60).widthPx)
    }

    /** Confirms the band height is the vertical extent of the fold's bounds, which a horizontal fold reports. */
    @Test
    fun theHeightIsTheVerticalExtent() {
        assertEquals(116, tabletopFold.heightPx)
    }

    // What:     `aLineBecomesTheCreaseFloorTallBand` checks the floor the dodge applies to a reported line.
    // Why:      The Fold reports its half-opened hinge as a line of no height, and text sitting on that line is as
    //           unreadable as text across a band; the dodge band is the floor's height around the line, half above and
    //           half below, as the two panes share the crease's clearance (E2, D110).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("a line becomes the floor", () => {
    //   expect(tabletopDodgeBand({ topPx: 1038, bottomPx: 1038 }, 110)).toEqual({ topPx: 983, bottomPx: 1093 });
    // });
    // ```
    /** Confirms a reported zero-height line becomes the crease floor tall, centred on the line. */
    @Test
    fun aLineBecomesTheCreaseFloorTallBand() {
        /** Band tall enough to matter, in the physical pixels the panel uses. */
        val floorPx = 110f
        assertEquals(
            TabletopBand(topPx = 1038 - 55, bottomPx = 1038 + 55),
            tabletopDodgeBand(band = TabletopBand(topPx = 1038, bottomPx = 1038), floorPx = floorPx),
        )
    }

    // What:     `aBandTallerThanTheFloorKeepsItsOwnHeight` checks the platform's own report wins.
    // Why:      An occluding hinge taller than the floor hides more than the floor asks for, and the dodge must not keep
    //           text inside the part the platform says is hidden.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("a tall band keeps its height", () => {
    //   expect(tabletopDodgeBand({ topPx: 1000, bottomPx: 1200 }, 110)).toEqual({ topPx: 1000, bottomPx: 1200 });
    // });
    // ```
    /** Confirms a band taller than the floor is returned as the platform reported it. */
    @Test
    fun aBandTallerThanTheFloorKeepsItsOwnHeight() {
        assertEquals(
            TabletopBand(topPx = 1000, bottomPx = 1200),
            tabletopDodgeBand(band = TabletopBand(topPx = 1000, bottomPx = 1200), floorPx = 110f),
        )
    }

    /** Confirms an odd centred line rounds both edges outward, so rounding never leaves a pixel row of text inside. */
    @Test
    fun anOddCentredLineRoundsOutward() {
        assertEquals(
            TabletopBand(topPx = 982, bottomPx = 1093),
            tabletopDodgeBand(band = TabletopBand(topPx = 1037, bottomPx = 1038), floorPx = 110f),
        )
    }

    // What:     `aPopupsOwnBandIsTheHostsBandLessItsOrigin` checks the translation the track menu's hop reads (E3).
    // Why:      The menu draws in a window of its own placed at an offset, so its children's bounds start at that
    //           window's zero; a band compared untranslated would move the menu's rows at the wrong place.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("band in a popup", () => {
    //   expect(tabletopBandInPopup({ topPx: 983, bottomPx: 1093 }, 400)).toEqual({ topPx: 583, bottomPx: 693 });
    // });
    // ```
    /** Confirms the band is said in the popup window's own pixels, which start where the menu was placed. */
    @Test
    fun aPopupsOwnBandIsTheHostsBandLessItsOrigin() {
        assertEquals(
            TabletopBand(topPx = 983 - 400, bottomPx = 1093 - 400),
            tabletopBandInPopup(band = TabletopBand(topPx = 983, bottomPx = 1093), originY = 400),
        )
    }
}

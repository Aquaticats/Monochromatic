// Pure rules that turn what the platform reports about folds into the crease the layout dodges (D110, E2, E3). The
// Jetpack WindowManager `FoldingFeature` list is read by `CreaseDetection.kt` into plain numbers, and this file decides
// from them, so every case runs on the JVM without Android types (a `Rect` cannot be built in a host unit test).
// Two answers come out of one report: a vertical fold is the crease that moves text sideways (D110, E2), and a
// separating horizontal fold is tabletop posture's hinge band, which the text of every surface hops out of (E3).

// What:     `package dev.monochromatic.musicplayer.core` places the rule beside the pane split that consumes it.
// Why:      The rule takes plain values only, so it shares the core package and needs no import.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer.core

// What:     `import kotlin.math.ceil` rounds a float up to the next whole number.
// Why:      The widened hinge band's bottom edge rounds up, so rounding never leaves a row of text inside the band.
//
// In TS you'd write (pseudocode):
// ```ts
// // Math.ceil is global.
// ```
import kotlin.math.ceil

// What:     `import kotlin.math.floor` rounds a float down to the previous whole number.
// Why:      The widened hinge band's top edge rounds down, for the same reason as the bottom edge rounds up.
//
// In TS you'd write (pseudocode):
// ```ts
// // Math.floor is global.
// ```
import kotlin.math.floor

// What:     `internal enum class CreaseSource` names where a crease answer came from.
// Why:      The log line and the tests need to tell the platform layout API from the hinge-sensor fallback.
//
// In TS you'd write (pseudocode):
// ```ts
// type CreaseSource = "folding-feature" | "hinge-sensor" | "none";
// ```
/** Where the crease answer came from. */
internal enum class CreaseSource {
    /** A vertical `FoldingFeature` in the window layout (or the layout reported none). */
    FOLDING_FEATURE,

    /** The hinge-angle system feature, used only until the first layout report arrives. */
    HINGE_SENSOR,
}

// What:     `internal data class FoldReading` is one `FoldingFeature` reduced to plain values.
// Why:      The decision needs only the orientation and the extent of the bounds in the direction the fold runs; the
//           other fields are kept so the log can show everything the platform said.
//
// In TS you'd write (pseudocode):
// ```ts
// type FoldReading = { vertical: boolean; separating: boolean; occluding: boolean; leftPx: number; rightPx: number;
//   topPx: number; bottomPx: number };
// ```
/** One folding feature of the window layout as plain values. */
internal data class FoldReading(
    /** Whether the fold line is vertical (the book-like unfolded Fold), not horizontal (tabletop). */
    val vertical: Boolean,
    /** The platform's "separating" flag: the fold splits the window into two logical areas. */
    val separating: Boolean,
    /** Whether the feature hides part of the display (an occluding hinge) rather than only marking the fold. */
    val occluding: Boolean,
    /** Left edge of the feature's bounds in window pixels. */
    val leftPx: Int,
    /** Right edge of the feature's bounds in window pixels. */
    val rightPx: Int,
    /** Top edge of the feature's bounds in window pixels, which is a horizontal fold's band top. */
    val topPx: Int,
    /** Bottom edge of the feature's bounds in window pixels, which is a horizontal fold's band bottom. */
    val bottomPx: Int,
) {
    /**
     * Horizontal extent of the feature's bounds in pixels, which is the crease width a vertical fold reports (0 for a
     * line).
     */
    val widthPx: Int get() = rightPx - leftPx

    /**
     * Vertical extent of the feature's bounds in pixels, which is the band height a horizontal fold reports (0 for a
     * line).
     */
    val heightPx: Int get() = bottomPx - topPx
}

// What:     `data class TabletopBand` is the horizontal band a half-opened device puts across the window.
// Why:      Every text surface hops its text out of this band (E3), so the band travels as one value with its two
//           edges in window pixels, and the height is derived rather than stored twice. It is public because the
//           player screen's own function is public and takes the band as a parameter, as it already takes the width.
//
// In TS you'd write (pseudocode):
// ```ts
// type TabletopBand = { topPx: number; bottomPx: number };
// const heightPx = (band: TabletopBand) => band.bottomPx - band.topPx;
// ```
/** The hinge band of tabletop posture, in window pixels: the rows of pixels a half-opened device folds. */
data class TabletopBand(
    /** Top edge of the band in window pixels. */
    val topPx: Int,
    /** Bottom edge of the band in window pixels. */
    val bottomPx: Int,
) {
    /** Height of the band in pixels, zero when the platform reports the fold as a line. */
    val heightPx: Int get() = bottomPx - topPx
}

// What:     `internal fun tabletopDodgeBand(band, floorPx)` widens a reported band to the least band text keeps out of.
// Why:      The Fold reports its hinge as a line of no height, and a line is as unreadable to sit on as any band; the
//           project's floor for it is the same physical `max(7.5 mm, folded width)` the crease uses (E2, D110), shared
//           half above and half below the fold like the two panes' halves, so the number stays physical and never a
//           fixed dp. Widening outward means the answer never shrinks below the platform's own report.
//
// In TS you'd write (pseudocode):
// ```ts
// const tabletopDodgeBand = (band, floorPx) => {
//   const centre = (band.topPx + band.bottomPx) / 2;
//   const half = Math.max(floorPx, band.heightPx) / 2;
//   return { topPx: Math.floor(centre - half), bottomPx: Math.ceil(centre + half) };
// };
// ```
/**
 * Returns the band every text surface keeps its text out of: [band] widened to at least [floorPx] tall around its
 * centre.
 *
 * @param band the hinge band as the platform reports it, in the pixels of the same window.
 * @param floorPx least total height of the band in physical pixels, which is the crease floor of D110.
 */
internal fun tabletopDodgeBand(band: TabletopBand, floorPx: Float): TabletopBand {
    /** Middle of the reported band, which the floor is shared around. */
    val centrePx: Float = (band.topPx + band.bottomPx) / 2f
    /** Half of the taller of the floor and the reported band, which no text may enter on either side. */
    val halfPx: Float = maxOf(floorPx, band.heightPx.toFloat()) / 2f
    /** Top of the widened band, rounded outward so rounding never leaves text a pixel inside it. */
    val topPx: Int = floor(centrePx - halfPx).toInt()
    /** Bottom of the widened band, rounded outward for the same reason. */
    val bottomPx: Int = ceil(centrePx + halfPx).toInt()
    return TabletopBand(topPx = topPx, bottomPx = bottomPx)
}

// What:     `internal data class CreaseState` is the crease answer for one window.
// Why:      Settings and Search both read it: whether to dodge sideways, and how wide the reported crease is; the track
//           list also reads the hinge band of tabletop posture from it (E3).
//
// In TS you'd write (pseudocode):
// ```ts
// type CreaseState = { present: boolean; reportedWidthPx: number; fold: FoldReading | null; source: CreaseSource;
//   tabletopBand: TabletopBand | null };
// ```
/** Whether the window has a vertical crease, how wide the platform reports it, and where the answer came from. */
internal data class CreaseState(
    /** Whether the window has a vertical crease that text must keep clear of. */
    val present: Boolean,
    /** Crease width in physical pixels as reported (0 when only the presence is known). */
    val reportedWidthPx: Float,
    /** The fold the answer is based on, or null when none was reported. */
    val fold: FoldReading?,
    /** Where the answer came from. */
    val source: CreaseSource,
    /**
     * The hinge band a separating horizontal fold puts across the window, or null when the window is not in tabletop
     * posture (E3).
     */
    val tabletopBand: TabletopBand?,
    /** The horizontal separating fold that made [tabletopBand], or null when there is none. */
    val horizontalFold: FoldReading? = null,
) {
    /** The reported width when a crease is present, else null: the form `settingsPaneSplit` callers use. */
    val widthPxOrNull: Float? get() = if (present) reportedWidthPx else null
}

// What:     `internal fun tabletopBandInPopup(band, originY)` moves the band into a popup window's own pixels.
// Why:      The track menu draws in a window of its own placed at an offset, and its children report bounds in that
//           window's pixels, so the band has to be said in the same space before the two can be compared (E3).
//
// In TS you'd write (pseudocode):
// ```ts
// const tabletopBandInPopup = (band, originY) => ({ topPx: band.topPx - originY, bottomPx: band.bottomPx - originY });
// ```
/**
 * Returns [band] in the pixels of a window placed at [originY] inside the window the band was measured in.
 *
 * @param band the hinge band in the host window's pixels.
 * @param originY top edge of the other window in the host window's pixels, which is where its own zero is.
 */
internal fun tabletopBandInPopup(band: TabletopBand, originY: Int): TabletopBand = TabletopBand(
    topPx = band.topPx - originY,
    bottomPx = band.bottomPx - originY,
)

// What:     `internal fun resolveCrease(folds, hingeSensorPresent)` decides the two crease answers of one window.
// Why:      `folds` is null until the layout API has reported once, and only then does the hinge-angle system feature
//           stand in. After a report, a vertical fold means a sideways crease (a flat unfolded Fold reports
//           `isSeparating` false and no occlusion, so neither flag is required) and no vertical fold means none, which
//           covers the folded cover and a tablet. A horizontal fold is tabletop posture's hinge band, and only when the
//           platform reports it separating: a flip opened flat reports a horizontal line that separates nothing and
//           leaves its text readable, so it is not tabletop posture.
//
// In TS you'd write (pseudocode):
// ```ts
// const resolveCrease = (folds, hinge) => folds === null ? fallback(hinge) : fromFolds(folds);
// ```
/**
 * Decides the crease of a window from its folding features.
 *
 * @param folds the folding features of the latest window layout, or null when none has been reported yet.
 * @param hingeSensorPresent whether the device declares the hinge-angle feature, used only while [folds] is null.
 */
internal fun resolveCrease(folds: List<FoldReading>?, hingeSensorPresent: Boolean): CreaseState {
    if (folds == null) {
        return CreaseState(
            present = hingeSensorPresent,
            reportedWidthPx = 0f,
            fold = null,
            source = CreaseSource.HINGE_SENSOR,
            tabletopBand = null,
            horizontalFold = null,
        )
    }
    /** The widest vertical fold, which is the crease when a layout somehow lists several. */
    val vertical: FoldReading? = folds.filter { fold -> fold.vertical }.maxByOrNull { fold -> fold.widthPx }
    /** The tallest horizontal separating fold, which is the hinge band when a layout somehow lists several. */
    val horizontal: FoldReading? = folds
        .filter { fold -> !fold.vertical && fold.separating }
        .maxByOrNull { fold -> fold.heightPx }
    return CreaseState(
        present = vertical != null,
        reportedWidthPx = (vertical?.widthPx ?: 0).toFloat(),
        fold = vertical,
        source = CreaseSource.FOLDING_FEATURE,
        tabletopBand = horizontal?.let { fold -> TabletopBand(topPx = fold.topPx, bottomPx = fold.bottomPx) },
        horizontalFold = horizontal,
    )
}

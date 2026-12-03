// The Compose side of E3's hop: a modifier that reads where a text landed in the window and draws it away from the
// hinge band, using the pure rule in `core/TabletopTextHop.kt`. The text is drawn elsewhere; it is never hidden, and
// its layout does not change, so the list keeps one continuous scroll and a row's box, fill, state layers and ring
// still reach the band (D130).

// What:     `package dev.monochromatic.musicplayer` places the modifier beside the composables that apply it.
// Why:      Every text surface of the player (track list, folder grid, rail, deck) draws in this package.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer

// What:     `import androidx.compose.runtime.Composable` marks the modifier factory, which remembers one box per text.
// Why:      The factory keeps the text's last window bounds in a remembered holder, so it needs a composition.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Composable } from "compose/runtime";
// ```
import androidx.compose.runtime.Composable

// What:     `import androidx.compose.runtime.remember` keeps the holder across recompositions.
// Why:      The holder is where the placement writes and the draw reads, so one per text is what the rule needs.
//
// In TS you'd write (pseudocode):
// ```ts
// import { useMemo } from "compose/runtime";
// ```
import androidx.compose.runtime.remember

// What:     `import androidx.compose.ui.Modifier` is the chain the hop is added to.
// Why:      Every text that dodges the band takes this modifier as its last link, so it measures the text alone.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Modifier } from "compose/ui";
// ```
import androidx.compose.ui.Modifier

// What:     `import androidx.compose.ui.draw.drawWithContent` lets the modifier redraw the text at another height.
// Why:      The hop is a drawing offset, so the text's layout, its measured size and the list's scroll are untouched.
//
// In TS you'd write (pseudocode):
// ```ts
// import { drawWithContent } from "compose/ui/draw";
// ```
import androidx.compose.ui.draw.drawWithContent

// What:     `import androidx.compose.ui.geometry.Rect` carries the bounds the placement reports.
// Why:      The band and the text are compared in the window's pixels, which is what these bounds are in.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Rect } from "compose/ui/geometry";
// ```
import androidx.compose.ui.geometry.Rect

// What:     `import androidx.compose.ui.graphics.drawscope.translate` moves the canvas before the text is drawn.
// Why:      Moving the canvas is the whole drawing change: the text keeps its own size and its own place in the layout.
//
// In TS you'd write (pseudocode):
// ```ts
// import { translate } from "compose/ui/graphics/drawscope";
// ```
import androidx.compose.ui.graphics.drawscope.translate

// What:     `import androidx.compose.ui.layout.boundsInWindow` and `onGloballyPositioned` read the placed position.
// Why:      The band is in window pixels and the text's place in the window is what the rule compares with it.
//
// In TS you'd write (pseudocode):
// ```ts
// import { boundsInWindow, onGloballyPositioned } from "compose/ui/layout";
// ```
import androidx.compose.ui.layout.boundsInWindow
import androidx.compose.ui.layout.onGloballyPositioned

// What:     `import kotlin.math.roundToInt` turns the float window bounds into whole pixels.
// Why:      The rule and the band are computed on whole pixels, so the bounds are rounded once, at this boundary.
//
// In TS you'd write (pseudocode):
// ```ts
// // Math.round is global.
// ```
import kotlin.math.roundToInt

// What:     `import ...core.TabletopBand`, `TabletopTextEdges` and `tabletopTextHopPx` bring the rule and its inputs.
// Why:      The modifier decides nothing itself: the pure rule owns the answer, so the JVM tests own the behaviour.
//
// In TS you'd write (pseudocode):
// ```ts
// import { tabletopTextHopPx } from "core/TabletopTextHop";
// ```
import dev.monochromatic.musicplayer.core.TabletopBand
import dev.monochromatic.musicplayer.core.TabletopTextEdges
import dev.monochromatic.musicplayer.core.tabletopTextHopPx

// What:     `private class TabletopTextPlacement` holds one text's last placed window edges.
// Why:      The placement phase writes them and the draw phase reads them in the same frame, so the text leaves the
//           band on the very frame the band would cut it; a snapshot state would answer one frame late.
//
// In TS you'd write (pseudocode):
// ```ts
// class TabletopTextPlacement { topPx = 0; bottomPx = 0 }
// ```
/** Mutable last-placed window edges of one text, written during placement and read during draw. */
private class TabletopTextPlacement {
    /** Top edge of the text block in window pixels, zero before its first placement. */
    var topPx: Int = 0

    /** Bottom edge of the text block in window pixels, zero before its first placement. */
    var bottomPx: Int = 0
}

// What:     `internal fun Modifier.tabletopTextHop()` draws this text clear of the hinge band of its window.
// Why:      One modifier serves every text surface (E3): the track list, the folder grid, the alphabet rail and the
//           deck. It is added as the last link of a text's chain, so the bounds it reads are the glyph box's own.
//
// In TS you'd write (pseudocode):
// ```ts
// const tabletopTextHop = () => {
//   const band = useTabletopBand(); if (band === null) return Modifier;
//   const placement = useMemo(() => new TabletopTextPlacement(), []);
//   return Modifier.onGloballyPositioned((c) => { placement.topPx = round(c.boundsInWindow().top(); ...
//     }).drawWithContent(function () { translate(0, hopOf(placement, band), () => this.drawContent()) });
// };
// ```
/**
 * Draws the text this modifier is applied to clear of the window's hinge band (E3), or where it lies when nothing would
 * touch the band.
 *
 * The band comes from [LocalTabletopBand], which the player screen provides once, so a text needs no new parameter. The
 * modifier changes only the drawing: the text's layout, its measured size and its scroll stay as they are.
 */
@Composable
internal fun Modifier.tabletopTextHop(): Modifier {
    /** Hinge band of tabletop posture in window pixels, or null when the window is not half-opened (E3). */
    val band: TabletopBand? = LocalTabletopBand.current
    /** Last placed window edges of this text, which the draw phase reads back. */
    val placement: TabletopTextPlacement = remember { TabletopTextPlacement() }
    if (band == null) {
        return this
    }
    return this
        .onGloballyPositioned { coordinates ->
            /** Window-space bounds of this text from the placement that just happened. */
            val bounds: Rect = coordinates.boundsInWindow()
            placement.topPx = bounds.top.roundToInt()
            placement.bottomPx = bounds.bottom.roundToInt()
        }
        .drawWithContent {
            /** Distance this text is drawn away from its place, which is zero unless the band touches it. */
            val hopPx: Int = tabletopTextHopPx(
                edges = TabletopTextEdges(topPx = placement.topPx, bottomPx = placement.bottomPx),
                band = band,
            )
            translate(top = hopPx.toFloat()) {
                this@drawWithContent.drawContent()
            }
        }
}

// The Compose side of E3's row hop: the record of where a column's children laid their text out, the offset that
// draws a row past the hinge, and the rule that answers both. The rule itself is pure and lives in
// `core/TabletopRowHop.kt`; this file only measures and places, so a container never decides on its own.

// What:     `package dev.monochromatic.musicplayer` places the helpers beside the composables that use them.
// Why:      The track list, the folder grid, the alphabet rail and the deck all draw in this package.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer

// What:     `import androidx.compose.foundation.layout.offset` moves a child without touching the layout around it.
// Why:      The strip is a placement offset: the row, its box, its fill, its ring and its tap target all move, while
//           the layout's own offsets stay where they were, so the rule never answers its own answer.
//
// In TS you'd write (pseudocode):
// ```ts
// import { offset } from "compose/foundation/layout";
// ```
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.offset
import androidx.compose.runtime.Composable
import androidx.compose.runtime.MutableState
import androidx.compose.runtime.derivedStateOf
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.neverEqualPolicy
import androidx.compose.runtime.remember
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Rect
import androidx.compose.ui.layout.boundsInWindow
import androidx.compose.ui.layout.onGloballyPositioned
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.unit.Dp
import dev.monochromatic.musicplayer.core.TabletopBand
import dev.monochromatic.musicplayer.core.TabletopRowHop
import dev.monochromatic.musicplayer.core.TabletopTextBlock
import dev.monochromatic.musicplayer.core.tabletopRowHopFor
import kotlin.math.roundToInt

// What:     `internal class TabletopChildHop` holds where a container's children laid their text out.
// Why:      The rail and the deck are ordinary columns, so their children report their own window bounds once each; the
//           holder keeps those bounds and hands the container the strip they need.
//
// In TS you'd write (pseudocode):
// ```ts
// class TabletopChildHop {
//   plain = new Map();
//   record(child, rect, drawnUnder) { this.plain.set(child, rect.translated(0, -drawnUnder.shiftOf(child))); }
//   hop(band) { return tabletopRowHopFor(blocksOf(this.plain), band); }
// }
// ```
/** Where one container's children laid their text out, and the strip they need at the hinge band. */
internal class TabletopChildHop {
    /** Window bounds of each child's text with the strip already taken out, keyed by the child's index. */
    private val plainBounds: HashMap<Int, Rect> = HashMap()

    // What:     `boundsState` is snapshot state holding [plainBounds], with a policy that treats every write as a
    //           change. `neverEqualPolicy()` is Compose's policy for state that is replaced in place like this.
    // Why:      a snapshot map compared its whole persistent copy on every child's bounds, which took longer with
    //           each child; the plain map is changed in place and one write announces it without comparing entries.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const boundsState = signal(plainBounds, { equals: () => false });
    // ```
    /** The bounds as snapshot state, written after each change of [plainBounds]. */
    private val boundsState: MutableState<Map<Int, Rect>> = mutableStateOf(plainBounds, neverEqualPolicy())

    // What:     `fun record(child, bounds, hop)` keeps one child's window bounds without the strip it was drawn under.
    // Why:      The shift the child was drawn with is the one the drawing pass used, not whatever the last
    //           composition answered, so a composition before the next layout cannot subtract a strip not drawn.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // record(child, bounds, hop) {
    //   const shift = hop.shiftOf(child);
    //   this.plainBounds.set(child, bounds.translated(0, -shift));
    // }
    // ```
    /**
     * Records the window bounds [bounds] a child drew itself at, with the strip [drawnUnder] took out.
     *
     * @param child index of the child among its container's children.
     * @param bounds the child's window bounds as drawn.
     * @param drawnUnder the strip the container drew this child under.
     */
    fun record(child: Int, bounds: Rect, drawnUnder: TabletopRowHop) {
        /** Distance the child was drawn below its own place by the strip this pass opened. */
        val shiftPx: Int = drawnUnder.shiftOf(child = child)
        /** Bounds of this child's text without the strip it was drawn under. */
        val next: Rect = Rect(
            left = bounds.left,
            top = bounds.top - shiftPx,
            right = bounds.right,
            bottom = bounds.bottom - shiftPx,
        )
        /** The bounds this child had before, or null for a new child. */
        val before: Rect? = plainBounds.put(child, next)
        if (before != next) {
            boundsState.value = plainBounds
        }
    }

    // What:     `fun retain(children)` drops the bounds of children a container no longer draws.
    // Why:      A list whose items are recycled, or a column whose sections change with the state, reports a new
    //           child at
    //           an index an old child held; keeping the old bounds would open a strip for a text that is not there.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // retain(children) {
    //   for (const child of [...this.plainBounds.keys()]) if (!children.has(child)) this.plainBounds.delete(child);
    // }
    // ```
    /**
     * Forgets every child outside [children], which are the children the container is drawing this pass.
     *
     * @param children indices of the children the container laid out, and so the only ones its strip may act on.
     */
    fun retain(children: Set<Int>) {
        /** The recorded children the container no longer draws, in the order they were recorded. */
        val gone: List<Int> = plainBounds.keys.filter { child -> child !in children }
        if (gone.isEmpty()) {
            return
        }
        for (child in gone) {
            plainBounds.remove(child)
        }
        boundsState.value = plainBounds
    }

    // What:     `fun hop(band)` answers the strip this container needs.
    // Why:      One call per composition is all a container asks, and the answer comes from the pure rule.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // hop(band) {
    //   const blocks = [...plainBounds].map(([child, r]) => ({ child, topPx: r.top, bottomPx: r.bottom }));
    //   return tabletopRowHopFor(blocks, band);
    // }
    // ```
    /**
     * Returns the strip the container must open so none of its text sits on [band], or the absent strip.
     *
     * @param band the hinge band in window pixels, or null when the window is not in tabletop posture.
     */
    fun hop(band: TabletopBand?): TabletopRowHop {
        if (band == null) {
            return TabletopRowHop.ABSENT
        }
        /** The recorded bounds, read through snapshot state so a change announces a new answer. */
        val held: Map<Int, Rect> = boundsState.value
        /** Every recorded child, as the rule's text blocks, in window pixels. */
        val blocks: List<TabletopTextBlock> = held.entries.map { (child, bounds) ->
            TabletopTextBlock(
                child = child,
                topPx = bounds.top.roundToInt(),
                bottomPx = bounds.bottom.roundToInt(),
            )
        }
        /** The strip the rule answers for these children, whose bounds carry no strip of their own. */
        return tabletopRowHopFor(blocks = blocks, band = band)
    }
}

// What:     `internal fun bandInList(band, listBounds)` moves the band into a list's own pixels.
// Why:      A lazy list reports its children's offsets in its own pixels, while the band arrives in window pixels.
//
// In TS you'd write (pseudocode):
// ```ts
// const bandInList = (band, bounds) => bounds === null ? null
//   : { topPx: band.topPx - Math.round(bounds.top), bottomPx: band.bottomPx - Math.round(bounds.top) };
// ```
/**
 * Returns [band] in the pixels of a list whose window bounds are [listBounds], or null before that list has a place.
 *
 * @param band the hinge band in window pixels.
 * @param listBounds the list's window bounds, or null before its first layout.
 */
internal fun bandInList(band: TabletopBand, listBounds: Rect?): TabletopBand? {
    if (listBounds == null) {
        return null
    }
    /** Top edge of the list rounded to the whole window pixel the band is measured in. */
    val listTopPx: Int = listBounds.top.roundToInt()
    return TabletopBand(topPx = band.topPx - listTopPx, bottomPx = band.bottomPx - listTopPx)
}

// What:     `internal fun Modifier.tabletopChildBounds(child, hop, drawnUnder)` records a child's own window bounds.
// Why:      A column's child knows where it is, so no container has to guess another's place; the strip it was drawn
//           under is taken out here, which keeps the answer free of the strip it is answering.
//
// In TS you'd write (pseudocode):
// ```ts
// const tabletopChildBounds = (child, hop, drawnUnder) =>
//   Modifier.onGloballyPositioned((c) => hop.record(child, c.boundsInWindow(), drawnUnder));
// ```
/**
 * Records the placed window bounds of the child this modifier is applied to, so its container can place the rows at the
 * hinge band without moving text onto a neighbour (E3).
 *
 * @param child index of the child among its container's children, which is the unit the container moves.
 * @param hop the holder the container reads the answer from.
 * @param drawnUnder the strip the container is drawing this child under.
 */
internal fun Modifier.tabletopChildBounds(
    child: Int,
    hop: TabletopChildHop,
    drawnUnder: TabletopRowHop,
): Modifier = this.onGloballyPositioned { coordinates ->
    hop.record(child = child, bounds = coordinates.boundsInWindow(), drawnUnder = drawnUnder)
}

// What:     `internal fun Modifier.tabletopRowOffset(child, hop)` draws a child the strip's height past the hinge.
// Why:      The row moves whole: its box, its fill, its state layers, its ring and its tap target go with its text, and
//           the layout's own offsets never change, so a child cannot answer its own movement back into the rule. The
//           distance is a density-independent value, not a lambda, so an unchanged strip leaves the placement alone.
//
// In TS you'd write (pseudocode):
// ```ts
// const tabletopRowOffset = (child, hop) => Modifier.offset(y: px(hop.shiftOf(child)));
// ```
/**
 * Places the child at [child] the distance the strip moves it, or where the layout put it when the strip leaves it.
 *
 * @param child index of the child among its container's children.
 * @param hop the strip the container opens at the hinge band.
 */
@Composable
internal fun Modifier.tabletopRowOffset(child: Int, hop: TabletopRowHop): Modifier {
    if (hop.isAbsent) {
        return this
    }
    /** Distance this child is drawn below its own place, as the density-independent value the offset takes. */
    val shift: Dp = with(LocalDensity.current) { hop.shiftOf(child = child).toDp() }
    return this.offset(y = shift)
}

// What:     `@Composable internal fun tabletopHoppedBlock(band, content)` draws one block that hops whole (E3).
// Why:      A surface that draws a single block of text (a status pane, a notice, a centered message) has no rows to
//           move one by one; the block itself is the unit, and it moves whole past the band like a row does.
//
// In TS you'd write (pseudocode):
// ```ts
// const HoppedBlock = ({ band, children }) => {
//   const hop = useDerived(() => textHop.hop(band));
//   return <div style={{ top: hop.shift }} ref={measure(0)}>{children}</div>;
// };
// ```
/**
 * Draws [content] shifted whole past the hinge band when its own text would touch it (E3).
 *
 * @param band the hinge band in window pixels, or null when the window is not in tabletop posture.
 * @param content draws the block, and applies the modifier it is given to the text the band is measured from.
 */
@Composable
internal fun tabletopHoppedBlock(band: TabletopBand?, content: @Composable (Modifier) -> Unit) {
    /** Where the block's own text laid out, and the strip the block opens (E3). */
    val textHop = remember { TabletopChildHop() }
    // What:     `val hop` is the strip this one block opens at the hinge band (E3).
    // Why:      The block is the container's only child, so the strip moves it whole and no second child follows.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const hop = useDerived(() => textHop.hop(band));
    // ```
    /** The strip this block opens, from the text it has laid out. */
    val hop: TabletopRowHop by remember(textHop, band) { derivedStateOf { textHop.hop(band = band) } }
    /** Index of the block among the container's children, which is the only one there is. */
    val onlyChild: Int = 0
    Box(modifier = Modifier.tabletopRowOffset(child = onlyChild, hop = hop)) {
        content(Modifier.tabletopChildBounds(child = onlyChild, hop = textHop, drawnUnder = hop))
    }
}

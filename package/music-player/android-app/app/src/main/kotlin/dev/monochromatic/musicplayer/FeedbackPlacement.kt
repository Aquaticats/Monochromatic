// What:     `package dev.monochromatic.musicplayer` places the overlay's placement beside the overlay it places.
// Why:      The player screen and the debug capture host both float the messages, so one file owns where they go.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer

// What:     `import androidx.compose.foundation.layout.Box` is the container that stacks the overlay over the player.
// Why:      The overlay must float over the player without joining its layout, so it needs a box that ignores its size.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Box } from "compose/foundation/layout";
// ```
import androidx.compose.foundation.layout.Box

// What:     `import androidx.compose.foundation.layout.BoxScope` is the receiver a box hands its children, which can
//           align them to one of its edges.
// Why:      The placement aligns the overlay to the bottom start edge of whatever box holds the page.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { BoxScope } from "compose/foundation/layout";
// ```
import androidx.compose.foundation.layout.BoxScope

// What:     `import androidx.compose.foundation.layout.fillMaxWidth` makes a container take the width it is offered.
// Why:      The overlay's container spans the window, or half of it when the crease splits the panes.
//
// In TS you'd write (pseudocode):
// ```ts
// import { fillMaxWidth } from "compose/foundation/layout";
// ```
import androidx.compose.foundation.layout.fillMaxWidth

// What:     `import androidx.compose.foundation.layout.padding` reserves room inside a container's own edges.
// Why:      The overlay's insets and the distance above the deck are padding on its container, not space taken from
//           the page, so nothing beneath the container moves (D83).
//
// In TS you'd write (pseudocode):
// ```ts
// import { padding } from "compose/foundation/layout";
// ```
import androidx.compose.foundation.layout.padding

// What:     `import androidx.compose.runtime.Composable` marks the functions that emit UI.
// Why:      The placement draws the overlay's container, so it must take part in composition.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Composable } from "compose/runtime";
// ```
import androidx.compose.runtime.Composable

// What:     `import androidx.compose.ui.Alignment` names the corner the overlay is aligned to.
// Why:      The messages start at the bottom start edge of the page, where D29 puts them.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Alignment } from "compose/ui";
// ```
import androidx.compose.ui.Alignment

// What:     `import androidx.compose.ui.Modifier` is the chain that sizes, offsets and pads the overlay.
// Why:      Every composable here takes a modifier, and the placement builds its container's chain from one.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Modifier } from "compose/ui";
// ```
import androidx.compose.ui.Modifier
import androidx.compose.ui.layout.layout

// What:     `import androidx.compose.ui.layout.onGloballyPositioned` runs a callback after a child has been placed.
// Why:      The deck's height is known only from its layout, and the overlay needs that height to clear it.
//
// In TS you'd write (pseudocode):
// ```ts
// import { onGloballyPositioned } from "compose/ui/layout";
// ```
import androidx.compose.ui.layout.onGloballyPositioned

// What:     `import androidx.compose.ui.platform.LocalDensity` reads how many physical pixels one dp is.
// Why:      A layout reports its size in physical pixels, and the placement takes and reports dp.
//
// In TS you'd write (pseudocode):
// ```ts
// import { useDensity } from "compose/ui/platform";
// ```
import androidx.compose.ui.platform.LocalDensity

// What:     `import androidx.compose.ui.platform.testTag` puts a name on a composable's node that a test can search
//           for.
// Why:      The test harness finds the overlay's container by its name rather than by its position or its text, so the
//           wiring cases can measure the width and the bottom edge the placement gave it (D29, D83, E2, D110).
//
// In TS you'd write (pseudocode):
// ```ts
// import { testTag } from "compose/ui/platform";
// ```
import androidx.compose.ui.platform.testTag

// What:     `import androidx.compose.ui.unit.Density` is the type that converts between physical pixels and dp.
// Why:      The conversion is kept in one value, so the size report divides by the same density the layout used.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Density } from "compose/ui/unit";
// ```
import androidx.compose.ui.unit.Density

// What:     `import androidx.compose.ui.unit.Dp` is a size that does not depend on the display's pixel density.
// Why:      The deck's height and the gaps around the overlay are design sizes, so they are dp and not pixels.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Dp } from "compose/ui/unit";
// ```
import androidx.compose.ui.unit.Dp

// What:     `import androidx.compose.ui.unit.dp` builds a dp value from a number.
// Why:      Every size in this file is written in dp.
//
// In TS you'd write (pseudocode):
// ```ts
// import { dp } from "compose/ui/unit";
// ```
import androidx.compose.ui.unit.dp

// What:     `import dev.monochromatic.musicplayer.core.PaneClearance` is the distance text keeps from the crease.
// Why:      The overlay is text, so on the unfolded screen its container ends before the crease band (E2, D110).
//
// In TS you'd write (pseudocode):
// ```ts
// import type { PaneClearance } from "dev.monochromatic.musicplayer/core/PaneClearance";
// ```
import dev.monochromatic.musicplayer.core.PaneClearance

// What:     `import dev.monochromatic.musicplayer.core.leftPaneClearance` is the rule that answers that distance.
// Why:      The overlay reads the same rule the left pane's rows and deck read, so the three cannot disagree.
//
// In TS you'd write (pseudocode):
// ```ts
// import { leftPaneClearance } from "dev.monochromatic.musicplayer/core/PaneClearance";
// ```
import dev.monochromatic.musicplayer.core.leftPaneClearance

// What:     `internal val FEEDBACK_DECK_GAP: Dp = 16.dp` is the distance between the overlay's bottom edge and the top
//           edge of the deck that owns the page's bottom edge.
// Why:      D29 requires 16dp between transient feedback and whatever owns the bottom edge, and above the deck that
//           owner is the deck; without the gap the mode control's last row is covered by the message.
//
// In TS you'd write (pseudocode):
// ```ts
// const FEEDBACK_DECK_GAP = 16; // dp
// ```
/** Distance between the overlay's bottom edge and the top edge of the deck it floats above. */
internal val FEEDBACK_DECK_GAP: Dp = 16.dp

// What:     `internal val FEEDBACK_EDGE_INSET: Dp = 16.dp` is the distance the overlay keeps from the start, end and
//           bottom edges it floats over.
// Why:      The accepted study keeps 16dp between a message and the edges of the surface beneath it, and the bottom
//           edge keeps it only where no deck owns that edge, such as a page without a deck.
//
// In TS you'd write (pseudocode):
// ```ts
// const FEEDBACK_EDGE_INSET = 16; // dp
// ```
/** Distance between the overlay and the start and end edges, and the bottom edge where no deck owns it. */
internal val FEEDBACK_EDGE_INSET: Dp = 16.dp

// What:     `private const val LEFT_PANE_SHARE: Float = 0.5f` is the share of the window the left pane takes.
// Why:      D110 splits a creased window into exact halves, so the overlay's container takes half the width before
//           its clearance is taken out.
//
// In TS you'd write (pseudocode):
// ```ts
// const LEFT_PANE_SHARE = 0.5;
// ```
/** Share of the window width that the left pane takes on a creased unfolded screen. */
private const val LEFT_PANE_SHARE: Float = 0.5f

// What:     `internal const val FEEDBACK_OVERLAY_TAG: String = "feedback-overlay"` names the overlay's container.
// Why:      The wiring tests measure that container to pin its width against the crease band (E2, D110), and the
//           messages inside it are narrower than it because they keep their content width.
//
// In TS you'd write (pseudocode):
// ```ts
// const FEEDBACK_OVERLAY_TAG = "feedback-overlay";
// ```
/** Test tag of the overlay's floating container, whose width the crease rule sizes on the unfolded screen. */
internal const val FEEDBACK_OVERLAY_TAG: String = "feedback-overlay"

// What:     `@Composable internal fun Modifier.reportsDeckHeight(onHeight)` reports the height of the deck it is
//           applied to after that deck has been placed.
// Why:      The deck takes its content height, which follows the mode control's rows and the text size, so the overlay
//           cannot know how far to lift from a constant; it asks the deck's own layout.
//
// In TS you'd write (pseudocode):
// ```ts
// const reportsDeckHeight = (onHeight) => Modifier.onGloballyPositioned((c) => onHeight(pxToDp(c.size.height)));
// ```
/**
 * Reports the measured height of the deck this modifier is applied to, so the overlay can float above it (D29).
 *
 * @param onHeight receives the deck's height in dp after each layout that changes it.
 */
@Composable
internal fun Modifier.reportsDeckHeight(onHeight: (Dp) -> Unit): Modifier {
    // What:     `val density` is the display's pixels-per-dp, read once here so the callback below converts with it.
    // Why:      Reading it in composition keeps the callback free of a composition lookup it cannot do in the layout
    //           phase.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const density = useDensity();
    // ```
    /** Physical pixels per dp of the display this deck is drawn on. */
    val density: Density = LocalDensity.current
    // What:     `onGloballyPositioned { ... }` runs after every layout of the deck and hands its size to [onHeight].
    // Why:      The deck's own box is what the overlay must clear, so its measured height is the answer, and the
    //           callback fires again when the mode control's rows or the text size change it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return this.onGloballyPositioned((coordinates) => onHeight(density.toDp(coordinates.size.height)));
    // ```
    return this.onGloballyPositioned { coordinates ->
        onHeight(with(density) { coordinates.size.height.toDp() })
    }
}

/**
 * Stands the messages [lift] above the bottom edge. Where the room above that is lower than they are, at a large
 * font or in a low window, they come down over the deck by what is missing, so that no line of them is cut off.
 *
 * @param lift height the messages stand above the bottom edge while there is room
 */
private fun Modifier.liftedAsFarAsTheMessagesFit(lift: Dp): Modifier = layout { measurable, constraints ->
    /** The messages at their own height, whatever room is left above the deck. */
    val placed = measurable.measure(constraints.copy(minHeight = 0))
    /** Height left under the messages, never more than leaves them whole inside the window. */
    val under: Int = if (constraints.hasBoundedHeight) {
        lift.roundToPx().coerceAtMost((constraints.maxHeight - placed.height).coerceAtLeast(0))
    } else {
        lift.roundToPx()
    }
    layout(placed.width, placed.height + under) {
        placed.placeRelative(0, 0)
    }
}

// What:     `@Composable internal fun BoxScope.feedbackOverlayPlacement(...)` draws the overlay over the page's list,
//           lifted clear of the deck that owns the page's bottom edge.
// Why:      The messages must never cover the mode control (D29, D83), and they must keep the crease and the edges
//           they already keep, so one call places them for every layout the player draws.
//
// In TS you'd write (pseudocode):
// ```ts
// const FeedbackOverlayPlacement = ({ deckHeight, unfolded, crease, children }) => (
//   <div style={{ position: "absolute", left: 0, bottom: deckHeight + 16, padding: "0 16px",
//     width: creased ? "50%" : "100%" }}>{children}</div>
// );
// ```
/**
 * Draws [content] over the list, its bottom edge [FEEDBACK_DECK_GAP] above the transport deck's top edge, and
 * [FEEDBACK_EDGE_INSET] from the start and end edges.
 *
 * The container floats over the page and reserves nothing in it, so the list, the deck and the folder browser keep
 * their size when a message appears, expires or is dismissed (D83). On the unfolded screen with a crease the container
 * takes the left pane's share and ends before the crease band, so no message crosses the fold (E2, D110).
 *
 * @param deckHeightDp height of the transport deck the page draws at its bottom edge, or zero when it draws none
 * @param unfolded whether the window draws the two-pane layout, whose left pane ends at the crease
 * @param creaseWidthPx width of the window's vertical crease in physical pixels, or null when it has none (D110)
 * @param content draws the messages the queue holds
 */
@Composable
internal fun BoxScope.feedbackOverlayPlacement(
    deckHeightDp: Dp,
    unfolded: Boolean,
    creaseWidthPx: Float?,
    content: @Composable () -> Unit,
) {
    // What:     `val width` is the container's width rule: the left pane before the crease, or the whole window.
    // Why:      A creased unfolded screen splits into two panes, and a message that crossed the band would be split by
    //           the fold, so the container takes half the window and keeps the left pane's clearance at its end.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const width = unfolded && crease ? halfWindowMinus(clearance.end) : fullWindow;
    // ```
    /** Width rule of the overlay's container for this window. */
    val width: Modifier = if (unfolded && creaseWidthPx != null) {
        // What:     `val clearance` is the distance the left pane keeps from the crease at its end edge.
        // Why:      The overlay ends before the band by the same distance every other text in the left pane keeps.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const clearance = leftPaneClearance(crease, density);
        // ```
        /** Clearance of the left pane at its end edge. */
        val clearance: PaneClearance = leftPaneClearance(
            creaseWidthPx = creaseWidthPx,
            density = LocalDensity.current.density,
        )
        Modifier.fillMaxWidth(LEFT_PANE_SHARE).padding(end = clearance.endDp.dp)
    } else {
        Modifier.fillMaxWidth()
    }
    // What:     `Box(...)` places the messages at the bottom start edge of the page, above the deck and inside the
    //           edge insets.
    // Why:      The box's padding is the whole placement: the messages keep their content width and left alignment,
    //           and the page beneath is untouched, because a box's child never changes its siblings' size (D83).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // <Box style={{ position: "absolute", left: 0, bottom: deckHeight + 16, padding: "0 16px" }}>{content()}</Box>
    // ```
    Box(
        modifier = width
            .testTag(FEEDBACK_OVERLAY_TAG)
            .align(Alignment.BottomStart)
            .padding(start = FEEDBACK_EDGE_INSET, end = FEEDBACK_EDGE_INSET)
            .liftedAsFarAsTheMessagesFit(deckHeightDp + FEEDBACK_DECK_GAP),
    ) {
        content()
    }
}

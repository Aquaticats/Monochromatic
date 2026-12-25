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
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.statusBars
import androidx.compose.foundation.layout.WindowInsetsSides
import androidx.compose.foundation.layout.navigationBars
import androidx.compose.foundation.layout.only
import androidx.compose.foundation.layout.windowInsetsPadding
import androidx.compose.ui.Modifier
import androidx.compose.ui.layout.layout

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
// Why:      The overlay reads the same rules the panes' rows and the deck read, so they cannot disagree.
//
// In TS you'd write (pseudocode):
// ```ts
// import { leftPaneClearance } from "dev.monochromatic.musicplayer/core/PaneClearance";
// ```
import dev.monochromatic.musicplayer.core.leftPaneClearance
import dev.monochromatic.musicplayer.core.rightPaneClearance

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
/** Distance between the overlay and the start and end edges, and the bottom edge with two panes. */
internal val FEEDBACK_EDGE_INSET: Dp = 16.dp

// What:     `private const val PANE_SHARE: Float = 0.5f` is the share of the window one of two panes takes.
// Why:      The unfolded screen splits into exact halves (D110), and the overlay's container takes one of them.
//
// In TS you'd write (pseudocode):
// ```ts
// const PANE_SHARE = 0.5;
// ```
/** Share of the window width that one of the two panes takes. */
private const val PANE_SHARE: Float = 0.5f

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

/**
 * Stands the messages [lift] above the bottom edge. Where the room above that is lower than they are, at a large
 * font or in a low window, they come down over the deck by what is missing, so that no line of them is cut off.
 *
 * @param lift height the messages stand above the bottom edge while there is room
 */
private fun Modifier.liftedAsFarAsTheMessagesFit(lift: Dp, statusBar: WindowInsets): Modifier = layout {
        measurable, constraints ->
    /** The messages at their own height, whatever room is left above the deck. */
    val placed = measurable.measure(constraints.copy(minHeight = 0))
    // A deck opened over a low window's list is as high as all below the header, so what is lifted clear of it
    // reaches the top, where the status bar's clock and signs stand (D162).
    /** Height left under the messages, never more than leaves them whole under the status bar. */
    val under: Int = if (constraints.hasBoundedHeight) {
        lift.roundToPx()
            .coerceAtMost((constraints.maxHeight - placed.height - statusBar.getTop(this)).coerceAtLeast(0))
    } else {
        lift.roundToPx()
    }
    layout(placed.width, placed.height + under) {
        placed.placeRelative(0, 0)
    }
}

// What:     `@Composable internal fun BoxScope.feedbackOverlayPlacement(...)` draws the overlay over the page's list:
//           with two panes at the bottom of the right one, and in one column lifted clear of the deck.
// Why:      The messages must never cover the mode control (D29, D83). With two panes the deck, or the round button,
//           stands in the left pane, so a message in the right one has nothing to keep clear of (D162).
//
// In TS you'd write (pseudocode):
// ```ts
// const FeedbackOverlayPlacement = ({ deckHeight, unfolded, crease, children }) => unfolded
//   ? <div style={{ position: "absolute", right: 0, bottom: 16, width: "50%" }}>{children}</div>
//   : <div style={{ position: "absolute", left: 0, bottom: deckHeight + 16 }}>{children}</div>;
// ```
/**
 * Draws [content] over the page, [FEEDBACK_EDGE_INSET] from the start and end edges of its area.
 *
 * With two panes the area is the right one, the track list's (the left one in a right-to-left layout): the messages
 * stand at its bottom, above the system's gesture bar, and nothing lifts them. Their start keeps that pane's own
 * clearance of the crease. In one column the area is the window, and their bottom edge stands [FEEDBACK_DECK_GAP]
 * above the transport deck's top edge.
 *
 * The container floats over the page and reserves nothing in it, so the list, the deck and the folder browser keep
 * their size when a message appears, expires or is dismissed (D83).
 *
 * @param deckHeightDp height of what stands at the bottom of one column, the deck or the round button, or zero
 * @param unfolded whether the window draws the two-pane layout
 * @param creaseWidthPx width of the window's vertical crease in physical pixels, or null when it has none (D110)
 * @param inFoldersPane whether two panes put the messages in the other one, the left, for a sentence that has to
 *     keep clear of something in the middle of the window
 * @param content draws the messages the queue holds
 */
@Composable
internal fun BoxScope.feedbackOverlayPlacement(
    deckHeightDp: Dp,
    unfolded: Boolean,
    creaseWidthPx: Float?,
    inFoldersPane: Boolean = false,
    content: @Composable () -> Unit,
) {
    // What:     `if (..) a else b` yields one of two modifier chains.
    // Why:      A pane keeps the crease clearance on the side that faces the fold, and the larger of it and the
    //           ordinary inset wins, as for every text of the pane (E2, D110).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const style = unfolded ? paneStyle(inFoldersPane) : columnStyle(deckHeight);
    // ```
    /** Where the container stands and what it keeps free around the messages. */
    val place: Modifier = if (unfolded) {
        /** Physical pixels per dp. */
        val density: Float = LocalDensity.current.density
        /** Clearance of the chosen pane on the side of the crease. */
        val clearance: PaneClearance = if (inFoldersPane) {
            leftPaneClearance(creaseWidthPx = creaseWidthPx, density = density)
        } else {
            rightPaneClearance(creaseWidthPx = creaseWidthPx, density = density)
        }
        Modifier
            .fillMaxWidth(PANE_SHARE)
            .testTag(FEEDBACK_OVERLAY_TAG)
            .align(if (inFoldersPane) Alignment.BottomStart else Alignment.BottomEnd)
            .windowInsetsPadding(WindowInsets.navigationBars.only(WindowInsetsSides.Bottom))
            .padding(
                start = maxOf(FEEDBACK_EDGE_INSET, clearance.startDp.dp),
                end = maxOf(FEEDBACK_EDGE_INSET, clearance.endDp.dp),
                bottom = FEEDBACK_EDGE_INSET,
            )
    } else {
        Modifier
            .fillMaxWidth()
            .testTag(FEEDBACK_OVERLAY_TAG)
            .align(Alignment.BottomStart)
            .padding(start = FEEDBACK_EDGE_INSET, end = FEEDBACK_EDGE_INSET)
            .liftedAsFarAsTheMessagesFit(
                lift = deckHeightDp + FEEDBACK_DECK_GAP,
                statusBar = WindowInsets.statusBars,
            )
    }
    Box(modifier = place) {
        content()
    }
}

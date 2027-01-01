// The bar that marks the current song's row (D36, D115): a 4 dp strip in the primary role on the row's start edge.
// The Search result row and the track list draw the same bar, so it lives in one composable both can call.

// What:     `package dev.monochromatic.musicplayer` places the bar beside the row composables that draw it.
// Why:      The Search result row and the track list share the bar without one importing the other.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer

// What:     `import androidx.compose.foundation.background` paints the bar's node with one color.
// Why:      The bar is a flat accent role over the full height of its node, so a background fill is the whole styling.
//
// In TS you'd write (pseudocode):
// ```ts
// import { background } from "compose/foundation";
// ```
import androidx.compose.foundation.background

// What:     `import androidx.compose.foundation.layout.Box` stacks children over one region.
// Why:      The outer box covers the row, and the inner box is the 4 dp wide bar at its start edge.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Box } from "compose/foundation/layout";
// ```
import androidx.compose.foundation.layout.Box

// What:     `import androidx.compose.foundation.layout.BoxScope` is the receiver a child of a `Box` composes in.
// Why:      Only inside a `Box` can the bar take its parent's measured size with `matchParentSize`, so the row's
//           height comes from its layout instead of a repeated constant.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { BoxScope } from "compose/foundation/layout";
// ```
import androidx.compose.foundation.layout.BoxScope

// What:     `import androidx.compose.foundation.layout.fillMaxHeight` stretches the bar to its box's full height.
// Why:      The mark stands for the whole row, top to bottom, whatever the row's text makes the height.
//
// In TS you'd write (pseudocode):
// ```ts
// import { fillMaxHeight } from "compose/foundation/layout";
// ```
import androidx.compose.foundation.layout.fillMaxHeight

// What:     `import androidx.compose.foundation.layout.width` fixes the bar's thickness.
// Why:      D36 gives the bar a 4 dp width, which its node measures so tests can read it back.
//
// In TS you'd write (pseudocode):
// ```ts
// import { width } from "compose/foundation/layout";
// ```
import androidx.compose.foundation.layout.width

// What:     `import androidx.compose.material3.MaterialTheme` reads the theme's color roles.
// Why:      The bar takes the primary role, so it follows light, dark and every root color (D108).
//
// In TS you'd write (pseudocode):
// ```ts
// import { theme } from "material3";
// ```
import androidx.compose.material3.MaterialTheme

// What:     `import androidx.compose.runtime.Composable` marks a function that draws UI.
// Why:      The bar reads the theme while composing, so the caller places it as an ordinary composable.
//
// In TS you'd write (pseudocode):
// ```ts
// type Component = () => JSX.Element;
// ```
import androidx.compose.runtime.Composable

// What:     `import androidx.compose.ui.Alignment` places the bar against the box's start edge.
// Why:      The bar sits on the row's left edge, not centered in the box it takes the size of.
//
// In TS you'd write (pseudocode):
// ```ts
// // align-items: center; justify-content: flex-start
// ```
import androidx.compose.ui.Alignment

// What:     `import androidx.compose.ui.Modifier` carries the bar's size, fill and test tag.
// Why:      Every Compose layout piece takes a modifier chain.
//
// In TS you'd write (pseudocode):
// ```ts
// type Modifier = Record<string, unknown>;
// ```
import androidx.compose.ui.Modifier

// What:     `import androidx.compose.ui.platform.testTag` names the bar's node for the wiring tests.
// Why:      The tests read the drawn bar's bounds by tag, so a restyle cannot move it unnoticed.
//
// In TS you'd write (pseudocode):
// ```ts
// // data-testid="playingRowBar"
// ```
import androidx.compose.ui.platform.testTag

// What:     `import androidx.compose.ui.unit.Dp` is the type of a density-independent pixel length.
// Why:      The bar's thickness constant is a `Dp` so Compose converts it to pixels of the current display.
//
// In TS you'd write (pseudocode):
// ```ts
// type Dp = number;
// ```
import androidx.compose.ui.unit.Dp

// What:     `import androidx.compose.ui.unit.dp` makes `4.dp` a `Dp` value rather than a bare number.
// Why:      D36 gives the bar a 4 dp thickness, written with the unit so its density conversion is explicit.
//
// In TS you'd write (pseudocode):
// ```ts
// import { dp } from "compose/ui/unit";
// ```
import androidx.compose.ui.unit.dp

/**
 * What:     `internal val PLAYING_ROW_BAR_WIDTH: Dp = 4.dp` is the thickness of the current row's bar.
 * Why:      D36 marks the playing row with a 4 dp bar, and one constant keeps the bar and the tests on that width.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * const PLAYING_ROW_BAR_WIDTH = "4dp";
 * ```
 */
internal val PLAYING_ROW_BAR_WIDTH: Dp = 4.dp

/**
 * What:     `internal const val PLAYING_ROW_BAR_TAG: String = "playingRowBar"` names the bar's node for tests.
 * Why:      The wiring tests measure the drawn bar's width and height by its tag.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * const PLAYING_ROW_BAR_TAG = "playingRowBar";
 * ```
 */
internal const val PLAYING_ROW_BAR_TAG: String = "playingRowBar"

/**
 * What:     `@Composable internal fun BoxScope.playingRowBar()` draws the bar over the row's box.
 *             `BoxScope` is the scope inside a `Box` composable, and `matchParentSize` is the `BoxScope` modifier
 *             that makes a child as large as its parent without adding to the parent's measured size.
 * Why:      The Search result row and the track list mark the current song the same way, and `matchParentSize` gives
 *           the bar the row's measured height without taking width from the title or moving any content.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * function playingRowBar(): JSX.Element {
 *   return <div class="overlay"><div style={{ width: 4, height: "100%", background: theme.primary }} /></div>;
 * }
 * ```
 */
@Composable
internal fun BoxScope.playingRowBar() {
    // What:     `Box(modifier = Modifier.matchParentSize())` covers the enclosing box's measured region and puts its
    //           child on the start edge.
    // Why:      `matchParentSize` lets the bar follow the row's final height without adding to the row's measured size,
    //           and the row's own clip still cuts the bar to a rounded shape when the row has one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // <div style={{ position: "absolute", inset: 0, display: "flex", alignItems: "center" }}>
    // ```
    Box(
        modifier = Modifier.matchParentSize(),
        contentAlignment = Alignment.CenterStart,
    ) {
        // What:     The inner `Box` is the bar node: 4 dp wide, as tall as the box, filled with the primary role.
        // Why:      Its measured bounds are the visible bar, so the test can check the 4 dp width and the full row
        //           height, and its background paints the accent color.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // <div style={{ width: 4, height: "100%", background: "var(--primary)" }} />
        // ```
        Box(
            modifier = Modifier
                .width(PLAYING_ROW_BAR_WIDTH)
                .fillMaxHeight()
                .background(MaterialTheme.colorScheme.primary)
                .testTag(PLAYING_ROW_BAR_TAG),
        )
    }
}

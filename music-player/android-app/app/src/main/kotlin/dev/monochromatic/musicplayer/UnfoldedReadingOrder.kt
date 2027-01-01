// What:     `UnfoldedReadingOrder.kt` holds the reading-order numbers and the modifier every unfolded page puts on its
//           regions so TalkBack reads one region whole before the next.
// Why:      The player, Search and Settings share the same two halves and Compose orders screen-reader traversal by
//           layout geometry unless a region is a traversal group with its own index, so one owner keeps them together.
//
// In TS you'd write (pseudocode):
// ```ts
// export const UNFOLDED_PLAYER_FOLDERS_TRAVERSAL_INDEX = 0; // and the other region indices
// ```

// What:     `package dev.monochromatic.musicplayer` places this helper beside the pages that call it.
// Why:      The pages live in this package, so an `internal` helper here needs no import in any of them.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer

// What:     `import androidx.compose.ui.Modifier` is the chain every composable takes to size and annotate its node.
// Why:      The helper is a modifier extension, so callers add it to the chain they already pass to a pane.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Modifier } from "compose/ui";
// ```
import androidx.compose.ui.Modifier

// What:     `import androidx.compose.ui.semantics.isTraversalGroup` marks a node as one group Android traverses whole.
// Why:      A traversal group keeps TalkBack inside the region until its own items end, before it moves to the next.
//
// In TS you'd write (pseudocode):
// ```ts
// import { isTraversalGroup } from "compose/ui/semantics";
// ```
import androidx.compose.ui.semantics.isTraversalGroup

// What:     `import androidx.compose.ui.semantics.semantics` attaches a semantics block to a layout node.
// Why:      The two reading-order settings live in the semantics configuration of the region's own node.
//
// In TS you'd write (pseudocode):
// ```ts
// import { semantics } from "compose/ui/semantics";
// ```
import androidx.compose.ui.semantics.semantics

// What:     `import androidx.compose.ui.semantics.traversalIndex` is the number Compose sorts nodes by when it tells
//           Android which node comes before and after another.
// Why:      Giving each unfolded region its own index puts the regions in the agreed order whatever the layout does.
//
// In TS you'd write (pseudocode):
// ```ts
// import { traversalIndex } from "compose/ui/semantics";
// ```
import androidx.compose.ui.semantics.traversalIndex

/**
 * What:
 *     `UNFOLDED_PLAYER_FOLDERS_TRAVERSAL_INDEX: Float = 0f` is the reading-order number of the unfolded player's
 *     folder area (D39). `Float` is the 32-bit sibling of `Double`, which Compose semantics uses for this number.
 * Why:
 *     The folder area is read first, before the deck and the track pane; `Float` matches the semantics property's type.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * const UNFOLDED_PLAYER_FOLDERS_TRAVERSAL_INDEX = 0;
 * ```
 */
internal const val UNFOLDED_PLAYER_FOLDERS_TRAVERSAL_INDEX: Float = 0f

/**
 * What:
 *     `UNFOLDED_PLAYER_DECK_TRAVERSAL_INDEX: Float = 1f` is the reading-order number of the unfolded player's
 *     playback deck (D39).
 * Why:
 *     The deck follows the folder area, keeping the two left-pane regions contiguous before the track pane.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * const UNFOLDED_PLAYER_DECK_TRAVERSAL_INDEX = 1;
 * ```
 */
internal const val UNFOLDED_PLAYER_DECK_TRAVERSAL_INDEX: Float = 1f

/**
 * What:
 *     `UNFOLDED_PLAYER_TRACKS_TRAVERSAL_INDEX: Float = 2f` is the reading-order number of the unfolded player's
 *     track pane (D39).
 * Why:
 *     The whole right half, its header included, is read last on the player.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * const UNFOLDED_PLAYER_TRACKS_TRAVERSAL_INDEX = 2;
 * ```
 */
internal const val UNFOLDED_PLAYER_TRACKS_TRAVERSAL_INDEX: Float = 2f

/**
 * What:
 *     `UNFOLDED_PLAYER_MESSAGE_TRAVERSAL_INDEX: Float = 3f` is the reading-order number of a floating message over
 *     the unfolded player.
 * Why:
 *     The message floats over the track pane at the window's end, so its text and Undo action follow the track
 *     pane's own items.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * const UNFOLDED_PLAYER_MESSAGE_TRAVERSAL_INDEX = 3;
 * ```
 */
internal const val UNFOLDED_PLAYER_MESSAGE_TRAVERSAL_INDEX: Float = 3f

/**
 * What:
 *     `UNFOLDED_SEARCH_RESULTS_TRAVERSAL_INDEX: Float = 0f` is the reading-order number of the unfolded Search
 *     page's linear Search region (D76).
 * Why:
 *     Back, the query field, Clear and the results or status are read before anything retained beside them.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * const UNFOLDED_SEARCH_RESULTS_TRAVERSAL_INDEX = 0;
 * ```
 */
internal const val UNFOLDED_SEARCH_RESULTS_TRAVERSAL_INDEX: Float = 0f

/**
 * What:
 *     `UNFOLDED_SEARCH_FOLDER_TRAVERSAL_INDEX: Float = 1f` is the reading-order number of the unfolded Search
 *     page's retained folder region (D76).
 * Why:
 *     Its header, alphabet rail and folder grid follow as one whole after the Search region.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * const UNFOLDED_SEARCH_FOLDER_TRAVERSAL_INDEX = 1;
 * ```
 */
internal const val UNFOLDED_SEARCH_FOLDER_TRAVERSAL_INDEX: Float = 1f

/**
 * What:
 *     `UNFOLDED_SEARCH_DECK_TRAVERSAL_INDEX: Float = 2f` is the reading-order number of the unfolded Search page's
 *     playback deck (D76).
 * Why:
 *     The complete deck follows the retained folder region and ends the page's reading order.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * const UNFOLDED_SEARCH_DECK_TRAVERSAL_INDEX = 2;
 * ```
 */
internal const val UNFOLDED_SEARCH_DECK_TRAVERSAL_INDEX: Float = 2f

/**
 * What:
 *     `UNFOLDED_SETTINGS_LIST_TRAVERSAL_INDEX: Float = 0f` is the reading-order number of the wide Settings page's
 *     left half.
 * Why:
 *     The whole left half, Back, the heading and the settings list, is read before the right half.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * const UNFOLDED_SETTINGS_LIST_TRAVERSAL_INDEX = 0;
 * ```
 */
internal const val UNFOLDED_SETTINGS_LIST_TRAVERSAL_INDEX: Float = 0f

/**
 * What:
 *     `UNFOLDED_SETTINGS_EDITOR_TRAVERSAL_INDEX: Float = 1f` is the reading-order number of the wide Settings
 *     page's right half.
 * Why:
 *     The editor, permissions or licence pane is read after the whole left list, its own heading first.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * const UNFOLDED_SETTINGS_EDITOR_TRAVERSAL_INDEX = 1;
 * ```
 */
internal const val UNFOLDED_SETTINGS_EDITOR_TRAVERSAL_INDEX: Float = 1f

/**
 * What:
 *     `Modifier.unfoldedTraversalRegion(index: Float): Modifier` marks a region as one traversal group placed at
 *     [index] in the unfolded screen's reading order. `Modifier` is the chain of annotations on a Compose node, the
 *     sibling of a plain function call on a widget.
 * Why:
 *     Compose sorts a screen reader's traversal by layout geometry unless a region is a group with an index, so
 *     every unfolded page marks its panes whole and numbers them here; returning `Modifier` keeps the caller's chain.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * const unfoldedTraversalRegion = (modifier: Modifier, index: number): Modifier =>
 *   modifier.semantics({ isTraversalGroup: true, traversalIndex: index });
 * ```
 */
internal fun Modifier.unfoldedTraversalRegion(index: Float): Modifier = semantics {
    isTraversalGroup = true
    traversalIndex = index
}

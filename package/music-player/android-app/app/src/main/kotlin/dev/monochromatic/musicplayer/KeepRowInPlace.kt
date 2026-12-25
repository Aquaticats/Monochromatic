// Keeps one row of the track list where it is when another list takes the shown one's place.

// What:     `package dev.monochromatic.musicplayer` is the namespace of the app's own classes.
// Why:      the track list calls this.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer

// What:     `LazyListState` is where a list that draws only its visible rows stands.
// Why:      it says where the looked-at row is drawn and takes the place to scroll to.
//
// In TS you'd write (pseudocode):
// ```ts
// import { VirtualListHandle } from "react-window";
// ```
import androidx.compose.foundation.lazy.LazyListState

// What:     `@Composable` marks a function that takes part in drawing the screen.
// Why:      the scroll must be asked for during the drawing that brings the new rows.
//
// In TS you'd write (pseudocode):
// ```ts
// // a React hook
// ```
import androidx.compose.runtime.Composable

// What:     `remember` keeps a value from one drawing to the next.
// Why:      each request is answered once.
//
// In TS you'd write (pseudocode):
// ```ts
// import { useRef } from "react";
// ```
import androidx.compose.runtime.remember

// What:     `Snapshot` is Compose's record of which values a drawing read.
// Why:      reading where the list stands here must not redraw the list at every scroll.
//
// In TS you'd write (pseudocode):
// ```ts
// // read a ref, which never re-renders
// ```
import androidx.compose.runtime.snapshots.Snapshot

// What:     `TrackListEntry` is one line of the list: a heading or a track row.
// Why:      the row to keep is found among them.
//
// In TS you'd write (pseudocode):
// ```ts
// import { TrackListEntry } from "./core/TrackListEntries";
// ```
import dev.monochromatic.musicplayer.core.TrackListEntry

// What:     `rowIndexAt` gives the library index of the track row at one place of the list, or null for a heading.
// Why:      the row to keep is named by its library index.
//
// In TS you'd write (pseudocode):
// ```ts
// import { rowIndexAt } from "./core/ListScrollRules";
// ```
import dev.monochromatic.musicplayer.core.rowIndexAt

/**
 * What:
 * reads the request of [LocalKeptInView]. On a new one it finds the first track row drawn before the new [entries]
 * are laid out, and asks the list to draw the requested row at that height.
 * Why:
 * the lines of a list are told apart by their library index, which a longer list gives to other songs.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * function useKeptRow(listState: VirtualListHandle, entries: TrackListEntry[]): void;
 * ```
 */
@Composable
internal fun keepRowInPlace(listState: LazyListState, entries: List<TrackListEntry>) {
    /** The request of the host. */
    val kept: KeptInView? = LocalKeptInView.current
    /** The last request answered; one made before this list was drawn counts as answered. */
    val answered: IntArray = remember { intArrayOf(kept?.turn ?: 0) }
    if (kept == null || kept.turn == answered[0]) {
        return
    }
    answered[0] = kept.turn
    Snapshot.withoutReadObservation {
        /** Where the new list holds the row. */
        val at: Int = entries.indices.firstOrNull { position -> rowIndexAt(entries, position) == kept.row } ?: -1
        if (at >= 0) {
            /** Height of the first track row still drawn from the old list, from the top of the list. */
            val height: Int = listState.layoutInfo.visibleItemsInfo
                .firstOrNull { item -> (item.key as? String)?.startsWith("row-") == true }
                ?.offset ?: 0
            listState.requestScrollToItem(index = at, scrollOffset = -height)
        }
    }
}

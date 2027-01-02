// What:     `package dev.monochromatic.musicplayer` places the song menu and File details beside the whole window.
// Why:      Android's own popup and dialog windows around the generated parts keep Back, a tap outside, the
//           screen reader, the row chords and the row anchor they give today over the generated window.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer

// What:     `androidx.compose.runtime.Composable` and `remember` mark and keep this overlay part.
// Why:      The menu's action list is remembered while the menu stands and rebuilt when its trash row changes.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Composable, remember } from 'compose/runtime';
// ```
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember

// What:     `androidx.compose.ui.unit.Dp` expresses the menu's start inset.
// Why:      The host computes the inset for the cover or the inner panes and the popup takes the same unit.
//
// In TS you'd write (pseudocode):
// ```ts
// // Built in: numbers are already density-independent units.
// ```
import androidx.compose.ui.unit.Dp

// What:     Imports from `dev.monochromatic.musicplayer.core` bring the menu model, placement record and measure.
// Why:      The overlay passes the one action table and the current measure to the popup and dialog hosts.
//
// In TS you'd write (pseudocode):
// ```ts
// import { CreaseState, MenuAnchorRect, TrackMenuAction, TrackMeasure, measureDetailsValue, trackFileNameOf,
//   trackMenuActionsFor } from 'core';
// ```
import dev.monochromatic.musicplayer.core.CreaseState
import dev.monochromatic.musicplayer.core.MenuAnchorRect
import dev.monochromatic.musicplayer.core.TrackMenuAction
import dev.monochromatic.musicplayer.core.TrackMeasure
import dev.monochromatic.musicplayer.core.measureDetailsValue
import dev.monochromatic.musicplayer.core.trackFileNameOf
import dev.monochromatic.musicplayer.core.trackMenuActionsFor

// What:     `fun wholeWindowSongMenuAndFileDetails(...)` draws the song menu and File details over the whole window.
// Why:      The host keeps the menu target, the row bounds and the inspected track; this part opens Android's popup
//           and dialog around the generated TrackMenu and FileDetailsDialog with the same listener behaviour as the
//           hand-written pages, and keeps each a window of its own for Back and a screen reader.
//
// In TS you'd write (pseudocode):
// ```ts
// function wholeWindowSongMenuAndFileDetails(menuTarget, menuAnchor, includeTrash, menuMeasure, menuStartInset,
//   detailsTrack, detailsMeasure, crease, onMenuSelect, onMenuDismiss, onDetailsDismiss) { /* popup + dialog */ }
// ```
/** Draws the open song menu and File details over the generated window and reports their choices and dismissals. */
@Composable
internal fun wholeWindowSongMenuAndFileDetails(
    // Track whose menu is open, or null when no menu stands.
    menuTarget: TrackMenuTarget?,
    // Window-space bounds of the row that opened the menu, or null when no row reported them.
    menuAnchor: MenuAnchorRect?,
    // Whether the Move to trash row is offered for this song.
    includeTrash: Boolean,
    // Current measure of the menu's song, whose value the File details row shows.
    menuMeasure: TrackMeasure?,
    // Start inset of the menu heading, rows and dividers on the cover or the inner panes.
    menuStartInset: Dp,
    // Track whose File details dialog is open, or null when none is.
    detailsTrack: Track?,
    // Current measure of the inspected track, shown in File details.
    detailsMeasure: TrackMeasure?,
    // The window's fold report, passed through to File details.
    crease: CreaseState,
    // Runs the chosen menu action on the track the menu was opened on.
    onMenuSelect: (TrackMenuAction, TrackMenuTarget) -> Unit,
    // Closes the menu without choosing an action.
    onMenuDismiss: () -> Unit,
    // Closes File details.
    onDetailsDismiss: () -> Unit,
) {
    CompositionTestHook.record("wholeWindowSongMenuAndFileDetails")
    /** Open menu's track, read once so the popup's callbacks keep the same target. */
    val openTarget: TrackMenuTarget? = menuTarget
    if (openTarget != null) {
        /** Actions offered for the open menu's song, in display order. */
        val actions: List<TrackMenuAction> = remember(includeTrash) {
            trackMenuActionsFor(includeTrash = includeTrash)
        }
        trackMenuPopup(
            actions = actions,
            title = trackFileNameOf(openTarget.track.displayPath),
            detailsValue = measureDetailsValue(menuMeasure),
            anchor = menuAnchor ?: MenuAnchorRect(left = 0, top = 0, right = 0, bottom = 0),
            startInset = menuStartInset,
            onSelect = { action -> onMenuSelect(action, openTarget) },
            onDismiss = onMenuDismiss,
        )
    }
    if (detailsTrack != null) {
        fileDetailsDialog(
            track = detailsTrack,
            measure = detailsMeasure,
            crease = crease,
            onDismiss = onDetailsDismiss,
        )
    }
}

// What:     `package dev.monochromatic.musicplayer` places the window's song list beside the host that calls it.
// Why:      The songs stand in the app's own lazy list, which the window asks for (D214).
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer

// What:     Imports name Compose's parts, the app's own models and the records the generated window reads.
// Why:      This part of the window turns the first two into the third.
//
// In TS you'd write (pseudocode):
// ```ts
// import { useEffect } from 'react';
// import { AppWindowState } from './generated';
// ```
import androidx.compose.foundation.layout.Box
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.derivedStateOf
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import dev.monochromatic.musicplayer.core.PaneClearance
import dev.monochromatic.musicplayer.core.PlayerContentModel
import dev.monochromatic.musicplayer.core.TrackListEntry
import dev.monochromatic.musicplayer.core.TrackRowLineSource
import dev.monochromatic.musicplayer.generated.S_TrackListRow
import dev.monochromatic.musicplayer.generated.TrackListPaneApp
import dev.monochromatic.musicplayer.generated.TrackListPaneState
import kotlinx.coroutines.delay

// What:     `internal class WholeWindowTrackList : TrackListPaneApp` draws the songs where the window asks for them.
// Why:      `TrackListPaneApp` is the interface the generator writes for a part the app draws itself.
//
// In TS you'd write (pseudocode):
// ```ts
// class WholeWindowTrackList implements TrackListPaneApp {
//   entries: TrackListEntry[] = [];
//   TrackListPane(state, modifier) { ... }
// }
// ```
/** The song list the app draws inside the generated window. */
internal class WholeWindowTrackList : TrackListPaneApp {
    /** Rows and headings of the open folder, in playing order. */
    var entries: List<TrackListEntry> by mutableStateOf(emptyList())

    /** Source of each row's supporting line, swapped with [entries] so a folder change composes no old row. */
    var rowLines: TrackRowLineSource? by mutableStateOf(null)

    /** Draws the song list where the window has its place for it, or an empty box while that place is hidden. */
    @Composable
    override fun TrackListPane(state: TrackListPaneState, modifier: Modifier) {
        CompositionTestHook.record("WholeWindowTrackList")
        /** Whether the list stands in the layout on screen. */
        val active: Boolean by remember(state) { derivedStateOf { state.active.value } }
        if (!active) {
            Box(modifier)
            return
        }
        /** Text clearance of the list at the fold. */
        val startClearance: Float by remember(state) { derivedStateOf { state.startClearance.value } }
        /** Room the list keeps at its foot for the round button. */
        val bottomInset: Float by remember(state) { derivedStateOf { state.bottomInset.value } }
        /** One and the same function for as long as the list stands, so that a redraw never ends a press on a row. */
        val onPlay: (Int) -> Unit = remember(state) { { index -> state.play.f?.invoke(index) } }
        appDrawnInsideGenerated {
            paneClearanceProvider(clearance = PaneClearance(startDp = startClearance, endDp = 0f)) {
                CompositionLocalProvider(
                    LocalTrackRowLines provides rowLines,
                    LocalPaneFootClearance provides bottomInset.dp,
                ) {
                    trackListPane(
                        entries = entries,
                        onPlay = onPlay,
                        modifier = modifier,
                    )
                }
            }
        }
    }
}

// What:     `private fun slintRowsOf(entries)` turns the app's page rows into the shared track-row records.
// Why:      The window's public track-rows property speaks the shared Slint struct.
//
// In TS you'd write (pseudocode):
// ```ts
// function slintRowsOf(entries: TrackListEntry[]): S_TrackListRow[] { /* map rows and headers */ }
// ```
/** Returns the shared record of each entry: a track row with its index, or a subfolder header. */
private fun slintRowsOf(entries: List<TrackListEntry>): List<S_TrackListRow> = entries.map { entry ->
    when (entry) {
        is TrackListEntry.RowEntry -> S_TrackListRow(
            kind = 0,
            title = entry.row.title,
            supporting = entry.row.supportingLine.orEmpty(),
            current = entry.row.isCurrent,
            index = entry.row.indexInLibrary,
        )
        is TrackListEntry.HeaderEntry -> S_TrackListRow(
            kind = 1,
            title = entry.name,
            supporting = if (entry.trackCount == 1) "1 track" else "${entry.trackCount} tracks",
            current = false,
            index = -1,
        )
    }
}

// What:     `fun wholeWindowTracks(window, model, currentIndex, trackName, actions)` hands the songs over and takes
//           the press on one.
// Why:      The window needs the rows too, for what stands round the list.
//
// In TS you'd write (pseudocode):
// ```ts
// function wholeWindowTracks(window, model, currentIndex, trackName, actions): void {
//   useEffect(() => { /* write each property that differs */ });
// }
// ```
/** Hands the songs of [model] to [window] and sends a press on a song to the host. */
@Composable
internal fun wholeWindowTracks(
    // The generated window.
    window: WholeWindow,
    // Everything the player page draws.
    model: PlayerContentModel,
    // Place of the playing song in the whole library, or null.
    currentIndex: Int?,
    // Address of the playing song, or an empty text.
    trackName: String,
    // What the host does for the player page's own buttons.
    actions: PlayerContentActions,
    // Source of each row's supporting line, or null when the entries carry their own.
    rowLines: TrackRowLineSource? = null,
) {
    CompositionTestHook.record("wholeWindowTracks")
    handToWindow("tracks") {
        window.trackList.entries = model.entries
        window.trackList.rowLines = rowLines
        window.state.trackRows.setIfChanged(slintRowsOf(model.entries))
        window.state.libraryAvailable.setIfChanged(true)
        window.state.currentIndex.setIfChanged(currentIndex ?: -1)
        window.state.trackName.setIfChanged(trackName)
        window.state.selectIndex.f = { index -> actions.onPlay(index) }
    }
}

// What:     `openingLongEnoughToShow(openingIndex)` answers the song that opens once it has taken a while.
// Why:      A song that opens at once should not flash a circle in its row.
//
// In TS you'd write (pseudocode):
// ```ts
// function useOpeningLongEnoughToShow(index: number | null): number | null {
//   useEffect(() => later(() => setWaited(index)), [index]);
//   return waited === index ? waited : null;
// }
// ```
/** Returns [openingIndex] when that song has been opening for [LOADING_NOTICE_DELAY_MS], else null. */
@Composable
internal fun openingLongEnoughToShow(openingIndex: Int?): Int? {
    /** Row whose open has lasted long enough to be worth showing. */
    var waitedFor: Int? by remember { mutableStateOf(null) }
    LaunchedEffect(openingIndex) {
        waitedFor = null
        if (openingIndex != null) {
            delay(LOADING_NOTICE_DELAY_MS)
            waitedFor = openingIndex
        }
    }
    return waitedFor?.takeIf { row -> row == openingIndex }
}

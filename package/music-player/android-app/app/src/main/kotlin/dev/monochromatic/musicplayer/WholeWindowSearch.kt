// What:     `package dev.monochromatic.musicplayer` places the window's Search page beside the host that calls it.
// Why:      The host asks the index; the window shows the question and its answer.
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
import androidx.compose.runtime.Composable
import androidx.compose.runtime.SideEffect

// What:     `fun wholeWindowSearch(window, query, onQueryChange)` hands the query over and takes each edit.
// Why:      The host keeps the query in saved state.
//
// In TS you'd write (pseudocode):
// ```ts
// function wholeWindowSearch(window, query, onQueryChange): void { useEffect(() => { /* write each property that differs */ }); }
// ```
/** Hands the query to [window] and sends its edits to the host. */
@Composable
internal fun wholeWindowSearch(
    // The generated window.
    window: WholeWindow,
    // The words the host searches for.
    query: String,
    // Takes each edit of the query.
    onQueryChange: (String) -> Unit,
) {
    SideEffect {
        window.state.searchQuery.setIfChanged(query)
        window.state.searchQueryEdited.f = { text -> onQueryChange(text) }
        window.state.searchClear.f = { onQueryChange("") }
    }
}

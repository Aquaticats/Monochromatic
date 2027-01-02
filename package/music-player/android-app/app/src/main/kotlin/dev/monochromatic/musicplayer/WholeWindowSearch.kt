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
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.runtime.withFrameNanos
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.LocalWindowInfo
import dev.monochromatic.musicplayer.core.SEARCH_BACK_LABEL
import dev.monochromatic.musicplayer.core.SEARCH_CLEAR_LABEL
import dev.monochromatic.musicplayer.core.SEARCH_ROW_ICON_SLOT_DP
import dev.monochromatic.musicplayer.core.SearchResult
import dev.monochromatic.musicplayer.core.playingResultId
import dev.monochromatic.musicplayer.generated.AppWindowState
import dev.monochromatic.musicplayer.generated.SearchPageState

// What:     `fun wholeWindowSearch(...)` hands the query and the results over and takes each edit and choice.
// Why:      The host keeps the query, the index answers it, and the window draws both.
//
// In TS you'd write (pseudocode):
// ```ts
// function wholeWindowSearch(props): void {
//   useEffect(() => { /* write each property that differs */ });
//   if (props.open) useOpenSearch(props);
// }
// ```
/**
 * Connects the Search page of [window] with the host.
 *
 * @param window the generated window
 * @param open whether the window shows Search now
 * @param searchHost the service that answers a query, or null before there is one
 * @param query words the host searches for
 * @param playingUri address of the song playing now, or null
 * @param playing whether that song plays
 * @param autoPlayOnSelect whether choosing another song also starts it
 * @param onQueryChange takes each edit of the query
 * @param onBack leaves Search by its own button
 * @param onOpenResult opens one result
 * @param onVisibleResultRows receives the places of the results in view
 */
@Composable
internal fun wholeWindowSearch(
    window: WholeWindow,
    open: Boolean,
    searchHost: SearchHost?,
    query: String,
    playingUri: String?,
    playing: Boolean,
    autoPlayOnSelect: Boolean,
    onQueryChange: (String) -> Unit,
    onBack: () -> Unit,
    onOpenResult: (SearchResult) -> Unit,
    onVisibleResultRows: (List<Int>) -> Unit,
) {
    CompositionTestHook.record("wholeWindowSearch")
    /** Whether leaving Search asked for the keyboard to go back to the button that opened it (D79). */
    val searchButton: SearchButtonFocusHolder? = HostKeyLocalSearchButtonFocus.current
    // What:     `var returnFocusPending` holds the ask until the returning header has laid its Search button out.
    // Why:      The header row exists only on the player page, so returning from Search makes a new button, and it
    //           waits one frame to be laid out before its focus stop can take the keyboard.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [returnFocusPending, setReturnFocusPending] = useState(false);
    // ```
    /** True while returning from Search waits a frame to focus the returning header's Search button. */
    var returnFocusPending: Boolean by remember { mutableStateOf(false) }
    // What:     `LaunchedEffect(returnFocusPending, open)` runs the focus ask after one frame once the player shows.
    // Why:      The generated header composes and lays its button out during the return, so the ask waits a frame.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // useEffect(() => {
    //   if (returnFocusPending && !open) {
    //     requestAnimationFrame(() => { stop?.focus(); setReturnFocusPending(false); });
    //   }
    // }, [returnFocusPending, open]);
    // ```
    LaunchedEffect(returnFocusPending, open) {
        if (returnFocusPending && !open) {
            withFrameNanos { }
            window.state.scope_AppWindow_headerActionsState?.scope_HeaderActions_iconTargetState?.stop?.focus()
            returnFocusPending = false
        }
    }
    handToWindow("searchCallbacks") {
        window.state.returnedToPlayer.f = {
            if (searchButton?.returnRequested == true) {
                searchButton.returnRequested = false
                returnFocusPending = true
            }
        }
        window.state.searchQuery.setIfChanged(query)
        window.state.searchQueryEdited.f = { text -> onQueryChange(text) }
        window.state.searchClear.f = { onQueryChange("") }
        window.state.closeSearch.f = { onBack() }
    }
    if (!open) {
        return
    }
    /** What the index answers in this visit. */
    val visit: SearchVisit = searchVisit(searchHost = searchHost, query = query)
    /** Rows and words of that answer at the page's width. */
    val content: SearchPageContent = searchPageContent(
        state = visit.state,
        complete = visit.complete,
        currentTrackIndex = playingResultId(visit.state, playingUri),
        isPlaying = playing,
        autoPlayOnSelect = autoPlayOnSelect,
        textWidthPx = searchTextWidthPx(window.state),
    )
    /** Remembers the words the mark among the results was last put back for. */
    val marked: SearchRingOwner = remember { SearchRingOwner() }
    /** The page's own state, which the window makes one frame after Search opens. */
    val page: SearchPageState? = openedSearchPage(window)
    handToWindow("searchRows") {
        window.state.searchRows.setIfChanged(content.rows)
        window.state.searchStatusTitle.setIfChanged(content.statusTitle)
        window.state.searchStatusDetail.setIfChanged(content.statusDetail)
        if (content.rows.isEmpty()) {
            window.state.searchRing.setIfChanged(-1)
        } else if (marked.query != query) {
            marked.query = query
            window.state.searchRing.setIfChanged(0)
        }
        window.state.searchOpen.f = { position -> content.results.getOrNull(position)?.let(onOpenResult) }
        window.previewKey = { event ->
            page?.field?.hasFocus?.value == true && searchKeyMovesTheRing(
                event = event,
                content = content,
                ring = window.state.searchRing.value,
                onRing = { ring -> window.state.searchRing.value = ring },
                onOpenResult = onOpenResult,
            )
        }
    }
    DisposableEffect(window) {
        onDispose { window.previewKey = null }
    }
    /** Where the person typed, kept through a recreation. */
    val caret: SearchCaret = rememberSearchCaret(query)
    if (page != null) {
        handToWindow("searchRowShape") { page.takeRowShape(content) }
        LaunchedEffect(page) {
            page.backStop.spokenName.setIfChanged(SEARCH_BACK_LABEL)
            page.clearStop.spokenName.setIfChanged(SEARCH_CLEAR_LABEL)
            caret.place(page = page, query = query)
        }
        searchPageBehaviour(
            page = page,
            content = content,
            compact = page.compact.value,
            caret = caret,
            onVisibleResultRows = onVisibleResultRows,
        )
    }
}

// What:     `openedSearchPage(window)` waits frame by frame for the state the window makes for the page.
// Why:      The window makes that state while it draws the page for the first time, which tells nobody.
//
// In TS you'd write (pseudocode):
// ```ts
// function useOpenedSearchPage(window): SearchPageState | null {
//   const [page, setPage] = useState(null);
//   useEffect(() => waitForPage(window).then(setPage), []);
//   return page;
// }
// ```
/** Returns the state of the page that [window] shows, or null until the window has made it. */
@Composable
private fun openedSearchPage(window: WholeWindow): SearchPageState? {
    /** The state found, or null while it is not there. */
    var page: SearchPageState? by remember(window) { mutableStateOf(null) }
    LaunchedEffect(window) {
        while (page == null) {
            withFrameNanos { }
            page = window.state.scope_AppWindow_searchPageState
        }
    }
    return page
}

// What:     `searchTextWidthPx(state)` is the room one line of a result has, in physical pixels.
// Why:      Names are broken into lines before they are drawn, at the width `app_window.slint` gives the page: the
//           right pane of a wide window, or all of a narrow one.
//
// In TS you'd write (pseudocode):
// ```ts
// const searchTextWidthPx = (s: AppWindowState): number =>
//   Math.max(1, Math.trunc((pageWidth(s) - start(s) - edge - icon) * density));
// ```
/** Returns the width of a result's text in the window of [state]. */
@Composable
private fun searchTextWidthPx(state: AppWindowState): Int {
    /** Whether the window shows two panes. */
    val wide: Boolean = state.unfolded.value
    /** Width of the window, which Android knows before the first layout. */
    val windowWidth: Float =
        state.assignedWidth.takeIf { width -> width > 0f } ?: LocalWindowInfo.current.containerDpSize.width.value
    /** Width of the page. */
    val pageWidth: Float = if (wide) windowWidth - state.paneSplitX.value else windowWidth
    /** Where the text of the page starts. */
    val start: Float = if (wide) maxOf(SEARCH_EDGE_INSET.value, state.paneClearance.value) else SEARCH_EDGE_INSET.value
    return ((pageWidth - start - SEARCH_EDGE_INSET.value - SEARCH_ROW_ICON_SLOT_DP) * LocalDensity.current.density)
        .toInt()
        .coerceAtLeast(1)
}

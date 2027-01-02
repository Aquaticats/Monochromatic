// What the Search page does beside its drawing: where its caret stands, who has the keyboard, which rows are in view
// and what the arrow keys do. The page in its own frame and the page inside the generated window share it.

// What:     `package dev.monochromatic.musicplayer` places the page's behaviour beside the two hosts that call it.
// Why:      Both hosts use one copy, so Search works the same in either.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer

// What:     Imports name Compose's effects and key events, the app's Search models and the generated page's state.
// Why:      The effects connect the last one with the first two.
//
// In TS you'd write (pseudocode):
// ```ts
// import { useEffect, useState } from 'react';
// import { SearchPageState } from './generated';
// ```
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.MutableIntState
import androidx.compose.runtime.MutableState
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.snapshotFlow
import androidx.compose.ui.input.key.Key
import androidx.compose.ui.input.key.KeyEvent
import androidx.compose.ui.input.key.KeyEventType
import androidx.compose.ui.input.key.isAltPressed
import androidx.compose.ui.input.key.isCtrlPressed
import androidx.compose.ui.input.key.isMetaPressed
import androidx.compose.ui.input.key.key
import androidx.compose.ui.input.key.type
import androidx.compose.ui.platform.LocalSoftwareKeyboardController
import dev.monochromatic.musicplayer.core.SEARCH_RESULT_VERTICAL_PADDING_DP
import dev.monochromatic.musicplayer.core.SearchAnswer
import dev.monochromatic.musicplayer.core.SearchResult
import dev.monochromatic.musicplayer.core.SearchState
import dev.monochromatic.musicplayer.core.searchStateFor
import dev.monochromatic.musicplayer.core.searchVisibleRowIndices
import dev.monochromatic.musicplayer.generated.Focus
import dev.monochromatic.musicplayer.generated.SearchPageState
import kotlinx.coroutines.flow.distinctUntilChanged

/** What Search answers in one visit of its page. */
internal data class SearchVisit(
    /** What the page shows for the words. */
    val state: SearchState,
    /** Whether every song of the library was searched. */
    val complete: Boolean,
)

// What:     `@Composable fun searchVisit(searchHost, query)` begins a visit and asks for the words each time they
//           change.
// Why:      Opening Search starts a fresh visit, and the newest answer keeps the page current as songs are found
//           (D111).
//
// In TS you'd write (pseudocode):
// ```ts
// function useSearchVisit(host, query): SearchVisit {
//   useEffect(() => host?.beginVisit(), [host]);
//   useEffect(() => host?.ask(query), [host, query]);
//   return ...;
// }
// ```
/** Returns what [searchHost] answers for [query] while the page is open. */
@Composable
internal fun searchVisit(searchHost: SearchHost?, query: String): SearchVisit {
    LaunchedEffect(searchHost) { searchHost?.beginVisit() }
    LaunchedEffect(searchHost, query) { searchHost?.ask(query) }
    /** Newest answer of this visit. */
    val answer: SearchAnswer? = searchHost?.shownAnswer
    return SearchVisit(
        state = searchStateFor(query = query, answer = answer, hasService = searchHost != null),
        complete = answer?.complete ?: true,
    )
}

// What:     `internal class SearchCaret(...)` holds the words, the caret and the other end of the selection.
// Why:      Android may destroy and make the screen again; the person then goes on typing where they were.
//
// In TS you'd write (pseudocode):
// ```ts
// class SearchCaret { query: string; cursor: number; anchor: number; known: boolean; }
// ```
/** Where the person typed, in bytes of the words, as the generated field counts. */
internal class SearchCaret(
    private val query: MutableState<String>,
    private val cursor: MutableIntState,
    private val anchor: MutableIntState,
    private val known: MutableState<Boolean>,
) {
    /** Puts [query] into the field of [page], with the kept caret when it belongs to these words, else at their end. */
    fun place(page: SearchPageState, query: String) {
        if (page.field.text.value != query) {
            page.field.text.set(query)
        }
        if (known.value && this.query.value == query) {
            page.field.setSelectionOffsets(anchor = anchor.intValue, focus = cursor.intValue)
        } else {
            /** Number of bytes of the words, which is the place behind the last of them. */
            val end: Int = query.encodeToByteArray().size
            page.field.setSelectionOffsets(anchor = end, focus = end)
        }
    }

    /** Keeps what the field of a page holds now. */
    fun keep(text: String, cursorByte: Int, anchorByte: Int) {
        query.value = text
        cursor.intValue = cursorByte
        anchor.intValue = anchorByte
        known.value = true
    }
}

// What:     `rememberSaveable { ... }` keeps a value through a recreation of the screen, `remember` only while it
//           stands.
// Why:      The four values are saved by the system, and the class round them is made again.
//
// In TS you'd write (pseudocode):
// ```ts
// function useSearchCaret(query: string): SearchCaret { return useMemo(() => new SearchCaret(...savedStates), []); }
// ```
/** Returns the caret kept for the page, which starts unknown with the words [query]. */
@Composable
internal fun rememberSearchCaret(query: String): SearchCaret {
    /** Words the kept caret belongs to. */
    val words: MutableState<String> = rememberSaveable { mutableStateOf(query) }
    /** Byte before which the caret stands. */
    val cursor: MutableIntState = rememberSaveable { mutableIntStateOf(0) }
    /** Byte at the other end of the selection. */
    val anchor: MutableIntState = rememberSaveable { mutableIntStateOf(0) }
    /** Whether a caret was ever kept. */
    val known: MutableState<Boolean> = rememberSaveable { mutableStateOf(false) }
    return remember { SearchCaret(query = words, cursor = cursor, anchor = anchor, known = known) }
}

// What:     `@Composable fun searchPageBehaviour(...)` starts the page's effects and stops them when the page goes.
// Why:      The host needs to know who has the keyboard and which songs are in view, and the field needs the focus.
//
// In TS you'd write (pseudocode):
// ```ts
// function useSearchPageBehaviour(props): void { useEffect(() => subscribe(props.page), [props.page]); }
// ```
/**
 * Connects an open Search page with the host.
 *
 * @param page state of the generated page
 * @param content rows the page draws
 * @param compact whether the page covers a narrow window
 * @param caret where the person typed before the screen was made again
 * @param onVisibleResultRows receives the places of the results in view
 */
@Composable
internal fun searchPageBehaviour(
    page: SearchPageState,
    content: SearchPageContent,
    compact: Boolean,
    caret: SearchCaret,
    onVisibleResultRows: (List<Int>) -> Unit,
) {
    /** Software keyboard controller, or null when the platform offers none. */
    val keyboard = LocalSoftwareKeyboardController.current
    /** Port the host's Search shortcut presses. */
    val shortcutPort: SearchFocusPort = HostKeyLocalSearchFocus.current
    /** Callback the host reads the query field's focus from. */
    val reportFieldFocus: (Boolean) -> Unit = HostKeyLocalSearchField.current
    /** Latest visible-row reporter, so a recomposition does not restart the scroll observer. */
    val latestReportRows = rememberUpdatedState(onVisibleResultRows)
    // Report the field's focus so the host knows whether the query field keeps the keyboard (D63).
    DisposableEffect(page, reportFieldFocus) {
        onDispose { reportFieldFocus(false) }
    }
    LaunchedEffect(page) {
        snapshotFlow { page.field.hasFocus.value }.collect { focused -> reportFieldFocus(focused) }
    }
    // Save the query's caret so an activity recreation keeps the place the person typed at.
    LaunchedEffect(page) {
        snapshotFlow {
            Triple(
                page.field.text.value,
                page.field.cursorPositionByteOffset.value,
                page.field.anchorPositionByteOffset.value,
            )
        }.collect { (text, cursor, anchor) -> caret.keep(text = text, cursorByte = cursor, anchorByte = anchor) }
    }
    // The Search shortcut puts the caret at the end and focuses the field in its own event (D126).
    DisposableEffect(page, shortcutPort, keyboard) {
        /** What the Search shortcut does while this page is open. */
        val onShortcut: () -> Unit = {
            /** Byte count of the committed query, the caret position at its end. */
            val end: Int = page.field.text.value.encodeToByteArray().size
            page.field.setSelectionOffsets(anchor = end, focus = end)
            page.field.focus()
            keyboard?.show()
        }
        shortcutPort.onShortcut = onShortcut
        onDispose {
            if (shortcutPort.onShortcut === onShortcut) {
                shortcutPort.onShortcut = null
            }
        }
    }
    // Focus the field whenever the page opens or changes panel (D63, D75).
    LaunchedEffect(page, compact) {
        page.field.focus()
        keyboard?.show()
    }
    // Report the rows the list shows, so the native gain actor prefetches the tracks on screen.
    LaunchedEffect(page, content) {
        snapshotFlow {
            searchVisibleRowIndices(
                scrollY = page.scrollY.value,
                viewportHeight = page.results.visibleHeight.value,
                rowHeights = content.rowHeights,
            )
        }.distinctUntilChanged().collect { visible -> latestReportRows.value(visible) }
    }
}

// What:     `fun searchKeyMovesTheRing(...)` returns true when the key was for the list of results.
// Why:      The field keeps the keyboard while Up and Down choose a result and Enter opens it (D106, D217).
//
// In TS you'd write (pseudocode):
// ```ts
// function searchKeyMovesTheRing(props): boolean {
//   switch (props.event.key) { case 'ArrowDown': props.onRing(next); return true; } return false;
// }
// ```
/**
 * Moves the mark among the results or opens the marked one.
 *
 * @param event key the person pressed
 * @param content rows the page draws
 * @param ring place of the marked result, or -1 when none is
 * @param onRing receives the place to mark
 * @param onOpenResult opens one result
 */
internal fun searchKeyMovesTheRing(
    event: KeyEvent,
    content: SearchPageContent,
    ring: Int,
    onRing: (Int) -> Unit,
    onOpenResult: (SearchResult) -> Unit,
): Boolean {
    if (event.type != KeyEventType.KeyDown || content.rows.isEmpty()) {
        return false
    }
    if (event.isCtrlPressed || event.isAltPressed || event.isMetaPressed) {
        return false
    }
    when (event.key) {
        Key.DirectionDown -> onRing(if (ring < 0) 0 else (ring + 1).coerceAtMost(content.rows.lastIndex))
        Key.DirectionUp -> onRing(if (ring < 0) 0 else (ring - 1).coerceAtLeast(0))
        Key.Enter, Key.NumPadEnter -> {
            /** Result the mark is on, or none. */
            val marked: SearchResult = content.results.getOrNull(ring) ?: return false
            onOpenResult(marked)
            return true
        }
        else -> return false
    }
    Focus.ringVisible.value = true
    return true
}

// What:     `fun SearchPageState.takeRowShape(content)` adds a function to the generated page's state. `setIfChanged`
//           writes only a value that differs, so an unchanged page is not drawn again.
// Why:      The page in its own frame and the page inside the generated window draw rows of the same height, and in a
//           language read from the right both put the playing bar on that side.
//
// In TS you'd write (pseudocode):
// ```ts
// function takeRowShape(page: SearchPageState, content: SearchPageContent): void {
//   page.titleLineHeight = content.titleLineHeight;
// }
// ```
/** Gives the page the line heights, the padding and the reading direction of [content]. */
internal fun SearchPageState.takeRowShape(content: SearchPageContent) {
    titleLineHeight.setIfChanged(content.titleLineHeight)
    folderLineHeight.setIfChanged(content.folderLineHeight)
    rowVerticalPadding.setIfChanged(SEARCH_RESULT_VERTICAL_PADDING_DP)
    rightToLeft.setIfChanged(content.rightToLeft)
}

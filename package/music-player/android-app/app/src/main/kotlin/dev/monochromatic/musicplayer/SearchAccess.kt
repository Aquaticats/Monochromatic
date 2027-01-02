// The Android side of the generated Search page: builds its rows from the shared Search state, answers its callbacks
// from the player host, keeps its state across a fold change and a recreation, and carries the Android frame around it.

package dev.monochromatic.musicplayer

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.asPaddingValues
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.ime
import androidx.compose.foundation.layout.imePadding
import androidx.compose.foundation.layout.navigationBars
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.statusBars
import androidx.compose.foundation.layout.union
import androidx.compose.foundation.layout.windowInsetsTopHeight
import androidx.compose.material3.MaterialTheme
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.compositionLocalOf
import androidx.compose.runtime.ProvidableCompositionLocal
import androidx.compose.runtime.SideEffect
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.input.InputMode
import androidx.compose.ui.input.key.key
import androidx.compose.ui.input.key.onPreviewKeyEvent
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.LocalLayoutDirection
import androidx.compose.ui.platform.LocalInputModeManager
import androidx.compose.ui.text.AnnotatedString
import androidx.compose.ui.text.TextMeasurer
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.rememberTextMeasurer
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.Constraints
import androidx.compose.ui.unit.Density
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.LayoutDirection
import androidx.compose.ui.unit.TextUnit
import androidx.compose.ui.unit.dp
import dev.monochromatic.musicplayer.core.CreaseState
import dev.monochromatic.musicplayer.core.SEARCH_BACK_LABEL
import dev.monochromatic.musicplayer.core.SEARCH_CLEAR_LABEL
import dev.monochromatic.musicplayer.core.SEARCH_FOLDER_LINE_HEIGHT_DP
import dev.monochromatic.musicplayer.core.SEARCH_RESULT_VERTICAL_PADDING_DP
import dev.monochromatic.musicplayer.core.SEARCH_ROW_ICON_SLOT_DP
import dev.monochromatic.musicplayer.core.SEARCH_TITLE_LINE_HEIGHT_DP
import dev.monochromatic.musicplayer.core.SearchHighlight
import dev.monochromatic.musicplayer.core.SearchResult
import dev.monochromatic.musicplayer.core.SearchResultKind
import dev.monochromatic.musicplayer.core.SearchState
import dev.monochromatic.musicplayer.core.SearchTextPiece
import dev.monochromatic.musicplayer.core.creaseHalfClearanceDp
import dev.monochromatic.musicplayer.core.isCurrentTrackResult
import dev.monochromatic.musicplayer.core.leftPaneClearance
import dev.monochromatic.musicplayer.core.searchRowHeightDp
import dev.monochromatic.musicplayer.core.searchRowSecondLine
import dev.monochromatic.musicplayer.core.searchRowSemantics
import dev.monochromatic.musicplayer.core.searchRowSpokenLabel
import dev.monochromatic.musicplayer.core.searchStatusLine
import dev.monochromatic.musicplayer.core.searchTextPieces
import dev.monochromatic.musicplayer.core.searchWithEllipsis
import dev.monochromatic.musicplayer.generated.Focus
import dev.monochromatic.musicplayer.generated.S_SearchRow
import dev.monochromatic.musicplayer.generated.S_SearchSegment
import dev.monochromatic.musicplayer.generated.SearchPage
import dev.monochromatic.musicplayer.generated.SearchPageState
import dev.monochromatic.musicplayer.generated.support.LocalSlintFocusWholeWindow

/** Standard inset from the screen or pane edge to header and row content. */
internal val SEARCH_EDGE_INSET: Dp = 16.dp

/** Thrown when a layout input is outside its measurable range. */
class SearchLayoutException(message: String) : IllegalArgumentException(message)

/**
 * Returns the clear zone on each side of the crease in density-independent pixels.
 *
 * @param densityPerDp physical pixels per dp of the current display.
 * @param creaseWidthPx crease width in physical pixels as the platform reports it (zero when only its presence is
 *   known), or null when the window has no crease, which keeps no extra clearance.
 * @throws SearchLayoutException when the density is not positive.
 */
internal fun searchCreaseHalfDp(densityPerDp: Float, creaseWidthPx: Float?): Float {
    if (densityPerDp <= 0f) {
        throw SearchLayoutException("Density must be positive to convert the crease width, but was $densityPerDp.")
    }
    if (creaseWidthPx == null) {
        return 0f
    }
    return creaseHalfClearanceDp(creaseWidthPx = creaseWidthPx, density = densityPerDp)
}

/** Composition local holding whether activating another track's result also starts it; false by default. */
internal val LocalAutoPlayOnSelect: ProvidableCompositionLocal<Boolean> = compositionLocalOf { false }

/** One wrapped line of a search result's title or parent folder. */
private data class WrappedSearchLine(
    /** Pieces of the first line. */
    val first: List<SearchTextPiece>,
    /** Pieces of the second line, empty when the line fits one row. */
    val second: List<SearchTextPiece>,
    /** True when the line needed more than two lines and ends in an ellipsis. */
    val cut: Boolean,
)

/** Cache key for one measured result line. */
private data class SearchWrapKey(
    /** The whole line text. */
    val text: String,
    /** Highlight ranges in the line text. */
    val highlights: List<SearchHighlight>,
    /** True for a title style, false for a folder style. */
    val title: Boolean,
)

/** Remembers which query the ring was last reset for, without making the route recompose. */
internal class SearchRingOwner {
    /** Query whose result ring this route last set. */
    var query: String? = null
}

/** Maps the pure line pieces to the generated segment records. */
private fun segmentsOf(pieces: List<SearchTextPiece>): List<S_SearchSegment> =
    pieces.map { piece -> S_SearchSegment(emphasized = piece.emphasized, text = piece.text) }

/** Reverses one line's pieces in right-to-left reading, so the row layout puts the first piece at the reading start. */
private fun inReadingOrder(pieces: List<SearchTextPiece>, rightToLeft: Boolean): List<SearchTextPiece> =
    if (rightToLeft) pieces.reversed() else pieces

/** Measures one result line at [widthPx] and breaks it into at most two lines (D207). */
private fun wrapSearchLine(
    key: SearchWrapKey,
    style: TextStyle,
    widthPx: Int,
    measurer: TextMeasurer,
    cache: MutableMap<SearchWrapKey, WrappedSearchLine>,
): WrappedSearchLine {
    /** Cached wrap of this exact line at this width. */
    val cached: WrappedSearchLine? = cache[key]
    if (cached != null) {
        return cached
    }
    /** The wrapped line built from the measurement. */
    val wrapped: WrappedSearchLine = if (key.text.isEmpty()) {
        WrappedSearchLine(first = emptyList(), second = emptyList(), cut = false)
    } else {
        /** Measured layout of the whole line limited to two lines. */
        val layout = measurer.measure(
            text = AnnotatedString(key.text),
            style = style,
            overflow = TextOverflow.Ellipsis,
            softWrap = true,
            maxLines = 2,
            constraints = Constraints(maxWidth = widthPx.coerceAtLeast(1)),
        )
        /** Whether the line overflows its two allowed lines. */
        val cut: Boolean = layout.didOverflowHeight ||
            (layout.lineCount > 0 && layout.isLineEllipsized(layout.lineCount - 1))
        /** End of the first line without its trailing whitespace. */
        val firstEnd: Int = if (layout.lineCount > 0) layout.getLineEnd(0, visibleEnd = true) else key.text.length
        /** Pieces of the first line. */
        val firstPieces: List<SearchTextPiece> = searchTextPieces(
            text = key.text,
            highlights = key.highlights,
            start = 0,
            end = firstEnd,
        )
        /** Pieces of the second line before any cut ellipsis. */
        val secondPieces: List<SearchTextPiece> = if (layout.lineCount > 1) {
            searchTextPieces(
                text = key.text,
                highlights = key.highlights,
                start = layout.getLineStart(1),
                end = layout.getLineEnd(1, visibleEnd = true),
            )
        } else {
            emptyList()
        }
        WrappedSearchLine(
            first = if (firstPieces.isEmpty() && firstEnd == 0) {
                searchTextPieces(text = key.text, highlights = key.highlights, start = 0, end = key.text.length)
            } else {
                firstPieces
            },
            second = if (cut) searchWithEllipsis(secondPieces) else secondPieces,
            cut = cut,
        )
    }
    cache[key] = wrapped
    return wrapped
}

/** Builds the generated result rows and their heights in logical pixels for the current list width and text scale. */
private fun buildSearchRows(
    results: List<SearchResult>,
    currentTrackIndex: Int?,
    isPlaying: Boolean?,
    autoPlayOnSelect: Boolean,
    titleStyle: TextStyle,
    folderStyle: TextStyle,
    widthPx: Int,
    measurer: TextMeasurer,
    cache: MutableMap<SearchWrapKey, WrappedSearchLine>,
    titleLineHeight: Float,
    folderLineHeight: Float,
    rightToLeft: Boolean,
): Pair<List<S_SearchRow>, List<Float>> {
    /** Rows the generated page draws. */
    val rows: MutableList<S_SearchRow> = ArrayList(results.size)
    /** Height of each row in logical pixels. */
    val heights: MutableList<Float> = ArrayList(results.size)
    for ((position, result) in results.withIndex()) {
        /** Whether this result is the current track. */
        val current: Boolean = isCurrentTrackResult(result = result, currentTrackIndex = currentTrackIndex)
        /** Spoken kind, action and state of this row. */
        val speech = searchRowSemantics(
            result = result,
            currentTrackIndex = currentTrackIndex,
            isPlaying = isPlaying,
            autoPlayOnSelect = autoPlayOnSelect,
        )
        /** Wrapped title split into its plain and emphasized pieces. */
        val title: WrappedSearchLine = wrapSearchLine(
            key = SearchWrapKey(text = result.name, highlights = result.nameHighlights, title = true),
            style = titleStyle,
            widthPx = widthPx,
            measurer = measurer,
            cache = cache,
        )
        /** Parent folder of this row, or null for a folder or a root-level track. */
        val parent: String? = searchRowSecondLine(result)
        /** Wrapped parent folder split into its plain and emphasized pieces, when the row has one. */
        val parentWrap: WrappedSearchLine = if (parent != null) {
            wrapSearchLine(
                key = SearchWrapKey(text = parent, highlights = result.parentHighlights, title = false),
                style = folderStyle,
                widthPx = widthPx,
                measurer = measurer,
                cache = cache,
            )
        } else {
            WrappedSearchLine(first = emptyList(), second = emptyList(), cut = false)
        }
        // In right-to-left reading the generated row mirrors its pieces as one row, while the pieces of one line
        // keep their reading order and only the line stands on the start edge (D214). So the pieces go over in
        // mirrored order there and the row layout puts the first piece back at the reading start.
        /** First line pieces of the title. */
        val titleFirst: List<S_SearchSegment> = segmentsOf(inReadingOrder(title.first, rightToLeft))
        /** Second line pieces of the title. */
        val titleSecond: List<S_SearchSegment> = segmentsOf(inReadingOrder(title.second, rightToLeft))
        /** First line pieces of the parent folder. */
        val parentFirst: List<S_SearchSegment> = segmentsOf(inReadingOrder(parentWrap.first, rightToLeft))
        /** Second line pieces of the parent folder. */
        val parentSecond: List<S_SearchSegment> = segmentsOf(inReadingOrder(parentWrap.second, rightToLeft))
        rows.add(
            S_SearchRow(
                current = current,
                hasParent = parent != null,
                index = position,
                kind = if (result.kind == SearchResultKind.FOLDER) 0 else 1,
                parentCut = parentWrap.cut,
                parentFirst = parentFirst,
                parentFull = parent.orEmpty(),
                parentSecond = parentSecond,
                playing = current && isPlaying == true,
                spoken = searchRowSpokenLabel(result = result, actionLabel = speech.actionLabel),
                titleCut = title.cut,
                titleFirst = titleFirst,
                titleFull = result.name,
                titleSecond = titleSecond,
            ),
        )
        /** Number of title lines this row draws. */
        val titleLines: Int = if (titleSecond.isNotEmpty()) 2 else 1
        /** Number of folder lines this row draws. */
        val folderLines: Int = if (parent == null) 0 else if (parentSecond.isNotEmpty()) 2 else 1
        heights.add(
            searchRowHeightDp(
                titleLineCount = titleLines,
                folderLineCount = folderLines,
                titleLineHeight = titleLineHeight,
                folderLineHeight = folderLineHeight,
                verticalPadding = SEARCH_RESULT_VERTICAL_PADDING_DP,
            ),
        )
    }
    return Pair(rows, heights)
}

// What: `textGrowth(density, size)` is how many times longer a text of `size` is drawn at the system's text size.
// Why: Android lets small text grow more than large text, so a row's height follows the curve of its own text size and
//      not one factor for every text; the page's drawn lines follow the same curve.
//
// In TS you'd write (pseudocode):
// ```ts
// const textGrowth = (density: Density, size: Sp): number => density.toDp(size) / size.value;
// ```
/** Answers the factor by which the system's text size lengthens a text of [size] on a screen of [density]. */
private fun textGrowth(density: Density, size: TextUnit): Float = with(density) { size.toDp().value } / size.value

/** Everything the Search page draws for one answer, width and text size. */
internal data class SearchPageContent(
    /** Results of the answer, empty when the page shows a sentence instead. */
    val results: List<SearchResult>,
    /** Rows the generated page draws, one for each result. */
    val rows: List<S_SearchRow>,
    /** Height of each row in logical pixels. */
    val rowHeights: List<Float>,
    /** Headline shown when there are no rows, or empty. */
    val statusTitle: String,
    /** Line under that headline, or empty. */
    val statusDetail: String,
    /** Height of one title line in logical pixels. */
    val titleLineHeight: Float,
    /** Height of one folder line in logical pixels. */
    val folderLineHeight: Float,
    /** Whether the device reads right to left, which mirrors the rows and puts the playing bar on the start edge. */
    val rightToLeft: Boolean,
)

// What:     `@Composable fun searchPageContent(...)` turns the answer of Search into rows and words.
// Why:      The page in its own frame and the page inside the generated window draw the same content, so both take it
//           from here; `remember` keeps the wrapped lines until the answer, the width or the text size changes.
//
// In TS you'd write (pseudocode):
// ```ts
// function useSearchPageContent(props): SearchPageContent {
//   return useMemo(() => build(props), [props.state, props.textWidthPx]);
// }
// ```
/** Returns what the page draws for [state] when a result line has [textWidthPx] physical pixels of room. */
@Composable
internal fun searchPageContent(
    state: SearchState,
    complete: Boolean,
    currentTrackIndex: Int?,
    isPlaying: Boolean?,
    autoPlayOnSelect: Boolean,
    textWidthPx: Int,
): SearchPageContent {
    /** Device density and system text scale. */
    val density: Density = LocalDensity.current
    /** Measurer for wrapping result names before the page draws them. */
    val measurer: TextMeasurer = rememberTextMeasurer()
    /** Title text style whose width the line wrapping measures. */
    val titleStyle: TextStyle = MaterialTheme.typography.bodyLarge
    /** Folder text style whose width the line wrapping measures. */
    val folderStyle: TextStyle = MaterialTheme.typography.bodyMedium
    /** Height of one title line, grown by the text curve the page's own sizes take (D205, D207). */
    val titleLineHeight: Float = SEARCH_TITLE_LINE_HEIGHT_DP * textGrowth(density, titleStyle.fontSize)
    /** Height of one folder line, grown by the text curve the page's own sizes take (D205, D207). */
    val folderLineHeight: Float = SEARCH_FOLDER_LINE_HEIGHT_DP * textGrowth(density, folderStyle.fontSize)
    /** Whether the device reads right to left. */
    val rightToLeft: Boolean = LocalLayoutDirection.current == LayoutDirection.Rtl
    /** Result items of the current state, empty when the page shows a status. */
    val results: List<SearchResult> = (state as? SearchState.Results)?.items.orEmpty()
    /** Wrap cache for this page width and text size. */
    val wrapCache: MutableMap<SearchWrapKey, WrappedSearchLine> = remember(textWidthPx, density.fontScale) {
        mutableMapOf()
    }
    /** Rows and their heights for this state and width. */
    val built: Pair<List<S_SearchRow>, List<Float>> = remember(
        state,
        currentTrackIndex,
        isPlaying,
        autoPlayOnSelect,
        textWidthPx,
        titleLineHeight,
        folderLineHeight,
        titleStyle,
        folderStyle,
        measurer,
        rightToLeft,
    ) {
        buildSearchRows(
            results = results,
            currentTrackIndex = currentTrackIndex,
            isPlaying = isPlaying,
            autoPlayOnSelect = autoPlayOnSelect,
            titleStyle = titleStyle,
            folderStyle = folderStyle,
            widthPx = textWidthPx,
            measurer = measurer,
            cache = wrapCache,
            titleLineHeight = titleLineHeight,
            folderLineHeight = folderLineHeight,
            rightToLeft = rightToLeft,
        )
    }
    /** Headline and support line of the status block, or null for a result list. */
    val statusLine = searchStatusLine(state = state, complete = complete)
    return SearchPageContent(
        results = results,
        rows = built.first,
        rowHeights = built.second,
        statusTitle = statusLine?.title.orEmpty(),
        statusDetail = statusLine?.detail.orEmpty(),
        titleLineHeight = titleLineHeight,
        folderLineHeight = folderLineHeight,
        rightToLeft = rightToLeft,
    )
}

/**
 * Draws the generated Search page for Android, in the same frame as the hand-written page.
 *
 * @param creaseWidthPx width of the window's crease in physical pixels, or null when the window has no crease
 * @param state what the page shows for the current query
 * @param query query the host keeps, mirrored into the field
 * @param onQueryChange receives each edit of the query
 * @param onBack returns to the player
 * @param onClear empties the query
 * @param onOpenResult opens one result
 * @param currentTrackIndex library index of the playing track, or null
 * @param deck draws the deck in the unfolded left pane
 * @param modifier carries the caller's layout size
 * @param isPlaying whether the current track is playing, or null when unknown
 * @param complete whether the library scan has finished
 * @param onVisibleResultRows receives the indices of laid-out result rows
 * @param folderBrowser draws the folder browser in the unfolded left pane
 * @param fold the window's fold report, read from the platform unless a test supplies one
 */
@Composable
internal fun searchRoute(
    creaseWidthPx: Float?,
    state: SearchState,
    query: String,
    onQueryChange: (String) -> Unit,
    onBack: () -> Unit,
    onClear: () -> Unit,
    onOpenResult: (SearchResult) -> Unit,
    currentTrackIndex: Int?,
    deck: @Composable () -> Unit,
    modifier: Modifier = Modifier,
    isPlaying: Boolean? = null,
    complete: Boolean = true,
    onVisibleResultRows: (List<Int>) -> Unit = {},
    folderBrowser: @Composable (Modifier) -> Unit = {},
    fold: CreaseState = rememberCrease(),
) {
    /** Device density and system text scale. */
    val density: Density = LocalDensity.current
    /** Input mode manager, whose keyboard mode shows the keyboard focus ring. */
    val inputModes = LocalInputModeManager.current
    /** Whether activating another track's result also starts it. */
    val autoPlayOnSelect: Boolean = LocalAutoPlayOnSelect.current
    /** Latest result opener, so a recomposition does not keep an old callback. */
    val latestOpenResult = rememberUpdatedState(onOpenResult)
    /** Canvas behind the page. */
    val canvas: Color = canvasColor(dark = isPlayerInDarkTheme())
    /** Half the crease in logical pixels, which the inner layout keeps clear of its text (E2). */
    val halfCreaseDp: Float = searchCreaseHalfDp(densityPerDp = density.density, creaseWidthPx = creaseWidthPx)
    /** Whether the keyboard focus ring is visible, following the last input mode. */
    val keyboardMode: Boolean = inputModes.inputMode == InputMode.Keyboard
    /** Where the person typed, kept through a recreation. */
    val caret: SearchCaret = rememberSearchCaret(query)
    /** Remembers the query the highlight ring was last reset for. */
    val ringOwner = remember { SearchRingOwner() }
    BoxWithConstraints(modifier = modifier.fillMaxSize().background(canvas)) {
        /** Width of the page in logical pixels. */
        val pageWidth: Float = maxWidth.value
        /** Whether the folded cover arrangement is drawn. */
        val isCover: Boolean = isCoverLayout(pageWidth)
        /** Left inset of the header and result content in logical pixels. */
        val contentStartX: Float = if (isCover) SEARCH_EDGE_INSET.value else halfCreaseDp + SEARCH_EDGE_INSET.value
        /** Width available to a result line's text in pixels. */
        val textWidthPx: Int = (
            (pageWidth - contentStartX - SEARCH_EDGE_INSET.value - SEARCH_ROW_ICON_SLOT_DP) * density.density
            ).toInt().coerceAtLeast(1)
        /** What the page draws for this state and width. */
        val content: SearchPageContent = searchPageContent(
            state = state,
            complete = complete,
            currentTrackIndex = currentTrackIndex,
            isPlaying = isPlaying,
            autoPlayOnSelect = autoPlayOnSelect,
            textWidthPx = textWidthPx,
        )
        /** Result items of the current state, empty when the page shows a status. */
        val resultItems: List<SearchResult> = content.results
        /** Rows the generated page draws. */
        val rows: List<S_SearchRow> = content.rows
        /** Status headline shown when there are no rows. */
        val statusTitle: String = content.statusTitle
        /** Status support line, or empty for none. */
        val statusDetail: String = content.statusDetail
        /** The generated page's state, kept across recompositions so typing, focus and the list keep their place. */
        val page: SearchPageState = remember {
            SearchPageState().apply {
                backStop.spokenName.value = SEARCH_BACK_LABEL
                clearStop.spokenName.value = SEARCH_CLEAR_LABEL
                back.f = { onBack() }
                clear.f = { onClear() }
                queryEdited.f = { text -> onQueryChange(text) }
                open.f = { position ->
                    resultItems.getOrNull(position)?.let { result -> latestOpenResult.value(result) }
                }
                this.query.value = query
                caret.place(page = this, query = query)
                compact.value = isCover
                this.contentStartX.value = contentStartX
                endInset.value = SEARCH_EDGE_INSET.value
                takeRowShape(content)
                this.statusTitle.value = statusTitle
                this.statusDetail.value = statusDetail
                this.rows.value = rows
                ring.value = if (rows.isEmpty()) -1 else 0
            }
        }
        /** Height of the bottom area the cover page keeps clear of the keyboard and navigation bar. */
        val coverBottom: androidx.compose.ui.unit.Dp =
            WindowInsets.ime.union(WindowInsets.navigationBars).asPaddingValues().calculateBottomPadding()
        /** Height of the bottom area the inner page keeps clear of the navigation bar. */
        val innerBottom: androidx.compose.ui.unit.Dp =
            WindowInsets.navigationBars.asPaddingValues().calculateBottomPadding()
        // Copy what changed after composition, never while it runs.
        SideEffect {
            if (page.compact.value != isCover) page.compact.value = isCover
            if (page.contentStartX.value != contentStartX) page.contentStartX.value = contentStartX
            if (page.endInset.value != SEARCH_EDGE_INSET.value) page.endInset.value = SEARCH_EDGE_INSET.value
            page.takeRowShape(content)
            if (page.query.value != query) page.query.value = query
            if (page.statusTitle.value != statusTitle) page.statusTitle.value = statusTitle
            if (page.statusDetail.value != statusDetail) page.statusDetail.value = statusDetail
            if (page.rows.value != rows) page.rows.value = rows
            if (page.backStop.spokenName.value != SEARCH_BACK_LABEL) {
                page.backStop.spokenName.value = SEARCH_BACK_LABEL
            }
            if (page.clearStop.spokenName.value != SEARCH_CLEAR_LABEL) {
                page.clearStop.spokenName.value = SEARCH_CLEAR_LABEL
            }
            if (rows.isEmpty()) {
                if (page.ring.value != -1) page.ring.value = -1
            } else if (ringOwner.query != query) {
                ringOwner.query = query
                if (page.ring.value != 0) page.ring.value = 0
            }
            if (Focus.ringVisible.value != keyboardMode) Focus.ringVisible.value = keyboardMode
            page.back.f = { onBack() }
            page.clear.f = { onClear() }
            page.queryEdited.f = { text -> onQueryChange(text) }
            page.open.f = { position ->
                resultItems.getOrNull(position)?.let { result -> latestOpenResult.value(result) }
            }
        }
        searchPageBehaviour(
            page = page,
            content = content,
            compact = isCover,
            caret = caret,
            onVisibleResultRows = onVisibleResultRows,
        )
        Box(
            modifier = Modifier.fillMaxSize().onPreviewKeyEvent { event ->
                searchKeyMovesTheRing(
                    event = event,
                    content = content,
                    ring = page.ring.value,
                    onRing = { ring -> page.ring.value = ring },
                    onOpenResult = { result -> latestOpenResult.value(result) },
                )
            },
        ) {
        if (isCover) {
            Column(modifier = Modifier.fillMaxSize().background(canvas)) {
                Box(modifier = Modifier.fillMaxWidth().windowInsetsTopHeight(WindowInsets.statusBars))
                Box(
                    modifier = Modifier
                        .weight(1f)
                        .fillMaxWidth()
                        .padding(bottom = coverBottom),
                ) {
                    // The cover fills the window; the inner page stands beside the hand-written left pane.
                    CompositionLocalProvider(LocalSlintFocusWholeWindow provides isCover) {
                        generatedScreenHost(fold = fold) {
                            SearchPage(page, Modifier.fillMaxSize())
                        }
                    }
                }
            }
        } else {
            Row(modifier = Modifier.fillMaxSize().background(canvas).imePadding()) {
                Column(
                    modifier = Modifier.weight(1f).fillMaxHeight()
                        .unfoldedTraversalRegion(index = UNFOLDED_SEARCH_FOLDER_TRAVERSAL_INDEX),
                ) {
                    Box(modifier = Modifier.weight(1f).fillMaxWidth()) {
                        paneClearanceProvider(
                            clearance = leftPaneClearance(creaseWidthPx = creaseWidthPx, density = density.density),
                        ) {
                            folderBrowser(Modifier.fillMaxSize())
                        }
                    }
                    if (LocalDeckButton.current?.short != true) {
                        Box(
                            modifier = Modifier
                                .fillMaxWidth()
                                .height(SECTION_GAP)
                                .background(color = canvas),
                        )
                    }
                    Box(modifier = Modifier.fillMaxWidth()) {
                        paneClearanceProvider(
                            clearance = leftPaneClearance(creaseWidthPx = creaseWidthPx, density = density.density),
                        ) {
                            deck()
                        }
                    }
                }
                Column(
                    modifier = Modifier.weight(1f).fillMaxHeight()
                        .unfoldedTraversalRegion(index = UNFOLDED_SEARCH_RESULTS_TRAVERSAL_INDEX),
                ) {
                    Box(modifier = Modifier.fillMaxWidth().windowInsetsTopHeight(WindowInsets.statusBars))
                    Box(
                        modifier = Modifier
                            .weight(1f)
                            .fillMaxWidth()
                            .padding(bottom = innerBottom),
                    ) {
                        // The inner page stands beside the hand-written folder browser and deck.
                        CompositionLocalProvider(LocalSlintFocusWholeWindow provides isCover) {
                            generatedScreenHost(fold = fold) {
                                SearchPage(page, Modifier.fillMaxSize())
                            }
                        }
                    }
                }
            }
        }
        }
    }
}

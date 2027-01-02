// Pure helpers for the generated Search page's result rows: slicing a wrapped line into plain and emphasized pieces,
// placing the cut ellipsis, the row's least height, and which rows a scroll position shows.

package dev.monochromatic.musicplayer.core

/** Ellipsis drawn at the end of a result line that needed more than two lines (D207). */
internal const val SEARCH_RESULT_ELLIPSIS: String = "…"

/** Least height in logical pixels of one result row (D126, D207). */
internal const val SEARCH_RESULT_LEAST_HEIGHT_DP: Float = 72f

/** Vertical padding above and below one result row's lines: none, as the hand-written Android row drew none (D126, D207). */
internal const val SEARCH_RESULT_VERTICAL_PADDING_DP: Float = 0f

/** Height of one title line at 100 percent text, the Material 3 body-large line (D205, D207). */
internal const val SEARCH_TITLE_LINE_HEIGHT_DP: Float = 24f

/** Height of one folder line at 100 percent text, the Material 3 body-medium line (D205, D207). */
internal const val SEARCH_FOLDER_LINE_HEIGHT_DP: Float = 20f

/** One piece of a result line, plain or emphasized (D59). */
internal data class SearchTextPiece(
    /** Text of this piece. */
    val text: String,
    /** True when this piece is a query match and draws on the match fill. */
    val emphasized: Boolean,
)

/**
 * Slices [text] between [start] and [end] into pieces, marking the ranges of [highlights] that fall inside.
 *
 * Highlights outside the text or the line are ignored, so a bad range never crashes a row.
 */
internal fun searchTextPieces(
    text: String,
    highlights: List<SearchHighlight>,
    start: Int,
    end: Int,
): List<SearchTextPiece> {
    /** Start of the clipped range inside the text. */
    val from: Int = start.coerceIn(0, text.length)
    /** End of the clipped range inside the text. */
    val to: Int = end.coerceIn(from, text.length)
    if (from >= to) {
        return emptyList()
    }
    /** Valid highlight ranges clipped to this line, in order. */
    val ranges: List<SearchHighlight> = searchEmphasisSpans(text, highlights)
        .sortedBy { highlight -> highlight.start }
        .mapNotNull { highlight ->
            /** Clipped start of this highlight inside the line. */
            val clippedStart: Int = maxOf(highlight.start, from)
            /** Clipped end of this highlight inside the line. */
            val clippedEnd: Int = minOf(highlight.end, to)
            if (clippedStart < clippedEnd) SearchHighlight(clippedStart, clippedEnd) else null
        }
    /** Pieces built from the plain gaps and the highlighted ranges. */
    val pieces: MutableList<SearchTextPiece> = mutableListOf()
    /** First text offset not yet added to a piece. */
    var cursor: Int = from
    for (range in ranges) {
        if (range.start > cursor) {
            pieces.add(SearchTextPiece(text = text.substring(cursor, range.start), emphasized = false))
        }
        /** Start of this highlighted piece, never before the cursor. */
        val pieceStart: Int = maxOf(range.start, cursor)
        if (range.end > pieceStart) {
            pieces.add(SearchTextPiece(text = text.substring(pieceStart, range.end), emphasized = true))
        }
        cursor = maxOf(cursor, range.end)
    }
    if (cursor < to) {
        pieces.add(SearchTextPiece(text = text.substring(cursor, to), emphasized = false))
    }
    return pieces
}

/** Appends the cut ellipsis to the last plain piece, or adds a plain piece of its own. */
internal fun searchWithEllipsis(pieces: List<SearchTextPiece>): List<SearchTextPiece> {
    if (pieces.isEmpty()) {
        return listOf(SearchTextPiece(text = SEARCH_RESULT_ELLIPSIS, emphasized = false))
    }
    /** Last piece, which may take the ellipsis when it is plain. */
    val last: SearchTextPiece = pieces.last()
    if (!last.emphasized) {
        return pieces.dropLast(1) + SearchTextPiece(text = last.text + SEARCH_RESULT_ELLIPSIS, emphasized = false)
    }
    return pieces + SearchTextPiece(text = SEARCH_RESULT_ELLIPSIS, emphasized = false)
}

/**
 * Words a screen reader gets for one result: its name, kind, parent folder and real activation meaning (D77).
 *
 * The shared row carries the first three as its name; the action word is the Android row's spoken action.
 */
internal fun searchRowSpokenLabel(result: SearchResult, actionLabel: String): String {
    /** Parent folder of a track, or null for a folder or a root-level track. */
    val parent: String? = searchRowSecondLine(result)
    /** Words joined in reading order. */
    val parts: List<String> = listOfNotNull(
        result.name,
        searchRowKindLabel(result),
        parent,
        actionLabel.takeIf { label -> label.isNotBlank() },
    )
    return parts.joinToString(separator = ", ")
}

/** Height in logical pixels of one result row with [titleLineCount] title lines and [folderLineCount] folder lines. */
internal fun searchRowHeightDp(
    titleLineCount: Int,
    folderLineCount: Int,
    titleLineHeight: Float,
    folderLineHeight: Float,
    verticalPadding: Float,
): Float = maxOf(
    SEARCH_RESULT_LEAST_HEIGHT_DP,
    2f * verticalPadding + titleLineCount * titleLineHeight + folderLineCount * folderLineHeight,
)

/**
 * Indices of the rows whose extent [rowHeights] reaches the viewport, given Slint's negative [scrollY] and the
 * viewport's [viewportHeight], both in logical pixels.
 */
internal fun searchVisibleRowIndices(
    scrollY: Float,
    viewportHeight: Float,
    rowHeights: List<Float>,
): List<Int> {
    if (rowHeights.isEmpty() || viewportHeight <= 0f) {
        return emptyList()
    }
    /** Top of the viewport in content coordinates. */
    val top: Float = -scrollY
    /** Bottom of the viewport in content coordinates. */
    val bottom: Float = top + viewportHeight
    /** Indices whose vertical span intersects the viewport. */
    val visible: MutableList<Int> = mutableListOf()
    /** Top edge of the row at the current index. */
    var rowTop: Float = 0f
    for ((index, height) in rowHeights.withIndex()) {
        /** Bottom edge of the row at this index. */
        val rowBottom: Float = rowTop + height
        if (rowBottom > top && rowTop < bottom) {
            visible.add(index)
        }
        if (rowTop >= bottom) {
            break
        }
        rowTop = rowBottom
    }
    return visible
}

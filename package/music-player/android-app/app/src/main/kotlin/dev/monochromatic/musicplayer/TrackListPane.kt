// Track list pane for one folder's flat list (D5, D6, D31, D42). It draws track rows and subfolder headers
// from the entries the core layer builds. The list moves only on entry, on a page change, and on a reveal request,
// never because the playing track changed. In tabletop posture a row whose text would touch the hinge band hops
// its text clear of the band, while its box, fill, state layers and ring cross the band (E3, D130).

// What:     `package dev.monochromatic.musicplayer` places the track list pane beside the other player composables.
// Why:      The pane is a stateless composable that screens import without reaching into MainActivity.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer

// What:     Imports from `androidx.compose.foundation` bring in clicking, layout, and the lazy list.
// Why:      The pane draws a scrolling list of rows that play a track when tapped.
//
// In TS you'd write (pseudocode):
// ```ts
// import { clickable, LazyColumn } from "compose/foundation";
// ```
import androidx.compose.foundation.background
import androidx.compose.foundation.combinedClickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.LazyListLayoutInfo
import androidx.compose.foundation.lazy.rememberLazyListState

// What:     Imports from `androidx.compose.material3` and `runtime` bring in the theme roles, text, and effects.
// Why:      Rows read Material roles so they follow the app theme, and the scroll effect runs as a coroutine.
//
// In TS you'd write (pseudocode):
// ```ts
// import { MaterialTheme, Text } from "material3";
// import { LaunchedEffect, Composable } from "compose/runtime";
// ```
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.ProvidableCompositionLocal
// What:     `import androidx.compose.runtime.State` brings the read-only holder `derivedStateOf` returns.
// Why:      The map of blocks keeps each block's lines as a State, so a row reads only its own block's value.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { State } from "compose/runtime";
// ```
import androidx.compose.runtime.State
import androidx.compose.runtime.derivedStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.snapshotFlow
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.MutableIntState
import androidx.compose.runtime.MutableState
import androidx.compose.runtime.compositionLocalOf
import androidx.compose.runtime.setValue
import androidx.compose.runtime.staticCompositionLocalOf
import androidx.compose.ui.geometry.Rect
import androidx.compose.ui.layout.boundsInWindow
import androidx.compose.ui.layout.onGloballyPositioned
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.testTag
import kotlin.math.roundToInt
import dev.monochromatic.musicplayer.core.MenuAnchorRect

// What:     Imports from `androidx.compose.ui` bring in the modifier, color, semantics, and dp units.
// Why:      The current row is graded bold, uses the surface role as its background, and tells TalkBack its state.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Modifier, Color, Role, Dp } from "compose/ui";
// ```
import androidx.compose.ui.Modifier
import androidx.compose.ui.focus.focusProperties
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.RectangleShape
import androidx.compose.ui.input.pointer.PointerEvent
import androidx.compose.ui.input.pointer.PointerEventType
import androidx.compose.ui.input.pointer.isSecondaryPressed
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.stateDescription
import androidx.compose.foundation.layout.size
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.ui.Alignment
import androidx.compose.ui.semantics.semantics
import kotlinx.coroutines.flow.first
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.LayoutDirection
import androidx.compose.ui.unit.TextUnit
import androidx.compose.ui.unit.dp

// What:     `import androidx.compose.ui.draw.drawWithContent` brings the modifier that draws over an
//           element's own content.
// Why:      The playing row's bar is painted over the row's fill without taking layout space, so the title never moves.
//
// In TS you'd write (pseudocode):
// ```ts
// import { drawWithContent } from "compose/ui";
// ```
import androidx.compose.ui.draw.drawWithContent

// What:     `import androidx.compose.ui.geometry.Offset` and `Size` bring the position and extent types of
//           one drawn rectangle.
// Why:      `drawRect` places the bar at the row's start and stretches it through the row's height.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Offset, Size } from "compose/ui/geometry";
// ```
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size

// What:     Imports from `dev.monochromatic.musicplayer.core` bring in the entry types the pane draws.
// Why:      The pane renders the pure entries built by the core layer and never builds them itself.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { TrackListEntry, TrackRowModel } from "core/TrackListEntries";
// ```
import dev.monochromatic.musicplayer.core.FocusRingPlacement
import dev.monochromatic.musicplayer.core.HostKeyZone
import dev.monochromatic.musicplayer.core.KeyActivateRow
import dev.monochromatic.musicplayer.core.KeyOpenRowMenu
import dev.monochromatic.musicplayer.core.KeyRowAction
import dev.monochromatic.musicplayer.core.ListKeyCommand
import dev.monochromatic.musicplayer.core.TRACK_ROW_RING_TEXT_GAP_DP
import dev.monochromatic.musicplayer.core.TrackListEntry
import dev.monochromatic.musicplayer.core.TrackMenuAction
import dev.monochromatic.musicplayer.core.TabletopBand
import dev.monochromatic.musicplayer.core.TabletopRowHop
import dev.monochromatic.musicplayer.core.TabletopTextBlock
import dev.monochromatic.musicplayer.core.ringAfter
import dev.monochromatic.musicplayer.core.tabletopRowHopFor
import dev.monochromatic.musicplayer.core.startFocus
import dev.monochromatic.musicplayer.core.TrackRowLineSource
import dev.monochromatic.musicplayer.core.PageFollower
import dev.monochromatic.musicplayer.core.headingAtOrBefore
import dev.monochromatic.musicplayer.core.selectableRowsOf
import dev.monochromatic.musicplayer.core.TrackRowColumns
import dev.monochromatic.musicplayer.core.TrackRowModel
import dev.monochromatic.musicplayer.core.currentPositionOf
import dev.monochromatic.musicplayer.core.entryKeyAt
import dev.monochromatic.musicplayer.core.rowIndexAt
import dev.monochromatic.musicplayer.core.pageEntryScrollTarget
import dev.monochromatic.musicplayer.core.pageIdentityOf
import dev.monochromatic.musicplayer.core.reportVisibleTrackWindow
import dev.monochromatic.musicplayer.core.rowWithPlayingFlag
import dev.monochromatic.musicplayer.core.trackRowColumns

// What:     `private val ROW_MIN_HEIGHT: Dp = 48.dp` is the smallest height of a track row and a header.
// Why:      The row meets the 48dp touch target, and a row with a supporting line grows past it.
//
// In TS you'd write (pseudocode):
// ```ts
// const ROW_MIN_HEIGHT = 48;
// ```
/** Smallest height of one track row or subfolder header, matching the 48dp touch target. */
private val ROW_MIN_HEIGHT: Dp = 48.dp

/**
 * Height of the usual track row, a title with its supporting line, at the current typography and text size, in pixels.
 * The deck's stage judges the list's room by it, so the answer is the same before the tracks arrive and after, and
 * does not change with whichever row was laid out last.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * function usualTrackRowHeightPx(): number
 * ```
 */
@Composable
internal fun usualTrackRowHeightPx(): Int {
    /** Style of a title at the chosen track-title size. */
    val titleStyle: TextStyle = listNameStyle(sizeSp = LocalAppTextSizes.current.trackTitleSp)
    /** Line height of a title. */
    val title: TextUnit = titleStyle.lineHeight
    /** Line height of the line under it. */
    val supporting: TextUnit = MaterialTheme.typography.bodySmall.lineHeight
    // What:     `with(density) { }` lets `dp` and `sp` values turn themselves into pixels of this screen.
    return with(LocalDensity.current) {
        /** Height of the two lines and the space between them. */
        val text: Float = title.toPx() + TEXT_SPACING.toPx() + supporting.toPx()
        maxOf(ROW_MIN_HEIGHT.toPx(), text + ROW_VERTICAL_PADDING.toPx() * 2).roundToInt()
    }
}

// What:     `internal const val TRACK_LIST_TAG: String = "track-list"` names the drawn list for tests.
// Why:      The wiring tests measure the list's viewport to pin that a feedback message never resizes it (D83).
//
// In TS you'd write (pseudocode):
// ```ts
// const TRACK_LIST_TAG = "track-list";
// ```
/** Test tag of the track list's scrolling viewport, which a feedback message must never resize. */
internal const val TRACK_LIST_TAG: String = "track-list"

// What:     `private val ROW_HORIZONTAL_PADDING: Dp = 16.dp` insets a row's text from the pane edges.
// Why:      The text sits clear of the edges so it does not touch the highlight of the current row.
//
// In TS you'd write (pseudocode):
// ```ts
// const ROW_HORIZONTAL_PADDING = 16;
// ```
/** Horizontal inset of a row's text from the pane edges. */
private val ROW_HORIZONTAL_PADDING: Dp = 16.dp

// What:     `private val ROW_VERTICAL_PADDING: Dp = 12.dp` insets a row's text from its top and bottom.
// Why:      A one-line row with this inset reaches the 48dp minimum height.
//
// In TS you'd write (pseudocode):
// ```ts
// const ROW_VERTICAL_PADDING = 12;
// ```
/** Vertical inset of a row's text from its top and bottom edges. */
private val ROW_VERTICAL_PADDING: Dp = 12.dp

// What:     `private val TEXT_SPACING: Dp = 2.dp` separates a row's title from its supporting line.
// Why:      A small gap keeps the two lines readable as one row.
//
// In TS you'd write (pseudocode):
// ```ts
// const TEXT_SPACING = 2;
// ```
/** Gap between a row's title and its supporting line. */
private val TEXT_SPACING: Dp = 2.dp

// What:     `private val PLAYING_ROW_BAR_TEXT_GAP: Dp = 8.dp` is the space between the bar and the row's text.
// Why:      The bar stays out of the title's way at every pane width and text size, and beside the crease it also
//           sits inside the clear strip D130 opens to marks that are not text.
//
// In TS you'd write (pseudocode):
// ```ts
// const PLAYING_ROW_BAR_TEXT_GAP = 8;
// ```
/** Gap in dp between the playing row's accent bar and the start of its text. */
private val PLAYING_ROW_BAR_TEXT_GAP: Dp = 8.dp

// What:     `private val HEADER_TOP_PADDING: Dp = 16.dp` sets the space above each subfolder header.
// Why:      The space sets a header apart from the tracks above it, which distinguishes it from a track row.
//
// In TS you'd write (pseudocode):
// ```ts
// const HEADER_TOP_PADDING = 16;
// ```
/** Space above a subfolder header, which sets it apart from the track rows above it. */
private val HEADER_TOP_PADDING: Dp = 16.dp

// What:     `private val HEADER_BOTTOM_PADDING: Dp = 4.dp` sets the room below a subfolder header's count line.
// Why:      The room keeps the playing row's fill from nearly touching the count text, matching the desktop header.
//
// In TS you'd write (pseudocode):
// ```ts
// const HEADER_BOTTOM_PADDING = 4;
// ```
/** Space below a subfolder header's count line, which keeps the next row clear of the text. */
private val HEADER_BOTTOM_PADDING: Dp = 4.dp

// What:     `internal val LocalTrackRowMenuOpener` carries the menu opener from the player host to every track row.
// Why:      The track list is drawn through the player content, which takes no menu parameter, so the host provides the
//           opener through this local instead of threading a new parameter through every screen.
//
// In TS you'd write (pseudocode):
// ```ts
// const LocalTrackRowMenuOpener = createContext<((index: number) => void) | null>(null);
// ```
/** Composition local holding the track menu opener, or null when no host provides one. */
internal val LocalTrackRowMenuOpener: ProvidableCompositionLocal<((Int, MenuAnchorRect) -> Unit)?> =
    staticCompositionLocalOf { null }

// What:     `internal val LocalTabletopBand` carries the hinge band of tabletop posture to every text surface.
// Why:      Each text compares its own window edges with this band (E3), and the player content provides it once, so
//           neither the deck nor the panes nor the headers take a new parameter.
//
// In TS you'd write (pseudocode):
// ```ts
// const LocalTabletopBand = createContext<{ topPx: number; bottomPx: number } | null>(null);
// ```
/** Composition local holding the hinge band of tabletop posture in window pixels, or null outside that posture. */
internal val LocalTabletopBand: ProvidableCompositionLocal<TabletopBand?> = staticCompositionLocalOf { null }

// What:     `internal val LocalTrackRowLines` carries the supporting-line source from the host to every track row.
// Why:      The analysis publishes measures many times a second. The host keeps the list of rows unchanged and each
//           visible row reads its own line from this source, so a new measure recomposes only the rows it belongs to
//           and never rebuilds a list of thousands of rows (ANR on the main thread).
//
// In TS you'd write (pseudocode):
// ```ts
// const LocalTrackRowLines = createContext<TrackRowLineSource | null>(null);
// ```
/** Composition local holding the source of the rows' supporting lines, or null when the entries carry their own. */
internal val LocalTrackRowLines: ProvidableCompositionLocal<TrackRowLineSource?> =
    staticCompositionLocalOf { null }

// What:     `internal val LocalPlayingIndex` carries the library index of the playing track from the host to the list.
// Why:      The host builds the rows of a page once, so a track change must not rebuild thousands of rows. The list and
//           each visible row read the playing index from here instead, and a change recomposes only what shows it.
//
// In TS you'd write (pseudocode):
// ```ts
// const LocalPlayingIndex = createContext<number | null>(null);
// ```
/** Composition local holding the playing track's library index, or null when no track is loaded. */
internal val LocalPlayingIndex: ProvidableCompositionLocal<Int?> = compositionLocalOf { null }

// What:     `LocalKeptInView` carries the row to keep on screen from the host to the list.
// Why:      the list alone knows where on the screen that row stands.
//
// In TS you'd write (pseudocode):
// ```ts
// const LocalKeptInView = createContext<KeptInView | null>(null);
// ```
/** Composition local holding the row the list keeps where it is, or null. */
internal val LocalKeptInView: ProvidableCompositionLocal<KeptInView?> = compositionLocalOf { null }

/** Composition local holding the library index of the track being opened behind the playing one, or null. */
internal val LocalOpeningIndex: ProvidableCompositionLocal<Int?> = compositionLocalOf { null }

/** State the waiting row tells a screen reader (proposed wording). */
internal const val OPENING_STATE_DESCRIPTION: String = "Opening"

// What:     `internal const val CURRENT_TRACK_STATE_DESCRIPTION: String = "Current track"` is the state of the row
//           that holds the current song.
// Why:      D40 asks TalkBack to announce the state before the title, supporting line and role, and not to repeat
//           the title or replace the visible text with one hand-composed sentence.
//
// In TS you'd write (pseudocode):
// ```ts
// const CURRENT_TRACK_STATE_DESCRIPTION = "Current track";
// ```
/** State the current song's row tells a screen reader (D40). */
internal const val CURRENT_TRACK_STATE_DESCRIPTION: String = "Current track"

/** Size of the waiting circle on a row, small enough to stand in the row's end inset without moving anything. */
private val OPENING_INDICATOR_SIZE: Dp = 12.dp

/** Stroke of the waiting circle on a row. */
private val OPENING_INDICATOR_STROKE: Dp = 2.dp

// What:     `internal val LocalFirstVisibleTrack` carries the cell where the list reports its first visible track.
// Why:      The measure refresh reads the tracks on screen first, so it needs to know which ones they are. The list
//           writes the library index of its first visible track here, and the host reads it between batches.
//
// In TS you'd write (pseudocode):
// ```ts
// const LocalFirstVisibleTrack = createContext<{ value: number } | null>(null);
// ```
/** Composition local holding the cell the list writes its first visible track's library index to, or null. */
internal val LocalFirstVisibleTrack: ProvidableCompositionLocal<MutableIntState?> = staticCompositionLocalOf { null }

// What:     `internal val LocalVisibleTrackCount` carries the cell where the list reports how many track rows are on
//           screen.
// Why:      A page too wide for one read looks up only the rows on screen, so the host needs the visible row count as
//           well as the first visible track; headers in the list are not tracks.
//
// In TS you'd write (pseudocode):
// ```ts
// const LocalVisibleTrackCount = createContext<{ value: number } | null>(null);
// ```
/** Composition local holding the cell the list writes its visible track row count to, or null. */
internal val LocalVisibleTrackCount: ProvidableCompositionLocal<MutableIntState?> = staticCompositionLocalOf { null }

// What:     `internal val LocalVisibleTrackIndices` carries the cell where the list reports the library indices of
//           its visible track rows.
// Why:      The startable message sends the visible rows, and copying only laid-out rows costs the same whatever the
//           page size.
//
// In TS you'd write (pseudocode):
// ```ts
// const LocalVisibleTrackIndices = createContext<{ value: number[] } | null>(null);
// ```
/** Composition local holding the cell the list writes its visible track rows' library indices to, or null. */
internal val LocalVisibleTrackIndices: ProvidableCompositionLocal<MutableState<List<Int>>?> =
    staticCompositionLocalOf { null }

// What:     `val HostKeyLocalRevealFolder: ProvidableCompositionLocal<Int>` carries the folder reveal count.
// Why:      The host bumps the count when the deck's folder part is tapped, and the track list scrolls to the playing
//           track's subfolder header. It sits here, not beside HostKeyLocalReveal, because the list is its only reader.
//
// In TS you'd write (pseudocode):
// ```ts
// const HostKeyLocalRevealFolder = createContext(0);
// ```
/** Count of folder reveal requests, read by the track list to scroll to the playing track's folder header. */
val HostKeyLocalRevealFolder: ProvidableCompositionLocal<Int> = compositionLocalOf { 0 }

// What:     `fun trackListPane(...)` draws the folder's flat list and moves it only on entry, page change, or reveal.
// Why:      The caller owns the entries and the playback action, so the pane keeps only its scroll state. A play, next,
//           previous, or measure update must not move the list, so the page effect is keyed on the page identity.
//
// In TS you'd write (pseudocode):
// ```ts
// function TrackListPane(props: { entries: TrackListEntry[]; onPlay: (indexInLibrary: number) => void }): UIElement;
// ```
/**
 * Draws track rows and subfolder headers in one scrolling list, playing a row by its library index when tapped.
 *
 * @param onOpenMenu Opens the track context menu for a row's library index on long press, secondary click, or the
 *     menu key; defaults to the opener the host provides through [LocalTrackRowMenuOpener], and null disables it.
 */
@Composable
fun trackListPane(
    entries: List<TrackListEntry>,
    onPlay: (Int) -> Unit,
    onOpenMenu: ((Int, MenuAnchorRect) -> Unit)? = LocalTrackRowMenuOpener.current,
    modifier: Modifier = Modifier,
) {
    /** Scroll state of the list, which the page and reveal effects move. */
    val listState = rememberLazyListState()
    /** Source of each row's supporting line, or null when the entries already carry theirs. */
    val rowLines: TrackRowLineSource? = LocalTrackRowLines.current
    // What:     `lineBlocks` holds one derived batch of lines for each block of thirty-two neighboring positions.
    // Why:      A row that enters the screen reads its block while it composes, so its line and final height are in
    //           its first frame; one crate call fills the block, and blocks far from the view are let go.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const lineBlocks = useMemo(() => new RowLineBlocks(entries, rowLines), [rowLines, entries]);
    // ```
    /** Lines of the page's blocks of neighboring rows, made when each block's first row composes. */
    val lineBlocks: RowLineBlocks = remember(rowLines, entries) { RowLineBlocks(entries, rowLines) }
    keepRowInPlace(listState = listState, entries = entries)
    /** Library index of the playing track, which the entries do not carry so that a track change keeps them. */
    val playingIndex: Int? = LocalPlayingIndex.current
    /** Position of the playing row among the entries, or null when no row in this list is playing. */
    val currentPosition: Int? = currentPositionOf(entries, playingIndex)
    /** Cell the host reads the first visible track from, or null when no host asks for it. */
    val firstVisibleSink: MutableIntState? = LocalFirstVisibleTrack.current
    /** Cell the host reads the visible track row count from, or null when no host asks for it. */
    val visibleCountSink: MutableIntState? = LocalVisibleTrackCount.current
    /** Cell the host reads the visible track rows' library indices from, or null when no host asks for it. */
    val visibleIndicesSink: MutableState<List<Int>>? = LocalVisibleTrackIndices.current
    /** Numbers the pages this list shows and remembers the one the page effect last handled. */
    val pages: PageFollower = remember { PageFollower() }
    /** Number of the shown page, which follows the folder's tracks and not the playing row, measures, or indexes. */
    val pageIdentity: Int = remember(entries) { pages.numberOf(pageIdentityOf(entries)) }
    // Declared before the reveal effects, so when a reveal and a page change launch in the same composition,
    // the reveal's scroll is the one launched last. Keyed on the identity, so a play or measure change never runs it.
    LaunchedEffect(pageIdentity) {
        /** Whether this identity is the page already handled, so the list keeps its position. */
        val sameAsHandled: Boolean = pages.staysOnThePage()
        if (!sameAsHandled) {
            listState.scrollToItem(pageEntryScrollTarget(entries, playingIndex))
        }
    }
    /** Focus state of the list as one keyboard stop, whose focus ring marks one row. */
    val zone: ListZoneState = rememberListZone(HostKeyZone.TRACKS)
    /** Position among the entries that the focus ring is on, or null when the ring has not started. */
    var ringPosition: Int? by remember(pageIdentity) { mutableStateOf<Int?>(null) }
    /** One flag per entry, true for the track rows, which are the entries that can hold the ring. */
    val selectable: List<Boolean> = remember(entries) { selectableRowsOf(entries) }
    /** Window-space bounds of the list, from which the menu anchor of the ringed row is computed. */
    var listBounds: Rect? by remember { mutableStateOf<Rect?>(null) }
    /** Hinge band of tabletop posture in window pixels, or null when the window is not half-opened (E3). */
    val tabletopBand: TabletopBand? = LocalTabletopBand.current
    // What:     `val hop` is the empty strip this list opens at the hinge band (E3).
    // Why:      The row whose text the band would cut is placed just below the band with its box, fill, ring and tap
    //           target, and every row after it follows, so no text lands on a neighbour and the list stays continuous.
    //           The strip is a placement offset, so the list's own layout never carries it and the rule never has to
    //           answer its own answer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const hop = tabletopRowHopFor(textBlocks(listState.layoutInfo), bandInList(band, bounds));
    // ```
    /** Inset in pixels of a track row's text from its box, which the row keeps above and below its text. */
    val rowInsetPx: Int = with(LocalDensity.current) { ROW_VERTICAL_PADDING.roundToPx() }
    /** Inset in pixels of a subfolder header's text from the top of its box. */
    val headerInsetPx: Int = with(LocalDensity.current) { HEADER_TOP_PADDING.roundToPx() }
    /** Inset in pixels of a subfolder header's text from the bottom of its box. */
    val headerBottomInsetPx: Int = with(LocalDensity.current) { HEADER_BOTTOM_PADDING.roundToPx() }
    // What:     `val hop` is the empty strip this list opens at the hinge band (E3).
    // Why:      The row whose text the band would cut is placed just below the band with its box, fill, ring and tap
    //           target, and every row after it follows, so no text lands on a neighbour and the list stays continuous.
    //           It is a derived state: the list's layout changes on every frame of a scroll, and only a changed strip
    //           may recompose the list, never the layout alone.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const hop = useDerived(() => tabletopRowHopFor(textBlocks(listState.layoutInfo), bandInList(band, bounds)));
    // ```
    /** The strip this list opens, from the text of every entry it has laid out. */
    val hop: TabletopRowHop by remember(
        listState,
        entries,
        tabletopBand,
        listBounds,
        rowInsetPx,
        headerInsetPx,
        headerBottomInsetPx,
    ) {
        derivedStateOf {
            if (tabletopBand == null) {
                TabletopRowHop.ABSENT
            } else {
                tabletopRowHopFor(
                    blocks = listTextBlocks(
                        layoutInfo = listState.layoutInfo,
                        entries = entries,
                        rowInsetPx = rowInsetPx,
                        headerTopInsetPx = headerInsetPx,
                        headerBottomInsetPx = headerBottomInsetPx,
                    ),
                    band = bandInList(tabletopBand, listBounds),
                )
            }
        }
    }
    /** Runs a track menu action chosen by key for a library index, or null when no host provides one. */
    val rowKeyActions: ((TrackMenuAction, Int) -> Unit)? = LocalTrackRowKeyActions.current
    LaunchedEffect(zone.focused) {
        if (zone.focused && ringPosition?.let { at -> selectable.getOrElse(at) { false } } != true) {
            ringPosition = startFocus(selectable = selectable, preferred = currentPosition)
        }
    }
    LaunchedEffect(ringPosition) {
        /** Entry the ring is on now. */
        val at: Int? = ringPosition
        if (at != null && listState.layoutInfo.visibleItemsInfo.none { item -> item.index == at }) {
            listState.scrollToItem(at)
        }
    }
    LaunchedEffect(listState, entries, visibleIndicesSink, lineBlocks) {
        snapshotFlow {
            /**
             * Visible list items of the track list this layout pass.
             * Only the laid-out items are read, so the cost follows the screen and not the page size.
             */
            val visibleItems = listState.layoutInfo.visibleItemsInfo
            /** First visible position, which bounds the blocks kept computed. */
            val firstPosition: Int = visibleItems.firstOrNull()?.index ?: 0
            /** Last visible position, which bounds the blocks kept computed. */
            val lastPosition: Int = visibleItems.lastOrNull()?.index ?: 0
            /** Library indices of the visible track rows. */
            val indices: List<Int> = visibleItems.mapNotNull { item -> rowIndexAt(entries, item.index) }
            Triple(firstPosition, lastPosition, indices)
        }.collect { (firstPosition, lastPosition, indices) ->
            lineBlocks.keepNear(firstPosition, lastPosition)
            visibleIndicesSink?.value = indices
        }
    }
    LaunchedEffect(listState, entries, firstVisibleSink, visibleCountSink) {
        if (firstVisibleSink != null || visibleCountSink != null) {
            reportVisibleTrackWindow(
                windows = snapshotFlow {
                    /** Layout of the visible list window, including the rows on screen now. */
                    val layout: LazyListLayoutInfo = listState.layoutInfo
                    /** Count of visible entries that are track rows, not subfolder headers. */
                    val visibleRows: Int = layout.visibleItemsInfo.count { item ->
                        rowIndexAt(entries, item.index) != null
                    }
                    listState.firstVisibleItemIndex to visibleRows
                },
                entries = entries,
                report = { index, count ->
                    firstVisibleSink?.intValue = index
                    visibleCountSink?.intValue = count
                },
            )
        }
    }
    /** Count of reveal requests from the host, each of which scrolls to and focuses the playing row. */
    val revealToken: Int = HostKeyLocalReveal.current
    /** Reveal count when this list entered composition, so that entering the list never reveals by itself. */
    val revealAtEntry: Int = remember { revealToken }
    LaunchedEffect(revealToken) {
        if (revealToken != revealAtEntry && currentPosition != null) {
            listState.scrollToItem(currentPosition)
            snapshotFlow { listState.layoutInfo.visibleItemsInfo.any { item -> item.index == currentPosition } }
                .first { visible -> visible }
            ringPosition = currentPosition
            zone.requester.requestFocus()
        }
    }
    /** Count of folder reveal requests from the host, each of which scrolls to the playing track's folder header. */
    val folderRevealToken: Int = HostKeyLocalRevealFolder.current
    /** Folder reveal count when this list entered composition, so that entering the list never scrolls by itself. */
    val folderRevealAtEntry: Int = remember { folderRevealToken }
    /** Item a folder reveal scrolls to: the playing track's subfolder header, or the first item for a root track. */
    val folderTargetIndex: Int = folderScrollIndexFor(entries, playingIndex)
    LaunchedEffect(folderRevealToken) {
        if (folderRevealToken != folderRevealAtEntry && currentPosition != null) {
            listState.scrollToItem(folderTargetIndex)
        }
    }
    LazyColumn(
        state = listState,
        // What:     The list reserves the strip's height at its end, so its own edge still reaches the last row (E3).
        // Why:      The strip is a placement offset and the list's layout does not carry it; without the reserved room
        //           the list would compose one more row for the drawn hole, and the next frame would open another.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // <LazyColumn contentPadding={{ bottom: px(hop.heightPx) }} />
        // ```
        contentPadding = PaddingValues(
            bottom = with(LocalDensity.current) { hop.heightPx.toDp() } + deckButtonClearance(),
        ),
        modifier = modifier
            .testTag(TRACK_LIST_TAG)
            .onGloballyPositioned { coordinates -> listBounds = coordinates.boundsInWindow() }
            .listZone(zone = HostKeyZone.TRACKS, state = zone) { command ->
                trackListCommand(
                    command = command,
                    entries = entries,
                    selectable = selectable,
                    ringPosition = ringPosition,
                    page = listState.layoutInfo.visibleItemsInfo.size,
                    onRing = { at -> ringPosition = at },
                    onPlay = onPlay,
                    refocus = { zone.requester.requestFocus() },
                    openMenuAt = { at ->
                        /** Layout of the ringed row, whose window bounds anchor the menu. */
                        val item = listState.layoutInfo.visibleItemsInfo.firstOrNull { info -> info.index == at }
                        /** Window-space bounds of the list, or null before its first layout. */
                        val bounds: Rect? = listBounds
                        /** The ringed entry when it is a track row, else null. */
                        val row = entries[at] as? TrackListEntry.RowEntry
                        /** The host's menu opener, or null when no host provides one. */
                        val opener: ((Int, MenuAnchorRect) -> Unit)? = onOpenMenu
                        if (item != null && bounds != null && row != null && opener != null) {
                            opener(
                                row.row.indexInLibrary,
                                menuAnchorOfRect(
                                    Rect(
                                        left = bounds.left,
                                        top = bounds.top + item.offset +
                                            hop.shiftOf(item.index),
                                        right = bounds.right,
                                        bottom = bounds.top + item.offset + item.size,
                                    ),
                                ),
                            )
                            true
                        } else {
                            false
                        }
                    },
                    runRowAction = rowKeyActions,
                )
            },
    ) {
        // Keys are asked for around the rows on screen, and are read without making those rows.
        items(count = entries.size, key = { position -> entryKeyAt(entries, position) }) { position ->
            /** The heading or row drawn here, made once. */
            val entry: TrackListEntry = entries[position]
            // What:     The crossing entry and every entry after it are placed the strip's height lower (E3).
            // Why:      The entry moves whole, its box, fill, ring and tap target with its text, which keeps the
            //           drawn title and the tap target at one place; the list's own layout keeps its offsets, so the
            //           rule never reads back what it moved.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // <div style={{ position: "relative", top: hop.shiftOf(position) }}>{row}</div>
            // ```
            Box(
                modifier = Modifier
                    .fillMaxWidth()
                    .tabletopRowOffset(child = position, hop = hop),
            ) {
                when (entry) {
                    is TrackListEntry.RowEntry -> trackRow(
                        row = rowWithLine(
                            row = rowWithPlayingFlag(row = entry.row, playingIndex = playingIndex),
                            lines = rowLines,
                            line = if (rowLines == null) {
                                null
                            } else {
                                lineBlocks.lineAt(position, entry.row.indexInLibrary)
                            },
                        ),
                        onPlay = onPlay,
                        onOpenMenu = onOpenMenu,
                        ringed = zone.focused && ringPosition == position,
                    )
                    is TrackListEntry.HeaderEntry -> subfolderHeader(
                        name = entry.name,
                        trackCount = entry.trackCount,
                    )
                }
            }
        }
    }
}

/**
 * Runs one list command of the key table on the track list and reports whether it consumed the key.
 *
 * Movement keys put the focus ring on another row; Enter acts on the ringed row like a tap, the menu keys open its
 * menu, and a row chord runs its menu action, all on the row under the ring.
 *
 * @param command list command that the key resolved to.
 * @param entries entries of the shown page, rows and subfolder headers.
 * @param selectable one flag per entry, true for rows, which can hold the ring.
 * @param ringPosition entry the ring is on now, or null.
 * @param page rows that a page key moves by.
 * @param onRing moves the ring to an entry.
 * @param onPlay handles a tap or Enter on a track by library index: select it, or toggle play on the current row.
 * @param refocus gives keyboard focus back to the list, which the host's play path hands to the playback area.
 * @param openMenuAt opens the context menu of the row at an entry position and returns whether it opened.
 * @param runRowAction runs a menu action for a library index, or null when the host provides none.
 */
internal fun trackListCommand(
    command: ListKeyCommand,
    entries: List<TrackListEntry>,
    selectable: List<Boolean>,
    ringPosition: Int?,
    page: Int,
    onRing: (Int) -> Unit,
    onPlay: (Int) -> Unit,
    refocus: () -> Unit,
    openMenuAt: (Int) -> Boolean,
    runRowAction: ((TrackMenuAction, Int) -> Unit)?,
): Boolean {
    /** Entry the ring moves to when the command is a movement. */
    val moved: Int? = ringAfter(
        command = command,
        selectable = selectable,
        labels = emptyList(),
        current = ringPosition,
        page = page,
    )
    if (moved != null) {
        onRing(moved)
        return true
    }
    /** Ringed entry, which must be a row for the remaining commands. */
    val at: Int = ringPosition ?: return false
    /** The ringed row, or null when the ring is on no row. */
    val row: TrackRowModel = (entries.getOrNull(at) as? TrackListEntry.RowEntry)?.row ?: return false
    return when (command) {
        KeyActivateRow -> {
            onPlay(row.indexInLibrary)
            refocus()
            true
        }
        KeyOpenRowMenu -> openMenuAt(at)
        is KeyRowAction -> {
            runRowAction?.invoke(command.action, row.indexInLibrary)
            runRowAction != null
        }
        else -> false
    }
}

// What:     `private fun listTextBlocks(...)` reads the text box of every entry the list has laid out (E3).
// Why:      Only text is measured (D130), and a header keeps its text lower in its box than a row does, so each entry's
//           own insets turn its box into the text the band may not cut.
//
// In TS you'd write (pseudocode):
// ```ts
// const listTextBlocks = (info, entries, rowInset, headerTop, headerBottom) => info.visibleItemsInfo.map((item) => {
//   const header = entries[item.index].kind === "header";
//   return { child: item.index, topPx: item.offset + (header ? headerTop : rowInset),
//     bottomPx: item.offset + item.size - (header ? headerBottom : rowInset) };
// });
// ```
/**
 * Returns the text box of every entry the list has laid out, in the list's own pixels.
 *
 * @param layoutInfo the list's latest layout.
 * @param entries the entries the list draws, which say whether an item is a header.
 * @param rowInsetPx inset of a row's text from its box, above and below.
 * @param headerTopInsetPx inset of a header's text from the top of its box.
 * @param headerBottomInsetPx inset of a header's text from the bottom of its box.
 */
private fun listTextBlocks(
    layoutInfo: LazyListLayoutInfo,
    entries: List<TrackListEntry>,
    rowInsetPx: Int,
    headerTopInsetPx: Int,
    headerBottomInsetPx: Int,
): List<TabletopTextBlock> = layoutInfo.visibleItemsInfo.mapNotNull { item ->
    // The list can have outlived the entries it was built for.
    if (item.index >= entries.size) {
        return@mapNotNull null
    }
    /** Whether this item is a subfolder header, whose text starts lower in its box than a row's does. */
    val header: Boolean = rowIndexAt(entries, item.index) == null
    /** Inset of this entry's text from the top of its box. */
    val topInsetPx: Int = if (header) headerTopInsetPx else rowInsetPx
    /** Inset of this entry's text from the bottom of its box, which a header keeps below its count. */
    val bottomInsetPx: Int = if (header) headerBottomInsetPx else rowInsetPx
    TabletopTextBlock(
        child = item.index,
        topPx = item.offset + topInsetPx,
        bottomPx = item.offset + item.size - bottomInsetPx,
    )
}

// What:     `internal fun folderScrollIndexFor(entries: List<TrackListEntry>, playingIndex: Int?): Int` finds the item
//           the folder reveal scrolls to.
// Why:      The folder's own tracks come before its subfolder headers, and each subfolder's tracks follow its header.
//           So the nearest header above the playing row is the subfolder that holds it. A playing row with no header
//           above it sits in the folder itself, and the first item is the target.
//
// In TS you'd write (pseudocode):
// ```ts
// const folderScrollIndexFor = (entries: TrackListEntry[], playingIndex: number | null): number => {
//   const current = currentPositionOf(entries, playingIndex);
//   if (current === null) return 0;
//   for (let i = current; i >= 0; i--) if (entries[i].kind === "header") return i;
//   return 0;
// };
// ```
/** Index of the subfolder header that holds the playing row, or 0 when no header holds it or no row is playing. */
internal fun folderScrollIndexFor(entries: List<TrackListEntry>, playingIndex: Int?): Int {
    /** Position of the playing row among the entries, or null when no row in this list is playing. */
    val current: Int? = currentPositionOf(entries, playingIndex)
    if (current == null) {
        return 0
    }
    return headingAtOrBefore(entries, current).coerceAtLeast(0)
}

// What:     `private fun menuAnchorOfRect(bounds: Rect): MenuAnchorRect` converts window bounds to whole pixels.
// Why:      The placement rule works on integer pixels, and rounding happens once here at the Compose boundary.
//
// In TS you'd write (pseudocode):
// ```ts
// const menuAnchorOfRect = (b: Rect): MenuAnchorRect => ({ left: Math.round(b.left), top: Math.round(b.top), ... });
// ```
/** Converts window-space float bounds of a row into the whole-pixel rectangle the menu placement reads. */
private fun menuAnchorOfRect(bounds: Rect): MenuAnchorRect = MenuAnchorRect(
    left = bounds.left.roundToInt(),
    top = bounds.top.roundToInt(),
    right = bounds.right.roundToInt(),
    bottom = bounds.bottom.roundToInt(),
)

// What:     `private class RowLineBlocks(...)` holds each block of neighboring rows' lines in a derived state.
// Why:      A row that enters the screen reads its block during its own composition, so its line is there in its
//           first frame; a block costs one crate call, stays across scroll steps, and leaves when far from view.
//
// In TS you'd write (pseudocode):
// ```ts
// class RowLineBlocks {
//   private readonly blocks = new Map<number, DerivedState<Map<number, string | null>>>();
//   constructor(private readonly entries: TrackListEntry[], private readonly source: TrackRowLineSource | null) {}
//   lineAt(position: number, indexInLibrary: number): string | null { /* ... */ }
// }
// ```
/** Lines of blocks of neighboring rows, computed when a block's first row composes and let go far from the view. */
private class RowLineBlocks(
    /** Entries of the shown page, whose positions are the blocks' neighbors. */
    private val entries: List<TrackListEntry>,
    /** Source of every row's line, or null when the entries already carry their own. */
    private val source: TrackRowLineSource?,
) {
    /** Lines of each block whose first row has been composed, keyed by block number. */
    private val blocks: MutableMap<Int, State<Map<Int, String?>>> = mutableMapOf()

    /** Returns the supporting line of the row at [position] whose library index is [indexInLibrary]. */
    fun lineAt(position: Int, indexInLibrary: Int): String? {
        /** Number of the block that holds this row's position. */
        val block: Int = position / ROW_LINE_BLOCK_ROWS
        // What:     `blocks.getOrPut(block) { ... }` finds this block's state or makes it on first use.
        // Why:      The first composed row of a block creates its derived batch, and every later row reuses it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const lines = blocks.get(block) ?? new DerivedState(() => blockLines(block)); blocks.set(block, lines);
        // ```
        /** Derived lines of that block, made now when this is its first composed row. */
        val lines: State<Map<Int, String?>> = blocks.getOrPut(block) {
            derivedStateOf { blockLines(block) }
        }
        return lines.value[indexInLibrary]
    }

    /** Computes the lines of every track row in block [block] from one batch call to the source. */
    private fun blockLines(block: Int): Map<Int, String?> {
        // What:     `val lines: TrackRowLineSource = source ?: return emptyMap()` leaves when no source is present.
        // Why:      A list whose entries carry their own lines asks the crate for nothing.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const lines = source; if (lines === null) return new Map();
        // ```
        /** Source of the lines, or null when the entries carry their own. */
        val lines: TrackRowLineSource = source ?: return emptyMap()
        /** First position of the block. */
        val start: Int = block * ROW_LINE_BLOCK_ROWS
        /** Position after the block's last row, capped at the page's end. */
        val end: Int = minOf(entries.size, start + ROW_LINE_BLOCK_ROWS)
        /** Library indices of the track rows in this block, in list order. */
        val indices: MutableList<Int> = mutableListOf()
        for (position in start until end) {
            /** Entry at this position of the page. */
            val entry: TrackListEntry = entries[position]
            if (entry is TrackListEntry.RowEntry) {
                indices.add(entry.row.indexInLibrary)
            }
        }
        return lines.linesOf(indices)
    }

    /** Lets every block farther than [ROW_LINE_KEPT_BLOCKS] blocks from [firstPosition]..[lastPosition] go. */
    fun keepNear(firstPosition: Int, lastPosition: Int) {
        /** First block number still kept. */
        val firstKept: Int = firstPosition / ROW_LINE_BLOCK_ROWS - ROW_LINE_KEPT_BLOCKS
        /** Last block number still kept. */
        val lastKept: Int = lastPosition / ROW_LINE_BLOCK_ROWS + ROW_LINE_KEPT_BLOCKS
        /** Block numbers to drop, collected before removing them from the map. */
        val far: List<Int> = blocks.keys.filter { block -> block < firstKept || block > lastKept }
        for (block in far) {
            blocks.remove(block)
        }
    }
}

/** Rows of neighboring positions whose lines one batch call computes together. */
private const val ROW_LINE_BLOCK_ROWS: Int = 32

/** Blocks on each side of the view that stay computed, so scrolling back reads no line again. */
private const val ROW_LINE_KEPT_BLOCKS: Int = 2

// What:     `@Composable private fun rowWithLine(row, lines, line)` gives the row the batched line.
// Why:      the line comes from the visible batch map, and a list without a source keeps its own entries' lines.
//
// In TS you'd write (pseudocode):
// ```ts
// function rowWithLine(row: TrackRowModel, lines: TrackRowLineSource | null, line: string | null): TrackRowModel {
//   return lines === null ? row : { ...row, supportingLine: line };
// }
// ```
/** Returns the row with the batched line when a source is present, or the row itself without one. */
@Composable
private fun rowWithLine(
    row: TrackRowModel,
    lines: TrackRowLineSource?,
    line: String?,
): TrackRowModel {
    if (lines == null) {
        return row
    }
    return row.copy(supportingLine = line)
}

// What:     `@Composable private fun trackRow(...)` draws one playable track row.
// Why:      The current row gets the D42 surface background, a bold title and a 4 dp accent bar (D115), and a tap
//           selects a row (and starts it with Auto-play on select on, D129), or toggles play on the current one
//           (D124). Its box spans the pane and its text sits in the heading column (D130). In tabletop posture the
//           row's text hops clear of the hinge band while its box, fill, state layers and ring still reach the band
//           (E3, D130).
//
// In TS you'd write (pseudocode):
// ```ts
// function TrackRow(props: { row: TrackRowModel; onPlay: (index: number) => void }): UIElement;
// ```
/**
 * Draws one track row with its title, optional supporting line, and current-row treatment.
 * Tap selects the row (and starts it with Auto-play on select on, D129), or toggles play and pause on the current
 * row (D124); long press, a secondary-button press, or the menu key opens its context menu.
 *
 * @param ringed whether the keyboard focus ring is on this row.
 */
@Composable
private fun trackRow(
    row: TrackRowModel,
    onPlay: (Int) -> Unit,
    onOpenMenu: ((Int, MenuAnchorRect) -> Unit)?,
    ringed: Boolean,
) {
    /** Surface role behind the current row (D42), and transparent behind every other row. */
    val rowBackground: Color = if (row.isCurrent) {
        MaterialTheme.colorScheme.surfaceContainerLow
    } else {
        Color.Transparent
    }
    /** Whether the title is emphasised by the font's grade, true for the current row (D218). */
    val titleEmphasised: Boolean = row.isCurrent
    /** Color of the playing row's accent bar, the theme's primary role (D115). */
    val barColor: Color = MaterialTheme.colorScheme.primary
    /** Window-space bounds of this row from its last layout, or null before the row is first placed. */
    var rowBounds: MenuAnchorRect? by remember { mutableStateOf<MenuAnchorRect?>(null) }
    /**
     * Box and text insets of this row (D130): the box (fill, state layers, the ring just inside its edge, D120) spans
     * the pane even beside the crease, and the text takes the heading column, the only thing the crease moves.
     */
    val columns: TrackRowColumns = trackRowColumns(
        startClearanceDp = LocalPaneStartClearance.current.value,
        endClearanceDp = LocalPaneEndClearance.current.value,
        ordinaryInsetDp = ROW_HORIZONTAL_PADDING.value,
        ringDepthDp = FOCUS_RING_OUTSET.value,
        ringTextGapDp = TRACK_ROW_RING_TEXT_GAP_DP,
    )
    /** Action that opens this row's menu anchored to the row, or null when no menu opener is provided. */
    val openMenuForRow: (() -> Unit)? = onOpenMenu?.let { open ->
        {
            rowBounds?.let { bounds -> open(row.indexInLibrary, bounds) }
        }
    }
    /** Whether this row's track is being opened while another one goes on. */
    val opening: Boolean = LocalOpeningIndex.current == row.indexInLibrary
    // What:     `barStartDp` is how far the playing row's bar starts from the pane's start edge: the text column less
    //           the bar's own width and its gap to the text.
    // Why:      Tying the bar to the text column keeps it out of the text's way at every width, text size
    //           and beside the crease, while the text itself never moves.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const barStartDp = columns.textStartDp - PLAYING_ROW_BAR_WIDTH - PLAYING_ROW_BAR_TEXT_GAP;
    // ```
    /** Distance in dp from the pane's start edge to the start of the playing row's accent bar. */
    val barStartDp: Dp = (columns.textStartDp - PLAYING_ROW_BAR_WIDTH.value - PLAYING_ROW_BAR_TEXT_GAP.value).dp
    Box(
        modifier = Modifier
            .fillMaxWidth()
            // What:     `drawWithContent` paints the playing row's bar over the row's drawn fill and content.
            // Why:      Drawing the bar after the fill needs no layout space, so the title starts at the same column
            //           whether or not this row plays.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const drawBarOverContent = Modifier.drawWithContent((scope) => {
            //   scope.drawContent();
            //   if (row.isCurrent) scope.drawRect(barColor, barStart, barSize);
            // });
            // ```
            .drawWithContent {
                // What:     Draw the row's own fill and text first, then paint the bar on top of them.
                // Why:      The bar lies in the row's start inset, outside the text, so drawing it last reaches
                //           no glyph.
                drawContent()
                // What:     Paint the 4 dp accent bar at the row's start inset through the full row height,
                //           only for the playing row.
                // Why:      The bar is the third mark of D115 that, unlike the bold title, does not depend on
                //           the script or the font, and it spans the whole row so a taller 200% text row keeps
                //           it full height.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // if (row.isCurrent) {
                //   drawRect({ color: barColor, x: barStartPx, y: 0, width: barWidthPx, height: rowHeightPx });
                // }
                // ```
                if (row.isCurrent) {
                    /** Width of the bar in pixels. */
                    val barWidthPx: Float = PLAYING_ROW_BAR_WIDTH.toPx()
                    // What:     `layoutDirection` says whether the row starts at its left or its right edge.
                    // Why:      Drawing counts from the left, while the text starts on the right in a right-to-left
                    //           language, and the bar belongs beside the start of the text.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // const left = direction === "ltr" ? barStart : rowWidth - barStart - barWidth;
                    // ```
                    /** Left edge of the bar in pixels, on the side where the row's text starts. */
                    val barLeftPx: Float = if (layoutDirection == LayoutDirection.Ltr) {
                        barStartDp.toPx()
                    } else {
                        size.width - barStartDp.toPx() - barWidthPx
                    }
                    drawRect(
                        color = barColor,
                        topLeft = Offset(x = barLeftPx, y = 0f),
                        size = Size(width = barWidthPx, height = size.height),
                    )
                }
            },
    ) {
        Column(
            modifier = Modifier
                .fillMaxWidth()
                .onGloballyPositioned { coordinates -> rowBounds = menuAnchorOfRect(coordinates.boundsInWindow()) }
                .padding(start = columns.boxStartDp.dp, end = columns.boxEndDp.dp)
                .heightIn(min = ROW_MIN_HEIGHT)
                .background(rowBackground)
                .keyboardFocusRing(visible = ringed, shape = RectangleShape, placement = FocusRingPlacement.INSIDE)
                .focusProperties { canFocus = false }
                .combinedClickable(
                    role = Role.Button,
                    onClick = { onPlay(row.indexInLibrary) },
                    onLongClick = openMenuForRow,
                )
                .pointerInput(row.indexInLibrary, onOpenMenu) {
                    awaitPointerEventScope {
                        while (true) {
                            /** Next pointer event on this row, read before the row's own tap handling sees it. */
                            val event: PointerEvent = awaitPointerEvent()
                            if (event.type == PointerEventType.Press && event.buttons.isSecondaryPressed) {
                                openMenuForRow?.invoke()
                            }
                        }
                    }
                }
                .semantics {
                    // What:     The opening state keeps its own words while the current row names its state.
                    // Why:      The two states can meet on one row, and the opening words still need to reach TalkBack.
                    if (opening) {
                        stateDescription = OPENING_STATE_DESCRIPTION
                        // A screen reader says it also while its focus is elsewhere, such as on Play.
                        liveRegion = LiveRegionMode.Polite
                    } else if (row.isCurrent) {
                        stateDescription = CURRENT_TRACK_STATE_DESCRIPTION
                    }
                }
                .padding(
                    start = columns.textStartDp.dp - columns.boxStartDp.dp,
                    end = columns.textEndDp.dp - columns.boxEndDp.dp,
                    top = ROW_VERTICAL_PADDING,
                    bottom = ROW_VERTICAL_PADDING,
                ),
        ) {
            // What:     The title and its supporting line are one text block whose top the hinge rule measures (E3).
            // Why:      The block keeps the two lines together, and its own bounds are the text's bounds in the list.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // <div><span>{row.title}</span><span>{row.supportingLine}</span></div>
            // ```
            Column(verticalArrangement = Arrangement.spacedBy(TEXT_SPACING)) {
                Text(
                    text = row.title,
                    color = MaterialTheme.colorScheme.onSurface,
                    style = listNameStyle(
                        emphasised = titleEmphasised,
                        sizeSp = LocalAppTextSizes.current.trackTitleSp,
                    ),
                    maxLines = 2,
                    overflow = TextOverflow.Ellipsis,
                )
                if (row.supportingLine != null) {
                    Text(
                        text = row.supportingLine,
                        color = MaterialTheme.colorScheme.onSurfaceVariant,
                        style = MaterialTheme.typography.bodySmall,
                        maxLines = 2,
                        overflow = TextOverflow.Ellipsis,
                    )
                }
            }
        }
        // Drawn over the end inset, so it takes no room and nothing moves when it comes or goes.
        if (opening) {
            CircularProgressIndicator(
                modifier = Modifier
                    .align(Alignment.CenterEnd)
                    // Inside the row's end inset, as far from the edge as it goes without reaching the text, which
                    // ends where the inset begins: a rounded screen cuts off what hugs the edge.
                    .padding(end = columns.textEndDp.dp - OPENING_INDICATOR_SIZE)
                    .size(OPENING_INDICATOR_SIZE),
                strokeWidth = OPENING_INDICATOR_STROKE,
            )
        }
    }
}

// What:     `@Composable private fun subfolderHeader(...)` draws one subfolder's name and track count.
// Why:      The header is not clickable, and its primary-colored name and count line set it apart from track rows.
//           Its text hops the hinge band the same way a row's does (E3).
//
// In TS you'd write (pseudocode):
// ```ts
// function SubfolderHeader(props: { name: string; trackCount: number }): UIElement;
// ```
/**
 * Draws a non-clickable subfolder header with its name and the number of tracks under it.
 */
@Composable
private fun subfolderHeader(name: String, trackCount: Int) {
    /** Count line that reads one track in the singular and any other count in the plural. */
    val countText: String = if (trackCount == 1) "1 track" else "$trackCount tracks"
    Column(
        modifier = Modifier
            .fillMaxWidth()
            .heightIn(min = ROW_MIN_HEIGHT)
            .padding(
                start = paneStartInset(ROW_HORIZONTAL_PADDING),
                end = paneEndInset(ROW_HORIZONTAL_PADDING),
                top = HEADER_TOP_PADDING,
                bottom = HEADER_BOTTOM_PADDING,
            )
            .semantics { heading() },
    ) {
        // What:     The header's name and its count line are one text block whose top the hinge rule measures (E3).
        // Why:      The block keeps the two lines together, and its own bounds are the text's bounds in the list.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // <div><span>{name}</span><span>{countText}</span></div>
        // ```
        Column(verticalArrangement = Arrangement.spacedBy(TEXT_SPACING)) {
            Text(
                text = name,
                color = MaterialTheme.colorScheme.primary,
                style = MaterialTheme.typography.titleSmall,
                maxLines = 2,
                overflow = TextOverflow.Ellipsis,
            )
            Text(
                text = countText,
                color = MaterialTheme.colorScheme.onSurfaceVariant,
                style = MaterialTheme.typography.bodySmall,
            )
        }
    }
}

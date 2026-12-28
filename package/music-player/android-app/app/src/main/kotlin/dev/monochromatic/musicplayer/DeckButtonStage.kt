//! The stage that holds the page, the deck and the round button, and decides which of the two stands there (D162).
//!
//! The deck is composed and measured once, and has one place: the bottom of the stage, or of its start pane. A tall
//! window keeps that place free under the list; in a short one the button stands there, and the opened deck lies over
//! the list. Only layer properties and drawing change in the motion, so no frame of it composes or lays out the deck.
package dev.monochromatic.musicplayer

// What:     The imports of Compose's layout, drawing and input pieces.
// Why:      `SubcomposeLayout` composes its children during measurement, one after another, so the page is measured
//           knowing what the deck came to in the same pass. Its sibling `Layout` composes everything first.
//
// In TS you'd write (pseudocode):
// ```ts
// // A container component that measures the deck, decides, then renders the page with the answer.
// ```
import android.util.Log
import androidx.activity.compose.PredictiveBackHandler
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.displayCutout
import androidx.compose.foundation.layout.exclude
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.navigationBars
import androidx.compose.foundation.layout.statusBars
import androidx.compose.foundation.layout.union
import androidx.compose.material3.MaterialTheme
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.derivedStateOf
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.withFrameNanos
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Rect
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.ClipOp
import androidx.compose.ui.graphics.CompositingStrategy
import androidx.compose.ui.graphics.Outline
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.PathOperation
import androidx.compose.ui.graphics.RectangleShape
import androidx.compose.ui.graphics.Shape
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.graphics.drawscope.clipPath
import androidx.compose.ui.layout.SubcomposeLayout
import androidx.compose.ui.layout.layout
import androidx.compose.ui.layout.onGloballyPositioned
import androidx.compose.ui.layout.positionInWindow
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
// What:     `import androidx.compose.ui.semantics.traversalIndex` is the number Compose sorts nodes by in the order
//           it gives Android for TalkBack.
// Why:      The round button takes the unfolded deck's own number so a screen reader reaches it where the deck stood.
//
// In TS you'd write (pseudocode):
// ```ts
// import { traversalIndex } from "compose/ui/semantics";
// ```
import androidx.compose.ui.semantics.traversalIndex
import androidx.compose.ui.unit.Constraints
import androidx.compose.ui.unit.Density
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.LayoutDirection
import androidx.compose.ui.unit.dp
import dev.monochromatic.musicplayer.core.DeckButtonValues
import dev.monochromatic.musicplayer.core.DeckPoint
import dev.monochromatic.musicplayer.core.arcCentre
import dev.monochromatic.musicplayer.core.deckButtonDescription
import dev.monochromatic.musicplayer.core.isShortWindow
import dev.monochromatic.musicplayer.core.revealRadius
import kotlin.math.roundToInt
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.launch

/** Test tag of the round button. */
internal const val DECK_BUTTON_TAG: String = "deck-button"

/** Share of the way back to the button that a half-made Back gesture shows at its furthest. */
private const val BACK_PREVIEW: Float = 0.3f

/** Tag of the log lines about the button. */
private const val DECK_BUTTON_LOG_TAG: String = "DeckButton"

/** Which piece a subcomposition holds; `SubcomposeLayout` tells them apart by these keys. */
private enum class StageSlot {
    /** The transport deck. */
    DECK,

    /** Everything else on the screen. */
    PAGE,

    /** The thin edge of the deck where it lies over something. */
    EDGE,

    /** The round button. */
    FACE,
}

/**
 * Where the pieces stand, in stage pixels. A plain record, so an unchanged layout redraws nothing.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * type DeckGeometry = { deck: Rect; button: Point; radius: number };
 * ```
 */
data class DeckGeometry(
    val deck: Rect = Rect.Zero,
    val button: Offset = Offset.Zero,
    val buttonRadius: Float = 0f,
)

/** One frame of the motion: the rectangle that travels and the circle that shows it. */
private data class DeckPose(val rect: Rect, val centre: Offset, val radius: Float)

/** Whether the circle no longer cuts anything off the deck in its place, so it looks as it does under a list. */
private fun DeckButtonState.isAtRestOpen(): Boolean = travelNow == 1f && growNow == 1f

/** The frame the moving numbers stand at now. Reading them here makes the caller's layer or drawing follow. */
private fun DeckButtonState.pose(): DeckPose {
    /** Places measured by the last layout. */
    val at: DeckGeometry = geometry
    /** Middle of the circle on its arc. */
    val centre: DeckPoint = arcCentre(
        from = DeckPoint(at.button.x, at.button.y),
        to = DeckPoint(at.deck.center.x, at.deck.center.y),
        travelled = travelNow,
    )
    /** The same middle as an offset. */
    val moved = Offset(centre.x, centre.y)
    return DeckPose(
        rect = at.deck.translate(moved - at.deck.center),
        centre = moved,
        radius = revealRadius(at.buttonRadius, at.deck.width, at.deck.height, growNow),
    )
}

/** The visible part, the deck's rectangle cut by the circle, moved so that [origin] is at zero. */
private fun DeckPose.visiblePath(origin: Offset): Path {
    /** Outline of the deck. */
    val deck = Path().apply { addRect(rect.translate(-origin)) }
    /** Outline of the circle. */
    val circle = Path().apply { addOval(Rect(centre - origin, radius)) }
    // What:     `Path.combine(Intersect, ..)` is the area that lies in both paths.
    return Path.combine(PathOperation.Intersect, deck, circle)
}

/** The clip and shadow outline of the deck's layer. */
private data class DeckShape(val pose: DeckPose) : Shape {
    /** Returns the visible part of the deck as the outline of its layer. */
    override fun createOutline(size: Size, layoutDirection: LayoutDirection, density: Density): Outline =
        Outline.Generic(pose.visiblePath(origin = pose.rect.topLeft))
}

/**
 * Draws [page] and, either under its list or over it, [deck] or the round button that stands for it.
 *
 * What:     A `@Composable` function with two parameters that are themselves composables, TS's render props.
 *           `page` receives the composable to put where the deck stood.
 * Why:      The page keeps its own columns; only the deck's place in them is a gap of the deck's height.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * function deckStage(props: { state: DeckButtonState; dockShare: number; between: number; face: DeckFace;
 *     modeText: string; deck: () => View; page: (slot: () => View) => View; onOccupied(height: number): void;
 *     paneEnd?: number; keyboard?: Insets; faceTraversalIndex?: number | null }): View
 * ```
 *
 * @param state what the button remembers.
 * @param dockShare share of the stage's width the deck takes: 1, or half for two panes.
 * @param between height between the list and the deck under it that is not the list's: the seams or the gap.
 * @param face what the button shows.
 * @param modeText the mode as the deck words it.
 * @param deck the transport deck.
 * @param page everything else; it must place the slot it is given where the deck stands.
 * @param onOccupied receives the height of the bottom strip that messages keep above.
 * @param paneEnd room the start pane of two keeps free at its end, for the crease.
 * @param keyboard the keyboard's insets where [modifier] lifts the stage above the keyboard, so the bar below it is
 *     not counted a second time.
 * @param faceTraversalIndex the reading-order number the round button takes in an unfolded page, or null to keep
 *     geometry order on the folded cover.
 */
@Composable
internal fun deckStage(
    state: DeckButtonState,
    dockShare: Float,
    between: Dp,
    face: DeckFace,
    modeText: String,
    deck: @Composable () -> Unit,
    onOccupied: (Dp) -> Unit,
    modifier: Modifier = Modifier,
    paneEnd: Dp = 0.dp,
    keyboard: WindowInsets = WindowInsets(0),
    faceTraversalIndex: Float? = null,
    page: @Composable (slot: @Composable () -> Unit) -> Unit,
) {
    /** Whether the button and the deck may travel, or change places at once (D172). */
    val bigMotion: Boolean by rememberBigMotion()
    /** Height of one usual track row. */
    val rowPx: Int = usualTrackRowHeightPx()
    /** Pixels per dp and per sp. */
    val density: Density = LocalDensity.current
    /** Scope that finishes the motion after a Back gesture is taken back. */
    val scope = rememberCoroutineScope()
    /** Navigation bar and cutouts, less what the keyboard already lifted the stage above. */
    val bars: WindowInsets = WindowInsets.navigationBars.union(WindowInsets.displayCutout).exclude(keyboard)
    /** Status bar. */
    val statusBar: WindowInsets = WindowInsets.statusBars
    // What:     `LaunchedEffect(keys)` runs its block when the keys change and cancels the run before it.
    // Why:      A change of mind midway starts the new motion from where the old one stood.
    LaunchedEffect(state.decided, state.short, state.open, bigMotion) {
        if (!state.decided) {
            return@LaunchedEffect
        }
        if (!state.short) {
            state.open = false
        }
        Log.i(DECK_BUTTON_LOG_TAG, "short=${state.short} open=${state.open}")
        state.settle(moves = (state.settled || state.restoredShort != null) && bigMotion)
        // The first frame shows where things are; only what changes after it moves.
        withFrameNanos { }
        state.settled = true
    }
    // What:     `PredictiveBackHandler` receives Android's Back gesture while it is being made: `progress` is a
    //           stream of events that ends when the person lets go, and is cancelled when they take it back.
    // Why:      The deck shows where it is going, and Back closes the deck before it does anything else.
    PredictiveBackHandler(enabled = state.expanded) { progress ->
        try {
            progress.collect { event ->
                if (bigMotion) {
                    state.travel.snapTo(1f - event.progress * BACK_PREVIEW)
                }
            }
            state.close()
        } catch (cancelled: CancellationException) {
            Log.i(DECK_BUTTON_LOG_TAG, "back gesture taken back", cancelled)
            scope.launch { state.settle(moves = bigMotion) }
            throw cancelled
        }
    }

    /** Whether the deck shows at all; derived, so frames of the motion do not lay the stage out again. */
    val deckShows: Boolean by remember(state) {
        derivedStateOf { !state.short || state.open || state.travelNow > 0f || state.growNow > 0f }
    }
    /** Whether the button's face shows. */
    val faceShows: Boolean by remember(state) {
        derivedStateOf { state.faceNow > 0f || (state.short && !state.open) }
    }
    /** Colour of the thin edge. */
    val outline: Color = MaterialTheme.colorScheme.outline
    /** Fill of the round button. */
    val buttonColor: Color = MaterialTheme.colorScheme.secondaryContainer
    /** Gap the page puts where the deck stands. */
    val slot: @Composable () -> Unit = {
        // What:     `layout { }` reports a size of its own for an empty element.
        // Why:      The gap is as high as the deck measured in this same pass, or nothing in a short window.
        Box(
            modifier = Modifier.layout { measurable, constraints ->
                // A column measures its header and this gap before its weighted list, so the header's height of this
                // very pass is known here, and a short window never shows the docked deck first.
                if (state.headerPx > 0) {
                    state.short = isShortWindow(
                        listRoomPx = state.stagePx - state.headerPx - state.dockedPx - between.roundToPx(),
                        rowPx = rowPx,
                        slackPx = DeckButtonValues.RETURN_SLACK_DP.dp.roundToPx(),
                        wasShort = state.short,
                    )
                    state.decided = true
                }
                /** Height given to what is measured here. */
                val height: Int = (if (state.short) 0 else state.dockedPx)
                    .coerceIn(constraints.minHeight, constraints.maxHeight)
                /** The measured element. */
                val placed = measurable.measure(Constraints.fixed(constraints.maxWidth, height))
                layout(placed.width, placed.height) { placed.place(0, 0) }
            },
        )
    }
    /** Everything but the deck and the button. */
    val pageContent: @Composable () -> Unit = { page(slot) }
    /** The round button with its quarters. */
    val faceContent: @Composable () -> Unit = {
        /** What a screen reader says for the button. */
        val spoken: String = deckButtonDescription(title = face.title, status = face.status, mode = modeText)
        Box(
            modifier = Modifier
                .testTag(DECK_BUTTON_TAG)
                .drawBehind {
                    /** The frame drawn now. */
                    val pose: DeckPose = state.pose()
                    /** Stage position of the top left corner of the button. */
                    val origin: Offset = pose.centre - Offset(size.width / 2, size.height / 2)
                    /** Part of the deck that shows. */
                    val shown: Path = pose.visiblePath(origin = origin)
                    drawPath(path = shown, color = buttonColor)
                    drawPath(path = shown, color = outline, style = Stroke(DeckButtonValues.EDGE_DP.dp.toPx()))
                }
                .clickable(role = Role.Button, onClickLabel = "Open the playback controls") { state.open = true }
                .semantics(mergeDescendants = true) {
                    contentDescription = spoken
                    // An unfolded page gives the button its deck's place in reading order; the cover keeps none.
                    if (faceTraversalIndex != null) {
                        traversalIndex = faceTraversalIndex
                    }
                },
        ) {
            deckButtonQuarters(face)
        }
    }

    /** The thin edge around what shows of a deck that lies over something, or travels. */
    val edgeContent: @Composable () -> Unit = {
        Spacer(
            modifier = Modifier.fillMaxSize().drawBehind {
                if (state.short || !state.isAtRestOpen()) {
                    /** Part of the deck that shows. */
                    val shown: Path = state.pose().visiblePath(origin = Offset.Zero)
                    // Only the half of the stroke outside the deck is drawn, so the deck's own pixels are those of a
                    // tall window, and along the window's edge the edge falls outside the window.
                    clipPath(path = shown, clipOp = ClipOp.Difference) {
                        drawPath(path = shown, color = outline, style = Stroke(DeckButtonValues.EDGE_DP.dp.toPx() * 2))
                    }
                }
            },
        )
    }

    SubcomposeLayout(
        modifier = modifier.onGloballyPositioned { coordinates ->
            state.stageInWindow = coordinates.positionInWindow()
        },
    ) { constraints ->
        /** Width of the stage. */
        val width: Int = constraints.maxWidth
        /** Height given to what is measured here. */
        val height: Int = constraints.maxHeight
        /** True in a right to left layout. */
        val rtl: Boolean = layoutDirection == LayoutDirection.Rtl
        /** Height taken by the system at the bottom. */
        val bottomBar: Int = bars.getBottom(this)
        /** Room kept between the button and the edges. */
        val margin: Int = DeckButtonValues.MARGIN_DP.dp.roundToPx()
        /** Width and height of the button. */
        val diameter: Int = DeckButtonValues.DIAMETER_DP.dp.roundToPx()
        // A row of two equal panes rounds the second one and gives the first what is left; the deck takes the first.
        /** Width of the deck. */
        val deckWidth: Int = width - (width * (1f - dockShare)).roundToInt()
        // The header is measured after the deck, with the page; a changed height is read here by measuring again.
        /** Height the deck never covers: the top row or header over the list, and the status bar in any case. */
        val covered: Int = maxOf(state.headerPx, statusBar.getTop(this))
        /** The measured deck, as high as what is below the header at most, where it scrolls. */
        val deckPlaced = subcompose(StageSlot.DECK, deck).first().measure(
            Constraints(
                minWidth = deckWidth,
                maxWidth = deckWidth,
                maxHeight = (height - covered).coerceAtLeast(0),
            ),
        )
        state.dockedPx = deckPlaced.height
        state.stagePx = height
        /** The measured page. */
        val pagePlaced = subcompose(StageSlot.PAGE, pageContent).first().measure(constraints)

        state.clearancePx = if (state.short) bottomBar + diameter + 2 * margin else 0

        /** Left edge of the deck: the start pane is on the right in a right-to-left layout. */
        val deckLeft: Int = if (rtl) width - deckWidth else 0
        /** Where the deck stands. */
        val deckAt = Rect(
            offset = Offset(deckLeft.toFloat(), (height - deckPlaced.height).toFloat()),
            size = Size(deckWidth.toFloat(), deckPlaced.height.toFloat()),
        )
        // The end of a whole-width deck is the window's edge, with its bar; that of a pane's is the crease.
        /** Room between the deck's end and where the button's margin starts. */
        val endRoom: Int = when {
            dockShare < 1f -> paneEnd.roundToPx()
            rtl -> bars.getLeft(this, layoutDirection)
            else -> bars.getRight(this, layoutDirection)
        }
        /** Distance of the button centre from the deck's end. */
        val fromEnd: Float = endRoom + margin + diameter / 2f
        /** Centre of the button at rest, in the lower end corner of the area the deck takes. */
        val button = Offset(
            x = if (rtl) deckAt.left + fromEnd else deckAt.right - fromEnd,
            y = height - bottomBar - margin - diameter / 2f,
        )
        state.geometry = DeckGeometry(deck = deckAt, button = button, buttonRadius = diameter / 2f)
        // Messages keep above the deck, under the list or over it, and above the button that stands for it.
        state.occupiedPx = if (!state.short || state.open) deckPlaced.height else bottomBar + margin + diameter
        /** The measured button. */
        val facePlaced = subcompose(StageSlot.FACE, faceContent).first().measure(Constraints.fixed(diameter, diameter))
        /** The measured edge. */
        val edgePlaced = subcompose(StageSlot.EDGE, edgeContent).first().measure(constraints)
        layout(width, height) {
            pagePlaced.place(0, 0)
            if (deckShows) {
                // What:     `placeWithLayer` places an element in a layer of its own whose block sets where and how it
                //           is drawn; the block runs again when a value it read changes, without a new layout.
                deckPlaced.placeWithLayer(0, 0) {
                    /** The frame drawn now. */
                    val pose: DeckPose = state.pose()
                    translationX = pose.rect.left
                    translationY = pose.rect.top
                    /** True while nothing moves. */
                    val rests: Boolean = state.isAtRestOpen()
                    shape = if (rests) RectangleShape else DeckShape(pose)
                    clip = !rests
                    /** True where the deck borders something it lies over. */
                    val floats: Boolean = state.short || !rests
                    shadowElevation = if (floats) DeckButtonValues.ELEVATION_DP.dp.toPx() else 0f
                }
                // Over the deck's shadow, so the thin edge keeps its colour.
                edgePlaced.place(0, 0)
            }
            if (faceShows) {
                facePlaced.placeWithLayer(0, 0) {
                    /** The frame drawn now. */
                    val pose: DeckPose = state.pose()
                    translationX = pose.centre.x - diameter / 2f
                    translationY = pose.centre.y - diameter / 2f
                    alpha = state.faceNow
                    // The face is larger than its node while it grows, so the alpha may not cut it to the node.
                    compositingStrategy = CompositingStrategy.ModulateAlpha
                    /** True while nothing moves. */
                    val rests: Boolean = state.travelNow == 0f && state.growNow == 0f
                    shape = androidx.compose.foundation.shape.CircleShape
                    shadowElevation = if (rests) DeckButtonValues.ELEVATION_DP.dp.toPx() else 0f
                }
            }
        }
    }
    LaunchedEffect(state.occupiedPx) { onOccupied(with(density) { state.occupiedPx.toDp() }) }
}

//! The stage that holds the page, the deck and the round button, and decides which of the two stands there (D162).
//!
//! The deck is composed once. Its place is either under the list (tall window) or in a card that floats over it
//! (short window). Between the two only layer properties and drawing change, so no frame of the motion composes or
//! lays out the deck anew.
package dev.monochromatic.musicplayer

// What:     The imports of Compose's layout, drawing and input pieces.
// Why:      `SubcomposeLayout` composes its children during measurement, one after another, so the page is measured
//           knowing what the deck came to in the same pass. Its sibling `Layout` composes everything first.
//
// In TS you'd write (pseudocode):
// ```ts
// // A container component that measures the deck, decides, then renders the page with the answer.
// ```
import android.provider.Settings
import android.util.Log
import androidx.activity.compose.PredictiveBackHandler
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.consumeWindowInsets
import androidx.compose.foundation.layout.displayCutout
import androidx.compose.foundation.layout.navigationBars
import androidx.compose.foundation.layout.statusBars
import androidx.compose.foundation.layout.systemGestures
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
import androidx.compose.ui.draw.drawWithContent
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Rect
import androidx.compose.ui.geometry.RoundRect
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.geometry.lerp
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.CompositingStrategy
import androidx.compose.ui.graphics.Outline
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.PathOperation
import androidx.compose.ui.graphics.RectangleShape
import androidx.compose.ui.graphics.Shape
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.layout.SubcomposeLayout
import androidx.compose.ui.layout.layout
import androidx.compose.ui.layout.onGloballyPositioned
import androidx.compose.ui.layout.positionInWindow
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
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
import dev.monochromatic.musicplayer.core.keptInside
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

    /** The round button. */
    FACE,
}

/**
 * Where the pieces stand, in stage pixels. A plain record, so an unchanged layout redraws nothing.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * type DeckGeometry = { card: Rect; docked: Rect; button: Point; radius: number; room: Rect; stage: Rect };
 * ```
 */
data class DeckGeometry(
    val card: Rect = Rect.Zero,
    val docked: Rect = Rect.Zero,
    val button: Offset = Offset.Zero,
    val buttonRadius: Float = 0f,
    /** The window less its status and navigation bars and the card's margin, which a travelling card stays in. */
    val room: Rect = Rect.Zero,
    /** The whole stage, which the docked deck fills to its bottom edge. */
    val stage: Rect = Rect.Zero,
)

/** One frame of the motion: the rectangle that travels, the circle that shows it, and the card's corner. */
private data class DeckPose(val rect: Rect, val centre: Offset, val radius: Float, val corner: Float)

/** Whether the circle no longer cuts anything off a docked rectangle, so the deck looks as it always did. */
private fun DeckButtonState.isAtRestDocked(): Boolean =
    dockNow == 1f && travelNow == 1f && growNow == 1f

/** The frame the moving numbers stand at now. Reading them here makes the caller's layer or drawing follow. */
private fun DeckButtonState.pose(density: Density): DeckPose {
    /** Places measured by the last layout. */
    val at: DeckGeometry = geometry
    // What:     `lerp(a, b, f)` is the value the share `f` of the way from `a` to `b`.
    /** The card between its floating and its docked place. */
    val open: Rect = lerp(at.card, at.docked, dockNow)
    /** Middle of the circle on its arc. */
    val centre: DeckPoint = arcCentre(
        from = DeckPoint(at.button.x, at.button.y),
        to = DeckPoint(open.center.x, open.center.y),
        travelled = travelNow,
    )
    /** The same middle as an offset. */
    val moved = Offset(centre.x, centre.y)
    // Toward the docked place the room widens to the whole stage, at whose bottom edge the deck stands.
    /** Edges the card stays inside at this frame. */
    val room: Rect = lerp(at.room, at.stage, dockNow)
    /** The card carried with the circle, before it is kept inside. */
    val carried: Rect = open.translate(moved - open.center)
    /** Top left corner of the card after it is kept inside. */
    val kept = Offset(
        x = keptInside(start = carried.left, size = carried.width, from = room.left, to = room.right),
        y = keptInside(start = carried.top, size = carried.height, from = room.top, to = room.bottom),
    )
    return DeckPose(
        rect = Rect(offset = kept, size = carried.size),
        centre = moved,
        radius = revealRadius(at.buttonRadius, open.width, open.height, growNow),
        corner = with(density) { DeckButtonValues.CARD_CORNER_DP.dp.toPx() } * (1f - dockNow),
    )
}

/** The visible part, the rounded rectangle cut by the circle, moved so that [origin] is at zero. */
private fun DeckPose.visiblePath(origin: Offset): Path {
    /** Outline of the card. */
    val card = Path().apply { addRoundRect(RoundRect(rect.translate(-origin), CornerRadius(corner))) }
    /** Outline of the circle. */
    val circle = Path().apply { addOval(Rect(centre - origin, radius)) }
    // What:     `Path.combine(Intersect, ..)` is the area that lies in both paths.
    return Path.combine(PathOperation.Intersect, card, circle)
}

/** The clip and shadow outline of the deck's layer. */
private data class DeckShape(val pose: DeckPose) : Shape {
    /** Returns the visible part of the card as the outline of its layer. */
    override fun createOutline(size: Size, layoutDirection: LayoutDirection, density: Density): Outline =
        Outline.Generic(pose.visiblePath(origin = pose.rect.topLeft))
}

/** Whether the system lets things move: the animator duration scale is not zero. */
private fun animationsOn(context: android.content.Context): Boolean =
    Settings.Global.getFloat(context.contentResolver, Settings.Global.ANIMATOR_DURATION_SCALE, 1f) != 0f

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
 *     modeText: string; deck: () => View; page: (slot: () => View) => View; onOccupied(height: number): void }): View
 * ```
 *
 * @param state what the button remembers.
 * @param dockShare share of the stage's width the docked deck takes: 1, or half for two panes.
 * @param between height between the list and the docked deck that is not the list's: the seams or the gap.
 * @param face what the button shows.
 * @param modeText the mode as the deck words it.
 * @param deck the transport deck.
 * @param page everything else; it must place the slot it is given at the deck's docked spot.
 * @param onOccupied receives the height of the bottom strip that messages keep above.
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
    page: @Composable (slot: @Composable () -> Unit) -> Unit,
) {
    /** Context the animation setting is read from. */
    val context = LocalContext.current
    /** Height of one usual track row. */
    val rowPx: Int = usualTrackRowHeightPx()
    /** Pixels per dp and per sp. */
    val density: Density = LocalDensity.current
    /** Scope that finishes the motion after a Back gesture is taken back. */
    val scope = rememberCoroutineScope()
    /** Navigation bar and cutouts. */
    val bars: WindowInsets = WindowInsets.navigationBars.union(WindowInsets.displayCutout)
    /** Status bar. */
    val statusBar: WindowInsets = WindowInsets.statusBars
    /** Edges the system takes gestures from, and the navigation bar. */
    val gestures: WindowInsets = WindowInsets.systemGestures.union(WindowInsets.navigationBars)

    // What:     `LaunchedEffect(keys)` runs its block when the keys change and cancels the run before it.
    // Why:      A change of mind midway starts the new motion from where the old one stood.
    LaunchedEffect(state.decided, state.short, state.open) {
        if (!state.decided) {
            return@LaunchedEffect
        }
        if (!state.short) {
            state.open = false
        }
        Log.i(DECK_BUTTON_LOG_TAG, "short=${state.short} open=${state.open}")
        state.settle(moves = (state.settled || state.restoredShort != null) && animationsOn(context))
        // The first frame shows where things are; only what changes after it moves.
        withFrameNanos { }
        state.settled = true
    }
    // What:     `PredictiveBackHandler` receives Android's Back gesture while it is being made: `progress` is a
    //           stream of events that ends when the person lets go, and is cancelled when they take it back.
    // Why:      The card shows where it is going, and Back closes the deck before it does anything else.
    PredictiveBackHandler(enabled = state.expanded) { progress ->
        try {
            progress.collect { event ->
                if (animationsOn(context)) {
                    state.travel.snapTo(1f - event.progress * BACK_PREVIEW)
                }
            }
            state.close()
        } catch (cancelled: CancellationException) {
            Log.i(DECK_BUTTON_LOG_TAG, "back gesture taken back", cancelled)
            scope.launch { state.settle(moves = animationsOn(context)) }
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
    /** Gap the page puts where the docked deck stands. */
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
    /** The deck, composed once for both places. */
    val deckContent: @Composable () -> Unit = {
        Box(
            modifier = Modifier
                // A floating card stands clear of the system bars itself, so the deck inside adds no padding.
                .then(if (state.floating) Modifier.consumeWindowInsets(gestures) else Modifier)
                .drawWithContent {
                    drawContent()
                    if (!state.isAtRestDocked()) {
                        /** The frame drawn now. */
                        val pose: DeckPose = state.pose(this)
                        drawPath(
                            path = pose.visiblePath(origin = pose.rect.topLeft),
                            color = outline,
                            style = Stroke(DeckButtonValues.EDGE_DP.dp.toPx()),
                        )
                    }
                },
            propagateMinConstraints = true,
        ) {
            deck()
        }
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
                    val pose: DeckPose = state.pose(this)
                    /** Stage position of the top left corner of the button. */
                    val origin: Offset = pose.centre - Offset(size.width / 2, size.height / 2)
                    /** Part of the card that shows. */
                    val shown: Path = pose.visiblePath(origin = origin)
                    drawPath(path = shown, color = buttonColor)
                    drawPath(path = shown, color = outline, style = Stroke(DeckButtonValues.EDGE_DP.dp.toPx()))
                }
                .clickable(role = Role.Button, onClickLabel = "Open the playback controls") { state.open = true }
                .semantics(mergeDescendants = true) { contentDescription = spoken },
        ) {
            deckButtonQuarters(face)
        }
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
        /** Width taken by the system on the side of the button. */
        val endBar: Int = if (rtl) bars.getLeft(this, layoutDirection) else bars.getRight(this, layoutDirection)
        /** Room kept between the card or button and the edges. */
        val margin: Int = DeckButtonValues.MARGIN_DP.dp.roundToPx()
        /** Width and height of the button. */
        val diameter: Int = DeckButtonValues.DIAMETER_DP.dp.roundToPx()
        /** Width of the docked deck. */
        val dockWidth: Int = (width * dockShare).roundToInt()
        /** Width of the floating card. */
        val cardWidth: Int = minOf(width - 2 * margin, DeckButtonValues.CARD_MAX_WIDTH_DP.dp.roundToPx())
        /** The docked height holds as long as the width and the text scale do. */
        val key = "$dockWidth/$fontScale"
        /** True when this pass measures the deck as docked. */
        val asDock: Boolean = !state.short || state.dockedKey != key
        state.floating = !asDock
        /** Width the deck is measured at. */
        val deckWidth: Int = if (asDock) dockWidth else cardWidth
        /** Most height a floating card may take. */
        val cardRoom: Int = height - statusBar.getTop(this) - bottomBar - 2 * margin
        /** The measured deck. */
        val deckPlaced = subcompose(StageSlot.DECK, deckContent).first().measure(
            Constraints(
                minWidth = deckWidth,
                maxWidth = deckWidth,
                maxHeight = (if (asDock) height else cardRoom).coerceAtLeast(0),
            ),
        )
        if (asDock) {
            state.dockedPx = deckPlaced.height
            state.dockedKey = key
        }
        state.stagePx = height
        /** The measured page. */
        val pagePlaced = subcompose(StageSlot.PAGE, pageContent).first().measure(constraints)

        state.clearancePx = if (state.short) bottomBar + diameter + 2 * margin else 0

        /** Docked deck: the bottom of the start pane, which is on the right in a right-to-left layout. */
        val dockLeft: Float = if (rtl) (width - dockWidth).toFloat() else 0f
        /** Where the docked deck stands. */
        val docked = Rect(
            offset = Offset(dockLeft, (height - state.dockedPx).toFloat()),
            size = Size(dockWidth.toFloat(), state.dockedPx.toFloat()),
        )
        /** Height of the floating card. */
        val cardHeight: Int = if (asDock) minOf(deckPlaced.height, cardRoom.coerceAtLeast(0)) else deckPlaced.height
        /** Outline of the card. */
        val card = Rect(
            offset = Offset((width - cardWidth) / 2f, (height - bottomBar - margin - cardHeight).toFloat()),
            size = Size(cardWidth.toFloat(), cardHeight.toFloat()),
        )
        /** Distance of the button centre from its side edge. */
        val fromEnd: Float = endBar + margin + diameter / 2f
        /** Centre of the button at rest. */
        val button = Offset(if (rtl) fromEnd else width - fromEnd, height - bottomBar - margin - diameter / 2f)
        /** Edges the card stays inside at this frame. */
        val room = Rect(
            left = margin.toFloat(),
            top = (statusBar.getTop(this) + margin).toFloat(),
            right = (width - margin).toFloat(),
            bottom = (height - bottomBar - margin).toFloat(),
        )
        state.geometry = DeckGeometry(
            card = card,
            docked = docked,
            button = button,
            buttonRadius = diameter / 2f,
            room = room,
            stage = Rect(0f, 0f, width.toFloat(), height.toFloat()),
        )
        state.cardInWindow = card.translate(state.stageInWindow)
        // Messages keep above the open card, above the button when they share its pane, and above the system bar.
        state.occupiedPx = when {
            !state.short -> state.dockedPx
            state.open -> height - card.top.roundToInt()
            dockShare < 1f -> bottomBar
            else -> bottomBar + margin + diameter
        }
        /** The measured button. */
        val facePlaced = subcompose(StageSlot.FACE, faceContent).first().measure(Constraints.fixed(diameter, diameter))
        layout(width, height) {
            pagePlaced.place(0, 0)
            if (deckShows) {
                // What:     `placeWithLayer` places an element in a layer of its own whose block sets where and how it
                //           is drawn; the block runs again when a value it read changes, without a new layout.
                deckPlaced.placeWithLayer(0, 0) {
                    /** The frame drawn now. */
                    val pose: DeckPose = state.pose(this)
                    translationX = pose.rect.left
                    translationY = pose.rect.top
                    /** True while nothing moves. */
                    val rests: Boolean = state.isAtRestDocked()
                    shape = if (rests) RectangleShape else DeckShape(pose)
                    clip = !rests
                    shadowElevation = if (rests) 0f else DeckButtonValues.ELEVATION_DP.dp.toPx()
                }
            }
            if (faceShows) {
                facePlaced.placeWithLayer(0, 0) {
                    /** The frame drawn now. */
                    val pose: DeckPose = state.pose(this)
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

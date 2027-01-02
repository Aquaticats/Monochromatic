//! The stage that holds the page, the deck and the round button, and decides which of the two stands there (D162).
//!
//! The deck is composed and measured once, and has one place: the bottom of the stage, or of its start pane. A tall
//! window keeps that place free under the list; in a short one the generated `DeckAsAButton` screen draws the round
//! button and the card that travels into the deck's place. The hand-written deck is the card's content until the
//! generated player panel takes its place.
package dev.monochromatic.musicplayer

// What:     `import android.util.Log` writes the stage's short/open decisions to logcat.
// Why:      The capture tools and a debugger read which form the stage chose and a returned back gesture.
//
// In TS you'd write (pseudocode):
// ```ts
// import { log } from 'android/util';
// ```
import android.util.Log

// What:     `import androidx.activity.compose.PredictiveBackHandler` receives Android's back gesture while it is made.
// Why:      The deck shows the back gesture's pull and closes when the person lets go.
//
// In TS you'd write (pseudocode):
// ```ts
// import { PredictiveBackHandler } from 'androidx/activity/compose';
// ```
import androidx.activity.compose.PredictiveBackHandler

// What:     `import androidx.compose.animation.core.Animatable`, `FastOutSlowInEasing` and `tween` drive the pull back
//           to zero when a back gesture is taken back.
// Why:      D162's back gesture retraces the same eased path as opening.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Animatable, FastOutSlowInEasing, tween } from '@compose/animation';
// ```
import androidx.compose.animation.core.Animatable
import androidx.compose.animation.core.AnimationVector1D
import androidx.compose.animation.core.FastOutSlowInEasing
import androidx.compose.animation.core.tween

// What:     `import androidx.compose.foundation.layout.WindowInsets`, `displayCutout`, `exclude`, `navigationBars`,
//           `statusBars` and `union` name the system areas the deck and button keep clear of.
// Why:      The generated button keeps clear of the navigation bar, cutouts and the keyboard, and the card keeps
//           clear of the top row and status bar.
//
// In TS you'd write (pseudocode):
// ```ts
// import { WindowInsets, displayCutout, navigationBars, statusBars, union, exclude } from '@compose/foundation/layout';
// ```
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.displayCutout
import androidx.compose.foundation.layout.exclude
import androidx.compose.foundation.layout.navigationBars
import androidx.compose.foundation.layout.statusBars
import androidx.compose.foundation.layout.union

// What:     `import androidx.compose.runtime.Composable` and `CompositionLocalProvider` draw the stage and provide its
//           round-button state to the deck and lists.
// Why:      The stage reads Compose locals and hands the state down without threading it through every composable.
//
// In TS you'd write (pseudocode):
// ```ts
// import { CompositionLocalProvider } from '@compose/runtime';
// ```
import androidx.compose.runtime.Composable

// What:     `import androidx.compose.runtime.LaunchedEffect` runs effects keyed on the stage's decisions.
// Why:      A changed short window closes the open flag and a back gesture's return animates outside composition.
//
// In TS you'd write (pseudocode):
// ```ts
// import { useEffect } from '@compose/runtime';
// ```
import androidx.compose.runtime.LaunchedEffect

// What:     `import androidx.compose.runtime.SideEffect` runs after composition.
// Why:      The card-mount flags change after the screen has drawn, never during composition.
//
// In TS you'd write (pseudocode):
// ```ts
// import { useEffect } from '@compose/runtime';
// ```
import androidx.compose.runtime.SideEffect

// What:     `import androidx.compose.runtime.getValue`, `mutableStateOf`, `remember`, `setValue` bring Compose's
//           remembered state.
// Why:      The stage remembers whether the generated card is mounted and whether it has arrived.
//
// In TS you'd write (pseudocode):
// ```ts
// import { useMemo, useState } from '@compose/runtime';
// ```
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.runtime.withFrameNanos

// What:     `import androidx.compose.ui.Modifier` and `compose.ui.geometry` supply the stage's modifier and rectangles.
// Why:      The stage places the page, deck and card and records where the deck stands for outside presses.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Modifier, Offset, Rect, Size } from '@compose/ui';
// ```
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Rect
import androidx.compose.ui.geometry.Size

// What:     `import androidx.compose.ui.layout.SubcomposeLayout` measures the deck before the page so the page knows
//           whether the window is short.
// Why:      One measure pass decides the deck's place and the page's gap under the list.
//
// In TS you'd write (pseudocode):
// ```ts
// import { SubcomposeLayout } from '@compose/ui/layout';
// ```
import androidx.compose.ui.layout.SubcomposeLayout
import androidx.compose.ui.layout.layout

// What:     `import androidx.compose.ui.layout.onGloballyPositioned` and `positionInWindow` record the stage's place.
// Why:      Outside presses are compared with the deck's place in window coordinates.
//
// In TS you'd write (pseudocode):
// ```ts
// import { onGloballyPositioned, positionInWindow } from '@compose/ui/layout';
// ```
import androidx.compose.ui.layout.onGloballyPositioned
import androidx.compose.ui.layout.positionInWindow

// What:     `import androidx.compose.ui.platform.LocalDensity`, `LocalLayoutDirection`, `LocalWindowInfo` read the
//           device's measurements and reading direction.
// Why:      The generated screen receives lengths in logical pixels, the fold rectangle and the reading direction.
//
// In TS you'd write (pseudocode):
// ```ts
// import { LocalDensity, LocalLayoutDirection, LocalWindowInfo } from '@compose/ui/platform';
// ```
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.LocalLayoutDirection
import androidx.compose.ui.platform.LocalWindowInfo

// What:     `import androidx.compose.ui.unit.Constraints`, `Density`, `Dp` and `LayoutDirection` type the stage's
//           measures and sides.
// Why:      Widths come in pixels while Slint logical lengths come in dp.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Constraints, Density, LayoutDirection } from '@compose/ui';
// ```
import androidx.compose.ui.unit.Constraints
import androidx.compose.ui.unit.Density
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.LayoutDirection
import androidx.compose.ui.unit.dp
import dev.monochromatic.musicplayer.core.CreaseSource
import dev.monochromatic.musicplayer.core.CreaseState
import dev.monochromatic.musicplayer.core.DeckButtonValues
import dev.monochromatic.musicplayer.core.FoldReading
import dev.monochromatic.musicplayer.core.TabletopBand
import dev.monochromatic.musicplayer.core.isShortWindow
import kotlin.math.roundToInt
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.launch

/** Test tag of the round button, the generated screen's `button-stop` id. */
internal const val DECK_BUTTON_TAG: String = "button-stop"

/** Share of the way back to the button that a half-made Back gesture shows at its furthest. */
internal const val BACK_PREVIEW: Float = 0.3f

/** Tag of the log lines about the button. */
private const val DECK_BUTTON_LOG_TAG: String = "DeckButton"

/** Which piece a subcomposition holds; `SubcomposeLayout` tells them apart by these keys. */
private enum class StageSlot {
    /** The transport deck, measured to decide a short window and to stand in its tall place. */
    DECK,

    /** Everything else on the screen. */
    PAGE,

    /** The generated round button and the card that opens into the deck. */
    CARD,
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

/**
 * Returns the fold report the generated screen reads, from the pane clearance and tabletop band the app already
 * measured. The desktop's `Fold` global holds one fold; this host builds the same answer for the generated screen.
 */
private fun deckFold(
    paneEnd: Dp,
    tabletopBand: TabletopBand?,
    windowWidthDp: Float,
    windowHeightDp: Float,
    density: Float,
): CreaseState {
    if (paneEnd.value > 0f) {
        /** Half the crease width in physical pixels. */
        val halfPx: Float = paneEnd.value * density
        /** Centre of the crease across the window in physical pixels. */
        val centrePx: Float = windowWidthDp * density / 2f
        /** The vertical fold crossing the window. */
        val fold = FoldReading(
            vertical = true,
            separating = true,
            occluding = false,
            leftPx = (centrePx - halfPx).toInt(),
            rightPx = (centrePx + halfPx).toInt(),
            topPx = 0,
            bottomPx = (windowHeightDp * density).toInt(),
        )
        return CreaseState(
            present = true,
            reportedWidthPx = fold.widthPx.toFloat(),
            fold = fold,
            source = CreaseSource.FOLDING_FEATURE,
            tabletopBand = tabletopBand,
        )
    }
    if (tabletopBand != null) {
        /** The horizontal fold that makes tabletop posture. */
        val horizontal = FoldReading(
            vertical = false,
            separating = true,
            occluding = false,
            leftPx = 0,
            rightPx = (windowWidthDp * density).toInt(),
            topPx = tabletopBand.topPx,
            bottomPx = tabletopBand.bottomPx,
        )
        return CreaseState(
            present = false,
            reportedWidthPx = 0f,
            fold = null,
            source = CreaseSource.FOLDING_FEATURE,
            tabletopBand = tabletopBand,
            horizontalFold = horizontal,
        )
    }
    return CreaseState(
        present = false,
        reportedWidthPx = 0f,
        fold = null,
        source = CreaseSource.FOLDING_FEATURE,
        tabletopBand = null,
        horizontalFold = null,
    )
}

/**
 * Draws [page] and, either under its list or over it, [deck] or the generated round button that stands for it.
 *
 * What:     A `@Composable` function with two parameters that are themselves composables, TS's render props.
 *           `page` receives the composable to put where the deck stood.
 * Why:      The page keeps its own columns; only the deck's place in them is a gap of the deck's height.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * function deckStage(props: { state: DeckButtonState; dockShare: number; between: number; face: DeckFace;
 *     modeText: string; deck: () => View; page: (slot: () => View) => View; onOccupied(height: number): void;
 *     paneEnd?: number; keyboard?: Insets; faceTraversalIndex?: number | null; tabletopBand?: TabletopBand }): View
 * ```
 *
 * @param state what the button remembers.
 * @param dockShare share of the stage's width the deck takes: 1, or half for two panes.
 * @param between height between the list and the deck under it that is not the list's: the seams or the gap.
 * @param face what the button shows.
 * @param modeText the mode as the deck words it; the generated screen speaks its own shared words.
 * @param deck the transport deck.
 * @param page everything else; it must place the slot it is given where the deck stands.
 * @param onOccupied receives the height of the bottom strip that messages keep above.
 * @param paneEnd room the start pane of two keeps free at its end, for the crease.
 * @param keyboard the keyboard's insets where [modifier] lifts the stage above the keyboard, so the bar below it is
 *     not counted a second time.
 * @param faceTraversalIndex the reading-order number the round button takes in an unfolded page, or null to keep
 *     geometry order on the folded cover.
 * @param tabletopBand the hinge band of a half-opened device, so the generated button lifts above it.
 */
@Composable
internal fun deckStage(
    state: DeckButtonState,
    dockShare: Float,
    between: Dp,
    face: DeckFace,
    @Suppress("UNUSED_PARAMETER") modeText: String,
    deck: @Composable () -> Unit,
    onOccupied: (Dp) -> Unit,
    modifier: Modifier = Modifier,
    paneEnd: Dp = 0.dp,
    keyboard: WindowInsets = WindowInsets(0),
    faceTraversalIndex: Float? = null,
    tabletopBand: TabletopBand? = null,
    page: @Composable (slot: @Composable () -> Unit) -> Unit,
) {
    /** Whether the button and the deck may travel, or change places at once (D172). */
    val bigMotion: Boolean by rememberBigMotion()
    /** Height of one usual track row. */
    val rowPx: Int = usualTrackRowHeightPx()
    /** Pixels per dp and per sp. */
    val density: Density = LocalDensity.current
    /** Reading direction of this window. */
    val direction: LayoutDirection = LocalLayoutDirection.current
    /** Scope that finishes the back gesture's return after it is taken back. */
    val scope = rememberCoroutineScope()
    /** Navigation bar and cutouts, less what the keyboard already lifted the stage above. */
    val bars: WindowInsets = WindowInsets.navigationBars.union(WindowInsets.displayCutout).exclude(keyboard)
    /** Status bar. */
    val statusBar: WindowInsets = WindowInsets.statusBars
    /** Window width in logical pixels, for the generated fold report. */
    val windowWidthDp: Float = LocalWindowInfo.current.containerDpSize.width.value
    /** Window height in logical pixels, for the generated fold report. */
    val windowHeightDp: Float = LocalWindowInfo.current.containerDpSize.height.value
    /** Fold report the generated screen reads. */
    val fold: CreaseState = remember(paneEnd, tabletopBand, windowWidthDp, windowHeightDp, density.density) {
        deckFold(
            paneEnd = paneEnd,
            tabletopBand = tabletopBand,
            windowWidthDp = windowWidthDp,
            windowHeightDp = windowHeightDp,
            density = density.density,
        )
    }
    /** Whether the generated card has been mounted since the window became short. */
    var cardMounted: Boolean by remember(state) { mutableStateOf(false) }
    /** Whether the generated card has arrived at the tall deck's place, which returns to the docked deck. */
    var cardArrived: Boolean by remember(state) { mutableStateOf(false) }
    /** Button height plus foot distance in logical pixels, reported by the generated screen. */
    var buttonRoomDp: Float by remember(state) { mutableFloatStateOf(Float.NaN) }
    /** Width in pixels at which the hidden deck was last measured, so a turn measures it again. */
    var measuredDeckWidth: Int by remember(state) { mutableIntStateOf(0) }
    /** The back gesture's pull fraction, from zero to the capped preview share. */
    val backPreview: Animatable<Float, AnimationVector1D> = remember(state) { Animatable(0f) }
    /** Whether the generated card is on the screen now. */
    val cardShows: Boolean = state.short || (cardMounted && !cardArrived)
    /** True while a restored tall window still shows the card closing to the docked deck. */
    val restoredClosing: Boolean = state.restoredShort != null && !state.short && !state.open && !cardArrived
    // What:     `LaunchedEffect(state.decided, state.short)` runs after the first layout has decided the form.
    // Why:      A tall window clears the short-only open flag, and the first settled frame switches the card from its
    //           initial place into motion.
    LaunchedEffect(state.decided, state.short) {
        if (!state.decided) {
            return@LaunchedEffect
        }
        if (!state.short) {
            state.open = false
        }
        Log.i(DECK_BUTTON_LOG_TAG, "short=${state.short} open=${state.open}")
        withFrameNanos { }
        state.settled = true
    }
    // What:     `LaunchedEffect(state.open)` returns the back gesture's pull to zero when a fresh opening starts.
    // Why:      A closed deck keeps its last pull so its close motion finished from the pulled place; the next opening
    //           must begin with no pull.
    LaunchedEffect(state.open) {
        if (state.open && backPreview.value != 0f) {
            backPreview.snapTo(0f)
        }
    }
    // What:     `PredictiveBackHandler` receives Android's Back gesture while it is being made: `progress` is a
    //           stream of events that ends when the person lets go, and is cancelled when they take it back.
    // Why:      The deck shows where it is going, and Back closes the deck before it does anything else.
    PredictiveBackHandler(enabled = state.expanded) { progress ->
        try {
            progress.collect { event ->
                if (bigMotion) {
                    backPreview.snapTo(event.progress * BACK_PREVIEW)
                }
            }
            state.close()
        } catch (cancelled: CancellationException) {
            Log.i(DECK_BUTTON_LOG_TAG, "back gesture taken back", cancelled)
            scope.launch {
                if (bigMotion) {
                    backPreview.animateTo(
                        targetValue = 0f,
                        animationSpec = tween(DeckButtonValues.TRAVEL_OPEN_MS, easing = FastOutSlowInEasing),
                    )
                } else {
                    backPreview.snapTo(0f)
                }
            }
            throw cancelled
        }
    }
    // Mount and clear the card flags after composition, never while it runs.
    SideEffect {
        if (state.short) {
            if (!cardMounted) {
                cardMounted = true
            }
        } else if (restoredClosing) {
            if (!cardMounted) {
                cardMounted = true
            }
        } else if (!cardShows) {
            if (cardMounted) {
                cardMounted = false
            }
            if (cardArrived) {
                cardArrived = false
            }
        }
    }
    /** Gap the page puts where the deck stands. */
    val slot: @Composable () -> Unit = {
        // What:     `layout { }` reports a size of its own for an empty element.
        // Why:      The gap is as high as the deck measured in this same pass, or nothing in a short window.
        androidx.compose.foundation.layout.Box(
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
    // The page is the app's own, so its text keeps the system's size inside the host that draws generated parts at one.
    val pageContent: @Composable () -> Unit = { appDrawnInsideGenerated { page(slot) } }
    // One host answers the generated globals for the whole stage, so the list's own host cannot overwrite the theme
    // and fold the deck and its card read in the same window.
    generatedScreenHost(fold = fold) {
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
            // A row of two equal panes rounds the second one and gives the first what is left;
            // the deck takes the first.
            /** Width of the deck. */
            val deckWidth: Int = width - (width * (1f - dockShare)).roundToInt()
            // The header is measured after the deck, with the page; a changed height is read here by measuring again.
            /** Height the deck never covers: the top row or header over the list, and the status bar in any case. */
            val covered: Int = maxOf(state.headerPx, statusBar.getTop(this))
            /** Whether the generated card was on the screen before this measure pass. */
            val cardWasShowing: Boolean = state.short || (cardMounted && !cardArrived)
            /** Whether a restored tall window's card is closing on its first pass. */
            val closingFirstPass: Boolean = state.restoredShort != null && !state.short && !state.open && !cardArrived
            /** Whether the deck must be measured to learn its height or to stand docked in a tall window. */
            val needDeckMeasure: Boolean = !state.short || !cardWasShowing || state.dockedPx == 0 ||
                measuredDeckWidth != deckWidth
            /** The measured deck, hidden while the generated card holds its own copy. */
            val deckPlaced = if (needDeckMeasure) {
                subcompose(StageSlot.DECK, deck).first().measure(
                    Constraints(
                        minWidth = deckWidth,
                        maxWidth = deckWidth,
                        maxHeight = (height - covered).coerceAtLeast(0),
                    ),
                ).also { measured ->
                    state.dockedPx = measured.height
                    measuredDeckWidth = deckWidth
                }
            } else {
                null
            }
            state.stagePx = height
            /** The measured page. */
            val pagePlaced = subcompose(StageSlot.PAGE, pageContent).first().measure(constraints)

            /** Left edge of the deck: the start pane is on the right in a right-to-left layout. */
            val deckLeft: Int = if (rtl) width - deckWidth else 0
            /** Height of the deck at its docked place. */
            val deckHeight: Int = deckPlaced?.height ?: state.dockedPx
            /** Where the deck stands. */
            val deckAt = Rect(
                offset = Offset(deckLeft.toFloat(), (height - deckHeight).toFloat()),
                size = Size(deckWidth.toFloat(), deckHeight.toFloat()),
            )
            // The end of a whole-width deck is the window's edge, with its bar; that of a pane's is the crease.
            /** Room between the button and the end edge from system bars or a cutout. */
            val endInsetPx: Float = if (dockShare < 1f) {
                0f
            } else if (rtl) {
                bars.getLeft(this, layoutDirection).toFloat()
            } else {
                bars.getRight(this, layoutDirection).toFloat()
            }
            /**
             * Height of the button plus its foot distance, from the generated screen or the ordinary 56 dp fallback.
             */
            val fallbackRoom: Int = bottomBar + margin + DeckButtonValues.DIAMETER_DP.dp.roundToPx()
            /** Button room in pixels. */
            val roomPx: Int = if (buttonRoomDp.isNaN()) {
                fallbackRoom
            } else {
                (buttonRoomDp * density.density).roundToInt()
            }
            state.clearancePx = if (state.short) roomPx + margin else 0
            state.occupiedPx = if (!state.short || state.open) deckHeight else roomPx
            /** Distance of the button centre from the deck's end, for the geometry record. */
            val buttonRadius: Float = DeckButtonValues.DIAMETER_DP.dp.toPx() / 2f
            /** Centre of the button at rest, in the lower end corner of the area the deck takes. */
            val button = Offset(
                x = if (rtl) {
                    deckLeft + endInsetPx + margin + buttonRadius
                } else {
                    deckLeft + deckWidth - endInsetPx - margin - buttonRadius
                },
                y = height - bottomBar - margin - buttonRadius,
            )
            state.geometry = DeckGeometry(deck = deckAt, button = button, buttonRadius = buttonRadius)
            /** Whether the generated card is on the screen after this pass's page measure. */
            val cardNow: Boolean = closingFirstPass || state.short || (cardMounted && !cardArrived) ||
                (cardWasShowing && !state.short && deckPlaced == null)
            /** The measured generated card, when it stands on the screen. */
            val cardPlaced = if (cardNow) {
                subcompose(StageSlot.CARD) {
                    generatedDeckCard(
                        state = state,
                        face = face,
                        fold = fold,
                        deckWidthDp = deckWidth / density.density,
                        heightDp = height / density.density,
                        keptAboveDp = covered / density.density,
                        bottomInsetDp = bottomBar / density.density,
                        endInsetDp = endInsetPx / density.density,
                        deckLeftDp = deckLeft / density.density,
                        rightToLeft = rtl,
                        faceTraversalIndex = faceTraversalIndex,
                        backPull = backPreview,
                        deck = deck,
                        onArrived = { arrived -> cardArrived = arrived },
                        onButtonRoom = { room -> buttonRoomDp = room },
                    )
                }.first().measure(Constraints.fixed(width, height))
            } else {
                null
            }
            layout(width, height) {
                pagePlaced.place(0, 0)
                if (cardPlaced != null) {
                    cardPlaced.place(0, 0)
                } else if (!state.short && deckPlaced != null) {
                    deckPlaced.place(deckLeft, height - deckHeight)
                }
            }
        }
    }
    LaunchedEffect(state.occupiedPx) { onOccupied(with(density) { state.occupiedPx.toDp() }) }
}

//! What the round button remembers, how it moves, and what the rest of the player asks it (D162).
package dev.monochromatic.musicplayer

// What:     `Animatable` is one number that can be moved towards a target over time and read every frame.
// Why:      Four of them describe the way between the deck and the button; each has its own delay and length.
//
// In TS you'd write (pseudocode):
// ```ts
// const value = { current: 0, animateTo(target: number, timing: Timing): Promise<void> {} };
// ```
import androidx.compose.animation.core.Animatable
import androidx.compose.animation.core.AnimationVector1D
import androidx.compose.animation.core.CubicBezierEasing
import androidx.compose.animation.core.Easing
import androidx.compose.animation.core.FastOutSlowInEasing
import androidx.compose.animation.core.LinearEasing
import androidx.compose.animation.core.tween
import androidx.compose.runtime.Composable
import androidx.compose.runtime.ProvidableCompositionLocal
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.saveable.Saver
import androidx.compose.runtime.saveable.listSaver
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.runtime.staticCompositionLocalOf
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Rect
import androidx.compose.ui.input.key.Key
import androidx.compose.ui.input.key.KeyEventType
import androidx.compose.ui.input.key.key
import androidx.compose.ui.input.key.onPreviewKeyEvent
import androidx.compose.ui.input.key.type
import androidx.compose.ui.input.pointer.PointerEventPass
import androidx.compose.ui.input.pointer.PointerEventType
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.layout.layout
import androidx.compose.ui.layout.onGloballyPositioned
import androidx.compose.ui.layout.positionInWindow
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import dev.monochromatic.musicplayer.core.DeckButtonValues
import kotlinx.coroutines.coroutineScope
import kotlinx.coroutines.launch

/** Easing of the growing circle on the way back: fast at the start, settling at the button. */
private val CLOSE_GROW_EASING: Easing = CubicBezierEasing(0f, 0f, 0.2f, 1f)

/**
 * What:     `class DeckButtonState` holds everything that lasts from one frame to the next. `mutableStateOf`
 *           makes a value that redraws or remeasures whoever read it when it changes; `Snapshot` state is the
 *           name Compose gives such values.
 * Why:      The stage, the list behind it, the keyboard and the pointer watcher all read one holder.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * class DeckButtonState { open = false; short = false; travel = 0; grow = 0; face = 1; dock = 1 }
 * ```
 *
 * @param restoredShort whether the window was short before the activity was built anew, or null on a first start.
 * @param restoredOpen whether the deck was open then.
 */
class DeckButtonState(val restoredShort: Boolean?, restoredOpen: Boolean) {
    /** Whether the first decision is on screen, after which changes move. */
    var settled: Boolean by mutableStateOf(false)

    /** Whether the person opened the deck from the button. */
    var open: Boolean by mutableStateOf(restoredOpen)

    /** Whether the window is short, so the button stands for the deck. */
    var short: Boolean by mutableStateOf(restoredShort ?: false)

    /** Whether the heights were measured once, before which nothing may move. */
    var decided: Boolean by mutableStateOf(false)

    /** Measured height of the header over the list, in pixels; written by its measure, read later in that pass. */
    var headerPx: Int = 0

    /** Height of the stage, set before its page is measured; a plain value read in the same pass. */
    var stagePx: Int = 0

    /** Room the lists keep under their last row so it can be scrolled free of the button. */
    var clearancePx: Int by mutableIntStateOf(0)

    /** Whether the deck is being measured as a floating card rather than docked. */
    var floating: Boolean by mutableStateOf(false)

    /** Height of the docked deck, last measured at [dockedKey]. */
    var dockedPx: Int by mutableIntStateOf(0)

    /** Width and text scale that [dockedPx] belongs to; a plain value read only by the measure pass. */
    var dockedKey: String = ""

    /** Height of the bottom strip that messages keep above. */
    var occupiedPx: Int by mutableIntStateOf(0)

    /** Card rectangle in window pixels, for the press watcher. */
    var cardInWindow: Rect = Rect.Zero

    /** Top-left of the stage in the window. */
    var stageInWindow: Offset = Offset.Zero

    /** Where the pieces stand, set by each measure pass and read while drawing. */
    var geometry: DeckGeometry by mutableStateOf(DeckGeometry())

    /** Way along the arc: 0 at the button, 1 at the card. */
    val travel: Animatable<Float, AnimationVector1D> = Animatable(if (startsAsButton()) 0f else 1f)

    /** Growth of the circle: 0 the button's size, 1 the whole card. */
    val grow: Animatable<Float, AnimationVector1D> = Animatable(if (startsAsButton()) 0f else 1f)

    /** Strength of the button's face over the card. */
    val face: Animatable<Float, AnimationVector1D> = Animatable(if (startsAsButton()) 1f else 0f)

    /** Where the open rectangle stands: 0 the floating card, 1 the docked deck. */
    val dock: Animatable<Float, AnimationVector1D> = Animatable(if (restoredShort == true) 0f else 1f)

    /**
     * Whether nothing has moved yet on a first start: the pieces then stand where the decision says, so a short
     * window never flashes the docked deck before the button.
     *
     * In TS you'd write (pseudocode):
     * ```ts
     * get travelNow() { return this.first ? (this.opened ? 1 : 0) : this.travel.current; }
     * ```
     */
    private val first: Boolean
        get() = !settled && restoredShort == null

    /** Way along the arc as drawn now. */
    val travelNow: Float
        get() = if (first) (if (!short || open) 1f else 0f) else travel.value

    /** Growth of the circle as drawn now. */
    val growNow: Float
        get() = if (first) (if (!short || open) 1f else 0f) else grow.value

    /** Strength of the face as drawn now. */
    val faceNow: Float
        get() = if (first) (if (!short || open) 0f else 1f) else face.value

    /** Docked share as drawn now. */
    val dockNow: Float
        get() = if (first) (if (short) 0f else 1f) else dock.value

    /** Whether the restored state is the closed button. */
    private fun startsAsButton(): Boolean = restoredShort == true && !open

    /** Whether the floating deck is open, which is when presses, Escape and Back close it. */
    val expanded: Boolean
        get() = short && open

    /** Turns the deck back into the button. */
    fun close() {
        open = false
    }

    /**
     * Moves all four numbers towards what [short] and [open] say.
     *
     * What:     `suspend fun` may pause and resume, like a TS `async` function; `coroutineScope { launch { } }`
     *           runs its parts side by side and returns when all ended, like `Promise.all`.
     * Why:      Each part has its own delay and length, and a change of mind midway starts from where they are.
     *
     * In TS you'd write (pseudocode):
     * ```ts
     * async settle(moves: boolean): Promise<void>
     * ```
     *
     * @param moves false jumps to the end: animations are off, or this is the first layout.
     */
    suspend fun settle(moves: Boolean) {
        /** True when the deck is to show. */
        val opened: Boolean = !short || open
        /** Where the way along the arc ends. */
        val travelTo: Float = if (opened) 1f else 0f
        /** How strongly the button face ends up showing. */
        val faceTo: Float = if (opened) 0f else 1f
        /** Where the passage to the docked place ends. */
        val dockTo: Float = if (short) 0f else 1f
        if (!moves) {
            travel.snapTo(travelTo)
            grow.snapTo(travelTo)
            face.snapTo(faceTo)
            dock.snapTo(dockTo)
            return
        }
        /** How long the way along the arc takes. */
        val travelMs: Int = if (opened) DeckButtonValues.TRAVEL_OPEN_MS else DeckButtonValues.TRAVEL_CLOSE_MS
        coroutineScope {
            launch { travel.animateTo(travelTo, tween(travelMs, easing = FastOutSlowInEasing)) }
            launch { dock.animateTo(dockTo, tween(travelMs, easing = FastOutSlowInEasing)) }
            launch {
                grow.animateTo(
                    travelTo,
                    if (opened) {
                        tween(DeckButtonValues.GROW_OPEN_MS, DeckButtonValues.GROW_OPEN_DELAY_MS, FastOutSlowInEasing)
                    } else {
                        tween(DeckButtonValues.GROW_CLOSE_MS, easing = CLOSE_GROW_EASING)
                    },
                )
            }
            launch {
                face.animateTo(
                    faceTo,
                    if (opened) {
                        tween(DeckButtonValues.FACE_OPEN_MS, DeckButtonValues.FACE_OPEN_DELAY_MS, LinearEasing)
                    } else {
                        tween(DeckButtonValues.FACE_CLOSE_MS, DeckButtonValues.FACE_CLOSE_DELAY_MS, LinearEasing)
                    },
                )
            }
        }
    }
}

/**
 * What:     `Saver` turns a state holder into plain values and back; `listSaver` uses a list for them.
 * Why:      Resizing split screen rebuilds the activity, and the change to or from the button still has to move
 *           from where it was.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * const saver = { save: (s: DeckButtonState) => [s.short, s.open], restore: ([short, open]) => new .. };
 * ```
 */
private val DECK_BUTTON_SAVER: Saver<DeckButtonState, Any> = listSaver(
    save = { state -> listOf(state.short, state.open) },
    restore = { saved -> DeckButtonState(restoredShort = saved[0], restoredOpen = saved[1]) },
)

/** Returns the one holder of the button's state, which survives the activity being built anew. */
@Composable
internal fun rememberDeckButtonState(): DeckButtonState = rememberSaveable(saver = DECK_BUTTON_SAVER) {
    DeckButtonState(restoredShort = null, restoredOpen = false)
}

/**
 * What:     `staticCompositionLocalOf` is a value handed down the composable tree without parameters, like a React
 *           context.
 * Why:      Headers, rows and lists report to or ask the button from deep in the page.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * const DeckButtonContext = createContext<DeckButtonState | null>(null);
 * ```
 */
internal val LocalDeckButton: ProvidableCompositionLocal<DeckButtonState?> = staticCompositionLocalOf { null }

/** Reports this element as the header over the list, whose height counts against the list's room. */
@Composable
internal fun Modifier.reportsDeckHeader(): Modifier {
    /** Button state the header reports to. */
    val state: DeckButtonState = LocalDeckButton.current ?: return this
    // What:     `layout { measurable, constraints -> }` takes part in measuring; here it changes nothing and notes the
    //           height. A column measures its header before the deck's gap, which reads it in the same pass.
    return this.layout { measurable, constraints ->
        /** The measured header. */
        val placed = measurable.measure(constraints)
        state.headerPx = placed.height
        layout(placed.width, placed.height) { placed.place(0, 0) }
    }
}

/** Room a list keeps under its last row while the button floats over the window's bottom. */
@Composable
internal fun deckButtonClearance(): Dp {
    /** Room to clear, in pixels. */
    val px: Int = LocalDeckButton.current?.clearancePx ?: 0
    return with(LocalDensity.current) { px.toDp() }
}

/**
 * Closes the open deck for a press or scroll beside it, without taking the input away from what it hits, and for
 * the Escape key.
 *
 * What:     `PointerEventPass.Initial` is the pass that walks from the outside in, before any child handles the
 *           event, like a capturing DOM listener. Nothing here calls `consume()`, so the event goes on.
 * Why:      The owner's "close and act": the list under the pointer gets the same press or scroll.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * root.addEventListener('pointerdown', (e) => { if (!card.contains(e)) close(); }, { capture: true });
 * ```
 */
internal fun Modifier.closesDeckButton(state: DeckButtonState): Modifier {
    // What:     `var origin` is captured by both blocks below; it is where this element stands in the window.
    /** Window position of the element that watches for presses. */
    var origin: Offset = Offset.Zero
    return this
        .onGloballyPositioned { coordinates -> origin = coordinates.positionInWindow() }
        .pointerInput(state) {
            awaitPointerEventScope {
                while (true) {
                    /** Next pointer event, seen before the content takes it. */
                    val event = awaitPointerEvent(PointerEventPass.Initial)
                    /** True when the event starts a press or a wheel scroll. */
                    val begins: Boolean = event.type == PointerEventType.Press || event.type == PointerEventType.Scroll
                    if (begins && state.expanded) {
                        /** Window position of the event. */
                        val at: Offset = event.changes.first().position + origin
                        if (!state.cardInWindow.contains(at)) {
                            state.close()
                        }
                    }
                }
            }
        }
        .onPreviewKeyEvent { event ->
            if (state.expanded && event.key == Key.Escape && event.type == KeyEventType.KeyDown) {
                state.close()
                true
            } else {
                false
            }
        }
}

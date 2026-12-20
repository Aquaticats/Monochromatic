// What:     `package dev.monochromatic.musicplayer` places the feedback overlay beside the other player composables.
// Why:      The overlay is a stateless composable that the player places inside its own overlay container.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer

// What:     Imports from `androidx.compose.foundation` bring in the stacking column, row, and sizing helpers.
// Why:      The overlay stacks messages at their content width and sizes the dismiss target to 48dp.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Column, Row, size } from "compose/foundation/layout";
// ```
import androidx.compose.foundation.background
import androidx.compose.foundation.hoverable
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.interaction.collectIsHoveredAsState
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.ui.draw.shadow
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.defaultMinSize
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.RoundedCornerShape

// What:     Imports from `androidx.compose.material3` bring in the surface, text, icon, and button controls.
// Why:      The overlay uses Material 3 roles so each message follows the app theme.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Surface, Text, Icon, IconButton, TextButton, MaterialTheme } from "material3";
// ```
import androidx.compose.material3.ButtonDefaults
import androidx.compose.material3.ColorScheme
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.LocalContentColor
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton

// What:     Imports from `androidx.compose.runtime` bring in the composable marker and the keyed scope.
// Why:      Each message is keyed by its id so Compose keeps its state when the list changes.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Composable, key } from "compose/runtime";
// ```
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.key
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.setValue

// What:     Imports from `androidx.compose.ui` bring in alignment, modifiers, colors, and semantics.
// Why:      The overlay aligns text with icons and publishes each message as a polite live region.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Alignment, Modifier, Color } from "compose/ui";
// ```
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.focus.onFocusChanged
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp

// What:     Imports from `dev.monochromatic.musicplayer.core` bring in the message model and its kinds.
// Why:      The overlay draws the messages that the pure queue produced.
//
// In TS you'd write (pseudocode):
// ```ts
// import { FeedbackMessage, FeedbackKind } from "core/FeedbackQueue";
// ```
import dev.monochromatic.musicplayer.core.FeedbackGlyph
import dev.monochromatic.musicplayer.core.FeedbackKind
import dev.monochromatic.musicplayer.core.FeedbackMessage
import dev.monochromatic.musicplayer.core.FocusRingPlacement

// What:     `private val FEEDBACK_OWNER_GAP: Dp = 16.dp` names the gap between stacked messages.
// Why:      D83 and D29 require 16dp between feedback owners, and the gap is only drawn between messages.
//
// In TS you'd write (pseudocode):
// ```ts
// const FEEDBACK_OWNER_GAP = 16;
// ```
/** Vertical gap between stacked messages. */
private val FEEDBACK_OWNER_GAP: Dp = 16.dp

// What:     `private val FEEDBACK_CORNER_RADIUS: Dp = 24.dp` rounds each message surface.
// Why:      The accepted study uses the same 24dp radius for every floating message.
//
// In TS you'd write (pseudocode):
// ```ts
// const FEEDBACK_CORNER_RADIUS = 24;
// ```
/** Corner radius of each message surface. */
private val FEEDBACK_CORNER_RADIUS: Dp = 24.dp

// What:     `private val FEEDBACK_SHADOW_ELEVATION: Dp = 3.dp` lifts each message from the content beneath.
// Why:      The accepted study uses a 3dp shadow so the floating message reads as separate from the list.
//
// In TS you'd write (pseudocode):
// ```ts
// const FEEDBACK_SHADOW_ELEVATION = 3;
// ```
/** Shadow elevation that separates each message from the content beneath it. */
private val FEEDBACK_SHADOW_ELEVATION: Dp = 3.dp

// What:     `private val FEEDBACK_START_INSET: Dp = 16.dp` insets the leading icon or text.
// Why:      The accepted study keeps 16dp between the surface edge and its first element.
//
// In TS you'd write (pseudocode):
// ```ts
// const FEEDBACK_START_INSET = 16;
// ```
/** Inset between the leading surface edge and the first element. */
private val FEEDBACK_START_INSET: Dp = 16.dp

// What:     `private val FEEDBACK_END_INSET: Dp = 8.dp` insets the trailing dismiss target.
// Why:      The dismiss target sits close to the trailing edge, as in the accepted study.
//
// In TS you'd write (pseudocode):
// ```ts
// const FEEDBACK_END_INSET = 8;
// ```
/** Inset between the trailing surface edge and the dismiss target. */
private val FEEDBACK_END_INSET: Dp = 8.dp

// What:     `internal val FEEDBACK_ICON_GAP: Dp = 12.dp` separates the warning glyph from the text.
// Why:      The accepted study spaces the warning glyph from the message text by 12dp.
//
// In TS you'd write (pseudocode):
// ```ts
// const FEEDBACK_ICON_GAP = 12;
// ```
/** Gap between the warning glyph and the message text. */
internal val FEEDBACK_ICON_GAP: Dp = 12.dp

// What:     `internal val FEEDBACK_ICON_SIZE: Dp = 24.dp` sets the edge length of the warning glyph.
// Why:      The glyph matches the 24dp grid of the feedback icon set.
//
// In TS you'd write (pseudocode):
// ```ts
// const FEEDBACK_ICON_SIZE = 24;
// ```
/** Edge length of the warning glyph. */
internal val FEEDBACK_ICON_SIZE: Dp = 24.dp

// What:     `private val FEEDBACK_TOUCH_TARGET: Dp = 48.dp` is the minimum size of every tappable control.
// Why:      D83 and the accessibility floor require a 48dp dismiss target and action target.
//
// In TS you'd write (pseudocode):
// ```ts
// const FEEDBACK_TOUCH_TARGET = 48;
// ```
/** Minimum width and height of the dismiss control and the action control. */
private val FEEDBACK_TOUCH_TARGET: Dp = 48.dp

// What:     `private val FEEDBACK_TEXT_VERTICAL_INSET: Dp = 8.dp` pads the message text above and below.
// Why:      Two lines of body text need this vertical room to stay clear of the surface edges.
//
// In TS you'd write (pseudocode):
// ```ts
// const FEEDBACK_TEXT_VERTICAL_INSET = 8;
// ```
/** Vertical padding above and below the message text. */
private val FEEDBACK_TEXT_VERTICAL_INSET: Dp = 8.dp

// What:     `internal const val FEEDBACK_TEXT_MAX_LINES: Int = 2` is the visible line limit of message text.
// Why:      D83 asks messages to fit two visible lines, and longer detail goes to the Android logs; keystore notices
//           are exempt because their words say what the person cannot do yet.
//
// In TS you'd write (pseudocode):
// ```ts
// const FEEDBACK_TEXT_MAX_LINES = 2;
// ```
/** Maximum visible lines of message text before the text ends with an ellipsis, except for keystore notices. */
internal const val FEEDBACK_TEXT_MAX_LINES: Int = 2

// What:     `internal const val FEEDBACK_MESSAGE_TAG: String = "feedback-message"` names one drawn message for tests.
// Why:      The wiring tests measure a message's bottom edge to pin its distance above the transport deck (D29).
//
// In TS you'd write (pseudocode):
// ```ts
// const FEEDBACK_MESSAGE_TAG = "feedback-message";
// ```
/** Test tag of one message's floating surface, whose bottom edge the overlay floats above the deck. */
internal const val FEEDBACK_MESSAGE_TAG: String = "feedback-message"

// What:     `internal const val FEEDBACK_ICON_TAG: String = "feedback-icon"` names the warning glyph for tests.
// Why:      The wiring case reads the glyph's placed layout box to pin that its padding sits outside the 24 dp edge.
//
// In TS you'd write (pseudocode):
// ```ts
// const FEEDBACK_ICON_TAG = "feedback-icon";
// ```
/** Test tag of the error message's warning glyph, whose layout box the size and gap constants set. */
internal const val FEEDBACK_ICON_TAG: String = "feedback-icon"

// What:     `internal fun feedbackDismissDescription(kind: FeedbackKind): String` names the dismiss control for a kind.
// Why:      Screen readers hear which message the dismiss control closes, so the two kinds read differently.
//
// In TS you'd write (pseudocode):
// ```ts
// function feedbackDismissDescription(kind: FeedbackKind): string { ... }
// ```
/** Returns the accessibility label of the dismiss control for [kind]. */
internal fun feedbackDismissDescription(kind: FeedbackKind): String = when (kind) {
    FeedbackKind.ERROR -> "Dismiss message"
    FeedbackKind.UNDO -> "Dismiss Undo message"
    FeedbackKind.NOTICE, FeedbackKind.KEYSTORE_NOTICE, FeedbackKind.KEYSTORE_LINE -> "Dismiss notice"
}

// What:     `internal fun feedbackExceedsTextLimit(lineCount, hasVisualOverflow): Boolean` applies the D83 limit.
// Why:      A caller that measures message text uses this rule to decide whether to direct the user to Android logs.
//
// In TS you'd write (pseudocode):
// ```ts
// function feedbackExceedsTextLimit(lineCount: number, hasVisualOverflow: boolean): boolean {
//   if (lineCount < 1) throw new Error("Measured feedback must have at least one line.");
//   return lineCount > 2 || hasVisualOverflow;
// }
// ```
/**
 * Reports whether measured message text needs more room than the two-line limit allows.
 * Throws [IllegalArgumentException] when [lineCount] is below one, because an empty layout is not measured text.
 */
internal fun feedbackExceedsTextLimit(lineCount: Int, hasVisualOverflow: Boolean): Boolean {
    // What:     `require(lineCount >= 1)` rejects a layout that reports no lines.
    // Why:      A zero line count means the text was not measured, so the rule cannot give an answer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (lineCount < 1) throw new Error("Measured feedback must have at least one line.");
    // ```
    require(lineCount >= 1) { "Measured feedback must have at least one line, was $lineCount." }
    return lineCount > FEEDBACK_TEXT_MAX_LINES || hasVisualOverflow
}

// What:     `internal fun feedbackTextMaxLines(kind)` gives the line cap of one message kind.
// Why:      Keystore notices must show their whole wording at any overlay width, while D83 keeps every other kind at
//           [FEEDBACK_TEXT_MAX_LINES]; Compose's Int.MAX_VALUE removes the line cap.
//
// In TS you'd write (pseudocode):
// ```ts
// function feedbackTextMaxLines(kind: FeedbackKind): number {
//   return kind === "KEYSTORE_NOTICE" || kind === "KEYSTORE_LINE" ? Number.MAX_SAFE_INTEGER : FEEDBACK_TEXT_MAX_LINES;
// }
// ```
/** Maximum visible lines of [kind]: unlimited for keystore notices, [FEEDBACK_TEXT_MAX_LINES] otherwise. */
internal fun feedbackTextMaxLines(kind: FeedbackKind): Int = when (kind) {
    FeedbackKind.KEYSTORE_NOTICE, FeedbackKind.KEYSTORE_LINE -> Int.MAX_VALUE
    FeedbackKind.ERROR, FeedbackKind.UNDO, FeedbackKind.NOTICE -> FEEDBACK_TEXT_MAX_LINES
}

// What:     `internal fun feedbackTextOverflow(kind)` gives how one message kind ends text that exceeds its width.
// Why:      Keystore notices never end in an ellipsis, while the two-line kinds keep D83's ellipsis where they exceed
//           their line cap.
//
// In TS you'd write (pseudocode):
// ```ts
// function feedbackTextOverflow(kind: FeedbackKind): TextOverflow {
//   return kind === "KEYSTORE_NOTICE" || kind === "KEYSTORE_LINE" ? TextOverflow.Clip : TextOverflow.Ellipsis;
// }
// ```
/** How [kind] shows text that exceeds its width: no ellipsis for keystore notices, ellipsis otherwise. */
internal fun feedbackTextOverflow(kind: FeedbackKind): TextOverflow = when (kind) {
    FeedbackKind.KEYSTORE_NOTICE, FeedbackKind.KEYSTORE_LINE -> TextOverflow.Clip
    FeedbackKind.ERROR, FeedbackKind.UNDO, FeedbackKind.NOTICE -> TextOverflow.Ellipsis
}

// What:     `internal class FeedbackColors(container, content, action)` holds the three colors one message draws with.
// Why:      The colors depend only on the message kind and the theme, so one value per message lets a JVM test read the
//           pill's fill, text and action without a Compose runtime (D8 as amended on 2026-12-04).
//
// In TS you'd write (pseudocode):
// ```ts
// type FeedbackColors = { container: Color; content: Color; action: Color };
// ```
/** The container, content and action colors one feedback message draws with. */
internal class FeedbackColors(
    /** Fill of the message's floating surface. */
    val container: Color,
    /** Color of the text, the warning glyph and the dismiss icon that reads on the container. */
    val content: Color,
    /** Color of the action button's label. */
    val action: Color,
)

// What:     `internal fun feedbackColors(kind, scheme)` picks the three colors of a message kind out of one scheme.
// Why:      D8 as amended gives the Undo and notice pill the theme's inverse roles, which is what Material 3's own
//           snackbar uses, so the pill stands out against the list in both appearances; D83 keeps the error message on
//           its error container. One function holds both mappings so the drawing and the test ask the same place.
//
// In TS you'd write (pseudocode):
// ```ts
// function feedbackColors(kind: FeedbackKind, scheme: ColorScheme): FeedbackColors {
//   if (kind === FeedbackKind.ERROR) return {
//     container: scheme.errorContainer, content: scheme.onErrorContainer, action: scheme.onErrorContainer,
//   };
//   return { container: scheme.inverseSurface, content: scheme.inverseOnSurface, action: scheme.inversePrimary };
// }
// ```
/** Returns the container, content and action colors of [kind] in [scheme]. */
internal fun feedbackColors(kind: FeedbackKind, scheme: ColorScheme): FeedbackColors = when (kind) {
    FeedbackKind.ERROR -> FeedbackColors(
        container = scheme.errorContainer,
        content = scheme.onErrorContainer,
        action = scheme.onErrorContainer,
    )
    FeedbackKind.UNDO -> FeedbackColors(
        container = scheme.inverseSurface,
        content = scheme.inverseOnSurface,
        action = scheme.inversePrimary,
    )
    FeedbackKind.NOTICE, FeedbackKind.KEYSTORE_NOTICE, FeedbackKind.KEYSTORE_LINE -> FeedbackColors(
        container = scheme.inverseSurface,
        content = scheme.inverseOnSurface,
        action = scheme.inversePrimary,
    )
}

// What:     `internal class FeedbackRing(placement, colors)` says where a message's controls draw their focus ring and
//           which role pair it takes.
// Why:      D117 draws the ring outside the element in `primary` and `on-primary`, which does not read on the inverse
//           surface, so the two settings travel together as one value per message kind, the pill's drawing the inverse
//           primary near and its own fill around it (D117 as amended on 2026-12-04).
//
// In TS you'd write (pseudocode):
// ```ts
// type FeedbackRing = { placement: FocusRingPlacement; colors: FocusRingColors };
// ```
/** Placement and color pair of the focus ring around one feedback message's controls (D117). */
internal class FeedbackRing(
    /** Which side of each control's edge the two rings are drawn on. */
    val placement: FocusRingPlacement,
    /** Which pair of theme roles the rings take. */
    val colors: FocusRingColors,
)

// What:     `internal fun feedbackRing(kind)` says where a message's controls draw their focus ring.
// Why:      D117's near ring in `primary` reaches only 1.73 to 1 on the light pill and 1.36 to 1 on the dark one,
//           so the pill's controls draw the inverse primary near and the pill's own fill around it, just inside their
//           edge, where every pixel of it lies on the pill (D117 as amended on 2026-12-04);
//           the error message keeps the theme's pair outside its control.
//
// In TS you'd write (pseudocode):
// ```ts
// function feedbackRing(kind: FeedbackKind): FeedbackRing {
//   if (kind === FeedbackKind.ERROR) return { placement: "outside", colors: "surface" };
//   return { placement: "inside", colors: "inverse" };
// }
// ```
/** Returns the placement and the color pair of the focus ring around [kind]'s controls (D117). */
internal fun feedbackRing(kind: FeedbackKind): FeedbackRing = when (kind) {
    FeedbackKind.ERROR -> FeedbackRing(
        placement = FocusRingPlacement.OUTSIDE,
        colors = FocusRingColors.SURFACE,
    )
    FeedbackKind.UNDO -> FeedbackRing(
        placement = FocusRingPlacement.INSIDE,
        colors = FocusRingColors.INVERSE,
    )
    FeedbackKind.NOTICE, FeedbackKind.KEYSTORE_NOTICE, FeedbackKind.KEYSTORE_LINE -> FeedbackRing(
        placement = FocusRingPlacement.INSIDE,
        colors = FocusRingColors.INVERSE,
    )
}

// What:     `fun feedbackOverlay(...)` draws the visible messages as floating content-width surfaces.
// Why:      The caller places this in an overlay container, so the content beneath never changes size.
//
// In TS you'd write (pseudocode):
// ```ts
// function feedbackOverlay(input: {
//   messages: FeedbackMessage[]; onDismiss: (id: string) => void; onAction: (id: string) => void;
// }): UIElement;
// ```
/**
 * Draws [messages] top to bottom, each at its content width and left aligned.
 * The overlay takes no width of its own: the column wraps its widest message, so the caller's container is what bounds
 * it, and the overlay never reserves space in the content beneath it.
 * [onAction] receives the message id; the caller decides whether that action also dismisses the message.
 * [onInUseChange] reports that the pointer is over a pill or that keyboard focus is inside it, and that neither is true
 * once both have left, so the caller can stop and restart the pill's visible time (D8 as amended on 2026-12-04); the
 * error message reports nothing, because D83 keeps its own timing.
 */
@Composable
fun feedbackOverlay(
    messages: List<FeedbackMessage>,
    onDismiss: (String) -> Unit,
    onAction: (String) -> Unit,
    onInUseChange: (id: String, inUse: Boolean) -> Unit = { _, _ -> },
) {
    // What:     `Column(...)` stacks the messages with the 16dp owner gap.
    // Why:      Column without a fill modifier wraps its widest child, which gives content width and left alignment,
    //           and it takes no modifier from the caller because the container around it is what bounds the width.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // column({ gap: 16, align: "start" }, messages.map(renderMessage));
    // ```
    Column(verticalArrangement = Arrangement.spacedBy(FEEDBACK_OWNER_GAP)) {
        messages.forEach { message ->
            key(message.id) {
                // What:     A message is one block, so it hops whole past the hinge band of tabletop posture (E3).
                // Why:      The overlay floats over the content, and a notice whose words sat on the fold would be
                //           unreadable; the block's own text is what the band is measured against.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // <HoppedBlock band={band}>{(measure) => <Message modifier={measure} />}</HoppedBlock>
                // ```
                tabletopHoppedBlock(band = LocalTabletopBand.current) { textBounds ->
                    feedbackMessageSurface(
                        message = message,
                        onDismiss = onDismiss,
                        onAction = onAction,
                        onInUseChange = onInUseChange,
                        textBounds = textBounds,
                    )
                }
            }
        }
    }
}

// What:     `private fun feedbackMessageSurface(...)` draws one message with its glyph, text, action, and dismiss.
// Why:      Each message keeps its own surface so its live region and touch targets stay independent.
//
// In TS you'd write (pseudocode):
// ```ts
// function feedbackMessageSurface(
//   message: FeedbackMessage, onDismiss: (id: string) => void, onAction: (id: string) => void,
//   onInUseChange: (id: string, inUse: boolean) => void,
// ): UIElement;
// ```
/** Draws one message surface at its content width, announced politely when it appears. */
@Composable
private fun feedbackMessageSurface(
    message: FeedbackMessage,
    onDismiss: (String) -> Unit,
    onAction: (String) -> Unit,
    onInUseChange: (id: String, inUse: Boolean) -> Unit,
    textBounds: Modifier = Modifier,
) {
    // What:     `val colors` takes this message's three colors from the theme roles its kind draws with.
    // Why:      One call holds the whole colour rule of a message kind (D8 as amended on 2026-12-04 for the Undo and
    //           notice pill, D83 for the error message), so the drawing here and the JVM test ask the same place.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const colors = feedbackColors(message.kind, MaterialTheme.colorScheme);
    // ```
    /** Container, content and action colors of this message. */
    val colors: FeedbackColors = feedbackColors(message.kind, MaterialTheme.colorScheme)
    // What:     `val container` and `val content` name the two colors the surface and its children draw with.
    // Why:      Every child of the surface reads the same pair, so one name each keeps the drawing readable.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const container = colors.container;
    // const content = colors.content;
    // ```
    /** Surface color that marks the message kind. */
    val container: Color = colors.container
    /** Text and glyph color that reads on the message container. */
    val content: Color = colors.content
    /** Color of the action button's label, and of the layer its own hover and press draw. */
    val action: Color = colors.action
    // What:     `val ring` says where this message's controls draw their focus ring and in which roles.
    // Why:      The ring must stay visible around the Undo and dismiss controls (D117), and on the inverse surface that
    //           needs the inverse primary near and the pill's own fill around it, drawn inside the control.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const ring = feedbackRing(message.kind);
    // ```
    /** Placement and color pair of this message's focus rings. */
    val ring: FeedbackRing = feedbackRing(message.kind)
    // What:     `interactionSource`, `hovered` and `focusInside` collect the two signals D8's amendment pauses on.
    // Why:      The pill's visible time stops while the pointer is over it or keyboard focus is inside it, and both
    //           signals exist only in composition, so the surface is where they are read.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const interactionSource = useMemo(() => new MutableInteractionSource(), []);
    // const hovered = useHovered(interactionSource);
    // const [focusInside, setFocusInside] = useState(false);
    // ```
    /** Source of the pointer's hover reports for this surface. */
    val interactionSource: MutableInteractionSource = remember { MutableInteractionSource() }
    /** Whether the pointer is over this surface. */
    val hovered: Boolean by interactionSource.collectIsHoveredAsState()
    /** Whether keyboard focus is inside this surface, which is true while one of its controls holds focus. */
    var focusInside: Boolean by remember { mutableStateOf(false) }
    // What:     `inUse` is true while the pointer is over the pill or keyboard focus is inside it.
    // Why:      The error message keeps its own timing (D83), so only a pill of this overlay reports being in use.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const inUse = message.kind.isPill && (hovered || focusInside);
    // ```
    /** Whether the user is on this message, which stops its visible time. */
    val inUse: Boolean = message.kind.isPill && (hovered || focusInside)
    // What:     `rememberUpdatedState(onInUseChange)` keeps the effect below reporting through the newest callback.
    // Why:      The host's callback is a new lambda on every recomposition, and restarting the effect for that would
    //           report the same state again.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const report = useRef(onInUseChange); report.current = onInUseChange;
    // ```
    /** The newest callback that reports whether this message is in use. */
    val reportInUse: (id: String, inUse: Boolean) -> Unit by rememberUpdatedState(onInUseChange)
    // What:     `LaunchedEffect(message, inUse)` reports each change of the message and of the two signals, and
    //           `DisposableEffect` reports the surface leaving the screen.
    // Why:      A message that appears again under the same id (File details keeps one id for every track) keeps this
    //           surface and changes nothing else, so the caller's fresh entry for that id would expire under the
    //           pointer or the focus that is still on it; keying on the message itself reports the stop again for it. A
    //           pill dismissed or expired while the pointer was over it would otherwise leave the caller holding a stop
    //           that nothing ever releases.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // useEffect(() => { if (message.kind.isPill) report.current(message.id, inUse); }, [message, inUse]);
    // useEffect(() => () => { if (message.kind.isPill) report.current(message.id, false); }, [message.id]);
    // ```
    if (message.kind.isPill) {
        LaunchedEffect(message, inUse) {
            reportInUse(message.id, inUse)
        }
        DisposableEffect(message.id) {
            onDispose {
                reportInUse(message.id, false)
            }
        }
    }
    // What:     `inUseModifier` adds the hover and focus readers to a pill and nothing to an error message.
    // Why:      `hoverable` and `onFocusChanged` change no pixel and no layout, so they are added only where their
    //           reports are read (D8 as amended on 2026-12-04; D83 leaves the error message alone).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const inUseModifier = message.kind.isPill
    //   ? [hoverable(interactionSource), onFocusChanged(setFocusInside)]
    //   : [];
    // ```
    /** Modifier that reads the pointer's hover and the focus inside this surface, for a pill only. */
    val inUseModifier: Modifier = if (message.kind.isPill) {
        Modifier.hoverable(interactionSource).onFocusChanged { focusState -> focusInside = focusState.hasFocus }
    } else {
        Modifier
    }
    /** Shape of the message container. */
    val shape = RoundedCornerShape(FEEDBACK_CORNER_RADIUS)
    // What:     `val textMaxLines` and `val textOverflow` hold the line cap and overflow behavior of this kind.
    // Why:      Keystore notices show every word without an ellipsis at any width, while other kinds keep D83's
    //           two-line limit; both values come from the kind's own helpers so the drawing and tests read one place.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const textMaxLines = feedbackTextMaxLines(message.kind);
    // const textOverflow = feedbackTextOverflow(message.kind);
    // ```
    /** Line cap of this message's text. */
    val textMaxLines: Int = feedbackTextMaxLines(message.kind)
    /** How this message's text ends when it exceeds its width. */
    val textOverflow: TextOverflow = feedbackTextOverflow(message.kind)
    // A Surface would clip its children to the shape and cut off the focus ring of its buttons (D117), so the
    // container is a shadow and a fill; every child draws its own content color.
    Box(
        modifier = Modifier
            .testTag(FEEDBACK_MESSAGE_TAG)
            .semantics { liveRegion = LiveRegionMode.Polite }
            .then(inUseModifier)
            .shadow(elevation = FEEDBACK_SHADOW_ELEVATION, shape = shape)
            .background(color = container, shape = shape),
    ) {
        // What:     `Row` places the optional glyph, text, optional action, and dismiss control in one line.
        // Why:      Controls share the surface's vertical center, and the text takes only the width it needs.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // row({ align: "center", padding: { start: 16, end: 8 } }, [glyph?, text, action?, dismiss]);
        // ```
        Row(
            modifier = Modifier.padding(start = FEEDBACK_START_INSET, end = FEEDBACK_END_INSET),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            if (message.kind == FeedbackKind.ERROR || message.glyph == FeedbackGlyph.WARNING) {
                Icon(
                    imageVector = FEEDBACK_WARNING_ICON,
                    contentDescription = null,
                    modifier = Modifier
                        .testTag(FEEDBACK_ICON_TAG)
                        .padding(end = FEEDBACK_ICON_GAP)
                        .size(FEEDBACK_ICON_SIZE),
                    tint = content,
                )
            }
            Text(
                text = message.text,
                color = content,
                style = MaterialTheme.typography.bodyMedium,
                maxLines = textMaxLines,
                overflow = textOverflow,
                // What:     The message's own words report themselves, and the hop is answered from them (E3).
                // Why:      The surface's buttons are taller than its text, so a box would answer the strip too low.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // <span ref={measure} style={{ paddingBlock: 4 }}>{message.text}</span>
                // ```
                modifier = Modifier.weight(1f, fill = false)
                    .padding(vertical = FEEDBACK_TEXT_VERTICAL_INSET)
                    .then(textBounds),
            )
            // What:     `message.actionLabel?.let` draws the action only when the message carries a label.
            // Why:      The Undo message offers its action through this label, and a null label means no action.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (message.actionLabel !== null) renderAction(message.actionLabel);
            // ```
            message.actionLabel?.let { label ->
                // What:     `CompositionLocalProvider` hands everything inside the action control the action's own
                //           color, so the layer a hover or a press draws on it is tinted with the color its label is
                //           drawn in.
                // Why:      Material 3's `TextButton` builds this from its own content color: `Button` gives `Surface`
                //           `colors.contentColor` (`Button.kt` line 266 of the Material 3 1.5.0 sources) and `Surface`
                //           provides `LocalContentColor` with it (line 219), which is what the ripple reads, so a
                //           pressed label stays on the layer the sweep measures (D8 as amended); an error message's
                //           action is the content color, so its drawn layer stays the one D83 gives it.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // <ContentColor value={colors.action}>
                //   <TextButton contentColor={colors.action}>{label}</TextButton>
                // </ContentColor>
                // ```
                CompositionLocalProvider(LocalContentColor provides action) {
                    TextButton(
                        onClick = { onAction(message.id) },
                        colors = ButtonDefaults.textButtonColors(contentColor = colors.action),
                        modifier = Modifier.defaultMinSize(
                            minWidth = FEEDBACK_TOUCH_TARGET,
                            minHeight = FEEDBACK_TOUCH_TARGET,
                        ).focusRing(CircleShape, ring.placement, ring.colors),
                    ) {
                        Text(text = label, fontWeight = FontWeight.Bold)
                    }
                }
            }
            // What:     `CompositionLocalProvider` gives the dismiss target's hover and pressed layer the message's
            //           content color, which is the inverse on-surface on the pill, because `IconButton` attaches its
            //           ripple to a box drawn before the provider it makes for its own content (D8 as amended).
            // Why:      The icon's tint is set on the `Icon` itself, and only the layer needs this local.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // <ContentColor value={colors.content}><IconButton><Icon tint={content} /></IconButton></ContentColor>
            // ```
            CompositionLocalProvider(LocalContentColor provides colors.content) {
                IconButton(
                    onClick = { onDismiss(message.id) },
                    modifier = Modifier.size(FEEDBACK_TOUCH_TARGET).focusRing(CircleShape, ring.placement, ring.colors),
                ) {
                    Icon(
                        imageVector = FEEDBACK_CLOSE_ICON,
                        contentDescription = feedbackDismissDescription(message.kind),
                        tint = content,
                    )
                }
            }
        }
    }
}

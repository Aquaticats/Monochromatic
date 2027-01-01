// What:     `package dev.monochromatic.musicplayer` places the transport deck beside the other
//           player composables of the app.
// Why:      The deck is a stateless composable that screens import without reaching into
//           MainActivity.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer

// What:     Imports from `core` bring in the four-state playback mode type.
// Why:      The deck displays and reports the same mode that playback uses.
//
// In TS you'd write (pseudocode):
// ```ts
// import { PlaybackMode } from "core/PlaybackMode";
// ```
import dev.monochromatic.musicplayer.core.NO_SOUND_OUTPUT_TEXT
import dev.monochromatic.musicplayer.theme.RoleSet
import dev.monochromatic.musicplayer.queue.PlaybackMode
import dev.monochromatic.musicplayer.core.shuffleFolderRoomPx
import dev.monochromatic.musicplayer.core.shuffleFolderTextWidthPx
import dev.monochromatic.musicplayer.core.shuffleLabelSlotWidthPx
import dev.monochromatic.musicplayer.core.TabletopBand
import dev.monochromatic.musicplayer.core.TabletopRowHop

// What:     Imports from `androidx.compose.foundation` bring in layout, selection, scrolling,
//           system inset, and dark-theme helpers.
// Why:      The deck uses them for its background, seek row, mode group, and safe-area padding.
//
// In TS you'd write (pseudocode):
// ```ts
// import { verticalScroll } from "compose/foundation";
// ```
import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.animation.core.tween
import androidx.compose.foundation.background
import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.RowScope
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.defaultMinSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.navigationBars
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.only
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.wrapContentHeight
import androidx.compose.foundation.layout.systemGestures
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.layout.windowInsetsPadding
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.WindowInsetsSides
import androidx.compose.foundation.rememberScrollState
import androidx.compose.ui.graphics.RectangleShape
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.interaction.collectIsFocusedAsState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll

// What:     Imports from `androidx.compose.material3` bring in Material 3 buttons, text,
//           slider, segmented-button defaults, and the theme accessor.
// Why:      The deck uses Material 3 roles so it follows the app theme.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Slider, Text, OutlinedButton, MaterialTheme } from "material3";
// ```
import androidx.compose.material3.ButtonDefaults
import androidx.compose.material3.FilledIconButton
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.OutlinedIconButton
import androidx.compose.material3.SegmentedButtonDefaults
import androidx.compose.material3.Slider
import androidx.compose.material3.SliderDefaults
import androidx.compose.material3.Text
import androidx.compose.material3.rememberSliderState
import androidx.compose.runtime.Composable
// What:     `import androidx.compose.runtime.compositionLocalOf` brings in the maker of a context value.
// Why:      The deck hands "switched off" down to its buttons.
//
// In TS you'd write (pseudocode):
// ```ts
// import { createContext } from 'react';
// ```
import androidx.compose.runtime.compositionLocalOf
// What:     `import androidx.compose.runtime.ProvidableCompositionLocal` brings in the type of a context that can
//           be set.
// Why:      The deck hands "switched off" down to its buttons.
//
// In TS you'd write (pseudocode):
// ```ts
// import { createContext } from 'react';
// ```
import androidx.compose.runtime.ProvidableCompositionLocal
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.SideEffect
import androidx.compose.runtime.derivedStateOf
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableDoubleStateOf
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue

// What:     Imports from `androidx.compose.ui` bring in modifiers, colors, vectors, text
//           measurement, density, layout direction, focus handles, and semantics.
// Why:      The mode control measures labels and publishes radio semantics for each segment,
//           and the seek slider repeats the focus and progress semantics clearing removes.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Modifier, Color, Density, LayoutDirection } from "compose/ui";
// ```
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.graphics.Shape
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.focus.FocusRequester
import androidx.compose.ui.focus.focusRequester
import androidx.compose.ui.graphics.vector.addPathNodes
import androidx.compose.ui.layout.SubcomposeLayout
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.LocalLayoutDirection
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.semantics.CollectionInfo
import androidx.compose.ui.semantics.CollectionItemInfo
import androidx.compose.ui.semantics.ProgressBarRangeInfo
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.collectionInfo
import androidx.compose.ui.semantics.collectionItemInfo
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.disabled
import androidx.compose.ui.semantics.focused
import androidx.compose.ui.semantics.progressBarRangeInfo
import androidx.compose.ui.semantics.requestFocus
import androidx.compose.ui.semantics.setProgress
import androidx.compose.ui.semantics.role
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.selected
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.stateDescription
import androidx.compose.ui.semantics.testTagsAsResourceId
import androidx.compose.ui.semantics.traversalIndex
import androidx.compose.ui.text.rememberTextMeasurer
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.Constraints
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.IntOffset
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.LayoutDirection
import kotlin.math.abs
import kotlin.math.round
import kotlin.math.roundToInt

// What:     `private val DECK_VERTICAL_PADDING: Dp = 16.dp` names the deck's outer vertical inset.
// Why:      The accepted deck keeps 16dp above the heading and below the mode control.
//
// In TS you'd write (pseudocode):
// ```ts
// const DECK_VERTICAL_PADDING = 16;
// ```
// What:     `private const val DECK_HEADING_GROUP` and its two neighbours number the deck column's children.
// Why:      The hinge rule moves a group whole, and a strip has to name the group it starts above (E3).
//
// In TS you'd write (pseudocode):
// ```ts
// const DECK_HEADING_GROUP = 0; const DECK_SEEK_GROUP = 1; const DECK_CONTROLS_GROUP = 2;
// ```
/** Index of the deck's heading group among the deck column's children. */
private const val DECK_HEADING_GROUP: Int = 0

/** Index of the deck's seek row among the deck column's children. */
private const val DECK_SEEK_GROUP: Int = 1

/** Index of the deck's transport and mode group among the deck column's children. */
private const val DECK_CONTROLS_GROUP: Int = 2

/** Outer vertical inset above the heading and below the mode control. */
private val DECK_VERTICAL_PADDING: Dp = 16.dp

// What:     `internal const val TRANSPORT_DECK_TAG: String = "transport-deck"` names the drawn deck for tests.
// Why:      The wiring tests measure the deck's bounds to pin the feedback overlay's distance above it (D29).
//
// In TS you'd write (pseudocode):
// ```ts
// const TRANSPORT_DECK_TAG = "transport-deck";
// ```
/** Test tag of the transport deck's outer column, which is the box the overlay floats above. */
internal const val TRANSPORT_DECK_TAG: String = "transport-deck"

// What:     `internal const val POSITION_SLIDER_TAG: String = "track-position-slider"` names the position slider for
//           the shared screen-reader focus reader.
// Why:      the delegate reports the focused node's resource id, which Compose fills from this test tag.
//
// In TS you'd write (pseudocode):
// ```ts
// const POSITION_SLIDER_TAG = "track-position-slider";
// ```
/** Test tag and screen-reader focus name of the deck's position slider. */
internal const val POSITION_SLIDER_TAG: String = "track-position-slider"

// What:     `private const val POSITION_JUMP_SECONDS: Double = 2.0` is the least change in position that counts as a
//           jump while the screen reader rests on the slider.
// Why:      Android polls the position every 200 ms (5 Hz, PlaybackProgress.kt), so a playing song moves about 0.2 s
//           per report; 2 s is ten reports, above normal playback and below media-control seeks of 10 s.
//
// In TS you'd write (pseudocode):
// ```ts
// const POSITION_JUMP_SECONDS = 2.0;
// ```
/** Least position change while TalkBack rests on the slider that counts as a jump, in seconds. */
private const val POSITION_JUMP_SECONDS: Double = 2.0

// What:     `private const val POSITION_RANGE_EDGE_MARGIN: Float = 0.001f` keeps the exposed range current just
//           inside both ends.
// Why:      Compose offers scroll forward only while current is below the end and scroll backward only above the
//           start, and keeping both available while the range is frozen lets TalkBack step from any actual place.
//
// In TS you'd write (pseudocode):
// ```ts
// const POSITION_RANGE_EDGE_MARGIN = 0.001;
// ```
/** Margin in fraction from both slider ends that keeps both screen-reader scroll actions offered. */
private const val POSITION_RANGE_EDGE_MARGIN: Float = 0.001f

// What:     `private const val PROGRESS_ACTION_STEPS: Float = 20f` is the number of steps Compose UI's progress
//           action divides a zero-step range into.
// Why:      the delegate adds range / 20 to current for each screen-reader step, and the slider maps that delta onto
//           the song's actual position when its exposed range is frozen.
//
// In TS you'd write (pseudocode):
// ```ts
// const PROGRESS_ACTION_STEPS = 20;
// ```
/** Steps Compose UI divides a zero-step progress range into for each screen-reader step. */
private const val PROGRESS_ACTION_STEPS: Float = 20f

// What:     `private const val SCROLL_STEP_TOLERANCE: Float = 0.001f` tells a screen-reader step from an absolute
//           progress request.
// Why:      floating point arithmetic on the range leaves a little slack around range / 20.
//
// In TS you'd write (pseudocode):
// ```ts
// const SCROLL_STEP_TOLERANCE = 0.001;
// ```
/** Tolerance in fraction that recognizes one screen-reader progress step. */
private const val SCROLL_STEP_TOLERANCE: Float = 0.001f

// What:     `private const val MILLISECONDS_PER_SECOND: Double = 1_000.0` converts a seek target to milliseconds.
// Why:      walking a range in float leaves a target like 9.999999 instead of 10, and the deck's clock truncates,
//           so rounding to milliseconds keeps the new time exact.
//
// In TS you'd write (pseudocode):
// ```ts
// const MILLISECONDS_PER_SECOND = 1000;
// ```
/** Milliseconds in one second, used to round seek targets. */
private const val MILLISECONDS_PER_SECOND: Double = 1_000.0

// What:     `private fun millisecondsRounded(seconds)` rounds a position to the nearest millisecond.
// Why:      the deck clock truncates fractional seconds, so a float seek must land on the second it asked for.
//
// In TS you'd write (pseudocode):
// ```ts
// const millisecondsRounded = (seconds: number): number =>
//   Math.round(seconds * MILLISECONDS_PER_SECOND) / MILLISECONDS_PER_SECOND;
// ```
/** Returns [seconds] rounded to the nearest millisecond. */
private fun millisecondsRounded(seconds: Double): Double =
    round(seconds * MILLISECONDS_PER_SECOND) / MILLISECONDS_PER_SECOND

// What:     `private val DECK_GROUP_SPACING: Dp = 8.dp` names the gap between deck groups.
// Why:      The accepted cover deck uses 8dp between heading, seek, transport, and mode groups.
//
// In TS you'd write (pseudocode):
// ```ts
// const DECK_GROUP_SPACING = 8;
// ```
/** Vertical gap between the heading, seek row, transport row, and mode control. */
private val DECK_GROUP_SPACING: Dp = 8.dp

// What:     `private val DECK_HORIZONTAL_PADDING: Dp = 16.dp` names the deck's outer horizontal inset.
// Why:      On a phone, with no crease, the deck had no side inset at all, so the clocks, the slider and the mode
//           control touched the screen edges while the list rows and the top bar keep 16dp.
//
// In TS you'd write (pseudocode):
// ```ts
// const DECK_HORIZONTAL_PADDING = 16;
// ```
/** Outer horizontal inset of the deck's content, equal to the list rows'; a larger crease clearance wins. */
private val DECK_HORIZONTAL_PADDING: Dp = 16.dp

// What:     `private val STACKED_CONTROL_SPACING: Dp = 16.dp` names the gap between stacked transport and mode groups.
// Why:      At large text the transport buttons sit above the mode control, and at 8dp their outlines read as touching.
//
// In TS you'd write (pseudocode):
// ```ts
// const STACKED_CONTROL_SPACING = 16;
// ```
/** Vertical gap between the transport row and the mode control when they are stacked. */
private val STACKED_CONTROL_SPACING: Dp = 16.dp

// What:     `private val CONTROL_SPACING: Dp = 8.dp` names the horizontal gap in seek and transport rows.
// Why:      The accepted deck spaces time labels, slider, and transport buttons at 8dp.
//
// In TS you'd write (pseudocode):
// ```ts
// const CONTROL_SPACING = 8;
// ```
/** Horizontal gap between time labels, the slider, and transport buttons. */
private val CONTROL_SPACING: Dp = 8.dp

// What:     `private val MIN_TARGET: Dp = 48.dp` names the minimum touch target of each segment.
// Why:      Every mode segment keeps a 48dp minimum target at every layout.
//
// In TS you'd write (pseudocode):
// ```ts
// const MIN_TARGET = 48;
// ```
/** Minimum width and height of one tappable target, such as a mode segment or a heading part. */
private val MIN_TARGET: Dp = 48.dp

// What:     `private val ONE_LINE_CONTROL_GAP: Dp = 16.dp` is the gap between transport and mode when they share a row.
// Why:      Sixteen dp separates the two groups clearly, and it is counted once in the one-line width check.
//
// In TS you'd write (pseudocode):
// ```ts
// const ONE_LINE_CONTROL_GAP = 16;
// ```
/** Minimum horizontal gap between the transport buttons and the mode control when they share one row. */
private val ONE_LINE_CONTROL_GAP: Dp = 16.dp

// What:     `private val SEGMENT_OVERLAP: Dp = (-1).dp` shares one hairline between adjacent segments.
// Why:      Connected segments overlap by one dp so the outlines read as one control.
//
// In TS you'd write (pseudocode):
// ```ts
// const SEGMENT_OVERLAP = -1;
// ```
/** Negative spacing that makes adjacent segment outlines share one edge. */
private val SEGMENT_OVERLAP: Dp = (-1).dp

// What:     `private val SEGMENT_OUTER_RADIUS: Dp = 20.dp` rounds only the outside corners.
// Why:      Multi-row layouts keep internal edges square so the group reads as one control.
//
// In TS you'd write (pseudocode):
// ```ts
// const SEGMENT_OUTER_RADIUS = 20;
// ```
/** Corner radius applied only to the outside corners of a multi-row mode group. */
private val SEGMENT_OUTER_RADIUS: Dp = 20.dp

// What:     `private val ONE_ROW_MIN_WIDTH: Dp = 189.dp` is the narrowest width of one row.
// Why:      Four 48dp targets less three shared edges keep every segment at its minimum target.
//
// In TS you'd write (pseudocode):
// ```ts
// const ONE_ROW_MIN_WIDTH = 4 * 48 - 3;
// ```
/** Width floor below which the mode control stops using one row. */
private val ONE_ROW_MIN_WIDTH: Dp = 189.dp

// What:     `private val TWO_ROW_MIN_WIDTH: Dp = 95.dp` is the narrowest width of two rows.
// Why:      Two 48dp targets less one shared edge keep each row segment at its minimum target.
//
// In TS you'd write (pseudocode):
// ```ts
// const TWO_ROW_MIN_WIDTH = 2 * 48 - 1;
// ```
/** Width floor below which the mode control stops using two rows. */
private val TWO_ROW_MIN_WIDTH: Dp = 95.dp

// What:     `private val SEGMENT_ICON_END_SPACING: Dp = 8.dp` separates the check mark from its label.
// Why:      The selected segment keeps its check mark visually attached to the label.
//
// In TS you'd write (pseudocode):
// ```ts
// const SEGMENT_ICON_END_SPACING = 8;
// ```
/** Gap between the check mark and the label of the selected segment. */
private val SEGMENT_ICON_END_SPACING: Dp = 8.dp

// What:     `private val ICON_SIZE: Dp = 24.dp` is the nominal size of each transport glyph.
// Why:      The drawn glyphs use the same 24dp grid as the Material icon set they replace.
//
// In TS you'd write (pseudocode):
// ```ts
// const ICON_SIZE = 24;
// ```
/** Nominal width and height of each drawn transport glyph. */
private val ICON_SIZE: Dp = 24.dp

// What:     `private const val ICON_VIEWPORT: Float = 24f` is the coordinate space of each glyph path.
// Why:      Path data is written on a 24 by 24 grid so it scales with `ICON_SIZE`.
//
// In TS you'd write (pseudocode):
// ```ts
// const ICON_VIEWPORT = 24;
// ```
/** Coordinate extent of each glyph path on both axes. */
private const val ICON_VIEWPORT: Float = 24f

// What:     `private const val SECONDS_PER_MINUTE: Long = 60L` converts whole seconds to minutes.
// Why:      The time labels print `m:ss` from a whole-second count.
//
// In TS you'd write (pseudocode):
// ```ts
// const SECONDS_PER_MINUTE = 60;
// ```
/** Number of seconds in one minute for the clock label. */
private const val SECONDS_PER_MINUTE: Long = 60L

// What:     `private const val SHUFFLE_PREFIX: String = "Shuffle "` is the fixed label prefix.
// Why:      The folder name follows a stable prefix so the verb stays visible when the name truncates.
//
// In TS you'd write (pseudocode):
// ```ts
// const SHUFFLE_PREFIX = "Shuffle ";
// ```
/** Fixed text before the folder name in the shuffle-folder segment. */
internal const val SHUFFLE_PREFIX: String = "Shuffle "

// What:     `private const val SHUFFLE_WIDTH_REFERENCE: String = "Camellia"` sets the width cap.
// Why:      Long folder names truncate to the rendered width of this reference name.
//
// In TS you'd write (pseudocode):
// ```ts
// const SHUFFLE_WIDTH_REFERENCE = "Camellia";
// ```
/** Reference folder name whose rendered width caps the shuffle-folder text. */
private const val SHUFFLE_WIDTH_REFERENCE: String = "Camellia"

// What:     `private const val CHECK_PATH: String` holds the check mark outline.
// Why:      The check mark appears on the selected segment without an extended icon dependency.
//
// In TS you'd write (pseudocode):
// ```ts
// const CHECK_PATH = "M9 16.17L4.83 12l-1.42 1.41L9 19 21 7l-1.41-1.41z";
// ```
/** SVG path data for the check mark on a 24 by 24 grid. */
private const val CHECK_PATH: String = "M9 16.17L4.83 12l-1.42 1.41L9 19 21 7l-1.41-1.41z"

// What:     `private const val PLAY_PATH: String` holds the play triangle outline.
// Why:      The play button shows this glyph while playback is paused.
//
// In TS you'd write (pseudocode):
// ```ts
// const PLAY_PATH = "M8 5v14l11-7z";
// ```
/** SVG path data for the play triangle on a 24 by 24 grid. */
private const val PLAY_PATH: String = "M8 5v14l11-7z"

// What:     `private const val PAUSE_PATH: String` holds the two pause bars.
// Why:      The pause button shows this glyph while playback is running.
//
// In TS you'd write (pseudocode):
// ```ts
// const PAUSE_PATH = "M6 19h4V5H6v14zm8-14v14h4V5h-4z";
// ```
/** SVG path data for the two pause bars on a 24 by 24 grid. */
private const val PAUSE_PATH: String = "M6 19h4V5H6v14zm8-14v14h4V5h-4z"

// What:     `private const val SKIP_PREVIOUS_PATH: String` holds the previous-track glyph.
// Why:      The previous button uses a bar and a left-pointing triangle.
//
// In TS you'd write (pseudocode):
// ```ts
// const SKIP_PREVIOUS_PATH = "M6 6h2v12H6zM9.5 12l8.5 6V6z";
// ```
/** SVG path data for the previous-track glyph on a 24 by 24 grid. */
private const val SKIP_PREVIOUS_PATH: String = "M6 6h2v12H6zM9.5 12l8.5 6V6z"

// What:     `private const val SKIP_NEXT_PATH: String` holds the next-track glyph.
// Why:      The next button uses a right-pointing triangle and a bar.
//
// In TS you'd write (pseudocode):
// ```ts
// const SKIP_NEXT_PATH = "M6 18l8.5-6L6 6v12zM16 6v12h2V6h-2z";
// ```
/** SVG path data for the next-track glyph on a 24 by 24 grid. */
private const val SKIP_NEXT_PATH: String = "M6 18l8.5-6L6 6v12zM16 6v12h2V6h-2z"

// What:     `data class TransportDeckModel(...)` is the immutable state the deck displays.
// Why:      The caller owns playback state and passes one snapshot per frame.
//
// In TS you'd write (pseudocode):
// ```ts
// type TransportDeckModel = { title: string; subtitle: string; positionSec: number;
//   durationSec: number; playing: boolean; mode: PlaybackMode; shuffleFolderLabel: string;
//   folderLabel: string };
// ```
/** Snapshot of playback state rendered by [transportDeck]. */
data class TransportDeckModel(
    // What:     `val title: String` is the playing track title.
    // Why:      The heading names the track the deck controls.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // title: string;
    // ```
    /** Title of the playing track shown in the heading. */
    val title: String,
    // What:     `val subtitle: String` is the preformatted line under the title.
    // Why:      The caller formats the position and loudness text, so the deck draws it unchanged.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // subtitle: string;
    // ```
    /** Preformatted line drawn under the title, such as the track index and true peak. */
    val subtitle: String,
    // What:     `val positionSec: Double` is the playhead in seconds.
    // Why:      The seek row shows the elapsed time and the slider position from it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // positionSec: number;
    // ```
    /** Current playhead position in seconds. */
    val positionSec: Double,
    // What:     `val durationSec: Double` is the track length in seconds.
    // Why:      The seek row shows the total time and scales slider fractions to seconds.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // durationSec: number;
    // ```
    /** Total track length in seconds. */
    val durationSec: Double,
    // What:     `val playing: Boolean` records whether playback is running.
    // Why:      The center button shows pause while playing and play while paused.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // playing: boolean;
    // ```
    /** True while playback is running. */
    val playing: Boolean,
    // What:     `val mode: PlaybackMode` is the selected playback mode.
    // Why:      The mode control marks exactly one segment as selected.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // mode: PlaybackMode;
    // ```
    /** Playback mode whose segment is marked selected. */
    val mode: PlaybackMode,
    // What:     `val shuffleFolderLabel: String` is the folder name shown in the shuffle segment.
    // Why:      The shuffle-folder segment names the folder that shuffling is scoped to.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // shuffleFolderLabel: string;
    // ```
    /** Folder name shown after the shuffle prefix in the shuffle-folder segment. */
    val shuffleFolderLabel: String,
    // What:     `val folderLabel: String` is the folder that holds the playing track.
    // Why:      The heading shows it before the track title, and an empty text means nothing is playing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // folderLabel: string;
    // ```
    /** Name of the directory that holds the playing track, or an empty text when no track is playing. */
    val folderLabel: String = "",
    /** True while the sound output is missing, which the line under the title then says (D150). */
    val outputMissing: Boolean = false,
    // What:     `val enabled: Boolean = true` is false while there is no track to control.
    // Why:      The controls then stand switched off, in their places, instead of going away.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // enabled?: boolean;
    // ```
    /** False while the player has no track, which switches every control of the deck off. */
    val enabled: Boolean = true,
)

// What:     `data class TransportDeckActions(...)` bundles the callbacks the deck reports through.
// Why:      The deck never mutates playback itself; the caller decides what each action does.
//
// In TS you'd write (pseudocode):
// ```ts
// type TransportDeckActions = { onSeek(sec: number): void; onPrevious(): void;
//   onTogglePlay(): void; onNext(): void; onSelectMode(mode: PlaybackMode): void;
//   onRevealPlaying?(): void; onRevealFolder?(): void };
// ```
/** Callbacks the deck invokes when the user acts on it. */
data class TransportDeckActions(
    // What:     `val onSeek: (Double) -> Unit` receives an absolute target position.
    // Why:      The slider reports a fraction that the deck converts to seconds before calling it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // onSeek: (positionSec: number) => void;
    // ```
    /** Requests a seek to an absolute position in seconds. */
    val onSeek: (Double) -> Unit,
    // What:     `val onPrevious: () -> Unit` reports the previous-track button.
    // Why:      The caller decides which track precedes the playing one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // onPrevious: () => void;
    // ```
    /** Requests the previous track. */
    val onPrevious: () -> Unit,
    // What:     `val onTogglePlay: () -> Unit` reports the center play or pause button.
    // Why:      The caller owns the playback state and decides whether to play or pause.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // onTogglePlay: () => void;
    // ```
    /** Requests a play or pause toggle. */
    val onTogglePlay: () -> Unit,
    // What:     `val onNext: () -> Unit` reports the next-track button.
    // Why:      The caller decides which track follows the playing one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // onNext: () => void;
    // ```
    /** Requests the next track. */
    val onNext: () -> Unit,
    // What:     `val onSelectMode: (PlaybackMode) -> Unit` reports a mode-segment selection.
    // Why:      The caller persists the mode, so the deck only reports the choice.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // onSelectMode: (mode: PlaybackMode) => void;
    // ```
    /** Requests selection of one playback mode. */
    val onSelectMode: (PlaybackMode) -> Unit,
    // What:     `val onRevealPlaying: (() -> Unit)?` reports a tap on the playing title, or is null for no tap target.
    // Why:      A tap on the playing track's name jumps the list to that track; the deck under Search has no list to
    //           jump in, so it passes null and draws the heading as plain text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // onRevealPlaying?: () => void;
    // ```
    /** Requests that the list shows the playing track, or null when the heading is not tappable. */
    val onRevealPlaying: (() -> Unit)? = null,
    // What:     `val onRevealFolder: (() -> Unit)?` reports a tap on the folder part of the heading, or is null
    //           for no tap target.
    // Why:      A tap on the folder name scrolls the list to the playing track's subfolder, and the deck under Search
    //           passes null so the folder name is plain text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // onRevealFolder?: () => void;
    // ```
    /** Requests that the list shows the folder of the playing track, or null when the folder part is not tappable. */
    val onRevealFolder: (() -> Unit)? = null,
)

// What:     `internal enum class ModeControlLayout` names the three arrangements of the mode control.
// Why:      A pure function can choose the arrangement and tests can assert the choice without Compose.
//
// In TS you'd write (pseudocode):
// ```ts
// type ModeControlLayout = "one-row" | "two-row" | "four-row";
// ```
/** Arrangements the mode control can take, from fewest rows to most rows. */
internal enum class ModeControlLayout {
    // What:     `ONE_ROW` is the single connected row with intrinsic segment widths.
    // Why:      It is the first choice when every full label fits at the current width.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const oneRow = "one-row";
    // ```
    /** One connected row of four segments with intrinsic widths. */
    ONE_ROW,

    // What:     `TWO_ROW` is the connected two-by-two block.
    // Why:      It is the second choice when labels fit two per row but not one row.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const twoRow = "two-row";
    // ```
    /** Two connected rows of two segments each. */
    TWO_ROW,

    // What:     `FOUR_ROW` is the connected vertical stack of four segments.
    // Why:      It is the final fallback when even two segments cannot share a row.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const fourRow = "four-row";
    // ```
    /** Four connected rows of one segment each. */
    FOUR_ROW,
}

// What:     `internal fun modeControlLayoutFor(...)` chooses the arrangement from width and overflow.
// Why:      The thresholds and overflow fallbacks are testable without a Compose runtime.
//
// In TS you'd write (pseudocode):
// ```ts
// function modeControlLayoutFor(widthDp: number, oneRowOverflowed: boolean,
//   twoRowOverflowed: boolean): ModeControlLayout { ... }
// ```
/**
 * Picks the fewest connected rows that fit, honoring text overflow reported by earlier layouts.
 *
 * @param widthDp available width of mode control
 * @param oneRowOverflowed true when one row previously clipped a label at this width
 * @param twoRowOverflowed true when two rows previously clipped a label at this width
 * @return arrangement to draw
 */
internal fun modeControlLayoutFor(
    widthDp: Dp,
    oneRowOverflowed: Boolean,
    twoRowOverflowed: Boolean,
): ModeControlLayout {
    if (widthDp >= ONE_ROW_MIN_WIDTH && !oneRowOverflowed) {
        return ModeControlLayout.ONE_ROW
    }
    if (widthDp >= TWO_ROW_MIN_WIDTH && !twoRowOverflowed) {
        return ModeControlLayout.TWO_ROW
    }
    return ModeControlLayout.FOUR_ROW
}

// What:     `internal fun deckControlsFitOneLine(...)` decides whether transport and mode share one row.
// Why:      The check is pure pixel arithmetic, so the exact boundary is testable without a Compose runtime.
//
// In TS you'd write (pseudocode):
// ```ts
// function deckControlsFitOneLine(availableWidthPx: number, transportWidthPx: number,
//   modeWidthPx: number, gapPx: number): boolean { ... }
// ```
/**
 * Reports whether the transport buttons, one gap, and the one-row mode control fit in the available width.
 *
 * @param availableWidthPx usable width of the controls group in pixels
 * @param transportWidthPx natural width of transport buttons in pixels
 * @param modeWidthPx natural width of one-row mode control in pixels
 * @param gapPx gap between the two groups in pixels, counted once
 * @return true when transport, gap, and mode together fit within availableWidthPx
 */
internal fun deckControlsFitOneLine(
    availableWidthPx: Int,
    transportWidthPx: Int,
    modeWidthPx: Int,
    gapPx: Int,
): Boolean {
    /** Sum in Long so extreme widths cannot wrap around and report a false fit. */
    val requiredWidthPx: Long = transportWidthPx.toLong() + gapPx.toLong() + modeWidthPx.toLong()
    return availableWidthPx.toLong() >= requiredWidthPx
}

// What:     `private val MODE_SEGMENT_ORDER: List<PlaybackMode>` fixes the left-to-right segment order.
// Why:      Segment position drives the connected corner shapes and the traversal order.
//
// In TS you'd write (pseudocode):
// ```ts
// const MODE_SEGMENT_ORDER: readonly PlaybackMode[] =
//   ["repeat", "in_order", "shuffle_page", "shuffle_all"];
// ```
/** Left-to-right order of the four mode segments. */
private val MODE_SEGMENT_ORDER: List<PlaybackMode> = listOf(
    PlaybackMode.REPEAT,
    PlaybackMode.IN_ORDER,
    PlaybackMode.SHUFFLE_PAGE,
    PlaybackMode.SHUFFLE_ALL,
)

// What:     `private fun Modifier.playOrderCollectionGroup()` marks a mode-control container as a list of the four play
//           orders, read as places 1 to 4 of 4.
// Why:      Compose's automatic `selectableGroup` item positions count placement order among siblings of the layout
//           tree, so in the two-by-two arrangement, whose rows are nested Row nodes, the columns came out 0,
//           2, 0, 2 and TalkBack spoke 1, 3, 1, 3 of 4. One explicit list of four rows, whose place every segment
//           states, reads the same in every arrangement.
//
// In TS you'd write (pseudocode):
// ```ts
// const playOrderCollectionGroup = (): Modifier =>
//   semantics({ collectionInfo: new CollectionInfo(4, 1) });
// ```
/** Marks a mode-control container as a vertical list of the four play orders. */
private fun Modifier.playOrderCollectionGroup(): Modifier =
    semantics { collectionInfo = CollectionInfo(rowCount = MODE_SEGMENT_ORDER.size, columnCount = 1) }

// What:     `private fun playOrderPlaceOf(mode)` returns the zero-based place of [mode] in the reading order.
// Why:      TalkBack speaks the item position a collection item gives, and the reading order is the same in every
//           arrangement of the mode control.
//
// In TS you'd write (pseudocode):
// ```ts
// const playOrderPlaceOf = (mode: PlaybackMode): number => MODE_SEGMENT_ORDER.indexOf(mode);
// ```
/** Returns the zero-based place of one playback mode in the play-order reading order. */
private fun playOrderPlaceOf(mode: PlaybackMode): Int = MODE_SEGMENT_ORDER.indexOf(mode)

// What:     `internal fun modeLabelFor(...)` maps one playback mode to its visible label.
// Why:      Visible labels are fixed except the folder name, which the caller supplies.
//
// In TS you'd write (pseudocode):
// ```ts
// function modeLabelFor(mode: PlaybackMode, folder: string): string { ... }
// ```
/** Returns the visible segment text for one playback mode. */
internal fun modeLabelFor(mode: PlaybackMode, shuffleFolderLabel: String): String = when (mode) {
    PlaybackMode.REPEAT -> "Repeat"
    PlaybackMode.IN_ORDER -> "In order"
    PlaybackMode.SHUFFLE_PAGE -> SHUFFLE_PREFIX + shuffleFolderLabel
    PlaybackMode.SHUFFLE_ALL -> "Shuffle all"
}

// What:     `internal fun modeAccessibleLabelFor(...)` maps one playback mode to its spoken label.
// Why:      Screen readers hear fuller phrases than the compact visible labels show.
//
// In TS you'd write (pseudocode):
// ```ts
// function modeAccessibleLabelFor(mode: PlaybackMode, folder: string): string { ... }
// ```
/** Returns the spoken description for one playback mode segment. */
internal fun modeAccessibleLabelFor(mode: PlaybackMode, shuffleFolderLabel: String): String =
    when (mode) {
        PlaybackMode.REPEAT -> "Repeat track"
        PlaybackMode.IN_ORDER -> "Play in order"
        PlaybackMode.SHUFFLE_PAGE -> SHUFFLE_PREFIX + shuffleFolderLabel
        PlaybackMode.SHUFFLE_ALL -> "Shuffle all folders"
    }

// What:     `internal fun deckClockLabel(...)` formats whole seconds as `m:ss`.
// Why:      The seek row shows elapsed and total time in one fixed, locale-independent form.
//
// In TS you'd write (pseudocode):
// ```ts
// function deckClockLabel(seconds: number): string {
//   const total = Math.max(0, Math.trunc(seconds));
//   return `${Math.trunc(total / 60)}:${String(total % 60).padStart(2, "0")}`;
// }
// ```
/** Formats a non-negative duration in seconds as minutes and two-digit seconds. */
internal fun deckClockLabel(seconds: Double): String {
    /** Whole seconds with negatives and NaN clamped to zero. */
    val total: Long = seconds.toLong().coerceAtLeast(0L)
    /** Whole minutes in the duration. */
    val minutes: Long = total / SECONDS_PER_MINUTE
    /** Seconds left after whole minutes are removed. */
    val remainder: Long = total % SECONDS_PER_MINUTE
    return "$minutes:${remainder.toString().padStart(2, '0')}"
}

// What:     `internal fun progressFractionFor(...)` converts a position into a slider fraction.
// Why:      The slider needs a value in 0 to 1 even when the duration is zero or unknown.
//
// In TS you'd write (pseudocode):
// ```ts
// function progressFractionFor(positionSec: number, durationSec: number): number {
//   if (!(durationSec > 0)) return 0;
//   return Math.min(1, Math.max(0, positionSec / durationSec));
// }
// ```
/** Returns the playhead as a fraction of the track in the closed range zero to one. */
internal fun progressFractionFor(positionSec: Double, durationSec: Double): Float {
    if (durationSec <= 0.0) {
        return 0f
    }
    /** Raw position divided by duration before clamping. */
    val fraction: Float = (positionSec / durationSec).toFloat()
    if (fraction.isNaN()) {
        return 0f
    }
    return fraction.coerceIn(0f, 1f)
}

// What:     `internal fun seekStateDescription(...)` words the slider's current and total time as one phrase.
// Why:      TalkBack reads the slider's state after its name, and its own fraction of a unitless range says nothing
//           about the song; the deck's two clocks say the same times in a form a listener knows. While the length is
//           unknown the eye sees no total clock, so the slider speaks the elapsed time alone.
//
// In TS you'd write (pseudocode):
// ```ts
// const seekStateDescription = (positionSec: number, durationSec: number): string =>
//   durationSec > 0 ? `${deckClockLabel(positionSec)} of ${deckClockLabel(durationSec)}` : deckClockLabel(positionSec);
// ```
/** Returns the seek slider's spoken state, such as `0:03 of 0:12`, from the same clocks the deck shows. */
internal fun seekStateDescription(positionSec: Double, durationSec: Double): String =
    if (durationSec > 0.0) {
        "${deckClockLabel(positionSec)} of ${deckClockLabel(durationSec)}"
    } else {
        deckClockLabel(positionSec)
    }

// What:     `private fun clampedProgressFraction(fraction)` keeps a slider fraction just inside both ends.
// Why:      Compose offers scroll forward only while current is below the end and scroll backward only above the
//           start, so a frozen exposed range keeps both available while TalkBack rests on the slider.
//
// In TS you'd write (pseudocode):
// ```ts
// const clampedProgressFraction = (fraction: number): number =>
//   Math.min(1 - POSITION_RANGE_EDGE_MARGIN, Math.max(POSITION_RANGE_EDGE_MARGIN, fraction));
// ```
/** Returns [fraction] inside the range, clear of both ends by [POSITION_RANGE_EDGE_MARGIN]. */
private fun clampedProgressFraction(fraction: Float): Float =
    fraction.coerceIn(POSITION_RANGE_EDGE_MARGIN, 1f - POSITION_RANGE_EDGE_MARGIN)

// What:     `private fun deckIcon(...)` builds one 24dp glyph from a single path string.
// Why:      The check, play, pause, and skip glyphs need no extended icon artifact in production.
//
// In TS you'd write (pseudocode):
// ```ts
// function deckIcon(name: string, pathData: string): ImageVector { ... }
// ```
/** Builds one filled glyph from SVG path data on the shared 24 by 24 grid. */
private fun deckIcon(name: String, pathData: String): ImageVector = ImageVector.Builder(
    name = name,
    defaultWidth = ICON_SIZE,
    defaultHeight = ICON_SIZE,
    viewportWidth = ICON_VIEWPORT,
    viewportHeight = ICON_VIEWPORT,
).addPath(
    pathData = addPathNodes(pathData),
    fill = SolidColor(Color.Black),
).build()

// What:     `private val CHECK_ICON: ImageVector` is the check mark on the selected segment.
// Why:      Selection needs a second visual channel besides the container fill.
//
// In TS you'd write (pseudocode):
// ```ts
// const CHECK_ICON = deckIcon("Check", CHECK_PATH);
// ```
/** Check mark drawn on the selected mode segment. */
private val CHECK_ICON: ImageVector = deckIcon(name = "Deck.Check", pathData = CHECK_PATH)

// What:     `private val PLAY_ICON: ImageVector` is the play glyph.
// Why:      The center button shows play while playback is paused.
//
// In TS you'd write (pseudocode):
// ```ts
// const PLAY_ICON = deckIcon("PlayArrow", PLAY_PATH);
// ```
/** Play glyph shown on the center button while paused. */
private val PLAY_ICON: ImageVector = deckIcon(name = "Deck.PlayArrow", pathData = PLAY_PATH)

// What:     `private val PAUSE_ICON: ImageVector` is the pause glyph.
// Why:      The center button shows pause while playback is running.
//
// In TS you'd write (pseudocode):
// ```ts
// const PAUSE_ICON = deckIcon("Pause", PAUSE_PATH);
// ```
/** Pause glyph shown on the center button while playing. */
private val PAUSE_ICON: ImageVector = deckIcon(name = "Deck.Pause", pathData = PAUSE_PATH)

// What:     `private val SKIP_PREVIOUS_ICON: ImageVector` is the previous-track glyph.
// Why:      The previous button identifies the backward transport action.
//
// In TS you'd write (pseudocode):
// ```ts
// const SKIP_PREVIOUS_ICON = deckIcon("SkipPrevious", SKIP_PREVIOUS_PATH);
// ```
/** Previous-track glyph on the left transport button. */
private val SKIP_PREVIOUS_ICON: ImageVector =
    deckIcon(name = "Deck.SkipPrevious", pathData = SKIP_PREVIOUS_PATH)

// What:     `private val SKIP_NEXT_ICON: ImageVector` is the next-track glyph.
// Why:      The next button identifies the forward transport action.
//
// In TS you'd write (pseudocode):
// ```ts
// const SKIP_NEXT_ICON = deckIcon("SkipNext", SKIP_NEXT_PATH);
// ```
/** Next-track glyph on the right transport button. */
private val SKIP_NEXT_ICON: ImageVector = deckIcon(name = "Deck.SkipNext", pathData = SKIP_NEXT_PATH)

// What:     `internal fun deckContainerColorOf(roles)` picks the deck ground from the derived roles.
// Why:      The deck is a gray, and every gray carries the accent's hue unless the root is completely neutral
//           (D118), so both appearances read the derived `deck` role instead of a fixed literal.
//
// In TS you'd write (pseudocode):
// ```ts
// const deckContainerColorOf = (roles: RoleSet): Color => toColor(roles.deck);
// ```
/** Returns the deck background of the derived [roles]: a gray with the accent's hue, in both appearances (D118). */
internal fun deckContainerColorOf(roles: RoleSet): Color = roles.deck.toComposeColor()

/** Resolves the deck background from the derived roles of the appearance in use. */
@Composable
private fun deckContainerColor(): Color = deckContainerColorOf(LocalThemeRoles.current)

// What:     `@Composable private fun seekRow(...)` draws elapsed time, a slider, and total time.
// Why:      The slider reports a fraction that becomes an absolute position in seconds.
//
// In TS you'd write (pseudocode):
// ```ts
// function seekRow(props: { positionSec: number; durationSec: number; enabled: boolean; trackKey: string;
//   onSeek(sec: number): void }): UIElement;
// ```
/** Draws the seek row with the slider converting its fraction into seconds. */
@Composable
private fun seekRow(
    positionSec: Double,
    durationSec: Double,
    enabled: Boolean,
    onSeek: (Double) -> Unit,
    trackKey: String,
) {
    Row(
        modifier = Modifier.fillMaxWidth(),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(CONTROL_SPACING),
    ) {
        /** Roboto Flex gives every digit one width, so the clock does not shift while playing. */
        val timeStyle = MaterialTheme.typography.labelMedium
        /** Text measurer retained across redraws so the shortest clock's width does not allocate per frame. */
        val textMeasurer = rememberTextMeasurer()
        /** Density the shortest clock is measured at, read once per change. */
        val density = LocalDensity.current
        /** Width of the shortest clock, which the empty total place keeps while the length is unknown. */
        val shortestClockWidth: Dp = remember(textMeasurer, timeStyle, density) {
            with(density) { textMeasurer.measure(text = deckClockLabel(0.0), style = timeStyle).size.width.toDp() }
        }
        /** Total time text, empty while the length is not known. */
        val totalLabel: String = if (durationSec > 0.0) deckClockLabel(durationSec) else ""
        Text(
            text = deckClockLabel(positionSec),
            // The elapsed clock belongs to the seek row, which the deck moves whole when the band would cut it (E3).
            color = MaterialTheme.colorScheme.onSurfaceVariant,
            style = timeStyle,
        )
        // What:     `fraction` is the playhead as 0..1; `sliderState` mirrors it for the thumb; `sliderSource`,
        //           `sliderFocusRequester` and `sliderFocused` serve the ring and the repeated semantics.
        // Why:      the deck passes a position in seconds, while the Material slider moves in a fraction;
        //           clearing the slider's semantics removes its focus state and action, which the block repeats.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const fraction = progressFractionFor(positionSec, durationSec);
        // const sliderState = useSliderState({ value: fraction });
        // const sliderSource = useInteractionSource();
        // const sliderFocusRequester = useRef<HTMLElement>(null);
        // const sliderFocused = useFocusState(sliderSource);
        // ```
        /** Fraction of the track the playhead stands at. */
        val fraction: Float = progressFractionFor(positionSec, durationSec)
        /** Name of what the screen reader is on, shared with the feedback overlay's reader. */
        val readerFocusName: String? = rememberScreenReaderFocusName(changesWith = trackKey)
        /** Whether the screen reader rests on this slider. */
        val readerOnSlider: Boolean = readerFocusName == POSITION_SLIDER_TAG
        // What:     `seenDurationSec`, `spokenPositionSec`, `frozenRangeFraction`, `wasReaderOnSlider` and
        //           `earlierPositionSec` hold what the slider last told TalkBack and the position before this report.
        // Why:      while TalkBack rests on the slider and the song plays on, the time and range stay still; a
        //           seek, another song or a jump updates them once, and without focus the time follows the song.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const [seenDurationSec, setSeenDurationSec] = useState(durationSec);
        // const [spokenPositionSec, setSpokenPositionSec] = useState(positionSec);
        // const [frozenRangeFraction, setFrozenRangeFraction] = useState(clampedProgressFraction(fraction));
        // const [wasReaderOnSlider, setWasReaderOnSlider] = useState(false);
        // const [earlierPositionSec, setEarlierPositionSec] = useState(positionSec);
        // ```
        /** Song length of the last report. */
        var seenDurationSec: Double by remember { mutableDoubleStateOf(durationSec) }
        /** Time the slider last spoke, kept still while TalkBack rests on it and the song plays on. */
        var spokenPositionSec: Double by remember { mutableDoubleStateOf(positionSec) }
        /** Range current exposed while TalkBack rests on the slider, held clear of both ends. */
        var frozenRangeFraction: Float by remember { mutableFloatStateOf(clampedProgressFraction(fraction)) }
        /** Whether the last report had TalkBack on the slider. */
        var wasReaderOnSlider: Boolean by remember { mutableStateOf(false) }
        /** Position of the report before this one, to tell a jump from a playing song. */
        var earlierPositionSec: Double by remember { mutableDoubleStateOf(positionSec) }
        /** Whether a finger or key is moving the slider now. */
        var dragging: Boolean by remember { mutableStateOf(false) }
        /** Last place a finger or key asked for, spoken once when the move ends. */
        var draggedTargetSec: Double by remember { mutableDoubleStateOf(positionSec) }
        /**
         * Whether this report brings another song's length. The name of the next song comes before its time and length,
         * so a new name alone would make the slider say the old song's time once more.
         */
        val lengthChanged: Boolean = durationSec != seenDurationSec
        /** Whether this report shows the frozen spoken time. */
        val showingSpokenTime: Boolean = readerOnSlider && wasReaderOnSlider && !lengthChanged
        /** Time the slider says now. */
        val displayedPositionSec: Double = if (showingSpokenTime) spokenPositionSec else positionSec
        /** Progress fraction the slider exposes now. */
        val displayedFraction: Float = if (readerOnSlider && wasReaderOnSlider) {
            frozenRangeFraction
        } else {
            clampedProgressFraction(fraction)
        }
        /** Clamps and rounds a target position in seconds. */
        val positionSeconds: (Double) -> Double = { targetSeconds ->
            if (durationSec > 0.0) {
                millisecondsRounded(targetSeconds).coerceIn(0.0, durationSec)
            } else {
                0.0
            }
        }
        /** Seeks the song to [targetSeconds] and makes the slider say the new time once. */
        val requestSeek: (Double) -> Unit = { targetSeconds ->
            /** Clamped target position in seconds. */
            val targetSec: Double = positionSeconds(targetSeconds)
            spokenPositionSec = targetSec
            onSeek(targetSec)
        }
        SideEffect {
            /** Whether this report jumped by at least [POSITION_JUMP_SECONDS] while nobody moved the slider. */
            val jumped: Boolean = !dragging && abs(positionSec - earlierPositionSec) >= POSITION_JUMP_SECONDS
            if (readerOnSlider) {
                if (!wasReaderOnSlider || lengthChanged || jumped) {
                    spokenPositionSec = positionSec
                }
                if (!wasReaderOnSlider) {
                    frozenRangeFraction = clampedProgressFraction(fraction)
                }
                wasReaderOnSlider = true
            } else {
                spokenPositionSec = positionSec
                frozenRangeFraction = clampedProgressFraction(fraction)
                wasReaderOnSlider = false
                dragging = false
            }
            seenDurationSec = durationSec
            earlierPositionSec = positionSec
        }
        /** Slider state whose thumb is re-pinned to the playback fraction on every recomposition. */
        val sliderState = rememberSliderState()
        sliderState.value = fraction
        /** Source the slider and its thumb share, so the thumb can show the focus ring (D117). */
        val sliderSource = remember { MutableInteractionSource() }
        /** Requests keyboard focus for the slider from its screen-reader focus action. */
        val sliderFocusRequester: FocusRequester = remember { FocusRequester() }
        /** Whether the slider holds keyboard focus, read from its shared interaction source. */
        val sliderFocused: Boolean by sliderSource.collectIsFocusedAsState()
        // What:     `Slider(...)` with `clearAndSetSemantics` on its own modifier, repeating the range, progress,
        //           disabled and focus semantics that clearing removes.
        // Why:      Material 3 1.5.0's `progressSemantics` makes the slider merge descendants, while its thumb
        //           carries a semantics child; Compose's `SemanticsNode.emitFakeNodes` then puts content
        //           description on a separate fake child, so TalkBack stops at the value and then at the name.
        //           Clearing descendants leaves one node with the name, time and range, and the repeated focus
        //           action keeps keyboard focus through the slider's own `focusable`.
        Slider(
            enabled = enabled,
            state = sliderState,
            onValueChange = { value ->
                /** Target time of this slider move. */
                val targetSec: Double = positionSeconds(value.toDouble() * durationSec)
                if (readerOnSlider) {
                    dragging = true
                    draggedTargetSec = targetSec
                    onSeek(targetSec)
                } else {
                    requestSeek(targetSec)
                }
            },
            onValueChangeFinished = {
                if (dragging) {
                    dragging = false
                    spokenPositionSec = draggedTargetSec
                }
            },
            modifier = Modifier
                .weight(1f)
                .testTag(POSITION_SLIDER_TAG)
                .focusRequester(sliderFocusRequester)
                .clearAndSetSemantics {
                    contentDescription = "Track position"
                    stateDescription = seekStateDescription(displayedPositionSec, durationSec)
                    progressBarRangeInfo = ProgressBarRangeInfo(displayedFraction, 0f..1f, 0)
                    testTagsAsResourceId = true
                    setProgress { requested ->
                        /** Clamped value the accessibility service asked for. */
                        val asked: Float = requested.coerceIn(0f, 1f)
                        /** Change from the exposed range current. */
                        val difference: Float = asked - displayedFraction
                        /** Whether the request is one Compose progress-action step. */
                        val isScreenReaderStep: Boolean =
                            abs(abs(difference) - 1f / PROGRESS_ACTION_STEPS) <= SCROLL_STEP_TOLERANCE
                        /** Time to seek to, from the actual place for a step or the asked place for an
                         * absolute request. */
                        val targetSec: Double = if (isScreenReaderStep) {
                            positionSec + difference.toDouble() * durationSec
                        } else {
                            asked.toDouble() * durationSec
                        }
                        /** Clamped target time. */
                        val clampedTargetSec: Double = if (durationSec > 0.0) {
                            targetSec.coerceIn(0.0, durationSec)
                        } else {
                            0.0
                        }
                        if (clampedTargetSec != positionSec) {
                            requestSeek(clampedTargetSec)
                            true
                        } else {
                            false
                        }
                    }
                    if (enabled) {
                        // What: republishes whether the slider holds keyboard focus.
                        // Why: `clearAndSetSemantics` drops the focus state that `focusable` supplies.
                        focused = sliderFocused
                        // What: republishes the screen reader's RequestFocus action.
                        // Why: keyboard focus must still reach the slider when TalkBack asks for it.
                        requestFocus {
                            sliderFocusRequester.requestFocus()
                            true
                        }
                    } else {
                        // What: republishes the disabled state.
                        // Why: `clearAndSetSemantics` drops the disabled property of the Material slider.
                        disabled()
                    }
                },
            interactionSource = sliderSource,
            thumb = {
                SliderDefaults.Thumb(
                    interactionSource = sliderSource,
                    enabled = enabled,
                    modifier = Modifier.focusRingOf(sliderSource, CircleShape),
                )
            },
        )
        Text(
            text = totalLabel,
            // An empty place keeps the shortest clock's width while the length is unknown (CXD).
            modifier = Modifier.widthIn(min = shortestClockWidth),
            // The total clock belongs to the seek row, which the deck moves whole when the band would cut it (E3).
            color = MaterialTheme.colorScheme.onSurfaceVariant,
            style = timeStyle,
        )
    }
}

// What:     `@Composable private fun secondaryTransportButton(...)` draws one outlined skip button.
// Why:      Skip actions use the accepted outlined treatment, which carries less emphasis than play.
//
// In TS you'd write (pseudocode):
// ```ts
// function secondaryTransportButton(props: { icon: ImageVector; label: string;
//   onClick(): void }): UIElement;
// ```
/** Draws one outlined icon button for a skip action. */
@Composable
private fun secondaryTransportButton(
    imageVector: ImageVector,
    contentDescription: String,
    onClick: () -> Unit,
) {
    OutlinedIconButton(
        onClick = onClick,
        enabled = LocalDeckEnabled.current,
        modifier = Modifier.size(MIN_TARGET).focusRing(CircleShape),
    ) {
        Icon(imageVector = imageVector, contentDescription = contentDescription)
    }
}

// What:     `@Composable private fun transportControls(...)` draws previous, play or pause, and next.
// Why:      The filled center button carries the strongest emphasis of the three transport actions.
//
// In TS you'd write (pseudocode):
// ```ts
// function transportControls(props: { playing: boolean; onPrevious(): void;
//   onTogglePlay(): void; onNext(): void }): UIElement;
// ```
/**
 * Draws the three transport buttons centered in one row, always laid out left to right.
 *
 * @param playing true while playback runs, which selects the pause glyph
 * @param onPrevious invoked by previous-track button
 * @param onTogglePlay invoked by center play or pause button
 * @param onNext invoked by next-track button
 * @param modifier outer modifier of row, so callers choose its width
 */
@Composable
private fun transportControls(
    playing: Boolean,
    onPrevious: () -> Unit,
    onTogglePlay: () -> Unit,
    onNext: () -> Unit,
    modifier: Modifier,
) {
    CompositionLocalProvider(LocalLayoutDirection provides LayoutDirection.Ltr) {
        Row(
            modifier = modifier,
            horizontalArrangement = Arrangement.spacedBy(CONTROL_SPACING, Alignment.CenterHorizontally),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            secondaryTransportButton(
                imageVector = SKIP_PREVIOUS_ICON,
                contentDescription = "Previous track",
                onClick = onPrevious,
            )
            FilledIconButton(
                onClick = onTogglePlay,
                enabled = LocalDeckEnabled.current,
                modifier = Modifier.size(MIN_TARGET).focusRing(CircleShape),
            ) {
                Icon(
                    imageVector = if (playing) PAUSE_ICON else PLAY_ICON,
                    contentDescription = if (playing) "Pause" else "Play",
                )
            }
            secondaryTransportButton(
                imageVector = SKIP_NEXT_ICON,
                contentDescription = "Next track",
                onClick = onNext,
            )
        }
    }
}

// What:     `internal enum class ShuffleSegmentWidth` names the three widths the shuffle segment's label takes.
// Why:      D135 lets a stacked cell use its whole label width, D136 gives the segment of an own-row one row all the
//           width the other segments leave, and the shared transport line still keeps D1's reference cap.
//
// In TS you'd write (pseudocode):
// ```ts
// type ShuffleSegmentWidth = "hug-reference" | "fill-row" | "fill-cell";
// ```
/** How wide the shuffle segment's label is inside one mode segment. */
internal enum class ShuffleSegmentWidth {
    // What:     `HUG_REFERENCE` makes the label take the prefix plus the reference name, whatever the folder is called.
    // Why:      The shared transport line measures this width before it decides whether the mode control fits beside
    //           the transport buttons, so that width must not follow the folder name (D1, D18).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const hugReference = "hug-reference";
    // ```
    /** The segment keeps the reference name's width, as the shared transport line requires. */
    HUG_REFERENCE,

    // What:     `FILL_ROW` gives the label the width the row leaves after the other three segments.
    // Why:      D136 makes the shuffle segment take what Repeat, In order and Shuffle all leave, and chooses one row
    //           only when that leftover still holds the reference name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const fillRow = "fill-row";
    // ```
    /** The segment fills the row and must still hold the reference name. */
    FILL_ROW,

    // What:     `FILL_CELL` gives the label the whole width of its stacked cell.
    // Why:      D135 lets the folder name use the cell's whole label width in the 2×2 and one-per-row arrangements.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const fillCell = "fill-cell";
    // ```
    /** The segment fills its cell and asks for no more than the cell's own width. */
    FILL_CELL,

    // What:     `PREFIX_ONLY` asks for the width of `Shuffle ` alone, with no room for the folder name.
    // Why:      A stacked cell may cut the folder name to nothing but never the verb, so this is the narrowest the
    //           segment can be, which the 2×2 block is measured against before it is chosen.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const prefixOnly = "prefix-only";
    // ```
    /** The narrowest the segment can be, measured to decide the 2×2 block and never drawn. */
    PREFIX_ONLY,
}

/** Match the deck's 150 ms selection transition on desktop. Compose applies the system animator scale. */
internal const val MODE_SLIDE_MILLIS = 150

/** The same check slot determines both the space left for the name and how far its row slides. */
private object ModeLabelRow {
    /** Measure the icon and gap separately, just as Compose rounds them when drawing a check. */
    @Composable
    fun checkWidthPx(): Int = with(LocalDensity.current) {
        SegmentedButtonDefaults.IconSize.roundToPx() + SEGMENT_ICON_END_SPACING.roundToPx()
    }

    /** Keep the same measured row. Move its contents by half the check slot and fade the check in step. */
    @Composable
    operator fun invoke(
        selected: Boolean,
        modifier: Modifier = Modifier,
        label: @Composable RowScope.() -> Unit,
    ) {
        /** Read progress during placement and drawing so a frame never remeasures the folder name. */
        val progress by animateFloatAsState(
            targetValue = if (selected) 1f else 0f,
            animationSpec = tween(durationMillis = MODE_SLIDE_MILLIS),
            label = "Playback mode check",
        )
        /** Half the reserved slot centers an unselected label without changing the hit target. */
        val shift = checkWidthPx() / 2f
        Row(
            modifier = modifier.offset { IntOffset(((progress - 1f) * shift).roundToInt(), 0) },
            horizontalArrangement = Arrangement.Center,
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Icon(
                imageVector = CHECK_ICON,
                contentDescription = null,
                modifier = Modifier.padding(end = SEGMENT_ICON_END_SPACING)
                    .size(SegmentedButtonDefaults.IconSize)
                    .graphicsLayer { alpha = progress },
            )
            label()
        }
    }
}

// What:     `@Composable private fun shuffleModeLabel(...)` draws `Shuffle ` and the folder name in a segment.
// Why:      The folder name may use whatever width the segment's label holds, and a wider name keeps its head and tail
//           with a middle ellipsis, so the verb and the ends of the name stay readable (D1, D135, D136).
//
// In TS you'd write (pseudocode):
// ```ts
// function shuffleModeLabel(props: { folderName: string; widthPlan: ShuffleSegmentWidth }): UIElement;
// ```
/**
 * Draws the shuffle-folder label, cutting the folder name in the middle when it is wider than the label.
 *
 * The name takes whichever is narrower, its own width or the room the label leaves after the prefix, so a name that
 * fits is shown whole, and the label's width never follows the mode in effect, because every segment reserves the
 * check mark's room.
 */
@Composable
private fun shuffleModeLabel(
    selected: Boolean,
    folderName: String,
    widthPlan: ShuffleSegmentWidth,
) {
    /** Label text style shared by the prefix and the folder name. */
    val textStyle = MaterialTheme.typography.labelLarge
    /** Text measurer retained across redraws so measurement does not allocate per frame. */
    val textMeasurer = rememberTextMeasurer()
    /** Pixel width of the reference name, which an own-row one row must still hold for the folder name. */
    val referenceWidthPixels: Int = remember(textMeasurer, textStyle) {
        textMeasurer.measure(text = SHUFFLE_WIDTH_REFERENCE, style = textStyle).size.width
    }
    /** Pixel width of the full folder name before any cut. */
    val naturalFolderWidthPixels: Int = remember(folderName, textMeasurer, textStyle) {
        textMeasurer.measure(text = folderName, style = textStyle).size.width
    }
    /** The fixed verb defines both the room left for the name and the line height of every label. */
    val prefix = remember(textMeasurer, textStyle) {
        textMeasurer.measure(text = SHUFFLE_PREFIX, style = textStyle).size
    }
    if (widthPlan == ShuffleSegmentWidth.HUG_REFERENCE || widthPlan == ShuffleSegmentWidth.PREFIX_ONLY) {
        /** Room kept for the folder name: the reference name's width, or none for the narrowest the label can be. */
        val namePixels: Int = if (widthPlan == ShuffleSegmentWidth.PREFIX_ONLY) 0 else referenceWidthPixels
        /** Width of the whole label slot, the same for every folder name. */
        val slotWidthPixels: Int = shuffleLabelSlotWidthPx(
            prefixPx = prefix.width,
            referencePx = namePixels,
        )
        shuffleLabelRow(
            selected = selected,
            folderName = folderName,
            lineHeightPx = prefix.height,
            folderWidthPx = shuffleFolderTextWidthPx(
                naturalPx = naturalFolderWidthPixels,
                roomPx = namePixels,
            ),
            labelWidthPixels = slotWidthPixels,
            textStyle = textStyle,
        )
        return
    }
    BoxWithConstraints(modifier = Modifier.fillMaxWidth()) {
        /** Pixel width the segment gives its label, which is the whole cell or the row's leftover. */
        val labelRoomPixels = (constraints.maxWidth - ModeLabelRow.checkWidthPx()).coerceAtLeast(0)
        /** Pixel width left for the folder name after the prefix. */
        val folderRoomPixels: Int = shuffleFolderRoomPx(
            labelRoomPx = labelRoomPixels,
            prefixPx = prefix.width,
        )
        shuffleLabelRow(
            selected = selected,
            folderName = folderName,
            lineHeightPx = prefix.height,
            folderWidthPx = shuffleFolderTextWidthPx(
                naturalPx = naturalFolderWidthPixels,
                roomPx = folderRoomPixels,
            ),
            labelWidthPixels = labelRoomPixels,
            textStyle = textStyle,
        )
    }
}

// What:     `@Composable private fun shuffleLabelRow(...)` draws the prefix and the folder name at one width.
// Why:      The shared transport line, an own-row one row and a stacked cell differ only in the width they give the
//           label, so one row draws all three.
//
// In TS you'd write (pseudocode):
// ```ts
// function shuffleLabelRow(props: { folderName: string; folderWidthPx: number; labelWidthPixels: number;
//   textStyle: TextStyle }): UIElement;
// ```
/** Draws the fixed prefix and the folder name, cut in the middle at the given folder width. */
@Composable
private fun shuffleLabelRow(
    selected: Boolean,
    folderName: String,
    lineHeightPx: Int,
    folderWidthPx: Int,
    labelWidthPixels: Int,
    textStyle: TextStyle,
) {
    /** Density used to convert the pixel widths back to Dp for the layout modifiers. */
    val density = LocalDensity.current
    /** Center the check beside the prefix even when the folder name is short. */
    val rowWidth = labelWidthPixels + ModeLabelRow.checkWidthPx()
    ModeLabelRow(
        selected = selected,
        // Baseline alignment can extend a fallback font's line box. Center it in the same space
        // as the verb and check, keeping the deck still when browsing between writing systems.
        modifier = Modifier
            .width(with(density) { rowWidth.toDp() })
            .height(maxOf(with(density) { lineHeightPx.toDp() }, SegmentedButtonDefaults.IconSize))
            .wrapContentHeight(unbounded = true)
            .clearAndSetSemantics {},
    ) {
        Text(
            text = SHUFFLE_PREFIX,
            // Align the two text runs to each other even when the folder uses a fallback font.
            modifier = Modifier.alignByBaseline(),
            // The shuffle prefix belongs to the mode control, which the deck moves whole when cut (E3).
            maxLines = 1,
            overflow = TextOverflow.Clip,
            style = textStyle,
        )
        Text(
            text = folderName,
            // The shuffled folder's name belongs to the mode control, which the deck moves whole too (E3).
            modifier = Modifier.alignByBaseline().width(with(density) { folderWidthPx.toDp() }),
            maxLines = 1,
            overflow = TextOverflow.MiddleEllipsis,
            style = textStyle,
        )
    }
}

// What:     `@Composable private fun variableWidthModeSegment(...)` draws one connected segment.
// Why:      Each segment sizes to its own label, so unequal labels can share one row, and every segment reserves the
//           check mark's room so a label never narrows when the mode changes.
//
// In TS you'd write (pseudocode):
// ```ts
// function variableWidthModeSegment(props: { mode: PlaybackMode; selected: PlaybackMode;
//   shuffleFolderLabel: string; shape: Shape; shuffleWidth: ShuffleSegmentWidth;
//   onSelect(m: PlaybackMode): void }): UIElement;
// ```
/**
 * Draws one radio-style mode segment with a 48dp minimum target.
 *
 * @param shuffleWidth how the shuffle-folder segment sizes its label, which the other modes ignore
 */
@Composable
private fun variableWidthModeSegment(
    mode: PlaybackMode,
    selectedMode: PlaybackMode,
    shuffleFolderLabel: String,
    shape: Shape,
    modifier: Modifier,
    contentPadding: PaddingValues,
    shuffleWidth: ShuffleSegmentWidth,
    onSelectMode: (PlaybackMode) -> Unit,
) {
    /** True when this segment is the playback mode in effect. */
    val isSelected: Boolean = mode == selectedMode
    /** Zero-based place of this segment in the play-order reading order. */
    val place: Int = playOrderPlaceOf(mode)
    /** Selected segments take the secondary container fill, others stay transparent. */
    val containerColor: Color = if (isSelected) {
        MaterialTheme.colorScheme.secondaryContainer
    } else {
        Color.Transparent
    }
    /** Text color paired with the container fill. */
    val contentColor: Color = if (isSelected) {
        MaterialTheme.colorScheme.onSecondaryContainer
    } else {
        MaterialTheme.colorScheme.onSurface
    }
    OutlinedButton(
        onClick = { onSelectMode(mode) },
        enabled = LocalDeckEnabled.current,
        shape = shape,
        modifier = modifier
            .defaultMinSize(minWidth = MIN_TARGET, minHeight = MIN_TARGET)
            .focusRing(shape)
            .semantics {
                contentDescription = modeAccessibleLabelFor(mode, shuffleFolderLabel)
                role = Role.RadioButton
                selected = isSelected
                traversalIndex = place.toFloat()
                collectionItemInfo = CollectionItemInfo(
                    rowIndex = place,
                    rowSpan = 1,
                    columnIndex = 0,
                    columnSpan = 1,
                )
            },
        colors = ButtonDefaults.buttonColors(
            containerColor = containerColor,
            contentColor = contentColor,
            // Switched off, only the chosen segment keeps a fill, so it still stands out beside its check mark.
            disabledContainerColor = if (isSelected) {
                MaterialTheme.colorScheme.onSurface.copy(alpha = DISABLED_FILL_ALPHA)
            } else {
                Color.Transparent
            },
        ),
        border = BorderStroke(
            width = SegmentedButtonDefaults.BorderWidth,
            color = MaterialTheme.colorScheme.outline,
        ),
        contentPadding = contentPadding,
    ) {
        if (mode == PlaybackMode.SHUFFLE_PAGE) {
            shuffleModeLabel(
                selected = isSelected,
                folderName = shuffleFolderLabel,
                widthPlan = shuffleWidth,
            )
        } else {
            ModeLabelRow(selected = isSelected) {
                Text(
                    text = modeLabelFor(mode, shuffleFolderLabel),
                    modifier = Modifier.clearAndSetSemantics {},
                    maxLines = 1,
                    overflow = TextOverflow.Clip,
                )
            }
        }
    }
}

// What:     `@Composable private fun oneRowModeControl(...)` lays four segments in one row.
// Why:      Intrinsic widths keep one row as the first fitting arrangement, and an own row gives the shuffle segment
//           all the width the other three leave (D136).
//
// In TS you'd write (pseudocode):
// ```ts
// function oneRowModeControl(props: ModeControlProps & { fillRow: boolean }): UIElement;
// ```
/**
 * Draws the four mode segments as one connected horizontal group.
 *
 * @param fillRow true when the row spans the deck's content width, which D136 gives the shuffle segment; false when
 *   the row hugs its labels beside the transport buttons, where the shuffle segment keeps the reference name's width
 */
@Composable
private fun oneRowModeControl(
    selectedMode: PlaybackMode,
    shuffleFolderLabel: String,
    contentPadding: PaddingValues,
    fillRow: Boolean,
    onSelectMode: (PlaybackMode) -> Unit,
) {
    /** Modifier of the connected row, which spans the deck when the control has its own row. */
    val rowModifier: Modifier =
        if (fillRow) Modifier.fillMaxWidth().playOrderCollectionGroup() else Modifier.playOrderCollectionGroup()
    Row(
        modifier = rowModifier,
        horizontalArrangement = Arrangement.spacedBy(SEGMENT_OVERLAP),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        MODE_SEGMENT_ORDER.forEachIndexed { index, mode ->
            /** True for the segment whose label names the folder, which is the one an own row widens. */
            val isShuffleSegment: Boolean = mode == PlaybackMode.SHUFFLE_PAGE
            /** True when this segment takes the row's leftover width. */
            val takesLeftoverWidth: Boolean = fillRow && isShuffleSegment
            variableWidthModeSegment(
                mode = mode,
                selectedMode = selectedMode,
                shuffleFolderLabel = shuffleFolderLabel,
                shape = SegmentedButtonDefaults.itemShape(index = index, count = MODE_SEGMENT_ORDER.size),
                modifier = if (takesLeftoverWidth) Modifier.weight(1f) else Modifier,
                contentPadding = contentPadding,
                shuffleWidth = when {
                    !isShuffleSegment -> ShuffleSegmentWidth.FILL_CELL
                    fillRow -> ShuffleSegmentWidth.FILL_ROW
                    else -> ShuffleSegmentWidth.HUG_REFERENCE
                },
                onSelectMode = onSelectMode,
            )
        }
    }
}

// What:     `@Composable private fun twoRowModeControl(...)` lays four segments in a 2 by 2 block.
// Why:      Enlarged labels fit two per row before the control falls back to four rows.
//
// In TS you'd write (pseudocode):
// ```ts
// function twoRowModeControl(props: ModeControlProps): UIElement;
// ```
/**
 * Draws the four mode segments as a connected two-by-two block.
 *
 * Each row is a plain row of two equal-weight segments, and [modeControl] chooses this block only when every
 * segment fits half the width. A wrapping flow would instead push the wide shuffle segment onto a row of its own
 * and leave a ragged block.
 */
@Composable
private fun twoRowModeControl(
    selectedMode: PlaybackMode,
    shuffleFolderLabel: String,
    contentPadding: PaddingValues,
    onSelectMode: (PlaybackMode) -> Unit,
) {
    Column(
        modifier = Modifier
            .fillMaxWidth()
            .playOrderCollectionGroup(),
        verticalArrangement = Arrangement.spacedBy(SEGMENT_OVERLAP),
    ) {
        for (rowStart in MODE_SEGMENT_ORDER.indices step 2) {
            Row(
                modifier = Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.spacedBy(SEGMENT_OVERLAP),
            ) {
                for (index in rowStart..rowStart + 1) {
                    /** Outside corner shape for this grid position, with internal corners square. */
                    val shape: Shape = when (index) {
                        0 -> RoundedCornerShape(topStart = SEGMENT_OUTER_RADIUS)
                        1 -> RoundedCornerShape(topEnd = SEGMENT_OUTER_RADIUS)
                        2 -> RoundedCornerShape(bottomStart = SEGMENT_OUTER_RADIUS)
                        else -> RoundedCornerShape(bottomEnd = SEGMENT_OUTER_RADIUS)
                    }
                    variableWidthModeSegment(
                        mode = MODE_SEGMENT_ORDER[index],
                        selectedMode = selectedMode,
                        shuffleFolderLabel = shuffleFolderLabel,
                        shape = shape,
                        modifier = Modifier.weight(1f),
                        contentPadding = contentPadding,
                        shuffleWidth = ShuffleSegmentWidth.FILL_CELL,
                        onSelectMode = onSelectMode,
                    )
                }
            }
        }
    }
}

// What:     `@Composable private fun fourRowModeControl(...)` stacks four segments vertically.
// Why:      This final fallback keeps full labels when even two segments cannot share a row.
//
// In TS you'd write (pseudocode):
// ```ts
// function fourRowModeControl(props: ModeControlProps): UIElement;
// ```
/** Draws the four mode segments as one connected vertical stack. */
@Composable
private fun fourRowModeControl(
    selectedMode: PlaybackMode,
    shuffleFolderLabel: String,
    contentPadding: PaddingValues,
    onSelectMode: (PlaybackMode) -> Unit,
) {
    Column(
        modifier = Modifier
            .fillMaxWidth()
            .playOrderCollectionGroup(),
        verticalArrangement = Arrangement.spacedBy(SEGMENT_OVERLAP),
    ) {
        MODE_SEGMENT_ORDER.forEachIndexed { index, mode ->
            /** Only the top and bottom stack positions round their outside corners. */
            val shape: Shape = when (index) {
                0 -> RoundedCornerShape(topStart = SEGMENT_OUTER_RADIUS, topEnd = SEGMENT_OUTER_RADIUS)
                MODE_SEGMENT_ORDER.lastIndex -> RoundedCornerShape(
                    bottomStart = SEGMENT_OUTER_RADIUS,
                    bottomEnd = SEGMENT_OUTER_RADIUS,
                )
                else -> RectangleShape
            }
            variableWidthModeSegment(
                mode = mode,
                selectedMode = selectedMode,
                shuffleFolderLabel = shuffleFolderLabel,
                shape = shape,
                modifier = Modifier.fillMaxWidth(),
                contentPadding = contentPadding,
                shuffleWidth = ShuffleSegmentWidth.FILL_CELL,
                onSelectMode = onSelectMode,
            )
        }
    }
}

// What:     `private enum class ModeControlProbe` names the two hidden measurements of the mode control.
// Why:      A `SubcomposeLayout` tells what it composes apart by a key, and these must differ from the keys of
//           the arrangement it draws, which are the `ModeControlLayout` values.
//
// In TS you'd write (pseudocode):
// ```ts
// type ModeControlProbe = "one-row-probe" | "cells-probe";
// ```
/** Subcomposition slots of the mode control's hidden measurements. */
private enum class ModeControlProbe {
    // What:     `ONE_ROW` is the hidden one-row control at its natural width.
    // Why:      Its width says whether one row holds every full label.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const oneRowProbe = "one-row-probe";
    // ```
    /** The one-row control at its natural width. */
    ONE_ROW,

    // What:     `CELLS` is the four segments, each on its own at its narrowest.
    // Why:      The widest of them says whether two of them share a row.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const cellsProbe = "cells-probe";
    // ```
    /** The four segments, each at the narrowest it can be in a stacked cell. */
    CELLS,
}

// What:     `@Composable private fun modeControl(...)` measures the arrangements and draws the one that fits.
// Why:      The control uses the fewest rows that fit. A `SubcomposeLayout` composes and measures hidden copies
//           while it is being measured itself, so the rows are chosen before anything is drawn; choosing from what a
//           drawn row reported would show that row for a frame before the control moved to more rows.
//
// In TS you'd write (pseudocode):
// ```ts
// function modeControl(props: ModeControlProps & { modifier: Modifier }): UIElement {
//   const oneRow = measureHidden(oneRowModeControl);
//   const widestCell = Math.max(...segments.map(measureHidden));
//   return draw(modeControlLayoutFor(width, oneRow > width, 2 * widestCell + overlap > width));
// }
// ```
/** Chooses the mode-control arrangement from the available width and what each arrangement measures. */
@Composable
private fun modeControl(
    selectedMode: PlaybackMode,
    shuffleFolderLabel: String,
    onSelectMode: (PlaybackMode) -> Unit,
    modifier: Modifier,
) {
    /** Standard padding that keeps each segment at its minimum horizontal content width. */
    val contentPadding: PaddingValues = SegmentedButtonDefaults.ContentPadding
    SubcomposeLayout(modifier = modifier) { constraints ->
        /** Width the control is given, which its arrangement fills. */
        val widthPx: Int = constraints.maxWidth
        /** True when the four full labels are wider than one row. */
        val oneRowOverflows: Boolean = subcompose(ModeControlProbe.ONE_ROW) {
            oneRowModeControl(
                selectedMode = selectedMode,
                shuffleFolderLabel = shuffleFolderLabel,
                contentPadding = contentPadding,
                fillRow = false,
                onSelectMode = onSelectMode,
            )
        }.first().measure(Constraints()).width > widthPx
        /** Narrowest width of the widest segment. */
        val widestCellPx: Int = subcompose(ModeControlProbe.CELLS) {
            for (mode in MODE_SEGMENT_ORDER) {
                variableWidthModeSegment(
                    mode = mode,
                    selectedMode = selectedMode,
                    shuffleFolderLabel = shuffleFolderLabel,
                    shape = RectangleShape,
                    modifier = Modifier,
                    contentPadding = contentPadding,
                    shuffleWidth = ShuffleSegmentWidth.PREFIX_ONLY,
                    onSelectMode = onSelectMode,
                )
            }
        }.maxOf { cell -> cell.measure(Constraints()).width }
        /** Arrangement chosen for this width. */
        val arrangement: ModeControlLayout = modeControlLayoutFor(
            widthDp = widthPx.toDp(),
            oneRowOverflowed = oneRowOverflows,
            twoRowOverflowed = 2 * widestCellPx + SEGMENT_OVERLAP.roundToPx() > widthPx,
        )
        /** The chosen arrangement, the only thing placed. */
        val placed = subcompose(arrangement) {
            when (arrangement) {
                ModeControlLayout.ONE_ROW -> oneRowModeControl(
                    selectedMode = selectedMode,
                    shuffleFolderLabel = shuffleFolderLabel,
                    contentPadding = contentPadding,
                    fillRow = true,
                    onSelectMode = onSelectMode,
                )
                ModeControlLayout.TWO_ROW -> twoRowModeControl(
                    selectedMode = selectedMode,
                    shuffleFolderLabel = shuffleFolderLabel,
                    contentPadding = contentPadding,
                    onSelectMode = onSelectMode,
                )
                ModeControlLayout.FOUR_ROW -> fourRowModeControl(
                    selectedMode = selectedMode,
                    shuffleFolderLabel = shuffleFolderLabel,
                    contentPadding = contentPadding,
                    onSelectMode = onSelectMode,
                )
            }
        }.first().measure(Constraints(maxWidth = widthPx))
        layout(width = widthPx, height = placed.height) {
            placed.place((widthPx - placed.width) / 2, 0)
        }
    }
}

// What:     `private enum class DeckControlsSlot` names the subcomposition slots of the transport and mode group.
// Why:      Named slots let the group measure its probes and compose only the arrangement it chose.
//
// In TS you'd write (pseudocode):
// ```ts
// type DeckControlsSlot = "transportProbe" | "modeProbe" | "oneLine" | "stacked";
// ```
/** Subcomposition slots used by the transport and mode group. */
private enum class DeckControlsSlot {
    // What:     `TRANSPORT_PROBE` is the hidden measurement of the transport buttons.
    // Why:      Its natural width is needed before the arrangement is chosen, and it is never placed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const transportProbe = "transportProbe";
    // ```
    /** Hidden measurement of the transport buttons at their natural width. */
    TRANSPORT_PROBE,

    // What:     `MODE_PROBE` is the hidden measurement of the one-row mode control.
    // Why:      Its natural width decides whether both groups fit side by side, and it is never placed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const modeProbe = "modeProbe";
    // ```
    /** Hidden measurement of the one-row mode control at its natural width. */
    MODE_PROBE,

    // What:     `ONE_LINE` is the single row that holds the transport buttons, the gap, and the mode control.
    // Why:      It is drawn only when the measured groups fit side by side at the current width and font scale.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const oneLine = "oneLine";
    // ```
    /** Transport buttons and the mode control side by side in one centered row. */
    ONE_LINE,

    // What:     `STACKED` is the column that holds the transport buttons and then the mode control.
    // Why:      It is the arrangement the deck has always drawn, and it is the fallback when the row does not fit.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const stacked = "stacked";
    // ```
    /** Transport buttons and the mode control in one column, each on its own line. */
    STACKED,
}

// What:     `@Composable private fun deckControlsGroup(...)` draws transport and mode in one row or in a column.
// Why:      Only a measurement made before composition knows whether both groups fit side by side at this width
//           and font scale, so the group measures natural widths first and then composes the chosen arrangement.
//
// In TS you'd write (pseudocode):
// ```ts
// function deckControlsGroup(props: DeckControlsProps): UIElement {
//   const transportWidth = measureNatural(transportControls);
//   const modeWidth = measureNatural(oneRowModeControl);
//   return deckControlsFitOneLine(availableWidth(), transportWidth, modeWidth, GAP)
//     ? oneLine(props) : stacked(props);
// }
// ```
/** Draws transport and mode side by side when both fit the width, and in a column otherwise. */
@Composable
private fun deckControlsGroup(
    playing: Boolean,
    selectedMode: PlaybackMode,
    shuffleFolderLabel: String,
    actions: TransportDeckActions,
) {
    /** Standard padding that keeps each segment at its minimum horizontal content width. */
    val contentPadding: PaddingValues = SegmentedButtonDefaults.ContentPadding
    SubcomposeLayout(modifier = Modifier.fillMaxWidth()) { constraints ->
        /** Natural width of the transport buttons in pixels, measured without a width cap. */
        val transportWidthPx: Int = subcompose(DeckControlsSlot.TRANSPORT_PROBE) {
            transportControls(
                playing = playing,
                onPrevious = actions.onPrevious,
                onTogglePlay = actions.onTogglePlay,
                onNext = actions.onNext,
                modifier = Modifier,
            )
        }.first().measure(Constraints()).width
        /** Natural width of the one-row mode control in pixels, measured without a width cap. */
        val modeWidthPx: Int = subcompose(DeckControlsSlot.MODE_PROBE) {
            oneRowModeControl(
                selectedMode = selectedMode,
                shuffleFolderLabel = shuffleFolderLabel,
                contentPadding = contentPadding,
                fillRow = false,
                onSelectMode = actions.onSelectMode,
            )
        }.first().measure(Constraints()).width
        /** Gap between the two groups converted to pixels for the width check. */
        val gapPx: Int = ONE_LINE_CONTROL_GAP.roundToPx()
        /** True when both groups fit side by side, which their natural widths settle before anything is drawn. */
        val oneLine: Boolean = deckControlsFitOneLine(
            availableWidthPx = constraints.maxWidth,
            transportWidthPx = transportWidthPx,
            modeWidthPx = modeWidthPx,
            gapPx = gapPx,
        )
        /** Arrangement drawn for this pass, measured to the available width. */
        val placed = subcompose(
            if (oneLine) DeckControlsSlot.ONE_LINE else DeckControlsSlot.STACKED,
        ) {
            if (oneLine) {
                Row(
                    modifier = Modifier.fillMaxWidth(),
                    horizontalArrangement = Arrangement.spacedBy(
                        ONE_LINE_CONTROL_GAP,
                        Alignment.CenterHorizontally,
                    ),
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    transportControls(
                        playing = playing,
                        onPrevious = actions.onPrevious,
                        onTogglePlay = actions.onTogglePlay,
                        onNext = actions.onNext,
                        modifier = Modifier,
                    )
                    oneRowModeControl(
                        selectedMode = selectedMode,
                        shuffleFolderLabel = shuffleFolderLabel,
                        contentPadding = contentPadding,
                        fillRow = false,
                        onSelectMode = actions.onSelectMode,
                    )
                }
            } else {
                Column(
                    modifier = Modifier.fillMaxWidth(),
                    horizontalAlignment = Alignment.CenterHorizontally,
                    verticalArrangement = Arrangement.spacedBy(STACKED_CONTROL_SPACING),
                ) {
                    transportControls(
                        playing = playing,
                        onPrevious = actions.onPrevious,
                        onTogglePlay = actions.onTogglePlay,
                        onNext = actions.onNext,
                        modifier = Modifier.fillMaxWidth(),
                    )
                    modeControl(
                        selectedMode = selectedMode,
                        shuffleFolderLabel = shuffleFolderLabel,
                        onSelectMode = actions.onSelectMode,
                        modifier = Modifier.fillMaxWidth(),
                    )
                }
            }
        }.first().measure(Constraints(maxWidth = constraints.maxWidth))
        layout(width = placed.width, height = placed.height) {
            placed.place(0, 0)
        }
    }
}

// What:     `private fun deckLineUnderTitle(...)` draws the line under the track title: a `Text`, or with no
//           sound output a `Row`, which lays its children side by side.
// Why:      D150: a missing output is said after the track's place, in the same text size, on the same one line,
//           so nothing else in the deck moves when the output goes or comes back.
//
// In TS you'd write (pseudocode):
// ```ts
// const DeckLine = ({ line, outputMissing }) => outputMissing
//   ? <div style={{ display: "flex" }}><span>{line}</span><VolumeOff /><span>No sound output</span></div>
//   : <span>{line}</span>;
// ```
/** Draws [line] under the title, followed by the missing sound output while [outputMissing]. */
@Composable
private fun deckLineUnderTitle(line: String, outputMissing: Boolean, inset: Dp) {
    /** The muted ink and small size both forms of the line are written in. */
    val color: Color = MaterialTheme.colorScheme.onSurfaceVariant
    /** The deck's small text style, so the line adds no text size. */
    val style: TextStyle = MaterialTheme.typography.bodySmall
    if (!outputMissing) {
        Text(text = line, modifier = Modifier.padding(horizontal = inset), color = color, style = style)
        return
    }
    /** Edge of the icon, the height of the text's letters, so the row is no taller than the line. */
    val iconEdge: Dp = with(LocalDensity.current) { style.fontSize.toDp() }
    Row(
        modifier = Modifier.padding(horizontal = inset),
        horizontalArrangement = Arrangement.spacedBy(DECK_LINE_GAP),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        // The place gives way, never the words about the output.
        Text(
            text = line,
            modifier = Modifier.weight(weight = 1f, fill = false),
            color = color,
            style = style,
            maxLines = 1,
            overflow = TextOverflow.Ellipsis,
        )
        Icon(imageVector = VOLUME_OFF_ICON, contentDescription = null, modifier = Modifier.size(iconEdge), tint = color)
        Text(text = NO_SOUND_OUTPUT_TEXT, color = color, style = style, maxLines = 1)
    }
}

/** Gap between the parts of the line under the title. */
private val DECK_LINE_GAP = 4.dp

// What:     `private val LocalDeckEnabled` is a value the deck hands down to every control under it, like a React
//           context; `compositionLocalOf { true }` makes one whose default is true.
// Why:      The buttons sit several layout functions deep, and each only has to know whether it is switched on.
//
// In TS you'd write (pseudocode):
// ```ts
// const DeckEnabled = createContext(true);
// ```
/** Opacity of the chosen segment's fill while the controls are switched off, Material's disabled container. */
private const val DISABLED_FILL_ALPHA: Float = 0.12f

/** Whether the deck's controls are switched on. */
private val LocalDeckEnabled: ProvidableCompositionLocal<Boolean> = compositionLocalOf { true }

// What:     `fun transportDeck(...)` draws the playback deck from a state snapshot and callbacks.
// Why:      The caller owns playback, so the deck stays stateless and previewable.
//
// In TS you'd write (pseudocode):
// ```ts
// function transportDeck(model: TransportDeckModel, actions: TransportDeckActions,
//   modifier?: Modifier): UIElement;
// ```
/**
 * Draws the playback deck: heading, seek row, transport buttons, and playback mode control.
 *
 * The deck takes its content height and never caps it, so the caller sets any height limit
 * through `modifier`.
 *
 * @param model playback snapshot to display
 * @param actions callbacks invoked on user actions
 * @param modifier outer modifier applied before background and padding
 */
@Composable
fun transportDeck(
    model: TransportDeckModel,
    actions: TransportDeckActions,
    modifier: Modifier = Modifier,
) {
    /** Deck background resolved from the derived roles of the current appearance. */
    val containerColor: Color = deckContainerColor()
    /** Hinge band of tabletop posture in window pixels, or null when the window is not half-opened (E3). */
    val tabletopBand: TabletopBand? = LocalTabletopBand.current
    // What:     `val hopBounds` holds where the deck's three groups laid their text out (E3).
    // Why:      The deck does not scroll, so it cannot move one text alone without drawing it over another; instead it
    //           opens a strip before the first group the band would cut, and that group and the later ones move.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const hopBounds = useMemo(() => new TabletopChildHop(), []);
    // const hop = hopBounds.hop(band);
    // ```
    /** Where the deck's groups laid out, and the strip the deck opens at the hinge band. */
    val hopBounds = remember { TabletopChildHop() }
    /** The strip the deck opens, from the bounds its three groups reported, recomputed only when they change it. */
    val hop: TabletopRowHop by remember(hopBounds, tabletopBand) { derivedStateOf { hopBounds.hop(tabletopBand) } }
    /** Both controls and names clear the crease. The outer gutter also serves short tap targets. */
    val inset = maxOf(paneStartInset(DECK_HORIZONTAL_PADDING), paneEndInset(DECK_HORIZONTAL_PADDING))
    Column(
        modifier = modifier
            .testTag(TRANSPORT_DECK_TAG)
            .background(color = containerColor)
            .windowInsetsPadding(WindowInsets.systemGestures.only(WindowInsetsSides.Horizontal))
            .windowInsetsPadding(WindowInsets.navigationBars)
            .verticalScroll(rememberScrollState())
            .padding(vertical = DECK_VERTICAL_PADDING),
        horizontalAlignment = Alignment.CenterHorizontally,
        verticalArrangement = Arrangement.spacedBy(DECK_GROUP_SPACING),
    ) {
        // What:     The deck's three groups are children 0, 1 and 2, and the strip opens before one (E3).
        // Why:      A group is the smallest thing the deck can move without drawing one of its texts over another.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const at = hop.insertBefore;
        // <>{at === 0 ? <Spacer height={hop.heightPx} /> : null}<DeckHeading .../>
        //   {at === 1 ? <Spacer height={hop.heightPx} /> : null}<SeekRow .../>
        //   {at === 2 ? <Spacer height={hop.heightPx} /> : null}<DeckControls .../></>
        // ```
        Box(
            modifier = Modifier
                .tabletopRowOffset(child = DECK_HEADING_GROUP, hop = hop)
                .tabletopChildBounds(child = DECK_HEADING_GROUP, hop = hopBounds, drawnUnder = hop),
        ) {
            Column(horizontalAlignment = Alignment.CenterHorizontally) {
                pairedHeading(
                    folder = model.folderLabel,
                    title = model.title,
                    inset = inset,
                    minimum = MIN_TARGET,
                    onRevealFolder = actions.onRevealFolder.takeIf { model.enabled },
                    onRevealPlaying = actions.onRevealPlaying.takeIf { model.enabled },
                )
                deckLineUnderTitle(
                    line = model.subtitle,
                    outputMissing = model.outputMissing,
                    inset = inset,
                )
            }
        }
        Box(
            modifier = Modifier
                .tabletopRowOffset(child = DECK_SEEK_GROUP, hop = hop)
                .tabletopChildBounds(child = DECK_SEEK_GROUP, hop = hopBounds, drawnUnder = hop)
                .padding(horizontal = inset),
        ) {
            CompositionLocalProvider(LocalLayoutDirection provides LayoutDirection.Ltr) {
                seekRow(
                    positionSec = model.positionSec,
                    durationSec = model.durationSec,
                    enabled = model.enabled,
                    onSeek = actions.onSeek,
                    // The title, folder, subtitle and length together tell another song from this one playing on.
                    trackKey = listOf(model.title, model.folderLabel, model.subtitle, model.durationSec)
                        .joinToString("\n"),
                )
            }
        }
        Box(
            modifier = Modifier
                .tabletopRowOffset(child = DECK_CONTROLS_GROUP, hop = hop)
                .tabletopChildBounds(child = DECK_CONTROLS_GROUP, hop = hopBounds, drawnUnder = hop)
                .padding(horizontal = inset),
        ) {
            CompositionLocalProvider(LocalDeckEnabled provides model.enabled) {
                deckControlsGroup(
                    playing = model.playing,
                    selectedMode = model.mode,
                    shuffleFolderLabel = model.shuffleFolderLabel,
                    actions = actions,
                )
            }
        }
    }
}

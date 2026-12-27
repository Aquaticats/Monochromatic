// The Settings row for the app's own volume slider (D194): speaker circle, title, percentage and slider.

// What:     `package dev.monochromatic.musicplayer` places this row beside the Settings page that hosts it.
// Why:      Settings draws it in the Playback group in both the single-pane and wide forms.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer

// What:     `import androidx.compose.foundation.interaction.MutableInteractionSource` carries the slider's focus
//           interactions to its thumb ring.
// Why:      the row shares the seek slider's focus ring treatment (D117).
//
// In TS you'd write (pseudocode):
// ```ts
// import { MutableInteractionSource } from "compose/foundation/interaction";
// ```
import androidx.compose.foundation.interaction.MutableInteractionSource

// What:     `import androidx.compose.foundation.layout.Column` and `Row` lay out the icon beside the text column.
// Why:      the row matches the stock Settings row shape and puts the slider under its text.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Column, Row, Spacer } from "compose/foundation/layout";
// ```
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer

// What:     `import androidx.compose.foundation.layout.defaultMinSize` keeps the slider target at least 48 dp high.
// Why:      every custom target is at least 48 by 48 dp.
//
// In TS you'd write (pseudocode):
// ```ts
// import { defaultMinSize } from "compose/foundation/layout";
// ```
import androidx.compose.foundation.layout.defaultMinSize

// What:     `import androidx.compose.foundation.layout.fillMaxWidth` stretches the row and the slider to the text column.
// Why:      D194 puts the slider over the width of the text column.
//
// In TS you'd write (pseudocode):
// ```ts
// import { fillMaxWidth } from "compose/foundation/layout";
// ```
import androidx.compose.foundation.layout.fillMaxWidth

// What:     `import androidx.compose.foundation.layout.height` sizes the gap between the percentage and the slider.
// Why:      the row uses the same gap as its neighbours' text-to-control spacing.
//
// In TS you'd write (pseudocode):
// ```ts
// import { height } from "compose/foundation/layout";
// ```
import androidx.compose.foundation.layout.height

// What:     `import androidx.compose.foundation.layout.padding` insets the row like its neighbours.
// Why:      the icon circle, title and slider keep the stock Settings row alignment.
//
// In TS you'd write (pseudocode):
// ```ts
// import { padding } from "compose/foundation/layout";
// ```
import androidx.compose.foundation.layout.padding

// What:     `import androidx.compose.foundation.layout.width` sizes the gap after the icon circle.
// Why:      the title starts at the same column as every other Settings row.
//
// In TS you'd write (pseudocode):
// ```ts
// import { width } from "compose/foundation/layout";
// ```
import androidx.compose.foundation.layout.width

// What:     `import androidx.compose.foundation.shape.CircleShape` rounds the thumb focus ring.
// Why:      the slider thumb is circular like the seek slider's.
//
// In TS you'd write (pseudocode):
// ```ts
// import { CircleShape } from "compose/foundation/shape";
// ```
import androidx.compose.foundation.shape.CircleShape

// What:     `import androidx.compose.foundation.shape.RoundedCornerShape` gives the row its group corner shape.
// Why:      the Volume row is the bottom row of the two-row Playback group.
//
// In TS you'd write (pseudocode):
// ```ts
// import { RoundedCornerShape } from "compose/foundation/shape";
// ```
import androidx.compose.foundation.shape.RoundedCornerShape

// What:     `import androidx.compose.material3.Text` and the slider types draw the row's words and control.
// Why:      the row is part of the app's Material 3 Settings form.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Slider, SliderDefaults, Text } from "material3";
// ```
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Slider
import androidx.compose.material3.SliderDefaults
import androidx.compose.material3.Text
import androidx.compose.material3.rememberSliderState

// What:     `import androidx.compose.runtime.Composable` marks the composable row.
// Why:      the Settings page calls it inside composition.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Composable } from "compose/runtime";
// ```
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf

// What:     `import androidx.compose.runtime.mutableFloatStateOf` holds the measured track width in dp.
// Why:      the near-left zero zone depends on the track's width.
//
// In TS you'd write (pseudocode):
// ```ts
// import { useState } from "react";
// ```
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue

// What:     `import androidx.compose.ui.Alignment` aligns the icon with the title column.
// Why:      the icon sits at the top of the taller row like the Memory row.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Alignment } from "compose/ui";
// ```
import androidx.compose.ui.Alignment

// What:     `import androidx.compose.ui.Modifier` types the row's layout modifiers.
// Why:      every composable takes and chains a Modifier.
//
// In TS you'd write (pseudocode):
// ```ts
// // no direct TS equivalent; props carry layout modifiers
// ```
import androidx.compose.ui.Modifier

// What:     `import androidx.compose.ui.draw.clip` clips the row to its rounded group shape.
// Why:      the Playback group's bottom corners are rounded on this row.
//
// In TS you'd write (pseudocode):
// ```ts
// // CSS overflow: hidden with border-radius
// ```
import androidx.compose.ui.draw.clip

// What:     `import androidx.compose.ui.layout.onSizeChanged` records the slider track width after layout.
// Why:      the zero zone is measured in dp against that width.
//
// In TS you'd write (pseudocode):
// ```ts
// // ResizeObserver callback
// ```
import androidx.compose.ui.layout.onSizeChanged

// What:     `import androidx.compose.ui.platform.LocalDensity` converts the measured pixels to dp.
// Why:      Dp values move with display density.
//
// In TS you'd write (pseudocode):
// ```ts
// // window.devicePixelRatio
// ```
import androidx.compose.ui.platform.LocalDensity

// What:     `import androidx.compose.ui.platform.testTag` names nodes for the wiring tests.
// Why:      tests find the row, slider and icon without matching text.
//
// In TS you'd write (pseudocode):
// ```ts
// // data-testid
// ```
import androidx.compose.ui.platform.testTag

// What:     `import androidx.compose.ui.semantics.contentDescription` and `stateDescription` name the slider for
//           TalkBack with its percentage.
// Why:      D194 asks for a slider named Volume with its percentage, and the words include the silent state at zero.
//
// In TS you'd write (pseudocode):
// ```ts
// // aria-label and aria-valuetext
// ```
import androidx.compose.ui.semantics.ProgressBarRangeInfo
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.progressBarRangeInfo
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.setProgress
import androidx.compose.ui.semantics.stateDescription
import kotlin.math.roundToInt
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import dev.monochromatic.musicplayer.core.APP_VOLUME_TITLE
import dev.monochromatic.musicplayer.core.FULL_APP_VOLUME_PERCENT
import dev.monochromatic.musicplayer.core.SETTINGS_ICON_TITLE_GAP_DP
import dev.monochromatic.musicplayer.core.SETTINGS_ROW_HEIGHT_DP
import dev.monochromatic.musicplayer.core.SETTINGS_ROW_INNER_PADDING_DP
import dev.monochromatic.musicplayer.core.SettingsRowRadii
import dev.monochromatic.musicplayer.core.appVolumePercentForSlider
import dev.monochromatic.musicplayer.core.appVolumePercentText
import dev.monochromatic.musicplayer.core.appVolumeSliderPositionForPercent

// What:     `internal const val APP_VOLUME_ROW_TAG: String = "app-volume-row"` names the row for layout tests.
// Why:      tests read the row's bounds and text placement by this tag.
//
// In TS you'd write (pseudocode):
// ```ts
// const APP_VOLUME_ROW_TAG = "app-volume-row";
// ```
/** Test tag of the whole Volume row. */
internal const val APP_VOLUME_ROW_TAG: String = "app-volume-row"

// What:     `internal const val APP_VOLUME_SLIDER_TAG: String = "app-volume-slider"` names the slider.
// Why:      tests set its progress, measure its target and check its semantics by tag.
//
// In TS you'd write (pseudocode):
// ```ts
// const APP_VOLUME_SLIDER_TAG = "app-volume-slider";
// ```
/** Test tag of the Volume slider. */
internal const val APP_VOLUME_SLIDER_TAG: String = "app-volume-slider"

// What:     `internal const val APP_VOLUME_ICON_TAG: String = "app-volume-icon"` names the speaker above zero.
// Why:      tests tell the speaker and crossed-out speaker apart.
//
// In TS you'd write (pseudocode):
// ```ts
// const APP_VOLUME_ICON_TAG = "app-volume-icon";
// ```
/** Test tag of the speaker icon above zero percent. */
internal const val APP_VOLUME_ICON_TAG: String = "app-volume-icon"

// What:     `internal const val APP_VOLUME_MUTED_ICON_TAG: String = "app-volume-muted-icon"` names the crossed speaker.
// Why:      D194 changes the icon at zero percent and tests look for that state.
//
// In TS you'd write (pseudocode):
// ```ts
// const APP_VOLUME_MUTED_ICON_TAG = "app-volume-muted-icon";
// ```
/** Test tag of the crossed-out speaker icon at zero percent. */
internal const val APP_VOLUME_MUTED_ICON_TAG: String = "app-volume-muted-icon"

// What:     `private val VOLUME_TOUCH_TARGET: Dp = 48.dp` is the minimum size of the slider target.
// Why:      every target is at least 48 by 48 dp.
//
// In TS you would write (pseudocode):
// ```ts
// const VOLUME_TOUCH_TARGET = 48;
// ```
/** Minimum width and height in dp of the slider's layout target. */
private val VOLUME_TOUCH_TARGET: Dp = 48.dp

// What:     `private val VOLUME_ROW_BOTTOM_GAP: Dp = 8.dp` is the space under the slider to the row end.
// Why:      the row ends 8 dp below the slider while its top keeps the standard 12 dp inset.
//
// In TS you would write (pseudocode):
// ```ts
// const VOLUME_ROW_BOTTOM_GAP = 8;
// ```
/** Space in dp between the slider and the bottom of the Volume row. */
private val VOLUME_ROW_BOTTOM_GAP: Dp = 8.dp

// What:     `@Composable internal fun appVolumeSettingRow(...)` draws the Volume row of the Playback group.
// Why:      the row shows the icon, title, percentage words and a whole-percent slider that reports changes while
//           it moves and reports the drag's end separately for saving.
//
// In TS you'd write (pseudocode):
// ```ts
// function AppVolumeSettingRow(props: { percent; onChange(percent): void; onCommit(): void;
//   radii; textEndExtra; textBounds }): UIElement;
// ```
/**
 * Draws the Volume row: a speaker circle, the title, the percentage text and the slider over the text column.
 *
 * @param percent current whole percentage, 0 to 100
 * @param onVolumeChange called with every whole percentage while the slider moves
 * @param onVolumeCommit called when the drag or key change ends, so the host writes the setting once
 * @param radii corner radii from the row's place in the Playback group
 * @param textEndExtra extra end inset that keeps text clear of the crease
 * @param textBounds modifier that reports the row's own text to its form, which answers the hinge strip from it (E3)
 */
@Composable
internal fun appVolumeSettingRow(
    percent: Int,
    onVolumeChange: (Int) -> Unit,
    onVolumeCommit: () -> Unit,
    radii: SettingsRowRadii,
    textEndExtra: Dp,
    textBounds: Modifier = Modifier,
) {
    /** Corner shape of this row, with the group radius at the bottom and the joint radius at the top. */
    val shape: RoundedCornerShape = RoundedCornerShape(
        topStart = radii.topDp.dp,
        topEnd = radii.topDp.dp,
        bottomStart = radii.bottomDp.dp,
        bottomEnd = radii.bottomDp.dp,
    )
    /** Physical pixels per dp, for converting the slider's measured width to dp. */
    val density: Float = LocalDensity.current.density
    /** Measured width of the slider's target in dp, used by the zero end and even percentages. */
    var trackWidthDp: Float by remember { mutableFloatStateOf(0f) }
    /** Raw 0..100 slider position, kept at the finger while dragging. */
    var rawSliderPosition: Float by remember { mutableFloatStateOf(0f) }
    /** Last whole percentage the row reported, to tell its own echo from a value set elsewhere. */
    var lastReportedPercent: Int by remember { mutableIntStateOf(percent) }
    /** Raw slider state with no steps; the row rounds to whole percentages itself. */
    val sliderState = rememberSliderState(
        appVolumeSliderPositionForPercent(percent, trackWidthDp),
        0,
        0f..FULL_APP_VOLUME_PERCENT.toFloat(),
    )
    LaunchedEffect(percent) {
        if (percent != lastReportedPercent) {
            lastReportedPercent = percent
            rawSliderPosition = appVolumeSliderPositionForPercent(percent, trackWidthDp)
            sliderState.value = rawSliderPosition
        }
    }
    sliderState.value = rawSliderPosition
    /** Source the slider and its thumb share, so the thumb shows the focus ring (D117). */
    val sliderSource: MutableInteractionSource = remember { MutableInteractionSource() }
    Row(
        modifier = Modifier.fillMaxWidth()
            .testTag(APP_VOLUME_ROW_TAG)
            .defaultMinSize(minHeight = SETTINGS_ROW_HEIGHT_DP.dp)
            .clip(shape)
            .padding(
                start = SETTINGS_ROW_INNER_PADDING_DP.dp,
                end = SETTINGS_ROW_INNER_PADDING_DP.dp + textEndExtra,
                top = SETTINGS_ROW_VERTICAL_INSET,
                bottom = VOLUME_ROW_BOTTOM_GAP,
            ),
        verticalAlignment = Alignment.Top,
    ) {
        settingsIconCircle(
            icon = if (percent == 0) SETTINGS_VOLUME_OFF_ICON else SETTINGS_VOLUME_ICON,
            testTag = if (percent == 0) APP_VOLUME_MUTED_ICON_TAG else APP_VOLUME_ICON_TAG,
        )
        Spacer(modifier = Modifier.width(SETTINGS_ICON_TITLE_GAP_DP.dp))
        Column(modifier = Modifier.weight(1f).then(textBounds)) {
            Text(
                text = APP_VOLUME_TITLE,
                color = MaterialTheme.colorScheme.onSurface,
                style = MaterialTheme.typography.bodyLarge,
                maxLines = 1,
                overflow = TextOverflow.Ellipsis,
            )
            Text(
                text = appVolumePercentText(percent),
                color = MaterialTheme.colorScheme.onSurfaceVariant,
                style = MaterialTheme.typography.bodyMedium,
                maxLines = 1,
                overflow = TextOverflow.Ellipsis,
            )
            Spacer(modifier = Modifier.height(SETTINGS_ROW_TEXT_FOLLOWING_GAP))
            Box(
                modifier = Modifier
                    .fillMaxWidth()
                    .height(VOLUME_TOUCH_TARGET)
                    .testTag(APP_VOLUME_SLIDER_TAG)
                    .onSizeChanged { size ->
                        var nextWidth: Float = size.width / density
                        if (nextWidth != trackWidthDp) {
                            trackWidthDp = nextWidth
                            rawSliderPosition = appVolumeSliderPositionForPercent(percent, nextWidth)
                            sliderState.value = rawSliderPosition
                        }
                    }
                    .semantics(mergeDescendants = true) {
                        contentDescription = APP_VOLUME_TITLE
                        stateDescription = appVolumePercentText(percent)
                        progressBarRangeInfo = ProgressBarRangeInfo(
                            percent.toFloat(),
                            0f..FULL_APP_VOLUME_PERCENT.toFloat(),
                            0,
                        )
                        setProgress { requested ->
                            var whole: Int = requested.roundToInt().coerceIn(0, FULL_APP_VOLUME_PERCENT)
                            rawSliderPosition = appVolumeSliderPositionForPercent(whole, trackWidthDp)
                            sliderState.value = rawSliderPosition
                            lastReportedPercent = whole
                            onVolumeChange(whole)
                            onVolumeCommit()
                            true
                        }
                    },
                contentAlignment = Alignment.Center,
            ) {
                Slider(
                    state = sliderState,
                    onValueChange = { rawPercent ->
                        var clampedRaw: Float = rawPercent.coerceIn(0f, FULL_APP_VOLUME_PERCENT.toFloat())
                        rawSliderPosition = clampedRaw
                        sliderState.value = clampedRaw
                        var whole: Int = appVolumePercentForSlider(rawPercent = clampedRaw, trackWidthDp = trackWidthDp)
                        lastReportedPercent = whole
                        onVolumeChange(whole)
                    },
                    onValueChangeFinished = onVolumeCommit,
                    modifier = Modifier.fillMaxWidth().height(VOLUME_TOUCH_TARGET),
                    interactionSource = sliderSource,
                    thumb = {
                        SliderDefaults.Thumb(
                            interactionSource = sliderSource,
                            enabled = true,
                            modifier = Modifier.focusRingOf(sliderSource, CircleShape),
                        )
                    },
                )
            }
        }
    }
}

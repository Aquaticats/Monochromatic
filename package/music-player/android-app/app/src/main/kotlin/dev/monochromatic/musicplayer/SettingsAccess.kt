// The Android side of the generated Settings page (D211, D213): holds the generated page's state, fills every answer
// it asks the app for, and wraps it in the frame that keeps the system bars, keyboard, fold and pane titles clear.

// What:     `package dev.monochromatic.musicplayer` places this wrapper beside the player host and the other routes.
// Why:      the generated page lives in `.generated` and reads the app's palette, font, fold and text size through
//           `generatedScreenHost`.
package dev.monochromatic.musicplayer

// What:     `import android.util.Log` logs the wide pane split.
// Why:      the pane widths are layout decisions a screenshot cannot show when both panes share the canvas colour.
import android.util.Log

// What:     `import androidx.activity.compose.BackHandler` intercepts Android's system Back while a memory number is
//           being typed.
// Why:      Back while typing puts the old number back and stays on Settings, as the memory row did before.
import androidx.activity.compose.BackHandler

// What:     `import androidx.compose.animation.Crossfade` fades the old wide editor out while the new one fades in.
// Why:      the stock two-pane Settings cross-fades its right pane when a left row is chosen.
import androidx.compose.animation.Crossfade

// What:     `import androidx.compose.animation.core.tween` gives the cross-fade its 150 ms duration.
// Why:      the system animation scale still stretches or removes the fade.
import androidx.compose.animation.core.tween

// What:     `import androidx.compose.foundation.background` paints the page canvas behind the system bars.
// Why:      the frame paints the player's canvas in light and dark themes.
import androidx.compose.foundation.background

// What:     `import androidx.compose.foundation.layout.Box` stacks the frame's parts.
// Why:      the status-bar spacer, the generated page and the two wide panes are boxes.
import androidx.compose.foundation.layout.Box

// What:     `import androidx.compose.foundation.layout.BoxWithConstraints` measures the window for the wide split.
// Why:      the two panes take exact pixel widths from the split rule.
import androidx.compose.foundation.layout.BoxWithConstraints

// What:     `import androidx.compose.foundation.layout.Column` stacks the status-bar spacer above the page.
// Why:      the page starts below the clock and icons.
import androidx.compose.foundation.layout.Column

// What:     `import androidx.compose.foundation.layout.WindowInsets` reads the status, navigation and keyboard insets.
// Why:      the page stays clear of the system bars and the software keyboard.
import androidx.compose.foundation.layout.WindowInsets

// What:     `import androidx.compose.foundation.layout.fillMaxSize` makes the frame fill its pane or window.
// Why:      the page fills the whole screen narrow and the left pane wide.
import androidx.compose.foundation.layout.fillMaxSize

// What:     `import androidx.compose.foundation.layout.fillMaxWidth` makes the status-bar spacer span the frame.
// Why:      the spacer takes the page's whole width.
import androidx.compose.foundation.layout.fillMaxWidth

// What:     `import androidx.compose.foundation.layout.imePadding` lifts the page above the software keyboard.
// Why:      a typed memory number stays clear of the keyboard while it is edited.
import androidx.compose.foundation.layout.imePadding

// What:     `import androidx.compose.foundation.layout.navigationBars` names the navigation-bar inset.
// Why:      the last row stays above the navigation bar.
import androidx.compose.foundation.layout.navigationBars

// What:     `import androidx.compose.foundation.layout.statusBars` names the status-bar inset.
// Why:      the page starts below the clock and icons.
import androidx.compose.foundation.layout.statusBars

// What:     `import androidx.compose.foundation.layout.windowInsetsPadding` applies the navigation-bar inset as padding.
// Why:      the scrollable page keeps its last row above the system bar.
import androidx.compose.foundation.layout.windowInsetsPadding

// What:     `import androidx.compose.foundation.layout.windowInsetsTopHeight` gives the spacer the status bar height.
// Why:      the header starts below the status bar.
import androidx.compose.foundation.layout.windowInsetsTopHeight

// What:     `import androidx.compose.runtime.Composable` marks the wrapper composable.
// Why:      it reads Compose locals and drives the generated page.
import androidx.compose.runtime.Composable

// What:     `import androidx.compose.runtime.DisposableEffect` clears the host's typing flag when the page leaves.
// Why:      leaving Settings restores the player's shortcuts.
import androidx.compose.runtime.DisposableEffect

// What:     `import androidx.compose.runtime.LaunchedEffect` logs the wide split when it changes.
// Why:      the log is the record of the pane widths.
import androidx.compose.runtime.LaunchedEffect

// What:     `import androidx.compose.runtime.SideEffect` copies changed values into the generated state after draws.
// Why:      nothing writes to a state while Compose composes.
import androidx.compose.runtime.SideEffect

// What:     `import androidx.compose.runtime.getValue` lets Compose state be read through `by`.
// Why:      the memory editing flag and the latest memory limit are Compose state.
import androidx.compose.runtime.getValue

// What:     `import androidx.compose.runtime.mutableStateOf` holds the memory editing flag and the latest limit.
// Why:      Back and a same-event step read the newest value before recomposition.
import androidx.compose.runtime.mutableStateOf

// What:     `import androidx.compose.runtime.remember` keeps the generated page state and callbacks across frames.
// Why:      typed drafts, focus, scroll position and selection survive a fold or text-size change.
import androidx.compose.runtime.remember

// What:     `import androidx.compose.runtime.setValue` lets Compose state be written through `by`.
// Why:      the callbacks and effects update the editing flag and latest limit.
import androidx.compose.runtime.setValue

// What:     `import androidx.compose.ui.Modifier` carries the caller's padding and fill to the frame.
// Why:      the wide Settings page gives its left pane the exact split bounds.
import androidx.compose.ui.Modifier

// What:     `import androidx.compose.ui.graphics.Color` is the canvas colour shared by both wide panes.
// Why:      the wide page paints one canvas behind the panes.
import androidx.compose.ui.graphics.Color

// What:     `import androidx.compose.ui.input.InputMode` tells keyboard input from touch input.
// Why:      the focus ring shows and the touch scroll bar fades only while a keyboard is in use.
import androidx.compose.ui.input.InputMode

// What:     `import androidx.compose.ui.layout.Layout` places the two wide panes at exact pixel widths.
// Why:      converting the split through dp could drift a pixel.
import androidx.compose.ui.layout.Layout

// What:     `import androidx.compose.ui.platform.LocalDensity` reads pixels per dp and the system text scale.
// Why:      text sizes, the touch slop end zone and the larger-text wrap answer follow the device.
import androidx.compose.ui.platform.LocalDensity

// What:     `import androidx.compose.ui.platform.LocalInputModeManager` reads the last input mode.
// Why:      the generated focus ring and touch scroll bar follow whether a keyboard is in use.
import androidx.compose.ui.platform.LocalInputModeManager

// What:     `import androidx.compose.ui.platform.LocalLayoutDirection` reads the reading direction.
// Why:      the Volume arrow keys follow the mirrored bar from right to left.
import androidx.compose.ui.platform.LocalLayoutDirection

// What:     `import androidx.compose.ui.platform.LocalViewConfiguration` reads the device's touch slop.
// Why:      the Volume slider's end zones include the distance a finger moves before a drag starts.
import androidx.compose.ui.platform.LocalViewConfiguration

// What:     `import androidx.compose.ui.semantics.paneTitle` names each wide pane for TalkBack.
// Why:      the user hears "Settings list" and "Settings editor" when moving between halves.
import androidx.compose.ui.semantics.paneTitle

// What:     `import androidx.compose.ui.semantics.isTraversalGroup` marks each wide pane as one group.
// Why:      TalkBack reads the whole left half before it moves to the right half.
import androidx.compose.ui.semantics.isTraversalGroup

// What:     `import androidx.compose.ui.semantics.semantics` attaches the pane title and group.
// Why:      the pane boxes carry those semantics.
import androidx.compose.ui.semantics.semantics

// What:     `import androidx.compose.ui.semantics.traversalIndex` numbers the two wide panes.
// Why:      the list takes the lower number and the editor the higher one whatever their bounds.
import androidx.compose.ui.semantics.traversalIndex

// What:     `import androidx.compose.ui.unit.Constraints` fixes each wide pane's measured size.
// Why:      the left pane takes the split width and the right pane the rest.
import androidx.compose.ui.unit.Constraints

// What:     `import androidx.compose.ui.unit.LayoutDirection` names left-to-right and right-to-left.
// Why:      the Volume arrow keys follow the mirrored bar from right to left.
import androidx.compose.ui.unit.LayoutDirection

// What:     `import androidx.compose.ui.unit.Dp` types the editor pane's start inset.
// Why:      the editor callback takes its inset in dp.
import androidx.compose.ui.unit.Dp

// What:     `import androidx.compose.ui.unit.dp` builds dp values.
// Why:      the cross-fade and editor insets are in dp.
import androidx.compose.ui.unit.dp

// What:     `import dev.monochromatic.musicplayer.core.APP_VOLUME_FINGER_ZONE_DP` is the finger-width end zone.
// Why:      the Volume slider's left and right ends count as 0% and 100% over that width plus touch slop.
import dev.monochromatic.musicplayer.core.APP_VOLUME_FINGER_ZONE_DP

// What:     `import dev.monochromatic.musicplayer.core.CreaseState` carries the window's fold report.
// Why:      the generated page reads the fold and the wide split uses the crease width.
import dev.monochromatic.musicplayer.core.CreaseState

// What:     `import dev.monochromatic.musicplayer.core.FULL_APP_VOLUME_PERCENT` names the Volume slider's top end.
// Why:      the slider's default value is 100%.
import dev.monochromatic.musicplayer.core.FULL_APP_VOLUME_PERCENT

// What:     `import dev.monochromatic.musicplayer.core.KEYSTORE_NOTICE_NO_KEYSTORE_TEXT` is the broken-keystore line.
// Why:      the generated Settings page shows it above the list while the keystore answers unanswered.
import dev.monochromatic.musicplayer.core.KEYSTORE_NOTICE_NO_KEYSTORE_TEXT

// What:     `import dev.monochromatic.musicplayer.core.LICENSES_ROW_SUPPORTING_TEXT` is Android's Licenses row sentence.
// Why:      D132 keeps the platform's own wording in the shared row's supporting property.
import dev.monochromatic.musicplayer.core.LICENSES_ROW_SUPPORTING_TEXT

// What:     `import dev.monochromatic.musicplayer.core.ReadOnlyFolderNotice` carries the read-only folder line.
// Why:      the shared Settings page shows its title and hands its help address to Learn more.
import dev.monochromatic.musicplayer.core.ReadOnlyFolderNotice

// What:     `import dev.monochromatic.musicplayer.core.PERMISSIONS_ROW_SUPPORTING_TEXT` is Android's Permissions row
//           sentence.
// Why:      the shared row's supporting property carries Android's two words.
import dev.monochromatic.musicplayer.core.PERMISSIONS_ROW_SUPPORTING_TEXT

// What:     `import dev.monochromatic.musicplayer.core.SETTINGS_PANE_FADE_MILLIS` is the wide editor cross-fade time.
// Why:      the cross-fade keeps the stock 150 ms duration.
import dev.monochromatic.musicplayer.core.SETTINGS_PANE_FADE_MILLIS

// What:     `import dev.monochromatic.musicplayer.core.SettingsPaneSplit` holds the wide pane widths and clearances.
// Why:      the two panes take exact pixel widths from the split rule.
import dev.monochromatic.musicplayer.core.SettingsPaneSplit

// What:     `import dev.monochromatic.musicplayer.core.TemplateKind` names the two template rows.
// Why:      the rows' labels and callbacks map through the closed template set.
import dev.monochromatic.musicplayer.core.TemplateKind

// What:     `import dev.monochromatic.musicplayer.core.TextSizes` is the four saved text sizes.
// Why:      the Text size row's summary and spoken line come from them.
import dev.monochromatic.musicplayer.core.TextSizes

// What:     `import dev.monochromatic.musicplayer.core.TrackLevelMemoryLimit` is the chosen memory limit.
// Why:      the Memory row's value, supporting line and stepper follow the saved choice.
import dev.monochromatic.musicplayer.core.TrackLevelMemoryLimit

// What:     `import dev.monochromatic.musicplayer.core.autoPlayOnSelectSupportingText` words the Auto-play row's line.
// Why:      the row's supporting line follows the switch's state.
import dev.monochromatic.musicplayer.core.autoPlayOnSelectSupportingText

// What:     `import dev.monochromatic.musicplayer.core.clampTrackLevelMemoryLimitMb` clamps a typed size.
// Why:      a typed memory number becomes a size inside the device's range.
import dev.monochromatic.musicplayer.core.clampTrackLevelMemoryLimitMb

// What:     `import dev.monochromatic.musicplayer.core.creaseHalfClearanceDp` gives each pane's fold clearance.
// Why:      the shared Settings page keeps row text clear of an upright fold by that distance.
import dev.monochromatic.musicplayer.core.creaseHalfClearanceDp

// What:     `import dev.monochromatic.musicplayer.core.effectiveTrackLevelMemoryLimitMb` gives the shown memory size.
// Why:      Automatic shows its computed size and a chosen size its clamped number.
import dev.monochromatic.musicplayer.core.effectiveTrackLevelMemoryLimitMb

// What:     `import dev.monochromatic.musicplayer.core.appVolumePercentText` words the percentage.
// Why:      the row and TalkBack show 100%, 40% and 0%, silent.
import dev.monochromatic.musicplayer.core.appVolumePercentText

// What:     `import dev.monochromatic.musicplayer.core.memoryRangeMaxMb` is the largest allowed memory size.
// Why:      the stepper's range and maximum follow the device's memory.
import dev.monochromatic.musicplayer.core.memoryRangeMaxMb

// What:     `import dev.monochromatic.musicplayer.core.settingsPaneSplit` splits the wide window into two panes.
// Why:      the list takes the stock ratio or half beside a crease, and the editor the rest.
import dev.monochromatic.musicplayer.core.settingsPaneSplit

// What:     `import dev.monochromatic.musicplayer.core.stepTrackLevelMemoryLimit` gives a step button's target.
// Why:      minus and plus move to the next smaller or larger power of two in MB.
import dev.monochromatic.musicplayer.core.stepTrackLevelMemoryLimit

// What:     `import dev.monochromatic.musicplayer.core.textSizeSpokenSummary` words the Text size row's TalkBack line.
// Why:      the row's accessible description names each text and its size.
import dev.monochromatic.musicplayer.core.textSizeSpokenSummary

// What:     `import dev.monochromatic.musicplayer.core.textSizeSummary` words the Text size row's supporting line.
// Why:      the line says Default sizes or Custom sizes.
import dev.monochromatic.musicplayer.core.textSizeSummary

// What:     `import dev.monochromatic.musicplayer.core.trackLevelMemoryStepDescription` names a step button.
// Why:      each button says what it does and the size it leads to or the boundary it stopped at.
import dev.monochromatic.musicplayer.core.trackLevelMemoryStepDescription

// What:     `import dev.monochromatic.musicplayer.core.trackLevelMemoryStepMb` gives the screen reader step.
// Why:      the stepper reports one increment that follows the power-of-two targets.
import dev.monochromatic.musicplayer.core.trackLevelMemoryStepMb

// What:     `import dev.monochromatic.musicplayer.core.trackLevelMemorySupportingLine` words the Memory row's line.
// Why:      the line says Automatic, up to N MB on this device or Up to N MB.
import dev.monochromatic.musicplayer.core.trackLevelMemorySupportingLine

// What:     `import dev.monochromatic.musicplayer.generated.Focus` is the generated `.slint` Focus global.
// Why:      the focus ring shows only while a keyboard is in use.
import dev.monochromatic.musicplayer.generated.Focus

// What:     `import dev.monochromatic.musicplayer.generated.LastInput` is the generated `.slint` LastInput global.
// Why:      the Scrollbar shows its non-interactive touch bar on a phone and its pointer bar with a keyboard.
import dev.monochromatic.musicplayer.generated.LastInput

// What:     `import dev.monochromatic.musicplayer.generated.S_SettingsTemplateRow` is one generated template row record.
// Why:      every row's label, line and icon name reaches the generated page through it.
import dev.monochromatic.musicplayer.generated.S_SettingsTemplateRow

// What:     `import dev.monochromatic.musicplayer.generated.SettingsPage` is the Compose page the build writes.
// Why:      the Android app shows the shared page from the desktop's `.slint` file.
import dev.monochromatic.musicplayer.generated.SettingsPage

// What:     `import dev.monochromatic.musicplayer.generated.SettingsPageState` holds the page's properties.
// Why:      the wrapper fills its rows, words, selections, ranges and callbacks.
import dev.monochromatic.musicplayer.generated.SettingsPageState

// What:     `private const val SETTINGS_LOG_TAG: String = "SettingsPage"` names the log source of this page.
// Why:      the wide split decision is logged under one tag.
private const val SETTINGS_LOG_TAG: String = "SettingsPage"

// What:     `private const val SETTINGS_BACK_SPOKEN_NAME: String = "Back to player"` names the Back target.
// Why:      TalkBack says where the Back arrow leads on Android.
private const val SETTINGS_BACK_SPOKEN_NAME: String = "Back to player"

// What:     `private const val SETTINGS_QUEUE_MUSIC_ICON: String = "queue_music"` names the Track rows icon.
// Why:      the shared page picks its queue-with-note path by that name.
private const val SETTINGS_QUEUE_MUSIC_ICON: String = "queue_music"

// What:     `private const val SETTINGS_PLAY_CIRCLE_ICON: String = "play_circle"` names the Playing track icon.
// Why:      the shared page picks its play-circle path by that name.
private const val SETTINGS_PLAY_CIRCLE_ICON: String = "play_circle"

// What:     `private const val SETTINGS_MEMORY_SPOKEN_UNIT: String = "MB"` words the memory unit for TalkBack.
// Why:      Android's number and buttons speak "16 MB", while the desktop page says "megabytes".
private const val SETTINGS_MEMORY_SPOKEN_UNIT: String = "MB"

// What:     `private const val SETTINGS_ARROW_STEP: Int = 1` is what Left and Right move the Volume by.
// Why:      Android's volume row moves by one whole percent from the keyboard, unlike the desktop's five.
private const val SETTINGS_ARROW_STEP: Int = 1

// What:     `internal enum class SettingsLink` is the closed set of pages a link row of the list opens.
// Why:      the wide page must know which of them fills the right pane when no template does.
internal enum class SettingsLink {
    /** The Licenses page. */
    LICENSES,

    /** The Permissions page. */
    PERMISSIONS,

    /** The Text size page. */
    TEXT_SIZE,
}

// What:     `internal class SettingsAccess` holds the generated Settings page state across visits.
// Why:      the state is created only when the page is first shown, and the list keeps its place when a detail page
//           opens and closes.
internal class SettingsAccess {
    /** The generated page's state, or null before Settings is first shown. */
    var page: SettingsPageState? = null

    /** Name of the row the list should focus on its next show, or null when none was asked for. */
    var returnRow: String? = null

    /** Returns the one page state, creating it only the first time Settings is shown. */
    fun pageOrCreate(): SettingsPageState {
        val existing: SettingsPageState? = page
        if (existing != null) {
            return existing
        }
        val created = SettingsPageState()
        page = created
        return created
    }

    /** Applies an open memory number draft before another row leaves Settings. */
    fun commitMemoryEditing() {
        page?.scope_SettingsPage_memoryInlineFoldState?.memoryInlineRow?.commitEditing()
    }

    /** Puts an open memory number draft back as a Back press while typing does. */
    fun cancelMemoryEditing() {
        page?.scope_SettingsPage_memoryInlineFoldState?.memoryInlineRow?.cancelEditing()
    }

    /** Asks the list to focus the named row when Settings next composes. */
    fun requestReturnRow(row: String) {
        returnRow = row
    }
}

/** Returns the Material Symbols icon name the shared Settings page uses for [kind]. */
private fun settingsTemplateIconName(kind: TemplateKind): String = when (kind) {
    TemplateKind.TRACK_ROWS -> SETTINGS_QUEUE_MUSIC_ICON
    TemplateKind.PLAYING_TRACK -> SETTINGS_PLAY_CIRCLE_ICON
}

/**
 * Draws the Settings page with its generated list and the shared state wiring.
 *
 * @param endClearance distance row text keeps from the pane's end edge at an upright fold
 * @param selected template to mark as chosen in the wide form, or null in the single form
 */
@Composable
private fun settingsListContent(
    templateLines: Map<TemplateKind, String>,
    wide: Boolean,
    selected: TemplateKind?,
    selectedLink: SettingsLink?,
    autoPlayOnSelect: Boolean,
    appVolumePercent: Int,
    textSizes: TextSizes,
    trackLevelMemoryLimit: TrackLevelMemoryLimit,
    deviceMemoryMb: Int,
    showNoKeystoreNotice: Boolean,
    readOnlyFolderNotice: ReadOnlyFolderNotice?,
    endClearance: Float,
    onBack: () -> Unit,
    onOpenTemplate: (TemplateKind) -> Unit,
    onSelectTemplate: (TemplateKind) -> Unit,
    onOpenLicenses: () -> Unit,
    onOpenPermissions: () -> Unit,
    onOpenTextSize: () -> Unit,
    onChooseTrackLevelMemoryLimit: (TrackLevelMemoryLimit) -> Unit,
    onTrackLevelMemoryEdit: (Boolean) -> Unit,
    onToggleAutoPlay: () -> Unit,
    onAppVolumeChange: (Int) -> Unit,
    onAppVolumeCommit: () -> Unit,
    onLearnMoreReadOnlyFolder: (String) -> Unit,
    holder: SettingsAccess,
    fold: CreaseState,
    modifier: Modifier,
) {
    /** Device density and system text scale of this window. */
    val density = LocalDensity.current
    /** Touch slop of this device, in physical pixels. */
    val touchSlopPx: Float = LocalViewConfiguration.current.touchSlop
    /** Reading direction of this window. */
    val direction = LocalLayoutDirection.current
    /** The last input mode, which decides whether the focus ring shows. */
    val inputModes = LocalInputModeManager.current
    /** Whether the player currently inverts the system appearance. */
    val inversion = LocalThemeInversion.current
    /** The generated page's state, created only when Settings is first shown. */
    val page: SettingsPageState = remember(holder) { holder.pageOrCreate() }
    /** The template rows in list order with their current lines. */
    val rows: List<S_SettingsTemplateRow> = remember(templateLines) {
        TemplateKind.entries.map { kind ->
            S_SettingsTemplateRow(
                label = kind.label,
                line = templateLines[kind].orEmpty(),
                icon = settingsTemplateIconName(kind),
            )
        }
    }
    /** Index of the chosen template row in the wide form. */
    val selectedIndex: Int = selected?.let { kind -> TemplateKind.entries.indexOf(kind) } ?: 0
    /** The supporting line under Auto-play on select. */
    val autoPlayText: String = autoPlayOnSelectSupportingText(enabled = autoPlayOnSelect)
    /** The compact line under the Text size row. */
    val textSizeSummaryText: String = textSizeSummary(sizes = textSizes)
    /** The spoken line of the Text size row. */
    val textSizeSpokenText: String = textSizeSpokenSummary(sizes = textSizes)
    /** Whole megabytes the Memory row shows. */
    val memoryValue: Int = effectiveTrackLevelMemoryLimitMb(
        limit = trackLevelMemoryLimit,
        deviceMemoryMb = deviceMemoryMb,
    )
    /** Largest memory size the device allows. */
    val memoryMaximum: Int = memoryRangeMaxMb(deviceMemoryMb = deviceMemoryMb)
    /** Step a screen reader reports for one memory increment. */
    val memoryStep: Int = trackLevelMemoryStepMb(limit = trackLevelMemoryLimit, deviceMemoryMb = deviceMemoryMb)
    /** Choice the minus button leads to, or null at the floor. */
    val smallerTarget: TrackLevelMemoryLimit? = stepTrackLevelMemoryLimit(
        limit = trackLevelMemoryLimit,
        larger = false,
        deviceMemoryMb = deviceMemoryMb,
    )
    /** Choice the plus button leads to, or null at the top. */
    val largerTarget: TrackLevelMemoryLimit? = stepTrackLevelMemoryLimit(
        limit = trackLevelMemoryLimit,
        larger = true,
        deviceMemoryMb = deviceMemoryMb,
    )
    /** Whole megabytes the minus button leads to, or null at the floor. */
    val smallerMb: Int? = (smallerTarget as? TrackLevelMemoryLimit.Chosen)?.megabytes
    /** Whole megabytes the plus button leads to, or null at the top. */
    val largerMb: Int? = (largerTarget as? TrackLevelMemoryLimit.Chosen)?.megabytes
    /** Spoken description of the minus button. */
    val decreaseDescription: String = trackLevelMemoryStepDescription(
        larger = false,
        targetMb = smallerMb,
        deviceMemoryMb = deviceMemoryMb,
    )
    /** Spoken description of the plus button. */
    val increaseDescription: String = trackLevelMemoryStepDescription(
        larger = true,
        targetMb = largerMb,
        deviceMemoryMb = deviceMemoryMb,
    )
    /** Supporting line of the Memory row. */
    val memorySummaryText: String = trackLevelMemorySupportingLine(
        limit = trackLevelMemoryLimit,
        deviceMemoryMb = deviceMemoryMb,
    )
    /** True while a chosen memory size holds the setting. */
    val memoryChosen: Boolean = trackLevelMemoryLimit != TrackLevelMemoryLimit.Automatic
    /** The broken-keystore line's words, or empty when it is not shown. */
    val keystoreText: String = if (showNoKeystoreNotice) KEYSTORE_NOTICE_NO_KEYSTORE_TEXT else ""
    /** The read-only folder line's words, or empty when it is not shown. */
    val folderNoticeText: String = readOnlyFolderNotice?.title.orEmpty()
    /** Help page address the read-only folder line hands to its callback. */
    val folderNoticeUrl: String = readOnlyFolderNotice?.helpPageUrl.orEmpty()
    /** The percentage words shown and spoken for the current volume. */
    val volumeWords: String = appVolumePercentText(percent = appVolumePercent)
    /** Width in dp of each end of the Volume track that counts as 0% or 100%. */
    val volumeEndZone: Float = APP_VOLUME_FINGER_ZONE_DP + touchSlopPx / density.density
    /** True when the system text size is larger than 100 percent, so rows wrap. */
    val enlargedText: Boolean = density.fontScale > 1f
    /** True when the reading direction is right to left. */
    val rightToLeft: Boolean = direction == LayoutDirection.Rtl
    /** True while the memory number is being typed in. */
    var memoryEditing: Boolean by remember { mutableStateOf(false) }
    /** Choice last handed to the host, so a same-event step reads it before recomposition. */
    val latestLimit = remember { mutableStateOf(trackLevelMemoryLimit) }

    // Hands one changed memory choice to the host and keeps it for callbacks in the same event.
    fun choose(next: TrackLevelMemoryLimit) {
        latestLimit.value = next
        onChooseTrackLevelMemoryLimit(next)
    }
    // Moves the memory limit one power of two in [direction], -1 for smaller and 1 for larger.
    fun stepLimit(direction: Int) {
        /** Choice the pressed direction leads to from the latest choice, or null at a range end. */
        val target: TrackLevelMemoryLimit? = stepTrackLevelMemoryLimit(
            limit = latestLimit.value,
            larger = direction > 0,
            deviceMemoryMb = deviceMemoryMb,
        )
        if (target != null) {
            choose(target)
        }
    }
    // Leaves the row's open draft behind before another row opens its page.
    fun leaveFor(action: () -> Unit) {
        if (memoryEditing) {
            holder.commitMemoryEditing()
            memoryEditing = false
            onTrackLevelMemoryEdit(false)
        }
        action()
    }

    // What:     `SideEffect` copies every value and callback into the generated state after composition.
    // Why:      the generated props and callbacks read plain fields, and nothing writes Compose state during draw.
    SideEffect {
        latestLimit.value = trackLevelMemoryLimit
        if (page.backSpokenName.value != SETTINGS_BACK_SPOKEN_NAME) {
            page.backSpokenName.value = SETTINGS_BACK_SPOKEN_NAME
        }
        if (page.permissionsSupporting.value != PERMISSIONS_ROW_SUPPORTING_TEXT) {
            page.permissionsSupporting.value = PERMISSIONS_ROW_SUPPORTING_TEXT
        }
        if (page.licensesSupporting.value != LICENSES_ROW_SUPPORTING_TEXT) {
            page.licensesSupporting.value = LICENSES_ROW_SUPPORTING_TEXT
        }
        if (page.rows.value != rows) page.rows.value = rows
        if (page.wide.value != wide) page.wide.value = wide
        if (page.selectedIndex.value != selectedIndex) page.selectedIndex.value = selectedIndex
        if (page.licensesSelected.value != (selectedLink == SettingsLink.LICENSES)) {
            page.licensesSelected.value = selectedLink == SettingsLink.LICENSES
        }
        if (page.permissionsSelected.value != (selectedLink == SettingsLink.PERMISSIONS)) {
            page.permissionsSelected.value = selectedLink == SettingsLink.PERMISSIONS
        }
        if (page.textSizeSelected.value != (selectedLink == SettingsLink.TEXT_SIZE)) {
            page.textSizeSelected.value = selectedLink == SettingsLink.TEXT_SIZE
        }
        if (page.memorySelected.value != false) page.memorySelected.value = false
        if (page.endClearance.value != endClearance) page.endClearance.value = endClearance
        if (page.autoPlayEnabled.value != autoPlayOnSelect) page.autoPlayEnabled.value = autoPlayOnSelect
        if (page.autoPlayText.value != autoPlayText) page.autoPlayText.value = autoPlayText
        if (page.appVolumePercent.value != appVolumePercent) page.appVolumePercent.value = appVolumePercent
        if (page.volumeText.value != volumeWords) page.volumeText.value = volumeWords
        if (page.volumeSpoken.value != volumeWords) page.volumeSpoken.value = volumeWords
        if (page.volumeLeftEnd.value != volumeEndZone) page.volumeLeftEnd.value = volumeEndZone
        if (page.volumeRightEnd.value != volumeEndZone) page.volumeRightEnd.value = volumeEndZone
        if (page.volumeArrowStep.value != SETTINGS_ARROW_STEP) page.volumeArrowStep.value = SETTINGS_ARROW_STEP
        if (page.rightToLeft.value != rightToLeft) page.rightToLeft.value = rightToLeft
        if (page.enlargedText.value != enlargedText) page.enlargedText.value = enlargedText
        if (page.textSizeSummary.value != textSizeSummaryText) page.textSizeSummary.value = textSizeSummaryText
        if (page.textSizeSpoken.value != textSizeSpokenText) page.textSizeSpoken.value = textSizeSpokenText
        if (page.memoryInRow.value != true) page.memoryInRow.value = true
        if (page.memorySummary.value != memorySummaryText) page.memorySummary.value = memorySummaryText
        if (page.memoryValue.value != memoryValue) page.memoryValue.value = memoryValue
        if (page.memoryMinimum.value != 1) page.memoryMinimum.value = 1
        if (page.memoryMaximum.value != memoryMaximum) page.memoryMaximum.value = memoryMaximum
        if (page.memoryStep.value != memoryStep) page.memoryStep.value = memoryStep
        if (page.memoryUnit.value != "MB") page.memoryUnit.value = "MB"
        if (page.memorySpokenUnit.value != SETTINGS_MEMORY_SPOKEN_UNIT) {
            page.memorySpokenUnit.value = SETTINGS_MEMORY_SPOKEN_UNIT
        }
        if (page.memoryDecreaseDescription.value != decreaseDescription) {
            page.memoryDecreaseDescription.value = decreaseDescription
        }
        if (page.memoryIncreaseDescription.value != increaseDescription) {
            page.memoryIncreaseDescription.value = increaseDescription
        }
        if (page.memoryCanDecrease.value != (smallerTarget != null)) {
            page.memoryCanDecrease.value = smallerTarget != null
        }
        if (page.memoryCanIncrease.value != (largerTarget != null)) {
            page.memoryCanIncrease.value = largerTarget != null
        }
        if (page.memoryChosen.value != memoryChosen) page.memoryChosen.value = memoryChosen
        if (page.memoryTabStartsEditing.value != false) page.memoryTabStartsEditing.value = false
        if (page.keystoreNotice.value != keystoreText) page.keystoreNotice.value = keystoreText
        if (page.folderWriteNotice.value != folderNoticeText) page.folderWriteNotice.value = folderNoticeText
        if (page.folderWriteNoticeHelpUrl.value != folderNoticeUrl) {
            page.folderWriteNoticeHelpUrl.value = folderNoticeUrl
        }
        if (page.keyringWaitingLine.value != "") page.keyringWaitingLine.value = ""
        page.back.f = { if (memoryEditing) holder.cancelMemoryEditing() else onBack() }
        page.openTemplate.f = { index ->
            val kind: TemplateKind? = TemplateKind.entries.getOrNull(index)
            if (kind != null) {
                leaveFor { onOpenTemplate(kind) }
            }
        }
        page.selectTemplate.f = { index ->
            val kind: TemplateKind? = TemplateKind.entries.getOrNull(index)
            if (kind != null) {
                leaveFor { onSelectTemplate(kind) }
            }
        }
        page.openLicenses.f = { leaveFor(onOpenLicenses) }
        page.openPermissions.f = { leaveFor(onOpenPermissions) }
        page.openTextSize.f = { leaveFor(onOpenTextSize) }
        page.openMemory.f = { }
        page.toggleAutoPlay.f = { onToggleAutoPlay() }
        page.invertChanged.f = { enabled ->
            if (enabled != inversion.enabled) {
                inversion.toggle()
            }
        }
        page.volumeChanged.f = { percent -> onAppVolumeChange(percent) }
        page.volumeCommitted.f = { _ -> onAppVolumeCommit() }
        page.folderWriteNoticeLearnMore.f = { url -> onLearnMoreReadOnlyFolder(url) }
        page.memoryDecrease.f = { stepLimit(-1) }
        page.memoryIncrease.f = { stepLimit(1) }
        page.memoryEdited.f = { value ->
            choose(
                TrackLevelMemoryLimit.Chosen(
                    megabytes = clampTrackLevelMemoryLimitMb(megabytes = value, deviceMemoryMb = deviceMemoryMb),
                ),
            )
        }
        page.memoryReset.f = { choose(TrackLevelMemoryLimit.Automatic) }
        page.memoryEditingChanged.f = { editing ->
            memoryEditing = editing
            onTrackLevelMemoryEdit(editing)
        }
        // A returned row takes the keyboard on the list once its page has composed.
        /** Row the host asked the list to focus on returning from a detail page, or null. */
        val wantedRow: String? = holder.returnRow
        if (wantedRow != null) {
            holder.returnRow = null
            when (wantedRow) {
                "licenses" -> {
                    page.focusIndex.value = page.licensesIndex.value
                    page.listFocus.focus()
                }
                "permissions" -> {
                    page.focusIndex.value = page.permissionsIndex.value
                    page.listFocus.focus()
                }
                "text-size" -> {
                    page.focusIndex.value = page.sizeIndex.value
                    page.listFocus.focus()
                }
                "memory" -> {
                    page.focusIndex.value = page.memoryIndex.value
                    page.scope_SettingsPage_memoryInlineFoldState?.memoryInlineRow?.focusNumber()
                }
                else -> { }
            }
        }
    }
    // What:     `SideEffect` follows the input mode for the generated focus ring and touch scroll bar.
    // Why:      the shared Slint files draw the ring only while a keyboard is in use, and the fading touch bar on touch.
    val keyboardInUse: Boolean = inputModes.inputMode == InputMode.Keyboard
    SideEffect {
        if (Focus.ringVisible.value != keyboardInUse) Focus.ringVisible.value = keyboardInUse
        if (LastInput.touch.value != !keyboardInUse) LastInput.touch.value = !keyboardInUse
    }
    // What:     `BackHandler(enabled = memoryEditing)` restores the old memory number while it is being typed.
    // Why:      Android's system Back must not leave Settings while the number field holds the keyboard.
    BackHandler(enabled = memoryEditing) {
        holder.cancelMemoryEditing()
        memoryEditing = false
        onTrackLevelMemoryEdit(false)
    }
    // What:     `DisposableEffect` clears the host's memory typing flag when Settings leaves the screen.
    // Why:      the player's bare-key shortcuts return once the page is gone.
    DisposableEffect(page) {
        onDispose {
            if (memoryEditing) {
                memoryEditing = false
                onTrackLevelMemoryEdit(false)
            }
        }
    }
    Column(
        modifier = modifier.fillMaxSize().background(canvasColor(dark = isPlayerInDarkTheme())),
    ) {
        Box(modifier = Modifier.fillMaxWidth().windowInsetsTopHeight(WindowInsets.statusBars))
        Box(modifier = Modifier.weight(1f).fillMaxWidth().imePadding().windowInsetsPadding(WindowInsets.navigationBars)) {
            generatedScreenHost(fold = fold) {
                SettingsPage(page, Modifier.fillMaxSize())
            }
        }
    }
}

/**
 * Draws the single-column Settings page: the generated shared page over the player's settings.
 *
 * @param onBack leaves Settings for the player
 * @param onOpenTemplate opens one template's editor page
 * @param holder keeps the generated page state and the requested return row
 * @param fold the window's fold report, read from the platform unless a test supplies one
 */
@Composable
internal fun settingsPageContent(
    templateLines: Map<TemplateKind, String>,
    autoPlayOnSelect: Boolean,
    onToggleAutoPlay: () -> Unit,
    appVolumePercent: Int = FULL_APP_VOLUME_PERCENT,
    onAppVolumeChange: (Int) -> Unit = { },
    onAppVolumeCommit: () -> Unit = { },
    onBack: () -> Unit,
    onOpenTemplate: (TemplateKind) -> Unit,
    onOpenLicenses: () -> Unit,
    onOpenPermissions: () -> Unit,
    onOpenTextSize: () -> Unit = { },
    textSizes: TextSizes = TextSizes.Default,
    trackLevelMemoryLimit: TrackLevelMemoryLimit,
    deviceMemoryMb: Int,
    onChooseTrackLevelMemoryLimit: (TrackLevelMemoryLimit) -> Unit,
    onTrackLevelMemoryEdit: (Boolean) -> Unit,
    modifier: Modifier = Modifier,
    showNoKeystoreNotice: Boolean = false,
    readOnlyFolderNotice: ReadOnlyFolderNotice? = null,
    onLearnMoreReadOnlyFolder: (String) -> Unit = { },
    holder: SettingsAccess = remember { SettingsAccess() },
    fold: CreaseState = rememberCrease(),
) {
    settingsListContent(
        templateLines = templateLines,
        wide = false,
        selected = null,
        selectedLink = null,
        autoPlayOnSelect = autoPlayOnSelect,
        appVolumePercent = appVolumePercent,
        textSizes = textSizes,
        trackLevelMemoryLimit = trackLevelMemoryLimit,
        deviceMemoryMb = deviceMemoryMb,
        showNoKeystoreNotice = showNoKeystoreNotice,
        readOnlyFolderNotice = readOnlyFolderNotice,
        endClearance = 0f,
        onBack = onBack,
        onOpenTemplate = onOpenTemplate,
        onSelectTemplate = { },
        onOpenLicenses = onOpenLicenses,
        onOpenPermissions = onOpenPermissions,
        onOpenTextSize = onOpenTextSize,
        onChooseTrackLevelMemoryLimit = onChooseTrackLevelMemoryLimit,
        onTrackLevelMemoryEdit = onTrackLevelMemoryEdit,
        onToggleAutoPlay = onToggleAutoPlay,
        onAppVolumeChange = onAppVolumeChange,
        onAppVolumeCommit = onAppVolumeCommit,
        onLearnMoreReadOnlyFolder = onLearnMoreReadOnlyFolder,
        holder = holder,
        fold = fold,
        modifier = modifier,
    )
}

// What:     `@Composable internal fun settingsWidePage(...)` draws the wide Settings page.
// Why:      the generated list stands in the left pane beside the editor or page in the right one, with the two pane
//           titles and reading order TalkBack expects.
/**
 * Draws the wide Settings page: the generated list pane, then the editor pane that [editor] draws.
 * [creaseWidthPx] is null when the device has no crease, so the panes follow the stock ratio and text is not kept
 * out of the center; otherwise each pane is half of the window and text keeps the crease band clear.
 */
@Composable
internal fun settingsWidePage(
    templateLines: Map<TemplateKind, String>,
    selected: TemplateKind?,
    onSelect: (TemplateKind) -> Unit,
    autoPlayOnSelect: Boolean,
    onToggleAutoPlay: () -> Unit,
    appVolumePercent: Int = FULL_APP_VOLUME_PERCENT,
    onAppVolumeChange: (Int) -> Unit = { },
    onAppVolumeCommit: () -> Unit = { },
    onOpenLicenses: () -> Unit,
    onOpenPermissions: () -> Unit,
    onOpenTextSize: () -> Unit = { },
    textSizes: TextSizes = TextSizes.Default,
    onBack: () -> Unit,
    creaseWidthPx: Float?,
    editor: @Composable (kind: TemplateKind?, link: SettingsLink?, startInset: Dp) -> Unit,
    trackLevelMemoryLimit: TrackLevelMemoryLimit,
    deviceMemoryMb: Int,
    onChooseTrackLevelMemoryLimit: (TrackLevelMemoryLimit) -> Unit,
    onTrackLevelMemoryEdit: (Boolean) -> Unit,
    modifier: Modifier = Modifier,
    showNoKeystoreNotice: Boolean = false,
    readOnlyFolderNotice: ReadOnlyFolderNotice? = null,
    onLearnMoreReadOnlyFolder: (String) -> Unit = { },
    selectedLink: SettingsLink? = null,
    holder: SettingsAccess = remember { SettingsAccess() },
    fold: CreaseState = rememberCrease(),
) {
    /** Canvas colour shared by both panes and the list. */
    val canvas: Color = canvasColor(dark = isPlayerInDarkTheme())
    /** Physical pixels per dp of the current display, which converts the physical clearance to dp. */
    val density: Float = LocalDensity.current.density
    BoxWithConstraints(modifier = modifier.fillMaxSize().background(canvas)) {
        /** Pane widths in pixels and the crease clearance of each pane for this window. */
        val split: SettingsPaneSplit = settingsPaneSplit(
            creasePresent = creaseWidthPx != null,
            windowWidthPx = constraints.maxWidth,
            creaseWidthPx = creaseWidthPx ?: 0f,
            density = density,
        )
        // What:     `LaunchedEffect(split)` logs the pane widths whenever the split changes.
        // Why:      the pane widths are layout decisions a screenshot cannot show when both panes share the canvas.
        LaunchedEffect(split) {
            Log.i(
                SETTINGS_LOG_TAG,
                "wide split window=${constraints.maxWidth}px list=${split.listWidthPx}px " +
                    "editor=${split.editorWidthPx}px crease=${creaseWidthPx != null} density=$density " +
                    "listEndExtra=${split.listTextEndExtraDp}dp editorStartExtra=${split.editorTextStartExtraDp}dp",
            )
        }
        /** Distance row text keeps from the pane's end edge beside an upright fold. */
        val endClearance: Float = if (creaseWidthPx == null) {
            0f
        } else {
            creaseHalfClearanceDp(creaseWidthPx = creaseWidthPx, density = density)
        }
        settingsPaneRow(
            listWidthPx = split.listWidthPx,
            list = {
                settingsListContent(
                    templateLines = templateLines,
                    wide = true,
                    selected = selected,
                    selectedLink = selectedLink,
                    autoPlayOnSelect = autoPlayOnSelect,
                    appVolumePercent = appVolumePercent,
                    textSizes = textSizes,
                    trackLevelMemoryLimit = trackLevelMemoryLimit,
                    deviceMemoryMb = deviceMemoryMb,
                    showNoKeystoreNotice = showNoKeystoreNotice,
                    readOnlyFolderNotice = readOnlyFolderNotice,
                    endClearance = endClearance,
                    onBack = onBack,
                    onOpenTemplate = onSelect,
                    onSelectTemplate = onSelect,
                    onOpenLicenses = onOpenLicenses,
                    onOpenPermissions = onOpenPermissions,
                    onOpenTextSize = onOpenTextSize,
                    onChooseTrackLevelMemoryLimit = onChooseTrackLevelMemoryLimit,
                    onTrackLevelMemoryEdit = onTrackLevelMemoryEdit,
                    onToggleAutoPlay = onToggleAutoPlay,
                    onAppVolumeChange = onAppVolumeChange,
                    onAppVolumeCommit = onAppVolumeCommit,
                    onLearnMoreReadOnlyFolder = onLearnMoreReadOnlyFolder,
                    holder = holder,
                    fold = fold,
                    modifier = Modifier.fillMaxSize(),
                )
            },
            editor = {
                // What:     `Crossfade` fades the old editor out while the new one fades in, with no slide.
                // Why:      the stock two-pane Settings cross-fades its right pane when a left row is chosen.
                Crossfade(
                    targetState = selected to selectedLink,
                    modifier = Modifier.fillMaxSize(),
                    animationSpec = tween(durationMillis = SETTINGS_PANE_FADE_MILLIS),
                    label = "settingsEditorPane",
                ) { (kind, link) -> editor(kind, link, split.editorTextStartExtraDp.dp) }
            },
        )
    }
}

// What:     `@Composable private fun settingsPaneRow(...)` places two panes side by side at exact pixel widths.
// Why:      the panes must be exactly the widths the split rule gives, and converting through dp could drift a pixel.
/** Lays out the list pane [listWidthPx] wide and the editor pane across the rest of the width, both full height. */
@Composable
private fun settingsPaneRow(listWidthPx: Int, list: @Composable () -> Unit, editor: @Composable () -> Unit) {
    Layout(
        content = {
            // The pane titles name each pane for assistive technology and show up as nodes with the pane's bounds.
            // Each pane is also one traversal group: the whole left half is read before the whole right half.
            Box(
                modifier = Modifier.semantics {
                    paneTitle = "Settings list"
                    isTraversalGroup = true
                    traversalIndex = UNFOLDED_SETTINGS_LIST_TRAVERSAL_INDEX
                },
            ) { list() }
            Box(
                modifier = Modifier.semantics {
                    paneTitle = "Settings editor"
                    isTraversalGroup = true
                    traversalIndex = UNFOLDED_SETTINGS_EDITOR_TRAVERSAL_INDEX
                },
            ) { editor() }
        },
        modifier = Modifier.fillMaxSize(),
    ) { measurables, constraints ->
        /** Full width the row fills. */
        val width: Int = constraints.maxWidth
        /** Full height the row fills. */
        val height: Int = constraints.maxHeight
        /** Left pane measured at its exact width. */
        val listPlaceable = measurables[0].measure(Constraints.fixed(listWidthPx, height))
        /** Right pane measured across the rest of the width. */
        val editorPlaceable = measurables[1].measure(Constraints.fixed(width - listWidthPx, height))
        layout(width, height) {
            listPlaceable.place(0, 0)
            editorPlaceable.place(listWidthPx, 0)
        }
    }
}

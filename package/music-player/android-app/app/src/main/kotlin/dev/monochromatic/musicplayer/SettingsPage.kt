// What:     `package dev.monochromatic.musicplayer` places the Settings page beside the other player composables.
// Why:      The page is a stateless composable the host screen calls without reaching into MainActivity.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer

// What:     Imports from `core` bring in the template kinds, the stock layout numbers and the pane split rule.
// Why:      Each row opens or selects one template kind, and every number comes from the unit-tested pure rules.
//
// In TS you'd write (pseudocode):
// ```ts
// import { TemplateKind } from "core/TemplateEditorState";
// import { settingsRowRadii, settingsPaneSplit } from "core/SettingsLayout";
// ```
import dev.monochromatic.musicplayer.core.KEYSTORE_NOTICE_NO_KEYSTORE_TEXT
// What:     `import dev.monochromatic.musicplayer.core.PERMISSIONS_ROW_SUPPORTING_TEXT` brings in the words under the
//           Permissions row, from this project.
// Why:      The row in About shows them.
//
// In TS you'd write (pseudocode):
// ```ts
// import { PERMISSIONS_ROW_SUPPORTING_TEXT } from "./core/PermissionsModel";
// ```
import dev.monochromatic.musicplayer.core.PERMISSIONS_ROW_SUPPORTING_TEXT

// What:     `import dev.monochromatic.musicplayer.core.PERMISSIONS_TITLE` brings in the title of the Permissions row,
//           from this project.
// Why:      The row and its page share it.
//
// In TS you'd write (pseudocode):
// ```ts
// import { PERMISSIONS_TITLE } from "./core/PermissionsModel";
// ```
import dev.monochromatic.musicplayer.core.PERMISSIONS_TITLE
import dev.monochromatic.musicplayer.core.LICENSES_ROW_SUPPORTING_TEXT
import dev.monochromatic.musicplayer.core.LICENSES_TITLE
import dev.monochromatic.musicplayer.core.ReadOnlyFolderNotice
import dev.monochromatic.musicplayer.core.SETTINGS_GROUP_RADIUS_DP
import dev.monochromatic.musicplayer.core.SETTINGS_ICON_CIRCLE_DP
import dev.monochromatic.musicplayer.core.SETTINGS_PANE_FADE_MILLIS
import dev.monochromatic.musicplayer.core.autoPlayOnSelectSupportingText
// What:     `import dev.monochromatic.musicplayer.core.FULL_APP_VOLUME_PERCENT` names the slider's default value.
// Why:      Settings shows 100% before any saved value and the test callers omit the new parameter.
//
// In TS you'd write (pseudocode):
// ```ts
// import { FULL_APP_VOLUME_PERCENT } from "./core/AppVolume";
// ```
import dev.monochromatic.musicplayer.core.FULL_APP_VOLUME_PERCENT
import dev.monochromatic.musicplayer.core.SETTINGS_ICON_GLYPH_DP
import dev.monochromatic.musicplayer.core.SETTINGS_ICON_TITLE_GAP_DP
import dev.monochromatic.musicplayer.core.SETTINGS_PAGE_MARGIN_DP
import dev.monochromatic.musicplayer.core.SETTINGS_ROW_GAP_DP
import dev.monochromatic.musicplayer.core.SETTINGS_ROW_HEIGHT_DP
import dev.monochromatic.musicplayer.core.SETTINGS_ROW_INNER_PADDING_DP
import dev.monochromatic.musicplayer.core.SettingsPaneSplit
import dev.monochromatic.musicplayer.core.TRACK_LEVEL_MEMORY_GROUP_HEADING
import dev.monochromatic.musicplayer.core.TRACK_LEVEL_MEMORY_SETTING_TITLE
import dev.monochromatic.musicplayer.core.TEXT_SIZE_TITLE
import dev.monochromatic.musicplayer.core.TextSizes
import dev.monochromatic.musicplayer.core.TrackLevelMemoryLimit
import dev.monochromatic.musicplayer.core.SettingsRowRadii
import dev.monochromatic.musicplayer.core.TemplateKind
import dev.monochromatic.musicplayer.core.textSizeSpokenSummary
import dev.monochromatic.musicplayer.core.textSizeSummary
import dev.monochromatic.musicplayer.core.trackLevelMemorySupportingLine

// What:     `import dev.monochromatic.musicplayer.core.TabletopRowHop` names the strip the form opens at the band.
// Why:      Each heading and row is drawn under that strip, and takes it back out of the bounds it reports (E3).
//
// In TS you'd write (pseudocode):
// ```ts
// import type { TabletopRowHop } from "dev.monochromatic.musicplayer/core/TabletopRowHop";
// ```
import dev.monochromatic.musicplayer.core.TabletopBand
import dev.monochromatic.musicplayer.core.TabletopRowHop
import dev.monochromatic.musicplayer.core.settingsPaneSplit
import dev.monochromatic.musicplayer.core.settingsRowRadii

// What:     Imports from `androidx.compose.foundation` bring in backgrounds, clicks, scrolling and insets.
// Why:      The page scrolls its rows, keeps them clear of the navigation bar, and marks each row as a tappable button.
//
// In TS you'd write (pseudocode):
// ```ts
// import { clickable, verticalScroll } from "compose/foundation";
// ```
import android.util.Log
import androidx.compose.animation.Crossfade
import androidx.compose.animation.core.tween
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.defaultMinSize
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
// What:     `import androidx.compose.foundation.layout.imePadding` lifts the scrolling list above the keyboard.
// Why:      A focused field in Settings must stay clear of the software keyboard while it is being edited.
//
// In TS you'd write (pseudocode):
// ```ts
// import { imePadding } from "compose/foundation/layout";
// ```
import androidx.compose.foundation.layout.imePadding
import androidx.compose.foundation.layout.navigationBars
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.statusBars
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.windowInsetsPadding
import androidx.compose.foundation.layout.windowInsetsTopHeight
import androidx.compose.foundation.selection.toggleable
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll

// What:     Imports from `androidx.compose.material3` and `androidx.compose.ui` bring in the text, icon, colour,
//           clipping, alignment, layout and semantics the page uses.
// Why:      The page draws its own header and rows from the theme roles, and each row announces as a button.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Icon, MaterialTheme, Text } from "material3";
// import { Modifier, Role, heading } from "compose/ui";
// ```
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Switch
import androidx.compose.material3.SwitchColors
import androidx.compose.material3.SwitchDefaults
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect

// What:     `import androidx.compose.runtime.SideEffect` runs a block after every successful composition.
// Why:      The form forgets the bounds of any child it no longer draws after composing, never during it (E3).
//
// In TS you'd write (pseudocode):
// ```ts
// useEffect(() => retain(children), [children]);
// ```
import androidx.compose.runtime.SideEffect

// What:     `import androidx.compose.runtime.derivedStateOf` keeps a value that is recomputed only when its
//           inputs change.
// Why:      A scroll changes the form's layout on every frame, and only a changed hinge strip may recompose it (E3).
//
// In TS you'd write (pseudocode):
// ```ts
// const hop = computed(() => textHop.hop(band));
// ```
import androidx.compose.runtime.derivedStateOf

// What:     `import androidx.compose.runtime.getValue` lets a value be read through `by`.
// Why:      The hinge strip is read as a plain value while it is held as state (E3).
//
// In TS you'd write (pseudocode):
// ```ts
// const hop = hopState.value;
// ```
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.layout.Layout
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.heading
// What:     `import androidx.compose.ui.semantics.isTraversalGroup` marks one pane as a group Android traverses whole.
// Why:      The wide Settings page reads the whole left list before it moves to the right pane.
//
// In TS you'd write (pseudocode):
// ```ts
// import { isTraversalGroup } from "compose/ui/semantics";
// ```
import androidx.compose.ui.semantics.isTraversalGroup
import androidx.compose.ui.semantics.paneTitle
import androidx.compose.ui.semantics.selected
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.stateDescription
// What:     `import androidx.compose.ui.semantics.traversalIndex` is the reading-order number of a pane.
// Why:      The list pane takes the lower number and the editor pane the higher one, whatever their bounds.
//
// In TS you'd write (pseudocode):
// ```ts
// import { traversalIndex } from "compose/ui/semantics";
// ```
import androidx.compose.ui.semantics.traversalIndex
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.Constraints
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp

// What:     `private const val SETTINGS_LOG_TAG: String = "SettingsPage"` names the log source of this page.
// Why:      The wide page logs its pane split under one tag so the layout decisions can be found in logcat.
//
// In TS you'd write (pseudocode):
// ```ts
// const SETTINGS_LOG_TAG = "SettingsPage";
// ```
/** Log tag of the Settings page. */
private const val SETTINGS_LOG_TAG: String = "SettingsPage"

/** Test tag of the settings-only no-keystore line. */
internal const val SETTINGS_KEYSTORE_NOTICE_TAG: String = "settings-keystore-notice"

/** Test tag of the warning glyph inside the settings-only no-keystore line. */
internal const val SETTINGS_KEYSTORE_NOTICE_ICON_TAG: String = "settings-keystore-notice-icon"

// What:     `internal val SETTINGS_HEADER_HEIGHT: Dp = 64.dp` is the height of the static top bar.
// Why:      The measured stock top bar is 64 dp, with no divider below it; the editor pane's title row matches it.
//
// In TS you'd write (pseudocode):
// ```ts
// const SETTINGS_HEADER_HEIGHT = 64;
// ```
/** Height of the static top bar that holds the Back button and the page title. */
internal val SETTINGS_HEADER_HEIGHT: Dp = 64.dp

// What:     `internal val DESTINATION_SIDE_INSET: Dp = 16.dp` is the inset between a detail page edge and its text.
// Why:      every detail page's header, rows and fields start at the same inset, and Settings shares it.
//
// In TS you'd write (pseudocode):
// ```ts
// const DESTINATION_SIDE_INSET = 16;
// ```
/** Horizontal inset between a detail page edge and its text, fields and headings. */
internal val DESTINATION_SIDE_INSET: Dp = 16.dp

// What:     `private val SETTINGS_BACK_SIZE: Dp = 56.dp` is the diameter of the round Back button.
// Why:      The measured stock Back circle is 56 dp, which is also larger than the 48 dp minimum touch target.
//
// In TS you'd write (pseudocode):
// ```ts
// const SETTINGS_BACK_SIZE = 56;
// ```
/** Diameter of the round Back button, which also bounds its press indication. */
private val SETTINGS_BACK_SIZE: Dp = 56.dp

// What:     `private val SETTINGS_TITLE_GAP: Dp = 24.dp` is the space between the Back circle and the page title.
// Why:      Places the title text origin at 96 dp from the page edge, which matches the measured title start
//           on the inner panel.
//
// In TS you'd write (pseudocode):
// ```ts
// const SETTINGS_TITLE_GAP = 24;
// ```
/** Space between the right edge of the Back button and the start of the page title. */
private val SETTINGS_TITLE_GAP: Dp = 24.dp

// What:     `private val SETTINGS_HEADING_INSET: Dp = 24.dp` is the inset of a section heading from the page edge.
// Why:      Stock Settings starts section headings 24 dp from the edge, which is 8 dp to the left of the card edge.
//
// In TS you'd write (pseudocode):
// ```ts
// const SETTINGS_HEADING_INSET = 24;
// ```
/** Distance from the page edge to the start of a section heading. */
private val SETTINGS_HEADING_INSET: Dp = 24.dp

// What:     `private val SETTINGS_HEADING_TOP: Dp = 16.dp` is the space above a section heading.
// Why:      Stock Settings puts 16 dp above each heading, so the heading reads as the start of its group.
//
// In TS you'd write (pseudocode):
// ```ts
// const SETTINGS_HEADING_TOP = 16;
// ```
/** Space above a section heading. */
private val SETTINGS_HEADING_TOP: Dp = 16.dp

// What:     `private val SETTINGS_HEADING_BOTTOM: Dp = 8.dp` is the space between a section heading and its rows.
// Why:      Stock Settings keeps the heading close to the first row it names.
//
// In TS you'd write (pseudocode):
// ```ts
// const SETTINGS_HEADING_BOTTOM = 8;
// ```
/** Space between a section heading and the first row under it. */
private val SETTINGS_HEADING_BOTTOM: Dp = 8.dp

// What:     `private val SETTINGS_ROW_VERTICAL_INSET: Dp = 12.dp` is the space above and below a row's two text lines.
// Why:      The two lines together are about 44 dp, so 12 dp above and below keeps the text off the row edges when
//           the text grows.
//
// In TS you'd write (pseudocode):
// ```ts
// const SETTINGS_ROW_VERTICAL_INSET = 12;
// ```
/** Vertical inset above and below the two text lines of a row. */
internal val SETTINGS_ROW_VERTICAL_INSET: Dp = 12.dp

// What:     `internal const val AUTO_PLAY_ON_SELECT_TITLE: String = "Auto-play on select"` is the switch row's title.
// Why:      The title is the row's spoken label, so tests and the row share one text.
//
// In TS you'd write (pseudocode):
// ```ts
// const AUTO_PLAY_ON_SELECT_TITLE = "Auto-play on select";
// ```
/** Title of the Auto-play on select row, which TalkBack reads as the switch's label. */
internal const val AUTO_PLAY_ON_SELECT_TITLE: String = "Auto-play on select"

// What:     `internal const val AUTO_PLAY_SWITCH_TAG: String = "auto-play-switch"` names the drawn switch for tests.
// Why:      The row owns the toggle and merges its children into one node, so a test finds the drawn switch by this
//           tag in the unmerged tree to see whether it sits beside or under the text.
//
// In TS you'd write (pseudocode):
// ```ts
// const AUTO_PLAY_SWITCH_TAG = "auto-play-switch";
// ```
/** Test tag of the drawn switch of the Auto-play on select row. */
internal const val AUTO_PLAY_SWITCH_TAG: String = "auto-play-switch"

// What:     `private val SETTINGS_SWITCH_GAP: Dp = 16.dp` is the space between the row text and the trailing switch.
// Why:      Material switch rows keep 16 dp between the text column and the 52 dp switch.
//
// In TS you'd write (pseudocode):
// ```ts
// const SETTINGS_SWITCH_GAP = 16;
// ```
/** Space between the end of the text column and the switch. */
private val SETTINGS_SWITCH_GAP: Dp = 16.dp

// What:     `private const val SETTINGS_SWITCH_SUPPORTING_LINES: Int = 2` bounds the supporting text of a switch row.
// Why:      The text fits one line on the 443 dp cover; in the narrow list pane of the unfolded screen it wraps to a
//           second line, which grows the row like a larger text size does, instead of cutting the meaning off.
//
// In TS you'd write (pseudocode):
// ```ts
// const SETTINGS_SWITCH_SUPPORTING_LINES = 2;
// ```
/** Most lines the supporting text of a switch row takes before it is cut with an ellipsis. */
private const val SETTINGS_SWITCH_SUPPORTING_LINES: Int = 2

// What:     `private const val SETTINGS_SWITCH_TITLE_LINES: Int = 2` bounds the title of a switch row.
// Why:      A template row title is one line, but "Auto-play on select" wraps in a narrow list pane, and a cut title
//           would hide the name of the setting.
//
// In TS you'd write (pseudocode):
// ```ts
// const SETTINGS_SWITCH_TITLE_LINES = 2;
// ```
/** Most lines the title of a switch row takes before it is cut with an ellipsis. */
private const val SETTINGS_SWITCH_TITLE_LINES: Int = 2

// What:     `private val SETTINGS_SWITCH_STACK_BELOW: Dp = 300.dp` is the row width under which the switch moves under
//           the text.
// Why:      Beside the text the switch leaves the text column 148 dp less than the row; the list pane of the unfolded
//           screen is about 213 dp wide, which would leave the title no room. Below this width the switch sits under
//           the supporting text instead, so the text keeps the row's width.
//
// In TS you'd write (pseudocode):
// ```ts
// const SETTINGS_SWITCH_STACK_BELOW = 300;
// ```
/** Row width below which the switch is placed under the text instead of after it. */
private val SETTINGS_SWITCH_STACK_BELOW: Dp = 300.dp

// What:     `internal val SETTINGS_ROW_TEXT_FOLLOWING_GAP: Dp = 8.dp` is the space between a row's text and what
//           follows it under the text.
// Why:      A stacked switch needs the same breathing room as the heading has below its label, and the memory
//           row's control keeps that same distance from its supporting line.
//
// In TS you'd write (pseudocode):
// ```ts
// const SETTINGS_ROW_TEXT_FOLLOWING_GAP = 8;
// ```
/** Space between a row's text and a control that sits under it. */
internal val SETTINGS_ROW_TEXT_FOLLOWING_GAP: Dp = 8.dp

// What:     `internal enum class SettingsLink` is a closed set of the pages that a link row of the list opens.
// Why:      The wide page must know which of them fills the right pane when no template does.
//
// In TS you'd write (pseudocode):
// ```ts
// type SettingsLink = "LICENSES" | "PERMISSIONS";
// ```
/** A page reached from a link row of the Settings list. */
internal enum class SettingsLink {
    /** The Licenses page. */
    LICENSES,

    /** The Permissions page. */
    PERMISSIONS,

    /** The Text size page. */
    TEXT_SIZE,

    /** The Memory for track levels page. */
    MEMORY,
}

// What:     `internal fun settingsPageContent(...)` draws the single-column Settings page.
// Why:      On a window narrower than the player's two-pane width, the page lists each template with the line it
//           yields, and a tap opens that template's editor page.
//
// In TS you'd write (pseudocode):
// ```ts
// function SettingsPage(props: { templateLines: Record<TemplateKind, string>; onBack(): void;
//   onOpenTemplate(kind: TemplateKind): void; modifier?: Modifier }): UIElement;
// ```
/**
 * Draws the Settings page as a static header and the Templates rows on the player's canvas color,
 * full width with a 16 dp margin and no maximum width.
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
    onOpenMemory: () -> Unit = { },
    modifier: Modifier = Modifier,
    showNoKeystoreNotice: Boolean = false,
    readOnlyFolderNotice: ReadOnlyFolderNotice? = null,
    onLearnMoreReadOnlyFolder: (String) -> Unit = { },
) {
    settingsListPane(
        templateLines = templateLines,
        selected = null,
        onChoose = onOpenTemplate,
        autoPlayOnSelect = autoPlayOnSelect,
        onToggleAutoPlay = onToggleAutoPlay,
        appVolumePercent = appVolumePercent,
        onAppVolumeChange = onAppVolumeChange,
        onAppVolumeCommit = onAppVolumeCommit,
        onOpenLicenses = onOpenLicenses,
        onOpenPermissions = onOpenPermissions,
        onOpenTextSize = onOpenTextSize,
        textSizes = textSizes,
        onBack = onBack,
        trackLevelMemoryLimit = trackLevelMemoryLimit,
        deviceMemoryMb = deviceMemoryMb,
        onOpenMemory = onOpenMemory,
        textEndExtra = 0.dp,
        showNoKeystoreNotice = showNoKeystoreNotice,
        readOnlyFolderNotice = readOnlyFolderNotice,
        onLearnMoreReadOnlyFolder = onLearnMoreReadOnlyFolder,
        modifier = modifier.fillMaxSize().background(canvasColor(dark = isPlayerInDarkTheme())),
    )
}

// What:     `internal fun settingsWidePage(...)` draws the two-pane Settings page for the unfolded screen.
// Why:      D110 splits the window into the list on the left and the selected template's editor on the right, so a
//           tap on a row selects it without leaving the page.
//
// In TS you'd write (pseudocode):
// ```ts
// function SettingsWidePage(props: { templateLines; selected: TemplateKind; onSelect(kind): void; onBack(): void;
//   creaseWidthPx: number | null; editor(startInset: number): UIElement }): UIElement;
// ```
/**
 * Draws the wide Settings page: the list pane, then the editor pane that [editor] draws.
 * [creaseWidthPx] is null when the device has no crease, so the panes follow the stock ratio and text is not kept
 * out of the center; otherwise each pane is half of the window and text keeps the crease band clear.
 * [editor] receives the template to show and the extra start inset in dp that its text needs beside the center,
 * and the page cross-fades between editors when the selection changes.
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
    onOpenMemory: () -> Unit = { },
    modifier: Modifier = Modifier,
    showNoKeystoreNotice: Boolean = false,
    readOnlyFolderNotice: ReadOnlyFolderNotice? = null,
    onLearnMoreReadOnlyFolder: (String) -> Unit = { },
    selectedLink: SettingsLink? = null,
) {
    /** Canvas color shared by both panes and the list. */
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
        // Why:      The pane widths are layout decisions that a screenshot cannot show when both panes share the
        //           canvas color, so the log is the record of what the page placed.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // useEffect(() => console.info("settings wide split", split), [split]);
        // ```
        LaunchedEffect(split) {
            Log.i(
                SETTINGS_LOG_TAG,
                "wide split window=${constraints.maxWidth}px list=${split.listWidthPx}px " +
                    "editor=${split.editorWidthPx}px crease=${creaseWidthPx != null} density=$density " +
                    "listEndExtra=${split.listTextEndExtraDp}dp editorStartExtra=${split.editorTextStartExtraDp}dp",
            )
        }
        settingsPaneRow(
            listWidthPx = split.listWidthPx,
            list = {
                settingsListPane(
                    templateLines = templateLines,
                    selected = selected,
                    licensesSelected = selectedLink == SettingsLink.LICENSES,
                    permissionsSelected = selectedLink == SettingsLink.PERMISSIONS,
                    textSizeSelected = selectedLink == SettingsLink.TEXT_SIZE,
                    memorySelected = selectedLink == SettingsLink.MEMORY,
                    onChoose = onSelect,
                    autoPlayOnSelect = autoPlayOnSelect,
                    onToggleAutoPlay = onToggleAutoPlay,
                    appVolumePercent = appVolumePercent,
                    onAppVolumeChange = onAppVolumeChange,
                    onAppVolumeCommit = onAppVolumeCommit,
                    onOpenLicenses = onOpenLicenses,
                    onOpenPermissions = onOpenPermissions,
                    onOpenTextSize = onOpenTextSize,
                    textSizes = textSizes,
                    onBack = onBack,
                    trackLevelMemoryLimit = trackLevelMemoryLimit,
                    deviceMemoryMb = deviceMemoryMb,
                    onOpenMemory = onOpenMemory,
                    textEndExtra = split.listTextEndExtraDp.dp,
                    showNoKeystoreNotice = showNoKeystoreNotice,
                    readOnlyFolderNotice = readOnlyFolderNotice,
                    onLearnMoreReadOnlyFolder = onLearnMoreReadOnlyFolder,
                    modifier = Modifier.fillMaxSize(),
                )
            },
            editor = {
                // What:     `Crossfade` fades the old editor out while the new one fades in, with no slide.
                // Why:      The stock two-pane Settings cross-fades its right pane when a left row is chosen, and the
                //           animation scale in the system settings stretches or removes the fade.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // <CrossFade key={[selected, selectedLink]} durationMs={150}>{editor(...)}</CrossFade>
                // ```
                // `to` makes a pair of the two values, so a change from one linked page to another fades too.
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
// Why:      The panes must be exactly the widths the split rule gives, and converting through dp could drift a pixel.
//
// In TS you'd write (pseudocode):
// ```ts
// function PaneRow(props: { listWidthPx: number; list(): UIElement; editor(): UIElement }): UIElement;
// ```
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

// What:     `@Composable private fun settingsListPane(...)` draws the header and the list of template rows.
// Why:      The single page and the wide page's left pane show the same header and rows, so one function serves both.
//
// In TS you'd write (pseudocode):
// ```ts
// function ListPane(props: { templateLines; selected: TemplateKind | null; onChoose(kind): void;
//   onBack(): void; textEndExtra: number; modifier?: Modifier }): UIElement;
// ```
/**
 * Draws the status bar spacer, the header and the scrolling Templates, Playback, Appearance and About groups.
 * [selected] is the chosen row in the wide form and null in the single form;
 * [autoPlayOnSelect] and [onToggleAutoPlay] drive the Playback group's switch row, which toggles in place and never
 * changes [selected] (D129);
 * [textEndExtra] is the extra end inset that keeps row text clear of the crease.
 */
@Composable
private fun settingsListPane(
    templateLines: Map<TemplateKind, String>,
    selected: TemplateKind?,
    licensesSelected: Boolean? = null,
    permissionsSelected: Boolean? = null,
    textSizeSelected: Boolean? = null,
    memorySelected: Boolean? = null,
    onChoose: (TemplateKind) -> Unit,
    autoPlayOnSelect: Boolean,
    onToggleAutoPlay: () -> Unit,
    appVolumePercent: Int,
    onAppVolumeChange: (Int) -> Unit,
    onAppVolumeCommit: () -> Unit,
    onOpenLicenses: () -> Unit,
    onOpenPermissions: () -> Unit,
    onOpenTextSize: () -> Unit = { },
    textSizes: TextSizes = TextSizes.Default,
    onBack: () -> Unit,
    trackLevelMemoryLimit: TrackLevelMemoryLimit,
    deviceMemoryMb: Int,
    onOpenMemory: () -> Unit = { },
    textEndExtra: Dp,
    showNoKeystoreNotice: Boolean = false,
    readOnlyFolderNotice: ReadOnlyFolderNotice? = null,
    onLearnMoreReadOnlyFolder: (String) -> Unit = { },
    modifier: Modifier = Modifier,
) {
    Column(modifier = modifier) {
        // What:     `Box` with `windowInsetsTopHeight` is an empty block as tall as the status bar.
        // Why:      The page draws edge to edge, so its header starts below the clock and icons.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // <div style={{ height: 'env(safe-area-inset-top)' }}/>
        // ```
        Box(modifier = Modifier.fillMaxWidth().windowInsetsTopHeight(WindowInsets.statusBars))
        settingsHeader(title = "Settings", backDescription = "Back to player", onBack = onBack)
        // What:     `verticalScroll` lets the rows move when text is large, and the navigation-bar inset keeps the
        //           last row clear of the system bar.
        // Why:      Larger text grows the rows, so the list must scroll rather than clip.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // <div style={{ flex: 1, overflowY: 'auto', paddingBottom: 'env(safe-area-inset-bottom)' }}>{rows}</div>
        // ```
        Column(
            modifier = Modifier.weight(1f).fillMaxWidth().imePadding().verticalScroll(rememberScrollState())
                .windowInsetsPadding(WindowInsets.navigationBars),
        ) {
            // What:     The scrolling form keeps every row's text off the hinge band of tabletop posture (E3).
            // Why:      Its headings and its rows are the children the strip moves, and each row reports the text
            //           of its
            //           own title and supporting line, so the band is measured against glyphs and not against a box.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const textHop = useMemo(() => new TabletopChildHop(), []);
            // const hop = useDerived(() => textHop.hop(band));
            // ```
            /** Hinge band of tabletop posture in window pixels, or null when the window is not half-opened (E3). */
            val tabletopBand: TabletopBand? = LocalTabletopBand.current
            /** Where the form's own texts laid out, and the strip it opens at the hinge band (E3). */
            val textHop = remember { TabletopChildHop() }
            /** The strip this form opens, from the text of every heading and row it has laid out. */
            val hop: TabletopRowHop by remember(textHop, tabletopBand) {
                derivedStateOf { textHop.hop(band = tabletopBand) }
            }
            // What:     The children are numbered across the whole form, headings and rows alike (E3).
            // Why:      The strip goes before one child and every child after it follows, so one number space
            //           covers the
            //           three groups rather than restarting in each of them.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const templatesHeading = 0; const templateAt = (i) => 1 + i;
            // const playbackHeading = 1 + templateCount; const playbackRow = playbackHeading + 1;
            // const aboutHeading = playbackRow + 1; const aboutRow = aboutHeading + 1;
            // ```
            /** Child index of the optional read-only folder line, or null when it is absent. */
            val readOnlyFolderChild: Int? = if (readOnlyFolderNotice != null) 0 else null
            /** Child index of the optional settings-only no-keystore line, or null when it is absent. */
            val keystoreNoticeChild: Int? = if (showNoKeystoreNotice) {
                if (readOnlyFolderChild != null) 1 else 0
            } else {
                null
            }
            /** Child index where the Templates heading sits, after any optional notice line. */
            val templatesHeadingChild: Int = if (readOnlyFolderChild != null && keystoreNoticeChild != null) {
                2
            } else if (readOnlyFolderChild != null || keystoreNoticeChild != null) {
                1
            } else {
                0
            }
            /** Child index of the row of one template, which follows the Templates heading. */
            val templateChildAt: (Int) -> Int = { index -> templatesHeadingChild + 1 + index }
            /** Child index of the Playback heading, which follows the last template row. */
            val playbackHeadingChild: Int = templateChildAt(TemplateKind.entries.size - 1) + 1
            /** Child index of the Auto-play on select row, which follows the Playback heading. */
            val playbackRowChild: Int = playbackHeadingChild + 1
            /** Child index of the Volume row, which follows Auto-play on select in the Playback group. */
            val volumeRowChild: Int = playbackRowChild + 1
            /** Hinge clearance index for the Appearance heading after Playback. */
            val appearanceHeadingChild: Int = volumeRowChild + 1
            /** Hinge clearance index of the Invert theme row. */
            val appearanceRowChild: Int = appearanceHeadingChild + 1
            /** Hinge clearance index of the Text size row after Invert theme. */
            val textSizeRowChild: Int = appearanceRowChild + 1
            /** Hinge clearance index of the Memory heading following Appearance. */
            val memoryHeadingChild: Int = textSizeRowChild + 1
            /** Child index of the Memory for track levels row, which follows the Memory heading. */
            val memoryRowChild: Int = memoryHeadingChild + 1
            /** Hinge clearance index of the About heading following Memory. */
            val aboutHeadingChild: Int = memoryRowChild + 1
            /** Child index of the Permissions row, which follows the About heading. */
            val permissionsRowChild: Int = aboutHeadingChild + 1
            /** Child index of the Licenses row, the last child of the form. */
            val aboutRowChild: Int = permissionsRowChild + 1
            SideEffect {
                textHop.retain(children = (0..aboutRowChild).toSet())
            }
            if (readOnlyFolderChild != null && readOnlyFolderNotice != null) {
                Box(modifier = Modifier.tabletopRowOffset(child = readOnlyFolderChild, hop = hop)) {
                    settingsReadOnlyFolderNoticeRow(
                        notice = readOnlyFolderNotice,
                        onLearnMore = onLearnMoreReadOnlyFolder,
                        textBounds = Modifier.tabletopChildBounds(
                            child = readOnlyFolderChild,
                            hop = textHop,
                            drawnUnder = hop,
                        ),
                    )
                }
            }
            if (keystoreNoticeChild != null) {
                Box(modifier = Modifier.tabletopRowOffset(child = keystoreNoticeChild, hop = hop)) {
                    settingsNoticeRow(
                        text = KEYSTORE_NOTICE_NO_KEYSTORE_TEXT,
                        textBounds = Modifier.tabletopChildBounds(
                            child = keystoreNoticeChild,
                            hop = textHop,
                            drawnUnder = hop,
                        ),
                    )
                }
            }
            // The 16 dp between two groups is the top padding of the next group's heading (D109), so the column
            // adds no gap of its own.
            // What:     `Column` with `spacedBy` stacks the heading and the template rows of the one group.
            // Why:      The 2 dp between rows is page canvas, so the group needs no card fill or divider line.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // <div style={{ display: 'flex', flexDirection: 'column', gap: 2, padding: '0 16px' }}>{rows}</div>
            // ```
            Column {
                Box(modifier = Modifier.tabletopRowOffset(child = templatesHeadingChild, hop = hop)) {
                    settingsSectionHeading(
                        text = "Templates",
                        textBounds = Modifier.tabletopChildBounds(
                            child = templatesHeadingChild,
                            hop = textHop,
                            drawnUnder = hop,
                        ),
                    )
                }
                Column(
                    modifier = Modifier.fillMaxWidth().padding(horizontal = SETTINGS_PAGE_MARGIN_DP.dp),
                    verticalArrangement = Arrangement.spacedBy(SETTINGS_ROW_GAP_DP.dp),
                ) {
                    TemplateKind.entries.forEachIndexed { index, template ->
                        /** Child index of this template's row among the form's children (E3). */
                        val child: Int = templateChildAt(index)
                        Box(modifier = Modifier.tabletopRowOffset(child = child, hop = hop)) {
                            settingsTemplateRow(
                                template = template,
                                line = templateLines[template].orEmpty(),
                                radii = settingsRowRadii(
                                    index = index,
                                    count = TemplateKind.entries.size,
                                    selected = selected == template,
                                ),
                                selected = licensesSelected?.let { selected == template },
                                textEndExtra = textEndExtra,
                                textBounds = Modifier.tabletopChildBounds(
                                    child = child,
                                    hop = textHop,
                                    drawnUnder = hop,
                                ),
                                onChoose = { onChoose(template) },
                            )
                        }
                    }
                }
            }
            /** Saved preference and the action that updates the live theme. */
            val inversion = LocalThemeInversion.current
            Column {
                Box(modifier = Modifier.tabletopRowOffset(child = playbackHeadingChild, hop = hop)) {
                    settingsSectionHeading(
                        text = "Playback",
                        textBounds = Modifier.tabletopChildBounds(
                            child = playbackHeadingChild,
                            hop = textHop,
                            drawnUnder = hop,
                        ),
                    )
                }
                Column(
                    modifier = Modifier.fillMaxWidth().padding(horizontal = SETTINGS_PAGE_MARGIN_DP.dp),
                    verticalArrangement = Arrangement.spacedBy(SETTINGS_ROW_GAP_DP.dp),
                ) {
                    Box(modifier = Modifier.tabletopRowOffset(child = playbackRowChild, hop = hop)) {
                        settingsSwitchRow(
                            icon = SETTINGS_AUTO_PLAY_ICON,
                            title = AUTO_PLAY_ON_SELECT_TITLE,
                            supportingText = autoPlayOnSelectSupportingText(enabled = autoPlayOnSelect),
                            checked = autoPlayOnSelect,
                            switchTag = AUTO_PLAY_SWITCH_TAG,
                            radii = settingsRowRadii(index = 0, count = 2),
                            textEndExtra = textEndExtra,
                            textBounds = Modifier.tabletopChildBounds(
                                child = playbackRowChild,
                                hop = textHop,
                                drawnUnder = hop,
                            ),
                            onToggle = onToggleAutoPlay,
                        )
                    }
                    Box(modifier = Modifier.tabletopRowOffset(child = volumeRowChild, hop = hop)) {
                        appVolumeSettingRow(
                            percent = appVolumePercent,
                            onVolumeChange = onAppVolumeChange,
                            onVolumeCommit = onAppVolumeCommit,
                            radii = settingsRowRadii(index = 1, count = 2),
                            textEndExtra = textEndExtra,
                            textBounds = Modifier.tabletopChildBounds(
                                child = volumeRowChild,
                                hop = textHop,
                                drawnUnder = hop,
                            ),
                        )
                    }
                }
            }
            Column {
                Box(modifier = Modifier.tabletopRowOffset(child = appearanceHeadingChild, hop = hop)) {
                    settingsSectionHeading(
                        text = "Appearance",
                        textBounds = Modifier.tabletopChildBounds(
                            child = appearanceHeadingChild,
                            hop = textHop,
                            drawnUnder = hop,
                        ),
                    )
                }
                Column(
                    modifier = Modifier.fillMaxWidth().padding(horizontal = SETTINGS_PAGE_MARGIN_DP.dp),
                    verticalArrangement = Arrangement.spacedBy(SETTINGS_ROW_GAP_DP.dp),
                ) {
                    Box(modifier = Modifier.tabletopRowOffset(child = appearanceRowChild, hop = hop)) {
                        settingsSwitchRow(
                            icon = SETTINGS_INVERT_THEME_ICON,
                            title = "Invert theme",
                            supportingText = if (inversion.enabled) {
                                "Opposite of system theme"
                            } else {
                                "Follow system theme"
                            },
                            checked = inversion.enabled,
                            switchTag = "invert-theme-switch",
                            radii = settingsRowRadii(index = 0, count = 2),
                            textEndExtra = textEndExtra,
                            textBounds = Modifier.tabletopChildBounds(
                                child = appearanceRowChild,
                                hop = textHop,
                                drawnUnder = hop,
                            ),
                            onToggle = inversion.toggle,
                        )
                    }
                    Box(modifier = Modifier.tabletopRowOffset(child = textSizeRowChild, hop = hop)) {
                        settingsLinkRow(
                            icon = SETTINGS_TEXT_SIZE_ICON,
                            title = TEXT_SIZE_TITLE,
                            supportingText = textSizeSummary(sizes = textSizes),
                            spokenDescription = textSizeSpokenSummary(sizes = textSizes),
                            selected = textSizeSelected,
                            radii = settingsRowRadii(index = 1, count = 2, selected = textSizeSelected == true),
                            textEndExtra = textEndExtra,
                            textBounds = Modifier.tabletopChildBounds(
                                child = textSizeRowChild,
                                hop = textHop,
                                drawnUnder = hop,
                            ),
                            onClick = onOpenTextSize,
                        )
                    }
                }
            }
            Column {
                Box(modifier = Modifier.tabletopRowOffset(child = memoryHeadingChild, hop = hop)) {
                    settingsSectionHeading(
                        text = TRACK_LEVEL_MEMORY_GROUP_HEADING,
                        textBounds = Modifier.tabletopChildBounds(
                            child = memoryHeadingChild,
                            hop = textHop,
                            drawnUnder = hop,
                        ),
                    )
                }
                Column(modifier = Modifier.fillMaxWidth().padding(horizontal = SETTINGS_PAGE_MARGIN_DP.dp)) {
                    Box(modifier = Modifier.tabletopRowOffset(child = memoryRowChild, hop = hop)) {
                        settingsLinkRow(
                            icon = SETTINGS_TRACK_LEVEL_MEMORY_ICON,
                            title = TRACK_LEVEL_MEMORY_SETTING_TITLE,
                            supportingText = trackLevelMemorySupportingLine(
                                limit = trackLevelMemoryLimit,
                                deviceMemoryMb = deviceMemoryMb,
                            ),
                            selected = memorySelected,
                            radii = settingsRowRadii(index = 0, count = 1, selected = memorySelected == true),
                            textEndExtra = textEndExtra,
                            textBounds = Modifier.tabletopChildBounds(
                                child = memoryRowChild,
                                hop = textHop,
                                drawnUnder = hop,
                            ),
                            onClick = onOpenMemory,
                        )
                    }
                }
            }
            Column {
                Box(modifier = Modifier.tabletopRowOffset(child = aboutHeadingChild, hop = hop)) {
                    settingsSectionHeading(
                        text = "About",
                        textBounds = Modifier.tabletopChildBounds(
                            child = aboutHeadingChild,
                            hop = textHop,
                            drawnUnder = hop,
                        ),
                    )
                }
                Column(
                    modifier = Modifier.fillMaxWidth().padding(horizontal = SETTINGS_PAGE_MARGIN_DP.dp),
                    verticalArrangement = Arrangement.spacedBy(SETTINGS_ROW_GAP_DP.dp),
                ) {
                    Box(modifier = Modifier.tabletopRowOffset(child = permissionsRowChild, hop = hop)) {
                        settingsLinkRow(
                            icon = SETTINGS_PERMISSIONS_ICON,
                            title = PERMISSIONS_TITLE,
                            supportingText = PERMISSIONS_ROW_SUPPORTING_TEXT,
                            selected = permissionsSelected,
                            radii = settingsRowRadii(index = 0, count = 2, selected = permissionsSelected == true),
                            textEndExtra = textEndExtra,
                            textBounds = Modifier.tabletopChildBounds(
                                child = permissionsRowChild,
                                hop = textHop,
                                drawnUnder = hop,
                            ),
                            onClick = onOpenPermissions,
                        )
                    }
                    Box(modifier = Modifier.tabletopRowOffset(child = aboutRowChild, hop = hop)) {
                        settingsLinkRow(
                            icon = SETTINGS_LICENSES_ICON,
                            title = LICENSES_TITLE,
                            supportingText = LICENSES_ROW_SUPPORTING_TEXT,
                            selected = licensesSelected,
                            radii = settingsRowRadii(index = 1, count = 2, selected = licensesSelected == true),
                            textEndExtra = textEndExtra,
                            textBounds = Modifier.tabletopChildBounds(
                                child = aboutRowChild,
                                hop = textHop,
                                drawnUnder = hop,
                            ),
                            onClick = onOpenLicenses,
                        )
                    }
                }
            }
        }
    }
}

// What:     `@Composable private fun settingsNoticeRow(...)` draws the settings-only
//           no-keystore line with a warning glyph and its text.
// Why:      The line is text plus a shape and surface in theme roles, so it follows the
//           light and dark scheme and never relies on color alone.
//
// In TS you'd write (pseudocode):
// ```ts
// function SettingsNoticeRow(props: { text: string; textBounds: Modifier }): UIElement;
// ```
/** Draws the settings-only no-keystore warning line as a rounded tonal row. */
@Composable
private fun settingsNoticeRow(text: String, textBounds: Modifier = Modifier) {
    /** Corner shape of the warning row, matching an outer Settings group row. */
    val shape: RoundedCornerShape = RoundedCornerShape(SETTINGS_GROUP_RADIUS_DP.dp)
    Row(
        modifier = Modifier.fillMaxWidth()
            .padding(horizontal = SETTINGS_PAGE_MARGIN_DP.dp)
            .padding(top = 16.dp)
            .defaultMinSize(minHeight = SETTINGS_ROW_HEIGHT_DP.dp)
            .testTag(SETTINGS_KEYSTORE_NOTICE_TAG)
            .clip(shape)
            .background(MaterialTheme.colorScheme.secondaryContainer)
            .padding(
                start = SETTINGS_ROW_INNER_PADDING_DP.dp,
                end = SETTINGS_ROW_INNER_PADDING_DP.dp,
                top = SETTINGS_ROW_VERTICAL_INSET,
                bottom = SETTINGS_ROW_VERTICAL_INSET,
            ),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Icon(
            imageVector = FEEDBACK_WARNING_ICON,
            contentDescription = null,
            tint = MaterialTheme.colorScheme.onSecondaryContainer,
            modifier = Modifier
                .testTag(SETTINGS_KEYSTORE_NOTICE_ICON_TAG)
                .size(SETTINGS_ICON_GLYPH_DP.dp),
        )
        Spacer(modifier = Modifier.width(SETTINGS_ICON_TITLE_GAP_DP.dp))
        Text(
            text = text,
            color = MaterialTheme.colorScheme.onSecondaryContainer,
            style = MaterialTheme.typography.bodyMedium,
            modifier = Modifier.weight(1f).then(textBounds),
        )
    }
}

// What:     `@Composable private fun settingsLinkRow(...)` draws a row with a detail view.
// Why:      The row has the 72 dp size, the 40 dp icon circle, the title and one supporting line of the other rows; the
//           whole row is the button target (role Button), so a tap, Enter and Space open the page.
//
// In TS you'd write (pseudocode):
// ```ts
// function LinkRow(props: {
//   icon; title; supportingText; radii; textEndExtra; textBounds; onClick(): void }): UIElement;
// ```
/**
 * Draws one row: a 40 dp icon circle, the title and the supporting line; activating it calls [onClick].
 *
 * @param textBounds modifier that reports the row's own text to its form, which answers the hinge strip from it (E3).
 */
@Composable
internal fun settingsLinkRow(
    icon: ImageVector,
    title: String,
    supportingText: String,
    radii: SettingsRowRadii,
    selected: Boolean?,
    textEndExtra: Dp,
    spokenDescription: String? = null,
    textBounds: Modifier = Modifier,
    onClick: () -> Unit,
) {
    /** Corner shape of this row, with the group radius at each of its four corners. */
    val shape: RoundedCornerShape = RoundedCornerShape(
        topStart = radii.topDp.dp,
        topEnd = radii.topDp.dp,
        bottomStart = radii.bottomDp.dp,
        bottomEnd = radii.bottomDp.dp,
    )
    /** Wide Settings highlights the row whose notices are visible. */
    val chosen = selected == true
    Row(
        modifier = Modifier.fillMaxWidth()
            .defaultMinSize(minHeight = SETTINGS_ROW_HEIGHT_DP.dp)
            .focusRing(shape)
            .clip(shape)
            .background(if (chosen) MaterialTheme.colorScheme.secondaryContainer else Color.Transparent)
            .semantics {
                if (selected != null) this.selected = selected
                if (spokenDescription != null) stateDescription = spokenDescription
            }
            .clickable(role = Role.Button, onClick = onClick)
            .padding(
                start = SETTINGS_ROW_INNER_PADDING_DP.dp,
                end = SETTINGS_ROW_INNER_PADDING_DP.dp + textEndExtra,
                top = SETTINGS_ROW_VERTICAL_INSET,
                bottom = SETTINGS_ROW_VERTICAL_INSET,
            ),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        settingsIconCircle(icon = icon)
        Spacer(modifier = Modifier.width(SETTINGS_ICON_TITLE_GAP_DP.dp))
        Column(
            modifier = Modifier.weight(1f).then(textBounds),
            verticalArrangement = Arrangement.Center,
        ) {
            Text(
                text = title,
                color = if (chosen) {
                    MaterialTheme.colorScheme.onSecondaryContainer
                } else {
                    MaterialTheme.colorScheme.onSurface
                },
                style = listNameStyle(emphasised = chosen),
                maxLines = SETTINGS_SWITCH_TITLE_LINES,
                overflow = TextOverflow.Ellipsis,
            )
            Text(
                text = supportingText,
                color = if (chosen) {
                    MaterialTheme.colorScheme.onSecondaryContainer
                } else {
                    MaterialTheme.colorScheme.onSurfaceVariant
                },
                style = MaterialTheme.typography.bodyMedium,
                maxLines = SETTINGS_SWITCH_SUPPORTING_LINES,
                overflow = TextOverflow.Ellipsis,
            )
        }
    }
}

// What:     `@Composable private fun settingsSwitchRow(...)` draws one switch row of the stock Settings form.
// Why:      D129: the 72 dp row with the 40 dp icon circle, the title, one supporting line and a trailing Material
//           switch. The whole row is the toggle target (role Switch, state on or off), so a tap, Space and Enter
//           flip it in place, and it carries no `selected` state because choosing a template row is a different act.
//
// In TS you'd write (pseudocode):
// ```ts
// function SwitchRow(props: {
//   icon; title; supportingText; checked; radii; textEndExtra; textBounds; onToggle(): void }): UIElement;
// ```
/**
 * Draws one row: a 40 dp icon circle, the title, the supporting line and a trailing switch.
 * The switch shows the state through its thumb position, its track fill and the mark in its thumb.
 *
 * @param textBounds modifier that reports the row's own text to its form, which answers the hinge strip from it (E3).
 */
@Composable
private fun settingsSwitchRow(
    icon: ImageVector,
    title: String,
    supportingText: String,
    checked: Boolean,
    switchTag: String,
    radii: SettingsRowRadii,
    textEndExtra: Dp,
    textBounds: Modifier = Modifier,
    onToggle: () -> Unit,
) {
    /** Corner shape of this row, with the group radius at each of its four corners. */
    val shape: RoundedCornerShape = RoundedCornerShape(
        topStart = radii.topDp.dp,
        topEnd = radii.topDp.dp,
        bottomStart = radii.bottomDp.dp,
        bottomEnd = radii.bottomDp.dp,
    )
    BoxWithConstraints(modifier = Modifier.fillMaxWidth()) {
        /** True when the row is too narrow for the switch beside the text. */
        val stacked: Boolean = maxWidth < SETTINGS_SWITCH_STACK_BELOW
        Row(
            modifier = Modifier.fillMaxWidth()
                .defaultMinSize(minHeight = SETTINGS_ROW_HEIGHT_DP.dp)
                .focusRing(shape)
                .clip(shape)
                .toggleable(value = checked, role = Role.Switch, onValueChange = { onToggle() })
                .padding(
                    start = SETTINGS_ROW_INNER_PADDING_DP.dp,
                    end = SETTINGS_ROW_INNER_PADDING_DP.dp + textEndExtra,
                    top = SETTINGS_ROW_VERTICAL_INSET,
                    bottom = SETTINGS_ROW_VERTICAL_INSET,
                ),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            settingsIconCircle(icon = icon)
            Spacer(modifier = Modifier.width(SETTINGS_ICON_TITLE_GAP_DP.dp))
            Column(
                modifier = Modifier.weight(1f).then(textBounds),
                verticalArrangement = Arrangement.Center,
            ) {
                Text(
                    text = title,
                    color = MaterialTheme.colorScheme.onSurface,
                    style = MaterialTheme.typography.bodyLarge,
                    maxLines = SETTINGS_SWITCH_TITLE_LINES,
                    overflow = TextOverflow.Ellipsis,
                )
                Text(
                    text = supportingText,
                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                    style = MaterialTheme.typography.bodyMedium,
                    maxLines = SETTINGS_SWITCH_SUPPORTING_LINES,
                    overflow = TextOverflow.Ellipsis,
                )
                if (stacked) {
                    Spacer(modifier = Modifier.height(SETTINGS_ROW_TEXT_FOLLOWING_GAP))
                    settingsSwitchControl(checked = checked, switchTag = switchTag)
                }
            }
            if (!stacked) {
                Spacer(modifier = Modifier.width(SETTINGS_SWITCH_GAP))
                settingsSwitchControl(checked = checked, switchTag = switchTag)
            }
        }
    }
}

// What:     `settingsSwitchControl` draws the Material 3 switch of a row.
// Why:      The row owns the toggle, so the switch only draws the state (thumb position, track fill and the mark in the
//           thumb) and has no click or semantics of its own. One function serves the beside and the stacked place.
//
// In TS you'd write (pseudocode):
// ```ts
// function SwitchControl(props: { checked: boolean }): UIElement;
// ```
/** Draws the switch for [checked] with the player's colors and a check or cross mark in the thumb. */
@Composable
private fun settingsSwitchControl(checked: Boolean, switchTag: String) {
    Switch(
        modifier = Modifier.testTag(switchTag),
        checked = checked,
        onCheckedChange = null,
        thumbContent = {
            Icon(
                imageVector = if (checked) SETTINGS_SWITCH_ON_ICON else SETTINGS_SWITCH_OFF_ICON,
                contentDescription = null,
                modifier = Modifier.size(SwitchDefaults.IconSize),
            )
        },
        colors = settingsSwitchColors(),
    )
}

// What:     `@Composable private fun settingsSwitchColors(): SwitchColors` maps the switch parts onto player roles.
// Why:      The stock switch colors read slots such as the outline and the highest surface container; these explicit
//           picks keep the on state in the accent pair and the off state on the canvas with an outline border,
//           with no new color role (D129).
//
// In TS you'd write (pseudocode):
// ```ts
// const settingsSwitchColors = () => ({ checkedTrack: primary, checkedThumb: onPrimary, uncheckedTrack: canvas, ... });
// ```
/** Switch colors: accent track with an on-accent thumb when on, canvas track with an outline border when off. */
@Composable
private fun settingsSwitchColors(): SwitchColors = SwitchDefaults.colors(
    checkedThumbColor = MaterialTheme.colorScheme.onPrimary,
    checkedTrackColor = MaterialTheme.colorScheme.primary,
    checkedBorderColor = MaterialTheme.colorScheme.primary,
    checkedIconColor = MaterialTheme.colorScheme.primary,
    uncheckedThumbColor = MaterialTheme.colorScheme.outline,
    uncheckedTrackColor = MaterialTheme.colorScheme.surface,
    uncheckedBorderColor = MaterialTheme.colorScheme.outline,
    uncheckedIconColor = MaterialTheme.colorScheme.surface,
)

// What:     `@Composable private fun settingsHeader(...)` draws the static top bar with the round Back button
//           and the title.
// Why:      Stock Settings keeps the Back circle and the page title on the page background, with no divider below.
//
// In TS you'd write (pseudocode):
// ```ts
// function SettingsHeader(props: { title: string; backDescription: string; onBack(): void }): UIElement;
// ```
/** Draws the static top bar on the canvas: a 56 dp round Back target followed by the page title. */
@Composable
internal fun settingsHeader(title: String, backDescription: String, onBack: () -> Unit) {
    Row(
        modifier = Modifier.fillMaxWidth().height(SETTINGS_HEADER_HEIGHT)
            .padding(start = SETTINGS_PAGE_MARGIN_DP.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        // What:     `Box` with `clip` and `clickable` is the round Back target.
        // Why:      The clip bounds the ripple and hover indication to the circle, and the Back role
        //           announces the button; it has no fill so the header stays the canvas color.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // <button style={{ width: 56, height: 56, borderRadius: '50%', background: 'none' }}
        //   aria-label={backDescription}/>
        // ```
        /** Round button that holds the Back arrow and returns to the player. */
        Box(
            modifier = Modifier.size(SETTINGS_BACK_SIZE).focusRing(CircleShape).clip(CircleShape)
                .clickable(role = Role.Button, onClick = onBack),
            contentAlignment = Alignment.Center,
        ) {
            Icon(
                imageVector = DESTINATION_BACK_ICON,
                contentDescription = backDescription,
                tint = MaterialTheme.colorScheme.onSurface,
            )
        }
        Text(
            text = title,
            modifier = Modifier.weight(1f).padding(start = SETTINGS_TITLE_GAP).semantics { heading() },
            color = MaterialTheme.colorScheme.onSurface,
            style = MaterialTheme.typography.titleLarge,
            maxLines = 1,
            overflow = TextOverflow.Ellipsis,
        )
    }
}

// What:     `@Composable private fun settingsSectionHeading(...)` draws the Templates heading on the canvas.
// Why:      The heading names its group in the primary color, and is marked as a heading for assistive technology.
//
// In TS you'd write (pseudocode):
// ```ts
// function SectionHeading(props: { text: string }): UIElement;
// ```
/** Draws one section heading in the primary label role, 24 dp in from the page edge. */
@Composable
private fun settingsSectionHeading(text: String, textBounds: Modifier = Modifier) {
    Text(
        text = text,
        // What:     `textBounds` measures the heading's own glyph box for the hinge strip (E3).
        // Why:      It sits before the padding, so the strip is answered by the text and not by the space around it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // <h2 ref={measure}>{text}</h2>
        // ```
        modifier = textBounds.padding(
            start = SETTINGS_HEADING_INSET,
            top = SETTINGS_HEADING_TOP,
            end = SETTINGS_HEADING_INSET,
            bottom = SETTINGS_HEADING_BOTTOM,
        ).semantics { heading() },
        color = MaterialTheme.colorScheme.primary,
        style = MaterialTheme.typography.labelLarge,
    )
}

// What:     `private fun settingsIconOf(template: TemplateKind): ImageVector` picks the icon of one template row.
// Why:      D109 gives each template its own Material Symbol, so every row has the stock leading icon.
//
// In TS you'd write (pseudocode):
// ```ts
// const settingsIconOf = (t: TemplateKind) => t === "track" ? QUEUE_MUSIC : PLAY_CIRCLE;
// ```
/** Returns the leading icon of the row of one template. */
private fun settingsIconOf(template: TemplateKind): ImageVector = when (template) {
    TemplateKind.TRACK_ROWS -> SETTINGS_TRACK_ROWS_ICON
    TemplateKind.PLAYING_TRACK -> SETTINGS_PLAYING_TRACK_ICON
}

// What:     `@Composable private fun settingsTemplateRow(...)` draws one template as a tappable row.
// Why:      The row names the template and shows the line it yields, and the whole row opens or selects its editor.
//           The row has no fill of its own: its rounded shape only bounds the press indication and, in the wide form,
//           carries the selection fill.
//
// In TS you'd write (pseudocode):
// ```ts
// function TemplateRow(props: { template: TemplateKind; line: string; radii: SettingsRowRadii;
//   selected: boolean | null; textEndExtra: number; textBounds; onChoose(): void }): UIElement;
// ```
/**
 * Draws one row: a 40 dp icon circle, the label and the line it yields now.
 * [selected] is null in the single form; in the wide form the chosen row gets the secondary-container fill and a
 * graded bold label, which changes no letter's width, so choosing it moves nothing (D218).
 *
 * @param textBounds modifier that reports the row's own text to its form, which answers the hinge strip from it (E3).
 */
@Composable
private fun settingsTemplateRow(
    template: TemplateKind,
    line: String,
    radii: SettingsRowRadii,
    selected: Boolean?,
    textEndExtra: Dp,
    textBounds: Modifier = Modifier,
    onChoose: () -> Unit,
) {
    /** Corner shape of this row, with the group radius or the joint radius at each of its four corners. */
    val shape: RoundedCornerShape = RoundedCornerShape(
        topStart = radii.topDp.dp,
        topEnd = radii.topDp.dp,
        bottomStart = radii.bottomDp.dp,
        bottomEnd = radii.bottomDp.dp,
    )
    /** Whether this row is the chosen one of the wide form. */
    val isChosen: Boolean = selected == true
    /** Fill of the chosen row: the secondary container role, or no fill for the others. */
    val fill: Color = if (isChosen) MaterialTheme.colorScheme.secondaryContainer else Color.Transparent
    // What:     `Row` with `clip`, `background`, `clickable` and `padding` is one row.
    // Why:      Clipping before the clickable bounds the ripple and hover indication to the row's own shape, and the
    //           padding after it keeps the whole row as the tap target.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // <button style={{ minHeight: 72, padding: '12px 16px', borderRadius: radii, background: fill }}/>
    // ```
    Row(
        modifier = Modifier.fillMaxWidth()
            .defaultMinSize(minHeight = SETTINGS_ROW_HEIGHT_DP.dp)
            .focusRing(shape)
            .clip(shape)
            .background(fill)
            .semantics { if (selected != null) this.selected = selected }
            .clickable(role = Role.Button, onClick = onChoose)
            .padding(
                start = SETTINGS_ROW_INNER_PADDING_DP.dp,
                end = SETTINGS_ROW_INNER_PADDING_DP.dp + textEndExtra,
                top = SETTINGS_ROW_VERTICAL_INSET,
                bottom = SETTINGS_ROW_VERTICAL_INSET,
            ),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        settingsIconCircle(icon = settingsIconOf(template))
        Spacer(modifier = Modifier.width(SETTINGS_ICON_TITLE_GAP_DP.dp))
        Column(
            modifier = Modifier.weight(1f).then(textBounds),
            verticalArrangement = Arrangement.Center,
        ) {
            settingsRowTitle(text = template.label, bold = isChosen)
            Text(
                text = line,
                color = MaterialTheme.colorScheme.onSurfaceVariant,
                style = MaterialTheme.typography.bodyMedium,
                maxLines = 1,
                overflow = TextOverflow.Ellipsis,
            )
        }
    }
}

/** Fixed circle and symbol pairs sampled from the Pixel Settings categories. */
private data class SettingsIconColors(val circle: Color, val glyph: Color)

/** Cyan for both template editors. */
private val TEMPLATES_ICON_COLORS = SettingsIconColors(Color(0xFF67D4FF), Color(0xFF004D68))

/** Pink for Playback. */
private val PLAYBACK_ICON_COLORS = SettingsIconColors(Color(0xFFFFAEE4), Color(0xFF8D0053))

/** Orange for Appearance. */
private val APPEARANCE_ICON_COLORS = SettingsIconColors(Color(0xFFFFB683), Color(0xFF753403))

/** Blue for About. */
private val ABOUT_ICON_COLORS = SettingsIconColors(Color(0xFFA1C9FF), Color(0xFF04409F))

/** Purple for Memory. */
private val TRACK_LEVEL_MEMORY_ICON_COLORS = SettingsIconColors(Color(0xFFD9BAFD), Color(0xFF5629A4))

/** Icons keep their group colors through theme changes, accent changes and template selection. */
@Composable
internal fun settingsIconCircle(icon: ImageVector, testTag: String? = null) {
    /** Each leading symbol uses the pair assigned to its Settings group. */
    val colors = when (icon) {
        SETTINGS_TRACK_ROWS_ICON, SETTINGS_PLAYING_TRACK_ICON -> TEMPLATES_ICON_COLORS
        SETTINGS_AUTO_PLAY_ICON, SETTINGS_VOLUME_ICON, SETTINGS_VOLUME_OFF_ICON -> PLAYBACK_ICON_COLORS
        SETTINGS_INVERT_THEME_ICON, SETTINGS_TEXT_SIZE_ICON -> APPEARANCE_ICON_COLORS
        SETTINGS_TRACK_LEVEL_MEMORY_ICON -> TRACK_LEVEL_MEMORY_ICON_COLORS
        SETTINGS_LICENSES_ICON, SETTINGS_PERMISSIONS_ICON ->
            ABOUT_ICON_COLORS
        else -> error("Missing Settings colors for ${icon.name}")
    }
    Box(
        modifier = Modifier.size(SETTINGS_ICON_CIRCLE_DP.dp).clip(CircleShape).background(colors.circle),
        contentAlignment = Alignment.Center,
    ) {
        Icon(
            imageVector = icon,
            contentDescription = null,
            modifier = Modifier
                .size(SETTINGS_ICON_GLYPH_DP.dp)
                .then(if (testTag == null) Modifier else Modifier.testTag(testTag)),
            tint = colors.glyph,
        )
    }
}

// What:     `@Composable private fun settingsRowTitle(...)` draws a row's label, graded bold when its row is chosen.
// Why:      The grade changes no letter's width, so the label keeps one width and one line break in both states
//           (D218).
//
// In TS you'd write (pseudocode):
// ```ts
// <span style={{ fontFamily: robotoFlex, fontWeight: 400,
//   fontVariationSettings: bold ? "GRAD 150" : "GRAD 0" }}>{text}</span>
// ```
/** Draws the label in Roboto Flex, graded 150 when [bold]. */
@Composable
private fun settingsRowTitle(text: String, bold: Boolean) {
    Text(
        text = text,
        color = MaterialTheme.colorScheme.onSurface,
        style = listNameStyle(emphasised = bold),
        maxLines = 1,
        overflow = TextOverflow.Ellipsis,
    )
}

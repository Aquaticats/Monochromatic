// What:     `package dev.monochromatic.musicplayer` places the top bars beside the other player composables.
// Why:      The bars are stateless composables that screens import without reaching into MainActivity.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer

// What:     Imports from `androidx.compose.foundation` bring in layout, clicking, and inset helpers.
// Why:      The bars pad for the status bar, size their touch targets, and make the folder title clickable.
//
// In TS you'd write (pseudocode):
// ```ts
// import { clickable } from "compose/foundation";
// ```
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.ui.focus.focusRequester
import androidx.compose.ui.graphics.RectangleShape
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.defaultMinSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
// What:     `import androidx.compose.foundation.layout.PaddingValues` sets the Open button's room on each side.
// Why:      The owner decided on 2026-12-31T08:56 that the Open button keeps 16 dp before its glyph and after its word.
//
// In TS you'd write (pseudocode):
// ```ts
// import { PaddingValues } from "compose/foundation/layout";
// ```
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.statusBars
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.windowInsetsPadding

// What:     Imports from `androidx.compose.material3` bring in buttons, icon buttons, text, and the theme accessor.
// Why:      The bars use Material 3 roles and the tonal Open button, so they follow the app theme.
//
// In TS you'd write (pseudocode):
// ```ts
// import { FilledTonalButton, IconButton, Text, MaterialTheme } from "material3";
// ```
import androidx.compose.material3.ButtonDefaults
import androidx.compose.material3.FilledTonalButton
import androidx.compose.material3.FilledTonalIconButton
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
// What:     `import androidx.compose.foundation.layout.Spacer` brings in an empty element that only takes room.
// Why:      The room of the absent trigger is kept.
//
// In TS you'd write (pseudocode):
// ```ts
// <div style={{ flex: 1 }} />
// ```
import androidx.compose.foundation.layout.Spacer
// What:     `import android.os.Environment` brings in the names of the storage folders Android defines, the music
//           one among them.
// Why:      It stands for the folder name that is not known yet.
//
// In TS you'd write (pseudocode):
// ```ts
// const DIRECTORY_MUSIC = 'Music';
// ```
import android.os.Environment
// What:     `import androidx.compose.material3.LocalContentColor` reads the ink color that content inherits here.
// Why:      The switched-off caret is that ink, faded.
//
// In TS you'd write (pseudocode):
// ```ts
// const ink = 'currentColor';
// ```
import androidx.compose.material3.LocalContentColor
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.layout.SubcomposeLayout
// What:     `import androidx.compose.ui.platform.testTag` names the Open action's glyph and word so a layout test can
//           read the room on both sides of them.
// Why:      The icon's description is null, so the button's word is its only spoken name, and the glyph needs a tag.
//
// In TS you'd write (pseudocode):
// ```ts
// import { testTag } from "compose/ui/platform";
// ```
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.unit.Constraints
import dev.monochromatic.musicplayer.core.openActionHidesLabel

// What:     Imports from `androidx.compose.ui` bring in the modifier, semantics, role, and overflow helpers.
// Why:      The folder title publishes its name and expanded state, and the headings publish heading semantics.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Modifier, Role, heading } from "compose/ui";
// ```
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.stateDescription
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp

// What:     `private val TOP_BAR_MIN_HEIGHT: Dp = 56.dp` is the minimum height of each top bar row.
// Why:      The Material app bar uses 56dp, so the bars match the standard height.
//
// In TS you'd write (pseudocode):
// ```ts
// const TOP_BAR_MIN_HEIGHT = 56;
// ```
/** Minimum height of one top bar row, below the status bar inset. */
private val TOP_BAR_MIN_HEIGHT: Dp = 56.dp

// What:     `private val TOUCH_TARGET: Dp = 48.dp` is the minimum side of each tappable control in the bars.
// Why:      Every icon button and the folder trigger keep a 48dp target.
//
// In TS you'd write (pseudocode):
// ```ts
// const TOUCH_TARGET = 48;
// ```
/** Minimum width and height of each tappable control in the bars. */
private val TOUCH_TARGET: Dp = 48.dp

/** Opacity of the caret while there is no folder to pick, Material's disabled content. */
private const val DISABLED_CARET_ALPHA: Float = 0.38f

// What:     `private val BAR_START_PADDING: Dp = 16.dp` is the start inset of each bar row.
// Why:      The row starts at the same 16dp inset as the folder names and the transport deck.
//
// In TS you'd write (pseudocode):
// ```ts
// const BAR_START_PADDING = 16;
// ```
/** Start padding of each top bar row. */
private val BAR_START_PADDING: Dp = 16.dp

// What:     `private val BAR_END_PADDING: Dp = 8.dp` is the end inset of each bar row.
// Why:      The trailing action sits closer to the edge than the leading title, as in the Material app bar.
//
// In TS you'd write (pseudocode):
// ```ts
// const BAR_END_PADDING = 8;
// ```
/** End padding of each top bar row. */
private val BAR_END_PADDING: Dp = 8.dp

// What:     `private val ACTION_SPACING: Dp = 8.dp` is the gap between the bar's controls.
// Why:      The accepted cover bar spaces its title, Open button, and settings icon at 8dp.
//
// In TS you'd write (pseudocode):
// ```ts
// const ACTION_SPACING = 8;
// ```
/** Horizontal gap between the title and each control in a top bar row. */
private val ACTION_SPACING: Dp = 8.dp

// What:     `internal fun folderTriggerContentDescription(folderTitle: String): String` builds the spoken
//           name of the trigger.
// Why:      Screen readers hear the folder name with the word Folder, as the design study does.
//
// In TS you'd write (pseudocode):
// ```ts
// function folderTriggerContentDescription(title: string): string { return `Folder: ${title}`; }
// ```
/** Returns the spoken name of the folder title trigger. */
internal fun folderTriggerContentDescription(folderTitle: String): String = "Folder: $folderTitle"

// What:     `internal fun folderTriggerStateDescription(pickerOpen: Boolean): String` names the trigger's state.
// Why:      Screen readers announce whether the picker is expanded or collapsed, matching the caret direction.
//
// In TS you'd write (pseudocode):
// ```ts
// function folderTriggerStateDescription(open: boolean): string { return open ? "Expanded" : "Collapsed"; }
// ```
/** Returns the spoken expanded or collapsed state of the folder title trigger. */
internal fun folderTriggerStateDescription(pickerOpen: Boolean): String =
    if (pickerOpen) "Expanded" else "Collapsed"

// What:     `@Composable private fun folderTitleTrigger(...)` draws the folder title with a caret and no container.
// Why:      Decision D104 makes the app-bar title itself the trigger, with the caret pointing up while
//           open and down while closed.
//
// In TS you'd write (pseudocode):
// ```ts
// function folderTitleTrigger(props: { title: string; pickerOpen: boolean; onToggle(): void }): UIElement;
// ```
/** Draws the folder title and caret as one button-role target that toggles the picker. */
@Composable
private fun folderTitleTrigger(
    folderTitle: String,
    pickerOpen: Boolean,
    onToggleFolderPicker: () -> Unit,
    enabled: Boolean,
    modifier: Modifier,
) {
    Row(
        modifier = modifier
            .defaultMinSize(minHeight = TOUCH_TARGET)
            .focusRing(RectangleShape)
            .clickable(enabled = enabled, role = Role.Button, onClick = onToggleFolderPicker)
            .semantics {
                contentDescription = folderTriggerContentDescription(folderTitle)
                stateDescription = folderTriggerStateDescription(pickerOpen)
            },
        verticalAlignment = Alignment.CenterVertically,
    ) {
        // The title hugs a short name, so the caret stays beside it, and it takes the row's leftover room otherwise.
        folderTitleContent(
            folderTitle = folderTitle,
            pickerOpen = pickerOpen,
            enabled = enabled,
            titleModifier = Modifier.weight(1f, fill = false),
        )
    }
}

// What:     `@Composable private fun folderTitleContent(...)` draws the folder name and its caret.
// Why:      The trigger draws this, and the row measures the same content at its natural width to decide whether the
//           title shows whole beside the Open action (D139).
//
// In TS you'd write (pseudocode):
// ```ts
// function folderTitleContent(props: { folderTitle: string; pickerOpen: boolean; titleModifier: Modifier }): UIElement;
// ```
/**
 * Draws the folder title and the caret that points the way the picker is open.
 *
 * @param titleModifier layout modifier for the title text, which the trigger gives its leftover room
 */
@Composable
private fun folderTitleContent(
    folderTitle: String,
    pickerOpen: Boolean,
    titleModifier: Modifier,
    enabled: Boolean = true,
) {
    Row(verticalAlignment = Alignment.CenterVertically) {
        // The title is always one line and a name too long for the room loses its middle, so both ends stay readable.
        // A second line, or reserving one, left the caret under a short name and the actions on a row of their own
        // on a phone at large text (PhoneBarsWiringTest).
        Text(
            text = folderTitle,
            modifier = titleModifier,
            style = MaterialTheme.typography.titleMedium,
            maxLines = 1,
            overflow = TextOverflow.MiddleEllipsis,
        )
        Icon(
            imageVector = if (pickerOpen) ARROW_DROP_UP_ICON else ARROW_DROP_DOWN_ICON,
            contentDescription = null,
            // Switched off, the caret fades while the word beside it stays as readable as any heading.
            tint = if (enabled) {
                LocalContentColor.current
            } else {
                LocalContentColor.current.copy(alpha = DISABLED_CARET_ALPHA)
            },
        )
    }
}

// What:     `@Composable private fun openButton(...)` draws the tonal Open action with its folder glyph.
// Why:      Open changes the folder, so it is a visible labeled action shared by both headers, and D166 has it show
//           the glyph alone when the folder title is cut and gets more room that way.
//
// In TS you'd write (pseudocode):
// ```ts
// function openButton(props: { onOpen(): void; showLabel: boolean }): UIElement;
// ```
/**
 * Draws the Open action as a filled tonal button with the folder glyph, with or without its label.
 *
 * @param showLabel true draws the word Open beside the glyph; false draws the glyph alone in the same 48 dp target and
 *   keeps the word as its spoken name
 */
@Composable
private fun openButton(onOpen: () -> Unit, showLabel: Boolean) {
    if (!showLabel) {
        FilledTonalIconButton(
            onClick = onOpen,
            modifier = Modifier.size(TOUCH_TARGET).focusRing(CircleShape),
        ) {
            Icon(imageVector = FOLDER_OPEN_ICON, contentDescription = OPEN_ACTION_LABEL)
        }
        return
    }
    FilledTonalButton(
        onClick = onOpen,
        modifier = Modifier.defaultMinSize(minHeight = TOUCH_TARGET).focusRing(CircleShape),
        contentPadding = PaddingValues(
            start = OPEN_ACTION_SIDE_PADDING,
            end = OPEN_ACTION_SIDE_PADDING,
            top = ButtonDefaults.ContentPadding.calculateTopPadding(),
            bottom = ButtonDefaults.ContentPadding.calculateBottomPadding(),
        ),
    ) {
        Icon(
            imageVector = FOLDER_OPEN_ICON,
            contentDescription = null,
            modifier = Modifier.size(ButtonDefaults.IconSize).testTag(OPEN_ACTION_ICON_TAG),
        )
        Box(modifier = Modifier.width(ButtonDefaults.IconSpacing))
        Text(text = OPEN_ACTION_LABEL, modifier = Modifier.testTag(OPEN_ACTION_LABEL_TAG))
    }
}

// What:     `private const val OPEN_ACTION_LABEL: String = "Open"` is the Open action's word and spoken name.
// Why:      The visible label and the icon-only button's spoken name must be the same word (D139).
//
// In TS you'd write (pseudocode):
// ```ts
// const OPEN_ACTION_LABEL = "Open";
// ```
/** Word the Open action shows, and the spoken name its icon-only form keeps. */
private const val OPEN_ACTION_LABEL: String = "Open"

// What:     `internal val OPEN_ACTION_SIDE_PADDING: Dp = 16.dp` is the room beside the labelled Open action's content.
// Why:      The owner decided on 2026-12-31T08:56 that both apps leave 16 on each side of the icon and word.
//
// In TS you'd write (pseudocode):
// ```ts
// const OPEN_ACTION_SIDE_PADDING = 16;
// ```
/** Room on each side of the labelled Open action's glyph and word. */
internal val OPEN_ACTION_SIDE_PADDING: Dp = 16.dp

// What:     `internal const val OPEN_ACTION_ICON_TAG: String = "open-action-icon"` names the Open action's
//           folder glyph.
// Why:      The glyph has no spoken name of its own, so a test reads its placed box by this tag.
//
// In TS you'd write (pseudocode):
// ```ts
// const OPEN_ACTION_ICON_TAG = "open-action-icon";
// ```
/** Test tag of the Open action's folder glyph. */
internal const val OPEN_ACTION_ICON_TAG: String = "open-action-icon"

// What:     `internal const val OPEN_ACTION_LABEL_TAG: String = "open-action-label"` names the Open action's word.
// Why:      A test reads the word's placed box by this tag without mistaking the button's merged node for it.
//
// In TS you'd write (pseudocode):
// ```ts
// const OPEN_ACTION_LABEL_TAG = "open-action-label";
// ```
/** Test tag of the Open action's label. */
internal const val OPEN_ACTION_LABEL_TAG: String = "open-action-label"

// What:     `@Composable private fun settingsButton(...)` draws the settings icon button.
// Why:      Every bar exposes settings, and one shared button keeps its target and label identical.
//
// In TS you'd write (pseudocode):
// ```ts
// function settingsButton(props: { onSettings(): void }): UIElement;
// ```
/** Draws the settings icon button with a 48dp target and the spoken label Settings. */
@Composable
private fun settingsButton(onSettings: () -> Unit) {
    IconButton(onClick = onSettings, modifier = Modifier.size(TOUCH_TARGET).focusRing(CircleShape)) {
        Icon(imageVector = SETTINGS_ICON, contentDescription = "Settings")
    }
}

// What:     `@Composable private fun searchButton(...)` draws the search icon button.
// Why:      Search appears only where a search page exists, so the caller passes its action or nothing.
//
// In TS you'd write (pseudocode):
// ```ts
// function searchButton(props: { onSearch(): void }): UIElement;
// ```
/** Draws the search icon button with a 48dp target and the spoken label Search music. */
@Composable
private fun searchButton(onSearch: () -> Unit) {
    /** Focus requester of the Search button, handed down by the host so leaving Search returns focus here (D79). */
    val searchButtonFocus = HostKeyLocalSearchButtonFocus.current
    /** Modifier of the button, carrying its focus requester and ring when the host supplied one. */
    val modifier = Modifier.size(TOUCH_TARGET)
    IconButton(
        onClick = onSearch,
        modifier = if (searchButtonFocus != null) {
            modifier.focusRequester(searchButtonFocus).focusRing(CircleShape)
        } else {
            modifier.focusRing(CircleShape)
        },
    ) {
        Icon(imageVector = SEARCH_ICON, contentDescription = "Search music")
    }
}

// What:     `@Composable fun coverTopRow(...)` draws the cover screen's app bar with the folder title trigger.
// Why:      The folder title is the picker trigger and carries the caret that shows whether the picker is open (D104).
//
// In TS you'd write (pseudocode):
// ```ts
// function coverTopRow(props: { folderTitle: string; pickerOpen: boolean; onToggleFolderPicker(): void;
//   onOpen(): void; onSettings(): void; onSearch?: () => void; modifier?: Modifier }): UIElement;
// ```
/**
 * Draws the cover screen's top row: the folder title trigger with its caret, an optional search action,
 * the Open button, and the settings action.
 *
 * The row pads for the status bar itself, so the caller places it at the top of the screen without extra inset.
 *
 * @param folderTitle name of the current folder, shown as the trigger label, or null while no folder is open, which
 *     leaves the trigger's room empty
 * @param pickerOpen true while the folder picker is open, which points the caret up
 * @param onToggleFolderPicker invoked when the title trigger is tapped
 * @param onOpen invoked when the Open button is tapped
 * @param onSettings invoked when the settings button is tapped
 * @param onSearch invoked when the search button is tapped, or null to hide the search button
 * @param modifier outer modifier applied to the row
 * @param folderPickerEnabled false while there is no folder to pick, which switches the title trigger off
 */
@Composable
fun coverTopRow(
    folderTitle: String?,
    pickerOpen: Boolean,
    onToggleFolderPicker: () -> Unit,
    onOpen: () -> Unit,
    onSettings: () -> Unit,
    onSearch: (() -> Unit)?,
    modifier: Modifier = Modifier,
    folderPickerEnabled: Boolean = true,
) {
    SubcomposeLayout(modifier = modifier.fillMaxWidth()) { constraints ->
        /** Width of the row's content between its start and end padding, in pixels. */
        val contentWidthPx: Int = constraints.maxWidth - BAR_START_PADDING.roundToPx() - BAR_END_PADDING.roundToPx()
        /** Pixel width the Open action takes while it shows its label. */
        val labelledOpenWidthPx: Int = subcompose(CoverRowSlot.OPEN_LABEL_PROBE) {
            openButton(onOpen = onOpen, showLabel = true)
        }.first().measure(Constraints()).width
        /** Pixel width the folder title and its caret need to show whole. */
        val triggerWidthPx: Int = subcompose(CoverRowSlot.TITLE_PROBE) {
            // Without a folder nothing is drawn here, and the space is kept for a name that is not known yet: the
            // name of Android's own music folder stands in for it, so that Open keeps its form when tracks arrive.
            folderTitleContent(
                folderTitle = folderTitle ?: Environment.DIRECTORY_MUSIC,
                pickerOpen = pickerOpen,
                titleModifier = Modifier,
            )
        }.first().measure(Constraints()).width
        /** Number of action buttons beside the title trigger, which fixes how many gaps the row spends. */
        val actionCount: Int = if (onSearch == null) 2 else 3
        /** Pixel width the fixed-size actions and every gap between the row's items take. */
        val actionsWidthPx: Int =
            TOUCH_TARGET.roundToPx() * (actionCount - 1) + ACTION_SPACING.roundToPx() * actionCount
        /** Pixel width the title trigger has beside the Open action with its label. */
        val roomWithLabelPx: Int = contentWidthPx - actionsWidthPx - labelledOpenWidthPx
        /** Pixel width the title trigger gains when the Open action keeps only its icon. */
        val roomWithoutLabelPx: Int = roomWithLabelPx + labelledOpenWidthPx - TOUCH_TARGET.roundToPx()
        /** True when the Open action shows its icon alone: the title is cut and gains room that way (D166). */
        val hideOpenLabel: Boolean = openActionHidesLabel(
            triggerWidthPx = triggerWidthPx,
            triggerRoomWithLabelPx = roomWithLabelPx,
            triggerRoomWithoutLabelPx = roomWithoutLabelPx,
        )
        /** The row itself, measured to the full width with the Open action drawn as decided. */
        val row = subcompose(CoverRowSlot.ROW) {
            coverTopRowContent(
                folderTitle = folderTitle,
                pickerOpen = pickerOpen,
                onToggleFolderPicker = onToggleFolderPicker,
                folderPickerEnabled = folderPickerEnabled,
                onOpen = onOpen,
                onSettings = onSettings,
                onSearch = onSearch,
                showOpenLabel = !hideOpenLabel,
            )
        }.first().measure(Constraints(minWidth = constraints.maxWidth, maxWidth = constraints.maxWidth))
        layout(width = constraints.maxWidth, height = row.height) {
            row.place(0, 0)
        }
    }
}

// What:     `private enum class CoverRowSlot` names the subcompositions the cover's top row measures and places.
// Why:      The Open action's label is dropped only from measured widths, so the probes and the placed row are three
//           separate compositions of the same parts.
//
// In TS you'd write (pseudocode):
// ```ts
// type CoverRowSlot = "open-label-probe" | "title-probe" | "row";
// ```
/** Subcomposition slots of the cover's top row: two probes that are measured and never placed, and the placed row. */
private enum class CoverRowSlot {
    // What:     `OPEN_LABEL_PROBE` is the Open action measured with its label.
    // Why:      Its width is the room the folder title loses while the label shows.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const openLabelProbe = "open-label-probe";
    // ```
    /** The Open action with its label, measured at its natural width. */
    OPEN_LABEL_PROBE,

    // What:     `TITLE_PROBE` is the folder title and its caret measured at their natural width.
    // Why:      That width decides whether the title shows whole beside the Open action (D139).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const titleProbe = "title-probe";
    // ```
    /** The folder title with its caret, measured at its natural width. */
    TITLE_PROBE,

    // What:     `ROW` is the top row the screen shows, drawn with the Open action's decided form.
    // Why:      Only the placed row carries the trigger, the actions and their semantics.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const row = "row";
    // ```
    /** The placed top row. */
    ROW,
}

// What:     `@Composable private fun coverTopRowContent(...)` draws the cover's top row itself.
// Why:      The measuring layout composes the row apart from its probes, so the row is drawn once with a known form.
//
// In TS you'd write (pseudocode):
// ```ts
// function coverTopRowContent(props: CoverTopRowProps & { showOpenLabel: boolean }): UIElement;
// ```
/** Draws the cover screen's top row: the folder trigger, an optional search action, Open and settings. */
@Composable
private fun coverTopRowContent(
    folderTitle: String?,
    pickerOpen: Boolean,
    onToggleFolderPicker: () -> Unit,
    folderPickerEnabled: Boolean,
    onOpen: () -> Unit,
    onSettings: () -> Unit,
    onSearch: (() -> Unit)?,
    showOpenLabel: Boolean,
) {
    Row(
        modifier = Modifier
            .fillMaxWidth()
            .heightIn(min = TOP_BAR_MIN_HEIGHT)
            .windowInsetsPadding(WindowInsets.statusBars)
            .padding(start = BAR_START_PADDING, end = BAR_END_PADDING),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(ACTION_SPACING),
    ) {
        if (folderTitle == null) {
            // No folder is open: the trigger's room stays empty, and the actions keep their places.
            Spacer(modifier = Modifier.weight(1f))
        } else {
            folderTitleTrigger(
                folderTitle = folderTitle,
                pickerOpen = pickerOpen,
                onToggleFolderPicker = onToggleFolderPicker,
                enabled = folderPickerEnabled,
                modifier = Modifier.weight(1f),
            )
        }
        if (onSearch != null) {
            searchButton(onSearch = onSearch)
        }
        openButton(onOpen = onOpen, showLabel = showOpenLabel)
        settingsButton(onSettings = onSettings)
    }
}

// What:     `@Composable fun unfoldedFoldersHeader(...)` draws the left pane header with the Folders title and Open.
// Why:      The unfolded left pane names its list and offers Open, so the header carries both.
//
// In TS you'd write (pseudocode):
// ```ts
// function unfoldedFoldersHeader(props: { title: string; onOpen(): void; modifier?: Modifier }): UIElement;
// ```
/**
 * Draws the unfolded left pane header: the opened folder's name [title] on the left, the Open button on the right,
 * ending clear of the crease with the same pane end clearance every other left-pane row keeps.
 */
@Composable
fun unfoldedFoldersHeader(title: String, onOpen: () -> Unit, modifier: Modifier = Modifier) {
    SubcomposeLayout(
        modifier = modifier
            .fillMaxWidth()
            .heightIn(min = TOP_BAR_MIN_HEIGHT)
            .windowInsetsPadding(WindowInsets.statusBars)
            .padding(start = BAR_START_PADDING, end = paneEndInset(BAR_END_PADDING)),
    ) { constraints ->
        /** Pixel width the Open action takes while it shows its label; the probe is silent and never placed. */
        val labelledOpenWidthPx: Int = subcompose(FoldersHeaderSlot.OPEN_LABEL_PROBE) {
            Box(modifier = Modifier.clearAndSetSemantics { }) { openButton(onOpen = onOpen, showLabel = true) }
        }.first().measure(Constraints()).width
        /** Pixel width the folder name needs to show whole. */
        val titleWidthPx: Int = subcompose(FoldersHeaderSlot.TITLE_PROBE) {
            Text(
                text = title,
                modifier = Modifier.clearAndSetSemantics { },
                style = scaledTextStyle(
                    base = MaterialTheme.typography.titleLarge,
                    sizeSp = LocalAppTextSizes.current.paneTitleSp,
                ),
                maxLines = 1,
            )
        }.first().measure(Constraints()).width
        /** Pixel width the folder name has beside the Open action with its label. */
        val roomWithLabelPx: Int = constraints.maxWidth - ACTION_SPACING.roundToPx() - labelledOpenWidthPx
        /** True when the Open action shows its icon alone: the name is cut and gains room that way (D166). */
        val hideOpenLabel: Boolean = openActionHidesLabel(
            triggerWidthPx = titleWidthPx,
            triggerRoomWithLabelPx = roomWithLabelPx,
            triggerRoomWithoutLabelPx = roomWithLabelPx + labelledOpenWidthPx - TOUCH_TARGET.roundToPx(),
        )
        /** The row itself, with the Open action drawn as decided. */
        val row = subcompose(FoldersHeaderSlot.ROW) {
            Row(
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.spacedBy(ACTION_SPACING),
            ) {
                Text(
                    text = title,
                    modifier = Modifier
                        .weight(1f)
                        .semantics { heading() },
                    style = scaledTextStyle(
                        base = MaterialTheme.typography.titleLarge,
                        sizeSp = LocalAppTextSizes.current.paneTitleSp,
                    ),
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis,
                )
                openButton(onOpen = onOpen, showLabel = !hideOpenLabel)
            }
        }.first().measure(constraints.copy(minWidth = constraints.maxWidth))
        layout(width = constraints.maxWidth, height = row.height) {
            row.place(0, 0)
        }
    }
}

// What:     `private enum class FoldersHeaderSlot` names the subcompositions of the left pane header.
// Why:      The two probes are measured and never placed, and the row is drawn from what they read.
//
// In TS you'd write (pseudocode):
// ```ts
// type FoldersHeaderSlot = "open-label-probe" | "title-probe" | "row";
// ```
/** Subcomposition slots of the left pane header. */
private enum class FoldersHeaderSlot {
    /** The Open action measured with its label. */
    OPEN_LABEL_PROBE,

    /** The folder name measured at its whole width. */
    TITLE_PROBE,

    /** The placed header row. */
    ROW,
}

// What:     `@Composable fun unfoldedTrackHeader(...)` draws the right pane header with the folder title and actions.
// Why:      The unfolded track pane names the folder whose tracks it lists, with search and settings beside it.
//
// In TS you'd write (pseudocode):
// ```ts
// function unfoldedTrackHeader(props: { folderTitle: string; onSettings(): void;
//   onSearch?: () => void; modifier?: Modifier }): UIElement;
// ```
/**
 * Draws the unfolded right pane header: the folder title, then the optional search and the settings action.
 *
 * @param folderTitle name of the folder whose tracks the pane lists
 * @param onSettings invoked when the settings button is tapped
 * @param onSearch invoked when the search button is tapped, or null to hide the search button
 * @param modifier outer modifier applied to the row
 */
@Composable
fun unfoldedTrackHeader(
    folderTitle: String,
    onSettings: () -> Unit,
    onSearch: (() -> Unit)?,
    modifier: Modifier = Modifier,
) {
    Row(
        modifier = modifier
            .fillMaxWidth()
            .heightIn(min = TOP_BAR_MIN_HEIGHT)
            .windowInsetsPadding(WindowInsets.statusBars)
            .padding(start = paneStartInset(BAR_START_PADDING), end = BAR_END_PADDING),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(ACTION_SPACING),
    ) {
        // What:     `isEmpty()` is true for a string of no characters. A `Spacer` is a box that only takes room.
        // Why:      A heading without a word is still an element a screen reader stops on, with nothing to say, so
        //           while no folder is named only its room is kept, which keeps the actions at the pane's end.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // folderTitle === "" ? <div style={{ flex: 1 }} /> : <h1 style={{ flex: 1 }}>{folderTitle}</h1>
        // ```
        if (folderTitle.isEmpty()) {
            Spacer(modifier = Modifier.weight(1f))
        } else {
            Text(
                text = folderTitle,
                modifier = Modifier
                    .weight(1f)
                    .semantics { heading() },
                style = scaledTextStyle(
                    base = MaterialTheme.typography.titleLarge,
                    sizeSp = LocalAppTextSizes.current.paneTitleSp,
                ),
                maxLines = 1,
                overflow = TextOverflow.Ellipsis,
            )
        }
        if (onSearch != null) {
            searchButton(onSearch = onSearch)
        }
        settingsButton(onSettings = onSettings)
    }
}

// What:     `package dev.monochromatic.musicplayer` places the song menu and File details beside the whole window.
// Why:      The window owns the menu layer in `app_window.slint`, while File details stays in Android's dialog window
//           so the system's Back and a screen reader keep treating it as a window of its own.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer

// What:     `android.content.res.Configuration` names the keyboard kinds a window can report.
// Why:      Shortcut hints show only with a hardware keyboard attached, and the configuration says whether one is.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Configuration } from 'android/content/res';
// ```
import android.content.res.Configuration

// What:     `androidx.activity.compose.BackHandler` registers the menu's system Back dismissal.
// Why:      Back while the window's menu popup stands closes it before the activity's Back handler leaves the player.
//
// In TS you'd write (pseudocode):
// ```ts
// import { BackHandler } from 'androidx/activity/compose';
// ```
import androidx.activity.compose.BackHandler

// What:     Imports from `androidx.compose.runtime` hold state, effects and the composable marker.
// Why:      This part remembers the menu's ring row and supplies the generated window's menu properties and callbacks
//           after composition, never while it runs.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Composable, SideEffect, LaunchedEffect, mutableStateOf, remember, getValue, setValue } from 'compose/runtime';
// ```
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.SideEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue

// What:     Imports from `androidx.compose.ui` bring in the window configuration, density and window info.
// Why:      The menu's placement needs the window size, density and keyboard kind that the hand-written popup used.
//
// In TS you'd write (pseudocode):
// ```ts
// import { LocalConfiguration, LocalDensity, LocalWindowInfo } from 'compose/ui';
// ```
import androidx.compose.ui.platform.LocalConfiguration
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.LocalWindowInfo

// What:     `androidx.compose.ui.unit.Dp` and `dp` express the menu's start inset.
// Why:      The host computes the inset in density-independent units and the generated property wants logical pixels.
//
// In TS you'd write (pseudocode):
// ```ts
// // Built in: numbers are already density-independent units.
// ```
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp

// What:     Imports from `dev.monochromatic.musicplayer.core` bring the menu model, placement and keyboard rules.
// Why:      The window's menu rows, anchor placement and row chords come from the one tables the app already uses.
//
// In TS you'd write (pseudocode):
// ```ts
// import { MenuAnchorRect, MenuAnchorRequest, TrackMenuAction, accessKey, label, menuAnchorOffset,
//   menuRowActionFor, menuRowAfter, trackMenuActionForAccessKey } from 'core';
// ```
import dev.monochromatic.musicplayer.core.CreaseState
import dev.monochromatic.musicplayer.core.HostKeyInput
import dev.monochromatic.musicplayer.core.MenuAnchorRect
import dev.monochromatic.musicplayer.core.MenuAnchorRequest
import dev.monochromatic.musicplayer.core.TrackMenuAction
import dev.monochromatic.musicplayer.core.TrackMeasure
import dev.monochromatic.musicplayer.core.accessKey
import dev.monochromatic.musicplayer.core.label
import dev.monochromatic.musicplayer.core.menuAnchorOffset
import dev.monochromatic.musicplayer.core.menuRowActionFor
import dev.monochromatic.musicplayer.core.menuRowAfter
import dev.monochromatic.musicplayer.core.trackFileNameOf
import dev.monochromatic.musicplayer.core.trackMenuActionsFor
import dev.monochromatic.musicplayer.core.trackMenuActionForAccessKey

// What:     `dev.monochromatic.musicplayer.generated.S_TrackMenuItem` is the shared menu row record.
// Why:      The window's `menu-items` property speaks that record, and the popup host builds the same one.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { S_TrackMenuItem } from './generated';
// ```
import dev.monochromatic.musicplayer.generated.S_TrackMenuItem

// What:     `dev.monochromatic.musicplayer.generated.support.SlintKey` names Slint's key texts.
// Why:      The generated menu reports keys in Slint's spelling, which must translate to the host chord table.
//
// In TS you'd write (pseudocode):
// ```ts
// import { SlintKey } from './generated/support';
// ```
import dev.monochromatic.musicplayer.generated.support.SlintKey

// What:     `kotlin.math.roundToInt` turns the menu placement in pixels into whole pixels.
// Why:      The anchor rule works on integer pixels and the generated window's lengths are logical pixels.
//
// In TS you'd write (pseudocode):
// ```ts
// // Built in: Math.round(number).
// ```
import kotlin.math.roundToInt

// What:     `fun wholeWindowMenuItems(actions, detailsValue, keyboardAttached)` builds the shared menu row records.
// Why:      The window's `menu-items` property takes these records, and every row's label split, glyph, divider,
//           value and shortcut come from the same tables the hand-written popup uses.
//
// In TS you'd write (pseudocode):
// ```ts
// function slintMenuItemsOf(actions, detailsValue, keyboardAttached): S_TrackMenuItem[] { /* map actions */ }
// ```
/** Returns the shared record of each menu action, with its access letter, glyph, divider, value and shortcut. */
internal fun slintMenuItemsOf(
    // Actions in display order for the track the menu is open on.
    actions: List<TrackMenuAction>,
    // Value shown after File details, or null when blank.
    detailsValue: String?,
    // Whether a hardware keyboard is attached, which decides whether rows show shortcuts.
    keyboardAttached: Boolean,
): List<S_TrackMenuItem> = actions.mapIndexed { index, action ->
    /** Access letter of this row and where it sits in its label. */
    val access = accessKey(action)
    /** Wording of this row from the one action table. */
    val word: String = label(action)
    /** Inline value of this row, which only File details carries. */
    val rowValue: String = if (action == TrackMenuAction.DETAILS) {
        detailsValue?.takeIf { value -> value.isNotBlank() } ?: ""
    } else {
        ""
    }
    S_TrackMenuItem(
        label = word,
        labelBefore = word.substring(0, access.labelIndex),
        access = word.substring(access.labelIndex, access.labelIndex + 1),
        labelAfter = word.substring(access.labelIndex + 1),
        icon = action.ordinal,
        destructive = action.destructive,
        dividerBefore = index > 0 && action.group != actions[index - 1].group,
        value = rowValue,
        shortcut = shortcutTextOf(action = action, keyboardAttached = keyboardAttached),
    )
}

// What:     `fun wholeWindowSongMenuAndFileDetails(...)` wires the window's menu layer and draws File details.
// Why:      The host keeps the menu target, the row bounds and the inspected track; this part turns them into the
//           window's menu properties and callbacks, and opens the generated File details dialog in Android's dialog
//           window so Back and a screen reader still meet a window of its own.
//
// In TS you'd write (pseudocode):
// ```ts
// function wholeWindowSongMenuAndFileDetails(window, menuTarget, menuAnchor, includeTrash, detailsTrack, detailsMeasure,
//   menuStartInset, crease, onMenuSelect, onMenuDismiss, onDetailsDismiss) { /* effects + dialogs */ }
// ```
/** Hands the open song menu to [window], takes its presses, and draws File details over the window. */
@Composable
internal fun wholeWindowSongMenuAndFileDetails(
    // The generated window whose menu layer draws the menu.
    window: WholeWindow,
    // Track whose menu is open, or null when no menu stands.
    menuTarget: TrackMenuTarget?,
    // Window-space bounds of the row that opened the menu, or null when no row reported them.
    menuAnchor: MenuAnchorRect?,
    // Whether the Move to trash row is offered for this song.
    includeTrash: Boolean,
    // Current measure of the menu's song, whose value the File details row shows.
    menuMeasure: TrackMeasure?,
    // Track whose File details dialog is open, or null when none is.
    detailsTrack: Track?,
    // Current measure of the inspected track, shown in File details.
    detailsMeasure: TrackMeasure?,
    // Start inset of the menu heading, rows and dividers on the cover or the inner panes.
    menuStartInset: Dp,
    // The window's fold report, passed through to File details.
    crease: CreaseState,
    // Runs the chosen menu action on the track the menu was opened on.
    onMenuSelect: (TrackMenuAction, TrackMenuTarget) -> Unit,
    // Closes the menu without choosing an action.
    onMenuDismiss: () -> Unit,
    // Closes File details.
    onDetailsDismiss: () -> Unit,
) {
    /** Device density that converts the menu's logical pixels and window pixels. */
    val density = LocalDensity.current
    /** Keyboard kind of this device, which decides whether menu rows show their shortcuts. */
    val keyboardAttached: Boolean = LocalConfiguration.current.keyboard.let { kind ->
        kind != Configuration.KEYBOARD_NOKEYS && kind != Configuration.KEYBOARD_UNDEFINED
    }
    /** Size of the host window in density-independent units, which bounds the menu placement. */
    val windowSize = LocalWindowInfo.current.containerDpSize
    /** Open menu's track, read once so the callbacks below keep the same target. */
    val openTarget: TrackMenuTarget? = menuTarget
    /** Actions offered for the open menu's song, in display order. */
    val actions: List<TrackMenuAction> = remember(includeTrash) { trackMenuActionsFor(includeTrash = includeTrash) }
    /** Value the File details row shows for the open song. */
    val detailsValue: String = remember(menuMeasure) {
        dev.monochromatic.musicplayer.core.measureDetailsValue(menuMeasure)
    }
    /** Rows the generated menu draws, built from the action table for the current keyboard kind. */
    val items: List<S_TrackMenuItem> = remember(actions, detailsValue, keyboardAttached) {
        slintMenuItemsOf(actions = actions, detailsValue = detailsValue, keyboardAttached = keyboardAttached)
    }
    /** Row holding the menu's keyboard ring, or null until a key moves it. */
    var ringRow: Int? by remember(openTarget) { mutableStateOf<Int?>(null) }
    /** Track whose popup this part already asked the window to show, so one opening asks only once. */
    var askedTarget: TrackMenuTarget? by remember { mutableStateOf<TrackMenuTarget?>(null) }
    /** Track whose popup was seen open, so closing by Back or outside reports once. */
    var seenOpenTarget: TrackMenuTarget? by remember { mutableStateOf<TrackMenuTarget?>(null) }
    /** Whether the generated popup reports itself open now. */
    val popupOpen: Boolean = window.state.menuOpen.value
    /** Measured card width in logical pixels, read here so the menu is placed again once the card reports its size. */
    val cardWidthNow: Float = window.state.menuCardWidth.value
    /** Measured card height in logical pixels, read here so the menu is placed again once the card reports its size. */
    val cardHeightNow: Float = window.state.menuCardHeight.value
    /** Reports a popup that closed without a chosen row, such as Back or a tap outside. */
    LaunchedEffect(popupOpen, openTarget) {
        if (openTarget == null) {
            seenOpenTarget = null
        } else if (popupOpen) {
            seenOpenTarget = openTarget
        } else if (seenOpenTarget == openTarget) {
            seenOpenTarget = null
            onMenuDismiss()
        }
    }
    SideEffect {
        if (openTarget == null) {
            if (window.state.trackMenuPopup.isOpen) {
                window.state.trackMenuPopup.close()
            }
            askedTarget = null
        } else {
            /** Measured card width in logical pixels, which the placement keeps inside the window. */
            val cardWidth: Float = cardWidthNow
            /** Measured card height in logical pixels, which the placement flips above the row when needed. */
            val cardHeight: Float = cardHeightNow
            /** Row bounds the menu anchors to, or the window origin when no row reported them. */
            val anchor: MenuAnchorRect = menuAnchor ?: MenuAnchorRect(left = 0, top = 0, right = 0, bottom = 0)
            /** Placement of the menu computed with the same rule the hand-written popup used. */
            val placed = menuAnchorOffset(
                MenuAnchorRequest(
                    anchor = anchor,
                    popupWidth = (cardWidth * density.density).roundToInt(),
                    popupHeight = (cardHeight * density.density).roundToInt(),
                    windowWidth = (windowSize.width.value * density.density).roundToInt(),
                    windowHeight = (windowSize.height.value * density.density).roundToInt(),
                    startInset = with(density) { menuStartInset.roundToPx() },
                ),
            )
            window.state.menuTitle.setIfChanged(trackFileNameOf(openTarget.track.displayPath))
            window.state.menuItems.setIfChanged(items)
            window.state.menuRing.setIfChanged(ringRow ?: -1)
            window.state.menuStartInset.setIfChanged(menuStartInset.value)
            window.state.menuHeadingClearsFold.setIfChanged(true)
            window.state.menuX.setIfChanged(placed.x.toFloat() / density.density)
            window.state.menuY.setIfChanged(placed.y.toFloat() / density.density)
            window.state.menuSelect.f = { index ->
                actions.getOrNull(index)?.let { action -> onMenuSelect(action, openTarget) }
            }
            window.state.menuDismiss.f = { onMenuDismiss() }
            window.state.keyPressed.f = { text, ctrl, meta, alt, shift, repeat, popupOpenNow ->
                if (!popupOpenNow) {
                    false
                } else {
                    when (text) {
                        SlintKey.DownArrow -> {
                            ringRow = menuRowAfter(current = ringRow, count = actions.size, step = 1)
                            true
                        }
                        SlintKey.UpArrow -> {
                            ringRow = menuRowAfter(current = ringRow, count = actions.size, step = -1)
                            true
                        }
                        SlintKey.Return -> {
                            /** Row that holds the ring, or null before the first Down or Up. */
                            val ringed: Int? = ringRow
                            if (ringed == null) {
                                false
                            } else {
                                actions.getOrNull(ringed)?.let { action ->
                                    window.state.trackMenuPopup.close()
                                    onMenuSelect(action, openTarget)
                                }
                                true
                            }
                        }
                        SlintKey.Escape -> {
                            window.state.trackMenuPopup.close()
                            onMenuDismiss()
                            true
                        }
                        else -> {
                            /** Host-shaped key input for the chord and access-letter tables. */
                            val input = HostKeyInput(
                                keyName = hostKeyNameOf(text),
                                ctrl = ctrl,
                                meta = meta,
                                alt = alt,
                                shift = shift,
                                repeat = repeat,
                            )
                            /** Row action of the chord or access letter this key presses, or null when it presses neither. */
                            val action: TrackMenuAction? =
                                menuRowActionFor(input) ?: trackMenuActionForAccessKey(input)
                            if (action == null) {
                                false
                            } else {
                                window.state.trackMenuPopup.close()
                                onMenuSelect(action, openTarget)
                                true
                            }
                        }
                    }
                }
            }
            if (askedTarget != openTarget) {
                ringRow = null
                window.state.menuRing.setIfChanged(-1)
                window.state.trackMenuPopup.show()
                askedTarget = openTarget
            }
        }
    }
    // The popup's own Back dismisses its window; this also runs when the activity receives Back first.
    BackHandler(enabled = openTarget != null) {
        window.state.trackMenuPopup.close()
        onMenuDismiss()
    }
    if (detailsTrack != null) {
        fileDetailsDialog(
            track = detailsTrack,
            measure = detailsMeasure,
            crease = crease,
            onDismiss = onDetailsDismiss,
        )
    }
}

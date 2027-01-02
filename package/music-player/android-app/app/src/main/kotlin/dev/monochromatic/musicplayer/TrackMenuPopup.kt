// The track menu popup hosts the generated TrackMenu from the desktop's menu.slint in Android's own popup window.
// What:     `package dev.monochromatic.musicplayer` places the host beside the other player composables.
// Why:      The generated screen is drawn by the build, so this file only feeds it the song's rows and places its
//           window; the track list imports it without reaching into MainActivity.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer

// What:     `import android.content.res.Configuration` names the keyboard kinds a window can report.
// Why:      Shortcut hints show only with a hardware keyboard attached, and the configuration says whether one is.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Configuration } from "android/content/res";
// ```
import android.content.res.Configuration

// What:     `import androidx.activity.compose.BackHandler` registers the menu's system Back dismissal.
// Why:      Back while the popup stands closes it before the activity sees the press.
//
// In TS you'd write (pseudocode):
// ```ts
// import { BackHandler } from "androidx/activity/compose";
// ```
import androidx.activity.compose.BackHandler

// What:     Imports from `androidx.compose.runtime` bring in the composable marker, snapshot state and side effects.
// Why:      The host remembers the ringed row, the popup's placed origin and the generated state, and writes the
//           generated properties after composition.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Composable, SideEffect, mutableState, useState, useMemo } from "compose/runtime";
// ```
import androidx.compose.runtime.Composable
import androidx.compose.runtime.SideEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue

// What:     Imports from `androidx.compose.ui` bring in the modifier, the configuration, density and window size.
// Why:      The host reads the keyboard, the density for pixel conversions and the host window's height.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Modifier, Dp, IntOffset, IntRect, IntSize, LayoutDirection } from "compose/ui";
// ```
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalConfiguration
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.LocalWindowInfo
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.IntOffset
import androidx.compose.ui.unit.IntRect
import androidx.compose.ui.unit.IntSize
import androidx.compose.ui.unit.LayoutDirection
import androidx.compose.ui.unit.dp

// What:     Imports from `androidx.compose.ui.window` bring in the popup, its position provider and its properties.
// Why:      The menu is its own popup window positioned at its row, and it states its focus and dismissal flags.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Popup, PopupPositionProvider, PopupProperties } from "compose/ui/window";
// ```
import androidx.compose.ui.window.Popup
import androidx.compose.ui.window.PopupPositionProvider
import androidx.compose.ui.window.PopupProperties

// What:     Imports from `dev.monochromatic.musicplayer.core` bring in the action table, the access keys, the
//           placement rule and the keyboard rules.
// Why:      The host builds every row from the one action table, places the window by the pure rule, and answers
//           keys with the same chord and access-letter rules the hand-written popup used.
//
// In TS you'd write (pseudocode):
// ```ts
// import { TrackMenuAction, accessKey, label, menuRowAfter, menuRowActionFor } from "core/TrackMenuAction";
// ```
import dev.monochromatic.musicplayer.core.CREASE_FLOOR_WIDTH_PX
import dev.monochromatic.musicplayer.core.HostKeyInput
import dev.monochromatic.musicplayer.core.MenuAnchorRect
import dev.monochromatic.musicplayer.core.MenuAnchorRequest
import dev.monochromatic.musicplayer.core.TabletopBand
import dev.monochromatic.musicplayer.core.TrackMenuAction
import dev.monochromatic.musicplayer.core.accessKey
import dev.monochromatic.musicplayer.core.label
import dev.monochromatic.musicplayer.core.menuAnchorOffset
import dev.monochromatic.musicplayer.core.menuRowActionFor
import dev.monochromatic.musicplayer.core.menuRowAfter
import dev.monochromatic.musicplayer.core.tabletopBandInPopup
import dev.monochromatic.musicplayer.core.trackMenuActionForAccessKey

// What:     Imports from `dev.monochromatic.musicplayer.generated` bring in the generated TrackMenu and its state.
// Why:      The build writes them from menu.slint, so this host only fills the state and draws the component.
//
// In TS you'd write (pseudocode):
// ```ts
// import { TrackMenu, TrackMenuState, TrackMenuItem } from "./generated/TrackMenu";
// ```
import dev.monochromatic.musicplayer.generated.S_TrackMenuItem
import dev.monochromatic.musicplayer.generated.TrackMenu
import dev.monochromatic.musicplayer.generated.TrackMenuState
import dev.monochromatic.musicplayer.generated.support.SlintKey

// What:     `private val MENU_EDGE_MARGIN: Dp = 0.dp` is the room the card keeps above and below itself in the window.
// Why:      The old hand-written Android popup filled a low window to its edges; the shared menu's desktop
//           default leaves 8 dp, which the Android host does not ask for.
//
// In TS you'd write (pseudocode):
// ```ts
// const MENU_EDGE_MARGIN = 0;
// ```
/** Room the menu card keeps above and below itself in the window, in density-independent units. */
private val MENU_EDGE_MARGIN: Dp = 0.dp

// What:     `private const val MENU_LABEL_WEIGHT: Int = 500` is Material label-large's weight, which the old
//           hand-written rows drew.
// Why:      The shared menu leaves the row labels at the desktop's regular weight (400), so the Android host
//           asks for the medium weight it drew before.
//
// In TS you'd write (pseudocode):
// ```ts
// const MENU_LABEL_WEIGHT = 500;
// ```
/** Weight of the row labels and the inline value, as Material label-large draws them. */
private const val MENU_LABEL_WEIGHT: Int = 500

// What:     `private val MENU_RING_INSET: Dp = 3.dp` is the room the old rows kept inside the card for their ring.
// Why:      The old hand-written rows reserved the 3 dp focus-ring outset on their sides and below the last row;
//           the shared menu draws the ring outside the card instead and leaves this room at zero on the desktop.
//
// In TS you'd write (pseudocode):
// ```ts
// const MENU_RING_INSET = 3;
// ```
/** Space the rows keep inside the card's sides and the card keeps below its last row, in density-independent units. */
private val MENU_RING_INSET: Dp = 3.dp

// What:     `private fun shortcutTextOf(action, keyboardAttached)` is the chord a menu row shows and says.
// Why:      D106 shows each row's chord only with a keyboard attached; the chords are the desktop table's
//           (Play is Enter, shuffle and details have none).
//
// In TS you'd write (pseudocode):
// ```ts
// const shortcutTextOf = (action, keyboardAttached) => !keyboardAttached ? "" :
//   ({ play: "Enter", show: "Ctrl+Shift+E", copy: "Ctrl+Shift+C", trash: "Delete" }[action] ?? "");
// ```
/** Returns the shortcut text of one menu row, or an empty string when no keyboard is attached or the row has none. */
private fun shortcutTextOf(action: TrackMenuAction, keyboardAttached: Boolean): String {
    if (!keyboardAttached) {
        return ""
    }
    return when (action) {
        TrackMenuAction.PLAY -> "Enter"
        TrackMenuAction.SHUFFLE_FROM_HERE -> ""
        TrackMenuAction.DETAILS -> ""
        TrackMenuAction.SHOW_IN_FILE_MANAGER -> "Ctrl+Shift+E"
        TrackMenuAction.COPY_FILENAME -> "Ctrl+Shift+C"
        TrackMenuAction.MOVE_TO_TRASH -> "Delete"
    }
}

// What:     `private fun iconIndexOf(action)` is the glyph index menu.slint draws for one action.
// Why:      The shared file indexes its glyph paths in the same order as the action table, which is the enum's order.
//
// In TS you'd write (pseudocode):
// ```ts
// const iconIndexOf = (action: TrackMenuAction): number => TrackMenuAction[action];
// ```
/** Returns the glyph index of one menu action in the shared menu file. */
private fun iconIndexOf(action: TrackMenuAction): Int = action.ordinal

// What:     `private fun hostKeyNameOf(text)` turns one Slint key text into the host classifier's key name.
// Why:      The generated menu reports keys in Slint's spelling (private-use arrows, a delete character), while
//           the chord table reads DOM-style names, so the one differing name is translated here.
//
// In TS you'd write (pseudocode):
// ```ts
// const hostKeyName = (text: string) => text === "\u007F" ? "Delete" : /^[a-z0-9 ]$/.test(text) ? text : "";
// ```
/** Returns the host key name for one Slint key text, or an empty string when no chord uses it. */
private fun hostKeyNameOf(text: String): String = when (text) {
    SlintKey.Delete -> "Delete"
    else -> if (text.length == 1 && (text[0] in 'a'..'z' || text[0] in '0'..'9')) text else ""
}

// What:     `fun trackMenuPopup(...)` hosts the generated track menu in its own popup window at its row.
// Why:      The caller decides when the menu is open and where its row sits; this host only feeds the generated
//           screen, places the window and reports choices and dismissal.
//
// In TS you'd write (pseudocode):
// ```ts
// function trackMenuPopup(input: {
//   actions: readonly TrackMenuAction[];
//   title: string;
//   detailsValue: string | null;
//   anchor: MenuAnchorRect;
//   onSelect: (action: TrackMenuAction) => void;
//   onDismiss: () => void;
// }): UIElement;
// ```
/**
 * Draws the generated track menu in its own popup window, placed against the row bounds in [anchor].
 *
 * The generated state exists only while this composable stands expanded, so no generated menu class is loaded
 * before the first open. Escape and Back dismiss through the popup window; outside taps dismiss through
 * `dismissOnClickOutside`. Selecting an action only reports it.
 *
 * @param title Track name shown as the one-line heading; longer text ends in an ellipsis.
 * @param detailsValue Peak value drawn after File details; null or blank draws nothing.
 * @param anchor Window-space bounds of the row that opened the menu, which the menu sits under or over.
 * @param startInset Extra start inset for the heading, rows and dividers; 12dp on the inner panel, 0 on the cover.
 * @param expanded Opens or closes the menu; a closed menu draws nothing and builds no state.
 */
@Composable
fun trackMenuPopup(
    actions: List<TrackMenuAction>,
    title: String,
    detailsValue: String?,
    anchor: MenuAnchorRect,
    onSelect: (TrackMenuAction) -> Unit,
    onDismiss: () -> Unit,
    startInset: Dp = 0.dp,
    expanded: Boolean = true,
    modifier: Modifier = Modifier,
) {
    if (!expanded) {
        return
    }
    /** Density used to turn lengths between density-independent units and window pixels. */
    val density = LocalDensity.current
    /** Start inset in window pixels, which the placement rule uses as the menu's leftmost edge. */
    val startInsetPx: Int = with(density) { startInset.roundToPx() }
    /** Edge margin in window pixels, which keeps the card inside the window above and below. */
    val edgeMarginPx: Int = with(density) { MENU_EDGE_MARGIN.roundToPx() }
    /** Height of the host window in logical pixels, which bounds the card. */
    val windowHeightDp: Float = LocalWindowInfo.current.containerDpSize.height.value
    /** Whether a hardware keyboard is attached, which decides whether rows show their shortcuts. */
    val keyboardAttached: Boolean = LocalConfiguration.current.keyboard.let { kind ->
        kind != Configuration.KEYBOARD_NOKEYS && kind != Configuration.KEYBOARD_UNDEFINED
    }
    /** Crease of the host window, which moves the card clear of an upright fold and says the lying band. */
    val crease = rememberCrease()
    /** Left limit past an upright fold's clearance in window pixels, or null when no upright fold crosses. */
    val foldLeftPx: Int? = crease.fold?.let { fold ->
        /** Middle of the upright fold in window pixels. */
        val centrePx = (fold.leftPx + fold.rightPx) / 2f
        /** Half of the clearance past the fold, in window pixels. */
        val clearanceHalfPx = maxOf(CREASE_FLOOR_WIDTH_PX, (fold.rightPx - fold.leftPx).toFloat()) / 2f
        (centrePx + clearanceHalfPx).toInt()
    }
    // What:     `val items` builds one generated row per action.
    // Why:      The label splits around its access letter from the one table, a divider stands before each new
    //           group, and only File details carries its value.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const items = actions.map((action, index) =>
    //   buildItem(action, index > 0 && action.group !== actions[index - 1].group));
    // ```
    /** Generated rows in display order, one per action. */
    val items: List<S_TrackMenuItem> = remember(actions, detailsValue, keyboardAttached) {
        actions.mapIndexed { index, action ->
            /** Access letter of this row and where it sits in its label. */
            val access = accessKey(action)
            /** Label of this row from the one wording table. */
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
                icon = iconIndexOf(action),
                destructive = action.destructive,
                dividerBefore = index > 0 && action.group != actions[index - 1].group,
                value = rowValue,
                shortcut = shortcutTextOf(action = action, keyboardAttached = keyboardAttached),
            )
        }
    }
    // What:     `var popupOrigin` holds where the popup window was placed inside the host window.
    // Why:      The generated rows report their bounds inside the popup's window, so the hinge band has to be said
    //           in that window's pixels before the two can be compared.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [popupOrigin, setPopupOrigin] = useState(null);
    // ```
    /** Where the popup window sits in the host window's pixels, or null before its first placement. */
    var popupOrigin: IntOffset? by remember { mutableStateOf<IntOffset?>(null) }
    /**
     * Position provider that places the menu at its row, clear of an upright fold when the whole card fits beside
     * it, and inside the window's edge margins above and below.
     */
    val positionProvider: PopupPositionProvider = remember(anchor, startInsetPx, edgeMarginPx, foldLeftPx) {
        object : PopupPositionProvider {
            /**
             * Window offset of the menu for this measurement, recorded so the hinge band can be said in the
             * popup's own pixels.
             */
            override fun calculatePosition(
                anchorBounds: IntRect,
                windowSize: IntSize,
                layoutDirection: LayoutDirection,
                popupContentSize: IntSize,
            ): IntOffset {
                /** Placement of the menu computed from the row, the measured menu and the window. */
                val placed = menuAnchorOffset(
                    MenuAnchorRequest(
                        anchor = anchor,
                        popupWidth = popupContentSize.width,
                        popupHeight = popupContentSize.height,
                        windowWidth = windowSize.width,
                        windowHeight = windowSize.height,
                        startInset = startInsetPx,
                    ),
                )
                /** Left edge after the upright fold's clearance, when the whole card fits on its right. */
                val leftEdge: Int = foldLeftPx
                    ?.takeIf { limit -> windowSize.width - limit >= popupContentSize.width }
                    ?.let { limit -> maxOf(placed.x, limit) }
                    ?: placed.x
                /** Lowest top edge that keeps the card inside the bottom edge margin. */
                val lowestTop: Int = maxOf(edgeMarginPx, windowSize.height - edgeMarginPx - popupContentSize.height)
                /** Offset after both clamps, recorded for the band translation. */
                val at = IntOffset(x = leftEdge, y = placed.y.coerceIn(edgeMarginPx, lowestTop))
                popupOrigin = at
                return at
            }
        }
    }
    // What:     `val bandHere` is the hinge band in the popup window's own logical pixels.
    // Why:      Without the translation the band would be compared with bounds measured from another window's zero,
    //           and the rows and heading would hop at the wrong place or not at all.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const bandHere = band && popupOrigin ? inPopup(band, popupOrigin.y) : null;
    // ```
    /** The hinge band in this popup's logical pixels, or null when no lying fold crosses or it is not placed yet. */
    val bandHere: TabletopBand? = LocalTabletopBand.current?.let { band ->
        popupOrigin?.let { origin -> tabletopBandInPopup(band = band, originY = origin.y) }
    }
    /** Row that holds the keyboard ring, or null until the first Down or Up. */
    var activeRow: Int? by remember { mutableStateOf<Int?>(null) }
    // What:     `val state` is the generated menu's state, built only while the menu stands open.
    // Why:      A closed menu must not load the generated screen, so the state is remembered inside this branch.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const state = useMemo(() => new TrackMenuState(), []);
    // ```
    /** Generated menu state, created when the menu opens and forgotten when it closes. */
    val state: TrackMenuState = remember { TrackMenuState() }
    // What:     `SideEffect` writes the generated properties and callbacks after composition.
    // Why:      The generated properties are snapshot state read during the generated screen's composition, so
    //           they are written outside it, with each callback reading the newest host values.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // useEffect(() => { state.title = title; state.items = items; state.ring = activeRow ?? -1; });
    // ```
    SideEffect {
        if (state.title.value != title) state.title.value = title
        if (state.items.value != items) state.items.value = items
        if (state.startInset.value != startInset.value) state.startInset.value = startInset.value
        if (state.windowHeight.value != windowHeightDp) state.windowHeight.value = windowHeightDp
        // Android keeps its old hand-written card: no window margin, the rows' 3 dp ring room inside the card,
        // and Material label-large's medium row weight.
        if (state.edgeMargin.value != MENU_EDGE_MARGIN.value) state.edgeMargin.value = MENU_EDGE_MARGIN.value
        if (state.labelWeight.value != MENU_LABEL_WEIGHT) state.labelWeight.value = MENU_LABEL_WEIGHT
        if (state.ringInset.value != MENU_RING_INSET.value) state.ringInset.value = MENU_RING_INSET.value
        /** Top edge of the hinge band in logical pixels for this frame. */
        val bandTop: Float = (bandHere?.topPx ?: 0).toFloat() / density.density
        /** Bottom edge of the hinge band in logical pixels for this frame. */
        val bandBottom: Float = (bandHere?.bottomPx ?: 0).toFloat() / density.density
        if (state.bandTop.value != bandTop) state.bandTop.value = bandTop
        if (state.bandBottom.value != bandBottom) state.bandBottom.value = bandBottom
        if (!state.headingClearsFold.value) state.headingClearsFold.value = true
        /** Ringed row for the generated screen, -1 while no key has moved it. */
        val ring: Int = activeRow ?: -1
        if (state.ring.value != ring) state.ring.value = ring
        state.select.f = { index -> actions.getOrNull(index)?.let { action -> onSelect(action) } }
        state.dismiss.f = { onDismiss() }
        state.keyDown.f = { text, ctrl, meta, alt, shift, repeat ->
            when (text) {
                SlintKey.DownArrow -> {
                    activeRow = menuRowAfter(current = activeRow, count = actions.size, step = 1)
                    true
                }
                SlintKey.UpArrow -> {
                    activeRow = menuRowAfter(current = activeRow, count = actions.size, step = -1)
                    true
                }
                SlintKey.Return -> {
                    /** Row that holds the ring, or null before the first Down or Up. */
                    val ringed: Int? = activeRow
                    if (ringed == null) {
                        false
                    } else {
                        onSelect(actions[ringed])
                        true
                    }
                }
                SlintKey.Escape -> {
                    onDismiss()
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
                        onSelect(action)
                        true
                    }
                }
            }
        }
    }
    // The host's Back dispatcher closes the menu while it stands; the popup also dismisses on its own Back.
    BackHandler(enabled = true) {
        onDismiss()
    }
    // The generated menu asks for focus in its init, which runs before its focus target is attached, so the host asks
    // again after the first frame; the popup window then holds the keys and Back.
    androidx.compose.runtime.LaunchedEffect(state) {
        androidx.compose.runtime.withFrameNanos { }
        state.focus()
    }
    Popup(
        popupPositionProvider = positionProvider,
        onDismissRequest = onDismiss,
        properties = PopupProperties(focusable = true, dismissOnBackPress = true, dismissOnClickOutside = true),
    ) {
        generatedScreenHost(fold = crease) {
            TrackMenu(state, modifier)
        }
    }
}

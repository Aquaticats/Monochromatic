// The Android host of the player's three top bars, drawn from the shared `.slint` components in
// `desktop-app/ui/bars.slint`: `CoverTopRow`, `UnfoldedFoldersHeader` and `UnfoldedTrackHeader`, with the shared
// `HeaderActions` laid over the header row's reserved places as the desktop window lays it.
package dev.monochromatic.musicplayer

// What:     `import android.os.Environment` brings Android's own music folder name.
// Why:      While no folder is open the trigger's room is empty, and its width probe measures that stand-in name so
//           the Open action keeps its form when a short name arrives.
//
// In TS you'd write (pseudocode):
// ```ts
// const DIRECTORY_MUSIC = 'Music';
// ```
import android.os.Environment

// What:     `import androidx.compose.foundation.layout.Box` stacks the header and the action row in one place.
// Why:      HeaderActions overlays the header's reserved action targets, as the desktop AppWindow places it.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Box } from '@compose/foundation/layout';
// ```
import androidx.compose.foundation.layout.Box

// What:     `import androidx.compose.foundation.layout.WindowInsets` names the window's unobscured edges.
// Why:      The header keeps its text below the status bar and camera cutout.
//
// In TS you'd write (pseudocode):
// ```ts
// import { WindowInsets } from '@compose/foundation/layout';
// ```
import androidx.compose.foundation.layout.WindowInsets

// What:     `import androidx.compose.foundation.layout.fillMaxSize` lets the overlaid action row fill its box.
// Why:      HeaderActions takes the row's width and height from its wrapper.
//
// In TS you'd write (pseudocode):
// ```ts
// import { fillMaxSize } from '@compose/foundation/layout';
// ```
import androidx.compose.foundation.layout.fillMaxSize

// What:     `import androidx.compose.foundation.layout.fillMaxWidth` makes each header span its pane or window.
// Why:      Both the shared rows and the overlaid actions span the width they are given.
//
// In TS you'd write (pseudocode):
// ```ts
// import { fillMaxWidth } from '@compose/foundation/layout';
// ```
import androidx.compose.foundation.layout.fillMaxWidth

// What:     `import androidx.compose.foundation.layout.height` gives a generated header its written row height.
// Why:      The shared component's height comes from its `.slint` bindings, which the wrapper passes to Compose.
//
// In TS you'd write (pseudocode):
// ```ts
// import { height } from '@compose/foundation/layout';
// ```
import androidx.compose.foundation.layout.height

// What:     `import androidx.compose.foundation.layout.padding` moves the overlaid actions down to the row.
// Why:      HeaderActions sits below the top inset and any lying-fold strip, centred in the header's row.
//
// In TS you'd write (pseudocode):
// ```ts
// import { padding } from '@compose/foundation/layout';
// ```
import androidx.compose.foundation.layout.padding

// What:     `import androidx.compose.foundation.layout.safeDrawing` reads the status bar, camera cutout and system
//           bar insets.
// Why:      The shared header's `top-inset` property keeps the row clear of all of them.
//
// In TS you'd write (pseudocode):
// ```ts
// import { safeDrawing } from '@compose/foundation/layout';
// ```
import androidx.compose.foundation.layout.safeDrawing

// What:     `import androidx.compose.runtime.Composable` marks the host wrappers that draw the generated headers.
// Why:      They read Compose locals and platform insets during composition.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Composable } from '@compose/runtime';
// ```
import androidx.compose.runtime.Composable

// What:     `import androidx.compose.runtime.CompositionLocalProvider` supplies the overwritten local values.
// Why:      Each header stands beside hand-written controls, so the generated focus host must let Tab leave it.
//
// In TS you'd write (pseudocode):
// ```ts
// import { CompositionLocalProvider } from '@compose/runtime';
// ```
import androidx.compose.runtime.CompositionLocalProvider

// What:     `import androidx.compose.runtime.DisposableEffect` runs a cleanup when a composable leaves the
//           composition.
// Why:      The Search button's stop is cleared from the host holder when the header goes away, so the host
//           never focuses a stop of a header that is no longer on screen (D79).
//
// In TS you'd write (pseudocode):
// ```ts
// import { useEffect } from 'react';
// ```
import androidx.compose.runtime.DisposableEffect

// What:     `import androidx.compose.runtime.SideEffect` runs after composition commits.
// Why:      Screen state, callbacks, the shared text-size global and the header props are copied after composition,
//           never while it runs.
//
// In TS you'd write (pseudocode):
// ```ts
// import { SideEffect } from '@compose/runtime';
// ```
import androidx.compose.runtime.SideEffect

// What:     `import androidx.compose.runtime.remember` keeps one generated header state across redraws.
// Why:      A fold change, a text-size change or a turn of the device must update the same state object.
//
// In TS you'd write (pseudocode):
// ```ts
// import { remember } from '@compose/runtime';
// ```
import androidx.compose.runtime.remember

// What:     `import androidx.compose.ui.Modifier` carries the wrapper's size and caller modifier.
// Why:      Each generated component takes Compose's modifier chain.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Modifier } from '@compose/ui';
// ```
import androidx.compose.ui.Modifier

// What:     `import androidx.compose.ui.platform.LocalDensity` converts the insets and band pixels to logical pixels.
// Why:      Slint lengths are logical pixels, which are dp on this app.
//
// In TS you'd write (pseudocode):
// ```ts
// import { LocalDensity } from '@compose/ui/platform';
// ```
import androidx.compose.ui.platform.LocalDensity

// What:     `import androidx.compose.ui.platform.LocalWindowInfo` reads the window size in dp.
// Why:      The deck label answers are installed before the header draws, with the window width as their
//           before-layout width, as the whole window installs them.
//
// In TS you'd write (pseudocode):
// ```ts
// import { windowWidth } from "@compose/ui/platform";
// ```
import androidx.compose.ui.platform.LocalWindowInfo

// What:     `import androidx.compose.ui.unit.dp` turns logical pixel counts into Compose dp values.
// Why:      Compose layout modifiers take dp.
//
// In TS you'd write (pseudocode):
// ```ts
// import { dp } from '@compose/ui/unit';
// ```
import androidx.compose.ui.unit.dp

// What:     `import dev.monochromatic.musicplayer.core.CreaseState` carries the window's fold report.
// Why:      The generated screen host follows the same fold the handwritten screens read.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { CreaseState } from './core/CreaseReading';
// ```
import dev.monochromatic.musicplayer.core.CreaseState

// What:     `import dev.monochromatic.musicplayer.core.CreaseSource` names where the fold answer came from.
// Why:      The no-fold default used outside the host names the platform tracker's own source.
//
// In TS you'd write (pseudocode):
// ```ts
// import { CreaseSource } from './core/CreaseReading';
// ```
import dev.monochromatic.musicplayer.core.CreaseSource

// What:     `import dev.monochromatic.musicplayer.generated.CoverTopRow` is the generated folded cover header.
// Why:      The Android cover draws the shared component instead of a handwritten copy.
//
// In TS you'd write (pseudocode):
// ```ts
// import { CoverTopRow } from './generated/CoverTopRow';
// ```
import dev.monochromatic.musicplayer.generated.CoverTopRow

// What:     `import dev.monochromatic.musicplayer.generated.CoverTopRowState` holds the folded cover header's props.
// Why:      The host fills its folder title, picker state, inset and fold band on that record.
//
// In TS you'd write (pseudocode):
// ```ts
// import { CoverTopRowState } from './generated/CoverTopRow';
// ```
import dev.monochromatic.musicplayer.generated.CoverTopRowState

// What:     `import dev.monochromatic.musicplayer.generated.HeaderActions` is the generated search and settings row.
// Why:      Both player layouts overlay the same shared actions at the end of the header.
//
// In TS you'd write (pseudocode):
// ```ts
// import { HeaderActions } from './generated/HeaderActions';
// ```
import dev.monochromatic.musicplayer.generated.HeaderActions

// What:     `import dev.monochromatic.musicplayer.generated.HeaderActionsState` holds the action row's props.
// Why:      The host fills its show-search flag, search spacer and the two callbacks.
//
// In TS you'd write (pseudocode):
// ```ts
// import { HeaderActionsState } from './generated/HeaderActions';
// ```
import dev.monochromatic.musicplayer.generated.HeaderActionsState

// What:     `import dev.monochromatic.musicplayer.generated.TextSize` is the shared `.slint` text-size global.
// Why:      The unfolded pane headers read the app's saved pane-title size from it.
//
// In TS you'd write (pseudocode):
// ```ts
// import { TextSize } from './generated/TextSize';
// ```
import dev.monochromatic.musicplayer.generated.TextSize

// What:     `import dev.monochromatic.musicplayer.generated.UnfoldedFoldersHeader` is the generated left pane header.
// Why:      The Android unfolded player draws the shared header with the Open action.
//
// In TS you'd write (pseudocode):
// ```ts
// import { UnfoldedFoldersHeader } from './generated/UnfoldedFoldersHeader';
// ```
import dev.monochromatic.musicplayer.generated.UnfoldedFoldersHeader

// What:     `import dev.monochromatic.musicplayer.generated.UnfoldedFoldersHeaderState` holds its props.
// Why:      The host fills its title, end clearance, top inset, fold band and Open callback.
//
// In TS you'd write (pseudocode):
// ```ts
// import { UnfoldedFoldersHeaderState } from './generated/UnfoldedFoldersHeader';
// ```
import dev.monochromatic.musicplayer.generated.UnfoldedFoldersHeaderState

// What:     `import dev.monochromatic.musicplayer.generated.UnfoldedTrackHeader` is the generated right pane header.
// Why:      The Android unfolded player draws the shared header with its reserved action places.
//
// In TS you'd write (pseudocode):
// ```ts
// import { UnfoldedTrackHeader } from './generated/UnfoldedTrackHeader';
// ```
import dev.monochromatic.musicplayer.generated.UnfoldedTrackHeader

// What:     `import dev.monochromatic.musicplayer.generated.UnfoldedTrackHeaderState` holds its props.
// Why:      The host fills its folder title, title visibility, start clearance, inset, fold band and search flag.
//
// In TS you'd write (pseudocode):
// ```ts
// import { UnfoldedTrackHeaderState } from './generated/UnfoldedTrackHeader';
// ```
import dev.monochromatic.musicplayer.generated.UnfoldedTrackHeaderState

// What:     `import dev.monochromatic.musicplayer.generated.support.LocalSlintFocusWholeWindow` names the host scope.
// Why:      The headers stand beside the hand-written lists and deck, so Tab leaves a generated area at its edge.
//
// In TS you'd write (pseudocode):
// ```ts
// import { LocalSlintFocusWholeWindow } from './generated/support/SlintFocusHost';
// ```
import dev.monochromatic.musicplayer.generated.support.LocalSlintFocusWholeWindow

// What:     `internal val NO_CREASE` is the no-fold window report wrappers use when no host passes one.
// Why:      The headers read their fold band and clearance from props, so building them in a preview, a test, or
//           the starting player needs no extra window-layout subscription.
//
// In TS you'd write (pseudocode):
// ```ts
// const NO_CREASE = { present: false, reportedWidthPx: 0, fold: null, source: CreaseSource.FoldingFeature,
//   tabletopBand: null };
// ```
/** The no-fold window report the header wrappers read when no host passes one. */
internal val NO_CREASE: CreaseState = CreaseState(
    present = false,
    reportedWidthPx = 0f,
    fold = null,
    source = CreaseSource.FOLDING_FEATURE,
    tabletopBand = null,
)

/** Visible height and glyph-only circle side in dp of the old Material Open button (D208's 16 dp sides stay). */
private const val HEADER_OPEN_DISC_DP: Float = 48f

/** Glyph-only icon side in dp of the old Material icon-only Open button. */
private const val HEADER_OPEN_GLYPH_DP: Float = 24f

/** Vertical label padding in dp above and below the old Material button's word. */
private const val HEADER_OPEN_LABEL_PADDING_DP: Float = 8f

/** Height in dp of Android's old Material top bar, below the system bars. */
private const val HEADER_TOP_BAR_HEIGHT_DP: Float = 56f

/** Extra vertical room in dp around the controls of Android's old top bar. */
private const val HEADER_TOP_BAR_ROOM_DP: Float = 0f

/** Line height in dp of the old Material cover title at 100 percent text. */
private const val HEADER_TITLE_LINE_DP: Float = 24f

/** Line height in dp of the old Material pane titles at 100 percent text. */
private const val HEADER_PANE_TITLE_LINE_DP: Float = 28f

/** Gap in dp the old unfolded right header kept between its title and the action targets. */
private const val HEADER_TITLE_ACTION_GAP_DP: Float = 8f

/**
 * Publishes the Search button's generated focus stop to the host holder, and clears it when the header goes.
 *
 * What:     `fun publishSearchButtonFocus(holder, actions)` hands the stop the header drew this composition to
 *           the holder the host reads, and sets it back to null when the header leaves the composition.
 * Why:      The host cannot attach its own Compose focus requester to the generated button, and the header is
 *           gone from the composition while Search is open, so the stop that takes the keyboard back can only be
 *           the one the returning header draws; publishing it from the composition's side effect and clearing it
 *           on dispose keeps the host from ever focusing a disposed header's stop (D79).
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * function publishSearchButtonFocus(holder, actions) {
 *   useEffect(() => { holder.stop = actions.searchStop ?? null; return () => { holder.stop = null; }; }, [actions]);
 * }
 * ```
 *
 * @param holder the host's holder, or null outside the host, where nobody asks for the return
 * @param actions the generated Search and Settings row whose stop the header just drew
 */
@Composable
internal fun publishSearchButtonFocus(holder: SearchButtonFocusHolder?, actions: HeaderActionsState) {
    if (holder == null) {
        return
    }
    DisposableEffect(holder) {
        onDispose {
            holder.stop = null
        }
    }
    SideEffect {
        holder.stop = actions.scope_HeaderActions_iconTargetState?.stop
    }
}

/** Returns the top unobscured inset of the window in logical pixels, including the camera cutout. */
@Composable
private fun topSafeInsetDp(): Float {
    /** Device density and font scale of this composition. */
    val density = LocalDensity.current
    return WindowInsets.safeDrawing.getTop(density) / density.density
}

/** Returns the lying fold band's top and bottom in logical pixels, or zeroes when the window has none. */
@Composable
private fun tabletopBandDp(): Pair<Float, Float> {
    /** Device density of this composition. */
    val density = LocalDensity.current.density
    /** The widened hinge band the player provides, or null when the device is not half-opened. */
    val band = LocalTabletopBand.current ?: return 0f to 0f
    return (band.topPx.toFloat() / density) to (band.bottomPx.toFloat() / density)
}

/**
 * Draws the cover screen's top row: the folder title trigger with its caret, the Open pill and the overlaid
 * Search and Settings actions, all from the shared `CoverTopRow` and `HeaderActions` components.
 *
 * The row pads itself for the status bar and camera cutout, so the caller places it at the top of the screen
 * without extra inset.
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
 * @param fold the window's fold report, which the generated screen host answers with
 */
@Composable
internal fun coverTopRow(
    folderTitle: String?,
    pickerOpen: Boolean,
    onToggleFolderPicker: () -> Unit,
    onOpen: () -> Unit,
    onSettings: () -> Unit,
    onSearch: (() -> Unit)?,
    modifier: Modifier = Modifier,
    folderPickerEnabled: Boolean = true,
    fold: CreaseState = NO_CREASE,
) {
    /** Whether the shared Search action shows. */
    val showSearch: Boolean = onSearch != null
    /** The name the title width probe measures; Android's music folder stands in for no folder open. */
    val titleProbe: String = folderTitle ?: Environment.DIRECTORY_MUSIC
    /** Top unobscured inset in logical pixels. */
    val topInsetDp: Float = topSafeInsetDp()
    /** Top and bottom of a lying fold's hinge band in logical pixels. */
    val band = tabletopBandDp()
    /** The generated cover header's state, kept across redraws. */
    val state: CoverTopRowState = remember {
        CoverTopRowState().apply {
            this.folderTitle.value = titleProbe
            this.pickerOpen.value = pickerOpen
            this.showSearch.value = showSearch
            this.showTrigger.value = folderTitle != null
            this.triggerEnabled.value = folderPickerEnabled
            this.topInset.value = topInsetDp
            this.bandTop.value = band.first
            this.bandBottom.value = band.second
            // Android's old Material geometry: the 48 dp visible Open button and 24 dp glyph-only icon.
            this.openPillDisc.value = HEADER_OPEN_DISC_DP
            this.openGlyphOnlySize.value = HEADER_OPEN_GLYPH_DP
            this.openPillLabelPadding.value = HEADER_OPEN_LABEL_PADDING_DP
            this.rowMinHeight.value = HEADER_TOP_BAR_HEIGHT_DP
            this.verticalPadding.value = HEADER_TOP_BAR_ROOM_DP
            this.titleLine.value = HEADER_TITLE_LINE_DP
            togglePicker.f = { _ -> onToggleFolderPicker() }
            open.f = { onOpen() }
        }
    }
    /** The generated Search and Settings row's state, kept across redraws. */
    val actions: HeaderActionsState = remember {
        HeaderActionsState().apply {
            this.showSearch.value = showSearch
            searchSpacer.bind { state.searchSpacer.value }
            search.f = { onSearch?.invoke() }
            settings.f = { onSettings() }
        }
    }
    // Read the row height and the action row's place during composition, so a fold change or a text-size
    // change moves them.
    /** Height of the whole header row, including the top inset and any fold strip. */
    val totalHeightDp: Float = state.height.value
    /** Height of the header row without the top inset and fold strip. */
    val rowHeightDp: Float = state.rowHeight.value
    /** Top edge of the overlaid Search and Settings actions below the inset and fold strip. */
    val actionsTopDp: Float = state.topInset.value + state.foldShift.value
    /** The host holder the Search button's stop is published to, or null outside the host. */
    val searchButtonFocus: SearchButtonFocusHolder? = HostKeyLocalSearchButtonFocus.current
    SideEffect {
        // Copy what changed after composition, never while it runs.
        if (state.folderTitle.value != titleProbe) state.folderTitle.value = titleProbe
        if (state.pickerOpen.value != pickerOpen) state.pickerOpen.value = pickerOpen
        if (state.showSearch.value != showSearch) state.showSearch.value = showSearch
        if (state.showTrigger.value != (folderTitle != null)) state.showTrigger.value = folderTitle != null
        if (state.triggerEnabled.value != folderPickerEnabled) state.triggerEnabled.value = folderPickerEnabled
        if (state.topInset.value != topInsetDp) state.topInset.value = topInsetDp
        if (state.bandTop.value != band.first) state.bandTop.value = band.first
        if (state.bandBottom.value != band.second) state.bandBottom.value = band.second
        state.togglePicker.f = { _ -> onToggleFolderPicker() }
        state.open.f = { onOpen() }
        if (actions.showSearch.value != showSearch) actions.showSearch.value = showSearch
        actions.search.f = { onSearch?.invoke() }
        actions.settings.f = { onSettings() }
    }
    publishSearchButtonFocus(searchButtonFocus, actions)
    generatedScreenHost(fold = fold) {
        // The header's middle cut is answered before it draws, so no layout waits for a callback (D226).
        deckLabelAnswers(widthBeforeLayout = LocalWindowInfo.current.containerDpSize.width.value)
        CompositionLocalProvider(LocalSlintFocusWholeWindow provides false) {
            Box(modifier = modifier.fillMaxWidth().height(totalHeightDp.dp)) {
                CoverTopRow(state, Modifier.fillMaxWidth().height(totalHeightDp.dp))
                Box(
                    modifier = Modifier
                        .fillMaxWidth()
                        .padding(top = actionsTopDp.dp)
                        .height(rowHeightDp.dp),
                ) {
                    HeaderActions(actions, Modifier.fillMaxSize())
                }
            }
        }
    }
}

/**
 * Draws the unfolded left pane header: the opened folder's name beside the shared Open action.
 *
 * @param title name of the opened folder, elided before it would run under the Open action
 * @param onOpen invoked when the Open action is tapped
 * @param modifier outer modifier applied to the header
 * @param fold the window's fold report, which the generated screen host answers with
 */
@Composable
internal fun unfoldedFoldersHeader(
    title: String,
    onOpen: () -> Unit,
    modifier: Modifier = Modifier,
    fold: CreaseState = NO_CREASE,
) {
    /** Top unobscured inset in logical pixels. */
    val topInsetDp: Float = topSafeInsetDp()
    /** Top and bottom of a lying fold's hinge band in logical pixels. */
    val band = tabletopBandDp()
    /** Room the title and the Open action keep from the pane's end edge beside a crease. */
    val endInsetDp: Float = LocalPaneEndClearance.current.value
    /** The saved pane-title size in sp, which the shared header reads from the TextSize global. */
    val paneTitleSp: Float = LocalAppTextSizes.current.paneTitleSp.toFloat()
    /** The generated left pane header's state, kept across redraws. */
    val state: UnfoldedFoldersHeaderState = remember {
        UnfoldedFoldersHeaderState().apply {
            this.title.value = title
            this.endInset.value = endInsetDp
            this.topInset.value = topInsetDp
            this.bandTop.value = band.first
            this.bandBottom.value = band.second
            // Android's old Material geometry: the 48 dp visible Open button and 24 dp glyph-only icon.
            this.openPillDisc.value = HEADER_OPEN_DISC_DP
            this.openGlyphOnlySize.value = HEADER_OPEN_GLYPH_DP
            this.openPillLabelPadding.value = HEADER_OPEN_LABEL_PADDING_DP
            this.rowMinHeight.value = HEADER_TOP_BAR_HEIGHT_DP
            this.verticalPadding.value = HEADER_TOP_BAR_ROOM_DP
            this.titleLine.value = HEADER_PANE_TITLE_LINE_DP
            open.f = { onOpen() }
        }
    }
    // Read the row height during composition, so a fold change or text-size change moves the rows after it.
    /** Height of the whole header row, including the top inset and any fold strip. */
    val totalHeightDp: Float = state.height.value
    SideEffect {
        // Copy what changed after composition, never while it runs.
        if (state.title.value != title) state.title.value = title
        if (state.endInset.value != endInsetDp) state.endInset.value = endInsetDp
        if (state.topInset.value != topInsetDp) state.topInset.value = topInsetDp
        if (state.bandTop.value != band.first) state.bandTop.value = band.first
        if (state.bandBottom.value != band.second) state.bandBottom.value = band.second
        state.open.f = { onOpen() }
        if (TextSize.paneTitle.value != paneTitleSp) TextSize.paneTitle.value = paneTitleSp
    }
    generatedScreenHost(fold = fold) {
        // The header's middle cut is answered before it draws, so no layout waits for a callback (D226).
        deckLabelAnswers(widthBeforeLayout = LocalWindowInfo.current.containerDpSize.width.value)
        CompositionLocalProvider(LocalSlintFocusWholeWindow provides false) {
            Box(modifier = modifier.fillMaxWidth().height(totalHeightDp.dp)) {
                UnfoldedFoldersHeader(state, Modifier.fillMaxWidth().height(totalHeightDp.dp))
            }
        }
    }
}

/**
 * Draws the unfolded right pane header: the folder title and the overlaid shared Search and Settings actions.
 *
 * @param folderTitle name of the folder whose tracks the pane lists
 * @param onSettings invoked when the settings button is tapped
 * @param onSearch invoked when the search button is tapped, or null to hide the search button
 * @param modifier outer modifier applied to the row
 * @param fold the window's fold report, which the generated screen host answers with
 */
@Composable
internal fun unfoldedTrackHeader(
    folderTitle: String,
    onSettings: () -> Unit,
    onSearch: (() -> Unit)?,
    modifier: Modifier = Modifier,
    fold: CreaseState = NO_CREASE,
) {
    /** Whether the shared Search action shows. */
    val showSearch: Boolean = onSearch != null
    /** Whether a folder name exists to draw as the heading; an empty heading would stop a screen reader for nothing. */
    val showTitle: Boolean = folderTitle.isNotEmpty()
    /** Top unobscured inset in logical pixels. */
    val topInsetDp: Float = topSafeInsetDp()
    /** Top and bottom of a lying fold's hinge band in logical pixels. */
    val band = tabletopBandDp()
    /** Room the title keeps from the pane's start edge beside a crease. */
    val startInsetDp: Float = LocalPaneStartClearance.current.value
    /** The saved pane-title size in sp, which the shared header reads from the TextSize global. */
    val paneTitleSp: Float = LocalAppTextSizes.current.paneTitleSp.toFloat()
    /** The generated right pane header's state, kept across redraws. */
    val state: UnfoldedTrackHeaderState = remember {
        UnfoldedTrackHeaderState().apply {
            this.folderTitle.value = folderTitle
            this.showTitle.value = showTitle
            this.showSearch.value = showSearch
            this.startInset.value = startInsetDp
            this.topInset.value = topInsetDp
            this.bandTop.value = band.first
            this.bandBottom.value = band.second
            // Android's old Material geometry: the 56 dp top bar and the 8 dp gap before the actions.
            this.rowMinHeight.value = HEADER_TOP_BAR_HEIGHT_DP
            this.verticalPadding.value = HEADER_TOP_BAR_ROOM_DP
            this.titleLine.value = HEADER_PANE_TITLE_LINE_DP
            this.titleActionGap.value = HEADER_TITLE_ACTION_GAP_DP
        }
    }
    /** The generated Search and Settings row's state, kept across redraws. */
    val actions: HeaderActionsState = remember {
        HeaderActionsState().apply {
            this.showSearch.value = showSearch
            search.f = { onSearch?.invoke() }
            settings.f = { onSettings() }
        }
    }
    // Read the row height and the action row's place during composition, so a fold change or a text-size
    // change moves them.
    /** Height of the whole header row, including the top inset and any fold strip. */
    val totalHeightDp: Float = state.height.value
    /** Height of the header row without the top inset and fold strip. */
    val rowHeightDp: Float = state.rowHeight.value
    /** Top edge of the overlaid Search and Settings actions below the inset and fold strip. */
    val actionsTopDp: Float = state.topInset.value + state.foldShift.value
    /** The host holder the Search button's stop is published to, or null outside the host. */
    val searchButtonFocus: SearchButtonFocusHolder? = HostKeyLocalSearchButtonFocus.current
    SideEffect {
        // Copy what changed after composition, never while it runs.
        if (state.folderTitle.value != folderTitle) state.folderTitle.value = folderTitle
        if (state.showTitle.value != showTitle) state.showTitle.value = showTitle
        if (state.showSearch.value != showSearch) state.showSearch.value = showSearch
        if (state.startInset.value != startInsetDp) state.startInset.value = startInsetDp
        if (state.topInset.value != topInsetDp) state.topInset.value = topInsetDp
        if (state.bandTop.value != band.first) state.bandTop.value = band.first
        if (state.bandBottom.value != band.second) state.bandBottom.value = band.second
        if (actions.showSearch.value != showSearch) actions.showSearch.value = showSearch
        actions.search.f = { onSearch?.invoke() }
        actions.settings.f = { onSettings() }
        if (TextSize.paneTitle.value != paneTitleSp) TextSize.paneTitle.value = paneTitleSp
    }
    publishSearchButtonFocus(searchButtonFocus, actions)
    generatedScreenHost(fold = fold) {
        // The header's middle cut is answered before it draws, so no layout waits for a callback (D226).
        deckLabelAnswers(widthBeforeLayout = LocalWindowInfo.current.containerDpSize.width.value)
        CompositionLocalProvider(LocalSlintFocusWholeWindow provides false) {
            Box(modifier = modifier.fillMaxWidth().height(totalHeightDp.dp)) {
                UnfoldedTrackHeader(state, Modifier.fillMaxWidth().height(totalHeightDp.dp))
                Box(
                    modifier = Modifier
                        .fillMaxWidth()
                        .padding(top = actionsTopDp.dp)
                        .height(rowHeightDp.dp),
                ) {
                    HeaderActions(actions, Modifier.fillMaxSize())
                }
            }
        }
    }
}

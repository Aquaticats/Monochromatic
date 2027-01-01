// Host of the generated whole window (D213): draws the shared AppWindow from the desktop's app_window.slint over the
// app's real controller, with Android's own lazy list in the place the generator leaves to the app (D214). The app of
// today draws the hand-written host until the switch below turns this one on.

// What:     `package dev.monochromatic.musicplayer` places this host beside the controller and the screens it drives.
// Why:      The host calls the controller and the generated window, both of which live in this app module.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer

// What:     `import android.content.Context` types the context the saved settings are read through.
// Why:      Auto-play, app volume and the four text sizes live in the session store, which takes a Context.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Context } from "android/content";
// ```
import android.content.Context

// What:     `import androidx.activity.compose.BackHandler` intercepts Android's system Back off the player.
// Why:      Back returns from Settings to the player, as the hand-written host does.
//
// In TS you'd write (pseudocode):
// ```ts
// import { BackHandler } from "androidx/activity/compose";
// ```
import androidx.activity.compose.BackHandler

// What:     `import androidx.compose.foundation.layout.Box` and `fillMaxSize` give the window one full-size parent.
// Why:      The generated window fills the size the layout solver gives it.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Box, fillMaxSize } from "@compose/foundation/layout";
// ```
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.safeDrawing
import androidx.compose.foundation.layout.windowInsetsPadding

// What:     `import androidx.compose.runtime.Composable` marks the function that draws the window.
// Why:      Compose builds and redraws the screen from it.
//
// In TS you'd write (pseudocode):
// ```ts
// // a React component function
// ```
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.SideEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue

// What:     `import androidx.compose.ui.Modifier` carries the window's fill size.
// Why:      The generated AppWindow takes an outer modifier from its host.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Modifier } from "@compose/ui";
// ```
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext

// What:     `import dev.monochromatic.musicplayer.core.FeedbackMessage` is one transient message the overlay draws.
// Why:      The host maps the feedback queue's visible messages into the shared overlay records.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { FeedbackMessage } from "./core/FeedbackQueue";
// ```
import dev.monochromatic.musicplayer.core.FeedbackMessage
import dev.monochromatic.musicplayer.core.FULL_APP_VOLUME_PERCENT
import dev.monochromatic.musicplayer.core.RailSection
import dev.monochromatic.musicplayer.core.SameList
import dev.monochromatic.musicplayer.core.TemplateKind
import dev.monochromatic.musicplayer.core.TextSizeElement
import dev.monochromatic.musicplayer.core.TextSizes
import dev.monochromatic.musicplayer.core.TrackListEntry
import dev.monochromatic.musicplayer.core.autoPlayOnSelectSupportingText
import dev.monochromatic.musicplayer.core.buildPlayerContent
import dev.monochromatic.musicplayer.core.libraryDisplayName
import dev.monochromatic.musicplayer.core.railFor
import dev.monochromatic.musicplayer.core.textSizeSpokenSummary
import dev.monochromatic.musicplayer.core.textSizeSummary

// What:     `import dev.monochromatic.musicplayer.generated.AppWindow` and its state are the generated whole window.
// Why:      The build writes them from the desktop's app_window.slint.
//
// In TS you'd write (pseudocode):
// ```ts
// import { AppWindow, AppWindowState } from "./generated/AppWindow";
// ```
import dev.monochromatic.musicplayer.generated.AppWindow
import dev.monochromatic.musicplayer.generated.AppWindowState
import dev.monochromatic.musicplayer.generated.S_FeedbackItem
import dev.monochromatic.musicplayer.generated.S_FolderRailCell
import dev.monochromatic.musicplayer.generated.S_SettingsTemplateRow
import dev.monochromatic.musicplayer.generated.S_TrackListRow
import dev.monochromatic.musicplayer.generated.TextSize
import dev.monochromatic.musicplayer.generated.TrackListPaneApp
import dev.monochromatic.musicplayer.generated.TrackListPaneState
import dev.monochromatic.musicplayer.generated.support.Prop
import dev.monochromatic.musicplayer.queue.PlaybackMode

// What:     `import dev.monochromatic.musicplayer.core.TrackRowLineSource` is the source of a row's supporting line.
// Why:      The hand-written list and the generated window draw the same rows.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { TrackRowLineSource } from "./core/TrackRowLineSource";
// ```
import dev.monochromatic.musicplayer.core.TrackRowLineSource

// What:     `internal const val WHOLE_WINDOW_FROM_SLINT_ENABLED` is the one switch of the whole-window host.
// Why:      Off by default, the app draws the hand-written host unchanged; turning it on shows the generated window.
//
// In TS you'd write (pseudocode):
// ```ts
// const WHOLE_WINDOW_FROM_SLINT_ENABLED = false;
// ```
/** Whether the player screen draws the generated `AppWindow` instead of the hand-written host. */
internal const val WHOLE_WINDOW_FROM_SLINT_ENABLED: Boolean = false

/** Route number of the player page in the generated window. */
private const val ROUTE_PLAYER: Int = 0

/** Route number of the Search page in the generated window. */
private const val ROUTE_SEARCH: Int = 1

/** Route number of the Settings page in the generated window. */
private const val ROUTE_SETTINGS: Int = 2

/** Least route number of a Settings number page, whose Back returns to the Settings list first. */
private const val FIRST_NUMBER_PAGE_ROUTE: Int = 4

// What:     `private fun Prop<T>.setIfChanged(next)` writes a generated property only when it changed.
// Why:      Every generated Prop is Compose state, so an unchanged write would redraw for nothing.
//
// In TS you'd write (pseudocode):
// ```ts
// function setIfChanged(prop, value) { if (prop.value !== value) prop.value = value; }
// ```
/** Writes [next] into this property unless it already holds it. */
private fun <T> Prop<T>.setIfChanged(next: T) {
    if (value != next) {
        value = next
    }
}

// What:     `private class WholeWindowTrackListHost` holds the rows the app-drawn song list draws.
// Why:      The app-drawn interface receives no parameters, so the host shares its model through this object.
//
// In TS you'd write (pseudocode):
// ```ts
// class WholeWindowTrackListHost { entries: TrackListEntry[] = []; }
// ```
/** Holds the entries of the shown folder, shared with the app-drawn song list. */
private class WholeWindowTrackListHost {
    /** Rows of the shown folder, in list order. */
    var entries: List<TrackListEntry> = emptyList()
}

// What:     `private class GeneratedTrackListApp` draws the song list in Android's own lazy list.
// Why:      D214 leaves the song list's body to the app while the window around it is generated.
//
// In TS you'd write (pseudocode):
// ```ts
// class GeneratedTrackListApp implements TrackListPaneApp {
//   TrackListPane(state, modifier) { return <TrackList entries={host.entries} onPlay={state.play} />; }
// }
// ```
/** Draws the shared song list place with Android's own lazy list. */
private class GeneratedTrackListApp(
    /** Host values shared with the wrapper. */
    private val host: WholeWindowTrackListHost,
) : TrackListPaneApp {
    /** Draws Android's lazy list of the shown folder's rows. */
    @Composable
    override fun TrackListPane(state: TrackListPaneState, modifier: Modifier) {
        // The window keeps a copy of the list in the layout it is not showing; that copy draws nothing.
        if (!state.active.value) {
            Box(modifier)
            return
        }
        // The hand-written list draws the rows and reports a tapped row through the window's callback.
        trackListPane(
            entries = host.entries,
            onPlay = { index -> state.play.f?.invoke(index) },
            modifier = modifier,
        )
    }
}

// What:     `private fun slintRowsOf(entries)` turns the app's page rows into the shared track-row records.
// Why:      The window's public track-rows property speaks the shared Slint struct.
//
// In TS you'd write (pseudocode):
// ```ts
// function slintRowsOf(entries: TrackListEntry[]): S_TrackListRow[] { /* map rows and headers */ }
// ```
/** Returns the shared record of each entry: a track row with its index, or a subfolder header. */
private fun slintRowsOf(entries: List<TrackListEntry>): List<S_TrackListRow> = entries.map { entry ->
    when (entry) {
        is TrackListEntry.RowEntry -> S_TrackListRow(
            kind = 0,
            title = entry.row.title,
            supporting = entry.row.supportingLine.orEmpty(),
            current = entry.row.isCurrent,
            index = entry.row.indexInLibrary,
        )
        is TrackListEntry.HeaderEntry -> S_TrackListRow(
            kind = 1,
            title = entry.name,
            supporting = if (entry.trackCount == 1) "1 track" else "${entry.trackCount} tracks",
            current = false,
            index = -1,
        )
    }
}

// What:     `private fun slintRailCellsOf(sections)` flattens the rail sections into the shared rail records.
// Why:      The generated folder picker draws its rail from these cells.
//
// In TS you'd write (pseudocode):
// ```ts
// function slintRailCellsOf(sections: RailSection[]): S_FolderRailCell[] { /* flatten cells */ }
// ```
/** Returns every rail cell in rail order, with the first cell of each later section marked. */
private fun slintRailCellsOf(sections: List<RailSection>): List<S_FolderRailCell> = buildList {
    sections.forEachIndexed { sectionIndex, section ->
        section.cells.forEachIndexed { cellIndex, cell ->
            add(
                S_FolderRailCell(
                    key = cell.key,
                    label = cell.label,
                    sectionStart = sectionIndex > 0 && cellIndex == 0,
                ),
            )
        }
    }
}

// What:     `private fun railCellContaining(sections, folder)` finds the rail cell that lists a folder.
// Why:      The window highlights the current folder's cell.
//
// In TS you'd write (pseudocode):
// ```ts
// function railCellContaining(sections, folder) {
//   return sections.flatMap((s) => s.cells).find((c) => c.names.includes(folder))?.key ?? "";
// }
// ```
/** Returns the key of the rail cell listing [folder], or empty when none does. */
private fun railCellContaining(sections: List<RailSection>, folder: String?): String {
    if (folder == null) {
        return ""
    }
    return sections.flatMap { section -> section.cells }
        .firstOrNull { cell -> folder in cell.names }?.key.orEmpty()
}

// What:     `private fun slintSettingsRowsOf(templates)` builds the Settings template rows from the saved templates.
// Why:      The generated Settings page lists each template with its applied line.
//
// In TS you'd write (pseudocode):
// ```ts
// function slintSettingsRowsOf(templates): S_SettingsTemplateRow[] { return TemplateKind.entries.map(...); }
// ```
/** Returns one Settings row for each template kind, with its label and applied line. */
private fun slintSettingsRowsOf(lines: Map<TemplateKind, String>): List<S_SettingsTemplateRow> =
    TemplateKind.entries.map { kind ->
        S_SettingsTemplateRow(
            icon = if (kind == TemplateKind.TRACK_ROWS) "queue_music" else "play_circle",
            label = kind.label,
            line = lines[kind].orEmpty(),
        )
    }

// What:     `private fun slintFeedbackOf(messages)` turns the visible messages into the shared feedback records.
// Why:      The generated overlay draws the same messages the hand-written one does.
//
// In TS you'd write (pseudocode):
// ```ts
// function slintFeedbackOf(messages: FeedbackMessage[]): S_FeedbackItem[] { /* map kind numbers */ }
// ```
/** Returns the shared record of every visible message, with 0 for an error and 1 for a pill. */
private fun slintFeedbackOf(messages: List<FeedbackMessage>): List<S_FeedbackItem> = messages.map { message ->
    S_FeedbackItem(
        id = message.id,
        text = message.text,
        kind = if (message.kind == dev.monochromatic.musicplayer.core.FeedbackKind.ERROR) 0 else 1,
        actionLabel = message.actionLabel.orEmpty(),
        dismissible = true,
    )
}

// What:     `@Composable fun wholeWindowFromSlint(...)` draws the generated window over the app's controller.
// Why:      The whole window comes from the desktop's app_window.slint (D213), while Android's own lazy list stands
//           in the place the generator leaves to the app (D214).
//
// In TS you'd write (pseudocode):
// ```ts
// function wholeWindowFromSlint(props: { controller; feedback; onChooseFolder }): UIElement { /* ... */ }
// ```
/**
 * Draws the generated `AppWindow` over [controller], with the app's route, settings and lazy song list behind it.
 *
 * @param controller the app's playback and library controller
 * @param feedback the transient feedback queue
 * @param onChooseFolder opens the system folder picker
 * @param firstRunMessage first-run copy to show where the tracks would be, or null while tracks are shown
 * @param libraryName name heading the unfolded folder pane
 * @param folderOpen true while a chosen folder is open
 */
@Composable
fun wholeWindowFromSlint(
    controller: PlayerController,
    feedback: FeedbackHostState,
    onChooseFolder: () -> Unit,
    firstRunMessage: TrackListMessage? = null,
    libraryName: String = libraryDisplayName(null),
    folderOpen: Boolean = false,
) {
    /** Android context that the saved settings are read and written through. */
    val context: Context = LocalContext.current
    /** Saved route of the generated window: 0 player, 1 search, 2 Settings. */
    var route: Int by rememberSaveable { mutableStateOf(ROUTE_PLAYER) }
    /** Whether the folded cover shows the folder picker. */
    var pickerOpen: Boolean by rememberSaveable { mutableStateOf(false) }
    /** What the person typed into Search. */
    var query: String by rememberSaveable { mutableStateOf("") }
    /** Auto-play on select (D129), loaded from the store on first compose. */
    var autoPlayOnSelect: Boolean by remember { mutableStateOf(SessionStore.loadAutoPlayOnSelect(context)) }
    /** App volume in whole percent (D194), loaded from the store on first compose. */
    var appVolumePercent: Int by remember { mutableStateOf(SessionStore.loadAppVolumePercent(context)) }
    /** The four saved text sizes (D215), loaded from the store on first compose. */
    var textSizes: TextSizes by remember { mutableStateOf(SessionStore.loadTextSizes(context)) }
    /** Templates as saved, which the Settings rows show. */
    val templates: Map<TemplateKind, String> = remember {
        TemplateKind.entries.associateWith { kind -> SessionStore.loadTemplate(context, kind) }
    }
    /** Playback position and duration sampled for this frame. */
    val playbackProgress: PlaybackProgress = rememberPlaybackProgress(controller)
    /** Controller snapshot the host draws this frame. */
    val state: PlayerUiState = controller.uiState
    /** Rail built from the page names, rebuilt only when a page appears, disappears or is renamed. */
    val railSections: List<RailSection> = remember(SameList(state.pageLabels)) { railFor(state.pageLabels) }
    /** Rows of the shown folder as the hand-written list draws them. */
    val entries: List<TrackListEntry> = remember(
        SameList(state.pageItems),
        state.selectedPage,
        state.currentIndex,
    ) {
        buildPlayerContent(
            pageLabels = state.pageLabels,
            selectedPage = state.selectedPage,
            pageItems = state.pageItems,
            playingItems = state.playingItems,
            playingPageIndex = state.playingPageIndex,
            currentIndex = state.currentIndex,
            playing = state.playing,
            mode = state.playbackMode,
            positionSec = playbackProgress.position,
            durationSec = playbackProgress.duration,
            libraryName = libraryName,
            folderOpen = folderOpen,
        ).entries
    }
    /** Player model built from the controller snapshot and the sampled progress. */
    val model = remember(
        SameList(state.pageLabels),
        state.selectedPage,
        SameList(state.pageItems),
        SameList(state.playingItems),
        state.playingPageIndex,
        state.currentIndex,
        state.playing,
        state.playbackMode,
        playbackProgress.position.toLong(),
        playbackProgress.duration.toLong(),
        libraryName,
        folderOpen,
        entries,
    ) {
        buildPlayerContent(
            pageLabels = state.pageLabels,
            selectedPage = state.selectedPage,
            pageItems = state.pageItems,
            playingItems = state.playingItems,
            playingPageIndex = state.playingPageIndex,
            currentIndex = state.currentIndex,
            playing = state.playing,
            mode = state.playbackMode,
            positionSec = playbackProgress.position,
            durationSec = playbackProgress.duration,
            libraryName = libraryName,
            folderOpen = folderOpen,
            entries = entries,
            sections = railSections,
        )
    }
    /** Source of each row's supporting line, read by the hand-written list. */
    val rowLines: TrackRowLineSource = remember(SameList(state.pageItems), templates) {
        TrackRowLineSource.forPage(
            pageItems = state.pageItems,
            template = templates.getValue(TemplateKind.TRACK_ROWS),
            measureOf = { index -> controller.uriAt(index)?.let { uri -> controller.uiState.measures[uri] } },
            unplayableOf = { index ->
                controller.uriAt(index)?.let { uri ->
                    uri in controller.uiState.unplayable || uri in AnalysisFailures.failedUris
                } ?: false
            },
            folderNameAt = null,
        )
    }
    /** Rows the app-drawn lazy list draws. */
    val trackListHost = remember { WholeWindowTrackListHost() }
    trackListHost.entries = entries
    /** App drawing of the shared song list. */
    val trackListApp: TrackListPaneApp = remember(trackListHost) { GeneratedTrackListApp(trackListHost) }
    /** The generated window state, kept across redraws, turns and fold changes. */
    val window: AppWindowState = remember(trackListApp) { AppWindowState(trackListApp) }
    /** The app's four saved text sizes, shared with the generated window. */
    val appTextSizes: TextSizes = textSizes

    // Back returns from a page to the player; a number page returns to Settings first.
    BackHandler(enabled = route != ROUTE_PLAYER) {
        route = if (route >= FIRST_NUMBER_PAGE_ROUTE) ROUTE_SETTINGS else ROUTE_PLAYER
    }

    // What:     `SideEffect` copies the app's state into the generated window after each composition.
    // Why:      Generated properties are Compose state and must never be written while composition runs.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // useEffect(() => { window.route.value = route; window.trackRows.value = slintRowsOf(entries); ... });
    // ```
    SideEffect {
        window.route.setIfChanged(route)
        window.pickerOpen.setIfChanged(pickerOpen)
        window.folderTitle.setIfChanged(model.folderTitle)
        window.foldedTitle.setIfChanged(
            if (model.sections.isNotEmpty()) {
                model.folderTitle
            } else {
                model.libraryName.takeIf { model.folderOpen }.orEmpty()
            },
        )
        window.libraryName.setIfChanged(model.libraryName)
        window.currentFolder.setIfChanged(model.currentFolder.orEmpty())
        window.currentCell.setIfChanged(railCellContaining(model.sections, model.currentFolder))
        window.railCells.setIfChanged(slintRailCellsOf(model.sections))
        window.trackRows.setIfChanged(slintRowsOf(entries))
        window.libraryAvailable.setIfChanged(true)
        window.deckTitle.setIfChanged(model.deck.title)
        window.deckFolder.setIfChanged(model.deck.folderLabel)
        window.deckSubtitle.setIfChanged(model.deck.subtitle)
        window.shuffleFolderLabel.setIfChanged(model.deck.shuffleFolderLabel)
        window.position.setIfChanged(model.deck.positionSec.toFloat())
        window.duration.setIfChanged(model.deck.durationSec.toFloat())
        window.positionText.setIfChanged(deckClockLabel(model.deck.positionSec))
        window.durationText.setIfChanged(deckClockLabel(model.deck.durationSec))
        window.playing.setIfChanged(model.deck.playing)
        window.playbackMode.setIfChanged(model.deck.mode.ordinal)
        window.currentIndex.setIfChanged(state.currentIndex ?: -1)
        window.trackName.setIfChanged(
            state.currentIndex?.let { index -> controller.uriAt(index) }.orEmpty(),
        )
        window.soundOutputMissing.setIfChanged(model.deck.outputMissing)
        window.searchQuery.setIfChanged(query)
        window.searchRows.setIfChanged(emptyList())
        window.feedbackItems.setIfChanged(slintFeedbackOf(feedback.queue.visible()))
        window.autoPlayOnSelect.setIfChanged(autoPlayOnSelect)
        window.autoPlayOnSelectText.setIfChanged(autoPlayOnSelectSupportingText(enabled = autoPlayOnSelect))
        window.appVolumePercent.setIfChanged(appVolumePercent)
        window.appVolumeText.setIfChanged("$appVolumePercent%")
        window.textSizeSummary.setIfChanged(textSizeSummary(textSizes))
        window.textSizeSpoken.setIfChanged(textSizeSpokenSummary(textSizes))
        window.textSizesDefault.setIfChanged(textSizes.isDefault())
        window.settingsRows.setIfChanged(slintSettingsRowsOf(templates))
        window.memoryLabel.setIfChanged("Memory for track levels")
        // The first-run pane stands in the track area only while a first-run decision is shown.
        if (firstRunMessage != null) {
            window.firstRunState.setIfChanged(1)
            window.firstRunTitle.setIfChanged(firstRunMessage.copy.title)
            window.firstRunBody.setIfChanged(firstRunMessage.copy.body)
            window.firstRunPrimaryLabel.setIfChanged(firstRunMessage.copy.primaryAction)
            window.foldedTitle.setIfChanged(firstRunMessage.copy.title)
            window.firstRunPrimary.f = { firstRunMessage.onPrimary() }
        } else {
            window.firstRunState.setIfChanged(0)
            window.firstRunPrimary.f = null
        }
        // Transport actions, routed to the controller.
        window.togglePlay.f = { controller.togglePlay() }
        window.prev.f = { controller.prev() }
        window.next.f = { controller.next() }
        window.seek.f = { seconds -> controller.seek(seconds.toDouble()) }
        window.selectMode.f = { index ->
            PlaybackMode.entries.getOrNull(index)?.let { mode -> controller.setPlaybackMode(mode) }
        }
        window.selectIndex.f = { index -> controller.activateRow(index = index, autoPlayOnSelect = autoPlayOnSelect) }
        window.revealPlaying.f = {
            pickerOpen = false
            controller.uiState.playingPageIndex?.let { page -> controller.selectPage(page) }
        }
        window.revealFolder.f = {
            pickerOpen = false
            controller.uiState.playingPageIndex?.let { page -> controller.selectPage(page) }
        }
        // Folder list and picker.
        window.openFiles.f = { onChooseFolder() }
        window.togglePicker.f = { open -> pickerOpen = open }
        window.selectFolder.f = { folder ->
            /** Tab-order index of the chosen folder, or -1 when no page has that name. */
            val page: Int = state.pageLabels.indexOf(folder)
            if (page >= 0) {
                controller.selectPage(page)
            }
            pickerOpen = false
        }
        window.namePointerEvent.f = { _, _ -> }
        window.listFocused.f = { }
        window.layoutChanged.f = { }
        window.hoverIsStale.f = { }
        // Routes.
        window.openSettings.f = { route = ROUTE_SETTINGS }
        window.settingsBack.f = { route = ROUTE_PLAYER }
        window.openSearch.f = {
            query = ""
            route = ROUTE_SEARCH
        }
        window.closeSearch.f = { route = ROUTE_PLAYER }
        window.searchQueryEdited.f = { text -> query = text }
        window.searchClear.f = { query = "" }
        window.searchOpen.f = { }
        window.searchWidthChanged.f = { }
        // Settings actions.
        window.settingsToggleAutoPlay.f = {
            autoPlayOnSelect = !autoPlayOnSelect
            SessionStore.saveAutoPlayOnSelect(context = context, enabled = autoPlayOnSelect)
        }
        window.settingsVolumeChanged.f = { percent ->
            appVolumePercent = percent.coerceIn(0, FULL_APP_VOLUME_PERCENT)
            controller.setVolume(gainOfAppVolume(appVolumePercent))
        }
        window.settingsVolumeCommitted.f = { percent ->
            SessionStore.saveAppVolumePercent(context = context, percent = percent.coerceIn(0, FULL_APP_VOLUME_PERCENT))
        }
        window.settingsStepTextSize.f = { index, step ->
            TextSizeElement.fromIndex(index)?.let { element ->
                textSizes = textSizes.stepped(element, step)
                SessionStore.saveTextSizes(context, textSizes)
            }
        }
        window.settingsSetTextSize.f = { index, value ->
            TextSizeElement.fromIndex(index)?.let { element ->
                textSizes = textSizes.with(element, value)
                SessionStore.saveTextSizes(context, textSizes)
            }
        }
        window.settingsResetTextSizes.f = {
            textSizes = TextSizes.Default
            SessionStore.saveTextSizes(context, textSizes)
        }
        // Pages this first host does not draw yet leave their callbacks unanswered.
        window.settingsOpenTextSize.f = null
        window.settingsOpenMemory.f = null
        window.settingsOpenPermissions.f = null
        window.settingsOpenLicenses.f = null
        window.settingsOpenTemplate.f = null
        window.settingsSelectTemplate.f = null
        window.textSizeBack.f = null
        window.memoryBack.f = null
        window.permissionsBack.f = null
        window.licensesBack.f = null
        window.editorBack.f = null
        window.feedbackDismiss.f = { id -> feedback.dismiss(id) }
        window.feedbackAction.f = { _ -> }
        window.feedbackPillInUse.f = { _, _ -> }
        window.menuRequest.f = null
        window.menuSelect.f = null
        window.menuDismiss.f = null
        window.keyPressed.f = { _, _, _, _, _, _, _ -> false }
        window.keyReleased.f = { _, _, _, _, _ -> }
        // The generated window's text sizes follow the app's four saved sizes.
        if (TextSize.paneTitle.value != appTextSizes.paneTitleSp.toFloat()) {
            TextSize.paneTitle.value = appTextSizes.paneTitleSp.toFloat()
        }
        if (TextSize.groupHeading.value != appTextSizes.groupHeadingSp.toFloat()) {
            TextSize.groupHeading.value = appTextSizes.groupHeadingSp.toFloat()
        }
        if (TextSize.folderName.value != appTextSizes.folderNameSp.toFloat()) {
            TextSize.folderName.value = appTextSizes.folderNameSp.toFloat()
        }
        if (TextSize.trackTitle.value != appTextSizes.trackTitleSp.toFloat()) {
            TextSize.trackTitle.value = appTextSizes.trackTitleSp.toFloat()
        }
    }

    // The app's four text sizes reach the hand-written row drawing and the generated window alike.
    CompositionLocalProvider(
        LocalAppTextSizes provides appTextSizes,
        LocalPlayingIndex provides state.currentIndex,
        LocalTrackRowLines provides rowLines,
    ) {
        generatedScreenHost(reducedMotionProperty = window.reducedMotion) {
            Box(modifier = Modifier.fillMaxSize().windowInsetsPadding(WindowInsets.safeDrawing)) {
                AppWindow(state = window, modifier = Modifier.fillMaxSize())
            }
        }
    }
}

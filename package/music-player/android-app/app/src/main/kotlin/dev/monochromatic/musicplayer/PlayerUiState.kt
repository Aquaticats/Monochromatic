// Immutable screen state. Position and duration stay outside this snapshot because
// the seek row polls them frequently, while these structural values change rarely.

// What:     `package ...musicplayer` places the view model beside its controller.
// Why:      Compose can receive this type without a fully qualified name.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer

// What:     This import brings the page-row value into the current file.
// Why:      The visible page carries entries with display names and load indices.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { PageEntry } from "./core/Page";
// ```
import dev.monochromatic.musicplayer.core.PageEntry

// What:     This import brings the single four-state playback setting into scope.
// Why:      The UI highlights exactly one segmented option from this value.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { PlaybackMode } from "./core/PlaybackMode";
// ```
import dev.monochromatic.musicplayer.queue.PlaybackMode

// What:     This import brings the per-track duration and peak value into scope.
// Why:      The screen state carries one measure per track it has read.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { TrackMeasure } from "./core/TrackMeasure";
// ```
import dev.monochromatic.musicplayer.core.TrackMeasure

// What:     This import brings the example-track record into scope.
// Why:      The Settings examples reach the host as rows with their place in their own folder (D138).
//
// In TS you'd write (pseudocode):
// ```ts
// import type { TemplatePreviewTrack } from "./core/PlayerHostModel";
// ```
import dev.monochromatic.musicplayer.core.TemplatePreviewTrack

// What:     `data class` generates structural equality and `copy`; each `val` is
//           read-only. `List<T>` is a read-only view, unlike `MutableList<T>`.
// Why:      Compose replaces whole snapshots, allowing a mode change to repaint
//           controls without mutable shuffle or repeat fields hidden behind them.
//
// In TS you'd write (pseudocode):
// ```ts
// type PlayerUiState = Readonly<{
//   pageLabels: readonly string[]; selectedPage: number;
//   pageItems: readonly PageEntry[]; currentIndex: number | null;
//   playing: boolean; playbackMode: PlaybackMode;
//   queueSize: number; loading: boolean;
// }>;
// ```
/**
 * What:
 * `data class` of the row the list is to keep on screen. [turn] counts the times this was asked, so asking again for
 * the same row is a new value.
 * Why:
 * a list that takes another's place shifts every row, and the row a person looks at must stay where it is.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * type KeptInView = Readonly<{ row: number; turn: number }>;
 * ```
 */
data class KeptInView(
    /** Library index of the row in the new list. */
    val row: Int,
    /** Which request this is. */
    val turn: Int,
)

/** Supplies all slow-changing values rendered by the Android player screen. */
data class PlayerUiState(
    /** Displayed names of library pages in tab order. */
    val pageLabels: List<String> = emptyList(),

    /** Index of the page currently displayed by the UI. */
    val selectedPage: Int = 0,

    /** Rows belonging to the displayed page. */
    val pageItems: List<PageEntry> = emptyList(),
    // What:     `val installedList: Int` counts the lists the player has installed.
    // Why:      Compose keeps the state it has when a new one equals it, and `pageItems` of two lists with the same
    //           names are equal row for row: the older list would stay in memory, about 110 bytes a song.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // installedList: number; // makes the two states unequal
    // ```
    val installedList: Int = 0,

    /** Current track's load-order index, or null when nothing is selected. */
    val currentIndex: Int? = null,
    /** Library index of the track being opened while [currentIndex] goes on, or null when none is. */
    val openingIndex: Int? = null,

    /** Tab-order index of the page that holds the current track, or null when nothing is selected. */
    val playingPageIndex: Int? = null,

    /** Every row of the page that holds the current track, which is the folder the deck's title and count read. */
    val playingItems: List<PageEntry> = emptyList(),

    /**
     * Example tracks the template editor previews and the Settings field list reads (D138).
     *
     * They are the first two library tracks that sit in a folder, or the first two library tracks when fewer than two
     * do, so every field has a value in a library whose root holds loose files.
     */
    val exampleTracks: List<TemplatePreviewTrack> = emptyList(),

    /** Whether audio is currently advancing. */
    val playing: Boolean = false,
    /** Single selected behavior for completion and transport. */
    val playbackMode: PlaybackMode = PlaybackMode.IN_ORDER,

    /** Total loaded-track count. */
    val queueSize: Int = 0,

    /** The row the list keeps where it is after another list took the shown one's place, or null before that. */
    val keptInView: KeptInView? = null,

    /** Whether a source scan is still running. */
    val loading: Boolean = false,

    /** True when the last device-library read failed, so an empty library is not proof of no music. */
    val libraryUnavailable: Boolean = false,

    /** Measures of the tracks read so far, keyed by track URI; a track with no entry has not been read yet. */
    val measures: Map<String, TrackMeasure> = emptyMap(),

    // What:     `val unplayable: Set<String>` holds the URIs of tracks whose file could not be opened for playback.
    // Why:      D122 keeps the row's second line as the only in-window sign of an unplayable file, and TalkBack reads
    //           that visible line with the row; a new list or a successful measurement forgets the entry as desktop
    //           does.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // unplayable: ReadonlySet<string>;
    // ```
    /**
     * URIs of tracks whose file could not be opened for playback; cleared when the track decodes or the list changes.
     */
    val unplayable: Set<String> = emptySet(),
)

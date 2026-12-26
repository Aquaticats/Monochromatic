// What:     `package dev.monochromatic.musicplayer` places the sweep progress beside the sweep service and the player.
// Why:      The service writes the progress and the player host reads it, and both live in this package.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer

// What:     `import androidx.compose.runtime.getValue` and `setValue` let the delegated snapshot be read and written.
// Why:      The snapshot is a Compose state, so reading it in composition refreshes the page measures on change.
//
// In TS you'd write (pseudocode):
// ```ts
// // A delegated property backed by an observable value.
// ```
import androidx.compose.runtime.getValue
import androidx.compose.runtime.setValue

// What:     `import androidx.compose.runtime.mutableStateOf` creates the observable snapshot.
// Why:      The snapshot must notify composition when the sweep reports a new count.
//
// In TS you'd write (pseudocode):
// ```ts
// import { observable } from "mobx";
// ```
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.snapshotFlow

// What:     `MeasureStep` is one page refresh step, naming the songs a report concerns.
// Why:      The host passes every report's step to `pageMeasurePasses`, which skips songs of other pages.
//
// In TS you'd write (pseudocode):
// ```ts
// import { MeasureStep } from './core/PageMeasureRefresh';
// ```
import dev.monochromatic.musicplayer.core.MEASURES_HELD
import dev.monochromatic.musicplayer.core.MeasureStep

// What:     `Flow` and `flow` build the steps flow read by the player host.
// Why:      The host collects the flow in its effect, and each collection starts with a fresh page read.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Flow } from "kotlinx/coroutines/flow";
// ```
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.flow

// What:     `data class SweepProgressSnapshot(...)` holds the visited and total counts of the sweep as one value.
// Why:      One immutable value keeps the two counts consistent, so the UI never reads a done count from one report
//           beside a total from another.
//
// In TS you'd write (pseudocode):
// ```ts
// type SweepProgressSnapshot = { readonly done: number; readonly total: number };
// ```
/** Visited and total counts of the true-peak sweep, read together as one value. */
data class SweepProgressSnapshot(
    // What:     `val done: Int` is the number of tracks the sweep has visited.
    // Why:      The page host refreshes the peaks shown on screen each time this count moves.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // readonly done: number;
    // ```
    /** Tracks the sweep has visited, never more than the total. */
    val done: Int,
    // What:     `val total: Int` is the number of tracks the sweep will visit.
    // Why:      Zero means the total is not known yet.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // readonly total: number;
    // ```
    /** Tracks the sweep will visit, or zero when the total is not known yet. */
    val total: Int,
)

// What:     `internal val SWEEP_PROGRESS_IDLE: SweepProgressSnapshot` is the snapshot before any sweep reports.
// Why:      Before the first report the total is unknown.
//
// In TS you'd write (pseudocode):
// ```ts
// const SWEEP_PROGRESS_IDLE: SweepProgressSnapshot = { done: 0, total: 0 };
// ```
/** Snapshot of a sweep that has not reported a total. */
internal val SWEEP_PROGRESS_IDLE: SweepProgressSnapshot = SweepProgressSnapshot(done = 0, total = 0)

// What:     `internal fun sweepProgressMerge(...)` merges one reported count into the current snapshot.
// Why:      The parallel workers report out of order, so a lower done count must never move the count back; a new total
//           starts a new count; and both counts are clamped so the count never passes its total.
//
// In TS you'd write (pseudocode):
// ```ts
// function sweepProgressMerge(current, reportedDone, reportedTotal): SweepProgressSnapshot { /* max, clamp */ }
// ```
/**
 * Returns the snapshot after one report, keeping the done count from moving backwards within one total.
 *
 * @param current snapshot before the report
 * @param reportedDone visited count reported by a worker, which may arrive out of order
 * @param reportedTotal total reported with the count, negative values count as zero
 * @return the clamped snapshot with the larger done count when the total is unchanged
 */
internal fun sweepProgressMerge(
    current: SweepProgressSnapshot,
    reportedDone: Int,
    reportedTotal: Int,
): SweepProgressSnapshot {
    /** Total with negative values treated as zero, so an unknown total never reaches the counts. */
    val total: Int = reportedTotal.coerceAtLeast(0)
    /** Reported done count clamped into the total, so overshoot cannot pass the total. */
    val clampedDone: Int = reportedDone.coerceIn(0, total)
    if (total != current.total) {
        return SweepProgressSnapshot(done = clampedDone, total = total)
    }
    return SweepProgressSnapshot(done = maxOf(clampedDone, current.done), total = total)
}

// What:     `object SweepProgress` is the process-wide holder of the sweep's counts.
// Why:      The sweep runs in the app process and the player host reads it, so one holder carries the counts between
//           them without a binder; the sweep writes it and the UI only reads it.
//
// In TS you'd write (pseudocode):
// ```ts
// const SweepProgress = { snapshot, report(done, total), reset() };
// ```
/**
 * Process-wide sweep progress, written from the sweep service and read by the player host.
 *
 * The sweep reports from its parallel workers, so [report] is synchronized; composition reads [snapshot]
 * and recomposes when it changes. The analysis notification (D107) is fed by the service directly, not from here.
 */
object SweepProgress {
    // What:     `var snapshot: SweepProgressSnapshot by mutableStateOf(SWEEP_PROGRESS_IDLE)` is the observable count.
    // Why:      A Compose state lets the host read the counts in composition and refresh the page measures on change.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let snapshot = observable(SWEEP_PROGRESS_IDLE);
    // ```
    /** Current counts, read by the player host and written only through [report] and [reset]. */
    var snapshot: SweepProgressSnapshot by mutableStateOf(SWEEP_PROGRESS_IDLE)
        private set

    // What:     `stepVersion` changes on every report, so the host wakes once per report even when out-of-order
    //           counts merge to the same snapshot.
    // Why:      A report of a song on the page must not be hidden by an older, larger done count.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let stepVersion = observable(0);
    // ```
    /** Number of reports so far, which changes on every report. */
    private var stepVersion: Long by mutableStateOf(0L)

    // What:     `pendingSongs` holds songs reported since the host last took a step.
    // Why:      Reports that arrive before the host handles one step merge into one check without losing a page song.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let pendingSongs = new Set<string>();
    // ```
    /** Songs reported since the last step was taken, in report order. */
    private var pendingSongs: LinkedHashSet<String> = LinkedHashSet()

    // What:     `pendingAnything` marks a report that named no song, which counts as any page.
    // Why:      Initial and final sweep reports and tests using the count-only report must still refresh the page.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let pendingAnything = false;
    // ```
    /** Whether a report since the last step named no song. */
    private var pendingAnything: Boolean = false

    // What:     `@Synchronized fun report(done, total)` records one count from the sweep with no song named.
    // Why:      Older callers and the sweep's initial and final reports ask for a pass over any page.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // report(done: number, total: number): void { this.record(done, total, null); }
    // ```
    /**
     * Records the visited and total counts of a report that names no song, which counts as any page.
     *
     * @param done tracks visited so far, which the merge clamps into the total
     * @param total tracks the sweep will visit
     */
    fun report(done: Int, total: Int) {
        record(done = done, total = total, songs = null)
    }

    // What:     `fun report(done, total, song)` records one song whose measure changed.
    // Why:      The page refresh can skip a song that stands on another page, without reading the shown page.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // reportSong(done: number, total: number, song: string): void { this.record(done, total, [song]); }
    // ```
    /**
     * Records the visited and total counts and the song whose measure just changed.
     *
     * @param done tracks visited so far, which the merge clamps into the total
     * @param total tracks the sweep will visit
     * @param song URI of the track whose measure changed
     */
    fun report(done: Int, total: Int, song: String) {
        record(done = done, total = total, songs = listOf(song))
    }

    // What:     `fun report(done, total, songs)` records several songs whose measures changed together.
    // Why:      A caller with more than one changed song reports one step that names them all.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // reportSongs(done: number, total: number, songs: string[]): void { this.record(done, total, songs); }
    // ```
    /**
     * Records the visited and total counts and the songs whose measures just changed.
     *
     * @param done tracks visited so far, which the merge clamps into the total
     * @param total tracks the sweep will visit
     * @param songs URIs of the tracks whose measures changed; empty counts as any page
     */
    fun report(done: Int, total: Int, songs: Collection<String>) {
        record(done = done, total = total, songs = songs)
    }

    /** Records one report and its songs under the object's lock, bounding the waiting song set. */
    @Synchronized
    private fun record(done: Int, total: Int, songs: Collection<String>?) {
        snapshot = sweepProgressMerge(current = snapshot, reportedDone = done, reportedTotal = total)
        if (songs == null || songs.isEmpty()) {
            pendingAnything = true
            pendingSongs = LinkedHashSet()
        } else if (!pendingAnything) {
            pendingSongs.addAll(songs)
            // More songs than a read asks about can be checked as any page, so memory stays bounded while the host is
            // busy or absent.
            if (pendingSongs.size > MEASURES_HELD) {
                pendingAnything = true
                pendingSongs = LinkedHashSet()
            }
        }
        stepVersion += 1L
    }

    /** Takes the songs reported since the last step, or null when none are waiting. */
    @Synchronized
    private fun takeStep(): MeasureStep? {
        if (!pendingAnything && pendingSongs.isEmpty()) {
            return null
        }
        /** Step naming the waiting songs, or no song when a report named none. */
        val step: MeasureStep = if (pendingAnything) MeasureStep() else MeasureStep(pendingSongs)
        pendingAnything = false
        pendingSongs = LinkedHashSet()
        return step
    }

    // What:     `fun reset()` returns the holder to the idle snapshot and drops waiting songs.
    // Why:      A sweep that ends early or is stopped must not leave a stale count or stale songs on screen.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // reset(): void { this.snapshot = SWEEP_PROGRESS_IDLE; this.pendingSongs.clear(); this.pendingAnything = false; }
    // ```
    /** Clears the counts and waiting songs so no stale report remains. */
    @Synchronized
    fun reset() {
        snapshot = SWEEP_PROGRESS_IDLE
        pendingAnything = false
        pendingSongs = LinkedHashSet()
    }

    // What:     `internal fun measureSteps()` is the host's flow of page refresh steps.
    // Why:      Every collection starts with one step naming no song, then each report wakes one step carrying the
    //           songs reported since the previous one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // async function* measureSteps() {
    //   yield {};
    //   for await (const _ of changes(stepVersion)) yield takeStep() ?? null;
    // }
    // ```
    /**
     * Returns the flow of steps for the page measure refresh: one unnamed step at collection start, then each batch
     * of reports since the previous step.
     *
     * @return flow whose emissions ask the page refresh for a pass
     */
    internal fun measureSteps(): Flow<MeasureStep> = flow {
        emit(MeasureStep())
        snapshotFlow { stepVersion }.collect {
            /** Step holding the songs reported since the previous wake-up, or null when none are waiting. */
            val step: MeasureStep? = takeStep()
            if (step != null) {
                emit(step)
            }
        }
    }
}

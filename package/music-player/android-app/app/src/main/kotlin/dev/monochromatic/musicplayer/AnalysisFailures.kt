// A file that cannot be decoded is reported once, in plain words, as a system notification (D113 and D123).

// What:     `package dev.monochromatic.musicplayer` places the report beside the analysis service that makes it.
// Why:      The service and the notification poster live in one process, so the report is one function call.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer

// What:     `MEASURES_HELD` is the most measures the window holds.
// Why:      A longer report cannot be about more than these.
//
// In TS you'd write (pseudocode):
// ```ts
// import { MEASURES_HELD } from './core/MeasureBounds';
// ```
import dev.monochromatic.musicplayer.core.MEASURES_HELD
import android.content.Context

// What: Android's service that shows and removes notifications.
// Why:  a notice that has become wrong is removed through it.
//
// In TS you'd write (pseudocode):
// ```ts
// // Built in: notification.close()
// ```
import android.app.NotificationManager
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue

// What:     `object AnalysisFailures` is the entry point for files whose analysis just failed for the first time.
// Why:      D123: the report is a system notification and never an in-app message, so the object keeps no list for
//           a screen to read. "First time" is decided before the call, by the sweep ledger (`core/SweepLedger.kt`),
//           which is why each file is reported once. An empty report posts nothing, and a refused post only logs.
//
// In TS you'd write (pseudocode):
// ```ts
// export const AnalysisFailures = { report(context, names) { postNotification(context, names); } };
// ```
/** Reports files that failed to decode in the analysis, once per file, as one system notification. */
object AnalysisFailures {
    // What:     `private val failedLock: Any = Any()` guards the observable set of URIs whose analysis failed.
    // Why:      the sweep writes from its worker thread while Compose reads the set on the main thread.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const failedLock = new Mutex();
    // ```
    /** Monitor around every change of [failedUris]. */
    private val failedLock: Any = Any()

    // What:     `var failedUris: Set<String>` is the URIs of tracks whose analysis could not decode them.
    // Why:      D122 keeps the row's second line as the only in-window sign of a failed file, and Compose observes this
    //           state so a row's line changes when a sweep reports or forgets a failure.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // failedUris: ReadonlySet<string> = signal(new Set()).value;
    // ```
    /** URIs whose analysis failed, observed by the track rows for their second line. */
    var failedUris: Set<String> by mutableStateOf(emptySet())
        private set

    /** Records that the analysis could not decode the tracks at [uris], so their rows say they cannot be played. */
    fun rememberFailedUris(uris: Collection<String>) {
        if (uris.isEmpty()) {
            return
        }
        synchronized(failedLock) {
            failedUris = failedUris + uris
        }
    }

    /** Forgets the failed-analysis mark of the tracks at [uris], as a successful measurement clears it (D113, D122). */
    fun forgetFailedUris(uris: Collection<String>) {
        /** The marks before this call. */
        val marked: Set<String> = failedUris
        if (marked.isEmpty()) {
            return
        }
        // What:     `uris.filterTo(HashSet()) { ... }` walks [uris] once and keeps the addresses that carry a mark.
        // Why:      a sweep can name a million songs and only a few carry a mark, so the long list is walked once and
        //           not once for each mark; it happens before the lock, which the main thread also takes.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const cleared = new Set([...uris].filter((uri) => marked.has(uri)));
        // ```
        /** The marks this call takes away. */
        val cleared: Set<String> = uris.filterTo(HashSet()) { uri -> uri in marked }
        if (cleared.isEmpty()) {
            return
        }
        synchronized(failedLock) {
            failedUris = failedUris - cleared
        }
    }

    /** Keeps only the failure marks of tracks still in [uris], so a file gone from the list is forgotten. */
    fun keepOnlyFailedUris(uris: Collection<String>) {
        /** The marks before this call. */
        val marked: Set<String> = failedUris
        if (marked.isEmpty()) {
            return
        }
        /** The marks whose songs are still listed, from one walk over [uris] before the lock. */
        val listed: Set<String> = uris.filterTo(HashSet()) { uri -> uri in marked }
        /** The marks whose songs are gone; a mark made meanwhile is not among them. */
        val gone: Set<String> = marked - listed
        if (gone.isEmpty()) {
            return
        }
        synchronized(failedLock) {
            failedUris = failedUris - gone
        }
    }

    /** Forgets every failed-analysis mark, when the ledger says no file is known to be failed any more. */
    fun forgetAllFailedUris() {
        if (failedUris.isEmpty()) {
            return
        }
        synchronized(failedLock) {
            failedUris = emptySet()
        }
    }

    /**
     * Posts one notification for the files whose analysis failed for the first time, or logs one warning when the
     * notification cannot be posted. Nothing is shown in the app in either case.
     *
     * @param context any context of this app
     * @param fileNames bare file names, without their folders; an empty list changes nothing
     */
    fun report(context: Context, fileNames: List<String>) {
        if (fileNames.isEmpty()) {
            return
        }
        postAnalysisFailureNotification(context = context, fileNames = fileNames)
    }

    /** Takes a standing notice of files that could not be decoded away: no file is known to be one any more. */
    fun withdraw(context: Context) {
        context.getSystemService(NotificationManager::class.java).cancel(ANALYSIS_FAILURE_NOTIFICATION_ID)
    }
}

// What:     `object MeasureInvalidation` is the in-process list of tracks whose measures the analysis just recomputed.
// Why:      A replaced or edited file keeps its URI, so a row that already shows the old duration and peak must read
//           them again. The old measures stay on screen until the new ones are read, so no row loses its line for
//           the time of a read.
//
// In TS you'd write (pseudocode):
// ```ts
// export const MeasureInvalidation = { pending: observable(new Map<string, number>()), report(uris) {},
//   settle(asked, read) {}, take() {} };
// ```
/**
 * The most entries of [MeasureInvalidation.pending]: twice the window, so that reporting the whole window anew
 * leaves as much room again.
 */
internal const val PENDING_MEASURES_HELD: Int = 2 * MEASURES_HELD

/** URIs of tracks the analysis measured again and whose shown measures are therefore stale. */
object MeasureInvalidation {
    // What:     `private val lock: Any = Any()` is the monitor every read and write of `pending` takes.
    // Why:      D113 keeps recomputed tracks visible to the host; the analysis service reports on a background
    //           thread while the host settles on the main thread, so an unsynchronized read-modify-write drops a set.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const lock = new Mutex();
    // ```
    /** Monitor that makes every read and write of [pending] one atomic step. */
    private val lock: Any = Any()

    // What:     `private var reports: Long` counts the calls of `report`; `Long` is a 64-bit integer (not the
    //           32-bit `Int`), which a count never fills.
    // Why:      A track reported again while its read runs must be told apart from the report that read answers.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let reports = 0;
    // ```
    /** How many reports have come in, which numbers each one. */
    private var reports: Long = 0

    /** The stale URIs, each with the number of its latest report, observed by the player host. */
    var pending: Map<String, Long> by mutableStateOf(emptyMap())
        private set

    /** How many reports named more songs than [MEASURES_HELD]; the window then reports what it holds. */
    var everything: Long by mutableStateOf(0L)
        private set

    /**
     * Marks tracks whose measures were just recomputed.
     *
     * @param uris track URIs of the pass's fresh tracks
     */
    fun report(uris: Collection<String>) {
        if (uris.isEmpty()) {
            return
        }
        // More songs than the window holds measures for: keeping their addresses would keep an object for each, and
        // only the held ones can be shown stale. So only the fact is kept, and the window names what it holds.
        if (uris.size > MEASURES_HELD) {
            synchronized(lock) {
                everything += 1
            }
            return
        }
        synchronized(lock) {
            // With no window looking, nothing forgets an entry: past the bound the whole window is reported anew.
            if (pending.size + uris.size > PENDING_MEASURES_HELD) {
                everything += 1
                pending = emptyMap()
                return
            }
            reports += 1
            pending = pending + uris.associateWith { reports }
        }
    }

    /**
     * Ends the staleness of the tracks a read has answered, except those reported again since the read was asked for.
     *
     * @param asked what [pending] held when the read began
     * @param read URIs of the tracks whose measures the read published
     */
    fun settle(asked: Map<String, Long>, read: Set<String>) {
        synchronized(lock) {
            // What:     `filterNot { (uri, number) -> ... }` keeps the entries for which the block answers false;
            //           `(uri, number)` unpacks one entry into its key and value.
            // Why:      Only a report this read was asked for is answered by it.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // pending = new Map([...pending].filter(([uri, number]) => !(read.has(uri) && asked.get(uri) === number)));
            // ```
            pending = pending.filterNot { (uri, number) -> uri in read && asked[uri] == number }
        }
    }

    /**
     * Forgets the tracks the window shows no measure of: they are read when they are first asked about, so only a
     * shown measure is stale.
     *
     * @param held URIs of the tracks the window holds a measure of
     */
    fun forgetUnheld(held: Set<String>) {
        synchronized(lock) {
            pending = pending.filterKeys { uri -> uri in held }
        }
    }

    /** Hands the pending URIs to the caller and empties the set, so a test starts from nothing. */
    fun take(): Set<String> = synchronized(lock) {
        /** The URIs waiting to be read again. */
        val uris: Set<String> = pending.keys
        pending = emptyMap()
        uris
    }
}

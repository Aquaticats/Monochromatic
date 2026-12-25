// The facade over the native owner, MusicFolderCache, in the words the process owner of the folder asks in.

// What:     `package dev.monochromatic.musicplayer` is the namespace of the app's own classes.
// Why:      it sits between the process owner of the folder and the facade over the native owner.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer

// What:     `Context` gives the resolver and the app's files.
// Why:      the facade over the native owner needs both.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Context } from "android/content";
// ```
import android.content.Context

// What:     `Uri` is a parsed address.
// Why:      the facade is made for the tree address of the folder.
//
// In TS you'd write (pseudocode):
// ```ts
// // the built-in URL
// ```
import android.net.Uri
// What:     `FolderWalkResult` is what one walk of the chosen folder found, with whether it was whole.
// Why:      a walk is handed to the folder's library so the file in the folder follows what is there.
//
// In TS you'd write (pseudocode):
// ```ts
// import { FolderWalkResult } from "./core/FolderWalkResult";
// ```
import dev.monochromatic.musicplayer.core.FolderWalkResult

// What:     `FolderPlace` is the last track and position of a folder.
// Why:      The folder's answer carries one and the owner hands it to whoever asks.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { FolderPlace } from "./core/LastPlace";
// ```
import dev.monochromatic.musicplayer.core.FolderPlace

/** Code the native answer gives the event of an opened folder. */
private const val OPENED_EVENT_KIND: Int = 1

/**
 * Rows of an opening handed to the owner in one answer: what is made for each row of it is let go before the next
 * run's. As many as a walk sends to Rust at once.
 */
internal const val OPENED_ROWS_AT_ONCE: Int = 512

/**
 * What:
 * `class` implementing the interface over [MusicFolderCache], whose answers it turns into the owner's.
 * Why:
 * the owner is tested with a stand-in, and only this file knows the fields of a native answer.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * class MusicFolderCacheFacade implements MusicFolderFacade {}
 * ```
 */
internal class MusicFolderCacheFacade(
    context: Context,
    folder: Uri,
    /** Rust's side of the cache; a test stands in for it. */
    native: MusicFolderNativeCalls = RustMusicFolderCalls,
) : MusicFolderFacade {
    /** Facade over the native owner; making it asks no provider. */
    private val cache = MusicFolderCache(context = context, openedTreeUri = folder, native = native)

    /** The opening whose rows are being handed out run by run, and the next row; touched only by [nextEvent]. */
    private var opening: MusicFolderEventResult? = null
    /** Row of [opening] the next run starts at; touched only by [nextEvent]. */
    private var openingFrom: Int = 0

    /** Hands the held addresses to the native owner's path translation. */
    override fun remember(tracks: List<Pair<String, String>>) {
        cache.remember(tracks)
    }

    /** Opens the folder on the native owner's thread. */
    override fun start() {
        cache.start()
    }

    /** Waits for the next answer; null once closed or ended. */
    override fun nextEvent(): MusicFolderAnswer? {
        /** An opening whose rows are still being handed out, or the next event Rust has. */
        val event: MusicFolderEventResult = opening ?: cache.nextEvent() ?: return null
        if (event.kind != OPENED_EVENT_KIND) {
            return answerOf(event)
        }
        /** Where this run of an opening's rows ends. */
        val until: Int = minOf(openingFrom + OPENED_ROWS_AT_ONCE, event.paths.size)
        /** The run as an answer of its own. */
        val answer: MusicFolderAnswer = answerOf(event, openingFrom, until)
        opening = if (until < event.paths.size) event else null
        openingFrom = if (until < event.paths.size) until else 0
        return answer
    }

    /** Hands one walk on. */
    override fun look(walk: FolderWalkResult) {
        cache.look(walk)
    }

    /** Sends the last track and position into the folder's file. */
    override fun keepPlace(trackUri: String, positionSecs: Double, writtenAtNanos: Long) {
        cache.writeListeningState(trackUri, positionSecs, writtenAtNanos)
    }

    /** Address of the track at [path] below the folder. */
    override fun trackUriOf(path: String): String? = cache.trackUriOf(path)

    /** Lets the paths read the installed [rows] in place of their own. */
    override fun appHolds(rows: PackedTracks) {
        cache.appHolds(rows)
    }

    /** Holds one measured level. */
    override fun recordMeasured(level: MusicFolderMeasuredLevel) {
        cache.recordMeasured(level)
    }

    /** Asks for the held levels to be written. */
    override fun flush() {
        cache.flush()
    }

    /** Ends the owner's work; a waiting [nextEvent] returns null. */
    override fun close() {
        cache.close()
    }
}

/** Turns a native answer into the owner's. */
internal fun answerOf(
    event: MusicFolderEventResult,
    from: Int = 0,
    until: Int = event.paths.size,
): MusicFolderAnswer {
    /** The rows this answer is made of: all of them, but for one run of an opening. */
    val rows: IntRange = from until until
    /** Levels of the paths that carry one. */
    val levels: List<MusicFolderLevel> = rows.mapNotNull { index ->
        event.gains.getOrNull(index)?.takeUnless { gain -> gain.isNaN() }?.let { gain ->
            MusicFolderLevel(
                path = event.paths[index],
                gain = gain,
                kind = event.kinds[index],
                // `getOrNull` is null past the end; `takeUnless` drops the "not a number" filler.
                peak = event.peaks.getOrNull(index)?.takeUnless { peak -> peak.isNaN() },
            )
        }
    }
    if (event.kind == OPENED_EVENT_KIND) {
        // What:     `?.let { }` runs the block only when the value is not null, and answers null otherwise.
        // Why:      A folder without a listening state has no last path.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const lastPlace = event.lastPath === null ? null : { path: event.lastPath, ... };
        // ```
        /** The folder's last place, its track named by path, or null when it has none. */
        val lastPlace: FolderPlace? = event.lastPath?.let { path ->
            FolderPlace(null, path, event.lastPositionSeconds, event.lastWrittenAtNanos)
        }
        return MusicFolderAnswer.Opened(
            paths = event.paths.copyOfRange(from, until).asList(),
            levels = levels,
            facts = factsByPath(event.paths, event.sizes, event.timesNanos, rows),
            seconds = secondsByPath(event.paths, event.durations, rows),
            first = from == 0,
            last = until == event.paths.size,
            failed = event.errorCode != MUSIC_FOLDER_ERROR_NONE,
            lastPlace = lastPlace,
        )
    }
    /** The failed write with what the message about it needs, or null after one that worked. */
    val failure: MusicFolderWriteFailureReport? = if (event.errorCode == MUSIC_FOLDER_ERROR_NONE) {
        null
    } else {
        MusicFolderWriteFailureReport(
            errorCode = event.errorCode,
            failure = event.failure,
            earlierWriteWorked = event.earlierWriteWorked,
            bytesNeeded = event.bytesNeeded,
        )
    }
    return MusicFolderAnswer.Written(
        levels = levels,
        noLongerCounting = event.changedPaths.toList(),
        recordsWritten = event.written,
        failure = failure,
        looked = event.looked,
        kept = event.keptPaths.toList(),
        seconds = secondsByPath(event.paths, event.durations, rows),
        paths = event.paths.toList(),
    )
}

/** Size and time of each path; the native answer gives nanoseconds, a walk gives milliseconds. */
private fun factsByPath(
    paths: Array<String>,
    sizes: LongArray,
    timesNanos: LongArray,
    rows: IntRange,
): Map<String, FileFacts> =
    rows
        // `mapNotNull` drops the rows the arrays are too short for; `to` makes a key and value pair.
        .mapNotNull { index ->
            /** Size of this path, when the answer carries one. */
            val size: Long = sizes.getOrNull(index) ?: return@mapNotNull null
            /** Time of this path. */
            val nanos: Long = timesNanos.getOrNull(index) ?: return@mapNotNull null
            paths[index] to FileFacts(size, Math.floorDiv(nanos, NANOS_PER_MILLISECOND))
        }
        .toMap()

/** Nanoseconds in a millisecond. */
private const val NANOS_PER_MILLISECOND: Long = 1_000_000L

/** Pairs each path with its length, leaving out the "not a number" of a track without one. */
private fun secondsByPath(paths: Array<String>, seconds: DoubleArray, rows: IntRange): Map<String, Double> =
    rows
        .mapNotNull { index ->
            seconds.getOrNull(index)?.takeUnless { length -> length.isNaN() }?.let { length -> paths[index] to length }
        }
        .toMap()

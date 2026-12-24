// The one owner of the library in the chosen music folder: which folder is open, and where its answers go.

// What:     `package dev.monochromatic.musicplayer` is the namespace of the app's own classes.
// Why:      every part of the process that needs the folder asks this one owner.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer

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

// What:     `Executor` runs tasks handed to it, here one after another on one thread.
// Why:      folder switches and walks arrive from several threads and are taken in the order they came.
//
// In TS you'd write (pseudocode):
// ```ts
// type Executor = (task: () => void) => void;
// ```
import java.util.concurrent.Executor

// What:     `Log` writes to the system log.
// Why:      a library that threw must leave a trace.
//
// In TS you'd write (pseudocode):
// ```ts
// console.warn(tag, message);
// ```
import android.util.Log

// What:     `CompletableDeferred<T>` is a promise that other code resolves.
// Why:      a launch can wait for the list of the folder without blocking a thread.
//
// In TS you'd write (pseudocode):
// ```ts
// const { promise, resolve } = Promise.withResolvers<T>();
// ```
import kotlinx.coroutines.CompletableDeferred

// What:     `Deferred<T>` is the reading side of that promise.
// Why:      a caller may await the list but never set it.
//
// In TS you'd write (pseudocode):
// ```ts
// type Deferred<T> = Promise<T>;
// ```
import kotlinx.coroutines.Deferred

// What:     `fun interface`-like `interface` of the two calls the gain table takes.
// Why:      the tests record the calls instead of loading the native library.
//
// In TS you'd write (pseudocode):
// ```ts
// interface MusicFolderGains { set(levels: Map): void; forget(uris: string[]): void; }
// ```
/** The table of gains, as the owner sees it. */
internal interface MusicFolderGains {
    /** Puts levels into the table of gains and returns at once. */
    fun set(levels: List<Pair<String, MusicFolderLevel>>)

    /** Takes out levels that no longer count and returns at once. */
    fun forget(uris: List<String>)
}

/** Log source of the owner. */
private const val OWNER_LOG_TAG: String = "MusicFolderOwner"

/** Who is told how writing into the open folder goes. */
internal interface MusicFolderWrites {
    /** Another folder, or none, is open now. */
    fun switched()

    /** A write into the open folder failed. */
    fun failed(folder: String, report: MusicFolderWriteFailureReport)

    /** Records were written without a failure. */
    fun worked(folder: String)
}

/** One open folder: its facade and the list its file answered with. */
private class OpenFolder(
    val folder: String,
    val facade: MusicFolderFacade,
) {
    /** Track URIs and paths of the folder's list; empty when there is none. */
    val list: CompletableDeferred<List<Pair<String, String>>> = CompletableDeferred()

    /** The place this device's file held when the folder opened; null when it has none. */
    val place: CompletableDeferred<FolderPlace?> = CompletableDeferred()

    /** Tracks of the last whole walk of this opening, as pairs of URI and path; `@Volatile` shows it to other threads. */
    @Volatile
    var walked: List<Pair<String, String>>? = null

    /** Whether the folder's own file holds a list, so that its names already stand there in clear text. */
    var hasFile: Boolean = false

    /** The list last written to the app's own storage, so an unchanged one is not written again. */
    var saved: List<Pair<String, String>>? = null

    /** The place last sent to the folder since it opened, which is newer than [place]. */
    var sent: FolderPlace? = null
}

/**
 * What:
 * `class MusicFolderOwner` holds at most one open folder and reads its answers on a thread of its own.
 * Why:
 * two owners in one process would mix their records in one file.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * class MusicFolderOwner { follow(folder); offerWalk(folder, walk); listOf(folder): Promise<...>; }
 * ```
 */
internal class MusicFolderOwner(
    /** Makes a facade for one folder; it must neither ask a provider nor wait. */
    private val facadeFor: (folder: String) -> MusicFolderFacade,
    /** Table of gains the answered levels go into. */
    private val gains: MusicFolderGains,
    /** Who is told how writing goes. */
    private val writes: MusicFolderWrites,
    /** Single thread that switches folders and hands walks over, so no caller waits for either. */
    private val control: Executor,
    /** What is known about the followed folder's file, and who waits for it. */
    internal val known: MusicFolderKnownLevels = MusicFolderKnownLevels(),
    /** Told the tracks of the folder whose level could not be written. */
    private val notWritten: (List<String>) -> Unit = {},
    /** Told when a folder's library threw, which must not end the process. */
    private val reportFailure: (Exception) -> Unit = { failure ->
        Log.w(OWNER_LOG_TAG, "the music folder's library stopped with an error", failure)
    },
    /** The app's own copy of each folder's list, which comes up while the folder does not answer. */
    private val heldLists: MusicFolderHeldLists = NoHeldLists,
    /** Starts the thread that reads one folder's answers. */
    private val startAnswerThread: (Runnable) -> Unit = { task ->
        Thread(task, "music-folder-answers").also { thread -> thread.isDaemon = true }.start()
    },
) {
    /** Guards [open]: an answer is applied only while its folder is the open one. */
    private val lock: Any = Any()

    /** The open folder, or null when none is chosen. */
    private var open: OpenFolder? = null

    /** Opens the folder [chosen] answers, closing another; null closes. Returns at once. */
    fun follow(chosen: () -> String?) {
        control.execute { use(chosen()) }
    }

    /**
     * Hands one walk of [folder] to its library when it is the chosen folder. Returns at once.
     *
     * @param folder folder that was walked
     * @param walk what the walk found, whole or not
     * @param chosen remembered folder, asked on the control thread
     */
    fun offerWalk(folder: String, walk: FolderWalkResult, chosen: () -> String?) {
        control.execute {
            use(chosen())
            /** The open folder, when it is the walked one. */
            val current: OpenFolder? = synchronized(lock) { open }
            if (current != null && current.folder == folder) {
                // Set before the look is sent, so its answer finds it. A walk that is not whole would lose tracks.
                if (walk.complete) {
                    current.walked = walk.tracks.map { track -> track.uri to track.displayPath }
                }
                known.lookSent(folder)
                current.facade.look(walk)
            }
        }
    }

    /**
     * List of [folder] as pairs of track URI and path: the one the app holds, at once, or else the one of the file
     * in the folder, resolved once the folder answered. Without a held list it stays unresolved while the folder
     * hangs, so nothing may wait for it alone.
     */
    fun listOf(folder: String): Deferred<List<Pair<String, String>>> {
        /** Answer for this caller. */
        val answer: CompletableDeferred<List<Pair<String, String>>> = CompletableDeferred()
        control.execute {
            use(folder)
            /** The app's own copy, read without asking the folder. */
            val held: List<Pair<String, String>> = heldLists.read(folder)
            if (held.isNotEmpty()) {
                answer.complete(held)
                return@execute
            }
            /** The folder just opened. */
            val current: OpenFolder? = synchronized(lock) { open }
            if (current == null) {
                answer.complete(emptyList())
                return@execute
            }
            // `await` is not possible on this thread; the completion callback passes the list on.
            current.list.invokeOnCompletion { answer.complete(current.list.getCompleted()) }
        }
        return answer
    }

    /**
     * Last track and position of [folder], resolved once the folder answered.
     * It stays unresolved while the folder hangs, so nothing may wait for it alone.
     */
    fun lastPlaceOf(folder: String): Deferred<FolderPlace?> {
        /** Answer for this caller. */
        val answer: CompletableDeferred<FolderPlace?> = CompletableDeferred()
        control.execute {
            use(folder)
            /** The folder just opened. */
            val current: OpenFolder? = synchronized(lock) { open }
            /** What this process already sent there, which the file's first answer does not hold. */
            val sent: FolderPlace? = current?.sent
            if (current == null || sent != null) {
                answer.complete(sent)
                return@execute
            }
            current.place.invokeOnCompletion { answer.complete(current.place.getCompleted()) }
        }
        return answer
    }

    /**
     * Writes the last track and position into [folder] when it is the open one. Returns at once.
     * A place of a folder that is no longer open is dropped here; the app's own storage holds it.
     */
    fun keepPlace(folder: String, trackUri: String, positionSecs: Double, writtenAtNanos: Long) {
        control.execute {
            /** The open folder. */
            val current: OpenFolder? = synchronized(lock) { open }
            if (current != null && current.folder == folder) {
                current.sent = FolderPlace(trackUri, "", positionSecs, writtenAtNanos)
                current.facade.keepPlace(trackUri, positionSecs, writtenAtNanos)
            }
        }
    }

    /** Runs [action] after every switch asked for before it. Returns at once. */
    fun afterFollowing(action: () -> Unit) {
        control.execute { action() }
    }

    /** Holds one level measured for a track of [folder]; dropped when another folder is followed by now. */
    fun recordMeasured(folder: String, level: MusicFolderMeasuredLevel) {
        /** The open library, when it is still [folder]'s. */
        val current: OpenFolder = synchronized(lock) { open }?.takeIf { it.folder == folder } ?: return
        // Into the table of gains at once, so the next start of the track has it before the write.
        gains.set(listOf(level.trackUri to MusicFolderLevel(path = "", gain = level.gain, kind = level.kind)))
        current.facade.recordMeasured(level)
    }

    /** Asks for what is held to be written. */
    fun flush() {
        synchronized(lock) { open }?.facade?.flush()
    }

    /** Switches to [folder] on the control thread. */
    private fun use(folder: String?) {
        /** Folder open before this switch. */
        val previous: OpenFolder?
        /** Folder to read answers for, or null when none is chosen. */
        val next: OpenFolder?
        synchronized(lock) {
            previous = open
            if (previous?.folder == folder) {
                return
            }
            next = if (folder == null) null else OpenFolder(folder, facadeFor(folder))
            open = next
            writes.switched()
            known.switched(folder)
        }
        previous?.facade?.close()
        previous?.list?.complete(emptyList())
        previous?.place?.complete(null)
        if (next != null) {
            startAnswerThread { readAnswers(next) }
        }
    }

    /** Opens one folder's library and applies its answers until it ends. */
    private fun readAnswers(current: OpenFolder) {
        try {
            // A provider whose addresses no path gives can name the file's tracks before a walk answers.
            current.facade.remember(heldLists.read(current.folder))
            current.facade.start()
            while (true) {
                /** Next answer; null ends the loop for good. */
                val answer: MusicFolderAnswer = current.facade.nextEvent() ?: break
                apply(current, answer)
            }
        } catch (expectedFailure: Exception) {
            // The player goes on without the folder's library.
            reportFailure(expectedFailure)
        } finally {
            // No answer will come any more, so whoever waits for one goes on without the folder.
            known.ended(current.folder)
            current.list.complete(emptyList())
            current.place.complete(null)
        }
    }

    /**
     * Applies one answer, unless its folder is no longer open.
     *
     * Only the thread that reads the folder's answers calls this. Everything that grows with the answer is done
     * without [lock], which whoever measures or flushes takes, also on the main thread.
     */
    private fun apply(current: OpenFolder, answer: MusicFolderAnswer) {
        /** Says which opening of which folder the answer is for; null once another folder is open. */
        val ticket: Int = ticketOf(current) ?: return
        when (answer) {
            is MusicFolderAnswer.Opened -> applyOpened(current, answer, ticket)
            is MusicFolderAnswer.Written -> applyWritten(current, answer, ticket)
        }
    }

    /** The number of folder switches so far while [current] is the open folder, else null. */
    private fun ticketOf(current: OpenFolder): Int? =
        synchronized(lock) { if (open === current) known.switches() else null }

    /** Applies what the folder's file held when it was opened. */
    private fun applyOpened(current: OpenFolder, answer: MusicFolderAnswer.Opened, ticket: Int) {
        current.hasFile = answer.paths.isNotEmpty()
        setLevels(current, answer.levels)
        known.opened(current.folder, tracksOf(current, answer.levels, answer.seconds), answer.failed, ticket)
        /** The last place with its track's address. */
        val place: FolderPlace? =
            answer.lastPlace?.let { last -> last.copy(trackUri = current.facade.trackUriOf(last.path)) }
        /** The folder's list with the address of each track. */
        val list: List<Pair<String, String>> = answer.paths.mapNotNull { path ->
            current.facade.trackUriOf(path)?.let { uri -> uri to path }
        }
        synchronized(lock) {
            if (open !== current) {
                return
            }
            current.place.complete(place)
            current.list.complete(list)
        }
    }

    /** Applies what a look or a write changed. */
    private fun applyWritten(current: OpenFolder, answer: MusicFolderAnswer.Written, ticket: Int) {
        /** URIs whose levels no longer count. */
        val gone: List<String> = answer.noLongerCounting.mapNotNull(current.facade::trackUriOf)
        if (gone.isNotEmpty()) {
            gains.forget(gone)
        }
        if (answer.recordsWritten > 0) {
            current.hasFile = true
        }
        saveList(current)
        setLevels(current, answer.levels)
        /** The failed write, when one failed. */
        val failure: MusicFolderWriteFailureReport? = answer.failure
        known.answered(
            answered = current.folder,
            tracks = tracksOf(current, answer.levels, answer.seconds, answer.paths),
            gone = gone,
            looked = answer.looked,
            failed = failure != null,
            worked = answer.recordsWritten > 0,
            ticket = ticket,
        )
        /** Tracks whose level could not be written. */
        val kept: List<String> =
            if (failure == null) emptyList() else answer.kept.mapNotNull(current.facade::trackUriOf)
        synchronized(lock) {
            if (open !== current) {
                return
            }
            if (failure != null) {
                writes.failed(current.folder, failure)
                notWritten(kept)
            } else if (answer.recordsWritten > 0) {
                writes.worked(current.folder)
            }
        }
    }

    /** Copies the last whole walk into the app's own storage once the folder's file holds a list too. */
    private fun saveList(current: OpenFolder) {
        /** The walk to keep, when one came. */
        val walked: List<Pair<String, String>> = current.walked ?: return
        if (!current.hasFile || walked == current.saved) {
            return
        }
        current.saved = walked
        heldLists.write(current.folder, walked)
    }

    /** The facts of a report by track address, leaving out paths the provider cannot name. */
    private fun tracksOf(
        current: OpenFolder,
        levels: List<MusicFolderLevel>,
        seconds: Map<String, Double>,
        touched: List<String> = emptyList(),
    ): Map<String, KnownTrack> {
        /** Levels by path, to join them with the lengths. */
        val byPath: Map<String, MusicFolderLevel> = levels.associateBy { level -> level.path }
        /** The answer being filled. */
        val tracks: MutableMap<String, KnownTrack> = HashMap()
        for (path in byPath.keys + seconds.keys + touched) {
            /** Address of the track, when the provider can name it. */
            val uri: String = current.facade.trackUriOf(path) ?: continue
            /** Level of the path, when it has one. */
            val level: MusicFolderLevel? = byPath[path]
            tracks[uri] = KnownTrack(
                gain = level?.gain,
                kind = level?.kind ?: ESTIMATE_KIND,
                peak = level?.peak,
                seconds = seconds[path],
            )
        }
        return tracks
    }

    /** Puts the levels of the named files into the table of gains. */
    private fun setLevels(current: OpenFolder, levels: List<MusicFolderLevel>) {
        /** Levels with the track URI each belongs to. */
        val named: List<Pair<String, MusicFolderLevel>> = levels.mapNotNull { level ->
            current.facade.trackUriOf(level.path)?.let { uri -> uri to level }
        }
        if (named.isNotEmpty()) {
            gains.set(named)
        }
    }
}

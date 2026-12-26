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
import kotlinx.coroutines.ExperimentalCoroutinesApi

// What:     `runBlocking` runs a suspending block to its end on the calling thread.
// Why:      the answers thread waits for the kept list's one read without starting another task.
//
// In TS you'd write (pseudocode):
// ```ts
// await current.held;
// ```
import kotlinx.coroutines.runBlocking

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
    /** Another folder, or none when [folder] is null, is open now. */
    fun switched(folder: String?)

    /** A write into the open folder failed. */
    fun failed(folder: String, report: MusicFolderWriteFailureReport)

    /** Records were written without a failure. */
    fun worked(folder: String)
}

/** A run without what [MusicFolderOwner] has no more use for once its rows are made: its paths and their facts. */
private fun MusicFolderAnswer.Opened.toName(): MusicFolderAnswer.Opened = copy(paths = emptyList(), facts = emptyMap())

/**
 * What the held list of a folder was last read or written as.
 *
 * @property digest digest of the list
 * @property sealed whether its file is sealed
 */
private data class HeldKept(val digest: String, val sealed: Boolean)

/** One open folder: its facade and the list its file answered with. */
private class OpenFolder(
    val folder: String,
    val facade: MusicFolderFacade,
) {
    /** Track URIs and paths of the folder's list; empty when there is none. */
    val list: CompletableDeferred<List<Pair<String, String>>> = CompletableDeferred()

    /** True from the opening's list until [MusicFolderOwner.takeFileFacts] has handed its facts out. */
    @Volatile
    var factsUntaken: Boolean = false

    /** The place this device's file held when the folder opened; null when it has none. */
    val place: CompletableDeferred<FolderPlace?> = CompletableDeferred()

    /** The app's own copy of the list; empty when there is none. */
    val held: CompletableDeferred<List<Pair<String, String>>> = CompletableDeferred()

    /** Whether the library ended, or never opened; `@Volatile` shows the answer thread's write to the others. */
    @Volatile
    var ended: Boolean = false

    /**
     * What the file answered at the opening, kept while a track it names has no address yet and the held list or a
     * walk may still give one.
     */
    @Volatile
    var opened: List<MusicFolderAnswer.Opened> = emptyList()

    /** What the runs of the opening have made while more follow; touched only on the answers' thread. */
    var reading: OpeningRead? = null

    /** Whether a whole walk was handed to the library, after which no address is still to come. */
    @Volatile
    var walked: Boolean = false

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
    /**
     * Single thread that reads, writes and removes the held lists, one after another, since unsealing may wait for
     * the key store.
     */
    private val heldWork: Executor = control,
    /** Starts the thread that reads one folder's answers. */
    private val startAnswerThread: (Runnable) -> Unit = { task ->
        Thread(task, "music-folder-answers").also { thread -> thread.isDaemon = true }.start()
    },
    /** Levels measured in this process that the folder's file does not hold, given the tracks it holds whole. */
    private val stillToWrite: (folder: String, held: Set<String>) -> List<MusicFolderMeasuredLevel> =
        { _, _ -> emptyList() },
    /** Told the tracks whose levels a write has put into the folder's file. */
    private val wrote: (List<String>) -> Unit = {},
) {
    /** Guards [open]: an answer is applied only while its folder is the open one. */
    private val lock: Any = Any()

    /** The open folder, or null when none is chosen. */
    private var open: OpenFolder? = null

    /** What the list held for one folder was last read or written as; touched only on [heldWork]. */
    private var heldNow: Pair<String, HeldKept>? = null

    init {
        // A list the app holds anyway is read instead of an equal one of the folder's own.
        known.tookUp = { rows ->
            synchronized(lock) { open }?.let { current ->
                shareRows(current.list, rows)
                shareRows(current.held, rows)
                current.facade.appHolds(rows)
            }
        }
    }

    /** Has the pairs of [list], once it is in, read from [rows] when both name the same files. */
    @OptIn(ExperimentalCoroutinesApi::class)
    private fun shareRows(list: Deferred<List<Pair<String, String>>>, rows: PackedTracks) {
        if (list.isCompleted) {
            (list.getCompleted() as? PackedFileList)?.readFrom(rows)
        }
    }

    /**
     * Opens the folder [chosen] answers, closing another; null closes. Returns at once.
     *
     * @param kept folder the app still remembers, whose held list stays while none is open, as when its access was
     * taken away
     * @param chosen folder to open, asked on the control thread
     */
    fun follow(kept: () -> String? = { null }, chosen: () -> String?) {
        control.execute { use(chosen(), kept = kept()) }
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
            // A library that never opened, as with a card that was out, is opened again once a walk finds files.
            use(chosen(), reopenEnded = walk.files.isNotEmpty())
            /** The open folder, when it is the walked one. */
            val current: OpenFolder? = synchronized(lock) { open }
            if (current != null && current.folder == folder) {
                // A provider whose addresses no path gives is named by this walk, when no held list did; before the
                // look is sent, so that its answer finds the file's levels under their tracks.
                if (current.opened.isNotEmpty()) {
                    current.facade.remember(pairsOf(walk.tracks))
                    nameAgain(current)
                }
                known.lookSent(folder)
                current.facade.look(walk)
                if (walk.complete) {
                    current.walked = true
                    nameAgain(current)
                }
                // A walk that is not whole would take tracks out of the held list.
                if (walk.complete && heldLists.keeps(folder)) {
                    /** The walk's tracks, kept until the folder's answer tells whether its list needs a seal. */
                    val walked: List<Track> = walk.tracks
                    known.atFirstAnswer(folder, AtFirstAnswer.KEEP_THE_LIST) {
                        heldWork.execute { hold(folder, walked) }
                    }
                }
            }
        }
    }

    /**
     * List of [folder] as pairs of track URI and path: the one the app holds or the one of the file in the folder,
     * whichever names tracks first. While the folder hangs and the app holds none it stays unresolved, so nothing
     * may wait for it alone.
     */
    fun listOf(folder: String): Deferred<List<Pair<String, String>>> {
        /** Answer for this caller. */
        val answer: CompletableDeferred<List<Pair<String, String>>> = CompletableDeferred()
        control.execute {
            use(folder)
            /** The folder just opened. */
            val current: OpenFolder? = synchronized(lock) { open }
            if (current == null) {
                answer.complete(emptyList())
                return@execute
            }
            // Whichever names tracks first answers; an empty answer counts only once both are in.
            current.held.invokeOnCompletion {
                /** The app's own copy. */
                val held: List<Pair<String, String>> = current.held.getCompleted()
                if (held.isNotEmpty()) {
                    answer.complete(held)
                } else {
                    // `await` is not possible here; the completion callback passes the list on.
                    current.list.invokeOnCompletion { answer.complete(current.list.getCompleted()) }
                }
            }
            current.list.invokeOnCompletion {
                /** The list of the folder's file. */
                val listed: List<Pair<String, String>> = current.list.getCompleted()
                if (listed.isNotEmpty()) {
                    answer.complete(listed)
                }
            }
        }
        return answer
    }

    /**
     * What:     the packed rows of [folder]'s list in memory, once the kept list read gives them, or null when it names
     *           no track.
     * Why:      a reader that needs the list while it is being read waits for the same read and gets the same rows.
     *
     * In TS you'd write (pseudocode):
     * ```ts
     * async heldRowsOf(folder: string): Promise<PackedTracks | undefined> {
     *   const held = await (await use(folder)).held;
     *   return held instanceof PackedFileList && held.tracks.size > 0 ? held.tracks : undefined;
     * }
     * ```
     */
    @OptIn(ExperimentalCoroutinesApi::class)
    fun heldRowsOf(folder: String): Deferred<PackedTracks?> {
        /** Answer for this caller. */
        val answer: CompletableDeferred<PackedTracks?> = CompletableDeferred()
        control.execute {
            use(folder)
            /** The folder just opened. */
            val current: OpenFolder? = synchronized(lock) { open }
            if (current == null) {
                answer.complete(null)
                return@execute
            }
            current.held.invokeOnCompletion {
                answer.complete(heldRowsOfOpen(current))
            }
        }
        return answer
    }

    /**
     * What:     the packed rows of [current]'s kept list, when its read is in and named tracks.
     * Why:      the opening and the measuring service ask the list in memory instead of the file.
     */
    @OptIn(ExperimentalCoroutinesApi::class)
    private fun heldRowsOfOpen(current: OpenFolder): PackedTracks? {
        if (!current.held.isCompleted) {
            return null
        }
        /** The app's own copy. */
        val held: List<Pair<String, String>> = current.held.getCompleted()
        /** The packed rows behind it, when it has them. */
        val rows: PackedTracks? = (held as? PackedFileList)?.tracks
        return rows?.takeIf { list -> list.size > 0 }
    }

    /**
     * Size and time by path of [folder]'s files as its file gave them, handed out once so that they do not stay in
     * memory beside the list built from them. Empty before the file answered.
     */
    fun takeFileFacts(folder: String): Map<String, FileFacts> {
        /** The open folder, when it is still [folder]. */
        val current: OpenFolder = synchronized(lock) { open }?.takeIf { it.folder == folder } ?: return emptyMap()
        if (!current.factsUntaken || !current.list.isCompleted) {
            return emptyMap()
        }
        current.factsUntaken = false
        /** The list the opening made, whose rows carry the facts. */
        val listed: PackedFileList = current.list.getCompleted() as? PackedFileList ?: return emptyMap()
        return FactsInRows(listed.tracks)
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

    /** Deletes the clear held list of [folder] after its folder turned to the private cache for its levels. */
    internal fun dropHeldList(folder: String) {
        heldWork.execute {
            if (known.placeOf(folder) == MusicFolderPlace.PRIVATE && heldLists.deleteClear(folder)) {
                heldNow = null
            }
        }
    }

    /** Switches to [folder] on the control thread. */
    private fun use(folder: String?, reopenEnded: Boolean = false, kept: String? = null) {
        /** Folder open before this switch. */
        val previous: OpenFolder?
        /** Folder to read answers for, or null when none is chosen. */
        val next: OpenFolder?
        synchronized(lock) {
            previous = open
            if (previous?.folder == folder && !(reopenEnded && previous?.ended == true)) {
                if (folder == null) {
                    // Also at a start with no remembered folder, a list left over goes.
                    heldWork.execute { heldLists.keepOnly(kept) }
                    // A folder that is remembered and not open has lost its access: what was said about it,
                    // perhaps in an earlier run of the app, no longer holds.
                    if (kept != null) {
                        writes.switched(null)
                    }
                }
                return
            }
            next = if (folder == null) null else OpenFolder(folder, facadeFor(folder))
            open = next
            writes.switched(folder)
            known.switched(folder)
        }
        previous?.facade?.close()
        previous?.list?.complete(emptyList())
        previous?.place?.complete(null)
        previous?.held?.complete(emptyList())
        // A folder that was given up or replaced takes its held list with it; one only out of reach keeps it.
        heldWork.execute { heldLists.keepOnly(folder ?: kept) }
        if (next != null) {
            // What:     `known.listHeldWhole()` gives the whole rows the app already holds in memory for this folder.
            // Why:      no reader asks the kept list's file again when the whole list in memory answers; a part shown
            //           before the whole list is not the kept list.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const held = known.listHeldWhole();
            // if (held !== null) next.held.complete(new PackedFileList(held));
            // ```
            /** The whole list the app holds in memory for this folder, or null. */
            val inMemory: PackedTracks? = known.listHeldWhole()
            if (inMemory != null) {
                /** Pairs view of the list in memory. */
                val pairs = PackedFileList(inMemory)
                next.facade.remember(pairs)
                next.held.complete(pairs)
            } else if (heldLists.keeps(next.folder)) {
                heldWork.execute { readHeld(next) }
            } else {
                next.held.complete(emptyList())
            }
            startAnswerThread { readAnswers(next) }
        }
    }

    /** Opens one folder's library and applies its answers until it ends. */
    private fun readAnswers(current: OpenFolder) {
        try {
            current.facade.start()
            // What:     `if (heldLists.keeps(current.folder)) runBlocking { current.held.await() }`
            //           waits for the one read.
            // Why:      the address of a provider whose ids are not paths comes from the kept list; waiting for that
            //           same read lets the opening's rows match the list in memory
            //           instead of holding a level and length by path for every song.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (await heldLists.keeps(current.folder)) await runBlocking(() => current.held.await());
            // ```
            if (heldLists.keeps(current.folder)) {
                runBlocking { current.held.await() }
            }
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
            current.ended = true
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

    /** The whole list the app will show for [current], or null while only parts of a list still arriving stand. */
    private fun wholeListOf(current: OpenFolder): PackedTracks? =
        known.listHeldWhole() ?: heldRowsOfOpen(current)

    /** Applies one run of what the folder's file held when it was opened; the last run completes the list. */
    private fun applyOpened(current: OpenFolder, answer: MusicFolderAnswer.Opened, ticket: Int) {
        if (answer.failed) {
            current.ended = true
        }
        // Every run carries the last place, so whoever waits need not wait for every row of the opening. Where the
        // provider's addresses follow no path, its song has a name only once the kept list stands beside this
        // opening: the next run after that answers. A later complete on the same value is harmless.
        if (!answer.failed && !current.place.isCompleted) {
            /** The last place with its track's address, when this run names one. */
            val place: FolderPlace? = answer.lastPlace?.let { last ->
                last.copy(trackUri = current.facade.trackUriOf(last.path))
            }
            if (place != null && place.trackUri != null) {
                current.place.complete(place)
            }
        }
        /** What the runs so far have made. */
        val reading: OpeningRead = current.reading ?: run {
            // What:     `wholeListOf(current)` picks the whole list the app shows, never a part shown before it.
            // Why:      comparing with a part left every song of the file unmatched and built a second list beside it.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const installedRows = known.listHeldWhole() ?? heldRowsOfOpen(current);
            // const begun = new OpeningRead(installedRows, current.folder);
            // current.reading = begun;
            // if (installedRows !== null && !answer.failed) known.appointColumns(current.folder, installedRows);
            // ```
            /** Whole rows the opening compares with, or null when no whole list is there yet. */
            val installedRows: PackedTracks? = wholeListOf(current)
            OpeningRead(
                installed = installedRows,
                unit = current.folder,
            ).also { begun ->
                current.reading = begun
                if (installedRows != null && !answer.failed) {
                    known.appointColumns(current.folder, installedRows)
                }
            }
        }
        // What:     A `HashMap` from path to address, like a JS `Map`, filled by the loop below and dropped on return.
        // Why:      Making an address is the dearest step a song has here, so each is made once
        //           and the levels look it up; it holds one run's addresses only.
        /** Address by path, for this run only. */
        val addresses: HashMap<String, String> = HashMap()
        /** Row by address, for this run only, to put levels into the rows. */
        val rowOf: HashMap<String, Int> = HashMap()
        for (path in answer.paths) {
            // `?: continue` skips a path that no address is known for yet.
            /** Address of this path's track. */
            val uri: String = current.facade.trackUriOf(path) ?: continue
            addresses[path] = uri
            /** The row built for this song, or one less than the negated matched row's position. */
            val row: Int = reading.add(uri, path, answer.facts[path])
            if (row >= 0) {
                if (reading.levelsInRows) {
                    rowOf[uri] = row
                }
            } else if (!reading.levelsInRows) {
                rowOf[uri] = -1 - row
            }
        }
        // A run with a path no address is known for yet is kept, so that a held list or a walk may name it.
        /** Whether this run has such a path. */
        val unnamed: Boolean = addresses.size != answer.paths.size
        if (unnamed) {
            reading.unnamed.add(answer.toName())
        }
        // `addresses::get` passes the map's lookup as the function that names a path.
        setLevels(current, answer.levels, addresses::get)
        /** What the file holds, by track address. */
        val tracks: Map<String, KnownTrack> =
            tracksOf(current, answer.levels, answer.seconds, uriOf = addresses::get)
        // Before the folder counts as read, so that nothing measured already is taken for unmeasured.
        if (!answer.failed) {
            forgetWritten(tracks)
            if (answer.last) {
                writeAgain(current)
            }
        }
        if (reading.levelsInRows) {
            for ((uri, row) in rowOf) {
                tracks[uri]?.let { track -> reading.setKnown(row, track) }
            }
        }
        /** The whole list, once its last run stands in it. */
        val rows: PackedTracks? = if (answer.last) reading.rows() else null
        // Before the folder counts as read, so that whoever waits for a level finds it.
        if (rows != null && reading.levelsInRows && !answer.failed) {
            known.holdOpening(current.folder, rows, ticket)
        }
        known.opened(
            current.folder,
            tracks,
            answer.failed,
            ticket,
            first = answer.first,
            last = answer.last,
            inRows = reading.levelsInRows,
            placed = rowOf,
            placedIn = reading.installedList,
        )
        if (rows != null) {
            finishOpened(current, answer, reading, rows, lastRunKept = unnamed)
        }
    }

    /** Completes the folder's list and, when every track has its address, its last place. */
    private fun finishOpened(
        current: OpenFolder,
        answer: MusicFolderAnswer.Opened,
        reading: OpeningRead,
        rows: PackedTracks,
        lastRunKept: Boolean,
    ) {
        current.reading = null
        /** The last place with its track's address. */
        val place: FolderPlace? =
            answer.lastPlace?.let { last -> last.copy(trackUri = current.facade.trackUriOf(last.path)) }
        /** The list as the callers of [listOf] read it. */
        val list = PackedFileList(rows)
        synchronized(lock) {
            if (open !== current) {
                return
            }
            // Before the list, so that whoever waits for the list finds them.
            current.factsUntaken = true
            current.list.complete(list)
        }
        known.listHeld()?.let(list::readFrom)
        // With every track named, the whole library's levels do not stay in memory a second time.
        if (reading.unnamed.isEmpty() && (place == null || place.trackUri != null)) {
            current.opened = emptyList()
            current.place.complete(place)
            return
        }
        // The last run is kept for its last place even when its own paths are all named.
        if (!lastRunKept) {
            reading.unnamed.add(answer.toName())
        }
        current.opened = reading.unnamed
        nameAgain(current)
    }

    /** Lets go of measured levels that wait to be written and that the file, holding [tracks], has already. */
    private fun forgetWritten(tracks: Map<String, KnownTrack>) {
        /** Tracks of this run the file holds a whole measurement of. */
        val held: Set<String> = tracks.filterValues { track -> track.gain != null && track.kind != ESTIMATE_KIND }.keys
        if (held.isNotEmpty()) {
            wrote(held.toList())
        }
    }

    /** Writes into [current] what this process measured and its file does not hold; see [forgetWritten]. */
    private fun writeAgain(current: OpenFolder) {
        /** Levels that still wait to be written. */
        val levels: List<MusicFolderMeasuredLevel> = stillToWrite(current.folder, emptySet())
        if (levels.isEmpty()) {
            return
        }
        for (level in levels) {
            known.measured(
                level.trackUri,
                KnownTrack(level.gain, level.kind, level.measuredPeak, level.durationSeconds),
            )
            recordMeasured(current.folder, level)
        }
        current.facade.flush()
    }

    /** Takes one answer about a write or a look of [current] into the table and into what is known. */
    private fun applyWritten(current: OpenFolder, answer: MusicFolderAnswer.Written, ticket: Int) {
        /** URIs whose levels no longer count. */
        val gone: List<String> = answer.noLongerCounting.mapNotNull(current.facade::trackUriOf)
        if (gone.isNotEmpty()) {
            gains.forget(gone)
        }
        setLevels(current, answer.levels)
        if (answer.failure == null && answer.recordsWritten > 0) {
            wrote(answer.levels.mapNotNull { level -> current.facade.trackUriOf(level.path) })
        }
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
            last = answer.last,
        )
        if (!answer.last) {
            return
        }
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

    /**
     * Reads the held list of [current] and hands its addresses on, so that the file's levels can be named before a
     * walk, for a provider whose addresses no path gives. Runs on [heldWork].
     */
    private fun readHeld(current: OpenFolder) {
        /** The held list; empty for a folder none is kept for. */
        var held: List<Pair<String, String>> = emptyList()
        /** What the file was last read as, or null when no file answered. */
        var kept: HeldKept? = null
        try {
            if (heldLists.keeps(current.folder)) {
                /** The list and whether its file is sealed, as read from the app's own storage. */
                val heldFile: HeldList = heldLists.read(current.folder)
                held = heldFile.tracks
                /** The file's digest and sealing, or null for a stand-in that gives none. */
                val stamp: HeldListStamp? = heldFile.stamp
                kept = HeldKept(
                    digest = stamp?.digest ?: digestOf(held),
                    sealed = stamp?.sealed ?: heldFile.sealed,
                )
            }
            if (held.isNotEmpty()) {
                current.facade.remember(held)
                nameAgain(current)
                known.listHeld()?.let { rows -> (held as? PackedFileList)?.readFrom(rows) }
            }
        } catch (expectedFailure: Exception) {
            reportFailure(expectedFailure)
        } finally {
            // The kept file's stamp stands beside the list,
            // so comparing a later walk asks neither the file nor a hash pass.
            current.held.complete(held)
            kept?.let { found -> heldNow = current.folder to found }
        }
    }

    /**
     * Puts the levels and the last place of an opening answer that came before the addresses under their tracks. The
     * place stays unanswered while its track has no address, until a whole walk has been handed over.
     */
    private fun nameAgain(current: OpenFolder) {
        /** The runs of the opening answer that still name paths without an address, when it is in. */
        val runs: List<MusicFolderAnswer.Opened> = current.opened
        if (runs.isEmpty()) {
            return
        }
        /** Says which opening it is; null once another folder is open. */
        val ticket: Int = ticketOf(current) ?: return
        /** Read before naming, so that a walk that ends meanwhile does not count as looked into here. */
        val walked: Boolean = current.walked
        for (run in runs) {
            /** Tracks nothing is known of yet, which no later answer named. `filterKeys` keeps the matching entries. */
            val unnamed: Map<String, KnownTrack> =
                tracksOf(current, run.levels, run.seconds).filterKeys { uri -> known.trackOf(uri) == null }
            // A later answer's level is newer than the opening's and stays in the table of gains.
            setLevels(current, run.levels.filter { level -> current.facade.trackUriOf(level.path) in unnamed })
            known.answered(
                answered = current.folder,
                tracks = unnamed,
                gone = emptyList(),
                looked = false,
                failed = false,
                worked = false,
                ticket = ticket,
            )
        }
        /** The last run, which carries the last place. */
        val opened: MusicFolderAnswer.Opened = runs.last()
        /** The last place with its track's address, when there is one by now. */
        val place: FolderPlace? =
            opened.lastPlace?.let { last -> last.copy(trackUri = current.facade.trackUriOf(last.path)) }
        if (walked || opened.lastPlace == null || place?.trackUri != null) {
            current.place.complete(place)
        }
        if (walked) {
            current.opened = emptyList()
        }
    }

    /** Writes the list of a whole walk of [folder] when it differs from what is held. Runs on [heldWork]. */
    private fun hold(folder: String, walked: List<Track>) {
        /** Where the folder's levels belong now, which also says whether its list needs a seal. */
        val place: MusicFolderPlace = known.placeOf(folder)
        if (place != MusicFolderPlace.FILE && place != MusicFolderPlace.PRIVATE) {
            return
        }
        /** Whether names must stay out of clear text in the app's own storage. */
        val sealed: Boolean = place == MusicFolderPlace.PRIVATE
        /** The walk in path order, since a provider may list the same folder in another order; no pair is stored. */
        val sorted: List<Pair<String, String>> = walked.packedRows()?.let { rows -> PackedFileList(rows) }
            ?: pairsOf(walked).sortedBy { (_, path) -> path }
        /** What is held for this folder, unknown after another folder's. */
        val remembered: HeldKept? = heldNow?.takeIf { it.first == folder }?.second
        // What:     `remembered ?: heldLists.stamp(folder)` asks the file's stamp only when memory has none.
        // Why:      a new walk compared with the old list reads the file piece by piece and holds no second list.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const before = remembered ?? heldLists.stamp(folder);
        // ```
        /** What stands in the file now, from memory or read piece by piece. */
        val before: HeldKept? = remembered ?: heldLists.stamp(folder)?.let { stamp ->
            /** The stamp kept for a later walk in this process. */
            val kept = HeldKept(digest = stamp.digest, sealed = stamp.sealed)
            heldNow = folder to kept
            kept
        }
        /** The digest of the walk's list, taken before anything is written: most starts find nothing changed. */
        val after: String = digestOf(sorted)
        if (after == before?.digest && sealed == before.sealed) {
            return
        }
        if (heldLists.write(folder, sorted, sealed)) {
            heldNow = folder to HeldKept(digest = after, sealed = sealed)
        } else {
            Log.w(OWNER_LOG_TAG, "a folder's held list was not written")
        }
    }

    /** The address and path of each of [tracks]; packed rows make each pair only when it is read. */
    private fun pairsOf(tracks: List<Track>): List<Pair<String, String>> =
        tracks.packedRows()?.let { rows -> PackedFileList(rows) }
            ?: tracks.map { track -> track.uri to track.displayPath }

    /** The facts of a report by track address, leaving out paths the provider cannot name. */
    private fun tracksOf(
        current: OpenFolder,
        levels: List<MusicFolderLevel>,
        seconds: Map<String, Double>,
        touched: List<String> = emptyList(),
        uriOf: (String) -> String? = current.facade::trackUriOf,
    ): Map<String, KnownTrack> {
        /** Levels by path, to join them with the lengths. */
        val byPath: Map<String, MusicFolderLevel> = levels.associateBy { level -> level.path }
        /** The answer being filled. */
        val tracks: MutableMap<String, KnownTrack> = HashMap()
        for (path in byPath.keys + seconds.keys + touched) {
            /** Address of the track, when the provider can name it. */
            val uri: String = uriOf(path) ?: continue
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
    private fun setLevels(
        current: OpenFolder,
        levels: List<MusicFolderLevel>,
        uriOf: (String) -> String? = current.facade::trackUriOf,
    ) {
        /** Levels with the track URI each belongs to. */
        val named: List<Pair<String, MusicFolderLevel>> = levels.mapNotNull { level ->
            uriOf(level.path)?.let { uri -> uri to level }
        }
        if (named.isNotEmpty()) {
            gains.set(named)
        }
    }
}

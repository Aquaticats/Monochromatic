// One background peak-sweep run: compares the stored media index mark first, lists the media index once only when the
// mark moved, plans from the sweep ledger, measures the planned tracks and records a new mark only after a complete
// look. An unchanged folder touches no library listing, no peak cache and no music file.

// What:     `package dev.monochromatic.musicplayer` places this run beside the worker that calls it and the stores it
//           reads.
// Why:      the worker, the ledger and the media sources share this package's internal names.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer

// What:     `import android.content.Context` supplies preferences, permissions and content queries.
// Why:      the run reads the held folder, the stored look and the media index through it.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Context } from "android/content";
// ```
import android.content.Context

// What:     `import android.net.Uri` is the granted folder's tree URI.
// Why:      the media index mark and query both take the tree URI.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Uri } from "android/net";
// ```
import android.net.Uri

// What:     `import android.util.Log` writes the run's own status lines under the sweep tag.
// Why:      on-device verification can tell a skipped run from a swept one without logging any name.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Log } from "android/util";
// ```
import android.util.Log

// What:     `DocumentsContract` reads the document id out of an address.
// Why:      a track's path below the folder is its id without the folder's.
//
// In TS you'd write (pseudocode):
// ```ts
// const path = id.slice(top.length + 1);
// ```
import android.provider.DocumentsContract

// What:     `FolderWalkResult` is what a walk of the folder hands its owner.
// Why:      the run hands the owner a look without walking.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { FolderWalkResult } from "./core/FolderWalkResult";
// ```
import dev.monochromatic.musicplayer.core.FolderWalkResult

// What:     `AtPlaces` reads the entries of a list at some places.
// Why:      the planned songs are read out of the listing where they stand.
//
// In TS you'd write (pseudocode):
// ```ts
// import { AtPlaces } from "./core/SongsAtPlaces";
// ```
import dev.monochromatic.musicplayer.core.AtPlaces

// What:     `Places` is a growing list of positions held as plain numbers.
// Why:      a look at the whole library notes which songs answered, without an object for each.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Places } from "./core/SongsAtPlaces";
// ```
import dev.monochromatic.musicplayer.core.Places

// What:     `TrackSignatures` answers the signature of an address.
// Why:      a list without rows is asked by address.
//
// In TS you'd write (pseudocode):
// ```ts
// import { TrackSignatures } from "./core/TrackSignatures";
// ```
import dev.monochromatic.musicplayer.core.TrackSignatures

// What:     `WalkedFile` is one file of such a look: path, size and time.
// Why:      the tracks about to be measured are shown this way.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { WalkedFile } from "./core/FolderWalkResult";
// ```
import dev.monochromatic.musicplayer.core.WalkedFile

// What:     `import androidx.core.net.toUri` turns a track's stored address back into a Uri for measuring.
// Why:      `Track.uri` is plain text while `measureAndCache` takes a parsed Uri.
//
// In TS you'd write (pseudocode):
// ```ts
// import { toUri } from "androidx/core/net";
// ```
import androidx.core.net.toUri

// What:     `CoroutineDispatcher` decides which thread a suspended function runs on.
// Why:      the run is handed the threads it measures on, and tests hand it others.
//
// In TS you'd write (pseudocode):
// ```ts
// // Built in: there is one event loop and nothing to choose.
// ```
import kotlinx.coroutines.CoroutineDispatcher

// What:     `AtomicBoolean` is a true-or-false value that threads change without a lock.
// Why:      several measuring threads note a song passed over.
//
// In TS you'd write (pseudocode):
// ```ts
// // One thread, so a plain boolean.
// ```
import java.util.concurrent.atomic.AtomicBoolean

// What:     `import dev.monochromatic.musicplayer.core.MediaStoreMark` is the media index version and generation pair.
// Why:      the run compares the pair read now with the pair stored by the last complete look.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { MediaStoreMark } from "./core/FolderWalkGate";
// ```
import dev.monochromatic.musicplayer.core.MediaStoreMark

// What:     `import dev.monochromatic.musicplayer.core.SweepLedger` is the record of tracks already measured or failed.
// Why:      the run measures only tracks the ledger says are new or changed.
//
// In TS you'd write (pseudocode):
// ```ts
// import { SweepLedger } from "./core/SweepLedger";
// ```
import dev.monochromatic.musicplayer.core.SweepLedger

// What:     `import dev.monochromatic.musicplayer.core.SweepLook` is the note of the last whole look.
// Why:      the run compares the folder's mark with it.
//
// In TS you'd write (pseudocode):
// ```ts
// import { SweepLook } from "./core/SweepLook";
// ```
import dev.monochromatic.musicplayer.core.SweepLook

// What:     `import dev.monochromatic.musicplayer.core.lookIsCurrent` is the pure stored-look comparison.
// Why:      it keeps the "unchanged folder" decision testable without Android.
//
// In TS you'd write (pseudocode):
// ```ts
// import { lookIsCurrent } from "./core/SweepLook";
// ```
import dev.monochromatic.musicplayer.core.lookIsCurrent

// What:     `import dev.monochromatic.musicplayer.core.trackFileNameOf` extracts the bare file name for a failure
//           notification.
// Why:      the notification names only file names, never folder paths.
//
// In TS you'd write (pseudocode):
// ```ts
// import { trackFileNameOf } from "./core/TrackDisplayPath";
// ```
import dev.monochromatic.musicplayer.core.trackFileNameOf

/** Logcat tag shared with the rest of the sweep code. */
private const val BACKGROUND_TAG: String = "PeakSweep"

/**
 * Has the folder's owner read its file and waits for the answer, so the run knows what stands in it.
 *
 * The look it sends names no file and is not complete, so no folder is walked and nothing is taken for gone: files
 * the media index lacks are found by the walk of the app's next start.
 */
private suspend fun lookAtFolder(context: Context, root: Uri): MusicFolderPlace {
    // What:     `emptyList()` is a list with nothing in it, typed by where it goes.
    // Why:      the owner answers where levels belong only after a look, and this one costs no query.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // walked(app, root, { tracks: [], files: [], complete: false });
    // ```
    MusicFolderProcessOwner.walked(context, root.toString(), FolderWalkResult(emptyList(), emptyList(), false))
    return MusicFolderMeasuring.answerFor(context, root.toString())
}

/**
 * Shows the folder's file the tracks about to be measured, each asked of the provider once: these are the new ones
 * of a changed library. Without a record of its file, a level with a time in whole seconds would be held back until
 * a walk showed that file, and lost if the process ended first.
 */
private suspend fun showToFolder(context: Context, root: Uri, tracks: List<Track>, stopped: () -> Boolean) {
    showInOneLook(context, root, tracks, stopped) { look ->
        MusicFolderProcessOwner.walked(context, root.toString(), look)
    }
    if (!stopped()) {
        MusicFolderMeasuring.answerFor(context, root.toString())
    }
}

// What:     `class ShownFiles(...) : AbstractList<WalkedFile>()` is a read-only list that makes an element when it is
//           asked for one. Its sibling `ArrayList` holds every element. `LongArray` is an array of plain numbers.
// Why:      a first measuring shows the folder every song of the library, and one look has to name them all.
//
// In TS you'd write (pseudocode):
// ```ts
// const shownFile = (at: number) =>
//   ({ pathBelowFolder: pathOf(tracks[at]), sizeBytes: sizes[at], modifiedMs: times[at] });
// ```
/** The files of [tracks] as a walk would have listed them, held as two numbers a song. */
private class ShownFiles(
    /** The songs shown, in the order of the two arrays. */
    private val tracks: List<Track>,
    /** Bytes of each file; longer than [tracks] when a song gave no answer. */
    private val sizes: LongArray,
    /** Time of each file in milliseconds. */
    private val times: LongArray,
    /** Document id of the chosen folder, which every id below it starts with. */
    private val top: String,
) : AbstractList<WalkedFile>() {
    /** Number of songs shown. */
    override val size: Int get() = tracks.size

    /** The file at [index], made for this call. */
    override fun get(index: Int): WalkedFile = WalkedFile(
        DocumentsContract.getDocumentId(tracks[index].uri.toUri()).removePrefix(top).removePrefix("/"),
        sizes[index],
        times[index],
    )
}

/**
 * Hands `tell` one look at all of [tracks]; a stopped run tells none. It is one and not several, because the folder's
 * owner writes its file after every look, and a drive that takes no additions gets the whole file each time.
 * `(FolderWalkResult) -> Unit` is a function that takes a look.
 */
internal fun showInOneLook(
    context: Context,
    root: Uri,
    tracks: List<Track>,
    stopped: () -> Boolean,
    tell: (FolderWalkResult) -> Unit,
) {
    /** Places in [tracks] of the songs whose file answered. */
    val answered = Places()
    /** Bytes of those files. */
    val sizes = LongArray(tracks.size)
    /** Times of those files. */
    val times = LongArray(tracks.size)
    for (at in tracks.indices) {
        if (stopped()) {
            return
        }
        /** Size and time as the provider gives them; null when it does not tell in time. */
        val stamp: FileStamp = MusicFolderMeasuring.stampNow(context, tracks[at].uri.toUri()) ?: continue
        sizes[answered.size] = stamp.sizeBytes
        times[answered.size] = stamp.modifiedMs
        answered.add(at)
    }
    /** The songs of those files. */
    val shown: List<Track> = AtPlaces(tracks, answered.toArray())
    tell(FolderWalkResult(shown, ShownFiles(shown, sizes, times, DocumentsContract.getTreeDocumentId(root)), false))
}

// What:     `enum class BackgroundSweepResult` names how one background run ended.
// Why:      the worker logs the outcome and the host tests assert the exact branch taken.
//
// In TS you'd write (pseudocode):
// ```ts
// type BackgroundSweepResult = "SKIPPED_NO_FOLDER" | "SKIPPED_NO_PERMISSION" | ...;
// ```
/** Outcome of one background sweep run. */
internal enum class BackgroundSweepResult {
    /** No chosen folder is held, so the run left the library to the app's own paths. */
    SKIPPED_NO_FOLDER,

    /** The audio permission is not held, so the run could not read the media index. */
    SKIPPED_NO_PERMISSION,

    /** The media index answered no mark for the held folder, so the run did nothing. */
    SKIPPED_NO_MARK,

    /** The stored mark still matched the media index, so the run listed and opened nothing. */
    SKIPPED_UNCHANGED,

    /** The stored ledger could not open because the cache stayed locked. */
    LEDGER_LOCKED,

    /** The media index query failed or answered nothing, so the stored mark stayed as it was. */
    INDEX_UNAVAILABLE,

    /** The media index listed only tracks the ledger already knows; the moved mark was recorded. */
    NOTHING_NEW,

    /** Every planned track was visited and the new mark was recorded. */
    SWEPT_COMPLETE,

    /** The run stopped or visited only part of its planned tracks; no new mark was recorded. */
    SWEPT_PARTIAL,

    /** The foreground service measures or waits to, so this run did nothing. */
    SERVICE_MEASURES,
}

// What:     `class BackgroundSweepRun(context, ...)` is the injectable body of the background sweep.
// Why:      the host tests replace the cache and file seams with counters while the production worker uses the real
//           defaults, so the "no listing, no file, no cache" rule is proved without a device.
//
// In TS you'd write (pseudocode):
// ```ts
// class BackgroundSweepRun {
//   constructor(context: Context, maxTracks: number, stopped: () => boolean, ...) {}
//   async run(): BackgroundSweepResult { /* ... */ }
// }
// ```
/**
 * Runs one background sweep, checking the stored media index mark before any listing, cache access or music file.
 *
 * @param context any context of this app
 * @param maxTracks test cap on how many planned tracks one run may visit
 * @param stopped answers whether WorkManager stopped this run before it finished
 * @param folderOf reads the held folder tree URI; defaults to the persisted library root
 * @param markOf reads the media index mark of a folder; defaults to MediaStore's version and generation
 * @param listIndex lists the held folder from the media index, comparing with the list it is given; defaults to the
 *   one index query
 * @param heldList the list the app holds for the folder, or null; the run reads it in place of its own listing when
 *   both name the same files with the same sizes and times
 * @param readLedger reads the stored sweep ledger; defaults to the sealed ledger file
 * @param writeLedger saves the sweep ledger; defaults to the sealed ledger file
 * @param showFiles shows the folder's file the tracks about to be measured
 * @param registerViews registers the library views with the peak cache
 * @param exactPeaks asks the peak cache which wanted tracks already carry an exact peak
 * @param measure measures one planned track, or reports it already cached
 * @param viewLookupsDone tells the peak cache the run's view lookups finished
 * @param reportFailures posts the analysis failure notification for new failures
 * @param needCache tells the process-start warm-up that this run needs the peak cache
 * @param dispatcher runs the measuring; defaults to the charging job's lowest-priority thread on every core
 * @param workers how many songs may be measured at once while [several] says so; else one
 * @param several answers, again before each song, whether several may measure now
 * @param turn the turn shared with the foreground service
 */
internal class BackgroundSweepRun(
    private val context: Context,
    private val maxTracks: Int = Int.MAX_VALUE,
    private val stopped: () -> Boolean = { false },
    private val dispatcher: CoroutineDispatcher = chargingSweepDispatcher,
    private val folderOf: (Context) -> Uri? = LibraryRoot::heldRoot,
    private val markOf: (Context, Uri) -> MediaStoreMark? = FolderIndexSource::mediaStoreMarkOf,
    private val listIndex: suspend (Context, Uri, PackedTracks?) -> List<Track>? = FolderIndexSource::query,
    private val heldList: (Context) -> PackedTracks? = ::heldSweepList,
    private val readLedger: (Context) -> SweepLedgerRead = ::readSweepLedger,
    private val writeLedger: (Context, SweepLedger) -> Unit = ::writeSweepLedger,
    private val placeOfFolder: suspend (Context, Uri) -> MusicFolderPlace = ::lookAtFolder,
    private val measuredInFolder: ((Context, String) -> Boolean)? = null,
    private val showFiles: suspend (Context, Uri, List<Track>, () -> Boolean) -> Unit = ::showToFolder,
    private val flushFolder: (Context) -> Unit = { appContext -> MusicFolderProcessOwner.of(appContext).flush() },
    private val registerViews: suspend (Context, List<Track>) -> Unit = { appContext, tracks ->
        TruePeakGain.registerViews(appContext, tracks)
    },
    private val exactPeaks: suspend (Context, List<Track>, Set<String>) -> Set<String> = ::exactPeaksByPage,
    private val measure: suspend (Context, Track, Set<String>) -> SweepOutcome = { appContext, track, exact ->
        if (track.uri in exact) SweepOutcome.CACHED else measureAndCache(appContext, track.uri.toUri(), dispatcher)
    },
    private val viewLookupsDone: suspend (Context, List<Track>) -> Unit = { _, tracks ->
        TruePeakGain.viewLookupsDone(tracks)
    },
    private val reportFailures: (Context, List<String>) -> Unit = { appContext, names ->
        AnalysisFailures.report(appContext, names)
    },
    private val needCache: () -> Unit = ProcessStartCacheGate::needCache,
    private val accessTaken: (Context) -> Boolean = { appContext -> LibraryRoot.folderAccessTaken(appContext) != null },
    private val withdrawNotice: (Context) -> Unit = AnalysisFailures::withdraw,
    private val workers: Int = CHARGING_SWEEP_WORKERS,
    private val several: () -> Boolean = { severalMayMeasure(context) },
    private val turn: SweepTurn = SweepTurn.shared,
) {
    /** Runs the decision, index listing, ledger planning and the sweep of the planned tracks. */
    suspend fun run(): BackgroundSweepResult =
        // What:     `?: run { ... }` takes the block's value when the left side is null.
        // Why:      null means the service has the turn.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return (await turn.forCharging(sweep)) ?? "SERVICE_MEASURES";
        // ```
        turn.forCharging {
            try {
                runHoldingTheList()
            } finally {
                HeldTrackFacts.release(this)
            }
        } ?: run {
            Log.i(BACKGROUND_TAG, "PeakSweepWorker skipped: the foreground service measures")
            BackgroundSweepResult.SERVICE_MEASURES
        }

    /**
     * The folder's songs as the media index lists them now, read from the app's own list when that is the same. A
     * null listing stays null and never answers the held rows: a folder that left or lost its grant still ends the
     * run as unavailable. A function of its own, so that the fresh listing is let go of with its frame.
     */
    private suspend fun listFolder(root: Uri): List<Track>? {
        /** Rows the app holds, or null when it holds none. */
        val held: PackedTracks? = heldList(context)
        /** Listing the media index answered, or null when it could not list the folder. */
        val listed: List<Track>? = listIndex(context, root, held)
        return listToMeasure(held, listed)
    }

    /** The body of [run], which lets the list it holds go afterwards. */
    private suspend fun runHoldingTheList(): BackgroundSweepResult {
        // What:     `val root: Uri? = folderOf(context)` reads the chosen folder grant, or null when none is held.
        // Why:      a media index mark belongs to a chosen folder's volume; no folder leaves the library to the app.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const root = folderOf(context);
        // ```
        /** Chosen folder tree URI, or null when none is held. */
        val root: Uri? = folderOf(context)
        if (root == null) {
            Log.i(BACKGROUND_TAG, "PeakSweepWorker skipped: no chosen folder mark")
            return BackgroundSweepResult.SKIPPED_NO_FOLDER
        }
        if (!hasAudioPermission(context)) {
            Log.i(BACKGROUND_TAG, "PeakSweepWorker skipped: audio permission not held")
            return BackgroundSweepResult.SKIPPED_NO_PERMISSION
        }
        /** Media index mark of the chosen folder's volume, or null when the index has no mark to give. */
        val mark: MediaStoreMark? = markOf(context, root)
        if (mark == null) {
            Log.i(BACKGROUND_TAG, "PeakSweepWorker skipped: no media index mark")
            return BackgroundSweepResult.SKIPPED_NO_MARK
        }
        /** Text of the chosen tree URI, stored and compared with the mark. */
        val folderKey: String = root.toString()
        /** Stored look of the last complete library look, or null when none was recorded. */
        val last: SweepLook? = readSweepLook(context)
        if (lookIsCurrent(last, folderKey, mark)) {
            Log.i(BACKGROUND_TAG, "PeakSweepWorker skipped: the folder's media index mark is unchanged")
            return BackgroundSweepResult.SKIPPED_UNCHANGED
        }
        /** Tracks the media index lists for the chosen folder, or null when the index could not list it. */
        val indexed: List<Track>? = listFolder(root)
        if (indexed == null) {
            Log.w(BACKGROUND_TAG, "PeakSweepWorker skipped: the media index did not list the chosen folder")
            return BackgroundSweepResult.INDEX_UNAVAILABLE
        }
        /** The listing's rows, which hold the size and time of each song. */
        val rows: PackedTracks? = indexed.packedRows()
        // Held while the run lasts, for the measuring that asks by address.
        HeldTrackFacts.hold(this, rows)
        /** Every listed address, in the list's order, each made when it is read. */
        val listed: List<String> = sweepAddressesOf(indexed)
        needCache()
        // The one owner of the folder looks and answers before anything is measured; nothing it uses is closed.
        /** Where the folder's levels belong. */
        val place: MusicFolderPlace = placeOfFolder(context, root)
        if (place == MusicFolderPlace.GONE) {
            return BackgroundSweepResult.INDEX_UNAVAILABLE
        }
        // Levels measured as a card left are written before anything is planned as unmeasured.
        MusicFolderMeasuring.settle(context, folderKey)
        /** Whether the folder's file is the place for levels. */
        val inFile: Boolean = place == MusicFolderPlace.FILE
        /** Stored ledger, or null when the cache stayed locked. */
        val ledgerRead: SweepLedger? = readLedger(context).ledgerOrNull()
        /** The ledger to plan against; a folder's file needs no key, so a locked cache stops nothing there. */
        val readBack: SweepLedger = ledgerRead ?: if (inFile) {
            SweepLedger.EMPTY
        } else {
            Log.i(BACKGROUND_TAG, "PeakSweepWorker kept the stored ledger because the cache stayed locked")
            return BackgroundSweepResult.LEDGER_LOCKED
        }
        /**
         * Whether the row of [rows] at [at] needs no whole measurement, from the folder's columns when they hold it.
         */
        val measuredAt: (PackedTracks, Int) -> Boolean
        /** Whether the address needs no whole measurement. */
        val measured: (String) -> Boolean
        /** A test's stand-in for the folder's measurement check, or null for the process's holder. */
        val custom: ((Context, String) -> Boolean)? = measuredInFolder
        if (custom == null) {
            /** What is known of the folder's tracks. */
            val known: MusicFolderKnownLevels = MusicFolderProcessOwner.of(context).known
            measured = { uri -> known.measuredWhole(uri) }
            measuredAt = { list, at -> known.measuredWhole(list, at) }
        } else {
            measured = { uri -> custom(context, uri) }
            measuredAt = { _, at -> custom(context, listed[at]) }
        }
        /** The same, without failures for files whose folder's file holds their level by now. */
        val storedLedger: SweepLedger = if (inFile) {
            readBack.record(
                done = if (rows != null) {
                    signedSongs(
                        uris = listed,
                        list = rows,
                        wanted = measured,
                        wantedAt = { at -> measuredAt(rows, at) },
                    )
                } else {
                    signedSongs(uris = listed, list = rows, wanted = measured)
                },
                failures = emptyList(),
                noteSwept = false,
            ).ledger
        } else {
            readBack
        }
        /** New and changed tracks, plus earlier failures when the library gained new work. */
        val plan = (if (inFile) storedLedger.failuresOnly() else storedLedger).planOver(
            uris = listed,
            list = rows,
            retryFailed = false,
            measured = { uri -> inFile && measured(uri) },
            measuredAt = rows?.let { list -> { at -> inFile && measuredAt(list, at) } },
        )
        if (plan.todo.isEmpty()) {
            // Failures that their folder's file has made good since are forgotten, and their notice with the last.
            if (ledgerRead != null && storedLedger.failedCount != readBack.failedCount) {
                writeLedger(context, storedLedger)
                if (storedLedger.failedCount == 0) {
                    withdrawNotice(context)
                    AnalysisFailures.forgetAllFailedUris()
                }
            }
            writeSweepLook(context, folderKey, mark, trackCount = indexed.size)
            Log.i(BACKGROUND_TAG, "PeakSweepWorker found no new or changed tracks in the media index")
            return BackgroundSweepResult.NOTHING_NEW
        }
        // What:     `AtPlaces(indexed, ...)` reads the planned songs out of the list by their places.
        // Why:      A first measuring plans every song; a list, a map or a set of them is an object for each.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const planned = atPlaces(indexed, plan.todo.places);
        // ```
        /** Planned tracks in plan order. */
        val planned: List<Track> = AtPlaces(indexed, (plan.todo as AtPlaces<String>).places)
        /** Finds the place of a planned address. */
        val places = PlaceOfAddress(listed, rows)
        /** Planned URIs the cache is asked about before decoding. */
        val wanted: Set<String> = AddressesAt(listed, bitsAt(planned), places)
        if (inFile) {
            showFiles(context, root, planned.subList(0, minOf(maxTracks, planned.size)), stopped)
        }
        registerViews(context, indexed)
        /** Planned URIs the cache already holds an exact peak for. */
        val exact: Set<String> = if (inFile) emptySet() else exactPeaks(context, indexed, wanted)
        // What:     `AtomicBoolean` is a true-or-false value that threads change without a lock.
        // Why:      several songs are measured at once.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let passedOver = false;
        // ```
        /** Whether a track was passed over, which leaves this look unfinished. */
        val passedOver = AtomicBoolean(false)
        /** How the measuring of each planned song ended. */
        val marks = SweepMarks(listed) { at -> rows?.signatureAt(at) ?: TrackSignatures.of(listed[at]) }
        /** Outcome tally of this run's planned tracks. */
        val tally = sweepTracksInParallel(
            items = planned,
            workers = workers,
            dispatcher = dispatcher,
            notifyEvery = Int.MAX_VALUE,
            maxTracks = maxTracks,
            process = { track ->
                /** Outcome of this planned track. */
                val outcome: SweepOutcome = measure(context, track, exact)
                if (outcome == SweepOutcome.SKIPPED) {
                    passedOver.set(true)
                }
                marks.note(places.of(track.uri), outcome)
                outcome
            },
            onFlush = { flushFolder(context) },
            onProgress = { _, _ -> },
            // The first worker is the one thread there always was; the others work while several may.
            seatOpen = { worker -> worker == 0 || several() },
            givesUp = { turn.serviceWants },
        )
        /** Ledger with this run's results and the failures that are new. */
        // While the folder may not be read, nothing is held against a file of it.
        val record = storedLedger.record(
            done = marks.done(),
            failures = if (accessTaken(context)) emptyList() else marks.failures(),
            noteSwept = !inFile,
        )
        if (ledgerRead != null) {
            writeLedger(context, record.ledger)
        }
        // A successful measurement clears the row mark, and every decode failure marks its row (D122, D113).
        AnalysisFailures.keepOnlyFailedUris(listed)
        AnalysisFailures.forgetFailedUris(marks.measured().namedBy { (uri, _) -> uri })
        if (!accessTaken(context)) {
            AnalysisFailures.rememberFailedUris(marks.decodeFailures().namedBy { (uri, _) -> uri })
        }
        /** Files that were read and could not be decoded, for the first time. */
        val undecodable: List<String> = undecodableOf(record.newFailures, marks, places)
        if (undecodable.isNotEmpty()) {
            Log.w(BACKGROUND_TAG, "PeakSweepWorker could not decode ${undecodable.size} files")
            reportFailures(
                context,
                AtPlaces(indexed, IntArray(undecodable.size) { at -> places.of(undecodable[at]) })
                    .namedBy { track -> trackFileNameOf(track.displayPath) },
            )
        } else if (ledgerRead != null && record.ledger.failedCount == 0) {
            withdrawNotice(context)
            AnalysisFailures.forgetAllFailedUris()
        }
        viewLookupsDone(context, indexed)
        /** Whether the run visited every planned track and was not stopped by WorkManager. */
        val complete: Boolean = !stopped() && tally.processed == tally.total
        if (!complete) {
            Log.i(
                BACKGROUND_TAG,
                "PeakSweepWorker look cut short processed=${tally.processed}/${tally.total} stopped=${stopped()}",
            )
            return BackgroundSweepResult.SWEPT_PARTIAL
        }
        // A track passed over for a leaving card is still unmeasured: not noting the look makes the next run take it.
        if (passedOver.get()) {
            Log.i(BACKGROUND_TAG, "PeakSweepWorker passed tracks over; the look is not noted")
            return BackgroundSweepResult.SWEPT_PARTIAL
        }
        writeSweepLook(context, folderKey, mark, trackCount = indexed.size)
        Log.i(
            BACKGROUND_TAG,
            "PeakSweepWorker swept ${tally.processed}/${tally.total} tracks " +
                "(measured=${tally.measured} cached=${tally.cached} skipped=${tally.unfingerprintable} " +
                "failed=${tally.failed})",
        )
        return BackgroundSweepResult.SWEPT_COMPLETE
    }
}

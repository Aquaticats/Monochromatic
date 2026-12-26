// What the foreground service prepares before it measures: the list to measure, its rows, every listed address,
// the ledger, the plan and the planned songs by place. A test measures the heap here without measuring a song.

// What:     `package dev.monochromatic.musicplayer` puts this beside the service it prepares for.
// Why:      the pieces it returns are internal to the app's package.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer

// What:     `Context` is Android's handle to the running app.
// Why:      the list, folder place, ledger and views are all asked with it.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Context } from "android/content";
// ```
import android.content.Context

// What:     `Uri` is Android's parsed address.
// Why:      the chosen folder's tree URI keys its mark and its place.
//
// In TS you'd write (pseudocode):
// ```ts
// // the built-in URL
// ```
import android.net.Uri

// What:     `Log` writes the preparation's own warnings under the sweep tag.
// Why:      an incomplete walk or a locked ledger leaves a line on the device.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Log } from "android/util";
// ```
import android.util.Log

// What:     `Dispatchers` names the thread pools coroutines run on.
// Why:      the folder's mark and settle calls block on a provider and run on the IO pool.
//
// In TS you'd write (pseudocode):
// ```ts
// // no equivalent: picture a Worker pool named IO
// ```
import kotlinx.coroutines.Dispatchers

// What:     `withContext` runs a block on another dispatcher and waits for its result.
// Why:      the mark and settle calls stay off the calling thread.
//
// In TS you'd write (pseudocode):
// ```ts
// // Built in: a worker call with await.
// ```
import kotlinx.coroutines.withContext

// What:     `AtPlaces` reads the entries of a list at some places.
// Why:      the planned songs are read out of the library where they stand.
//
// In TS you'd write (pseudocode):
// ```ts
// import { AtPlaces } from "./core/SongsAtPlaces";
// ```
import dev.monochromatic.musicplayer.core.AtPlaces
import dev.monochromatic.musicplayer.core.FolderWalkResult

// What:     `FolderWalkGate` holds the app's own finished walk and the rows it left.
// Why:      the preparing asks it directly, beside the stored look, on whichever thread runs.
//
// In TS you'd write (pseudocode):
// ```ts
// import { FolderWalkGate } from "./core/FolderWalkGate";
// ```
import dev.monochromatic.musicplayer.core.FolderWalkGate

// What:     `MediaStoreMark` is the media index version and generation pair.
// Why:      a complete look records it for the background check.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { MediaStoreMark } from "./core/FolderWalkGate";
// ```
import dev.monochromatic.musicplayer.core.MediaStoreMark

// What:     `SweepLook` is the stored folder and mark of the last complete look.
// Why:      a held list is whole only when a stored look confirms it at the mark read now.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { SweepLook } from "./core/SweepLook";
// ```
import dev.monochromatic.musicplayer.core.SweepLook

// What:     `SweepLedger` is the record of tracks already measured or failed.
// Why:      the plan is made over it and a complete patient pass records it.
//
// In TS you'd write (pseudocode):
// ```ts
// import { SweepLedger } from "./core/SweepLedger";
// ```
import dev.monochromatic.musicplayer.core.SweepLedger

// What:     `SweepPlan` is what the ledger left to measure.
// Why:      the service measures exactly the songs of its todo.
//
// In TS you'd write (pseudocode):
// ```ts
// import { SweepPlan } from "./core/SweepLedger";
// ```
import dev.monochromatic.musicplayer.core.SweepPlan

// What:     log tag shared with the rest of the sweep code.
// Why:      on-device lines from preparation show beside the service's lines.
//
// In TS you'd write (pseudocode):
// ```ts
// const PREPARE_TAG = "PeakSweep";
// ```
/** Log tag shared with the rest of the sweep code. */
private const val PREPARE_TAG: String = "PeakSweep"

// What:     `PreparedSweep` holds everything the service needs before it measures a song.
// Why:      one value lets the service and its heap test use the same preparation.
//
// In TS you'd write (pseudocode):
// ```ts
// type PreparedSweep = { library, rows, listed, chosenKey, chosenMark, complete, inFile, ledgerRead,
//   stored, ledger, plan, tracks, places };
// ```
/** The list, ledger, plan and planned songs prepared for one pass of the foreground sweep. */
internal class PreparedSweep(
    // What:     `List<Track>` is the library to measure, a view over packed rows when the source has them.
    // Why:      the service reads addresses, signatures and names from this list.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // readonly library: readonly Track[];
    // ```
    /** The list the sweep measures, as the source gave it. */
    val library: List<Track>,
    // What:     `PackedTracks?` is the packed rows behind [library], or null for a list of plain records.
    // Why:      plan and marks read signatures position by position without making an address string.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // readonly rows: PackedTracks | undefined;
    // ```
    /** Columns behind [library], or null when it has none. */
    val rows: PackedTracks?,
    // What:     `List<String>` is every listed address read from a view, one made when read.
    // Why:      ledger planning and the marks name songs by place in this list.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // readonly listed: readonly string[];
    // ```
    /** Every listed address, in the library's order. */
    val listed: List<String>,
    // What:     `String?` is the chosen folder's tree URI text, or null without a chosen folder.
    // Why:      the folder's store and look record are keyed by it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // readonly chosenKey: string | undefined;
    // ```
    /** Text of the chosen folder's tree URI, or null without one. */
    val chosenKey: String?,
    // What:     `MediaStoreMark?` is the media index mark read before the listing.
    // Why:      a finished look stores the mark the listing began with.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // readonly chosenMark: MediaStoreMark | undefined;
    // ```
    /** Media index mark of the chosen folder read before the list, or null. */
    val chosenMark: MediaStoreMark?,
    // What:     `Boolean` says whether the list is a whole look.
    // Why:      only a whole list registers views and records the mark.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // readonly complete: boolean;
    // ```
    /** Whether the list is a whole look of the source. */
    val complete: Boolean,
    // What:     `Boolean` says whether the folder's own file holds levels.
    // Why:      that choice decides the plan and where measured levels go.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // readonly inFile: boolean;
    // ```
    /** Whether the chosen folder's file is the place for levels. */
    val inFile: Boolean,
    // What:     `SweepLedgerRead` is the loaded ledger or a locked cache.
    // Why:      the service keeps a locked ledger and records only a loaded one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // readonly ledgerRead: SweepLedgerRead;
    // ```
    /** Read of the stored sweep ledger. */
    val ledgerRead: SweepLedgerRead,
    // What:     `SweepLedger` is the stored ledger as it read, before the folder's file marks its done songs.
    // Why:      the service compares failure counts against it before writing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // readonly stored: SweepLedger;
    // ```
    /** Ledger as stored, before levels already in the folder's file are added. */
    val stored: SweepLedger,
    // What:     `SweepLedger` is the ledger the plan was made over.
    // Why:      the service records this sweep's new results into it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // readonly ledger: SweepLedger;
    // ```
    /** Ledger the plan was made against. */
    val ledger: SweepLedger,
    // What:     `SweepPlan` holds the todo places and counts of fresh and retried songs.
    // Why:      the service logs and measures exactly this todo.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // readonly plan: SweepPlan;
    // ```
    /** What the ledger left to measure. */
    val plan: SweepPlan,
    // What:     `List<Track>` is the planned songs in plan order, each made when read.
    // Why:      the workers measure these without walking the library.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // readonly tracks: readonly Track[];
    // ```
    /** Planned songs in plan order. */
    val tracks: List<Track>,
    // What:     `PlaceOfAddress` finds the place of a song's address in [listed].
    // Why:      each measured outcome is noted at that place.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // readonly places: PlaceOfAddress;
    // ```
    /** Finds the place of an address in [listed]. */
    val places: PlaceOfAddress,
)

/**
 * Prepares one pass of the foreground sweep, or answers null when nothing may be measured.
 *
 * The list is the app's held rows when it holds them; only when it holds none does [walkLibrary] read the folder, as
 * when the service was started alone. The chosen folder's mark is read before that list, and sizes and times come
 * from the packed rows the list carries.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * async function prepareSweep(options): Promise<PreparedSweep | undefined> { /* list, place, ledger, plan */ }
 * ```
 *
 * @param context any context of this app
 * @param holder object whose held rows the measuring asks by address
 * @param retryFailed whether earlier failures are planned again
 * @param chosenRoot chosen folder tree URI, or null for the device-wide library
 * @param heldList rows the app holds, or null when it holds none
 * @param awaitedHeld waits for the kept list read of the start when [heldList] has none yet
 * @param walkLibrary reads the library when the app holds no list
 * @param markOf reads the folder's media index mark
 * @param readLook reads the stored look of the last complete look
 * @param finishedRows reads the rows the app's own finished walk at a mark left
 * @param placeOfFolder asks where the folder's levels belong
 * @param settleFolder writes levels a leaving card left unwritten
 * @param readLedger reads the stored sweep ledger
 * @param registerViews registers the library views with the peak cache
 * @param measuredInFolder whether the folder's file already holds a whole level for an address, or null to ask the
 *   process's holder, by row when its columns hold the list
 * @return the prepared pass, or null when the folder left or the ledger is locked
 */
internal suspend fun prepareSweep(
    context: Context,
    holder: Any,
    retryFailed: Boolean,
    chosenRoot: Uri? = LibraryRoot.heldRoot(context),
    heldList: (Context) -> PackedTracks? = ::heldSweepList,
    awaitedHeld: suspend (Context, Uri) -> PackedTracks? = { appContext, root ->
        MusicFolderProcessOwner.heldRowsOf(appContext, root).await()
    },
    walkLibrary: suspend (Context) -> FolderWalkResult = { appContext -> LibrarySource.load(appContext) },
    markOf: suspend (Context, Uri) -> MediaStoreMark? = { appContext, root ->
        withContext(Dispatchers.IO) { FolderIndexSource.mediaStoreMarkOf(appContext, root) }
    },
    readLook: (Context) -> SweepLook? = ::readSweepLook,
    finishedRows: (String, MediaStoreMark) -> Any? = FolderWalkGate::finishedRows,
    placeOfFolder: suspend (Context, String) -> MusicFolderPlace = { appContext, folder ->
        MusicFolderMeasuring.answerFor(appContext, folder)
    },
    settleFolder: suspend (Context, String) -> Unit = { appContext, folder ->
        withContext(Dispatchers.IO) { MusicFolderMeasuring.settle(appContext, folder) }
    },
    readLedger: (Context) -> SweepLedgerRead = ::readSweepLedger,
    registerViews: suspend (Context, List<Track>) -> Unit = { appContext, tracks ->
        TruePeakGain.registerViews(appContext, tracks)
    },
    measuredInFolder: ((Context, String) -> Boolean)? = null,
): PreparedSweep? {
    // What:     `chosenRoot?.toString()` reads the folder's text, or null without a chosen folder.
    // Why:      the folder's answer, ledger and stored look all key by this text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const chosenKey = chosenRoot?.toString();
    // ```
    /** Text of the chosen folder, or null when the device-wide library is measured. */
    val chosenKey: String? = chosenRoot?.toString()
    // What:     `if (chosenRoot == null) null else markOf(...)` reads the mark before the list is listed.
    // Why:      a change while the list is read must show at the next foreground, not be recorded as looked.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const chosenMark = chosenRoot === undefined ? undefined : await markOf(context, chosenRoot);
    // ```
    /** Media index mark of the chosen folder read before its listing, or null. */
    val chosenMark: MediaStoreMark? = if (chosenRoot == null) {
        null
    } else {
        markOf(context, chosenRoot)
    }
    // What:     `val held = heldList(context)` reads the rows the app holds, or null when none.
    // Why:      the held list is a whole look only when a complete look confirmed it at the mark read now.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const held = heldList(context);
    // ```
    /** Rows the app holds, or null when it holds none. */
    val held: PackedTracks? = heldList(context)
    /** Stored look of the last complete look, read once for the answer below. */
    val lastLook: SweepLook? = readLook(context)
    // What:     `heldListIsWhole(held, chosenKey, chosenMark, lastLook)` confirms the held rows.
    // Why:      a held list from the last start must not record the mark of a folder that gained a song.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const whole = heldListIsWhole(held, chosenKey, chosenMark, lastLook);
    // ```
    /** Whether a whole look confirmed the held rows at the mark read now. */
    val wholeLookConfirmed: Boolean = heldListIsWhole(held, chosenKey, chosenMark, lastLook, finishedRows)
    // What:     `if (held === null && chosenRoot !== null) await awaitedHeld(context, chosenRoot)` joins the one read.
    // Why:      a service starting while the start reads the kept list waits for that same list instead of walking.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const waited = held === null && chosenRoot !== null ? await awaitedHeld(context, chosenRoot) : null;
    // ```
    /** Rows the start's kept list read gave, when the app had none yet. */
    val waited: PackedTracks? = if (held == null && chosenRoot != null) awaitedHeld(context, chosenRoot) else null
    /** The rows the pass measures, from memory or from the one list read. */
    val resolvedHeld: PackedTracks? = held ?: waited
    /** Whether a whole look confirmed [resolvedHeld] at the mark read now. */
    val resolvedWhole: Boolean = if (waited == null || waited === held) {
        wholeLookConfirmed
    } else {
        heldListIsWhole(waited, chosenKey, chosenMark, lastLook, finishedRows)
    }
    // What:     `theListToMeasure(resolvedHeld, resolvedWhole) { walkLibrary(context) }` picks the list or walks.
    // Why:      the service must not hold a second walk's list beside the list the app already has.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const list = await theListToMeasure(resolvedHeld, resolvedWhole, () => walkLibrary(context));
    // ```
    /** The list to measure and why it is or is not a whole look. */
    val list: SweepList = theListToMeasure(resolvedHeld, resolvedWhole) { walkLibrary(context) }
    // What:     `chosenKey?.let { ... }` asks the folder where its levels belong, or null without one.
    // Why:      a folder that left takes its songs with it before any level is planned.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const place = chosenKey === undefined ? undefined : await placeOfFolder(context, chosenKey);
    // ```
    /** Where the chosen folder's levels belong, or null without a chosen folder. */
    val place: MusicFolderPlace? = chosenKey?.let { folder -> placeOfFolder(context, folder) }
    if (place == MusicFolderPlace.GONE) {
        return null
    }
    // What:     `chosenKey?.let { settleFolder(context, folder) }` writes levels a leaving card left, if any.
    // Why:      they must be written before their songs are planned as unmeasured.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (chosenKey !== undefined) await settleFolder(context, chosenKey);
    // ```
    chosenKey?.let { folder ->
        settleFolder(context, folder)
    }
    // What:     `val inFile = place == MusicFolderPlace.FILE` says the folder's own file takes levels.
    // Why:      a file folder needs no cache key and plans only its earlier failures.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const inFile = place === MusicFolderPlace.FILE;
    // ```
    /** Whether the chosen folder's file is the place for levels. */
    val inFile: Boolean = place == MusicFolderPlace.FILE
    // What:     `val library = list.tracks` is the production track enumeration for this pass.
    // Why:      every later step reads this one list.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const library = list.tracks;
    // ```
    /** The list this pass measures. */
    val library: List<Track> = list.tracks
    // What:     `library.packedRows()` gives the columns behind the list, or null when it holds records.
    // Why:      sizes and times stand in those columns, so no map of them is made.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const rows = library.packedRows();
    // ```
    /** Packed rows behind [library], with the size and time of each song, or null. */
    val rows: PackedTracks? = library.packedRows()
    // Held while the sweep lasts, for the measuring that asks by address.
    HeldTrackFacts.hold(holder, rows)
    // What:     `sweepAddressesOf(library)` views the address column, making a string only when read.
    // Why:      an address list of a million would hold 92 MB beside the packed rows.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const listed = sweepAddressesOf(library);
    // ```
    /** Every listed address, in the library's order. */
    val listed: List<String> = sweepAddressesOf(library)
    if (list.complete) {
        registerViews(context, library)
    } else {
        Log.w(PREPARE_TAG, "the list is not a whole look; the cache views keep what they had")
    }
    // What:     `readLedger(context)` reads the stored sweep ledger, keeping a locked cache distinct.
    // Why:      a locked cache must not be overwritten with an empty ledger.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const ledgerRead = readLedger(context);
    // ```
    /** Read of the stored sweep ledger. */
    val ledgerRead: SweepLedgerRead = readLedger(context)
    // What:     `ledgerRead.ledgerOrNull() ?: ...` takes the loaded ledger or stops when the cache stayed locked.
    // Why:      a locked cache cannot be planned from or recorded into.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const stored = ledgerRead.ledgerOrNull()
    //   ?? (inFile ? SweepLedger.EMPTY : (log("...locked..."), undefined));
    // if (stored === undefined) return undefined;
    // ```
    /** Tracks the analysis ran for earlier, or failed on, as the cache holds them. */
    val stored: SweepLedger = ledgerRead.ledgerOrNull() ?: if (inFile) {
        // The folder's file needs no key, so a locked cache stops nothing there.
        SweepLedger.EMPTY
    } else {
        Log.i(PREPARE_TAG, "PeakSweepService keeps the stored ledger because the cache stayed locked")
        return null
    }
    // What:     `if (inFile) stored.record(...) else stored` adds levels the folder's file already holds.
    // Why:      a song with a whole level in the folder's file is not measured again.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const ledger = inFile ? stored.record({ done: signedSongs(listed, rows, measuredWhole), failures: [] }).ledger
    //   : stored;
    // ```
    /** Whether the row of [rows] at [at] needs no whole measurement, from the folder's columns when they hold it. */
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
    val ledger: SweepLedger = if (inFile) {
        stored.record(
            done = if (rows != null) {
                signedSongs(uris = listed, list = rows, wanted = measured, wantedAt = { at -> measuredAt(rows, at) })
            } else {
                signedSongs(uris = listed, list = rows, wanted = measured)
            },
            failures = emptyList(),
            noteSwept = false,
        ).ledger
    } else {
        stored
    }
    // What:     `(if (inFile) ledger.failuresOnly() else ledger).planOver(...)` plans the unmeasured songs.
    // Why:      a file folder measures its failures until the whole library gains new work.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const plan = (inFile ? ledger.failuresOnly() : ledger).planOver({
    //   uris: listed, list: rows, retryFailed, unreached: UnreachedTracks.has,
    //   measured: (uri) => measuredInFolder(context, uri),
    // });
    // ```
    /** What to analyze: new and changed files, and earlier failures when this start retries them. */
    val plan: SweepPlan = (if (inFile) ledger.failuresOnly() else ledger).planOver(
        uris = listed,
        list = rows,
        retryFailed = retryFailed,
        unreached = UnreachedTracks::has,
        measured = measured,
        measuredAt = rows?.let { list -> { at -> measuredAt(list, at) } },
    )
    // What:     `AtPlaces(library, ...)` reads the planned songs out of the list by their places.
    // Why:      a first measuring plans every song; a list, a map or a set of them is an object for each.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const tracks = AtPlaces(library, plan.todo.places);
    // ```
    /** The planned tracks in plan order. */
    val tracks: List<Track> = AtPlaces(library, (plan.todo as AtPlaces<String>).places)
    // What:     `PlaceOfAddress(listed, rows)` reads the place of an address without a map of all songs.
    // Why:      the marks are written by place into one array.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const places = new PlaceOfAddress(listed, rows);
    // ```
    /** Finds the place of a planned address. */
    val places: PlaceOfAddress = PlaceOfAddress(listed, rows)
    return PreparedSweep(
        library = library,
        rows = rows,
        listed = listed,
        chosenKey = chosenKey,
        chosenMark = chosenMark,
        complete = list.complete,
        inFile = inFile,
        ledgerRead = ledgerRead,
        stored = stored,
        ledger = ledger,
        plan = plan,
        tracks = tracks,
        places = places,
    )
}

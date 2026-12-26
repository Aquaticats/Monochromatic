// What:     `package dev.monochromatic.musicplayer` places these values beside the code that uses them.
// Why:      The choice between the two places runs beside the controller that loads it,
//           apart from the long service file.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer

// What:     The music folder's last track and position.
// Why:      It is one of the two places compared.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { FolderPlace } from "./core/LastPlace";
// ```
import dev.monochromatic.musicplayer.core.FolderPlace

// What:     The rule of when the folder is written.
// Why:      It must hear what was restored, so loading it writes nothing.
//
// In TS you'd write (pseudocode):
// ```ts
// import { LastPlaceKeeper } from "./core/LastPlaceKeeper";
// ```
import dev.monochromatic.musicplayer.core.LastPlaceKeeper

// What:     Which of the two places a start takes.
// Why:      The branches below are its three values.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { PlaceSource } from "./core/LastPlace";
// ```
import dev.monochromatic.musicplayer.core.PlaceSource

// What:     The record the controller restores from.
// Why:      The chosen place becomes one.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Session } from "./core/Session";
// ```
import dev.monochromatic.musicplayer.core.Session

// What:     The rule that the place written last counts.
// Why:      Both restore paths use the one rule.
//
// In TS you'd write (pseudocode):
// ```ts
// import { choosePlace } from "./core/LastPlace";
// ```
import dev.monochromatic.musicplayer.core.choosePlace

// What:     SHA-256 of a folder name.
// Why:      The app's save names its library by it.
//
// In TS you'd write (pseudocode):
// ```ts
// import { createHash } from "node:crypto";
// ```
import dev.monochromatic.musicplayer.core.readOnlyFolderFingerprint

// What:     A value that arrives later, like a Promise.
// Why:      The folder's answer is one.
//
// In TS you'd write (pseudocode):
// ```ts
// Promise<FolderPlace | null>
// ```
import kotlinx.coroutines.Deferred

// What:     The thread pools coroutines run on.
// Why:      The key store is asked off the main thread.
//
// In TS you'd write (pseudocode):
// ```ts
// // no equivalent: one thread
// ```
import kotlinx.coroutines.Dispatchers

// What:     Runs a block on another pool and waits for its result without blocking.
// Why:      The key store may take long.
//
// In TS you'd write (pseudocode):
// ```ts
// await inWorker(block);
// ```
import kotlinx.coroutines.withContext

// What:     Runs a block and gives null when it takes longer than the given time.
// Why:      A folder that hangs must not keep the app's own place from being used.
//
// In TS you'd write (pseudocode):
// ```ts
// await Promise.race([block, sleep(ms).then(() => null)]);
// ```
import kotlinx.coroutines.withTimeoutOrNull

// What:     `const val` is a compile-time constant; `2_000L` is the 64-bit number 2000.
// Why:      The design measured 28 to 128 ms for reading 1 MB through the folder grant at a cold start
//           (`doc/planning/music-player-cache-in-the-music-folder.md`, "How the file lives on Android"),
//           so this is many times a healthy answer, and a folder silent for this long counts as hanging.
//
// In TS you'd write (pseudocode):
// ```ts
// const FOLDER_ANSWER_GRACE_MILLIS = 2000;
// ```
/** How long a start waits for the folder before it takes the app's own place. */
internal const val FOLDER_ANSWER_GRACE_MILLIS: Long = 2_000L

// What:     A `class` with `val` constructor fields. `(ByteArray) -> SelectionOpen` is a function type, and
//           `suspend` marks one that may pause like an async function.
// Why:      The launch and the headset's play request ask the same question with their own values.
//
// In TS you'd write (pseudocode):
// ```ts
// type FolderPlaceQuestion = { folder, read, answer, openNow, awaitOpen, requestNumber };
// ```
/** What one start knows when it asks which place to take. */
internal class FolderPlaceQuestion(
    /** Tree address of the chosen folder. */
    val folder: String,
    /** The app's own storage as read when the start began, its track still sealed. */
    val read: StoredSessionRead,
    /** The folder's place, when it arrives. */
    val answer: Deferred<FolderPlace?>,
    /** Asks the key store now. */
    val openNow: (ByteArray) -> SelectionOpen,
    /** Waits for the key store to unlock. */
    val awaitOpen: suspend (ByteArray) -> SelectionOpen,
    /** The controller's request count when the start began; a later request is a newer choice. */
    val requestNumber: Int = 0,
)

// What:     `data class` is an immutable record; `Session?` is a session or null.
// Why:      The caller needs the session, and whether an unopened selection must stay stored.
//
// In TS you'd write (pseudocode):
// ```ts
// type RestoreOutcome = { session: Session | null; keepStoredSelection: boolean; folderPlace?: FolderPlace };
// ```
/** The place a start takes. */
data class RestoreOutcome(
    /** What to restore, or null for nothing. */
    val session: Session?,
    /** Whether the app's newer selection could not be opened and must stay stored. */
    val keepStoredSelection: Boolean,
    /** The folder's place when it is the one taken. */
    val folderPlace: FolderPlace? = null,
)

// What:     `suspend fun` may pause; `(String) -> String?` maps a path to an address or null.
// Why:      Picks the place written last and asks the key store only when the app's own place is that one.
//
// In TS you'd write (pseudocode):
// ```ts
// async function chooseRestore(question, uriOfPath, graceMillis): Promise<RestoreOutcome>
// ```
/** Returns the place a start with a chosen folder takes. */
internal suspend fun chooseRestore(
    question: FolderPlaceQuestion,
    uriOfPath: suspend (String) -> String?,
    graceMillis: Long = FOLDER_ANSWER_GRACE_MILLIS,
    noPlaceWaitMillis: Long = LimitedProviderCalls.limitMs,
): RestoreOutcome {
    /** The app's own storage as the start read it. */
    val read: StoredSessionRead = question.read
    // What:     `==` compares text, and `||`/`&&` work as in TS.
    // Why:      Another folder's save must not count here; a save from before libraries were stored still may.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const appCounts = (library === null || library === sha256(folder)) && hasTrack;
    // ```
    /** Mark of the library the app saved its place for, or null. */
    val library: String? = read.session.placeLibrary
    /** Whether the app's own place has a track and may count for this folder. */
    val appCounts: Boolean = (library == null || library == readOnlyFolderFingerprint(question.folder)) &&
        (read.sealedSelection != null || read.session.selected != null)
    // What:     `.await()` pauses until the deferred value is there; `withTimeoutOrNull` gives up with null.
    // Why:      With a place of its own the start takes that one after a short wait. Without one it waits longer, but
    //           not without end unless the caller says so: a press of Play must end, with its waiting notice gone.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const place = await withTimeout(answer, appCounts ? graceMillis : noPlaceWaitMillis);
    // ```
    /** The folder's place, or null when it has none or gave no answer in time. */
    val place: FolderPlace? = withTimeoutOrNull(if (appCounts) graceMillis else noPlaceWaitMillis) {
        question.answer.await()
    }
    /** Which place is taken. */
    val source: PlaceSource = choosePlace(place, appCounts, read.session.placeWrittenAtNanos)
    if (source == PlaceSource.NONE) {
        return RestoreOutcome(session = null, keepStoredSelection = false)
    }
    // What:     `&& place != null` also tells the compiler that `place` is not null inside the block.
    // Why:      The folder's track needs no key store.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (source === "FOLDER" && place) { ... }
    // ```
    if (source == PlaceSource.FOLDER && place != null) {
        // What:     `?:` takes the right side when the left is null, here twice in a row.
        // Why:      The listed library knows the address of a path; before a walk has listed it, the folder's
        //           own answer carries one where the provider's addresses follow paths.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const uri = uriOfPath(place.path) ?? place.trackUri; if (uri === null) return nothing;
        // ```
        /** Address of the folder's track. */
        val uri: String = uriOfPath(place.path) ?: place.trackUri
            ?: return RestoreOutcome(session = null, keepStoredSelection = false)
        return RestoreOutcome(
            session = read.session.copy(
                selected = uri,
                selectedDisplay = place.path.ifEmpty { null },
                selectedGain = null,
                positionSecs = place.positionSecs,
            ),
            keepStoredSelection = false,
            folderPlace = place,
        )
    }
    // A save with a readable track, written before selections were sealed, needs no key store.
    /** Sealed track of the app's own place. */
    val sealed: ByteArray = read.sealedSelection
        ?: return RestoreOutcome(session = read.session, keepStoredSelection = false)
    // What:     `withContext(Dispatchers.IO)` runs the call on a background pool; `is` tests a variant.
    // Why:      The app's place is the newer one, so only its sealed track may be taken: a locked one is waited
    //           for, and the folder's older track never stands in.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let open = openNow(sealed); if (open.kind === "locked") open = await awaitOpen(sealed);
    // ```
    /** What the key store answered. */
    var open: SelectionOpen = withContext(Dispatchers.IO) { question.openNow(sealed) }
    if (open is SelectionOpen.Locked) {
        open = question.awaitOpen(sealed)
    }
    if (open !is SelectionOpen.Opened) {
        return RestoreOutcome(session = null, keepStoredSelection = true)
    }
    return RestoreOutcome(
        session = SessionStore.withOpenedSelection(session = read.session, opened = open.plaintext),
        keepStoredSelection = false,
    )
}

/**
 * Whether the track of a sealed stored name did not come back to a listed library in which nothing was chosen
 * meanwhile, which is when the last-track line is true.
 *
 * @param stayedSealed whether the stored name did not open and no other record brought the track back
 * @param requestNumber request number the load started at, which any choice since has moved on
 */
internal fun PlayerController.lastTrackStayedSealed(stayedSealed: Boolean, requestNumber: Int): Boolean =
    stayedSealed && uiState.queueSize > 0 && this.requestNumber == requestNumber

// What:     A class holding the controller, the keeper and a function answering whether the walk ended.
// Why:      Host tests drive it with a real controller over a recording engine.
//
// In TS you'd write (pseudocode):
// ```ts
// class FolderPlaceRestore { async apply(question): Promise<RestoreOutcome> {} }
// ```
/** Loads the chosen place into the controller, paused, when the answer is there. */
internal class FolderPlaceRestore(
    private val controller: PlayerController,
    private val keeper: LastPlaceKeeper,
    private val walkEnded: () -> Boolean,
    private val graceMillis: Long = FOLDER_ANSWER_GRACE_MILLIS,
    private val tellStayedSealed: () -> Unit = {},
) {
    // What:     A suspending method; `find` gives the first matching row or null, and `?.` reads through null.
    // Why:      The caller set `keeper.awaiting` before the first save could remove the stored selection.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // async apply(question: FolderPlaceQuestion): Promise<RestoreOutcome>
    // ```
    /** Restores the chosen place unless the person has chosen something meanwhile. */
    suspend fun apply(question: FolderPlaceQuestion): RestoreOutcome {
        /** Chosen place. */
        val outcome: RestoreOutcome = chooseRestore(
            question = question,
            uriOfPath = { path ->
                /** Rows of the library, sorted by path, or null when it is held as plain lists. */
                val rows: PackedTracks? = (controller.listedRows() as? PackedBacked)?.packed
                if (rows != null) {
                    // A search in halves: no track is made for a row it passes over.
                    /** Row of the path, or -1. */
                    val at: Int = rows.positionOfPath(path)
                    if (at >= 0) rows.uriAt(at) else null
                } else {
                    // Read on the caller's thread, then searched off it.
                    /** Tracks of the library as the place is asked for. */
                    val tracks: List<Track> = controller.libraryTracks()
                    withContext(Dispatchers.Default) {
                        tracks.find { track -> track.displayPath == path }?.uri
                    }
                }
            },
            graceMillis = graceMillis,
            // Nobody waits on this restore: a slow folder's place still shows when it comes, and a choice made
            // meanwhile wins (see the request count in the rest of this function).
            noPlaceWaitMillis = Long.MAX_VALUE,
        )
        keeper.awaiting = false
        // A later save is stamped after the app's own stored time, also with a clock set back.
        keeper.seen(question.read.session.placeWrittenAtNanos)
        if (controller.lastTrackStayedSealed(outcome.keepStoredSelection, question.requestNumber)) {
            tellStayedSealed()
        }
        /** What to restore. */
        val session: Session = outcome.session ?: return outcome
        /** Address of the track to restore. */
        val uri: String = session.selected ?: return outcome
        /** Whether the person asked for something since the start began. */
        // A library opened anew clears the selection, so only the request count still tells of such a choice.
        val chosenMeanwhile: Boolean = controller.requestNumber != question.requestNumber
        if (chosenMeanwhile) {
            return outcome
        }
        if (outcome.folderPlace != null) {
            keeper.restored(uri, outcome.folderPlace.positionSecs, outcome.folderPlace.writtenAtNanos)
        }
        controller.restoreSavedSelectionAfterUnlock(session)
        // A walk that already ended will not list the track any more, so its wait ends here.
        if (walkEnded()) {
            controller.finishPendingSavedSelectionAfterWalk()
        }
        return outcome
    }
}

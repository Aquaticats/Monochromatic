// The app's answer to a Play request that reached the media session holding no current track: the saved session's track
// and position, restored paused, or a log line saying why nothing is resumed (D11, D86 keep resume always on).

// What:     `package dev.monochromatic.musicplayer` places this beside PlaybackService, which installs the answer on
//           its media session, and beside PlayerController, which loads the track.
// Why:      It reads the Android preference store through the service and drives the controller directly, so it lives
//           in the Android package rather than the pure `core` one.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer

// What:     `import android.os.Handler` posts the completed answer onto the main thread.
// Why:      the saved track is loaded into the controller on the main thread, never on the waiting worker.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Handler } from "android/os";
// ```
import android.os.Handler

// What:     `import android.os.Looper` names the main thread's message loop.
// Why:      the handler is created for the main looper.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Looper } from "android/os";
// ```
import android.os.Looper

// What:     `import android.util.Log` writes the one line that says what a Play request resumed.
// Why:      "Play resumes nothing" must be visible in logcat, or a reader cannot tell a missing session from a dead
//           session.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Log } from "android/util";
// ```
import android.util.Log

// What:     `import com.google.common.util.concurrent.ListenableFuture` is the promise type media3 waits on.
// Why:      a Play request waiting for the cache unlocks returns a future media3 resolves on the main thread.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { ListenableFuture } from "guava/concurrent";
// ```
import com.google.common.util.concurrent.ListenableFuture

// What:     `import com.google.common.util.concurrent.SettableFuture` is a future the waiting worker completes.
// Why:      the media session receives the answer only after the cache unlocks or settles.
//
// In TS you'd write (pseudocode):
// ```ts
// import { SettableFuture } from "guava/concurrent";
// ```
import com.google.common.util.concurrent.SettableFuture

// What:     `import dev.monochromatic.musicplayer.core.Resumption` imports the closed set of answers this class
//           returns.
// Why:      The media session's callback needs to tell "play this track" from the two "resume nothing" cases.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Resumption } from "./core/PlaybackResumption";
// ```
import dev.monochromatic.musicplayer.core.Resumption

// What:     `import dev.monochromatic.musicplayer.core.Session` imports the persisted-session value this class reads.
// Why:      The saved selected track and resume position are the whole input of the decision.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Session } from "./core/Session";
// ```
import dev.monochromatic.musicplayer.core.Session

// What:     `import dev.monochromatic.musicplayer.core.resumptionFor` imports the pure decision over a session and the
//           library's URIs.
// Why:      The rule lives in `core` where a host JVM test covers each case without Android.
//
// In TS you'd write (pseudocode):
// ```ts
// import { resumptionFor } from "./core/PlaybackResumption";
// ```
import dev.monochromatic.musicplayer.core.resumptionFor

// What:     `import java.util.concurrent.atomic.AtomicInteger` numbers each Play request without a lock.
// Why:      a newer request bumps the number and a waiting older one drops itself on the main thread.
//
// In TS you'd write (pseudocode):
// ```ts
// import { AtomicInteger } from "java/util/concurrent/atomic";
// ```
import java.util.concurrent.atomic.AtomicInteger

// What:     `import kotlinx.coroutines.CoroutineScope` bounds the waiting coroutine.
// Why:      the wait for the cache runs off the main thread on the IO pool.
//
// In TS you'd write (pseudocode):
// ```ts
// import { CoroutineScope } from "kotlinx/coroutines";
// ```
import kotlinx.coroutines.CoroutineScope

// What:     `import kotlinx.coroutines.Dispatchers` names the IO pool the wait runs on.
// Why:      the native wait blocks its thread and must not run on the main thread.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Dispatchers } from "kotlinx/coroutines";
// ```
import kotlinx.coroutines.Dispatchers

// What:     `import kotlinx.coroutines.SupervisorJob` gives the waiting scope independent children.
// Why:      one failed wait does not cancel another request's wait.
//
// In TS you'd write (pseudocode):
// ```ts
// import { SupervisorJob } from "kotlinx/coroutines";
// ```
import kotlinx.coroutines.SupervisorJob

// What:     `import kotlinx.coroutines.launch` starts the waiting coroutine without blocking the caller.
// Why:      the Play request's caller returns its future at once.
//
// In TS you'd write (pseudocode):
// ```ts
// import { launch } from "kotlinx/coroutines";
// ```
import kotlinx.coroutines.launch

// What:     `private const val TAG: String = "SavedSessionResume"` is a compile-time constant, the logcat tag of this
//           file's lines.
// Why:      `adb logcat -s SavedSessionResume` then shows exactly the resumption decisions.
//
// In TS you'd write (pseudocode):
// ```ts
// const TAG = "SavedSessionResume";
// ```
/** Log tag of the resumption lines. */
private const val TAG: String = "SavedSessionResume"

// What:     `interface SavedSessionResumption` declares the one thing the media session's callback needs from the app:
//           an answer to "what does this Play request resume?". An interface lets a test hand the callback a fixed
//           answer.
// Why:      The callback is media3's object and the answer needs the controller and the preference store; the interface
//           is the seam between them, so neither side reaches into the other.
//
// In TS you'd write (pseudocode):
// ```ts
// interface SavedSessionResumption {
//   answer(startPlayback: boolean): Resumption;
//   answerAsync(startPlayback: boolean): Promise<Resumption>;
// }
// ```
/** What a Play request that reached a session holding nothing resumes. */
interface SavedSessionResumption {
    // What:     `fun answer(startPlayback: Boolean): Resumption` declares the immediate method: `startPlayback` is true
    //           when the controller asked for playback and false when it only asked for the item's metadata.
    // Why:      media3 asks twice in different situations, and a metadata-only ask must not start audio.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // answer(startPlayback: boolean): Resumption;
    // ```
    /**
     * The saved track and position this Play request resumes, or why it resumes nothing; with [startPlayback] true the
     * track is loaded paused so the following play starts it from the saved second.
     */
    fun answer(startPlayback: Boolean): Resumption

    // What:     `fun answerAsync(startPlayback: Boolean): ListenableFuture<Resumption>` returns the answer once a
    //           locked cache has unlocked or settled, without blocking the main thread.
    // Why:      the media playback resumption callback is asynchronous and may receive a cached selection still locked.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // answerAsync(startPlayback: boolean): Promise<Resumption>;
    // ```
    /**
     * The saved track and position this Play request resumes, completed once a locked cache unlocks or settles; a
     * newer Play, tap or pause supersedes a waiting request.
     */
    fun answerAsync(startPlayback: Boolean): ListenableFuture<Resumption>
}

// What:     `class SavedSessionResume(private val controller: PlayerController, private val savedSession: () ->
//           Session)` implements the interface from the two things it needs: the brain that loads tracks, and a
//           function returning the session as last saved. `() -> Session` is a function type, Kotlin's "a value that is
//           called to give a `Session`" (the sibling `Session` would be a value read once at construction).
// Why:      The saved session changes as the person uses the app, so it is read at each request rather than captured;
//           and the class holds one dependency that decides everything, which a test supplies with a fixed session.
// Gotcha:   The class takes a `PlayerController` rather than an `AudioEngine`, because a resume must also select the
//           saved track in the queue when the library holds it.
//           The secondary constructor keeps the older `savedSession` shape for tests; production passes a source that
//           can report a locked cache and wait for its unlock.
//
// In TS you'd write (pseudocode):
// ```ts
// class SavedSessionResume implements SavedSessionResumption {
//   constructor(private readonly controller: PlayerController, private readonly source: SavedSessionSource) {}
// }
// ```
/**
 *           Answers a Play request from the saved session: the track and position it holds, restored paused when
 *           playback is asked for, or a log line saying there is nothing to resume.
 *
 * @param controller brain that loads the resumed track and holds the library the decision reads
 * @param source reads the saved session and opens its sealed selection
 * @param onMain posts a completed asynchronous answer onto the main thread
 * @param onNothingResumed called on the main thread when a request resumes no track
 */
class SavedSessionResume(
    private val controller: PlayerController,
    private val source: SavedSessionSource,
    private val onMain: (Runnable) -> Unit = { runnable -> Handler(Looper.getMainLooper()).post(runnable) },
    private val onNothingResumed: (() -> Unit)? = null,
    private val onFolderPlace: (trackUri: String, positionSecs: Double, writtenAtNanos: Long) -> Unit = { _, _, _ -> },
) : SavedSessionResumption {
    // What:     `constructor(controller, savedSession)` builds a source that returns the supplied session with no
    //           sealed selection.
    // Why:      existing callers and tests hand in a saved-session function and need no cache access.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // constructor(controller: PlayerController, savedSession: () => Session) {
    //   this(controller, new FixedSessionSource(savedSession));
    // }
    // ```
    /**
     * Answers from a saved-session function with no sealed selection to open.
     *
     * @param controller brain that loads the resumed track and holds the library the decision reads
     * @param savedSession returns the session as last saved
     */
    constructor(controller: PlayerController, savedSession: () -> Session) : this(
        controller = controller,
        source = FixedSessionSource(savedSession = savedSession),
    )

    // What:     `private val requestNumbers: AtomicInteger = AtomicInteger(0)` counts Play requests this object
    //           answered or is waiting to answer.
    // Why:      a newer Play request bumps the number and an older waiting answer drops itself.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const requestNumbers = new AtomicInteger(0);
    // ```
    /** Numbers of the Play requests this object received, newest highest. */
    private val requestNumbers: AtomicInteger = AtomicInteger(0)

    // What:     `private val waitScope: CoroutineScope = CoroutineScope(SupervisorJob() + Dispatchers.IO)` owns the
    //           waiting coroutines for locked selections.
    // Why:      each wait runs on the IO pool so the main thread never blocks on the cache.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const waitScope = new CoroutineScope(new SupervisorJob(), Dispatchers.IO);
    // ```
    /** Scope of the waits for a locked cache to unlock or settle. */
    private val waitScope: CoroutineScope = CoroutineScope(SupervisorJob() + Dispatchers.IO)

    // What:     `override fun answer(startPlayback: Boolean): Resumption` implements the immediate method.
    // Why:      Every Play request that finds its selection already open, absent, or plaintext is answered at once with
    //           its log line.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // answer(startPlayback: boolean): Resumption { ... }
    // ```
    /**
     * Answers with the saved track, restored paused when [startPlayback] is true, or with the reason nothing is
     * resumed; a locked sealed selection is reported without waiting.
     */
    override fun answer(startPlayback: Boolean): Resumption {
        // What:     `requestNumbers.incrementAndGet()` records this request as the newest one.
        // Why:      a newer request makes an older waiting answer stale.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // requestNumbers.incrementAndGet();
        // ```
        requestNumbers.incrementAndGet()
        // What:     `val read: StoredSessionRead = source.read()` reads the saved values and sealed bytes.
        // Why:      Reading once means the decision below cannot see two different saved sessions.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const read: StoredSessionRead = this.source.read();
        // ```
        /** The session as last saved: plain values and the sealed selection bytes. */
        val read: StoredSessionRead = source.read()
        // What:     `val sealed: ByteArray? = read.sealedSelection` reads the sealed bytes, or null when none exist.
        // Why:      a store with no sealed selection needs no cache answer and decides from the plain session.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const sealed: Uint8Array | null = read.sealedSelection;
        // ```
        /** Sealed selected-track bytes, or null when the store holds none. */
        val sealed: ByteArray? = read.sealedSelection
        if (sealed == null) {
            return deliver(session = read.session, startPlayback = startPlayback)
        }
        // What:     `val open: SelectionOpen = source.openNow(sealed)` asks the cache as it is now.
        // Why:      a synchronous answer cannot wait for a background unlock.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const open = this.source.openNow(sealed);
        // ```
        /** Three-way answer for the sealed selection at this moment. */
        val open: SelectionOpen = source.openNow(sealed)
        return when (open) {
            is SelectionOpen.Opened -> deliver(
                session = SessionStore.withOpenedSelection(session = read.session, opened = open.plaintext),
                startPlayback = startPlayback,
            )
            SelectionOpen.Locked -> {
                // What:     Log that the synchronous answer could not resume because the cache stayed locked.
                // Why:      a reader of logcat learns why this Play request resumed nothing.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // console.info(`[${TAG}] play request resumes nothing: the cache is still locked`);
                // ```
                Log.i(TAG, "play request does not wait here: the cache is still locked")
                finishEmpty()
                Resumption.NothingSaved
            }
            SelectionOpen.Unusable -> {
                // What:     Log that the unlocked cache has no secret opening the saved selection.
                // Why:      the request resumes nothing although a sealed selection was stored.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // console.info(`[${TAG}] play request resumes nothing: no unlocked cache opens the saved selection`);
                // ```
                Log.i(TAG, "play request resumes nothing: no unlocked cache opens the saved selection")
                finishEmpty()
                Resumption.NothingSaved
            }
        }
    }

    // What:     `override fun answerAsync(startPlayback: Boolean): ListenableFuture<Resumption>` implements the
    //           media session's callback answer, waiting off the main thread when the selection is locked.
    // Why:      a Play key after process death reaches a locked cache and must resume the saved track once it unlocks.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // answerAsync(startPlayback: boolean): ListenableFuture<Resumption> {
    //   const number = requestNumbers.incrementAndGet();
    //   const epoch = controller.requestNumber;
    //   const result = SettableFuture.create<Resumption>();
    //   const read = source.read();
    //   if (read.sealedSelection === null) { result.set(deliver(read.session, startPlayback)); return result; }
    //   waitScope.launch {
    //     const open = await openAwaiting(read.sealedSelection);
    //     onMain(() => result.set(applyOpen(read, open, startPlayback, number, epoch)));
    //   };
    //   return result;
    // }
    // ```
    /**
     * Answers with the saved track once a locked selection opens or settles; completes on the main thread, and a
     * newer Play, tap or pause supersedes the wait.
     */
    override fun answerAsync(startPlayback: Boolean): ListenableFuture<Resumption> {
        // What:     `val number: Int = requestNumbers.incrementAndGet()` numbers this Play request as the newest.
        // Why:      another Play request bumps the number and this one drops itself.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const number = requestNumbers.incrementAndGet();
        // ```
        /** Number of this Play request among all requests this object received. */
        val number: Int = requestNumbers.incrementAndGet()
        // What:     `val epoch: Int = controller.requestNumber` records the controller's newest request number now.
        // Why:      a tap or pause during the wait moves that number and supersedes this request.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const epoch = controller.requestNumber;
        // ```
        /** Controller request number at the start of this Play request. */
        val epoch: Int = controller.requestNumber
        // What:     `val result: SettableFuture<Resumption> = SettableFuture.create()` is the future media3 waits on.
        // Why:      the answer may complete later on the main thread after this call returns.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const result = SettableFuture.create<Resumption>();
        // ```
        /** Future completed with the resumption answer. */
        val result: SettableFuture<Resumption> = SettableFuture.create()
        // What:     `val read: StoredSessionRead = source.read()` reads the saved values and sealed bytes.
        // Why:      the read itself needs no cache unlock and is shared by both paths.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const read = source.read();
        // ```
        /** Read of the saved session values and sealed selection bytes. */
        val read: StoredSessionRead = try {
            source.read()
        } catch (expectedFailure: Exception) {
            // What:     Log a failed preference read and answer nothing.
            // Why:      a failed read must not hang media3's future.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // console.warn(`[${TAG}] could not read the saved session`, failure); return Promise.resolve(NothingSaved);
            // ```
            Log.w(TAG, "could not read the saved session", expectedFailure)
            result.set(Resumption.NothingSaved)
            return result
        }
        // What:     `val sealed: ByteArray? = read.sealedSelection` reads the sealed bytes, or null when none exist.
        // Why:      a plaintext or empty store answers at once without a worker.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const sealed = read.sealedSelection;
        // ```
        /** Sealed selected-track bytes, or null when the store holds none. */
        val sealed: ByteArray? = read.sealedSelection
        // What:     `waitScope.launch { }` starts a coroutine, like calling an async function without awaiting it.
        // Why:      With a chosen folder the place written last counts, and the folder's answer comes later.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (source.hasChosenFolder()) { void chooseThenApply(); return result; }
        // ```
        if (source.hasChosenFolder()) {
            waitScope.launch {
                /** Place to take, or nothing when choosing failed. */
                val outcome: RestoreOutcome = try {
                    source.chooseOfFolder(read)
                } catch (expectedFailure: Exception) {
                    Log.w(TAG, "could not choose the saved place", expectedFailure)
                    RestoreOutcome(session = null, keepStoredSelection = true)
                }
                onMain { result.set(applyChosen(outcome, startPlayback, number, epoch)) }
            }
            return result
        }
        if (sealed == null) {
            result.set(deliver(session = read.session, startPlayback = startPlayback))
            return result
        }
        // What:     Load the selection off the main thread, waiting for the cache when it reports locked.
        // Why:      the blocking native wait must never run on the main thread, and the answer is applied on main.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // waitScope.launch {
        //   let open = source.openNow(sealed);
        //   if (open.kind === "locked") {
        //     console.info(`[${TAG}] play request waits for the cached selection to unlock`);
        //     open = await source.openAwaitingUnlock(sealed);
        //   }
        //   onMain(() => result.set(applyOpen(read, open, startPlayback, number, epoch)));
        // };
        // ```
        waitScope.launch {
            // What:     `var open: SelectionOpen = source.openNow(sealed)` asks the cache off the main thread first.
            // Why:      an already unlocked cache answers without the waiting call.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // let open = source.openNow(sealed);
            // ```
            /** Opening answer before any wait for the unlock. */
            var open: SelectionOpen = try {
                source.openNow(sealed)
            } catch (expectedFailure: Exception) {
                Log.w(TAG, "could not open the saved selection", expectedFailure)
                SelectionOpen.Unusable
            }
            // What:     `if (open is SelectionOpen.Locked) { Log.i(...); open = source.openAwaitingUnlock(sealed) }`
            //           waits for the unlock only when the selection is locked.
            // Why:      the wait ends when the cache unlocks or the keystore gives its final answer or retry window
            //           ends.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (open.kind === "locked") {
            //   console.info(`[${TAG}] play request waits for the cached selection to unlock`);
            //   open = await source.openAwaitingUnlock(sealed);
            // }
            // ```
            if (open is SelectionOpen.Locked) {
                Log.i(TAG, "play request waits for the cached selection to unlock")
                open = try {
                    source.openAwaitingUnlock(sealed)
                } catch (expectedFailure: Exception) {
                    Log.w(TAG, "could not open the saved selection while waiting", expectedFailure)
                    SelectionOpen.Unusable
                }
            }
            // What:     `val finalOpen: SelectionOpen = open` saves the answer the main-thread closure carries.
            // Why:      Kotlin cannot capture a reassigned local in a lambda without this final value.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const finalOpen = open;
            // ```
            /** Opening answer the main-thread completion applies. */
            val finalOpen: SelectionOpen = open
            // What:     `onMain { result.set(applyOpen(...)) }` completes the future on the main thread.
            // Why:      the controller loads the saved track on the main thread and this call cannot.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // onMain(() => result.set(applyOpen(read, finalOpen, startPlayback, number, epoch)));
            // ```
            onMain {
                result.set(
                    applyOpen(
                        read = read,
                        open = finalOpen,
                        startPlayback = startPlayback,
                        number = number,
                        epoch = epoch,
                    ),
                )
            }
        }
        return result
    }

    // What:     `private fun applyOpen(read, open, startPlayback, number, epoch)` turns the completed wait into the
    //           answer, dropping a superseded request.
    // Why:      a newer Play, tap or pause while one waits must win over the older request.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function applyOpen(read, open, startPlayback, number, epoch): Resumption {
    //   if (number !== requestNumbers.get() || epoch !== controller.requestNumber) return NothingSaved;
    //   switch (open.kind) { ... }
    // }
    // ```
    /** Applies one opening answer on the main thread unless a newer request superseded this one. */
    private fun applyOpen(
        read: StoredSessionRead,
        open: SelectionOpen,
        startPlayback: Boolean,
        number: Int,
        epoch: Int,
    ): Resumption {
        if (superseded(number, epoch)) {
            return Resumption.NothingSaved
        }
        return applyNewest(read, open, startPlayback)
    }

    // What:     A private function answering `Boolean`.
    // Why:      Both kinds of wait drop an answer a newer request overtook.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function superseded(number: number, epoch: number): boolean
    // ```
    /** Whether a newer request came, removing the waiting notice when that one starts no playback. */
    private fun superseded(number: Int, epoch: Int): Boolean {
        // What:     `if (number != requestNumbers.get() || epoch != controller.requestNumber)` tests supersession,
        //           then removes the waiting notice when the newer request starts no playback.
        // Why:      another Play request stays foreground while it waits or plays; a pause or paused selection
        //           supersedes the waiting media-button Play and removes the `Resuming playback` notice.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (number !== requestNumbers.get()) { log("superseded"); return NothingSaved; }
        // if (epoch !== controller.requestNumber) {
        //   log("superseded");
        //   if (!controller.latestRequestStartsPlayback) finishEmpty();
        //   return NothingSaved;
        // }
        // ```
        if (number != requestNumbers.get()) {
            Log.i(TAG, "play request superseded while waiting for the cached selection")
            return true
        }
        if (epoch != controller.requestNumber) {
            Log.i(TAG, "play request superseded while waiting for the cached selection")
            // What:     `if (!controller.latestRequestStartsPlayback) finishEmpty()` removes the waiting notice
            //           when the newer request starts no playback.
            // Why:      a pause or paused selection leaves no playback to replace the notice, while a request
            //           about to play keeps the service in the foreground until media3 posts its notification.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (!controller.latestRequestStartsPlayback) finishEmpty();
            // ```
            if (!controller.latestRequestStartsPlayback) {
                Log.i(TAG, "newer request starts no playback; removing the waiting notice")
                finishEmpty()
            }
            return true
        }
        return false
    }

    // What:     A private function; `?.let` is not needed because an `if` reads plainer here.
    // Why:      The chosen folder's place is delivered like an opened selection, after the same supersede check.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function applyChosen(outcome, startPlayback, number, epoch): Resumption
    // ```
    /** Applies the chosen place on the main thread unless a newer request superseded this one. */
    private fun applyChosen(outcome: RestoreOutcome, startPlayback: Boolean, number: Int, epoch: Int): Resumption {
        if (superseded(number, epoch)) {
            return Resumption.NothingSaved
        }
        /** Session to resume, or null when no place is to be taken. */
        val session: Session? = outcome.session
        if (session == null) {
            finishEmpty()
            return Resumption.NothingSaved
        }
        /** Address of the chosen track. */
        val trackUri: String? = session.selected
        // The keeper hears of the folder's place before loading it, so the load writes nothing back.
        if (startPlayback && trackUri != null && outcome.folderPlace != null) {
            onFolderPlace(trackUri, outcome.folderPlace.positionSecs, outcome.folderPlace.writtenAtNanos)
        }
        return deliver(session = session, startPlayback = startPlayback)
    }

    /** Delivers what opening the sealed selection answered. */
    private fun applyNewest(read: StoredSessionRead, open: SelectionOpen, startPlayback: Boolean): Resumption {
        return when (open) {
            is SelectionOpen.Opened -> deliver(
                session = SessionStore.withOpenedSelection(session = read.session, opened = open.plaintext),
                startPlayback = startPlayback,
            )
            SelectionOpen.Locked -> {
                // What:     Log that the cache stayed locked for the whole wait and resume nothing.
                // Why:      the request ends as before, with a line that names the reason.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // console.info(`[${TAG}] play request resumes nothing: the cache stayed locked`);
                // ```
                Log.i(TAG, "play request resumes nothing: the cache stayed locked")
                finishEmpty()
                Resumption.NothingSaved
            }
            SelectionOpen.Unusable -> {
                // What:     Log that no unlocked cache opens the saved selection and resume nothing.
                // Why:      a stored selection that no secret opens is different from a cache that stayed locked.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // console.info(`[${TAG}] play request resumes nothing: no unlocked cache opens the saved selection`);
                // ```
                Log.i(TAG, "play request resumes nothing: no unlocked cache opens the saved selection")
                finishEmpty()
                Resumption.NothingSaved
            }
        }
    }

    // What:     `private fun finishEmpty()` calls the optional callback for a request that resumed no track.
    // Why:      the service removes its waiting foreground notice when no playback will replace it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function finishEmpty() { onNothingResumed?.(); }
    // ```
    /** Tells the optional callback that this request resumed no track. */
    private fun finishEmpty() {
        onNothingResumed?.invoke()
    }

    // What:     `private fun deliver(session, startPlayback)` logs each case, loads the resumed track when asked, and
    //           returns the resumption answer.
    // Why:      one decision keeps the log line and the load describing the same case.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function deliver(session: Session, startPlayback: boolean): Resumption { /* resumptionFor, log, resumeTrack */ }
    // ```
    /** Applies the pure resumption rule to [session], logs each case, and restores the track when asked. */
    private fun deliver(
        session: Session,
        startPlayback: Boolean,
    ): Resumption {
        // What:     `val libraryUris: List<String>? = if (controller.uiState.loading) null else
        //           controller.urisSnapshot()` reads the library's URIs, or null while a scan is still running.
        //           `uiState.loading` is the brain's flag for a load in flight, and `urisSnapshot()` copies the URI
        //           list.
        // Why:      A scan in flight may simply not have reached the saved track yet, so "the library does not hold it"
        //           would be wrong then; null tells the pure rule that the answer is unknown.
        // Gotcha:   The ternary is spelled `if (cond) a else b` in Kotlin, an EXPRESSION that yields a value, so it can
        //           initialise a `val`; TS's `cond ? a : b` means the same thing.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const libraryUris: readonly string[] | null = this.controller.uiState.loading
        //   ? null
        //   : this.controller.urisSnapshot();
        // ```
        /** The library's URIs, or null while a scan has not delivered one. */
        val libraryUris: List<String>? = if (controller.uiState.loading) null else controller.urisSnapshot()
        // What:     `val resumption: Resumption = resumptionFor(session = session, libraryUris = libraryUris)` runs the
        //           pure rule with both inputs passed by name.
        // Why:      One decision, so the log line and the load below always describe the same case.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const resumption: Resumption = resumptionFor(session, libraryUris);
        // ```
        /** What this request resumes, or why it resumes nothing. */
        val resumption: Resumption = resumptionFor(session = session, libraryUris = libraryUris)
        // What:     `when (resumption) { is Resumption.Resume -> ...; Resumption.NothingSaved -> ...; is
        //           Resumption.SavedTrackGone -> ... }` is Kotlin's `switch` as an EXPRESSION over a sealed type: `is`
        //           tests a variant and smart-casts it, and a `data object` variant is matched by its name alone. The
        //           compiler proves the three arms cover the interface, so no `else` is needed.
        // Why:      Each case has its own log line, and only the first restores anything.
        // Gotcha:   In a `when` over a nullable or non-sealed subject Kotlin would demand an `else`; here the sealed
        //           interface is what makes the three arms exhaustive.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // switch (resumption.kind) {
        //   case "resume": /* log, then restore when startPlayback */ break;
        //   case "nothingSaved": /* log */ break;
        //   case "savedTrackGone": /* log */ break;
        // }
        // ```
        when (resumption) {
            is Resumption.Resume -> {
                // What:     `Log.i(TAG, "play request resumes uri=... position=... playback=...")` records the URI, the
                //           saved second and whether playback was asked for, with `${...}` string interpolation.
                // Why:      A reader of logcat learns exactly which track a Play key resumed, which is what the defect
                //           report lacked.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // console.info(`[${TAG}] play request resumes uri=${resumption.uri} ...`);
                // ```
                Log.i(
                    TAG,
                    "play request resumes uri=${resumption.uri} position=${resumption.positionSecs} " +
                        "playback=$startPlayback",
                )
                // What:     `if (startPlayback) { controller.resumeTrack(uri = ..., positionSecs = ..., displayPath =
                //           session.selectedDisplay) }` loads the saved track only when the controller asked for
                //           playback, with the URI, second and saved name passed by name.
                // Why:      A metadata-only ask describes the item; starting audio then would be the opposite of what
                //           was requested. The name is what the media session shows while the library scan has not
                //           listed the track yet.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // if (startPlayback) {
                //   this.controller.resumeTrack(resumption.uri, resumption.positionSecs, session.selectedDisplay);
                // }
                // ```
                if (startPlayback) {
                    controller.resumeTrack(
                        uri = resumption.uri,
                        positionSecs = resumption.positionSecs,
                        displayPath = session.selectedDisplay,
                        savedGain = session.selectedGain,
                    )
                }
            }
            // What:     `Resumption.NothingSaved -> Log.i(...)` is the arm for a store that names no selected track:
            //           the arrow `->` separates the pattern from the code that runs for it.
            // Why:      The request resumes nothing, and saying so in the log is how a reader tells this apart from a
            //           disk read that failed.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // case "nothingSaved": console.info(`[${TAG}] play request resumes nothing: no session is saved`); break;
            // ```
            Resumption.NothingSaved -> {
                Log.i(TAG, "play request resumes nothing: no session is saved")
                finishEmpty()
            }
            // What:     `is Resumption.SavedTrackGone -> Log.i(...)` is the arm for a saved track the finished scan
            //           does not list, and it interpolates that track's URI.
            // Why:      Nothing is loaded for a file the device no longer has, and the log names which file went away.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            //           case "savedTrackGone": console.info(`[${TAG}] play request resumes nothing:
            //           uri=${resumption.uri}`); break;
            // ```
            is Resumption.SavedTrackGone -> {
                Log.i(
                    TAG,
                    "play request resumes nothing: the saved track is gone uri=${resumption.uri}",
                )
                finishEmpty()
            }
        }
        // What:     `return resumption` hands the same value back as the method's tail, so the caller can build the
        //           media session's item list from it.
        // Why:      The media session needs the URI and position to describe what it will play, and the value is
        //           already computed here.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return resumption;
        // ```
        return resumption
    }
}

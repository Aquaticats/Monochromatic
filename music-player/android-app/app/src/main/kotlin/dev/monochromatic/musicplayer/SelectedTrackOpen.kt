// Opens the saved selected track's sealed bytes with the three-way answer "opened", "locked for now" or "unusable".
// The cache service is never created and nothing is waited for on the main thread.

// What:     `package dev.monochromatic.musicplayer` places this file beside `TruePeakGain`, whose handle and native
//           bridge it uses.
// Why:      the native service handle and the JNI declaration live in this package.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer

// What:     `import android.content.Context` supplies the application context the cache service needs.
// Why:      the waiting open may have to create the service on a worker thread.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Context } from "android/content";
// ```
import android.content.Context

// What:     `import android.util.Log` writes the one warning when no service could be created for a waiting open.
// Why:      a missing cache service must leave a trace a reader of logcat can find.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Log } from "android/util";
// ```
import android.util.Log

// What:     `import kotlinx.coroutines.Dispatchers` names the IO pool the waiting open runs on.
// Why:      the native wait blocks its thread, so it must never run on the main thread.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Dispatchers } from "kotlinx/coroutines";
// ```
import kotlinx.coroutines.Dispatchers

// What:     `import kotlinx.coroutines.withContext` moves a suspend call onto that IO pool.
// Why:      the caller suspends without blocking its own thread while the open waits.
//
// In TS you'd write (pseudocode):
// ```ts
// import { withContext } from "kotlinx/coroutines";
// ```
import kotlinx.coroutines.withContext

// What:     `private const val TAG` is the compile-time logcat tag of this file.
// Why:      `adb logcat -s SelectedTrackOpen` shows why a waiting open could not start the service.
//
// In TS you'd write (pseudocode):
// ```ts
// const TAG = "SelectedTrackOpen";
// ```
/** Log tag of the waiting open warnings. */
private const val TAG: String = "SelectedTrackOpen"

// What:     `private const val SELECTED_UNUSABLE` is the wire tag for an unlocked cache that opens no sealed bytes.
// Why:      the native call returns one tagged byte array and the first byte names the answer.
//
// In TS you'd write (pseudocode):
// ```ts
// const SELECTED_UNUSABLE = 0;
// ```
/** Wire tag of the answer that no unlocked cache opens the sealed bytes. */
private const val SELECTED_UNUSABLE: Byte = 0

// What:     `private const val SELECTED_LOCKED` is the wire tag for a cache still locked for now.
// Why:      the caller tells this apart from `SELECTED_UNUSABLE` and waits for the unlock.
//
// In TS you'd write (pseudocode):
// ```ts
// const SELECTED_LOCKED = 1;
// ```
/** Wire tag of the answer that the cache is locked for now. */
private const val SELECTED_LOCKED: Byte = 1

// What:     `private const val SELECTED_OPENED` is the wire tag followed by the opened plaintext bytes.
// Why:      an opened selection carries its payload after the one tag byte.
//
// In TS you'd write (pseudocode):
// ```ts
// const SELECTED_OPENED = 2;
// ```
/** Wire tag of the answer that the plaintext bytes follow. */
private const val SELECTED_OPENED: Byte = 2

/**
 * What opening the saved selected track's sealed bytes answered: the plaintext, a cache still locked for now, or an
 * unlocked cache with no secret that opens those bytes.
 */
sealed interface SelectionOpen {
    /**
     * The cache opened the sealed bytes with one of its generation secrets.
     *
     * @param plaintext UTF-8 bytes the sealed selection carried
     */
    data class Opened(val plaintext: ByteArray) : SelectionOpen

    /** The cache is not unlocked yet, so whether the bytes open is not known. */
    data object Locked : SelectionOpen

    /** The cache is unlocked and no generation secret it holds opens those bytes. */
    data object Unusable : SelectionOpen
}

// What:     `object SelectionOpenCalls` holds the two functions host tests swap for the native open.
// Why:      a host JVM test has no Android keystore and no running cache actor, so it answers the locked, unlocked and
//           unusable states through this seam.
//
// In TS you'd write (pseudocode):
// ```ts
// const SelectionOpenCalls = {
//   now: (context, sealed) => openSelectionNowThroughNative(context, sealed),
//   awaitingUnlockBlocking: (context, sealed) => openSelectionAwaitingUnlockThroughNative(context, sealed),
// };
// ```
/** Holds the two opening functions host tests may replace with scripted answers. */
internal object SelectionOpenCalls {
    /** Opens sealed bytes at once without waiting for unlock; production calls the native cache service. */
    @Volatile
    internal var now: (Context, ByteArray) -> SelectionOpen = { _, sealed -> openSelectionNowThroughNative(sealed) }

    /** Opens sealed bytes on a worker thread, waiting for unlock; production calls the native cache service. */
    @Volatile
    internal var awaitingUnlockBlocking: (Context, ByteArray) -> SelectionOpen =
        ::openSelectionAwaitingUnlockThroughNative
}

/**
 * Opens [sealed] now without waiting for the cache to unlock, creating no cache service.
 *
 * @param context any context of this app
 * @param sealed sealed selected-track bytes read from the session store
 */
internal fun openSelectionNow(
    context: Context,
    sealed: ByteArray,
): SelectionOpen = SelectionOpenCalls.now(context, sealed)

/**
 * Blocks the calling worker thread until the cache unlocks or its keystore settles, then opens [sealed]; never call
 * this on the main thread.
 *
 * @param context any context of this app
 * @param sealed sealed selected-track bytes read from the session store
 */
internal fun openSelectionAwaitingUnlockBlocking(
    context: Context,
    sealed: ByteArray,
): SelectionOpen = SelectionOpenCalls.awaitingUnlockBlocking(context, sealed)

/**
 * Waits off the main thread for the cache to unlock or settle, then opens [sealed].
 *
 * @param context any context of this app
 * @param sealed sealed selected-track bytes read from the session store
 */
internal suspend fun openSelectionAwaitingUnlock(
    context: Context,
    sealed: ByteArray,
): SelectionOpen = withContext(Dispatchers.IO) {
    openSelectionAwaitingUnlockBlocking(context = context, sealed = sealed)
}

// What:     `private fun openSelectionNowThroughNative(context, sealed)` asks an existing cache service for the
//           three-way state without creating or waiting for it.
// Why:      a read on the main thread must neither create the service nor wait for the cache actor.
//
// In TS you'd write (pseudocode):
// ```ts
// function openSelectionNowThroughNative(context, sealed) {
//   const h = TruePeakGain.currentHandle();
//   if (h === 0n) return { kind: "locked" };
//   return decodeSelectedOpen(NativeBridge.nativeOpenSelectedState(h, sealed, false));
// }
// ```
/** Opens [sealed] through the existing native service handle, reporting a not-yet-created service as locked. */
private fun openSelectionNowThroughNative(
    sealed: ByteArray,
): SelectionOpen {
    // What:     `val h: Long = TruePeakGain.currentHandle()` reads the existing handle without creating the service.
    // Why:      the phone may still be creating it on the process-start worker, and the selection is then locked.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const h = TruePeakGain.currentHandle();
    // ```
    /** Shared native service handle as it existed at this call, or zero when not created yet. */
    val h: Long = TruePeakGain.currentHandle()
    // What:     `if (h == 0L) return SelectionOpen.Locked` reports a cache that is not there yet as locked for now.
    // Why:      the caller waits for the service to start and unlock instead of forgetting the saved selection.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (h === 0n) return { kind: "locked" };
    // ```
    if (h == 0L) {
        return SelectionOpen.Locked
    }
    // What:     `val tagged: ByteArray? = NativeBridge.nativeOpenSelectedState(h, sealed, false)` asks the actor now.
    // Why:      the call returns the tagged three-way answer without waiting for an unlock.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const tagged = NativeBridge.nativeOpenSelectedState(h, sealed, false);
    // ```
    /** Tagged three-way answer bytes from the native open call, or null when the call returned nothing. */
    val tagged: ByteArray? = NativeBridge.nativeOpenSelectedState(
        handle = h,
        sealed = sealed,
        waitForUnlock = false,
    )
    // What:     Decode the tagged answer, mapping a missing reply to the unusable answer.
    // Why:      a failed JNI reply opens nothing and must not be logged as a saved track.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return decodeSelectedOpen(tagged, sealed);
    // ```
    return decodeSelectedOpen(tagged = tagged, sealed = sealed)
}

// What:     `private fun openSelectionAwaitingUnlockThroughNative(context, sealed)` creates the service when needed
//           and blocks this worker thread until the cache unlocks or the keystore settles.
// Why:      the Play request and the gain lookup find their answer as soon as the cache unlocks.
//
// In TS you'd write (pseudocode):
// ```ts
// function openSelectionAwaitingUnlockThroughNative(context, sealed) {
//   const h = TruePeakGain.handle(context);
//   if (h === 0n) { log.warn("cache service could not be created"); return { kind: "unusable" }; }
//   return decodeSelectedOpen(NativeBridge.nativeOpenSelectedState(h, sealed, true));
// }
// ```
/** Waits on this worker thread for the cache to unlock, opening [sealed] with the service it ensures exists. */
private fun openSelectionAwaitingUnlockThroughNative(
    context: Context,
    sealed: ByteArray,
): SelectionOpen {
    // What:     `val h: Long = TruePeakGain.handle(context)` creates the shared service when this is its first use.
    // Why:      the waiting call needs the actor that carries the keystore retry schedule.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const h = TruePeakGain.handle(context);
    // ```
    /** Shared native service handle this waiting open uses, or zero when creation failed. */
    val h: Long = TruePeakGain.handle(context)
    // What:     `if (h == 0L) { Log.w(...); return SelectionOpen.Unusable }` handles a service that cannot exist.
    // Why:      the caller must end instead of waiting for an answer no service will send.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (h === 0n) {
    //   console.warn("cache service could not be created while waiting for the saved selection");
    //   return { kind: "unusable" };
    // }
    // ```
    if (h == 0L) {
        Log.w(TAG, "cache service could not be created while waiting for the saved selection")
        return SelectionOpen.Unusable
    }
    // What:     `NativeBridge.nativeOpenSelectedState(h, sealed, true)` blocks this worker until the actor answers.
    // Why:      the actor replies when the cache unlocks or the shared keystore retry window ends locked.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const tagged = NativeBridge.nativeOpenSelectedState(h, sealed, true);
    // ```
    /** Tagged three-way answer bytes from the native waiting open, or null when the call returned nothing. */
    val tagged: ByteArray? = NativeBridge.nativeOpenSelectedState(
        handle = h,
        sealed = sealed,
        waitForUnlock = true,
    )
    // What:     Decode the tagged answer, mapping a missing reply to the unusable answer.
    // Why:      the reply carries the opened plaintext or the reason nothing opened.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return decodeSelectedOpen(tagged, sealed);
    // ```
    return decodeSelectedOpen(tagged = tagged, sealed = sealed)
}

// What:     `private fun decodeSelectedOpen(tagged, sealed)` turns the tagged byte array back into one `SelectionOpen`
//           and remembers the opened payload of [sealed].
// Why:      one decoder keeps the wire tags and the Kotlin answers from drifting apart, and an opened selection can
//           be saved again without sealing it through the actor.
//
// In TS you'd write (pseudocode):
// ```ts
// function decodeSelectedOpen(tagged: Uint8Array | null, sealed: Uint8Array): SelectionOpen {
//   if (tagged === null || tagged.length === 0) return { kind: "unusable" };
//   if (tagged[0] === SELECTED_OPENED) return { kind: "opened", plaintext: tagged.slice(1) };
//   if (tagged[0] === SELECTED_LOCKED) return { kind: "locked" };
//   return { kind: "unusable" };
// }
// ```
/** Decodes the native tagged reply into one opening answer, warning when a reply is missing or unrecognized. */
private fun decodeSelectedOpen(
    tagged: ByteArray?,
    sealed: ByteArray,
): SelectionOpen {
    // What:     `val bytes: ByteArray = tagged ?: ByteArray(0)` treats a missing reply as an empty one.
    // Why:      the checks below then map both to the unusable answer with the same warning.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const bytes = tagged ?? new Uint8Array(0);
    // ```
    /** Tagged answer bytes, or an empty array when the native call returned nothing. */
    val bytes: ByteArray = tagged ?: ByteArray(0)
    // What:     `if (bytes.isEmpty()) { Log.w(...); return SelectionOpen.Unusable }` answers a missing reply.
    // Why:      a JNI failure opens nothing, and the warning names the service rather than a track.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (bytes.length === 0) {
    //   console.warn("cache service returned no selected-track answer");
    //   return { kind: "unusable" };
    // }
    // ```
    if (bytes.isEmpty()) {
        Log.w(TAG, "cache service returned no selected-track answer")
        return SelectionOpen.Unusable
    }
    // What:     `return when (bytes[0]) { ... }` branches on the wire tag byte.
    // Why:      opened carries the plaintext after the tag while locked and unusable carry nothing more.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // switch (bytes[0]) {
    //   case SELECTED_OPENED: return { kind: "opened", plaintext: bytes.slice(1) };
    //   case SELECTED_LOCKED: return { kind: "locked" };
    //   default: return { kind: "unusable" };
    // }
    // ```
    return when (bytes[0]) {
        SELECTED_OPENED -> {
            // What:     `bytes.copyOfRange(1, bytes.size)` copies the plaintext after the one tag byte.
            // Why:      the caller needs only the plaintext bytes, not the wire tag.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return { kind: "opened", plaintext: bytes.slice(1) };
            // ```
            /** Plaintext bytes carried after the tag byte. */
            val plaintext: ByteArray = bytes.copyOfRange(1, bytes.size)
            SessionStore.rememberSealedSelection(sealed = sealed, plaintext = plaintext)
            SelectionOpen.Opened(plaintext = plaintext)
        }
        SELECTED_LOCKED -> SelectionOpen.Locked
        SELECTED_UNUSABLE -> SelectionOpen.Unusable
        else -> {
            // What:     Warn about a tag byte no native reply uses.
            // Why:      an unexpected answer opens nothing and leaves a trace for a reader of logcat.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // console.warn(`unknown selected-track answer tag ${bytes[0]}`); return { kind: "unusable" };
            // ```
            Log.w(TAG, "unknown selected-track answer tag=${bytes[0]}")
            SelectionOpen.Unusable
        }
    }
}

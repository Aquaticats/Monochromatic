// Reads the saved session and opens its sealed selected-track bytes, so the resumption answer can wait off the main
// thread for a locked cache or report that nothing was ever saved.

// What:     `package dev.monochromatic.musicplayer` places this interface beside `SavedSessionResume`, which asks it.
// Why:      production reads the Android preference store and the cache, while host tests supply a scripted source.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer

// What:     `import android.content.Context` supplies the context the preference store and cache calls need.
// Why:      production's source reads `SessionStore` and `TruePeakGain` through it.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Context } from "android/content";
// ```
import android.content.Context

// What:     `import dev.monochromatic.musicplayer.core.Session` brings the pure saved-session value.
// Why:      the read source returns a plain session and tests answer with one.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Session } from "./core/Session";
// ```
import dev.monochromatic.musicplayer.core.Session

/**
 * Reads the saved session and opens its sealed selected-track bytes with the three-way locked-aware answer.
 */
interface SavedSessionSource {
    /** Reads the plain session values and the sealed selection bytes from the store. */
    fun read(): StoredSessionRead

    /** Opens sealed bytes at once without waiting for the cache to unlock. */
    fun openNow(sealed: ByteArray): SelectionOpen

    /** Waits off the main thread for the cache to unlock or settle, then opens the sealed bytes. */
    suspend fun openAwaitingUnlock(sealed: ByteArray): SelectionOpen
}

/**
 * Production source over the app's preference store and the one process-wide cache service.
 *
 * @param context any context of this app
 */
class ContextSavedSessionSource(private val context: Context) : SavedSessionSource {
    /** Reads the saved session values and its sealed selection bytes. */
    override fun read(): StoredSessionRead = SessionStore.read(context)

    /** Opens sealed selection bytes through the cache service as it is now, without waiting. */
    override fun openNow(sealed: ByteArray): SelectionOpen = openSelectionNow(context = context, sealed = sealed)

    /** Waits off the main thread for the cache to unlock or settle, then opens the sealed selection bytes. */
    override suspend fun openAwaitingUnlock(sealed: ByteArray): SelectionOpen =
        openSelectionAwaitingUnlock(context = context, sealed = sealed)
}

/**
 * Source for a saved-session function handed straight in, with no sealed selection to open.
 *
 * @param savedSession returns the session as last saved
 */
internal class FixedSessionSource(private val savedSession: () -> Session) : SavedSessionSource {
    /** Reads the session the supplied function returns, with no sealed selection. */
    override fun read(): StoredSessionRead = StoredSessionRead(session = savedSession(), sealedSelection = null)

    /** Opens nothing because this source carries no sealed selection. */
    override fun openNow(sealed: ByteArray): SelectionOpen = SelectionOpen.Unusable

    /** Opens nothing because this source carries no sealed selection. */
    override suspend fun openAwaitingUnlock(sealed: ByteArray): SelectionOpen = SelectionOpen.Unusable
}

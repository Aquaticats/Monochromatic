// Resolves the saved session at the end of a library load without waiting for the keystore, then waits for a locked
// selection and restores it paused unless a newer choice or playback exists.

// What:     `package dev.monochromatic.musicplayer` places this session beside `PlaybackService`, which drives it.
// Why:      it holds the store read, the immediate cache open and the waiting unlock open for one library load.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer

/**
 * What a deferred saved-selection wait answered: the three-way opening answer and whether it restored a track.
 *
 * @param open three-way opening answer the cache gave
 * @param restored whether the saved track was restored paused into the controller
 */
internal class DeferredSelectionRestore(
    /** Three-way answer for the saved selection bytes. */
    val open: SelectionOpen,
    /** Whether the saved track was restored paused after the cache opened it. */
    val restored: Boolean,
)

/**
 * Runs the saved-selection part of one library load without blocking the load on the keystore.
 *
 * @param controller controller that receives the deferred paused restore
 * @param read plain saved session values and sealed selection bytes read from the store
 * @param openNow opens sealed bytes now without waiting for unlock
 * @param awaitOpen waits off the main thread for unlock or a settled lock and opens the sealed bytes
 */
internal class LibraryLoadSession(
    /** Controller that receives the paused track when the saved selection opens later. */
    private val controller: PlayerController,
    /** Plain saved session values and sealed selection bytes read before the load. */
    private val read: StoredSessionRead,
    /** Immediate non-waiting open used to decide what the load finishes with. */
    private val openNow: (ByteArray) -> SelectionOpen,
    /** Waiting open used only after the load finishes with a still locked selection. */
    private val awaitOpen: suspend (ByteArray) -> SelectionOpen,
) {
    /**
     * Resolves the session to finish the load with, never waiting for the keystore; a locked selection returns no
     * selection and [SessionForLoad.selectionLocked] true.
     */
    fun resolveNow(): SessionForLoad {
        // What:     `return sessionForLoadNow(read, openNow)` asks the cache at once and never awaits unlock.
        // Why:      the library load must finish while an unreachable keystore retries or a keystore call never
        //           returns, so sessionRestored and the analysis are not held up.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return sessionForLoadNow(read, openNow);
        // ```
        return sessionForLoadNow(read = read, openNow = openNow)
    }

    /**
     * Waits for a locked saved selection to open or settle, then restores the saved track paused unless a person or
     * the session chose or played a track meanwhile.
     */
    suspend fun restoreWhenUnlocked(): DeferredSelectionRestore {
        // What:     `val sealed: ByteArray = read.sealedSelection ?: return ...` returns when the store holds no
        //           sealed selection to wait for.
        // Why:      a plain legacy selection or an empty store has nothing deferred to open.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (read.sealedSelection === null) return { open: { kind: "unusable" }, restored: false };
        // ```
        /** Sealed selection bytes the load read, or null when none were stored. */
        val sealed: ByteArray = read.sealedSelection
            ?: return DeferredSelectionRestore(open = SelectionOpen.Unusable, restored = false)
        // What:     `val open: SelectionOpen = awaitOpen(sealed)` waits for the cache to unlock or settle locked.
        // Why:      the wait runs off the main thread through the caller's opening function.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const open = await awaitOpen(sealed);
        // ```
        /** Three-way opening answer after the wait. */
        val open: SelectionOpen = awaitOpen(sealed)
        // What:     `if (open !is SelectionOpen.Opened) return DeferredSelectionRestore(open, false)` drops a wait
        //           that ended locked or unusable without touching the controller.
        // Why:      only opened bytes name a track to restore; locked bytes stay stored by the caller.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (open.kind !== "opened") return { open, restored: false };
        // ```
        if (open !is SelectionOpen.Opened) {
            return DeferredSelectionRestore(open = open, restored = false)
        }
        // What:     `val session = SessionStore.withOpenedSelection(read.session, open.plaintext)` fills the saved
        //           track and position into the stored session.
        // Why:      the controller restores the paused track at the saved second from this session.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const session = SessionStore.withOpenedSelection(read.session, open.plaintext);
        // ```
        /** Saved session whose selection the opened bytes carry. */
        val session = SessionStore.withOpenedSelection(session = read.session, opened = open.plaintext)
        // What:     `val restored: Boolean = controller.restoreSavedSelectionAfterUnlock(session)` restores the saved
        //           track paused unless a newer choice or playback exists.
        // Why:      a person or the session choosing something while the cache unlocked must win over the saved track.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const restored = controller.restoreSavedSelectionAfterUnlock(session);
        // ```
        /** Whether the saved track was restored paused into the controller. */
        val restored: Boolean = controller.restoreSavedSelectionAfterUnlock(session = session)
        return DeferredSelectionRestore(open = open, restored = restored)
    }
}

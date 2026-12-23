// Resolves the saved session for a library load, waiting off the main thread when its sealed selection is locked.

// What:     `package dev.monochromatic.musicplayer` places this rule beside `SessionStore` and `PlaybackService`.
// Why:      it reads the stored session value and the two opening functions, and reports what a locked cache means.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer

// What:     `import dev.monochromatic.musicplayer.core.Session` brings the pure saved-session value.
// Why:      the resolved value passed to the controller is one `Session`.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Session } from "./core/Session";
// ```
import dev.monochromatic.musicplayer.core.Session

/**
 * The saved session a library load restores, with whether its sealed selection stayed locked or could not be opened.
 *
 * @param session session to apply and restore, without a selection when the cache stayed locked or opened none
 * @param selectionLocked whether the cache stayed locked, so the stored selection must be kept instead of forgotten
 * @param selectionUnusable whether an unlocked cache had no secret opening the stored selection
 */
class SessionForLoad(
    /** Session to apply and restore, whose selection is filled when the cache opened it. */
    val session: Session,
    /** Whether the cache stayed locked while the selection was needed, so the stored selection stays saved. */
    val selectionLocked: Boolean,
    /** Whether the cache was unlocked yet no stored secret opens the sealed selection. */
    val selectionUnusable: Boolean,
)

/**
 * Resolves the saved selection of [read], waiting through [awaitOpen] only when [openNow] reports it locked.
 *
 * @param read plain session values and the sealed selection bytes read from the store
 * @param openNow opens sealed bytes now without waiting, or reports the cache locked
 * @param awaitOpen waits off the main thread for the cache to unlock or settle, then opens the sealed bytes
 */
internal suspend fun sessionForLoad(
    read: StoredSessionRead,
    openNow: (ByteArray) -> SelectionOpen,
    awaitOpen: suspend (ByteArray) -> SelectionOpen,
): SessionForLoad {
    // What:     `val sealed: ByteArray = read.sealedSelection ?: return SessionForLoad(...)` ends a store with no
    //           sealed selection at the plain session.
    // Why:      a legacy plaintext selection or no selection needs no cache opening at all.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (read.sealedSelection === null)
    //   return { session: read.session, selectionLocked: false, selectionUnusable: false };
    // ```
    /** Sealed selection bytes the store holds. */
    val sealed: ByteArray = read.sealedSelection
        ?: return SessionForLoad(session = read.session, selectionLocked = false, selectionUnusable = false)
    // What:     `val first: SelectionOpen = openNow(sealed)` tries the cache at once.
    // Why:      the common unlocked cache answers without a suspension.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const first = openNow(sealed);
    // ```
    /** Opening answer the unlocked read gave at once. */
    val first: SelectionOpen = openNow(sealed)
    // What:     `val open: SelectionOpen = if (first is SelectionOpen.Locked) awaitOpen(sealed) else first` waits only
    //           when the cache reported the selection locked.
    // Why:      the wait ends at unlock or at the keystore's final answer or retry window end.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const open = first.kind === "locked" ? await awaitOpen(sealed) : first;
    // ```
    /** Opening answer after the possible wait. */
    val open: SelectionOpen = if (first is SelectionOpen.Locked) awaitOpen(sealed) else first
    return sessionWithOpen(read = read, open = open)
}

/**
 * Resolves the saved selection of [read] without waiting for the cache to unlock; a locked cache reports
 * [SessionForLoad.selectionLocked] and leaves the stored selection for a later restore.
 *
 * @param read plain session values and the sealed selection bytes read from the store
 * @param openNow opens sealed bytes now without waiting, or reports the cache locked
 */
internal fun sessionForLoadNow(
    read: StoredSessionRead,
    openNow: (ByteArray) -> SelectionOpen,
): SessionForLoad {
    // What:     `val sealed: ByteArray = read.sealedSelection ?: return SessionForLoad(...)` ends a store with no
    //           sealed selection at the plain session without touching the cache.
    // Why:      a legacy plaintext selection or no selection needs no cache opening at all.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (read.sealedSelection === null)
    //   return { session: read.session, selectionLocked: false, selectionUnusable: false };
    // ```
    /** Sealed selection bytes the store holds, or null when it holds none. */
    val sealed: ByteArray? = read.sealedSelection
    if (sealed == null) {
        return SessionForLoad(session = read.session, selectionLocked = false, selectionUnusable = false)
    }
    // What:     `val open: SelectionOpen = openNow(sealed)` asks the cache for its answer now, never waiting.
    // Why:      the library load finishes while the keystore is unreachable or never answers, and the stored
    //           selection is restored later when its opening wait answers.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const open = openNow(sealed);
    // ```
    /** Three-way opening answer the cache gives at this moment. */
    val open: SelectionOpen = openNow(sealed)
    return sessionWithOpen(read = read, open = open)
}

/**
 * Turns [read] and one three-way [open] answer into the session a library load applies.
 *
 * @param read plain session values and the sealed selection bytes read from the store
 * @param open three-way answer for the sealed selection
 */
internal fun sessionWithOpen(
    read: StoredSessionRead,
    open: SelectionOpen,
): SessionForLoad {
    // What:     Branch on the three-way answer, filling the selection only when it opened.
    // Why:      a locked cache keeps the stored selection and an unusable one resumes nothing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (open.kind === "opened")
    //   return { session: withOpenedSelection(read.session, open.plaintext), selectionLocked: false,
    //     selectionUnusable: false };
    // if (open.kind === "locked") return { session: read.session, selectionLocked: true, selectionUnusable: false };
    // return { session: read.session, selectionLocked: false, selectionUnusable: true };
    // ```
    return when (open) {
        is SelectionOpen.Opened -> SessionForLoad(
            session = SessionStore.withOpenedSelection(session = read.session, opened = open.plaintext),
            selectionLocked = false,
            selectionUnusable = false,
        )
        SelectionOpen.Locked -> SessionForLoad(
            session = read.session,
            selectionLocked = true,
            selectionUnusable = false,
        )
        SelectionOpen.Unusable -> SessionForLoad(
            session = read.session,
            selectionLocked = false,
            selectionUnusable = true,
        )
    }
}

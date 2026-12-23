// One read of the saved session: its plain values and the sealed selected-track bytes, kept unopened so a locked cache
// is never mistaken for a store that saved nothing.

// What:     `package dev.monochromatic.musicplayer` places this value beside `SessionStore`, which returns it.
// Why:      it holds a plain session and the sealed bytes from the same preference read.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer

// What:     `import dev.monochromatic.musicplayer.core.Session` brings the pure saved-session value.
// Why:      the plain fields of the read are one `Session`.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Session } from "./core/Session";
// ```
import dev.monochromatic.musicplayer.core.Session

/**
 * What one preference read of the saved session holds: the plain session values and the sealed selected-track bytes
 * when the store keeps a sealed selection.
 *
 * @param session plain session values, with the selection filled only for the legacy plaintext keys
 * @param sealedSelection sealed selected-track bytes, or null when the store holds no sealed selection
 */
class StoredSessionRead(
    /** Plain session values read from the preference file. */
    val session: Session,
    /** Sealed selected-track bytes, or null when the store keeps no sealed selection. */
    val sealedSelection: ByteArray?,
)

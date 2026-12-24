// A file that is replaced or edited keeps its URI, so the analysis tells a changed file from the one it measured by a
// signature of the file's size and modification time, which the library scan reads for free with each row.

// What:     `package ...core` places the signature store beside the sweep ledger that consumes it.
// Why:      The store has no Android types, so unit tests reach it directly.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer.core

import dev.monochromatic.musicplayer.HeldTrackFacts
import dev.monochromatic.musicplayer.exactSignatureOfFacts
import dev.monochromatic.musicplayer.signatureOfFacts

// What:     `private const val MODIFIED_MIX: Long` is an odd 64-bit constant that spreads the modification time over
//           the
//           signature.
// Why:      Size and time are combined by one multiply and one xor, so two files that differ in either almost never
//           share a signature, and a missing value (zero) leaves the other half untouched.
//
// In TS you'd write (pseudocode):
// ```ts
// const MODIFIED_MIX = 0x9e3779b97f4a7c15n;
// ```
/** Odd multiplier that spreads the modification time across the signature. */
private const val MODIFIED_MIX: Long = -7046029254386353131L

// What:     `object TrackSignatures` answers the signature of a track by its address. It stores nothing: the size and
//           time stand in the columns of the packed lists the process holds.
// Why:      A map with an entry for every song was a second copy of what those columns say.
//
// In TS you'd write (pseudocode):
// ```ts
// export const TrackSignatures = { signatureOf(size, modifiedMs) {}, of(uri) {}, exactOf(uri) {}, clear() {} };
// ```
/** Signatures of the tracks of the lists held now, asked by URI. */
object TrackSignatures {
    /**
     * Returns [uri] itself. No string is kept for an address; [MusicFolderKnownLevels] still asks through this and
     * [heldUri] until its levels stand in the list's columns.
     */
    fun sharedUri(uri: String): String = uri

    /** Returns [uri] itself, as [sharedUri] does. */
    fun heldUri(uri: String): String = uri

    /**
     * Combines a size and a modification time into one signature.
     *
     * @param sizeBytes file size, or 0 when the source did not report one
     * @param modifiedMs modification time in milliseconds, or 0 when the source did not report one
     * @return a signature that changes when either number changes; 0 only when both are unknown
     */
    fun signatureOf(sizeBytes: Long, modifiedMs: Long): Long = sizeBytes xor (modifiedMs * MODIFIED_MIX)

    /** Returns the signature of [uri] over its whole second, or 0 when no held list has it. */
    fun of(uri: String): Long =
        HeldTrackFacts.factsOf(uri)?.let { facts -> signatureOfFacts(facts.sizeBytes, facts.modifiedMs) } ?: 0L

    /** Returns the signature of [uri] with its time to the millisecond, or 0 when it has none of its own. */
    fun exactOf(uri: String): Long =
        HeldTrackFacts.factsOf(uri)?.let { facts -> exactSignatureOfFacts(facts.sizeBytes, facts.modifiedMs) } ?: 0L

    /** Forgets every held list; the tests use it between cases. */
    fun clear() {
        HeldTrackFacts.clear()
    }
}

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

import java.util.concurrent.ConcurrentHashMap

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

// What:     `object TrackSignatures` holds the signature of each scanned track by URI for the life of the process.
// Why:      The sources read size and modification time with the rows they already query. The analysis compares them
//           with the ledger to find replaced or edited files. The store is never cleared during the process, because a
//           clear between one scan and a later check made every file look changed.
//
// In TS you'd write (pseudocode):
// ```ts
// const signatures = new Map<string, bigint>();
// export const TrackSignatures = { record(uri, size, modifiedMs) {}, of(uri) {}, clear() {} };
// ```
/** Signatures of the tracks of the latest scans, keyed by URI. */
object TrackSignatures {
    // What:     `private class Recorded(...)` declares a small record type only this file sees. Its
    //           fields are a `String` and two `Long`s (64-bit whole numbers; the sibling `Long?`
    //           would allow null and costs a second object on the heap for every value held).
    // Why:      one entry per track carries both signatures and the address itself, so a library of
    //           many tracks holds one map entry for each instead of two entries and two boxed numbers.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // type Recorded = { readonly uri: string; readonly whole: bigint; readonly exact: bigint };
    // ```
    /**
     * What is held for one address: the string itself, the signature, and the millisecond signature (0 for none).
     */
    private class Recorded(val uri: String, val whole: Long, val exact: Long)

    // What:     `ConcurrentHashMap<String, Recorded>` is a map several threads may use at once.
    // Why:      scanning, analysis and the music folder's thread all read and write it. A plain
    //           `HashMap` would break under that.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const signatures = new Map<string, Recorded>();
    // ```
    /** Entry by track URI, shared by every thread that scans, analyzes or reads the music folder's file. */
    private val signatures: ConcurrentHashMap<String, Recorded> = ConcurrentHashMap()

    // What:     `computeIfAbsent(uri) { ... }` returns the entry under `uri`, making it with the
    //           block when there is none; `it` is the address asked about. `.uri` is the string
    //           the entry was first made with.
    // Why:      an address built twice is two strings on the heap. Whoever holds on to an address
    //           asks here first, so one copy is kept however many maps name the track.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // // JS engines cannot tell two equal strings apart, so there is nothing to do in TS.
    // return uri;
    // ```
    /**
     * Returns the one string held for an address.
     *
     * @param uri address as built by the caller
     * @return the first string equal to [uri] that was handed to this object, [uri] itself when none was
     */
    fun sharedUri(uri: String): String = signatures.computeIfAbsent(uri) { Recorded(it, 0L, 0L) }.uri

    // What:     `signatures[uri]?.uri ?: uri` reads the entry, taking its string when there is one and the
    //           argument when there is none. `?.` stops at null, `?:` supplies the other value.
    // Why:      a row made from a packed list builds its address anew at every ask; an address already held is
    //           handed out instead, and asking about one nobody holds adds nothing to the map.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return signatures.get(uri)?.uri ?? uri;
    // ```
    /**
     * Returns the string held for an address when there is one, and records nothing.
     *
     * @param uri address as built by the caller
     * @return the held string equal to [uri], else [uri] itself
     */
    fun heldUri(uri: String): String = signatures[uri]?.uri ?: uri

    /**
     * Combines a size and a modification time into one signature.
     *
     * @param sizeBytes file size, or 0 when the source did not report one
     * @param modifiedMs modification time in milliseconds, or 0 when the source did not report one
     * @return a signature that changes when either number changes; 0 only when both are unknown
     */
    fun signatureOf(sizeBytes: Long, modifiedMs: Long): Long = sizeBytes xor (modifiedMs * MODIFIED_MIX)

    /**
     * Remembers the signature of one scanned track.
     *
     * @param uri track URI exactly as the library lists it
     * @param signature value from [signatureOf]
     * @return the one string held for this address, for the caller to keep
     */
    // What:     `compute(uri) { key, held -> ... }` replaces the entry under `uri` with what the block
    //           returns; `held` is the old entry or null. `?.` reads a field only when `held` is
    //           there and `?:` supplies the value when it is not. `!!` says the result is not null.
    // Why:      set this signature while keeping the string and the other signature already held.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const held = signatures.get(uri);
    // signatures.set(uri, { uri: held?.uri ?? uri, whole: signature, exact: held?.exact ?? 0n });
    // ```
    fun record(uri: String, signature: Long): String = signatures.compute(uri) { key, held ->
        Recorded(held?.uri ?: key, signature, held?.exact ?: 0L)
    }!!.uri

    /** Returns the recorded signature of [uri], or 0 when the scan did not report one. */
    fun of(uri: String): Long = signatures[uri]?.whole ?: 0L

    /**
     * Remembers the signature of one track with its time to the millisecond.
     *
     * Versions up to 0.1.21 kept the analysis' record under this one, so a track they analyzed is known by it.
     *
     * @param uri track URI exactly as the library lists it
     * @param signature value from [signatureOf] over the time as the document provider gave it
     */
    fun recordExact(uri: String, signature: Long) {
        // The same replacement as in `record`, setting the other number.
        signatures.compute(uri) { key, held -> Recorded(held?.uri ?: key, held?.whole ?: 0L, signature) }
    }

    /** Returns the signature of [uri] with its time to the millisecond, or 0 when it has none of its own. */
    fun exactOf(uri: String): Long = signatures[uri]?.exact ?: 0L

    /** Forgets every signature; the tests use it between cases. */
    fun clear() {
        signatures.clear()
    }
}

// The analysis service must start again whenever the library holds a track it has not looked at, not only for the first
// full index (M9 of the polish review), and a file that was replaced or edited counts as new again (D113).

// What:     `package ...core` places the ledger beside the other analysis rules.
// Why:      It is pure logic, so unit tests reach it without Android.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer.core

import java.nio.ByteBuffer

// What:     `private const val FNV_OFFSET: Long` and `FNV_PRIME: Long` are the constants of the 64-bit FNV-1a hash.
// Why:      A track is remembered by a 64-bit hash of its URI, so a million tracks cost eight megabytes and no strings.
//
// In TS you'd write (pseudocode):
// ```ts
// const FNV_OFFSET = 0xcbf29ce484222325n;
// const FNV_PRIME = 0x100000001b3n;
// ```
/** Start value of the 64-bit FNV-1a hash. */
private const val FNV_OFFSET: Long = -3750763034362895579L

/** Multiplier of the 64-bit FNV-1a hash. */
private const val FNV_PRIME: Long = 1099511628211L

/** Bytes of the marker and the two counts that frame the stored form. */
private const val HEADER_BYTES: Int = Int.SIZE_BYTES + Int.SIZE_BYTES + Int.SIZE_BYTES

/** Marks the stored form of the ledger, so an older or damaged file is not read as hashes. */
private const val LEDGER_MAGIC: Int = 0x53574C32

/** Odd multiplier that spreads a file signature across the key of its track. */
private const val SIGNATURE_MIX: Long = -7046029254386353131L

// What:     `data class SweepPlan(...)` is what one sweep has to do: the tracks to analyze and why.
// Why:      The service starts only for a non-empty plan, and the log and the tests read the counts.
//
// In TS you'd write (pseudocode):
// ```ts
// type SweepPlan = { todo: string[]; fresh: number; retried: number };
// ```
/** The tracks one sweep analyzes, with how many are new or changed and how many are retries of earlier failures. */
data class SweepPlan(
    /** URIs of the tracks to analyze, new and changed ones first. */
    val todo: List<String>,
    /** How many of [todo] the analysis never saw, or saw with another signature. */
    val fresh: Int,
    /** How many of [todo] failed earlier and are tried again. */
    val retried: Int,
)

// What:     `data class SweepRecord(...)` is the ledger after a sweep with the files that failed for the first time.
// Why:      D113: a failure is reported once per file; the ledger knows which failures it already had.
//
// In TS you'd write (pseudocode):
// ```ts
// type SweepRecord = { ledger: SweepLedger; newFailures: string[] };
// ```
/** A ledger updated with a sweep's results, and the URIs whose failure is new and must be reported. */
data class SweepRecord(
    /** The ledger after the sweep. */
    val ledger: SweepLedger,
    /** URIs that failed now and had not failed with the same signature before. */
    val newFailures: List<String>,
)

// What:     `class SweepLedger(...)` remembers which tracks the analysis has looked at (swept) and which it could not
//           decode (failed), each as a sorted array of hashes of the track's URI and file signature.
// Why:      A swept track needs no work. A track with an unknown URI or a changed signature is new work. A failed track
//           is tried again when the app starts or when the library gained new work, and is reported only the first
//           time.
//
// In TS you'd write (pseudocode):
// ```ts
// class SweepLedger {
//   plan(uris: string[], signatureOf: (uri: string) => bigint, retryFailed: boolean): SweepPlan { /* ... */ }
//   record(done: Track[], failed: Track[]): SweepRecord { /* ... */ }
//   toBytes(): Uint8Array {}
// }
// ```
/** The tracks the analysis has swept and the ones it failed on, keyed by URI and file signature. */
class SweepLedger private constructor(private val swept: LongArray, private val failed: LongArray) {
    /** Number of tracks the ledger remembers as swept. */
    val sweptCount: Int
        get() = swept.size

    /** Number of tracks the ledger remembers as failed. */
    val failedCount: Int
        get() = failed.size

    /**
     * Decides what a sweep has to do for the library as it is now.
     *
     * @param uris every track URI of the library
     * @param signatureOf file signature of a URI as the latest scan read it, 0 when unknown
     * @param retryFailed whether failures are tried again now (the app started); they are also tried again whenever
     * there is new or changed work
     * @param exactSignatureOf signature of a URI over its time to the millisecond, 0 when it has none of its own; a
     * track that an earlier version recorded under it is not looked at again
     * @return the tracks to analyze; empty when there is nothing to do
     */
    fun plan(
        uris: List<String>,
        signatureOf: (String) -> Long,
        retryFailed: Boolean,
        exactSignatureOf: (String) -> Long = { 0L },
        unreached: (String) -> Boolean = { false },
    ): SweepPlan = planByPlace(
        uris = uris,
        signatureAt = { at -> signatureOf(uris[at]) },
        retryFailed = retryFailed,
        exactSignatureAt = { at -> exactSignatureOf(uris[at]) },
        unreached = unreached,
    )

    /**
     * [plan] with each signature asked for by the track's place in [uris], for a caller that reads them from the rows
     * of a list and would otherwise search it once for each track. A track [passedBy] is left out altogether.
     */
    fun planByPlace(
        uris: List<String>,
        signatureAt: (Int) -> Long,
        retryFailed: Boolean,
        exactSignatureAt: (Int) -> Long = { 0L },
        unreached: (String) -> Boolean = { false },
        passedBy: (String) -> Boolean = { false },
    ): SweepPlan {
        /** Tracks the analysis never saw, or saw with another signature. */
        val fresh = Places()
        /** Tracks that failed before with the same signature. */
        val earlierFailures = Places()
        for (at in uris.indices.asSequence().filterNot { place -> passedBy(uris[place]) }) {
            /** The track. */
            val uri: String = uris[at]
            /** Key of this track with its current signature. */
            val key: Long = keyOf(uri, signatureAt(at))
            /** Signature an earlier version would have recorded, or 0 when it is the same or unknown. */
            val exact: Long = exactSignatureAt(at)
            /** Key an earlier version recorded this track under, or [key] when there is no other. */
            val earlierKey: Long = if (exact == 0L) key else keyOf(uri, exact)
            if (swept.binarySearch(key) >= 0 || swept.binarySearch(earlierKey) >= 0) {
                continue
            }
            if (failed.binarySearch(key) >= 0 || failed.binarySearch(earlierKey) >= 0) {
                earlierFailures.add(at)
            } else {
                fresh.add(at)
            }
        }
        /** Whether the failures are tried again in this sweep. */
        // A track the app only failed to reach is new to the ledger without anything having changed.
        val retry: Boolean = retryFailed || AtPlaces(uris, fresh.toArray()).any { uri -> !unreached(uri) }
        /** The failures to try again, none when no reason to retry exists. */
        val retried: IntArray = if (retry) earlierFailures.toArray() else IntArray(0)
        /** The places to analyze: the new work and then what is tried again. `+` joins two number arrays. */
        val places: IntArray = fresh.toArray() + retried
        // What:     `AtPlaces(uris, places)` reads the addresses at those places out of [uris].
        // Why:      A first measuring plans every song, and a list of their addresses is an object for each.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { todo: atPlaces(uris, places), fresh: fresh.length, retried: retried.length };
        // ```
        return SweepPlan(todo = AtPlaces(uris, places), fresh = fresh.size, retried = retried.size)
    }

    /**
     * The same ledger without what it swept: for a folder that holds its own levels, whose file says what is
     * measured, only the files that could not be decoded are remembered here.
     */
    fun failuresOnly(): SweepLedger = SweepLedger(LongArray(0), failed)

    /**
     * Returns the ledger after a sweep.
     *
     * @param done tracks that were measured or already cached, as URI and signature pairs
     * @param failures tracks that could not be decoded, as URI and signature pairs
     * @return the new ledger, and the failed URIs that had not failed with this signature before
     */
    fun record(
        done: List<Pair<String, Long>>,
        failures: List<Pair<String, Long>>,
        noteSwept: Boolean = true,
    ): SweepRecord {
        // A measuring of a whole library reports every song, so the keys are sorted numbers, 8 bytes each, and the
        // lists the songs come in are read one pair at a time. A set of `Long` would hold an object for each key.
        /** Keys of the tracks now swept, ascending. */
        val doneKeys: LongArray = sortedKeys(done)
        /** Keys of the tracks that failed now, ascending. */
        val failedKeys: LongArray = sortedKeys(failures)
        /** Places in [failures] of the tracks whose key was not in the failed array before. */
        val news = Places()
        for (at in failures.indices) {
            /** Address and signature of one failure. */
            val (uri, signature) = failures[at]
            if (failed.binarySearch(keyOf(uri, signature)) < 0) {
                news.add(at)
            }
        }
        // What:     `AtPlaces(failures, ...)` reads the pairs at those places; `UrisOfPairs` shows their first halves.
        // Why:      Every song can fail, when a card is bad, and nothing may be copied for each.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const newFailures = uriView(atPlaces(failures, news));
        // ```
        /** Failed URIs whose key was not in the failed array before. */
        val newFailures: List<String> = UrisOfPairs(AtPlaces(failures, news.toArray()))
        /** Swept keys now: the earlier ones plus the new ones, minus any that failed this time. */
        // A track measured into its folder's file stops being a failure here, and is not noted as swept.
        val nextSwept: LongArray = mergedKeys(swept, if (noteSwept) doneKeys else LongArray(0), without = failedKeys)
        /** Failed keys now: the earlier ones plus the new failures, minus any that succeeded this time. */
        val nextFailed: LongArray = mergedKeys(failed, failedKeys, without = doneKeys)
        return SweepRecord(ledger = SweepLedger(nextSwept, nextFailed), newFailures = newFailures)
    }

    // What:     `LongArray(songs.size) { at -> ... }` makes an array of 64-bit numbers, filled by calling the block for
    //           each index; `.also { it.sort() }` sorts it where it is and hands it on. Its sibling `List<Long>`
    //           holds an object for each number.
    // Why:      A key for every song of a whole measuring, at 8 bytes each.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return BigInt64Array.from(songs, ([uri, signature]) => keyOf(uri, signature)).sort();
    // ```
    /** The keys of [songs], ascending. */
    private fun sortedKeys(songs: List<Pair<String, Long>>): LongArray =
        LongArray(songs.size) { at -> keyOf(songs[at].first, songs[at].second) }.also { keys -> keys.sort() }

    /** The keys of [first] and [second], ascending, each once, without those of [without]; all three are ascending. */
    private fun mergedKeys(first: LongArray, second: LongArray, without: LongArray): LongArray {
        /** Both together, sorted, so that equal keys stand side by side. */
        val all: LongArray = first + second
        all.sort()
        /** How many keys are kept, written over the front of [all]. */
        var kept = 0
        for (key in all) {
            if ((kept == 0 || all[kept - 1] != key) && without.binarySearch(key) < 0) {
                all[kept] = key
                kept += 1
            }
        }
        return all.copyOf(kept)
    }

    /** Encodes the ledger: a marker, then the swept count and hashes, then the failed count and hashes. */
    fun toBytes(): ByteArray {
        /** Buffer sized for the marker, two counts and every hash. */
        val buffer: ByteBuffer = ByteBuffer.allocate(HEADER_BYTES + (swept.size + failed.size) * Long.SIZE_BYTES)
        buffer.putInt(LEDGER_MAGIC)
        buffer.putInt(swept.size)
        swept.forEach { hash -> buffer.putLong(hash) }
        buffer.putInt(failed.size)
        failed.forEach { hash -> buffer.putLong(hash) }
        return buffer.array()
    }

    /** Holds the empty ledger, the decoder and the hashes. */
    companion object {
        /** A ledger that remembers no track, which is the state of an install that never analyzed anything. */
        val EMPTY: SweepLedger = SweepLedger(LongArray(0), LongArray(0))

        /**
         * Decodes a ledger written by [toBytes]; bytes of any other shape give the empty ledger, so everything is
         * analyzed again.
         *
         * @param bytes stored form, possibly damaged or from an older version
         * @return the decoded ledger, or [EMPTY] when the bytes cannot be one
         */
        fun fromBytes(bytes: ByteArray): SweepLedger {
            if (bytes.size < HEADER_BYTES) {
                return EMPTY
            }
            /** Reader over the stored form. */
            val buffer: ByteBuffer = ByteBuffer.wrap(bytes)
            if (buffer.getInt() != LEDGER_MAGIC) {
                return EMPTY
            }
            /** Declared number of swept hashes. */
            val sweptSize: Int = buffer.getInt()
            if (sweptSize < 0 || buffer.remaining() < sweptSize.toLong() * Long.SIZE_BYTES + Int.SIZE_BYTES) {
                return EMPTY
            }
            /** Swept hashes in stored order. */
            val sweptHashes = LongArray(sweptSize) { buffer.getLong() }
            /** Declared number of failed hashes. */
            val failedSize: Int = buffer.getInt()
            if (failedSize < 0 || buffer.remaining().toLong() != failedSize.toLong() * Long.SIZE_BYTES) {
                return EMPTY
            }
            /** Failed hashes in stored order. */
            val failedHashes = LongArray(failedSize) { buffer.getLong() }
            sweptHashes.sort()
            failedHashes.sort()
            return SweepLedger(sweptHashes, failedHashes)
        }

        /**
         * Hashes a URI with 64-bit FNV-1a over its UTF-16 units and mixes in the file signature.
         *
         * @param uri track URI
         * @param signature size and modification time signature, 0 when the scan did not report them
         * @return the key of this version of this file
         */
        internal fun keyOf(uri: String, signature: Long): Long {
            /** Running hash. */
            var hash: Long = FNV_OFFSET
            for (unit in uri) {
                hash = (hash xor unit.code.toLong()) * FNV_PRIME
            }
            return hash xor (signature * SIGNATURE_MIX)
        }
    }
}

// What:     `fun shouldStartAnalysis(sourceReadable: Boolean, plan: SweepPlan): Boolean` decides whether to start the
//           analysis service.
// Why:      The service shows a notification, so it starts only when there is something to analyze: a library that can
//           be read and a plan with at least one track.
//
// In TS you'd write (pseudocode):
// ```ts
// const shouldStartAnalysis = (sourceReadable: boolean, plan: SweepPlan) => sourceReadable && plan.todo.length > 0;
// ```
/**
 * Decides whether to start the analysis service.
 *
 * @param sourceReadable whether music access is held or a folder grant is held, so the library can be listed
 * @param plan what the next sweep would analyze
 * @return true when a library can be read and the plan holds at least one track
 */
fun shouldStartAnalysis(sourceReadable: Boolean, plan: SweepPlan): Boolean =
    sourceReadable && plan.todo.isNotEmpty()

/** The addresses of pairs of address and signature, read in place. */
private class UrisOfPairs(private val pairs: List<Pair<String, Long>>) : AbstractList<String>() {
    /** As many addresses as pairs. */
    override val size: Int get() = pairs.size

    /** The first half of one pair. */
    override fun get(index: Int): String = pairs[index].first
}

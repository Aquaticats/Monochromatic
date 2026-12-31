// What a sweep holds for its songs, by their places in the list: no object for any of them.
//
// A sweep's songs are named by place (see `core/SongsAtPlaces.kt`). What it has to know of them while it runs, which
// ones the cache holds an exact peak for and how each measuring ended, is a bit or a number at the song's place.

// What:     `package ...` is this folder's namespace.
// Why:      Both sweeps and their callers are in it.
//
// In TS you'd write (pseudocode):
// ```ts
// // the file's folder is its namespace
// ```
package dev.monochromatic.musicplayer

// What:     `BitSet` is the JDK's growable row of true/false values, one bit each. Its sibling `BooleanArray` takes a
//           byte each, and `HashSet<Int>` an object each.
// Why:      Which places of a list have an exact peak.
//
// In TS you'd write (pseudocode):
// ```ts
// const bits = new Uint8Array(Math.ceil(count / 8));
// ```
import java.util.BitSet

// What:     `AtPlaces` reads the entries of a list at some places; `Places` gathers places without an object each.
// Why:      The views of this file are made of them.
//
// In TS you'd write (pseudocode):
// ```ts
// import { AtPlaces, Places } from './core/SongsAtPlaces';
// ```
import dev.monochromatic.musicplayer.core.AtPlaces
import dev.monochromatic.musicplayer.core.Places

// What:     `AtomicIntegerArray` is a JDK array of numbers that several threads may write without a lock.
// Why:      The foreground sweep measures several songs at once, and each writes its own song's outcome.
//
// In TS you'd write (pseudocode):
// ```ts
// const marks = new Int32Array(new SharedArrayBuffer(4 * count)); // written with Atomics.store
// ```
import java.util.concurrent.atomic.AtomicIntegerArray

/**
 * The place of an address in [uris], or -1. [rows] are the packed rows of the same songs, when they have them: their
 * own index answers. A list of records, which no listing of the app makes, is given a map.
 */
internal class PlaceOfAddress(private val uris: List<String>, rows: PackedTracks?) {
    /** The rows, when their positions are those of [uris]. */
    private val own: PackedTracks? = rows?.takeIf { list -> list.size == uris.size }

    // What:     `by lazy { }` makes the value on the first read and keeps it.
    // Why:      A list with rows never needs it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let map: Map<string, number> | undefined; // made on first use
    // ```
    /** Addresses of a list of records, with their places. */
    private val ofRecords: Map<String, Int> by lazy {
        HashMap<String, Int>(uris.size).also { map -> uris.forEachIndexed { at, uri -> map[uri] = at } }
    }

    /** The place of [uri], or -1. */
    fun of(uri: String): Int = if (own != null) own.byAddress.positionOf(uri) else ofRecords[uri] ?: -1
}

/**
 * The addresses at the set places of [bits], as a set that holds none of them: asking for one finds its place.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * const has = (uri: string) => bits[placeOf(uri)] === true;
 * ```
 */
internal class AddressesAt(
    /** The addresses the places point into. */
    private val uris: List<String>,
    /** Which places are in the set. */
    private val bits: BitSet,
    /** Finds the place of an address. */
    private val places: PlaceOfAddress,
) : AbstractSet<String>() {
    /** One address for each set bit. */
    override val size: Int get() = bits.cardinality()

    /** Whether [element] stands at a set place. */
    override fun contains(element: String): Boolean {
        /** Where it stands, or -1. */
        val at: Int = places.of(element)
        return at >= 0 && bits[at]
    }

    // What:     `sequence { ... }.iterator()` makes an iterator from a block that yields one value at a time.
    // Why:      A set must be able to be gone through; each address is made as it is reached.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function* [Symbol.iterator]() { for (const at of setBits(bits)) yield uris[at]; }
    // ```
    /** Each address of the set places, made as it is reached. */
    override fun iterator(): Iterator<String> = sequence {
        /** The next set place. */
        var at: Int = bits.nextSetBit(0)
        while (at >= 0) {
            yield(uris[at])
            at = bits.nextSetBit(at + 1)
        }
    }.iterator()
}

/** A song whose file the sweep decoded now. */
private const val MARK_MEASURED: Int = 1

/** A song that could not be decoded. */
private const val MARK_FAILED: Int = 2

/** A song that gave no size and time: recorded as a failure, and not reported as one. */
private const val MARK_UNREAD: Int = 3

/** A song whose level the cache already held, so this sweep decoded no file for it. */
private const val MARK_CACHED: Int = 4

/**
 * How the measuring of each song of [uris] ended, one number at its place, so that what a whole first measuring
 * reports takes 4 bytes a song.
 */
internal class SweepMarks(
    /** Addresses of the songs, by place. */
    private val uris: List<String>,
    /** Signature of the song at a place. */
    private val signatureAt: (Int) -> Long,
) {
    /** One mark a place; 0 is a song not measured. */
    private val marks = AtomicIntegerArray(uris.size)

    /** Notes how the song at [place] ended; a song passed over is noted by nothing. */
    fun note(place: Int, outcome: SweepOutcome) {
        /** The mark of this outcome, or 0. */
        val mark: Int = when (outcome) {
            SweepOutcome.FAILED -> MARK_FAILED
            SweepOutcome.UNFINGERPRINTABLE -> MARK_UNREAD
            SweepOutcome.SKIPPED -> 0
            SweepOutcome.MEASURED -> MARK_MEASURED
            SweepOutcome.CACHED -> MARK_CACHED
        }
        marks.set(place, mark)
    }

    /** The songs measured or cached, as address and signature, each made when it is read. */
    fun done(): List<Pair<String, Long>> = signed { mark -> mark == MARK_MEASURED || mark == MARK_CACHED }

    /** The songs this sweep decoded now, whose successful measurement clears a row mark (D122). */
    fun measured(): List<Pair<String, Long>> = signed { mark -> mark == MARK_MEASURED }

    /** The songs that could not be decoded, without those that gave no size and time; their rows say so (D122). */
    fun decodeFailures(): List<Pair<String, Long>> = signed { mark -> mark == MARK_FAILED }

    /** The songs that failed, those that could not be read among them. */
    fun failures(): List<Pair<String, Long>> = signed { mark -> mark == MARK_FAILED || mark == MARK_UNREAD }

    /** Whether the song at [place] gave no size and time. */
    fun unread(place: Int): Boolean = marks.get(place) == MARK_UNREAD

    /** The songs whose mark is [wanted]. */
    private inline fun signed(wanted: (Int) -> Boolean): List<Pair<String, Long>> {
        /** Their places. */
        val places = Places()
        for (at in uris.indices) {
            if (wanted(marks.get(at))) {
                places.add(at)
            }
        }
        return SignedAt(uris, places.toArray(), signatureAt)
    }
}

/** Address and signature of the songs at [places], made when read. */
internal class SignedAt(
    /** Addresses by place. */
    private val uris: List<String>,
    /** The places of these songs. */
    private val places: IntArray,
    /** Signature of the song at a place. */
    private val signatureAt: (Int) -> Long,
) : AbstractList<Pair<String, Long>>() {
    /** One pair a place. */
    override val size: Int get() = places.size

    /** `a to b` is the pair `[a, b]`. */
    override fun get(index: Int): Pair<String, Long> = uris[places[index]] to signatureAt(places[index])
}

/** The names of a failure report: the songs of [failed] that could be read, each made when it is read. */
internal fun undecodableOf(failed: List<String>, marks: SweepMarks, places: PlaceOfAddress): List<String> {
    /** Places in [failed] of the songs that were read and not decoded. */
    val decodeFailures = Places()
    for (at in failed.indices) {
        if (!marks.unread(places.of(failed[at]))) {
            decodeFailures.add(at)
        }
    }
    return AtPlaces(failed, decodeFailures.toArray())
}

/** The places of the songs of [planned], one bit each. */
internal fun bitsAt(planned: List<Track>): BitSet {
    /** The places set. */
    val bits = BitSet()
    for (place in (planned as AtPlaces<Track>).places) {
        bits.set(place)
    }
    return bits
}

/**
 * [name] of each entry, made when it is read. `(T) -> String` is a function from an entry to a text.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * const namedBy = <T>(all: readonly T[], name: (t: T) => string) => ({ at: (i: number) => name(all[i]) });
 * ```
 */
internal fun <T> List<T>.namedBy(name: (T) -> String): List<String> = object : AbstractList<String>() {
    /** As many names as entries. */
    override val size: Int get() = this@namedBy.size

    /** The name of one entry. */
    override fun get(index: Int): String = name(this@namedBy[index])
}

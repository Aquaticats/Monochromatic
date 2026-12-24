package dev.monochromatic.musicplayer

import dev.monochromatic.musicplayer.core.TrackSignatures
import dev.monochromatic.musicplayer.core.wholeSecondMillis

/**
 * What:
 *     `object` is the one instance of a class. `HeldTrackFacts` remembers which packed lists the process holds now:
 *     the player's, and a sweep's own while it runs. `Any` is a value of any type, used as the key of a holder.
 * Why:
 *     What a listing read about a song (size and time) stands in the columns of those lists, so there is no second
 *     map with an entry for every song. Code that has only an address finds it in a list here.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * const heldTrackFacts = new Map<object, { list?: PackedTracks; left?: SongFacts }>();
 * ```
 */
internal object HeldTrackFacts {
    /** What one holder keeps: its list, and the one song that was playing when it left that list. */
    private class Held(val list: PackedTracks?, val left: SongFacts?)

    /** By holder, in the order of the last time each took a list; guarded by itself. */
    private val holders = LinkedHashMap<Any, Held>()

    /**
     * Takes [list] as what [holder] holds now; null when its list is not a packed one. [playing] is the address of
     * a song that goes on playing whether or not [list] has it: when it leaves, its facts are copied out, one song
     * for each holder.
     */
    fun hold(holder: Any, list: PackedTracks?, playing: String? = null) {
        synchronized(holders) {
            /** What the holder had. */
            val before: Held? = holders.remove(holder)
            /** The facts of the playing song, when the new list does not have it. */
            val left: SongFacts? = if (playing == null || (list != null && list.positionOfUri(playing) >= 0)) {
                null
            } else {
                before?.list?.let { old -> factsIn(old, playing) } ?: before?.left?.takeIf { it.uri == playing }
            }
            holders[holder] = Held(list, left)
        }
    }

    /** Forgets what [holder] held. */
    fun release(holder: Any) {
        synchronized(holders) { holders.remove(holder) }
    }

    /** Forgets everything; the tests use it between cases. */
    fun clear() {
        synchronized(holders) { holders.clear() }
    }

    /**
     * The facts of the song at [uri], or null when no held list has it. The list taken last answers first. Each
     * list is searched, so code that asks for every song of a list reads that list's rows instead.
     */
    fun factsOf(uri: String): SongFacts? {
        /** The holders as they are now, searched without the guard. */
        val held: List<Held> = synchronized(holders) { holders.values.toList() }
        for (at in held.indices.reversed()) {
            /** One holder. */
            val one: Held = held[at]
            one.list?.let { list -> factsIn(list, uri) }?.let { found -> return found }
        }
        return held.firstNotNullOfOrNull { one -> one.left?.takeIf { it.uri == uri } }
    }

    /** The facts of [uri] in [list], or null when the list does not have it. */
    private fun factsIn(list: PackedTracks, uri: String): SongFacts? {
        /** Where the list has it, through the list's one index, so that asking for many songs stays cheap. */
        val position: Int = list.byAddress.positionOf(uri)
        return if (position < 0) null else list.factsAt(position, uri)
    }
}

/** What a listing read about one song, copied out of its row. */
internal class SongFacts(
    /** The song's address. */
    val uri: String,
    /** File size in bytes, 0 when the source did not say. */
    val sizeBytes: Long,
    /** Modification time in milliseconds, as exact as the listing gave it. */
    val modifiedMs: Long,
)

/** The facts of the row at [position], whose address is [uri]. */
internal fun PackedTracks.factsAt(position: Int, uri: String): SongFacts =
    SongFacts(uri = uri, sizeBytes = sizeBytesAt(position), modifiedMs = modifiedMsAt(position))

/**
 * The signature over the whole second, which is what both sources agree on: the media index gives whole seconds
 * and the folder walk milliseconds.
 */
internal fun signatureOfFacts(sizeBytes: Long, modifiedMs: Long): Long =
    TrackSignatures.signatureOf(sizeBytes = sizeBytes, modifiedMs = wholeSecondMillis(modifiedMs))

/**
 * The signature over the time to the millisecond, or 0 when the time is a whole second and so has no signature of
 * its own. Versions up to 0.1.21 kept the analysis' record under this one.
 */
internal fun exactSignatureOfFacts(sizeBytes: Long, modifiedMs: Long): Long =
    if (wholeSecondMillis(modifiedMs) == modifiedMs) {
        0L
    } else {
        TrackSignatures.signatureOf(sizeBytes = sizeBytes, modifiedMs = modifiedMs)
    }

/** The signature of the row at [position]. */
internal fun PackedTracks.signatureAt(position: Int): Long =
    signatureOfFacts(sizeBytesAt(position), modifiedMsAt(position))

/** The millisecond signature of the row at [position], or 0. */
internal fun PackedTracks.exactSignatureAt(position: Int): Long =
    exactSignatureOfFacts(sizeBytesAt(position), modifiedMsAt(position))

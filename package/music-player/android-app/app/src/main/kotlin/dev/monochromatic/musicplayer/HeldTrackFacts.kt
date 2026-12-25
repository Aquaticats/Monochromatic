package dev.monochromatic.musicplayer

import android.net.Uri
import dev.monochromatic.musicplayer.core.PageTracks
import dev.monochromatic.musicplayer.core.TrackSignatures
import dev.monochromatic.musicplayer.core.parentFolderNameOf
import dev.monochromatic.musicplayer.core.wholeSecondMillis
import dev.monochromatic.musicplayer.core.wholeSecondNanos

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
        return if (position < 0 || list.isNotKnownYet(position)) null else list.factsAt(position, uri)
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
    /** The file's own name, as the provider gave it. */
    val name: String,
    /** The song's display path, whose folders name the one it is in. */
    val path: String,
    /** The media volume or the picked tree it is cached under; empty for a row made from a record. */
    val unit: String,
) {
    /**
     * What the encrypted peak cache is told about the file, or null when no listing read it. The folder is the one
     * the file is in; a file at the top of a picked tree takes the tree's own name, and one at the top of a volume
     * has none.
     */
    fun cacheMeta(): TrackFingerprint.CacheMeta? {
        if (unit.isEmpty()) {
            return null
        }
        /** Name of the top folder, asked of the tree's address. */
        val top: String = if (unit.startsWith("content://")) SafTreeSource.treeFolderNameOf(Uri.parse(unit)) else ""
        return TrackFingerprint.CacheMeta(
            folder = parentFolderNameOf(emptyList(), path.split('/').dropLast(1), top),
            name = name,
            size = sizeBytes,
            mtimeNs = wholeSecondNanos(modifiedMs),
            unit = unit,
        )
    }
}

/** The facts of the row at [position], whose address is [uri]. */
internal fun PackedTracks.factsAt(position: Int, uri: String): SongFacts =
    SongFacts(
        uri = uri,
        sizeBytes = sizeBytesAt(position),
        modifiedMs = modifiedMsAt(position),
        name = nameAt(position),
        path = pathAt(position),
        unit = unitAt(position),
    )

/**
 * What the peak cache is told about the song at each index of [tracks]. A list over packed rows, or a page of one,
 * reads the row at the index, so no address is searched for; any other list is asked by address.
 */
internal fun cacheMetasOf(tracks: List<Track>): (Int) -> TrackFingerprint.CacheMeta? {
    /** The rows behind the list itself. */
    val list: PackedTracks? = tracks.packedRows()
    if (list != null) {
        return { index -> list.factsAt(index, "").cacheMeta() }
    }
    /** The rows behind a page's addresses. */
    val paged: PackedTracks? = ((tracks as? PageTracks)?.uris as? PackedUris)?.packed
    if (tracks is PageTracks && paged != null) {
        return { index -> paged.factsAt(tracks.libraryIndexAt(index), "").cacheMeta() }
    }
    return { index ->
        /** Address of the row's track. */
        val uri: String = tracks[index].uri
        TrackCacheMetadata.of(uri) ?: OpenedSongsCache.metaOf(uri)
    }
}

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
